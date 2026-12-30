//! Der Motor hinter der Oberfläche: Daten holen, Wiedergabe überwachen,
//! Sendeplan vergleichen, erinnern. Läuft auch, wenn kein Fenster sichtbar ist.
use crate::audio::player::{Player, State};
use crate::core::api::{self, Status, Track};
use crate::core::content::{self, Career, Group};
use crate::core::plan::{self, Notice};
use crate::core::schedule::{self, Day, Home, Show, date_of};
use crate::core::settings::{self, Data, Notify};
use crate::core::site::{self, Block};
use crate::core::update::{self, Update};
use crate::platform;
use chrono::{Datelike, Local, NaiveDateTime};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

pub const SITE: &str = "https://bigtimefm.de";
const API: &str = "https://backend.bigtimefm.de/api/";
const STREAM: &str = "https://stream.bigtimefm.de/stream.mp3";

/// Eintrag der Benachrichtigungsübersicht.
#[derive(Serialize, Deserialize, Clone)]
pub struct Logged {
    pub time: String,
    pub title: String,
    pub body: String,
}

pub struct Model {
    pub data: Data,
    dirty: Option<Instant>,
    pub days: Vec<Day>,
    pub home: Home,
    pub team: Vec<Group>,
    pub career: Career,
    /// Gelesene Unterseiten: Pfad -> Zeitpunkt und Inhalt (leer = wird geladen)
    pub pages: std::collections::HashMap<String, (Instant, Vec<Block>)>,
    /// Zustand des Junior-Webradios
    pub junior: Option<Status>,
    pub status: Option<Status>,
    pub tracks: Vec<Track>,
    pub cover: Option<Arc<image::RgbaImage>>,
    pub cover_version: u64,
    pub update: Option<Update>,
    /// Windows: geladen und geprüft, wartet darauf, dass nichts läuft
    pub pending_update: Option<(String, std::path::PathBuf)>,
    /// Fortschritt oder Fehler beim Aktualisieren, für die Anzeige
    pub update_status: String,
    updating: bool,
    pub schedule_error: Option<String>,
    pub log: Vec<Logged>,
    pub sleep_until: Option<Instant>,
    pub listened: Duration,
    pub toast: Option<(String, Instant)>,
}

type Wake = Box<dyn Fn() + Send + Sync>;

pub struct Engine {
    pub player: Player,
    model: Mutex<Model>,
    pub dir: PathBuf,
    refresh: Sender<()>,
    wake: Arc<Mutex<Option<Wake>>>,
}

static ENGINE: OnceLock<Arc<Engine>> = OnceLock::new();

