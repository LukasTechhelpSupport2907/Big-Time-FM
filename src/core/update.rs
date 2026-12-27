//! Updates über die GitHub-Releases: prüfen, herunterladen, Prüfsumme vergleichen.
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Version dieses Programms; die CI setzt `BTFM_VERSION` je Build.
pub const VERSION: &str = match option_env!("BTFM_VERSION") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};
pub const RELEASES: &str = "https://github.com/LukasTechhelpSupport2907/Big-Time-FM/releases/latest";
const LATEST: &str = "https://api.github.com/repos/LukasTechhelpSupport2907/Big-Time-FM/releases/latest";

#[derive(Clone, Debug, PartialEq)]
pub struct Update {
    pub version: String,
    pub name: String,
    url: String,
    sums: String,
}

impl Update {
    /// Adresse der Datei, z. B. um sie im Browser zu laden
    pub fn url(&self) -> &str {
        &self.url
    }
}

fn numbers(v: &str) -> Option<Vec<u32>> {
    v.trim_start_matches('v').split('.').map(|p| p.parse().ok()).collect()
}

/// Ende des Dateinamens, der zu diesem Gerät passt; `None`: hier von Hand aktualisieren.
pub fn wanted() -> Option<&'static str> {
    if cfg!(target_os = "android") {
        Some("BigTimeFM.apk")
    } else if cfg!(windows) {
        Some("BigTimeFM-Setup.exe")
    } else if std::env::var_os("APPIMAGE").is_some() {
        Some("x86_64.AppImage")
    } else if std::env::current_exe().is_ok_and(|p| p.starts_with("/usr")) {
        Some("_amd64.deb")
    } else {
        None
    }
}

/// Liest die Antwort von GitHub. Nur eine neuere Version mit passender Datei zählt.
pub fn parse(json: &[u8], current: &str, suffix: &str) -> Option<Update> {
    let v: serde_json::Value = serde_json::from_slice(json).ok()?;
    let version = v["tag_name"].as_str()?.trim_start_matches('v').to_string();
    if numbers(&version)? <= numbers(current)? {
        return None;
    }
    let assets = v["assets"].as_array()?;
    let asset = |test: &dyn Fn(&str) -> bool| {
        assets.iter().find_map(|a| {
            let name = a["name"].as_str()?;
            let url = a["browser_download_url"].as_str()?;
            (test(name) && url.starts_with("https://github.com/")).then(|| (name.to_string(), url.to_string()))
        })
    };
    let (name, url) = asset(&|n| n.ends_with(suffix) && !n.contains(['/', '\\']))?;
    let (_, sums) = asset(&|n| n == "SHA256SUMS")?;
    Some(Update { version, name, url, sums })
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(600)))
        .user_agent(concat!("BigTimeFM-App/", env!("CARGO_PKG_VERSION")))
        .build()
        .into()
}

fn text(url: &str) -> Result<Vec<u8>, String> {
    agent().get(url).call().and_then(|r| r.into_body().read_to_vec()).map_err(|e| e.to_string())
}

pub fn check() -> Result<Option<Update>, String> {
    let Some(suffix) = wanted() else { return Ok(None) };
    Ok(parse(&text(LATEST)?, VERSION, suffix))
}

/// Lädt die Datei nach `dir`. Ohne passende Prüfsumme bleibt nichts liegen.
pub fn download(u: &Update, dir: &Path) -> Result<PathBuf, String> {
    let sums = String::from_utf8(text(&u.sums)?).map_err(|e| e.to_string())?;
    let expected = sums
        .lines()
        .find_map(|l| l.split_once("  ").filter(|(_, n)| n.trim() == u.name).map(|(h, _)| h.to_ascii_lowercase()))
        .ok_or("Keine Prüfsumme für die Datei")?;
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let path = dir.join(&u.name);
    let mut body = agent().get(&u.url).call().map_err(|e| e.to_string())?.into_body().into_reader();
    let mut file = std::fs::File::create(&path).map_err(|e| e.to_string())?;
    let mut hash = Sha256::new();
    let mut buf = vec![0; 64 * 1024];
    loop {
        let n = body.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        hash.update(&buf[..n]);
        file.write_all(&buf[..n]).map_err(|e| e.to_string())?;
    }
    let got: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if got != expected {
        let _ = std::fs::remove_file(&path);
        return Err("Prüfsumme stimmt nicht".into());
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_newer_releases_with_file_and_checksum() {
        let json = br#"{"tag_name":"v2.0.12","assets":[
            {"name":"BigTimeFM.apk","browser_download_url":"https://github.com/x/BigTimeFM.apk"},
            {"name":"SHA256SUMS","browser_download_url":"https://github.com/x/SHA256SUMS"}]}"#;
        assert_eq!(parse(json, "2.0.9", "BigTimeFM.apk").unwrap().version, "2.0.12");
        assert!(parse(json, "2.0.12", "BigTimeFM.apk").is_none());
        assert!(parse(json, "2.1.0", "BigTimeFM.apk").is_none());
        assert!(parse(json, "2.0.0", "_amd64.deb").is_none());
        assert!(parse(b"{}", "2.0.0", "BigTimeFM.apk").is_none());
    }
}
