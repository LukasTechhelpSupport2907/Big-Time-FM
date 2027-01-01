//! Android: Die Java-Schicht fragt regelmäßig nach und führt aus, was hier in
//! der Warteschlange liegt. Die Logik selbst bleibt in Rust.
use super::Command;
use crate::engine::{self, Engine};
use chrono::Local;
use jni::JNIEnv;
use jni::objects::{JClass, JString};
use jni::sys::{jint, jlong, jstring};
use serde_json::json;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

static DIR: OnceLock<PathBuf> = OnceLock::new();
static ACTIONS: Mutex<Vec<serde_json::Value>> = Mutex::new(Vec::new());
static REDUCED: AtomicBool = AtomicBool::new(false);
/// Ränder für Status- und Navigationsleiste in Pixeln
pub static INSET_TOP: AtomicU32 = AtomicU32::new(0);
pub static INSET_BOTTOM: AtomicU32 = AtomicU32::new(0);

fn action(v: serde_json::Value) {
    ACTIONS.lock().unwrap().push(v);
}

pub fn data_dir() -> PathBuf {
    DIR.get().cloned().unwrap_or_else(std::env::temp_dir)
}
pub fn notify(title: &str, body: &str) {
    action(json!({"do": "notify", "title": title, "body": body}));
}
pub fn open_url(url: &str, _failed: impl FnOnce() + Send + 'static) {
    action(json!({"do": "open", "url": url}));
}
pub fn open_twitch(_failed: impl FnOnce() + Send + 'static) {
    action(json!({"do": "twitch"}));
}
pub fn download_update(url: &str, name: &str) {
    action(json!({"do": "download", "url": url, "name": name}));
}
pub fn install_apk(path: &std::path::Path) {
    action(json!({"do": "install", "path": path.to_string_lossy()}));
}
pub fn ask_search() {
    action(json!({"do": "search"}));
}
pub fn background() {
    action(json!({"do": "background"}));
}
pub fn show_window() {}
pub fn quit() {}
pub fn reduced_motion() -> bool {
    REDUCED.load(Ordering::Relaxed)
}
pub fn set_autostart(_: bool) -> std::io::Result<()> {
    Ok(())
}
/// Antwort des Suchfelds aus Java.
pub static SEARCH: Mutex<Option<String>> = Mutex::new(None);

pub struct Media;
impl Media {
    pub fn new() -> Self {
        Media
    }
    pub fn commands(&mut self) -> Vec<Command> {
        Vec::new()
    }
    pub fn publish(&mut self, _: bool, _: &str, _: &str) {}
}

fn text(env: &mut JNIEnv, s: &JString) -> String {
    env.get_string(s).map(|s| s.into()).unwrap_or_default()
}

fn out(env: &mut JNIEnv, v: serde_json::Value) -> jstring {
    env.new_string(v.to_string()).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

fn engine() -> std::sync::Arc<Engine> {
    Engine::start(data_dir())
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_de_bigtimefm_app_Core_init(mut env: JNIEnv, _: JClass, dir: JString, reduced: jint) {
    let dir = text(&mut env, &dir);
    let _ = DIR.set(PathBuf::from(dir));
    #[cfg(firetv)]
    if let Ok(vm) = env.get_java_vm() {
        let _ = crate::audio::track::VM.set(vm);
    }
    REDUCED.store(reduced != 0, Ordering::Relaxed);
}

/// Befehle aus Benachrichtigung, Sperrbildschirm, Audiofokus und Suchfeld.
#[unsafe(no_mangle)]
pub extern "system" fn Java_de_bigtimefm_app_Core_control(mut env: JNIEnv, _: JClass, what: JString, argument: JString) {
    let (what, argument) = (text(&mut env, &what), text(&mut env, &argument));
    match what.as_str() {
        "play" => engine().play(),
        "stop" => engine().stop(),
        "toggle" => engine().toggle(),
        "quit" => {
            let e = engine();
            e.player.stop(false);
            e.save_now();
        }
        "duck" => engine().player.set_volume(engine().model().data.volume * 0.3),
        "unduck" => {
            let v = engine().model().data.volume;
            engine().player.set_volume(v);
        }
        "search" => *SEARCH.lock().unwrap() = Some(argument),
        _ => {}
    }
    if let Some(e) = engine::get() {
        e.poke();
    }
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_de_bigtimefm_app_Core_insets(_: JNIEnv, _: JClass, top: jint, bottom: jint) {
    INSET_TOP.store(top.max(0) as u32, Ordering::Relaxed);
    INSET_BOTTOM.store(bottom.max(0) as u32, Ordering::Relaxed);
    if let Some(e) = engine::get() {
        e.poke();
    }
}

/// Zustand für Dienst und Aktivität; leert die Warteschlange.
#[unsafe(no_mangle)]
pub extern "system" fn Java_de_bigtimefm_app_Core_poll(mut env: JNIEnv, _: JClass) -> jstring {
    let Some(e) = engine::get() else {
        return out(&mut env, json!({"playing": false, "actions": []}));
    };
    let title = e.title();
    let (dj, media) = {
        let m = e.model();
        (m.status.as_ref().map(|s| s.dj.clone()).unwrap_or_default(), m.data.notify.media)
    };
    let actions = std::mem::take(&mut *ACTIONS.lock().unwrap());
    out(&mut env, json!({"playing": e.player.audible(), "title": title, "dj": dj, "media": media, "actions": actions}))
}

/// Schlüssel des heutigen Themas, für das Startsymbol.
#[unsafe(no_mangle)]
pub extern "system" fn Java_de_bigtimefm_app_Core_theme(mut env: JNIEnv, _: JClass) -> jstring {
    env.new_string(crate::core::symbol::today()).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}

/// Vom Systemwecker: Plan prüfen, fällige Meldungen und nächste Weckzeit liefern.
#[unsafe(no_mangle)]
pub extern "system" fn Java_de_bigtimefm_app_Core_tick(mut env: JNIEnv, _: JClass, dir: JString, now: jlong) -> jstring {
    let dir = PathBuf::from(text(&mut env, &dir));
    let result = std::panic::catch_unwind(|| {
        let data = crate::core::settings::Data::load(&dir);
        let set = engine::get().map(|e| e.model().data.notify.clone()).unwrap_or(data.notify);
        let local = Local::now();
        let (notices, next) = engine::run_plan(&dir, None, true, &set, local.naive_local());
        let next_ms = next.map(|t| now + (t - local.naive_local()).num_milliseconds());
        json!({
            "notices": notices.iter().map(|n| json!({"title": n.title, "body": n.body})).collect::<Vec<_>>(),
            "next": next_ms,
        })
    });
    out(&mut env, result.unwrap_or_else(|_| json!({"notices": [], "next": null})))
}
