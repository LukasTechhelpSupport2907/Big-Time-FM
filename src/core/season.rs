//! Welches Logo passt zum Datum? Anlässe gehen vor Jahreszeiten.
use chrono::{Datelike, Duration, NaiveDate};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Logo {
    Standard,
    Winter,
    Christmas,
    NewYear,
    Spring,
    Easter,
    Summer,
    Autumn,
    Halloween,
}

impl Logo {
    pub const ALL: [Logo; 9] = [
        Logo::Standard, Logo::Winter, Logo::Christmas, Logo::NewYear, Logo::Spring,
        Logo::Easter, Logo::Summer, Logo::Autumn, Logo::Halloween,
    ];
    pub fn id(self) -> &'static str {
        ["standard", "winter", "weihnachten", "silvester", "fruehling", "ostern", "sommer", "herbst", "halloween"][self as usize]
    }
    /// Spruch des Senders, passend zum Anlass.
    pub fn slogan(self) -> &'static str {
        [
            "Die biggesten Beats im Netz",
            "Die biggesten Beats für kalte Tage",
            "Die weihnachtlichsten Beats im Netz",
            "Die biggesten Beats ins neue Jahr",
            "Die biggesten Beats im Frühling",
            "Die biggesten Beats im Osternest",
            "Die heißesten Beats im Netz",
            "Die biggesten Beats im goldenen Herbst",
            "Die schaurigsten Beats im Netz",
        ][self as usize]
    }
    pub fn name(self) -> &'static str {
        ["Standard", "Winter", "Weihnachten", "Silvester", "Frühling", "Ostern", "Sommer", "Herbst", "Halloween"][self as usize]
    }
}

/// Ostersonntag nach der Gaußschen Formel (gregorianisch).
pub fn easter(year: i32) -> NaiveDate {
    let (a, b, c) = (year % 19, year / 100, year % 100);
    let h = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    let l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let n = h + l - 7 * m + 114;
    NaiveDate::from_ymd_opt(year, (n / 31) as u32, (n % 31 + 1) as u32).expect("gültiges Datum")
}

pub fn automatic(today: NaiveDate) -> Logo {
    let (m, d) = (today.month(), today.day());
    let easter = easter(today.year());
    match (m, d) {
        (12, 30..=31) | (1, 1) => Logo::NewYear,
        (12, 1..=29) => Logo::Christmas,
        (10, 24..=31) => Logo::Halloween,
        _ if today >= easter - Duration::days(7) && today <= easter + Duration::days(1) => Logo::Easter,
        (1 | 2, _) => Logo::Winter,
        (3..=5, _) => Logo::Spring,
        (6..=8, _) => Logo::Summer,
        (9..=11, _) => Logo::Autumn,
        _ => Logo::Standard,
    }
}

pub fn chosen(setting: &str, today: NaiveDate) -> Logo {
    Logo::ALL.into_iter().find(|l| l.id() == setting).unwrap_or_else(|| automatic(today))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn occasions_beat_seasons() {
        assert_eq!(easter(2026), d(2026, 4, 5));
        assert_eq!(easter(2027), d(2027, 3, 28));
        assert_eq!(automatic(d(2026, 12, 26)), Logo::Christmas);
        assert_eq!(automatic(d(2026, 12, 31)), Logo::NewYear);
        assert_eq!(automatic(d(2027, 1, 2)), Logo::Winter);
        assert_eq!(automatic(d(2027, 3, 28)), Logo::Easter);
        assert_eq!(automatic(d(2027, 3, 30)), Logo::Spring);
        assert_eq!(automatic(d(2026, 10, 31)), Logo::Halloween);
        assert_eq!(automatic(d(2026, 11, 1)), Logo::Autumn);
        assert_eq!(chosen("sommer", d(2026, 12, 24)), Logo::Summer);
        assert_eq!(chosen("unsinn", d(2026, 12, 24)), Logo::Christmas);
    }
}
