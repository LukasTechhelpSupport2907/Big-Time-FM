//! Rahmen um die Seiten: Start-Animation, Leisten, Uhr, Logo, Hintergrund.
use super::*;

impl App {
    fn accent_rgb(&self) -> [u8; 3] {
        [self.accent.r(), self.accent.g(), self.accent.b()]
    }

    pub(super) fn logo_texture(&mut self, ctx: &egui::Context) -> egui::TextureHandle {
        let kind = season::chosen(&self.data.logo, chrono::Local::now().date_naive());
        let key = (kind, self.dark, self.accent);
        match &self.logo {
            Some((k, t)) if *k == key => t.clone(),
            _ => {
                let t = texture(ctx, "logo", &logo::compose(kind, self.dark, self.accent_rgb()));
                self.logo = Some((key, t.clone()));
                t
            }
        }
    }

    /// Logo in `width`; atmet leicht, solange Musik läuft.
    pub(super) fn brand(&mut self, ui: &mut Ui, width: f32) {
        let tex = self.logo_texture(ui.ctx());
        let size = tex.resolution_vec2();
        let (rect, r) = ui.allocate_exact_size(vec2(width, width * size.y / size.x), Sense::hover());
        let mut grow = 0.0;
        if self.lively() {
            if self.playing() {
                grow = 0.012 * (ui.input(|i| i.time) as f32 * 2.0).sin();
            }
            grow += 0.03 * ui.ctx().animate_bool_with_time(r.id, r.hovered(), 0.2);
        }
        let fit = Rect::from_center_size(rect.center(), rect.size() * (1.0 + grow));
        egui::Image::from_texture((tex.id(), size)).paint_at(ui, fit);
    }