pub fn get() -> Option<&'static Arc<Engine>> {
    ENGINE.get()
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(12)))
        .user_agent(concat!("BigTimeFM-App/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

fn fetch(agent: &ureq::Agent, url: &str) -> Result<Vec<u8>, String> {
    agent.get(url).call().map_err(|e| e.to_string())?.body_mut().with_config().limit(8 * 1024 * 1024).read_to_vec().map_err(|e| e.to_string())
}

fn site_url() -> String {
    std::env::var("BTFM_SITE").unwrap_or_else(|_| SITE.into())
}
fn api_url() -> String {
    std::env::var("BTFM_API").unwrap_or_else(|_| API.into())
}

fn weekday_label(date: chrono::NaiveDate) -> String {
    const WEEKDAYS: [&str; 7] = ["Montag", "Dienstag", "Mittwoch", "Donnerstag", "Freitag", "Samstag", "Sonntag"];
    const MONTHS: [&str; 12] = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];
    format!("{} {}. {} {}", WEEKDAYS[date.weekday().num_days_from_monday() as usize], date.day(), MONTHS[date.month0() as usize], date.year())
}

/// Der heutige Plan der Schnittstelle ist aktueller als die Webseite.
fn merge_today(days: &mut Vec<Day>, date: chrono::NaiveDate, shows: &[Show]) {
    let index = match days.iter().position(|d| date_of(&d.label) == Some(date)) {
        Some(i) => i,
        None => {
            days.insert(0, Day { label: weekday_label(date), shows: Vec::new() });
            0
        }
    };
    let day = &mut days[index];
    // Eine leere Antwort der Schnittstelle löscht keinen vollen Webseiten-Plan
    if shows.is_empty() {
        return;
    }
    let old = std::mem::take(&mut day.shows);
    day.shows = shows
        .iter()
        .cloned()
        .map(|mut s| {
            if let Some(o) = old.iter().find(|o| o.start == s.start) {
                s.genre = o.genre.clone();
            }
            s
        })
        .collect();
}

/// Wochenplan von Webseite und Schnittstelle.
fn load_days(agent: &ureq::Agent) -> Result<Vec<Day>, String> {
    let page = fetch(agent, &format!("{}/sendeplan", site_url())).map_err(|e| format!("Sendeplan nicht erreichbar: {e}"))?;
    let mut days = schedule::parse(&String::from_utf8_lossy(&page)).ok_or("Wochenplan konnte nicht gelesen werden")?;
    if let Some(shows) = fetch(agent, &format!("{}?output=sendeplan", api_url())).ok().and_then(|b| api::today(&b)) {
        merge_today(&mut days, Local::now().date_naive(), &shows);
    }
    Ok(days)
}

/// Was der Planer zwischen zwei Läufen behält.
#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Saved {
    plan: plan::State,
    days: Vec<(String, Vec<(String, String, String, String)>)>,
    log: Vec<Logged>,
}

fn pack(days: &[Day]) -> Vec<(String, Vec<(String, String, String, String)>)> {
    days.iter()
        .map(|d| (d.label.clone(), d.shows.iter().map(|s| (s.title.clone(), s.host.clone(), s.start.format("%H:%M").to_string(), s.end.format("%H:%M").to_string())).collect()))
        .collect()
}
fn unpack(days: &[(String, Vec<(String, String, String, String)>)]) -> Vec<Day> {
    let t = |s: &str| chrono::NaiveTime::parse_from_str(s, "%H:%M").unwrap_or_default();
    days.iter()
        .map(|(label, shows)| Day {
            label: label.clone(),
            shows: shows.iter().map(|(title, host, a, b)| Show { title: title.clone(), host: host.clone(), start: t(a), end: t(b), genre: String::new() }).collect(),
        })
        .collect()
}

static PLAN_LOCK: Mutex<()> = Mutex::new(());

/// Ein Durchlauf des Benachrichtigungssystems. Mit `reload` wird der Plan neu geholt.
/// Liefert die fälligen Meldungen und den nächsten Weckzeitpunkt.
pub fn run_plan(dir: &Path, fresh: Option<&[Day]>, reload: bool, set: &Notify, now: NaiveDateTime) -> (Vec<Notice>, Option<NaiveDateTime>) {
    let _guard = PLAN_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let path = dir.join("plan.json");
    let mut saved: Saved = settings::read_json(&path);
    let before = serde_json::to_vec(&saved).unwrap_or_default();
    let loaded = if reload { load_days(&agent()).ok() } else { None };
    let mut notices = Vec::new();
    if let Some(days) = fresh.or(loaded.as_deref()) {
        notices = plan::update(&mut saved.plan, days, now, set);
        saved.days = pack(days);
    }
    notices.extend(plan::due(&mut saved.plan, &unpack(&saved.days), now, set));
    for n in &notices {
        saved.log.insert(0, Logged { time: now.format("%d.%m.  %H:%M").to_string(), title: n.title.clone(), body: n.body.clone() });
    }
    saved.log.truncate(60);
    // Nur schreiben, wenn sich etwas geändert hat (läuft alle paar Sekunden)
    if serde_json::to_vec(&saved).unwrap_or_default() != before {
        settings::write_json(&path, &saved);
    }
    (notices, plan::next_wake(&saved.plan, now, set))
}

