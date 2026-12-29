//! „Vom Sender“: die Unterseiten der Webseite, in der App dargestellt.
use super::*;
use crate::core::site::Block;

const PAGES: [(&str, &str); 9] = [
    ("Karriere", "/karriere"),
    ("Junior", "/junior/sendeplan.php"),
    ("Discordalarm", "/discordalarm"),
    ("Livecam", "/livecam"),
    ("Musikbot", "/musikbot"),
    ("Wunschbox", "/wunschbox"),
    ("Downloads", "/mediadownloads"),
    ("Impressum", "/impressum"),
    ("Datenschutz", "/datenschutz"),
];

const ELSEWHERE: [(&str, &str); 8] = [
    ("Discord", "/discord"),
    ("Merch", "https://merch.bigtimefm.de"),
    ("Mobile Seite", "/mobile"),
    ("radio.de", "/radiode"),
    ("TuneIn", "/tunein"),
    ("Phonostar", "/phonostar"),
    ("Alexa", "/alexa"),
    ("Apple Music", "/applemusic"),
];

impl App {
    pub(super) fn web(&mut self, ui: &mut Ui) {
        let p = self.pal();
        let path = PAGES[self.web_page.min(PAGES.len() - 1)].1;
        self.engine.open_page(path);
        card(ui, p, "Vom Sender", |ui| {
            ui.horizontal_wrapped(|ui| {
                for (i, (name, _)) in PAGES.iter().enumerate() {
                    if ui.selectable_label(i == self.web_page, egui::RichText::new(*name).font(medium(14.0))).clicked() {
                        self.web_page = i;
                    }
                }
            });
        });
        let junior = path.starts_with("/junior");
        if junior {
            self.junior(ui);
        }
        let blocks = self.engine.model().pages.get(path).map(|x| x.1.clone()).unwrap_or_default();
        card(ui, p, if junior { "Sendeplan Junior" } else { "" }, |ui| {
            if blocks.is_empty() {
                label(ui, "Wird geladen …", regular(14.0), p.muted);
            }
            for block in &blocks {
                match block {
                    Block::Heading(t) => {
                        ui.add_space(6.0);
                        label(ui, t.as_str(), display(19.0), p.text);
                    }
                    Block::Text(t) => label(ui, t.as_str(), regular(14.0), p.muted),
                    Block::Bullet(t) => label(ui, format!("•  {t}"), regular(14.0), p.text),
                    Block::Link(name, url) => {
                        if ui.button(egui::RichText::new(name).font(medium(13.0))).clicked() {
                            self.open(ui, url);
                        }
                    }
                }
            }
            ui.add_space(8.0);
            self.link_row(ui, &[("Im Browser ansehen", if junior { "/junior" } else { path })]);
        });
        card(ui, p, "Außerdem", |ui| self.link_row(ui, &ELSEWHERE));
    }

    fn junior(&mut self, ui: &mut Ui) {
        let p = self.pal();
        let status = self.engine.model().junior.clone();
        let playing = self.engine.on_junior() && self.engine.player.audible();
        card(ui, p, "BigTimeFM Junior", |ui| {
            label(ui, "Das offizielle Junior-Webradio zum BigTimeFM, für junge Interessierte.", regular(14.0), p.muted);
            if let Some(s) = &status {
                label(ui, s.song.as_str(), display(20.0), p.text);
                label(ui, format!("Am Mikro: {}", s.dj), regular(13.0), p.muted);
            }
            ui.add_space(8.0);
            let text = if playing { "Zurück zum Hauptprogramm" } else { "Junior anhören" };
            let button = egui::Button::new(egui::RichText::new(text).font(medium(14.0)).color(Color32::WHITE)).fill(self.accent);
            if ui.add(button).clicked() {
                self.engine.play_junior(!playing);
            }
        });
    }
}
