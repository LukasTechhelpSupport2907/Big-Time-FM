//! App-Symbol passend zum Fest und zur Jahreszeit.
use chrono::{Datelike, NaiveDate};

fn ostersonntag(jahr: i32) -> Option<NaiveDate> {
    let (a, b, c) = (jahr % 19, jahr / 100, jahr % 100);
    let d = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    let e = (32 + 2 * (b % 4) + 2 * (c / 4) - d - c % 4) % 7;
    let f = d + e - 7 * ((a + 11 * d + 22 * e) / 451) + 114;
    NaiveDate::from_ymd_opt(jahr, (f / 31) as u32, (f % 31 + 1) as u32)
}

/// Anlass vor Jahreszeit.
pub fn am(tag: NaiveDate) -> &'static str {
    let (m, d) = (tag.month(), tag.day());
    let abstand = ostersonntag(tag.year()).map_or(999, |o| (tag - o).num_days());
    match (m, d) {
        (12, 27..) | (1, ..=6) => "silvester",
        (2, 10..=14) => "valentinstag",
        _ if (-52..=-47).contains(&abstand) => "karneval",
        _ if (-7..=1).contains(&abstand) => "ostern",
        (10, 24..) => "halloween",
        (12, _) => "weihnachten",
        (1 | 2, _) => "winter",
        (3..=5, _) => "fruehling",
        (6..=8, _) => "sommer",
        _ => "herbst",
    }
}

pub fn today() -> &'static str {
    am(chrono::Local::now().date_naive())
}

pub fn png(key: &str) -> &'static [u8] {
    macro_rules! s {
        ($n:literal) => {
            include_bytes!(concat!("../../assets/symbole/", $n, ".png"))
        };
    }
    match key {
        "silvester" => s!("silvester"),
        "valentinstag" => s!("valentinstag"),
        "karneval" => s!("karneval"),
        "ostern" => s!("ostern"),
        "halloween" => s!("halloween"),
        "weihnachten" => s!("weihnachten"),
        "winter" => s!("winter"),
        "fruehling" => s!("fruehling"),
        "sommer" => s!("sommer"),
        "herbst" => s!("herbst"),
        _ => s!("standard"),
    }
}

#[cfg(windows)]
pub fn ico(key: &str) -> &'static [u8] {
    macro_rules! s {
        ($n:literal) => {
            include_bytes!(concat!("../../assets/symbole/", $n, ".ico"))
        };
    }
    match key {
        "silvester" => s!("silvester"),
        "valentinstag" => s!("valentinstag"),
        "karneval" => s!("karneval"),
        "ostern" => s!("ostern"),
        "halloween" => s!("halloween"),
        "weihnachten" => s!("weihnachten"),
        "winter" => s!("winter"),
        "fruehling" => s!("fruehling"),
        "sommer" => s!("sommer"),
        "herbst" => s!("herbst"),
        _ => s!("standard"),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn follows_the_calendar() {
        let k = |m, d| super::am(chrono::NaiveDate::from_ymd_opt(2027, m, d).unwrap());
        assert_eq!((k(1, 1), k(7, 1), k(10, 31), k(12, 24), k(3, 28)), ("silvester", "sommer", "halloween", "weihnachten", "ostern"));
    }
}
