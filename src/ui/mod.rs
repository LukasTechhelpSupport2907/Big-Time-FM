//! Oberfläche. Dieselbe auf Linux, Windows und Android; sie passt sich der Breite an.
mod chrome;
mod helpers;
mod icons;
mod lists;
pub mod logo;
mod pages;
mod web;
pub mod theme;

use crate::audio::dsp::{BARS, EQ_NAMES, EQ_RANGE};
use crate::audio::player::State;
use crate::core::api::{Status, Track};
use crate::core::content::{Career, Group};
use crate::core::schedule::{Day, Home, Show, date_of};
use crate::core::season;
use crate::core::settings::{Data, Motion, ThemeMode};
use crate::engine::{Engine, Logged, SITE};
use crate::platform::{self, split_title};
use chrono::{Datelike, NaiveDateTime};
use eframe::egui::{self, Align, Color32, Layout, Rect, Sense, Stroke, Ui, Vec2, pos2, vec2};
use helpers::*;
use icons::Icon;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};
use theme::{Palette, display, medium, regular};

const LINKS: [(&str, &str); 6] = [
    ("Wunschbox", "/wunschbox"),
    ("Trackliste", "/trackliste"),
    ("Livecam", "/livecam"),
    ("Discord", "/discord"),
    ("Merch-Shop", "https://merch.bigtimefm.de"),
    ("Webseite", ""),
];
const SOCIAL: [(&str, &str); 3] = [
    ("Instagram", "https://www.instagram.com/bigtimefm_de/"),
    ("TikTok", "https://www.tiktok.com/@bigtimefm_de"),
    ("Twitch", "https://www.twitch.tv/bigtimefm"),
];

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Radio,
    Sound,
    Schedule,
    History,
    Team,
    Notices,
    Web,
    Info,
    Settings,
    /// Nur schmale Fenster: Auswahl der übrigen Seiten
    More,
}

const TABS: [(Tab, &str, Icon); 9] = [
    (Tab::Radio, "Radio", Icon::Radio),
    (Tab::Schedule, "Sendeplan", Icon::Calendar),
    (Tab::Sound, "Klang", Icon::Sound),
    (Tab::History, "Titel", Icon::Clock),
    (Tab::Team, "Team", Icon::Team),
    (Tab::Notices, "Meldungen", Icon::Bell),
    (Tab::Web, "Vom Sender", Icon::Globe),
    (Tab::Info, "Info", Icon::Info),
    (Tab::Settings, "Optionen", Icon::Sliders),
];

pub struct App {
    engine: Arc<Engine>,
    /// Kopie der Einstellungen; Änderungen gehen mit `save_soon` an den Motor
    data: Data,
    /// Zuletzt gefundene Ausgabegeräte
    speakers: Arc<std::sync::Mutex<Option<Vec<String>>>>,
    speakers_read: Option<Instant>,
    accent: Color32,
    dark: bool,
    system_reduced: bool,
    tab: Tab,
    days: Vec<Day>,
    day: usize,
    day_label: String,
    home: Home,
    team: Vec<Group>,
    career: Career,
    log: Vec<Logged>,
    schedule_error: Option<String>,
    status: Option<Status>,
    tracks: Vec<Track>,
    title: String,
    logo: Option<((season::Logo, bool, Color32), egui::TextureHandle)>,
    open_failed: Arc<AtomicBool>,
    cover: Option<egui::TextureHandle>,
    cover_version: u64,
    search: String,
    web_page: usize,
    levels: [f32; BARS],
    frame_at: Instant,
    shown_tab: Tab,
    tab_since: Instant,
    shown_title: String,
    title_since: Instant,
    cover_since: Instant,
    theme_since: Instant,
    started: Instant,
    sleep_until: Option<Instant>,
    listened: Duration,
}

pub fn window_icon() -> egui::IconData {
    let img = image::load_from_memory(crate::core::symbol::png(crate::core::symbol::today())).expect("eingebautes Icon").to_rgba8();
    egui::IconData { width: img.width(), height: img.height(), rgba: img.into_raw() }
}

fn texture(ctx: &egui::Context, name: &str, img: &image::RgbaImage) -> egui::TextureHandle {
    let size = [img.width() as usize, img.height() as usize];
    let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    let options = egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR };
    ctx.load_texture(name, color, options)
}