impl Engine {
    pub fn start(dir: PathBuf) -> Arc<Engine> {
        ENGINE.get_or_init(|| Self::build(dir)).clone()
    }

    fn build(dir: PathBuf) -> Arc<Engine> {
        let data = Data::load(&dir);
        let wake: Arc<Mutex<Option<Wake>>> = Arc::default();
        let poke = {
            let wake = wake.clone();
            move || {
                if let Some(w) = wake.lock().unwrap().as_ref() {
                    w();
                }
            }
        };
        let url = std::env::var("BTFM_STREAM").unwrap_or_else(|_| STREAM.into());
        let player = Player::new(url, data.volume, poke);
        player.sound.set(data.eq, data.boost);
        player.set_device(&data.output_device);
        if data.preconnect {
            player.connect();
        }
        let saved: Saved = settings::read_json(&dir.join("plan.json"));
        let (refresh, refresh_rx) = channel::<()>();
        let model = Model {
            data,
            dirty: None,
            days: unpack(&saved.days),
            home: Home::default(),
            team: content::team(),
            career: content::career(),
            pages: Default::default(),
            junior: None,
            status: None,
            tracks: Vec::new(),
            cover: None,
            cover_version: 0,
            update: None,
            pending_update: None,
            update_status: String::new(),
            updating: false,
            schedule_error: None,
            log: saved.log,
            sleep_until: None,
            listened: Duration::ZERO,
            toast: None,
        };
        let engine = Arc::new(Engine { player, model: Mutex::new(model), dir, refresh, wake });

        // Schnelle Daten in eigenem Thread, damit eine langsame Webseite sie nicht aufhält
        let me = engine.clone();
        std::thread::spawn(move || {
            let agent = agent();
            let mut last_cover = Vec::new();
            let mut failures = 0;
            for round in 0u64.. {
                let status = fetch(&agent, &format!("{}?output=radiostatus", api_url())).ok().and_then(|b| api::status(&b));
                failures = if status.is_some() { 0 } else { failures + 1 };
                if status.is_some() || failures >= 3 {
                    me.model().status = status;
                }
                if round % 3 == 0
                    && let Some(t) = fetch(&agent, &format!("{}?output=tracklist", api_url())).ok().and_then(|b| api::tracks(&b))
                {
                    me.model().tracks = t;
                }
                if let Ok(data) = fetch(&agent, &format!("{}?output=cover", api_url()))
                    && data != last_cover
                {
                    let image = platform::decode(&data).map(Arc::new);
                    let mut m = me.model();
                    m.cover = image;
                    m.cover_version += 1;
                    last_cover = data;
                }
                me.poke();
                std::thread::sleep(Duration::from_secs(10));
            }
        });

        let me = engine.clone();
        std::thread::spawn(move || {
            let agent = agent();
            loop {
                let started = Instant::now();
                let result = load_days(&agent);
                let ok = result.is_ok();
                match result {
                    Ok(days) => {
                        {
                            let mut m = me.model();
                            m.days = days.clone();
                            m.schedule_error = None;
                        }
                        // Auf Android übernimmt das der Systemwecker, sonst käme alles doppelt
                        if cfg!(not(target_os = "android")) {
                            me.plan(Some(&days));
                        }
                    }
                    Err(e) => me.model().schedule_error = Some(e),
                }
                if let Ok(page) = fetch(&agent, &format!("{}/", site_url())) {
                    me.model().home = schedule::parse_home(&String::from_utf8_lossy(&page));
                }
                if let Some(team) = fetch(&agent, &format!("{}/team", site_url())).ok().and_then(|b| content::parse_team(&String::from_utf8_lossy(&b))) {
                    me.model().team = team;
                }
                if let Some(c) = fetch(&agent, &format!("{}/karriere", site_url())).ok().and_then(|b| content::parse_career(&String::from_utf8_lossy(&b))) {
                    me.model().career = c;
                }
                me.poke();
                let pause = Duration::from_secs(if ok { 300 } else { 60 });
                if let Err(std::sync::mpsc::RecvTimeoutError::Disconnected) = refresh_rx.recv_timeout(pause.saturating_sub(started.elapsed())) {
                    break;
                }
            }
        });

        let me = engine.clone();
        std::thread::spawn(move || me.tick_loop());
        engine
    }

