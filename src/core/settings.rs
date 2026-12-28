//! Einstellungen und Titelverlauf. Wird atomar als JSON gespeichert.
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub enum ThemeMode {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub enum Motion {
    #[default]
    Full,
    Reduced,
    Off,
}

/// Jede Benachrichtigungsart einzeln abschaltbar.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct Notify {
    pub daily: bool,
    pub daily_overview: bool,
    pub reminder: bool,
    pub added: bool,
    pub cancelled: bool,
    pub moved: bool,
    pub media: bool,
    /// Uhrzeit der täglichen Erinnerung (volle Stunde)
    pub daily_hour: u32,
}

impl Default for Notify {
    fn default() -> Self {
        Self { daily: true, daily_overview: true, reminder: true, added: true, cancelled: true, moved: true, media: true, daily_hour: 10 }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Played {
    pub time: String,
    pub title: String,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Data {
    pub volume: f32,
    /// Name des Ausgabegeräts, leer = Standard des Systems
    pub output_device: String,
    /// Akzentfarbe, z. B. "#f47100" (Orange aus dem Logo)
    pub accent: String,
    pub history: Vec<Played>,
    pub theme: ThemeMode,
    /// Schon vor dem Abspielen mit dem Stream verbinden
    pub preconnect: bool,
    /// Equalizer in dB
    pub eq: [f32; 6],
    /// zusätzliche Verstärkung in dB
    pub boost: f32,
    pub motion: Motion,
    pub notify: Notify,
    /// "auto" oder Kennung aus `season::Logo`
    pub logo: String,
    /// Beim Schließen des Fensters weiterspielen
    pub background: bool,
    pub autostart: bool,
    pub sidebar_open: bool,
    /// Zuletzt gemeldete neue Version, damit die Meldung nur einmal kommt
    pub update_seen: String,
    /// Neue Versionen selbst laden und installieren
    pub auto_update: bool,
    /// Zuletzt automatisch versuchte Version; schützt vor einer Neustart-Schleife
    pub update_tried: String,
}

impl Default for Data {
    fn default() -> Self {
        Self {
            volume: 1.0,
            output_device: String::new(),
            accent: "#f47100".into(),
            history: Vec::new(),
            theme: ThemeMode::System,
            preconnect: true,
            eq: [0.0; 6],
            boost: 0.0,
            motion: Motion::Full,
            notify: Notify::default(),
            logo: "auto".into(),
            background: true,
            autostart: false,
            sidebar_open: true,
            update_seen: String::new(),
            auto_update: true,
            update_tried: String::new(),
        }
    }
}

/// Schreibt erst in eine zweite Datei, damit nie eine halbe liegen bleibt.
pub fn write_json<T: Serialize>(path: &Path, value: &T) {
    let Some(dir) = path.parent() else { return };
    let tmp: PathBuf = path.with_extension("tmp");
    if std::fs::create_dir_all(dir).is_ok()
        && let Ok(json) = serde_json::to_vec_pretty(value)
        && std::fs::write(&tmp, json).is_ok()
    {
        let _ = std::fs::rename(tmp, path);
    }
}

pub fn read_json<T: serde::de::DeserializeOwned + Default>(path: &Path) -> T {
    std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

impl Data {
    pub fn load(dir: &Path) -> Self {
        read_json(&dir.join("daten.json"))
    }
    pub fn save(&self, dir: &Path) {
        write_json(&dir.join("daten.json"), self);
    }
    /// Neuester Titel steht vorn.
    pub fn remember(&mut self, title: &str) -> bool {
        if title.is_empty() || self.history.first().is_some_and(|p| p.title == title) {
            return false;
        }
        let time = chrono::Local::now().format("%d.%m.  %H:%M").to_string();
        self.history.insert(0, Played { time, title: title.into() });
        self.history.truncate(200);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survives_restart_and_old_files() {
        let dir = std::env::temp_dir().join(format!("btfm-test-{}", std::process::id()));
        let mut d = Data::default();
        d.notify.moved = false;
        d.logo = "winter".into();
        d.save(&dir);
        let again = Data::load(&dir);
        assert!(!again.notify.moved && again.logo == "winter" && again.notify.reminder);
        // Datei einer älteren Version: unbekannte Felder egal, fehlende bekommen Vorgaben
        std::fs::write(dir.join("daten.json"), br#"{"volume":0.5,"light":true}"#).unwrap();
        let old = Data::load(&dir);
        assert_eq!(old.volume, 0.5);
        assert!(old.notify.daily);
        let _ = std::fs::remove_dir_all(dir);
    }
}