impl App {
    pub fn new(cc: &eframe::CreationContext, engine: Arc<Engine>) -> Self {
        #[cfg(not(target_os = "android"))]
        {
            #[cfg(windows)]
            let hwnd = {
                use raw_window_handle::{HasWindowHandle, RawWindowHandle};
                match cc.window_handle().map(|h| h.as_raw()) {
                    Ok(RawWindowHandle::Win32(h)) => h.hwnd.get(),
                    _ => 0,
                }
            };
            #[cfg(not(windows))]
            let hwnd = 0;
            platform::attach(&cc.egui_ctx, hwnd);
            platform::install_icon(crate::core::symbol::png(crate::core::symbol::today()));
            platform::shortcut_icons();
        }
        let ctx = cc.egui_ctx.clone();
        engine.set_wake(move || ctx.request_repaint());
        let data = engine.model().data.clone();
        theme::fonts(&cc.egui_ctx);
        let tab = match std::env::var("BTFM_TAB").as_deref() {
            Ok("sendeplan") => Tab::Schedule,
            Ok("verlauf") => Tab::History,
            Ok("team") => Tab::Team,
            Ok("web") => Tab::Web,
            Ok("meldungen") => Tab::Notices,
            Ok("info") => Tab::Info,
            Ok("optionen") => Tab::Settings,
            Ok("klang") => Tab::Sound,
            _ => Tab::Radio,
        };
        let mut app = Self {
            engine, accent: theme::parse_hex(&data.accent).unwrap_or(theme::ACCENT), data, dark: true,
            system_reduced: platform::reduced_motion(), tab,
            speakers: Arc::default(), speakers_read: None,
            days: Vec::new(), day: 0, day_label: String::new(), home: Home::default(), team: Vec::new(), career: Career::default(),
            log: Vec::new(), schedule_error: None, status: None, tracks: Vec::new(), title: String::new(), logo: None,
            open_failed: Arc::default(), cover: None, cover_version: 0, search: String::new(), web_page: 0,
            levels: [0.0; BARS], frame_at: Instant::now(),
            shown_tab: tab, tab_since: Instant::now(), shown_title: String::new(), title_since: Instant::now(),
            cover_since: Instant::now(), theme_since: Instant::now() - Duration::from_secs(5), started: Instant::now(),
            sleep_until: None, listened: Duration::ZERO,
        };
        app.restyle(&cc.egui_ctx);
        app.theme_since = app.started - Duration::from_secs(5);
        #[cfg(not(target_os = "android"))]
        if std::env::args().any(|a| a == "--hidden") {
            cc.egui_ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        app
    }

    fn pal(&self) -> Palette {
        if self.dark { theme::DARK } else { theme::LIGHT }
    }

    /// Volle, reduzierte oder keine Bewegung; die Systemeinstellung geht vor.
    fn motion(&self) -> Motion {
        match self.data.motion {
            Motion::Full if self.system_reduced => Motion::Reduced,
            m => m,
        }
    }
    fn lively(&self) -> bool {
        self.motion() == Motion::Full
    }
    fn anim(&self, seconds: f32) -> f32 {
        match self.motion() {
            Motion::Full => seconds,
            Motion::Reduced => seconds * 0.4,
            Motion::Off => 0.0,
        }
    }
    fn eased(&self, since: Instant, seconds: f32) -> f32 {
        let s = self.anim(seconds);
        if s > 0.0 { ease(since, s) } else { 1.0 }
    }

    fn wants_dark(&self, ctx: &egui::Context) -> bool {
        match self.data.theme {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => ctx.system_theme() != Some(egui::Theme::Light),
        }
    }

    fn restyle(&mut self, ctx: &egui::Context) {
        self.dark = self.wants_dark(ctx);
        self.accent = theme::parse_hex(&self.data.accent).unwrap_or(theme::ACCENT);
        theme::apply(ctx, !self.dark, self.accent);
        let time = self.anim(0.12);
        ctx.all_styles_mut(|s| s.animation_time = time);
        self.theme_since = Instant::now();
    }

    fn playing(&self) -> bool {
        self.engine.playing()
    }

    fn toggle(&self) {
        self.engine.toggle();
    }

    /// Einstellungen an den Motor geben; er speichert sie kurz darauf.
    fn save_soon(&mut self) {
        let mut m = self.engine.model();
        let history = std::mem::take(&mut m.data.history);
        let update_seen = std::mem::take(&mut m.data.update_seen);
        let update_tried = std::mem::take(&mut m.data.update_tried);
        m.data = Data { history, update_seen, update_tried, ..self.data.clone() };
        Engine::save_soon(&mut m);
        drop(m);
        self.engine.player.set_volume(self.data.volume);
        self.engine.player.set_device(&self.data.output_device);
    }

    /// Stand des Motors für dieses Bild übernehmen.
    fn poll(&mut self, ctx: &egui::Context) {
        self.title = self.engine.title();
        let mut cover = None;
        {
            let m = self.engine.model();
            if self.days != m.days {
                self.days.clone_from(&m.days);
                let today = chrono::Local::now().date_naive();
                self.day = self
                    .days
                    .iter()
                    .position(|d| d.label == self.day_label && date_of(&d.label).is_none_or(|x| x >= today))
                    .or_else(|| self.days.iter().position(|d| date_of(&d.label) == Some(today)))
                    .unwrap_or(0);
            }
            if self.data.history.len() != m.data.history.len() || self.data.history.first().map(|p| &p.title) != m.data.history.first().map(|p| &p.title) {
                self.data.history.clone_from(&m.data.history);
            }
            self.status = m.status.clone();
            if self.tracks != m.tracks {
                self.tracks.clone_from(&m.tracks);
            }
            if self.team != m.team {
                self.team.clone_from(&m.team);
                self.career = m.career.clone();
                self.home = m.home.clone();
            }
            if self.home.faq != m.home.faq || self.home.regulars != m.home.regulars {
                self.home = m.home.clone();
            }
            self.log.clone_from(&m.log);
            self.schedule_error = m.schedule_error.clone();
            self.sleep_until = m.sleep_until;
            self.listened = m.listened;
            if self.cover_version != m.cover_version {
                self.cover_version = m.cover_version;
                cover = Some(m.cover.clone());
            }
        }
        if let Some(d) = self.days.get(self.day) {
            self.day_label.clone_from(&d.label);
        }
        if let Some(img) = cover {
            self.cover = img.map(|i| texture(ctx, "cover", &i));
            self.cover_since = Instant::now();
        }
        #[cfg(target_os = "android")]
        if let Some(text) = platform::SEARCH.lock().unwrap().take() {
            self.search = text;
        }

        // Spektrum: schnell steigen, weich fallen
        let dt = self.frame_at.elapsed().as_secs_f32().min(0.1);
        self.frame_at = Instant::now();
        let target = if self.playing() { self.engine.player.sound.spectrum() } else { [0.0; BARS] };
        for (level, t) in self.levels.iter_mut().zip(target) {
            let speed = if t > *level { 30.0 } else { 8.0 };
            *level += (t - *level) * (1.0 - (-speed * dt).exp());
            if *level < 0.005 {
                *level = 0.0;
            }
        }
        if self.title != self.shown_title {
            self.shown_title = self.title.clone();
            self.title_since = Instant::now();
        }
        if self.open_failed.swap(false, Ordering::SeqCst) {
            self.engine.toast("Kein Browser gefunden. Adresse wurde kopiert.");
        }
        if self.wants_dark(ctx) != self.dark {
            self.restyle(ctx);
        }
    }

    fn open(&self, ui: &Ui, target: &str) {
        let url = if target.starts_with("https://") { target.to_string() } else { format!("{SITE}{target}") };
        let (failed, ctx, copy) = (self.open_failed.clone(), ui.ctx().clone(), url.clone());
        platform::open_url(&url, move || {
            ctx.copy_text(copy);
            failed.store(true, Ordering::SeqCst);
            ctx.request_repaint();
        });
    }

    fn open_twitch(&mut self) {
        // Nicht zwei Tonspuren übereinander
        if self.engine.player.audible() {
            self.engine.stop();
            self.engine.toast("Radio angehalten, Twitch wird geöffnet");
        }
        let failed = self.open_failed.clone();
        platform::open_twitch(move || failed.store(true, Ordering::SeqCst));
    }

    fn link_row(&self, ui: &mut Ui, links: &[(&str, &str)]) {
        ui.horizontal_wrapped(|ui| {
            for (name, target) in links {
                let button = egui::Button::new(egui::RichText::new(*name).font(medium(13.0)));
                if ui.add(button).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    self.open(ui, target);
                }
            }
        });
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.poll(ctx);
        #[cfg(not(target_os = "android"))]
        if ctx.input(|i| i.viewport().close_requested()) && !platform::quitting() && self.data.background && self.engine.player.audible() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            platform::hide_window(ctx);
            if !platform::has_tray() {
                platform::notify("BigTimeFM läuft weiter", "Starte die App erneut, um das Fenster zurückzuholen.");
            }
        }
        let fast = self.playing() || self.levels.iter().any(|l| *l > 0.0);
        let moving = self.motion() != Motion::Off
            && (self.started.elapsed().as_secs_f32() < 2.0
                || self.tab_since.elapsed().as_secs_f32() < 0.6
                || self.title_since.elapsed().as_secs_f32() < 0.6
                || self.cover_since.elapsed().as_secs_f32() < 0.7
                || self.theme_since.elapsed().as_secs_f32() < 0.4
                || self.engine.player.state() == State::Connecting);
        let toast = self.engine.model().toast.is_some();
        ctx.request_repaint_after(Duration::from_millis(if fast || moving || toast { 33 } else { 500 }));
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.shell(ui);
        self.focus_ring(ui);
    }

    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.engine.player.stop(false);
        self.engine.save_now();
        self.engine.update_on_exit();
    }
}
