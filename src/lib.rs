//! BigTimeFM: eine Codebasis für Linux, Windows und Android.
pub mod audio;
pub mod core;
pub mod engine;
pub mod platform;
pub mod ui;

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: eframe::egui_winit::winit::platform::android::activity::AndroidApp) {
    let engine = engine::Engine::start(platform::data_dir());
    let options = eframe::NativeOptions { android_app: Some(app), ..Default::default() };
    let _ = eframe::run_native("BigTimeFM", options, Box::new(move |cc| Ok(Box::new(ui::App::new(cc, engine)))));
}
