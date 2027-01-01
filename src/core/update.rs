//! Updates über die GitHub-Releases: prüfen, herunterladen, Signatur und Prüfsumme vergleichen.
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Version dieses Programms; die CI setzt `BTFM_VERSION` je Build.
pub const VERSION: &str = match option_env!("BTFM_VERSION") {
    Some(v) => v,
    None => env!("CARGO_PKG_VERSION"),
};
/// Android mit festem Schlüssel: die App installiert selbst (siehe `android/build.sh`).
pub const SILENT: bool = option_env!("BTFM_SILENT").is_some();

pub const RELEASES: &str = "https://github.com/LukasTechhelpSupport2907/Big-Time-FM/releases/latest";
const LATEST: &str = "https://api.github.com/repos/LukasTechhelpSupport2907/Big-Time-FM/releases/latest";

/// Öffentlicher Ed25519-Schlüssel (64 Hex-Zeichen). Ist er eingetragen, installiert die App
/// nur Releases, deren `SHA256SUMS.sig` dazu passt. Leer: nur Prüfsumme.
const PUBLIC_KEY: &str = include_str!("../../update.pub");

fn unhex(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) || !s.is_ascii() {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

/// Signiert ist „Version, Zeilenumbruch, SHA256SUMS“, damit sich kein altes Release
/// als neues ausgeben lässt.
fn signed(key_hex: &str, version: &str, sums: &[u8], signature: &[u8]) -> bool {
    let Some(key) = unhex(key_hex.trim()) else { return false };
    let mut message = format!("{version}\n").into_bytes();
    message.extend_from_slice(sums);
    ring::signature::UnparsedPublicKey::new(&ring::signature::ED25519, key).verify(&message, signature).is_ok()
}

#[derive(Clone, Debug, PartialEq)]
pub struct Update {
    pub version: String,
    pub name: String,
    url: String,
    sums: String,
    signature: Option<String>,
}

impl Update {
    /// Adresse der Datei, z. B. um sie im Browser zu laden
    pub fn url(&self) -> &str {
        &self.url
    }

    /// APK mit wechselndem Testschlüssel: lässt sich nicht über die alte App installieren.
    pub fn test_key(&self) -> bool {
        self.name.ends_with("Testschluessel.apk")
    }
}

fn numbers(v: &str) -> Option<Vec<u32>> {
    v.trim_start_matches('v').split('.').map(|p| p.parse().ok()).collect()
}

const FIRETV_APK: &str = "_FireTV.apk";

/// Ende des Dateinamens, der zu diesem Gerät passt; `None`: hier von Hand aktualisieren.
pub fn wanted() -> Option<&'static str> {
    if cfg!(target_os = "android") {
        // Auch „BigTimeFM-Testschluessel.apk“
        // Fire TV bekommt seine eigene Datei
        Some(if cfg!(firetv) { FIRETV_APK } else { ".apk" })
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
    let (name, url) = asset(&|n| {
        // „_FireTV.apk“ endet auch auf „.apk“: nur nehmen, wenn genau danach gefragt ist
        n.ends_with(suffix) && (suffix == FIRETV_APK || !n.ends_with(FIRETV_APK)) && !n.contains(['/', '\\'])
    })?;
    let (_, sums) = asset(&|n| n == "SHA256SUMS")?;
    let signature = asset(&|n| n == "SHA256SUMS.sig").map(|(_, url)| url);
    Some(Update { version, name, url, sums, signature })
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
    let sums = text(&u.sums)?;
    if !PUBLIC_KEY.trim().is_empty() {
        let signature = text(u.signature.as_deref().ok_or("Update ist nicht signiert")?)?;
        if !signed(PUBLIC_KEY, &u.version, &sums, &signature) {
            return Err("Signatur des Updates stimmt nicht".into());
        }
    }
    let sums = String::from_utf8(sums).map_err(|e| e.to_string())?;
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

    #[test]
    fn keeps_phone_and_firetv_apart() {
        let json = br#"{"tag_name":"v9.0.0","assets":[
            {"name":"BigTimeFM_FireTV.apk","browser_download_url":"https://github.com/x/tv.apk"},
            {"name":"BigTimeFM.apk","browser_download_url":"https://github.com/x/phone.apk"},
            {"name":"SHA256SUMS","browser_download_url":"https://github.com/x/SHA256SUMS"}]}"#;
        assert!(parse(json, "1.0.0", ".apk").unwrap().url().ends_with("phone.apk"));
        assert!(parse(json, "1.0.0", FIRETV_APK).unwrap().url().ends_with("tv.apk"));
    }

    #[test]
    fn finds_the_test_signed_apk() {
        let json = br#"{"tag_name":"v2.0.99","assets":[
            {"name":"BigTimeFM-Testschluessel.apk","browser_download_url":"https://github.com/x/a.apk"},
            {"name":"SHA256SUMS","browser_download_url":"https://github.com/x/SHA256SUMS"}]}"#;
        assert!(parse(json, "2.0.0", ".apk").unwrap().test_key());
    }

    #[test]
    fn signature_binds_version_and_checksums() {
        let key = "700d7b2d92c5f13779c1a732eb1f1b3216f02009d2e34a566a51773f893f35f0";
        let sig = unhex("ad8806854bfc3df5e71fb6d50f66105daf6e076f96e61670d4617cdb0902e8170523dbc6eb51f64ee2d998e9256e5dcfab230c83ff27cabb9a24d6cfa0adf80c").unwrap();
        assert!(signed(key, "2.0.12", b"abc  datei\n", &sig));
        assert!(!signed(key, "2.0.13", b"abc  datei\n", &sig));
        assert!(!signed(key, "2.0.12", b"abd  datei\n", &sig));
        assert!(!signed("", "2.0.12", b"abc  datei\n", &sig));
    }
}