    pub(super) fn clock(&self, ui: &mut Ui, big: bool) {
        let p = self.pal();
        // Ortszeit des Geräts, Sommer- und Winterzeit inklusive
        let now = chrono::Local::now();
        let date = format!("{}, {}", WEEKDAYS[now.weekday().num_days_from_monday() as usize], now.format("%d.%m.%Y"));
        let size = if big { 30.0 } else { 18.0 };
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.add(egui::Label::new(egui::RichText::new(now.format("%H:%M:%S").to_string()).font(display(size)).color(p.text)).extend());
            ui.add(egui::Label::new(egui::RichText::new(date).font(regular(11.0)).color(p.muted)).extend());
        });
    }

    fn navigation(&mut self, ui: &mut Ui, vertical: bool, labels: bool) {
        let p = self.pal();
        let marker = ui.painter().add(egui::Shape::Noop);
        let narrow = [TABS[0], TABS[1], TABS[4], TABS[5], (Tab::More, "Mehr", Icon::Sliders)];
        let items: &[(Tab, &str, Icon)] = if vertical { &TABS } else { &narrow };
        let width = ui.available_width() / items.len() as f32 - 6.0;
        let hidden = !matches!(self.tab, Tab::Radio | Tab::Schedule | Tab::Team | Tab::Notices);
        for &(tab, name, icon) in items {
            let size = if vertical { vec2(ui.available_width(), 42.0) } else { vec2(width, 52.0) };
            let (rect, r) = ui.allocate_exact_size(size, Sense::click());
            r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
            let active = self.tab == tab || (!vertical && tab == Tab::More && hidden);
            let hover = ui.ctx().animate_bool_with_time(r.id, !active && (r.hovered() || r.has_focus()), self.anim(0.15));
            if hover > 0.0 {
                ui.painter().rect_filled(rect, 12.0, p.card.gamma_multiply(hover));
            }
            if active {
                // Markierung gleitet zum gewählten Eintrag
                let time = self.anim(0.28);
                let x = ui.ctx().animate_value_with_time(egui::Id::unique(("nav_x", vertical)), rect.left(), time);
                let y = ui.ctx().animate_value_with_time(egui::Id::unique(("nav_y", vertical)), rect.top(), time);
                let at = Rect::from_min_size(pos2(x, y), rect.size());
                let edge = if vertical {
                    Rect::from_min_size(pos2(at.left(), at.top() + 9.0), vec2(3.5, at.height() - 18.0))
                } else {
                    Rect::from_min_size(pos2(at.left() + at.width() * 0.3, at.bottom() - 3.5), vec2(at.width() * 0.4, 3.5))
                };
                ui.painter().set(marker, egui::Shape::Vec(vec![
                    egui::epaint::RectShape::filled(at, 12.0, p.raised).into(),
                    egui::epaint::RectShape::filled(edge, 2.0, self.accent).into(),
                ]));
            }
            let pressed = if r.is_pointer_button_down_on() { 1.0 } else { 0.0 };
            let color = if active || hover > 0.5 { p.text } else { p.muted };
            let icon_color = if active { self.accent } else { color };
            if vertical && labels {
                let shift = hover * 3.0 + pressed;
                icons::draw(ui.painter(), icon, pos2(rect.left() + 22.0 + shift, rect.center().y), icon_color);
                ui.painter().text(pos2(rect.left() + 44.0 + shift, rect.center().y), egui::Align2::LEFT_CENTER, name, medium(14.0), color);
            } else if vertical {
                icons::draw(ui.painter(), icon, rect.center() + vec2(0.0, pressed), icon_color);
            } else {
                icons::draw(ui.painter(), icon, pos2(rect.center().x, rect.top() + 18.0 - hover * 2.0 + pressed), icon_color);
                ui.painter().text(pos2(rect.center().x, rect.bottom() - 12.0), egui::Align2::CENTER_CENTER, name, medium(10.5), color);
            }
            let r = r.on_hover_cursor(egui::CursorIcon::PointingHand);
            let r = if vertical && !labels { r.on_hover_text(name) } else { r };
            if r.clicked() {
                self.tab = tab;
            }
        }
    }

    pub(super) fn play_button(&self, ui: &mut Ui, diameter: f32) {
        let (rect, r) = ui.allocate_exact_size(Vec2::splat(diameter), Sense::click());
        let on = self.engine.player.audible();
        if ui.ctx().data_mut(|d| d.remove_temp::<bool>(egui::Id::unique("fokus_play"))).is_some() {
            r.request_focus();
        }
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, if on { "Pause" } else { "Abspielen" }));
        let p = ui.painter();
        let c = rect.center();
        let hover = ui.ctx().animate_bool_with_time(r.id, r.hovered() || r.has_focus(), self.anim(0.15));
        let pressed = if r.is_pointer_button_down_on() { 2.0 } else { 0.0 };
        let grow = diameter / 2.0 - 5.0 + 3.0 * hover - pressed;
        if self.lively() && self.playing() {
            let t = ui.input(|i| i.time) as f32;
            for offset in [0.0, 0.5] {
                let phase = (t * 0.6 + offset).fract();
                p.circle_stroke(c, grow + phase * 12.0, Stroke::new(1.5, self.accent.gamma_multiply(1.0 - phase)));
            }
        }
        p.circle_filled(c, grow, self.accent);
        // Dreieck und Pausenbalken gehen ineinander über
        let m = ui.ctx().animate_bool_with_time(r.id.with("form"), on, self.anim(0.22));
        let k = diameter / 54.0;
        let mix = |a: (f32, f32), b: (f32, f32)| c + vec2(a.0 + (b.0 - a.0) * m, a.1 + (b.1 - a.1) * m) * k;
        for quad in [
            [mix((-6.0, -10.0), (-8.0, -9.0)), mix((2.5, -5.0), (-3.0, -9.0)), mix((2.5, 5.0), (-3.0, 9.0)), mix((-6.0, 10.0), (-8.0, 9.0))],
            [mix((2.5, -5.0), (3.0, -9.0)), mix((11.0, 0.0), (8.0, -9.0)), mix((11.0, 0.0), (8.0, 9.0)), mix((2.5, 5.0), (3.0, 9.0))],
        ] {
            p.add(egui::Shape::convex_polygon(quad.to_vec(), Color32::WHITE, Stroke::NONE));
        }
        if r.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Leertaste").clicked() {
            self.toggle();
        }
    }

    /// Beendet Ton und Verbindung.
    fn stop_button(&self, ui: &mut Ui) {
        let (rect, r) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Stopp"));
        let p = self.pal();
        let hover = ui.ctx().animate_bool_with_time(r.id, r.hovered() || r.has_focus(), self.anim(0.15));
        ui.painter().circle(rect.center(), 15.0, p.raised.gamma_multiply(0.5 + 0.5 * hover), Stroke::new(1.0, p.line));
        ui.painter().rect_filled(Rect::from_center_size(rect.center(), Vec2::splat(10.0)), 2.0, p.text);
        if r.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Stopp: Verbindung trennen").clicked() {
            self.engine.player.stop(false);
        }
    }

    pub(super) fn status_text(&self) -> (&'static str, String) {
        match self.engine.player.state() {
            State::Stopped => ("Nicht verbunden", self.title.clone()),
            State::Connecting => ("Verbinde …", String::new()),
            State::Playing if self.engine.player.audible() => ("Du hörst live", self.title.clone()),
            State::Playing => ("Pause (verbunden)", self.title.clone()),
            State::Retrying => ("Neuer Versuch …", self.engine.player.error()),
        }
    }

    fn player_bar(&mut self, ui: &mut Ui) {
        let p = self.pal();
        let wide = ui.available_width() > 560.0;
        ui.horizontal_centered(|ui| {
            self.play_button(ui, 54.0);
            self.stop_button(ui);
            ui.add_space(6.0);
            let width = (ui.available_width() - if wide { 232.0 } else { 42.0 }).max(60.0);
            ui.allocate_ui_with_layout(vec2(width, 46.0), Layout::top_down(Align::LEFT), |ui| {
                ui.set_width(width);
                let (status, detail) = self.status_text();
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if self.playing() {
                        let (dot, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                        let t = ui.input(|i| i.time) as f32;
                        let a = if self.lively() { 0.55 + 0.45 * (t * 3.0).sin().abs() } else { 1.0 };
                        ui.painter().circle_filled(dot.center(), 4.0, self.accent.gamma_multiply(a));
                    }
                    line(ui, status, medium(14.0), p.text);
                });
                line(ui, detail, regular(13.0), p.muted);
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                // Auf dem Telefon regeln die Lautstärketasten
                if wide {
                    ui.spacing_mut().slider_width = 100.0;
                    let percent = format!("{:.0} %", self.data.volume * 100.0);
                    ui.allocate_ui_with_layout(vec2(40.0, 20.0), Layout::right_to_left(Align::Center), |ui| {
                        ui.set_width(40.0);
                        label(ui, percent, regular(12.0), p.muted);
                    });
                    let before = self.data.volume;
                    let slider = egui::Slider::new(&mut self.data.volume, 0.0..=1.0).show_value(false);
                    let r = ui.add(slider).on_hover_text("Lautstärke");
                    let step = slider_keys(&r, false);
                    if step != 0.0 {
                        self.data.volume = (before + step * 0.05).clamp(0.0, 1.0);
                    }
                    if r.changed() || step != 0.0 {
                        self.save_soon();
                    }
                }
                // Am Fernseher bestimmt das Gerät selbst, wo der Ton herauskommt
                if !cfg!(firetv) {
                    self.speaker_button(ui);
                }
            });
        });
    }

    /// Knopf unten im Player: über welches angeschlossene Gerät der Ton kommt.
    fn speaker_button(&mut self, ui: &mut Ui) {
        let p = self.pal();
        let (rect, r) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::click());
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Lautsprecher wählen"));
        let hover = ui.ctx().animate_bool_with_time(r.id, r.hovered() || r.has_focus(), self.anim(0.15));
        ui.painter().circle(rect.center(), 15.0, p.raised.gamma_multiply(0.5 + 0.5 * hover), Stroke::new(1.0, p.line));
        let color = if self.data.output_device.is_empty() { p.text } else { self.accent };
        icons::draw(ui.painter(), icons::Icon::Speaker, rect.center(), color);
        let r = r.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text("Lautsprecher wählen");

        egui::Popup::menu(&r).show(|ui| {
            ui.set_min_width(240.0);
            ui.set_max_width(320.0);
            // Liste im Hintergrund neu lesen, damit An- und Abstecken sichtbar wird
            if self.speakers_read.is_none_or(|t| t.elapsed() > Duration::from_secs(2)) {
                self.speakers_read = Some(Instant::now());
                let (list, ctx) = (self.speakers.clone(), ui.ctx().clone());
                std::thread::spawn(move || {
                    let found = crate::audio::player::output_devices();
                    *list.lock().unwrap() = Some(found);
                    ctx.request_repaint();
                });
            }
            ui.ctx().request_repaint_after(Duration::from_secs(2));
            label(ui, "Ton ausgeben über", medium(12.0), p.muted);
            let found = self.speakers.lock().unwrap().clone();
            let chosen = self.data.output_device.clone();
            let mut pick = None;
            if ui.selectable_label(chosen.is_empty(), "Standard des Systems").clicked() {
                pick = Some(String::new());
            }
            match &found {
                None => {
                    label(ui, "Suche Geräte …", regular(12.0), p.muted);
                }
                Some(names) => {
                    for name in names {
                        if ui.selectable_label(*name == chosen, name).clicked() {
                            pick = Some(name.clone());
                        }
                    }
                    if !chosen.is_empty() && !names.contains(&chosen) {
                        label(ui, format!("{chosen} ist nicht angeschlossen, Ton läuft über den Standard."), regular(12.0), p.muted);
                    }
                }
            }
            if let Some(name) = pick {
                self.data.output_device = name;
                self.save_soon();
            }
        });
    }

    /// Weiche Lichtflecken in der Akzentfarbe, die langsam wandern.
    fn background(&self, ui: &Ui) {
        let area = ui.max_rect();
        let t = if self.lively() { ui.input(|i| i.time) as f32 } else { 0.0 };
        let strength = if self.playing() { 0.10 } else { 0.06 };
        let mut mesh = egui::Mesh::default();
        for (x, y, r, speed) in [(0.85, 0.1, 0.55, 0.13), (0.1, 0.85, 0.45, 0.09)] {
            let c = area.min + vec2(area.width() * (x + 0.08 * (t * speed).sin()), area.height() * (y + 0.06 * (t * speed * 1.7).cos()));
            let radius = area.width().max(area.height()) * r;
            let start = mesh.vertices.len() as u32;
            mesh.colored_vertex(c, self.accent.gamma_multiply(strength));
            const N: u32 = 40;
            for i in 0..=N {
                let a = i as f32 / N as f32 * std::f32::consts::TAU;
                mesh.colored_vertex(c + radius * vec2(a.cos(), a.sin()), Color32::TRANSPARENT);
                if i > 0 {
                    mesh.add_triangle(start, start + i, start + i + 1);
                }
            }
        }
        ui.painter().add(mesh);
    }

    fn splash(&mut self, ui: &mut Ui) -> bool {
        let t = self.started.elapsed().as_secs_f32();
        let length = self.anim(1.5);
        if t >= length {
            return false;
        }
        let p = self.pal();
        let tex = self.logo_texture(ui.ctx());
        let area = ui.ctx().content_rect();
        let grow = ease(self.started, length * 0.7);
        let fade = ((length - t) / (length * 0.25)).min(1.0);
        let painter = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("start")));
        painter.rect_filled(area, 0.0, p.bg.gamma_multiply(fade));
        let w = area.width().min(420.0) * 0.8 * (0.8 + 0.2 * grow);
        let size = tex.resolution_vec2();
        let logo = Rect::from_center_size(area.center(), vec2(w, w * size.y / size.x));
        painter.image(tex.id(), logo, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE.gamma_multiply(fade * grow));
        let bar = w * 0.6 * ease(self.started, length);
        painter.rect_filled(Rect::from_center_size(pos2(area.center().x, logo.bottom() + 26.0), vec2(bar, 4.0)), 2.0, self.accent.gamma_multiply(fade));
        // Antippen überspringt
        if ui.input(|i| i.pointer.any_pressed()) {
            self.started -= Duration::from_secs(5);
        }
        true
    }

    /// Tasten von Fernbedienung und Tastatur (Fire TV, Android TV).
    fn remote_keys(&mut self, ui: &mut Ui, free: bool) {
        use egui::Key;
        let pressed = |keys: &[Key]| ui.input(|i| keys.iter().any(|k| i.key_pressed(*k)));
        if pressed(&[Key::MediaPlayPause]) {
            self.toggle();
        }
        if pressed(&[Key::MediaStop]) {
            self.engine.player.stop(false);
        }
        // Ohne ausgewählten Knopf landet der erste Druck auf dem Steuerkreuz auf „Abspielen“
        if cfg!(any(target_os = "android", firetv)) && free && pressed(&[Key::ArrowUp, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight, Key::Enter]) {
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique("fokus_play"), true));
        }
    }

    /// Deutlicher Rahmen um den gewählten Knopf, damit man ihn am Fernseher sieht.
    pub(super) fn focus_ring(&self, ui: &Ui) {
        if !cfg!(any(target_os = "android", firetv)) {
            return;
        }
        let ctx = ui.ctx();
        let Some(r) = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id)) else { return };
        #[cfg(firetv)]
        {
            // Fürs Protokoll: was ist gerade ausgewählt? Der Fernseher-Test liest das mit.
            let spot = (r.rect.center().x.round() as i32, r.rect.center().y.round() as i32);
            let key = egui::Id::unique("fokus_ort");
            if ctx.data(|d| d.get_temp::<(i32, i32)>(key)) != Some(spot) {
                ctx.data_mut(|d| d.insert_temp(key, spot));
                platform::tv_log(&format!("Fokus {} {}", spot.0, spot.1));
            }
        }
        let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("fokusrahmen"));
        ctx.layer_painter(layer).rect_stroke(r.rect.expand(3.0), 8.0, Stroke::new(2.5, self.accent), egui::StrokeKind::Outside);
    }

    pub(super) fn shell(&mut self, ui: &mut Ui) {
        let p = self.pal();
        // Zurück-Taste unter Android: erst zur Startseite, dann in den Hintergrund
        #[cfg(target_os = "android")]
        if ui.input(|i| i.key_pressed(egui::Key::BrowserBack)) {
            if self.tab == Tab::Radio {
                platform::background();
            } else {
                self.tab = Tab::Radio;
            }
        }
        // Fernseher: etwas kleiner zeichnen, Rand gegen abgeschnittene Kanten, „Abspielen“ vorausgewählt
        if cfg!(firetv) {
            ui.ctx().set_zoom_factor(0.85);
            let edge = || egui::Frame::new().fill(p.side);
            egui::Panel::top("rand_oben").exact_size(14.0).show_separator_line(false).frame(edge()).show(ui, |_| {});
            egui::Panel::bottom("rand_unten").exact_size(14.0).show_separator_line(false).frame(edge()).show(ui, |_| {});
            egui::Panel::left("rand_links").exact_size(22.0).resizable(false).show_separator_line(false).frame(edge()).show(ui, |_| {});
            egui::Panel::right("rand_rechts").exact_size(22.0).resizable(false).show_separator_line(false).frame(edge()).show(ui, |_| {});
            let first = egui::Id::unique("erster_fokus");
            if ui.ctx().data_mut(|d| d.get_temp::<bool>(first)).is_none() {
                ui.ctx().data_mut(|d| {
                    d.insert_temp(first, true);
                    d.insert_temp(egui::Id::unique("fokus_play"), true);
                });
            }
        }
        let free = ui.ctx().memory(|m| m.focused().is_none());
        self.remote_keys(ui, free);
        if free && ui.input(|i| i.key_pressed(egui::Key::Space)) {
            self.toggle();
        }
        if ui.ctx().data_mut(|d| d.remove_temp::<bool>(egui::Id::unique("zum_plan"))).is_some() {
            self.tab = Tab::Schedule;
        }
        let margin = |x, y| egui::Frame::new().inner_margin(egui::Margin::symmetric(x, y));
        #[cfg(target_os = "android")]
        let (top, bottom) = {
            let ppp = ui.ctx().pixels_per_point();
            (platform::INSET_TOP.load(Ordering::Relaxed) as f32 / ppp, platform::INSET_BOTTOM.load(Ordering::Relaxed) as f32 / ppp)
        };
        #[cfg(not(target_os = "android"))]
        let (top, bottom) = (0.0f32, 0.0f32);
        let width = ui.ctx().content_rect().width();
        let sidebar = width >= 760.0;

        if !sidebar {
            egui::Panel::bottom("reiter").frame(margin(8, 4).fill(p.side)).show(ui, |ui| {
                ui.horizontal(|ui| self.navigation(ui, false, true));
                ui.add_space(bottom);
            });
        }
        egui::Panel::bottom("player").exact_size(82.0).frame(margin(16, 0).fill(p.card)).show(ui, |ui| self.player_bar(ui));
        if sidebar {
            let open = self.data.sidebar_open && width >= 900.0;
            let wanted = ui.ctx().animate_value_with_time(egui::Id::unique("leiste"), if open { 196.0 } else { 74.0 }, self.anim(0.3));
            egui::Panel::left("seite").exact_size(wanted).resizable(false).frame(margin(12, 16).fill(p.side)).show(ui, |ui| {
                ui.set_clip_rect(ui.max_rect().expand(4.0));
                let labels = wanted > 150.0;
                if labels {
                    self.brand(ui, ui.available_width());
                } else {
                    // Schmal: nur das Kabel aus dem Logo
                    let tex = self.logo_texture(ui.ctx());
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
                    let part = Rect::from_min_max(pos2(0.72, 0.0), pos2(1.0, 1.0));
                    ui.painter().image(tex.id(), Rect::from_center_size(r.center(), vec2(40.0, 44.0)), part, Color32::WHITE);
                }
                ui.add_space(14.0);
                self.navigation(ui, true, labels);
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    if width >= 900.0 && ui.button(if open { "‹ Einklappen" } else { "›" }).clicked() {
                        self.data.sidebar_open = !self.data.sidebar_open;
                        self.save_soon();
                    }
                    ui.add_space(8.0);
                    if labels {
                        self.clock(ui, true);
                    } else {
                        line(ui, chrono::Local::now().format("%H:%M").to_string(), display(17.0), p.text);
                    }
                });
            });
        } else {
            egui::Panel::top("kopf").frame(margin(14, 8).fill(p.side)).show(ui, |ui| {
                ui.add_space(top);
                ui.horizontal(|ui| {
                    self.brand(ui, 150.0);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| self.clock(ui, false));
                });
            });
        }
        egui::CentralPanel::default().frame(margin(if sidebar { 20 } else { 12 }, 14).fill(p.bg)).show(ui, |ui| {
            self.background(ui);
            // je Reiter eigene Scrollposition
            if self.shown_tab != self.tab {
                self.shown_tab = self.tab;
                self.tab_since = Instant::now();
            }
            let enter = self.eased(self.tab_since, 0.35);
            let theme = self.eased(self.theme_since, 0.35);
            ui.set_opacity(enter * (0.3 + 0.7 * theme));
            ui.add_space((1.0 - enter) * 18.0);
            egui::ScrollArea::vertical().id_salt(self.tab as u8).auto_shrink(false).show(ui, |ui| {
                self.page(ui);
                follow_focus(ui);
            });
        });
        self.toast(ui);
        self.splash(ui);
    }

    fn toast(&mut self, ui: &mut Ui) {
        let Some((text, since)) = self.engine.model().toast.clone() else { return };
        if since.elapsed() > Duration::from_millis(2500) {
            self.engine.model().toast = None;
            return;
        }
        let rise = (1.0 - self.eased(since, 0.25)) * 30.0;
        egui::Area::new(egui::Id::unique("hinweis")).anchor(egui::Align2::CENTER_BOTTOM, vec2(0.0, -150.0 + rise)).show(ui.ctx(), |ui| {
            egui::Frame::popup(ui.style()).corner_radius(10.0).inner_margin(12.0).show(ui, |ui| {
                ui.set_max_width(ui.ctx().content_rect().width() - 60.0);
                ui.add(egui::Label::new(egui::RichText::new(text).font(medium(13.0))).wrap());
            });
        });
    }
}

