//! Farben und Schriften. Hier wird das Aussehen angepasst.
use eframe::egui::{self, Color32, FontData, FontDefinitions, FontFamily, FontId, Stroke};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub side: Color32,
    pub card: Color32,
    pub raised: Color32,
    pub line: Color32,
    pub text: Color32,
    pub muted: Color32,
}

const fn rgb(n: u32) -> Color32 {
    Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}

pub const DARK: Palette = Palette {
    bg: rgb(0x111114), side: rgb(0x0b0b0d), card: rgb(0x1a1a1f), raised: rgb(0x26262d),
    line: rgb(0x2b2b32), text: rgb(0xf3f1ec), muted: rgb(0x9d9a96),
};
pub const LIGHT: Palette = Palette {
    bg: rgb(0xf4f2ee), side: rgb(0xebe8e2), card: rgb(0xffffff), raised: rgb(0xe7e3dc),
    line: rgb(0xddd8d0), text: rgb(0x17161a), muted: rgb(0x66625e),
};

pub const ACCENTS: [&str; 6] = ["#f47100", "#e8492e", "#d9366f", "#7b5cf0", "#1f8ad6", "#1e9e6a"];
pub const ACCENT: Color32 = rgb(0xf47100);

pub fn regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}
pub fn medium(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("medium".into()))
}
pub fn display(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("display".into()))
}

pub fn fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let faces: [(&str, &[u8]); 3] = [
        ("regular", include_bytes!("../../assets/fonts/IBMPlexSans-Regular.ttf")),
        ("medium", include_bytes!("../../assets/fonts/IBMPlexSans-Medium.ttf")),
        ("display", include_bytes!("../../assets/fonts/IBMPlexSansCondensed-Bold.ttf")),
    ];
    let fallback = fonts.families[&FontFamily::Proportional].clone();
    for (name, bytes) in faces {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
        let mut chain = vec![name.to_string()];
        chain.extend(fallback.clone());
        let family = match name {
            "regular" => FontFamily::Proportional,
            other => FontFamily::Name(other.into()),
        };
        fonts.families.insert(family, chain);
    }
    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &egui::Context, light: bool, accent: Color32) {
    let p = if light { LIGHT } else { DARK };
    ctx.set_theme(if light { egui::Theme::Light } else { egui::Theme::Dark });
    ctx.all_styles_mut(|s| {
        let v = &mut s.visuals;
        v.panel_fill = p.bg;
        v.extreme_bg_color = p.raised;
        v.override_text_color = Some(p.text);
        v.selection.bg_fill = accent;
        v.selection.stroke = Stroke::new(1.0, p.text);
        v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
        for (w, fill) in [
            (&mut v.widgets.inactive, p.raised),
            (&mut v.widgets.hovered, p.line),
            (&mut v.widgets.active, p.line),
        ] {
            w.bg_fill = fill;
            w.weak_bg_fill = fill;
            w.corner_radius = 8.into();
        }
        v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.muted);
        v.slider_trailing_fill = true;
        s.interaction.selectable_labels = false;
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(12.0, 6.0);
    });
}

/// "#rrggbb" aus der Einstellungsdatei.
pub fn parse_hex(s: &str) -> Option<Color32> {
    let s = s.strip_prefix('#')?;
    if s.len() != 6 || !s.is_ascii() {
        return None;
    }
    u32::from_str_radix(s, 16).ok().map(rgb)
}
