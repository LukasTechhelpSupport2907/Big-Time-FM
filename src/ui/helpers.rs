//! Kleine Zeichenhelfer.
use super::*;

/// 0 -> 1 mit weichem Auslaufen, `seconds` nach `since`.
pub(super) fn ease(since: Instant, seconds: f32) -> f32 {
    let t = (since.elapsed().as_secs_f32() / seconds).min(1.0);
    1.0 - (1.0 - t).powi(3)
}

pub(super) fn label(ui: &mut Ui, text: impl Into<String>, font: egui::FontId, color: Color32) {
    ui.add(egui::Label::new(egui::RichText::new(text).font(font).color(color)).wrap());
}
pub(super) fn line(ui: &mut Ui, text: impl Into<String>, font: egui::FontId, color: Color32) {
    ui.add(egui::Label::new(egui::RichText::new(text).font(font).color(color)).truncate());
}

pub(super) fn card(ui: &mut Ui, p: Palette, title: &str, content: impl FnOnce(&mut Ui)) {
    let shown = egui::Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(14.0)
        .inner_margin(18.0)
        .shadow(egui::Shadow { offset: [0, 3], blur: 14, spread: 0, color: Color32::from_black_alpha(28) })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !title.is_empty() {
                label(ui, title, medium(13.0), p.muted);
                ui.add_space(6.0);
            }
            content(ui);
        });
    // Rahmen hellt beim Überfahren weich auf
    let rect = shown.response.rect;
    let hover = ui.ctx().animate_bool_with_time(shown.response.id, ui.rect_contains_pointer(rect), ui.style().animation_time * 2.0);
    if hover > 0.0 {
        let stroke = Stroke::new(1.0, p.muted.gamma_multiply(hover * 0.6));
        ui.painter().rect_stroke(rect, 14.0, stroke, egui::StrokeKind::Inside);
    }
    ui.add_space(14.0);
}

pub(super) fn fact(ui: &mut Ui, p: Palette, key: &str, value: &str) {
    ui.horizontal(|ui| {
        label(ui, key, regular(13.0), p.muted);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| line(ui, value, medium(13.0), p.text));
    });
}

pub(super) fn duration_text(minutes: i64) -> String {
    match (minutes / 1440, minutes / 60 % 24, minutes % 60) {
        (0, 0, m) => format!("{m} Min."),
        (0, h, m) => format!("{h} Std. {m} Min."),
        (d, h, _) => format!("{d} T. {h} Std."),
    }
}

pub(super) const WEEKDAYS: [&str; 7] = ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"];