    /// `manual`: Knopf in den Optionen, dann auch „nichts Neues“ melden.
    pub fn check_update(self: &Arc<Self>, manual: bool) {
        let me = self.clone();
        std::thread::spawn(move || {
            let found = update::check();
            {
                let mut m = me.model();
                match found {
                    Ok(Some(u)) => {
                        if m.data.update_seen != u.version {
                            m.data.update_seen = u.version.clone();
                            platform::notify("Neue Version verfügbar", &format!("BigTimeFM {} kann installiert werden.", u.version));
                            Engine::save_soon(&mut m);
                        }
                        m.update = Some(u.clone());
                        if m.data.auto_update && m.data.update_tried != u.version && !u.test_key() {
                            drop(m);
                            me.auto_update(u);
                        }
                    }
                    Ok(None) if manual => m.update_status = "Du hast die neueste Version.".into(),
                    Err(e) if manual => m.update_status = format!("Update-Prüfung nicht möglich: {e}"),
                    _ => {}
                }
            }
            me.poke();
        });
    }

    /// Lädt selbst. Windows installiert, sobald nichts läuft; das AppImage wird
    /// ersetzt und gilt ab dem nächsten Start. Ein DEB braucht das Passwort.
    #[cfg(not(target_os = "android"))]
    fn auto_update(self: &Arc<Self>, u: Update) {
        if update::wanted() == Some("_amd64.deb") || std::mem::replace(&mut self.model().updating, true) {
            return;
        }
        let result = update::download(&u, &platform::data_dir().join("update"));
        self.model().updating = false;
        let Ok(path) = result else { return }; // nächster Versuch bei der nächsten Prüfung
        let remember = || {
            self.model().data.update_tried = u.version.clone();
            self.save_now();
        };
        let outcome = if cfg!(windows) {
            self.model().pending_update = Some((u.version.clone(), path.clone()));
            while self.player.audible() {
                std::thread::sleep(Duration::from_secs(5));
            }
            if !self.model().data.auto_update {
                return;
            }
            remember();
            platform::install_update(&path)
        } else {
            remember();
            platform::replace_appimage(&path).map(|_| ())
        };
        self.model().update_status = match outcome {
            Ok(()) => "Installiert, gilt ab dem nächsten Start.".into(),
            Err(e) => format!("Update fehlgeschlagen: {e}"),
        };
        self.poke();
    }

    /// Android: Mit festem Schlüssel lädt und installiert die App selbst, sobald nichts
    /// läuft. Sonst lädt das System, und ein Tipp auf die Meldung installiert.
    #[cfg(target_os = "android")]
    fn auto_update(self: &Arc<Self>, u: Update) {
        if !update::SILENT {
            platform::download_update(u.url(), &u.name);
            let mut m = self.model();
            m.data.update_tried = u.version;
            m.update_status = "Wird geladen. Danach auf die Download-Meldung tippen.".into();
            Engine::save_soon(&mut m);
            return;
        }
        if std::mem::replace(&mut self.model().updating, true) {
            return;
        }
        let result = update::download(&u, &platform::data_dir().join("update"));
        self.model().updating = false;
        let Ok(path) = result else { return }; // nächster Versuch bei der nächsten Prüfung
        while self.player.audible() {
            std::thread::sleep(Duration::from_secs(5));
        }
        self.model().data.update_tried = u.version.clone();
        self.save_now();
        platform::install_apk(&path);
        self.poke();
    }