/// Fernbedienung: Die Seite folgt der Auswahl. Ohne das wandert der gewählte Knopf unten
/// aus dem Bild und es sieht aus, als ginge nichts mehr. Bleibt die Auswahl bei Hoch oder
/// Runter stehen, wird geblättert, damit man auch Text ohne Knöpfe erreicht.
fn follow_focus(ui: &mut Ui) {
    if !cfg!(any(target_os = "android", firetv)) {
        return;
    }
    let ctx = ui.ctx().clone();
    let focused = ctx.memory(|m| m.focused());
    let last_key = egui::Id::unique("fokus_zuletzt");
    let last: Option<Option<egui::Id>> = ctx.data(|d| d.get_temp(last_key));
    ctx.data_mut(|d| d.insert_temp(last_key, focused));
    let wait_key = egui::Id::unique("fokus_blaettern");
    if focused != last.flatten() {
        ctx.data_mut(|d| d.remove_temp::<(f32, u8)>(wait_key));
        // Nur abgeschnittene Knöpfe liegen im Rollbereich außerhalb des Bildes
        if let Some(r) = focused.and_then(|id| ctx.read_response(id))
            && !r.interact_rect.expand(1.0).contains_rect(r.rect)
        {
            ui.scroll_to_rect(r.rect.expand(40.0), None);
            ctx.request_repaint();
        }
        return;
    }
    // Die neue Auswahl steht erst im nächsten Bild fest: kurz abwarten
    if let Some((step, frames)) = ctx.data(|d| d.get_temp::<(f32, u8)>(wait_key)) {
        if frames == 0 {
            ctx.data_mut(|d| d.remove_temp::<(f32, u8)>(wait_key));
            ui.scroll_with_delta(vec2(0.0, step));
        } else {
            ctx.data_mut(|d| d.insert_temp(wait_key, (step, frames - 1)));
        }
        ctx.request_repaint();
    }
    let (up, down) = ui.input(|i| (i.key_pressed(egui::Key::ArrowUp), i.key_pressed(egui::Key::ArrowDown)));
    let on_slider = ctx.data(|d| d.get_temp::<u64>(egui::Id::unique("regler_aktiv"))) == Some(ctx.cumulative_pass_nr());
    if (up || down) && !on_slider {
        let step: f32 = if up { 220.0 } else { -220.0 };
        ctx.data_mut(|d| d.insert_temp(wait_key, (step, 1u8)));
        ctx.request_repaint();
    }
}

/// Pfeiltasten auf einem Regler: +1, -1 oder 0. Die eingebauten Schritte von egui sind so
/// fein, dass sie beim Runden wieder verschwinden; mit der Fernbedienung ginge nichts voran.
pub(super) fn slider_keys(r: &egui::Response, vertical: bool) -> f32 {
    if !r.has_focus() {
        return 0.0;
    }
    // Hoch/Runter verstellt hier den Regler, dann darf die Seite nicht blättern
    if vertical {
        let pass = r.ctx.cumulative_pass_nr();
        r.ctx.data_mut(|d| d.insert_temp(egui::Id::unique("regler_aktiv"), pass));
    }
    let (more, less) = if vertical { (egui::Key::ArrowUp, egui::Key::ArrowDown) } else { (egui::Key::ArrowRight, egui::Key::ArrowLeft) };
    r.ctx.input(|i| i.num_presses(more) as f32 - i.num_presses(less) as f32)
}

impl super::App {
    /// Der Spruch passt zum selben Anlass wie das Logo.
    pub(super) fn slogan(&self) -> &'static str {
        season::chosen(&self.data.logo, chrono::Local::now().date_naive()).slogan()
    }
}
