//! Die Seiten: Radio, Team, Meldungen, Info, Optionen, Mehr.
use super::*;

impl App {
    fn update_card(&mut self, ui: &mut Ui) {
        let (update, status) = {
            let m = self.engine.model();
            (m.update.clone(), m.update_status.clone())
        };
        let Some(update) = update else { return };
        let p = self.pal();
        card(ui, p, "Neue Version", |ui| {
            label(ui, format!("BigTimeFM {} ist verfügbar.", update.version), regular(14.0), self.accent);
            if update.test_key() {
                label(ui, "Nach dem Laden zuerst diese App deinstallieren, dann die neue Datei installieren.", regular(12.0), p.muted);
            }
            if ui.button("Jetzt aktualisieren").clicked() {
                self.engine.install_update();
            }
            if !status.is_empty() {
                label(ui, status.clone(), regular(12.0), p.muted);
            }
        });
    }

    pub(super) fn page(&mut self, ui: &mut Ui) {
        self.update_card(ui);
        match self.tab {
            Tab::Radio => self.radio(ui),
            Tab::Sound => self.sound(ui),
            Tab::Schedule => self.schedule(ui),
            Tab::History => self.history(ui),
            Tab::Team => self.team_page(ui),
            Tab::Notices => self.notices(ui),
            Tab::Web => self.web(ui),
            Tab::Info => self.info(ui),
            Tab::Settings => self.settings(ui),
            Tab::More => self.more(ui),
        }
    }

    pub(super) fn search_field(&mut self, ui: &mut Ui) {
        #[cfg(target_os = "android")]
        {
            // Die Bildschirmtastatur kommt über ein Android-Eingabefenster
            let text = if self.search.is_empty() { "Titel oder Interpret suchen".to_string() } else { format!("Suche: {}", self.search) };
            if ui.button(text).clicked() {
                platform::ask_search();
            }
            if !self.search.is_empty() && ui.button("✕").clicked() {
                self.search.clear();
            }
        }
        #[cfg(not(target_os = "android"))]
        ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Titel oder Interpret suchen").desired_width(260.0));
    }

