//! Antworten der Schnittstelle backend.bigtimefm.de/api. Fehlende Felder sind erlaubt.
use super::schedule::Show;
use chrono::NaiveTime;
use serde_json::Value;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Status {
    pub live: bool,
    pub dj: String,
    pub next_dj: String,
    pub motto: String,
    pub song: String,
    pub bitrate: String,
    pub twitch: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub artist: String,
    pub title: String,
    pub time: String,
}

fn text(v: &Value, key: &str) -> String {
    let raw = match &v[key] {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => String::new(),
    };
    raw.replace("&#39;", "'").replace("&#039;", "'").replace("&quot;", "\"").replace("&amp;", "&").trim().to_string()
}

pub fn status(json: &[u8]) -> Option<Status> {
    let v: Value = serde_json::from_slice(json).ok()?;
    v.is_object().then(|| Status {
        live: matches!(&v["is_live"], Value::Bool(true)) || text(&v, "is_live") == "1",
        dj: text(&v, "currentdj"),
        next_dj: text(&v, "nextdj"),
        motto: text(&v, "broadcast_title"),
        song: text(&v, "songtitle"),
        bitrate: text(&v, "bitrate"),
        twitch: matches!(&v["twitch_isLive"], Value::Bool(true)) || text(&v, "twitch_isLive") == "1",
    })
}

pub fn tracks(json: &[u8]) -> Option<Vec<Track>> {
    let v: Value = serde_json::from_slice(json).ok()?;
    Some(
        v.as_array()?
            .iter()
            .map(|t| Track { artist: text(t, "artist"), title: text(t, "title"), time: text(t, "time") })
            .filter(|t| !t.title.is_empty())
            .collect(),
    )
}

/// Sendungen von heute.
pub fn today(json: &[u8]) -> Option<Vec<Show>> {
    let v: Value = serde_json::from_slice(json).ok()?;
    let time = |s: String| NaiveTime::parse_from_str(&s, "%H:%M").or_else(|_| NaiveTime::parse_from_str(&s, "%H:%M:%S")).ok();
    Some(
        v.as_array()?
            .iter()
            .filter_map(|s| {
                Some(Show {
                    title: text(s, "titel"),
                    host: text(s, "dj"),
                    start: time(text(s, "start"))?,
                    end: time(text(s, "ende"))?,
                    genre: String::new(),
                })
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_status_tracks_and_today() {
        let s = status(br#"{"is_live":false,"currentdj":"AutoDJ","nextdj":"Kim","songtitle":"A &amp; B - C","bitrate":"192"}"#).unwrap();
        assert!(!s.live);
        assert_eq!((s.dj.as_str(), s.song.as_str(), s.bitrate.as_str()), ("AutoDJ", "A & B - C", "192"));
        let t = tracks(br#"[{"artist":"A","title":"B","time":"01:26:16"}]"#).unwrap();
        assert_eq!(t[0].time, "01:26:16");
        let d = today(br#"[{"dj":"Kim","start":"14:00","ende":"15:00","titel":"T","discordID":"1"}]"#).unwrap();
        assert_eq!(d[0].host, "Kim");
        assert!(status(b"<html>Fehler</html>").is_none());
    }
}
