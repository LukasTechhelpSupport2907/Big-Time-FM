//! Sendeplan, Titel, Klang und Bausteine der Radio-Seite.
use super::*;

impl App {
    /// Alle Sendungen mit Beginn und Ende, zeitlich sortiert, ab jetzt.
    pub(super) fn upcoming(&self) -> Vec<(NaiveDateTime, NaiveDateTime, &Show)> {
        let now = chrono::Local::now().naive_local();
        let mut list: Vec<_> = self
            .days
            .iter()
            .filter_map(|d| Some((date_of(&d.label)?, d)))
            .flat_map(|(date, d)| {
                d.shows.iter().map(move |s| {
                    let start = date.and_time(s.start);
                    let mut end = date.and_time(s.end);
                    if end <= start {
                        end += chrono::Duration::days(1);
                    }
                    (start, end, s)
                })
            })
            .filter(|(_, end, _)| *end > now)
            .collect();
        list.sort_by_key(|(start, ..)| *start);
        list
    }

    /// Echte Trackliste des Senders.
    pub(super) fn tracklist(&mut self, ui: &mut Ui, limit: usize, needle: &str) {
        let p = self.pal();
        let mut any = false;
        let mut copy = None;
        let hits = self.tracks.iter().filter(|t| format!("{} {}", t.artist, t.title).to_lowercase().contains(needle));
        for t in hits.take(limit) {
            any = true;
            ui.horizontal(|ui| {
                ui.allocate_ui_with_layout(vec2(52.0, 24.0), Layout::left_to_right(Align::Center), |ui| {
                    ui.set_width(52.0);
                    label(ui, t.time.get(..5).unwrap_or(&t.time), regular(12.0), p.muted);
                });
                let full = format!("{} - {}", t.artist, t.title);
                let button = egui::Button::new(egui::RichText::new(&full).font(regular(14.0))).frame(false).truncate();
                if ui.add(button).on_hover_text("Kopieren").clicked() {
                    copy = Some(full);
                }
            });
        }
        if !any {
            let text = if self.tracks.is_empty() { "Trackliste gerade nicht verfügbar." } else { "Keine Treffer." };
            label(ui, text, regular(13.0), p.muted);
        }
        if let Some(text) = copy {
            ui.ctx().copy_text(text);
            self.engine.toast("Titel kopiert");
        }
    }