    /// Wer gerade am Mischpult sitzt, mit pulsierendem Ring bei Live-Sendungen.
    pub(super) fn moderator(&self, ui: &mut Ui) {
        let p = self.pal();
        let Some(st) = &self.status else { return };
        let who = if st.dj.is_empty() { "AutoDJ" } else { &st.dj };
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::splat(50.0), Sense::hover());
            let c = rect.center();
            if st.live && self.lively() {
                let phase = (ui.input(|i| i.time) as f32 * 0.8).fract();
                ui.painter().circle_stroke(c, 18.0 + phase * 7.0, Stroke::new(1.5, self.accent.gamma_multiply(1.0 - phase)));
            }
            ui.painter().circle_filled(c, 19.0, if st.live { self.accent } else { p.raised });
            let initial: String = who.chars().take(1).flat_map(char::to_uppercase).collect();
            ui.painter().text(c, egui::Align2::CENTER_CENTER, initial, display(22.0), if st.live { Color32::WHITE } else { p.text });
            ui.vertical(|ui| {
                ui.add_space(4.0);
                let head = if st.live { format!("LIVE mit {who}") } else { format!("Am Mischpult: {who}") };
                label(ui, head, medium(15.0), if st.live { self.accent } else { p.text });
                if !st.motto.is_empty() {
                    line(ui, &st.motto, regular(13.0), p.muted);
                } else if !st.next_dj.is_empty() {
                    line(ui, format!("Als Nächstes: {}", st.next_dj), regular(13.0), p.muted);
                }
            });
        });
        ui.add_space(10.0);
    }

    /// Geschwungene Linien, die mit der Musik ausschlagen.
    fn wave(&self, ui: &mut Ui, height: f32) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        if !self.lively() {
            return;
        }
        let t = ui.input(|i| i.time) as f32;
        let loud = self.levels.iter().sum::<f32>() / self.levels.len() as f32;
        for (k, (freq, speed, alpha)) in [(2.0, 2.2, 0.9), (3.0, -1.6, 0.45), (4.5, 3.1, 0.25)].into_iter().enumerate() {
            let points: Vec<_> = (0..=80)
                .map(|i| {
                    let x = i as f32 / 80.0;
                    let envelope = (x * std::f32::consts::PI).sin();
                    let y = (x * freq * std::f32::consts::TAU + t * speed + k as f32).sin() * envelope * loud * height * 0.9;
                    pos2(rect.left() + x * rect.width(), rect.center().y + y.clamp(-height / 2.0, height / 2.0))
                })
                .collect();
            ui.painter().add(egui::Shape::line(points, Stroke::new(1.6, self.accent.gamma_multiply(alpha))));
        }
    }

    fn twitch_button(&mut self, ui: &mut Ui) {
        let live = self.status.as_ref().is_some_and(|s| s.twitch);
        let text = if live { "Twitch ist live – ansehen" } else { "Twitch ansehen" };
        let mut button = egui::Button::new(egui::RichText::new(text).font(medium(13.0)).color(if live { Color32::WHITE } else { self.pal().text }));
        if live {
            button = button.fill(Color32::from_rgb(0x91, 0x46, 0xff));
        }
        if ui.add(button).clicked() {
            self.open_twitch();
        }
    }

    fn now_playing(&mut self, ui: &mut Ui) {
        let p = self.pal();
        card(ui, p, "", |ui| {
            let wide = ui.available_width() > 420.0;
            let layout = if wide { Layout::left_to_right(Align::TOP) } else { Layout::top_down(Align::Center) };
            ui.with_layout(layout, |ui| {
                let side = if wide { 180.0 } else { ui.available_width().min(220.0) };
                self.cover(ui, side);
                ui.add_space(14.0);
                ui.vertical(|ui| {
                    let title = self.title.clone();
                    let (artist, song) = split_title(&title);
                    label(ui, "Gerade läuft", medium(13.0), self.accent);
                    let fade = self.eased(self.title_since, 0.5);
                    let before = ui.opacity();
                    ui.multiply_opacity(fade);
                    ui.add_space((1.0 - fade) * 10.0);
                    if !song.is_empty() {
                        label(ui, song, display(if wide { 32.0 } else { 26.0 }), p.text);
                        label(ui, artist, regular(17.0), p.muted);
                    } else if self.engine.player.state() == State::Connecting {
                        // Platzhalter, bis der erste Titel da ist
                        let pulse = 0.6 + 0.4 * (ui.input(|i| i.time) as f32 * 4.0).sin().abs();
                        for w in [0.9, 0.55] {
                            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() * w, 24.0), Sense::hover());
                            ui.painter().rect_filled(r, 6.0, p.raised.gamma_multiply(pulse));
                        }
                    } else {
                        label(ui, "Die biggesten Beats im Netz", display(30.0), p.text);
                    }
                    ui.set_opacity(before);
                    ui.add_space(10.0);
                    self.meter(ui, 40.0);
                    self.wave(ui, 34.0);
                    ui.horizontal_wrapped(|ui| {
                        self.twitch_button(ui);
                        if !title.is_empty() && ui.button("Titel kopieren").clicked() {
                            ui.ctx().copy_text(title.clone());
                            self.engine.toast("Titel kopiert");
                        }
                        if ui.button("Musik wünschen").clicked() {
                            self.open(ui, "/wunschbox");
                        }
                    });
                });
            });
        });
    }

    fn stream_info(&self, ui: &mut Ui) {
        let p = self.pal();
        let info = self.engine.player.info();
        card(ui, p, "Stream", |ui| {
            fact(ui, p, "Status", self.status_text().0);
            let bitrate = self.status.as_ref().map(|s| s.bitrate.clone()).filter(|b| !b.is_empty()).unwrap_or(info.bitrate.clone());
            if !bitrate.is_empty() {
                fact(ui, p, "Qualität", &format!("{bitrate} kbit/s"));
            }
            if self.engine.player.audible() && !info.output.is_empty() {
                fact(ui, p, "Ausgabe", &info.output);
            }
            if info.rate > 0 {
                let kind = if info.channels > 1 { "Stereo" } else { "Mono" };
                fact(ui, p, "Audio", &format!("{:.1} kHz {kind}", info.rate as f32 / 1000.0));
            }
            let s = self.listened.as_secs();
            fact(ui, p, "Diese Sitzung", &format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60));
        });
    }

    fn problems(&self, ui: &mut Ui) {
        let p = self.pal();
        let error = self.engine.player.error();
        if self.engine.player.state() == State::Retrying && !error.is_empty() {
            card(ui, p, "Es gibt ein Problem", |ui| label(ui, format!("{error}\nNeuer Versuch läuft automatisch."), regular(14.0), self.accent));
        } else if self.engine.player.audible() && self.data.volume < 0.01 {
            card(ui, p, "", |ui| label(ui, "Die Lautstärke steht auf 0 %.", regular(14.0), self.accent));
        }
    }

    fn radio(&mut self, ui: &mut Ui) {
        self.problems(ui);
        if ui.available_width() > 700.0 {
            let side = 270.0;
            let main = ui.available_width() - side - 30.0;
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(vec2(main, 0.0), Layout::top_down(Align::LEFT), |ui| {
                    ui.set_width(main);
                    self.now_playing(ui);
                    self.on_air(ui);
                    card(ui, self.pal(), "Zuletzt gespielt", |ui| self.tracklist(ui, 6, ""));
                });
                ui.add_space(6.0);
                ui.vertical(|ui| {
                    ui.set_width(side - 4.0);
                    self.next_shows(ui);
                    self.stream_info(ui);
                });
            });
        } else {
            self.now_playing(ui);
            self.on_air(ui);
            self.next_shows(ui);
            card(ui, self.pal(), "Zuletzt gespielt", |ui| self.tracklist(ui, 6, ""));
            self.stream_info(ui);
        }
        card(ui, self.pal(), "Mehr von BigTimeFM (öffnet im Browser)", |ui| self.link_row(ui, &LINKS));
    }

    fn team_page(&mut self, ui: &mut Ui) {
        let p = self.pal();
        let career = self.career.clone();
        card(ui, p, "", |ui| {
            label(ui, "Die biggesten Beats im Netz", medium(13.0), self.accent);
            label(ui, "Werde Teil unseres Teams", display(30.0), p.text);
            label(ui, &career.intro, regular(15.0), p.muted);
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                let apply = egui::Button::new(egui::RichText::new("Bewirb dich im Discord").font(medium(14.0)).color(Color32::WHITE)).fill(self.accent);
                if ui.add(apply).clicked() {
                    self.open(ui, "/discord");
                }
                self.link_row(ui, &[("Karriereseite", "/karriere"), ("Webseite", "")]);
            });
        });
        if !career.requirements.is_empty() {
            card(ui, p, "Radiomoderator / DeeJay (m/w/d): das bringst du mit", |ui| {
                for r in &career.requirements {
                    ui.horizontal_top(|ui| {
                        let (dot, _) = ui.allocate_exact_size(vec2(10.0, 18.0), Sense::hover());
                        ui.painter().circle_filled(dot.center(), 3.0, self.accent);
                        label(ui, r, regular(14.0), p.text);
                    });
                }
            });
        }
        if !career.offers.is_empty() {
            card(ui, p, "Was BigTimeFM bietet", |ui| {
                for (title, text) in &career.offers {
                    label(ui, title, display(18.0), p.text);
                    label(ui, text, regular(13.0), p.muted);
                    ui.add_space(8.0);
                }
            });
        }
        let columns = ((ui.available_width() / 190.0) as usize).max(1);
        for group in self.team.clone() {
            card(ui, p, &group.name, |ui| {
                label(ui, &group.about, regular(13.0), p.muted);
                ui.add_space(8.0);
                let width = (ui.available_width() - 8.0 * (columns - 1) as f32) / columns as f32;
                for row in group.people.chunks(columns) {
                    ui.horizontal(|ui| {
                        for (name, role) in row {
                            let (rect, r) = ui.allocate_exact_size(vec2(width, 48.0), Sense::hover());
                            let hover = ui.ctx().animate_bool_with_time(r.id, r.hovered(), self.anim(0.15));
                            ui.painter().rect_filled(rect, 10.0, p.raised.gamma_multiply(0.45 + 0.55 * hover));
                            let c = pos2(rect.left() + 24.0, rect.center().y);
                            ui.painter().circle_filled(c, 15.0, self.accent.gamma_multiply(0.85));
                            let initial: String = name.chars().take(1).flat_map(char::to_uppercase).collect();
                            ui.painter().text(c, egui::Align2::CENTER_CENTER, initial, display(17.0), Color32::WHITE);
                            let clip = ui.painter().with_clip_rect(rect.shrink(4.0));
                            clip.text(pos2(rect.left() + 46.0, rect.center().y - 8.0), egui::Align2::LEFT_CENTER, name, medium(13.0), p.text);
                            clip.text(pos2(rect.left() + 46.0, rect.center().y + 9.0), egui::Align2::LEFT_CENTER, role, regular(10.5), p.muted);
                            r.on_hover_text(format!("{name}\n{role}"));
                        }
                    });
                }
            });
        }
        label(ui, "Angaben von bigtimefm.de; die App liest die Seite regelmäßig neu.", regular(12.0), p.muted);
    }

    fn notices(&mut self, ui: &mut Ui) {
        let p = self.pal();
        let now = chrono::Local::now().naive_local();
        let next: Vec<(NaiveDateTime, String)> = self
            .upcoming()
            .into_iter()
            .filter(|(start, ..)| *start - chrono::Duration::minutes(10) > now)
            .take(5)
            .map(|(start, _, s)| (start - chrono::Duration::minutes(10), format!("{} mit {}", s.title, s.host)))
            .collect();
        card(ui, p, "Geplante Erinnerungen", |ui| {
            if !self.data.notify.reminder {
                label(ui, "Erinnerungen vor Sendungsbeginn sind ausgeschaltet.", regular(14.0), p.muted);
            } else if next.is_empty() {
                label(ui, "Zurzeit ist keine weitere Sendung eingetragen.", regular(14.0), p.muted);
            } else {
                for (at, what) in &next {
                    fact(ui, p, &format!("{} {}", WEEKDAYS[at.weekday().num_days_from_monday() as usize], at.format("%d.%m. %H:%M")), what);
                }
            }
        });
        card(ui, p, "Letzte Meldungen", |ui| {
            if self.log.is_empty() {
                label(ui, "Noch keine Meldungen.", regular(14.0), p.muted);
            }
            for n in &self.log {
                label(ui, &n.time, regular(11.0), p.muted);
                label(ui, &n.title, medium(14.0), p.text);
                label(ui, &n.body, regular(13.0), p.muted);
                ui.add_space(10.0);
            }
        });
        self.notify_settings(ui);
    }

    fn notify_settings(&mut self, ui: &mut Ui) {
        let p = self.pal();
        let mut changed = false;
        card(ui, p, "Benachrichtigungen", |ui| {
            let n = &mut self.data.notify;
            for (value, text) in [
                (&mut n.daily, "Tägliche Erinnerung"),
                (&mut n.daily_overview, "Tägliche Sendeplanübersicht"),
                (&mut n.reminder, "10 Minuten vor Sendungsbeginn"),
                (&mut n.added, "Neue Streams"),
                (&mut n.cancelled, "Abgesagte Streams"),
                (&mut n.moved, "Verschobene Streams"),
                (&mut n.media, "Medienanzeige beim Abspielen"),
            ] {
                changed |= ui.checkbox(value, text).changed();
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                label(ui, "Tägliche Meldung um", regular(14.0), p.text);
                if ui.button("−").clicked() {
                    n.daily_hour = (n.daily_hour + 23) % 24;
                    changed = true;
                }
                label(ui, format!("{:02}:00 Uhr", n.daily_hour), medium(14.0), p.text);
                if ui.button("+").clicked() {
                    n.daily_hour = (n.daily_hour + 1) % 24;
                    changed = true;
                }
            });
            if cfg!(not(target_os = "android")) {
                label(ui, "Meldungen kommen, solange die App läuft (auch im Hintergrund).", regular(12.0), p.muted);
            }
        });
        if changed {
            self.save_soon();
        }
    }

    fn info(&mut self, ui: &mut Ui) {
        let p = self.pal();
        card(ui, p, "Über BigTimeFM", |ui| {
            label(ui, "BigTimeFM – Die biggesten Beats im Netz", display(22.0), p.text);
            label(ui, "Ein Webradio mit Live-Sendungen, Wunschbox und eigener Community.", regular(14.0), p.muted);
            ui.add_space(6.0);
            self.link_row(ui, &LINKS);
        });
        if !self.home.regulars.is_empty() {
            card(ui, p, "Stammsendungen", |ui| {
                for (title, when) in &self.home.regulars {
                    label(ui, title, display(19.0), p.text);
                    label(ui, when, regular(13.0), p.muted);
                    ui.add_space(8.0);
                }
            });
        }
        if !self.home.faq.is_empty() {
            card(ui, p, "Häufige Fragen", |ui| {
                for (question, answer) in &self.home.faq {
                    egui::CollapsingHeader::new(egui::RichText::new(question).font(medium(14.0))).show(ui, |ui| label(ui, answer, regular(14.0), p.muted));
                }
            });
        }
        card(ui, p, "Folgen", |ui| self.link_row(ui, &SOCIAL));
        card(ui, p, "Rechtliches", |ui| self.link_row(ui, &[("Impressum", "/impressum"), ("Datenschutz", "/datenschutz")]));
        label(ui, format!("App-Version {}", crate::core::update::VERSION), regular(12.0), p.muted);
    }

    fn more(&mut self, ui: &mut Ui) {
        let p = self.pal();
        for &(tab, name, icon) in &TABS[2..] {
            if matches!(tab, Tab::Team | Tab::Notices) {
                continue;
            }
            let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::click());
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
            ui.painter().rect_filled(rect, 14.0, if r.is_pointer_button_down_on() { p.raised } else { p.card });
            icons::draw(ui.painter(), icon, pos2(rect.left() + 28.0, rect.center().y), self.accent);
            ui.painter().text(pos2(rect.left() + 56.0, rect.center().y), egui::Align2::LEFT_CENTER, name, medium(16.0), p.text);
            if r.clicked() {
                self.tab = tab;
            }
            ui.add_space(4.0);
        }
    }

    fn settings(&mut self, ui: &mut Ui) {
        let p = self.pal();
        let (mut restyle, mut changed) = (false, false);
        card(ui, p, "Aussehen", |ui| {
            ui.horizontal(|ui| {
                for (mode, name) in [(ThemeMode::System, "Wie System"), (ThemeMode::Dark, "Dunkel"), (ThemeMode::Light, "Hell")] {
                    restyle |= ui.selectable_value(&mut self.data.theme, mode, name).changed();
                }
            });
            ui.add_space(8.0);
            label(ui, "Akzentfarbe (färbt auch das Logo)", regular(13.0), p.muted);
            ui.horizontal(|ui| {
                for hex in theme::ACCENTS {
                    let color = theme::parse_hex(hex).unwrap_or(theme::ACCENT);
                    let (rect, r) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
                    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, hex));
                    ui.painter().circle_filled(rect.center(), 11.0, color);
                    if self.data.accent == hex || r.hovered() || r.has_focus() {
                        ui.painter().circle_stroke(rect.center(), 14.0, Stroke::new(1.5, p.text));
                    }
                    if r.clicked() {
                        self.data.accent = hex.into();
                        restyle = true;
                    }
                }
            });
        });
        let today = chrono::Local::now().date_naive();
        card(ui, p, "Logo", |ui| {
            self.brand(ui, ui.available_width().min(320.0));
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                let auto = format!("Automatisch ({})", season::automatic(today).name());
                changed |= ui.selectable_value(&mut self.data.logo, "auto".to_string(), auto).changed();
                for logo in season::Logo::ALL {
                    changed |= ui.selectable_value(&mut self.data.logo, logo.id().to_string(), logo.name()).changed();
                }
            });
        });
        card(ui, p, "Bewegung", |ui| {
            ui.horizontal(|ui| {
                for (value, name) in [(Motion::Full, "Alle"), (Motion::Reduced, "Reduziert"), (Motion::Off, "Aus")] {
                    restyle |= ui.selectable_value(&mut self.data.motion, value, name).changed();
                }
            });
            if self.system_reduced {
                label(ui, "Dein System wünscht weniger Bewegung; daran hält sich die App.", regular(12.0), p.muted);
            }
        });
        card(ui, p, "Schlaf-Timer", |ui| {
            ui.horizontal_wrapped(|ui| {
                for minutes in [15u64, 30, 60, 90] {
                    if ui.button(format!("{minutes} Min.")).clicked() {
                        self.engine.model().sleep_until = Some(Instant::now() + Duration::from_secs(minutes * 60));
                    }
                }
                if self.sleep_until.is_some() && ui.button("Aus").clicked() {
                    self.engine.model().sleep_until = None;
                }
            });
            if let Some(end) = self.sleep_until {
                let left = end.saturating_duration_since(Instant::now()).as_secs().div_ceil(60);
                label(ui, format!("Stoppt in {left} Min."), medium(13.0), self.accent);
            }
        });
        #[cfg(not(target_os = "android"))]
        card(ui, p, "Fenster und Start", |ui| {
            changed |= ui.checkbox(&mut self.data.background, "Beim Schließen weiterspielen (im Hintergrund)").changed();
            label(ui, "Ganz beenden: Menü des Symbols im Infobereich oder Mediensteuerung. Ohne laufende Musik schließt das Fenster die App.", regular(12.0), p.muted);
            if ui.checkbox(&mut self.data.autostart, "Beim Anmelden starten").changed() {
                if let Err(e) = platform::set_autostart(self.data.autostart) {
                    self.data.autostart = !self.data.autostart;
                    self.engine.toast(format!("Autostart nicht möglich: {e}"));
                }
                changed = true;
            }
            if ui.button("App ganz beenden").clicked() {
                platform::quit();
            }
        });
        card(ui, p, "Verbindung", |ui| {
            let flipped = ui.checkbox(&mut self.data.preconnect, "Schon beim Start verbinden").changed();
            label(ui, "Lädt auch ohne Ton dauerhaft den Stream, bei 192 kbit/s etwa 86 MB pro Stunde.", regular(12.0), p.muted);
            if flipped {
                if self.data.preconnect {
                    if self.engine.player.state() == State::Stopped {
                        self.engine.player.connect();
                    }
                } else if !self.engine.player.audible() {
                    self.engine.player.disconnect();
                }
                changed = true;
            }
        });
        card(ui, p, "Updates", |ui| {
            label(ui, format!("Installiert: {}", crate::core::update::VERSION), regular(14.0), p.muted);
            changed |= ui.checkbox(&mut self.data.auto_update, "Neue Versionen automatisch installieren").changed();
            label(ui, if crate::core::update::SILENT { "Geladen und installiert wird im Hintergrund, sobald nichts läuft. Das DEB fragt nach dem Passwort." } else { "Android lädt nur herunter, installiert wird mit einem Tipp. Das DEB fragt nach dem Passwort." }, regular(12.0), p.muted);
            if ui.button("Nach Updates suchen").clicked() {
                self.engine.check_update(true);
            }
            let status = self.engine.model().update_status.clone();
            if !status.is_empty() {
                label(ui, status, regular(12.0), p.muted);
            }
            if crate::core::update::wanted().is_none() && ui.button("Download-Seite öffnen").clicked() {
                crate::platform::open_url(crate::core::update::RELEASES, || {});
            }
        });
        self.notify_settings(ui);
        if restyle || changed {
            self.save_soon();
        }
        if restyle {
            self.restyle(ui.ctx());
        }
    }
}