    /// Ein Klick: herunterladen, prüfen, installieren.
    #[cfg(not(target_os = "android"))]
    pub fn install_update(self: &Arc<Self>) {
        let update = {
            let mut m = self.model();
            if m.updating {
                return;
            }
            let Some(u) = m.update.clone() else { return };
            m.updating = true;
            m.update_status = "Wird heruntergeladen …".into();
            u
        };
        let me = self.clone();
        std::thread::spawn(move || {
            let dir = platform::data_dir().join("update");
            let result = update::download(&update, &dir).and_then(|path| {
                me.save_now();
                me.model().update_status = "Wird installiert …".into();
                me.poke();
                platform::install_update(&path)
            });
            {
                let mut m = me.model();
                m.updating = false;
                m.update_status = match result {
                    Ok(()) => "Bitte die Installation bestätigen.".into(),
                    Err(e) => format!("Update fehlgeschlagen: {e}"),
                };
            }
            me.poke();
        });
    }

    /// Android: Der Browser lädt die APK. Eine App, die selbst installieren darf,
    /// stuft Play Protect eher als schädlich ein.
    #[cfg(target_os = "android")]
    pub fn install_update(self: &Arc<Self>) {
        let Some(u) = self.model().update.clone() else { return };
        if update::SILENT {
            let me = self.clone();
            std::thread::spawn(move || me.auto_update(u));
            return;
        }
        platform::open_url(u.url(), || {});
        self.model().update_status = "Der Browser lädt die neue Version. Danach die Datei antippen.".into();
        self.poke();
    }

    /// Beim Beenden ein wartendes Update im Hintergrund einspielen (nur Windows).
    pub fn update_on_exit(&self) {
        let pending = {
            let mut m = self.model();
            if !m.data.auto_update {
                return;
            }
            let Some((version, path)) = m.pending_update.take() else { return };
            m.data.update_tried = version;
            path
        };
        self.save_now();
        #[cfg(windows)]
        let _ = std::process::Command::new(&pending).arg("/S").spawn();
        #[cfg(not(windows))]
        let _ = pending;
    }

    fn plan(&self, days: Option<&[Day]>) {
        let set = self.model().data.notify.clone();
        let (notices, _) = run_plan(&self.dir, days, false, &set, Local::now().naive_local());
        if !notices.is_empty() {
            let saved: Saved = settings::read_json(&self.dir.join("plan.json"));
            self.model().log = saved.log;
            for n in &notices {
                platform::notify(&n.title, &n.body);
            }
            self.poke();
        }
    }

    /// Jede halbe Sekunde: Wächter, Schlaf-Timer, Verlauf, Mediensteuerung, Erinnerungen.
    fn tick_loop(self: &Arc<Self>) {
        let mut next_update = Instant::now() + Duration::from_secs(10);
        let mut media = platform::Media::new();
        let mut published = None;
        let mut last = Instant::now();
        let mut planned = Instant::now() - Duration::from_secs(60);
        loop {
            if Instant::now() >= next_update {
                next_update = Instant::now() + Duration::from_secs(30 * 60);
                self.check_update(false);
            }
            std::thread::sleep(Duration::from_millis(250));
            let commands = media.commands();
            for command in commands {
                match command {
                    platform::Command::Toggle => self.toggle(),
                    platform::Command::Play => self.play(),
                    platform::Command::Stop => self.stop(),
                    platform::Command::Raise => platform::show_window(),
                    platform::Command::Quit => platform::quit(),
                }
            }
            self.player.watchdog();
            let tick = last.elapsed();
            last = Instant::now();
            if self.playing() {
                self.model().listened += tick;
            }
            let expired = self.model().sleep_until.is_some_and(|t| Instant::now() >= t);
            if expired {
                self.model().sleep_until = None;
                self.stop();
                self.toast("Schlaf-Timer: Wiedergabe gestoppt");
                self.poke();
            }
            let title = self.title();
            let (show, show_media) = {
                let m = self.model();
                let dj = m.status.as_ref().map(|s| s.dj.clone()).unwrap_or_default();
                (dj, m.data.notify.media)
            };
            let now = (self.player.audible() && show_media, title.clone(), show);
            if published.as_ref() != Some(&now) {
                media.publish(now.0, &now.1, &now.2);
                if self.player.audible() {
                    let mut m = self.model();
                    if m.data.remember(&title) {
                        m.dirty = Some(Instant::now());
                    }
                }
                published = Some(now);
            }
            if cfg!(not(target_os = "android")) && planned.elapsed() > Duration::from_secs(5) {
                planned = Instant::now();
                self.plan(None);
            }
            let mut m = self.model();
            if m.dirty.is_some_and(|t| t.elapsed() > Duration::from_secs(1)) {
                m.dirty = None;
                m.data.save(&self.dir);
            }
        }
    }