    pub(super) fn meter(&self, ui: &mut Ui, height: f32) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
        let step = rect.width() / self.levels.len() as f32;
        for (i, level) in self.levels.iter().enumerate() {
            let h = 3.0 + level * (height - 3.0);
            let x = rect.left() + i as f32 * step;
            let bar = Rect::from_min_max(pos2(x, rect.bottom() - h), pos2(x + (step - 3.0).max(1.0), rect.bottom()));
            let color = if *level > 0.0 { self.accent.gamma_multiply(0.55 + 0.45 * level) } else { self.pal().raised };
            ui.painter().rect_filled(bar, 2.0, color);
        }
    }

    pub(super) fn cover(&self, ui: &mut Ui, side: f32) {
        let p = self.pal();
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(side), Sense::hover());
        match &self.cover {
            Some(cover) => {
                let s = cover.resolution_vec2();
                let fit = Rect::from_center_size(rect.center(), s * (side / s.x).min(side / s.y));
                let t = if self.motion() != Motion::Off { ease(self.cover_since, 0.6) } else { 1.0 };
                ui.painter().rect_filled(fit, 10.0, p.raised);
                egui::Image::from_texture((cover.id(), s))
                    .corner_radius(10.0)
                    .tint(Color32::WHITE.gamma_multiply(t))
                    .paint_at(ui, fit);
            }
            None => {
                ui.painter().rect_filled(rect, 10.0, p.raised);
                icons::draw(ui.painter(), Icon::Radio, rect.center(), p.muted);
            }
        }
    }

    pub(super) fn on_air(&self, ui: &mut Ui) {
        let p = self.pal();
        let now = chrono::Local::now().naive_local();
        let list = self.upcoming();
        let live = list.iter().find(|(start, ..)| *start <= now);
        let station_live = self.status.as_ref().is_some_and(|s| s.live);
        card(ui, p, if live.is_some() || station_live { "Jetzt auf Sendung" } else { "Als Nächstes" }, |ui| {
            self.moderator(ui);
            // Live ohne Eintrag im Plan: keine spätere Sendung als laufend ausgeben, sie steht unter „Demnächst“
            if live.is_none() && station_live {
                return;
            }
            let Some((start, end, show)) = live.or(list.first()) else {
                let text = if self.days.is_empty() { "Sendeplan wird geladen …" } else { "Gerade ist keine Sendung eingetragen." };
                label(ui, text, regular(14.0), p.muted);
                return;
            };
            label(ui, &show.title, display(22.0), p.text);
            let meta = format!("mit {}  ·  {} Uhr  ·  {}", show.host, show.time_text(), show.genre);
            label(ui, meta.trim_end_matches([' ', '·']), regular(13.0), p.muted);
            ui.add_space(8.0);
            if *start <= now {
                let done = (now - *start).num_seconds() as f32 / (*end - *start).num_seconds().max(1) as f32;
                ui.add(egui::ProgressBar::new(done).desired_height(6.0).fill(self.accent));
                label(ui, format!("noch {}", duration_text((*end - now).num_minutes())), regular(12.0), p.muted);
            } else {
                label(ui, format!("beginnt in {}", duration_text((*start - now).num_minutes())), medium(13.0), self.accent);
            }
        });
    }

    pub(super) fn next_shows(&self, ui: &mut Ui) {
        let p = self.pal();
        let now = chrono::Local::now().naive_local();
        card(ui, p, "Demnächst", |ui| {
            let next: Vec<_> = self.upcoming().into_iter().filter(|(start, ..)| *start > now).take(4).collect();
            if next.is_empty() {
                label(ui, "Noch nichts Weiteres eingetragen.", regular(13.0), p.muted);
            }
            for (start, _, show) in next {
                let day = WEEKDAYS[start.weekday().num_days_from_monday() as usize];
                line(ui, &show.title, medium(14.0), p.text);
                line(ui, format!("{day} {}  ·  mit {}", start.format("%d.%m. %H:%M"), show.host), regular(12.0), p.muted);
                ui.add_space(4.0);
            }
            if ui.button("Ganzer Sendeplan").clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique("zum_plan"), true));
            }
        });
    }




    pub(super) fn schedule(&mut self, ui: &mut Ui) {
        let p = self.pal();
        ui.horizontal_wrapped(|ui| {
            for (i, day) in self.days.iter().enumerate() {
                let Some(d) = date_of(&day.label) else { continue };
                let w = WEEKDAYS[d.weekday().num_days_from_monday() as usize];
                let text = format!("{w} {}  ({})", d.format("%d.%m."), day.shows.len());
                if ui.selectable_label(self.day == i, text).clicked() {
                    self.day = i;
                }
            }
            if ui.button("Neu laden").clicked() {
                self.engine.refresh();
                self.engine.toast("Sendeplan wird neu geladen");
            }
        });
        ui.add_space(12.0);
        if let Some(e) = &self.schedule_error {
            label(ui, e, regular(13.0), self.accent);
        }
        let Some(day) = self.days.get(self.day) else {
            if self.schedule_error.is_none() {
                label(ui, "Sendeplan wird geladen …", regular(14.0), p.muted);
            } else if ui.button("Sendeplan im Browser öffnen").clicked() {
                self.open(ui, "/sendeplan");
            }
            return;
        };
        if day.shows.is_empty() {
            card(ui, p, "", |ui| label(ui, "Für diesen Tag ist noch keine Sendung eingetragen.", regular(14.0), p.muted));
        }
        let now = chrono::Local::now();
        let today = date_of(&day.label) == Some(now.date_naive());
        for show in &day.shows {
            let live = today && show.is_on(now.time());
            let past = today && !live && show.start < now.time();
            let head = if live { "Läuft gerade" } else if past { "Vorbei" } else { "" };
            card(ui, p, head, |ui| {
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(vec2(105.0, 40.0), Layout::top_down(Align::LEFT), |ui| {
                        ui.set_width(105.0);
                        label(ui, show.time_text(), medium(14.0), if live { self.accent } else { p.text });
                    });
                    ui.vertical(|ui| {
                        label(ui, &show.title, display(21.0), if past { p.muted } else { p.text });
                        label(ui, format!("mit {}  ·  {}", show.host, show.genre).trim_end_matches([' ', '·']), regular(13.0), p.muted);
                    });
                });
            });
        }
    }

    pub(super) fn history(&mut self, ui: &mut Ui) {
        let p = self.pal();
        ui.horizontal(|ui| {
            self.search_field(ui);
            if !self.data.history.is_empty() && ui.button("Verlauf leeren").clicked() {
                self.data.history.clear();
                let mut m = self.engine.model();
                m.data.history.clear();
                Engine::save_soon(&mut m);
            }
        });
        ui.add_space(12.0);
        let needle = self.search.to_lowercase();
        card(ui, p, "Trackliste des Senders", |ui| self.tracklist(ui, 20, &needle));
        if self.data.history.is_empty() {
            card(ui, p, "Von dir gehört", |ui| label(ui, "Hier erscheinen die Titel, die während deines Hörens liefen.", regular(14.0), p.muted));
            return;
        }
        card(ui, p, "Von dir gehört", |ui| {
            let mut any = false;
            for entry in self.data.history.iter().filter(|e| e.title.to_lowercase().contains(&needle)) {
                any = true;
                ui.horizontal(|ui| {
                    ui.allocate_ui_with_layout(vec2(95.0, 24.0), Layout::left_to_right(Align::Center), |ui| {
                        ui.set_width(95.0);
                        label(ui, &entry.time, regular(12.0), p.muted);
                    });
                    let title = egui::RichText::new(&entry.title).font(regular(15.0));
                    if ui.add(egui::Button::new(title).frame(false).truncate()).clicked() {
                        ui.ctx().copy_text(entry.title.clone());
                        self.engine.toast("Titel kopiert");
                    }
                });
            }
            if !any {
                label(ui, "Keine Treffer.", regular(14.0), p.muted);
            }
        });
    }

    pub(super) fn sound(&mut self, ui: &mut Ui) {
        let p = self.pal();
        let mut changed = false;
        card(ui, p, "Spektrum", |ui| self.meter(ui, 90.0));
        card(ui, p, "Equalizer (dB)", |ui| {
            ui.horizontal_wrapped(|ui| {
                let presets: [(&str, [f32; 6]); 5] = [
                    ("Neutral", [0.0; 6]),
                    ("Bass", [7.0, 5.0, 1.0, 0.0, 0.0, 1.0]),
                    ("Party", [6.0, 3.0, -1.0, 0.0, 3.0, 4.0]),
                    ("Stimme", [-4.0, -2.0, 2.0, 4.0, 3.0, 0.0]),
                    ("Höhen", [0.0, 0.0, 0.0, 1.0, 4.0, 6.0]),
                ];
                for (name, values) in presets {
                    if ui.selectable_label(self.data.eq == values, name).clicked() {
                        self.data.eq = values;
                        changed = true;
                    }
                }
            });
            ui.add_space(12.0);
            let column = ui.available_width() / 6.0;
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for (i, name) in EQ_NAMES.iter().enumerate() {
                    ui.allocate_ui_with_layout(vec2(column, 210.0), Layout::top_down(Align::Center), |ui| {
                        ui.set_width(column);
                        label(ui, format!("{:+.0}", self.data.eq[i]), medium(12.0), p.text);
                        ui.spacing_mut().slider_width = 160.0;
                        // Regler gleiten beim Wechsel der Vorlage an ihren Platz
                        let id = egui::Id::unique(("eq", i));
                        let mut value = ui.ctx().animate_value_with_time(id, self.data.eq[i], self.anim(0.18));
                        let slider = egui::Slider::new(&mut value, -EQ_RANGE..=EQ_RANGE).vertical().show_value(false).step_by(1.0);
                        let moved = ui.horizontal(|ui| {
                            ui.add_space(((column - ui.spacing().interact_size.y) / 2.0).max(0.0));
                            ui.add(slider)
                        });
                        let step = super::chrome::slider_keys(&moved.inner, true);
                        if step != 0.0 {
                            self.data.eq[i] = (self.data.eq[i].round() + step).clamp(-EQ_RANGE, EQ_RANGE);
                            changed = true;
                        } else if moved.inner.changed() && (moved.inner.dragged() || moved.inner.clicked()) {
                            self.data.eq[i] = value;
                            changed = true;
                        }
                        label(ui, *name, regular(12.0), p.muted);
                    });
                }
            });
        });
        card(ui, p, "Mehr Lautstärke", |ui| {
            ui.spacing_mut().slider_width = (ui.available_width() - 80.0).max(120.0);
            let before = self.data.boost.round();
            ui.horizontal(|ui| {
                // Ohne Zahlenfeld: das wäre am Fernseher eine eigene Station mit Tastatur
                let slider = egui::Slider::new(&mut self.data.boost, 0.0..=EQ_RANGE).step_by(1.0).show_value(false);
                let r = ui.add(slider);
                let step = super::chrome::slider_keys(&r, false);
                if step != 0.0 {
                    self.data.boost = (before + step).clamp(0.0, EQ_RANGE);
                }
                changed |= r.changed() || step != 0.0;
                label(ui, format!("{:.0} dB", self.data.boost), medium(13.0), p.text);
            });
            label(ui, "Hebt leise Wiedergabe an. Ein Begrenzer verhindert hartes Übersteuern, hohe Werte klingen aber gepresster.", regular(12.0), p.muted);
        });
        if changed {
            self.engine.player.sound.set(self.data.eq, self.data.boost);
            self.save_soon();
        }
    }

}
