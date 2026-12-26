#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(target_os = "android"))]
fn main() -> eframe::Result {
    use bigtimefm::{engine::Engine, platform, ui};
    use eframe::egui;

    if !platform::single_instance() {
        return Ok(());
    }
    let engine = Engine::start(platform::data_dir());
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("BigTimeFM")
            .with_app_id("bigtimefm")
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([360.0, 560.0])
            .with_icon(ui::window_icon()),
        ..Default::default()
    };
    eframe::run_native("BigTimeFM", options, Box::new(move |cc| Ok(Box::new(ui::App::new(cc, engine)))))
}

#[cfg(target_os = "android")]
fn main() {}