    pub fn model(&self) -> MutexGuard<'_, Model> {
        self.model.lock().unwrap_or_else(|e| e.into_inner())
    }
    pub fn set_wake(&self, wake: impl Fn() + Send + Sync + 'static) {
        *self.wake.lock().unwrap() = Some(Box::new(wake));
    }
    pub fn poke(&self) {
        if let Some(w) = self.wake.lock().unwrap().as_ref() {
            w();
        }
    }
    pub fn refresh(&self) {
        let _ = self.refresh.send(());
    }
    pub fn save_soon(model: &mut Model) {
        model.dirty = Some(Instant::now());
    }
    /// Sofort speichern, z. B. beim Beenden.
    pub fn save_now(&self) {
        let m = self.model();
        m.data.save(&self.dir);
    }
    pub fn toast(&self, text: impl Into<String>) {
        self.model().toast = Some((text.into(), Instant::now()));
    }
    pub fn playing(&self) -> bool {
        self.player.audible() && self.player.state() == State::Playing
    }
    pub fn play(&self) {
        self.player.play();
    }
    pub fn stop(&self) {
        let keep = self.model().data.preconnect;
        self.player.stop(keep);
    }
    pub fn toggle(&self) {
        if self.player.audible() { self.stop() } else { self.play() }
    }
    /// Titel aus dem Stream, sonst von der Schnittstelle.
    pub fn on_junior(&self) -> bool {
        self.player.url() == site::JUNIOR_STREAM
    }

    pub fn play_junior(&self, on: bool) {
        self.player.set_url(if on { site::JUNIOR_STREAM } else { STREAM });
        self.player.play();
    }

    /// Holt eine Unterseite neu, wenn sie fehlt oder älter als zehn Minuten ist.
    pub fn open_page(self: &Arc<Self>, path: &'static str) {
        {
            let mut m = self.model();
            if m.pages.get(path).is_some_and(|(at, _)| at.elapsed() < Duration::from_secs(600)) {
                return;
            }
            let old = m.pages.remove(path).map(|p| p.1).unwrap_or_default();
            m.pages.insert(path.into(), (Instant::now(), old));
        }
        let me = self.clone();
        std::thread::spawn(move || {
            let agent = agent();
            let blocks = fetch(&agent, &format!("{}{path}", site_url())).map(|b| site::read(&String::from_utf8_lossy(&b)));
            let junior = path.starts_with("/junior").then(|| fetch(&agent, "https://junior.bigtimefm.de/api/?output=radiostatus").ok().and_then(|b| api::status(&b))).flatten();
            let mut m = me.model();
            match blocks {
                Ok(blocks) => {
                    m.pages.insert(path.into(), (Instant::now(), blocks));
                }
                Err(e) => {
                    let text = Block::Text(format!("Die Seite ist gerade nicht erreichbar: {e}"));
                    m.pages.insert(path.into(), (Instant::now() - Duration::from_secs(590), vec![text]));
                }
            }
            if junior.is_some() {
                m.junior = junior;
            }
            drop(m);
            me.poke();
        });
    }

    pub fn title(&self) -> String {
        let stream = self.player.title();
        if !stream.is_empty() || self.on_junior() {
            return stream;
        }
        self.model().status.as_ref().map(|s| s.song.clone()).unwrap_or_default()
    }
}
