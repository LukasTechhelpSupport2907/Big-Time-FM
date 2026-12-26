//! Überwacht den Sendeplan und entscheidet, welche Benachrichtigungen fällig sind.
//! Rein rechnend: Zeit und Plan kommen von außen, der Zustand wird gespeichert.
use super::schedule::{Day, Show, date_of};
use super::settings::Notify;
use chrono::{Duration, NaiveDate, NaiveDateTime, Timelike};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const LEAD: i64 = 10;

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Planned {
    pub start: NaiveDateTime,
    pub title: String,
    pub host: String,
}

impl Planned {
    fn same_show(&self, other: &Planned) -> bool {
        self.start.date() == other.start.date() && self.title == other.title && self.host == other.host
    }
    fn line(&self) -> String {
        format!("{} Uhr  {} mit {}", self.start.format("%H:%M"), self.title, self.host)
    }
}

#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct State {
    /// Zuletzt gesehener Plan (nur künftige Sendungen)
    pub known: Vec<Planned>,
    /// Tage, die schon einmal gelesen wurden
    pub days: BTreeSet<NaiveDate>,
    /// Bereits erinnerte Sendungen (Beginn + Titel)
    pub reminded: BTreeSet<String>,
    pub daily_done: Option<NaiveDate>,
    /// Bereits gemeldete Absagen, falls die Seite kurz flackert
    pub cancelled: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Kind {
    Daily,
    Reminder,
    Added,
    Cancelled,
    Moved,
}

#[derive(Debug, Clone)]
pub struct Notice {
    pub kind: Kind,
    pub title: String,
    pub body: String,
}

fn key(p: &Planned) -> String {
    format!("{}|{}|{}", p.start.format("%Y-%m-%d %H:%M"), p.title, p.host)
}

fn planned(date: NaiveDate, s: &Show) -> Planned {
    Planned { start: date.and_time(s.start), title: s.title.clone(), host: s.host.clone() }
}

/// Vergleicht den neuen Plan mit dem gemerkten Stand.
/// Nur Tage, die der neue Plan auch enthält, können Absagen auslösen.
pub fn update(state: &mut State, days: &[Day], now: NaiveDateTime, set: &Notify) -> Vec<Notice> {
    let mut out = Vec::new();
    let mut fresh = Vec::new();
    let mut covered = BTreeSet::new();
    for day in days {
        let Some(date) = date_of(&day.label) else { continue };
        covered.insert(date);
        for s in &day.shows {
            let p = planned(date, s);
            if p.start > now && !fresh.contains(&p) {
                fresh.push(p);
            }
        }
    }
    let old: Vec<Planned> = state.known.iter().filter(|p| p.start > now && covered.contains(&p.start.date())).cloned().collect();
    let mut gone: Vec<&Planned> = old.iter().filter(|p| !fresh.contains(p)).collect();
    let mut added: Vec<&Planned> = fresh.iter().filter(|p| !old.contains(p)).collect();

    // Gleiche Sendung am selben Tag mit anderer Zeit = verschoben
    gone.retain(|g| {
        let Some(i) = added.iter().position(|a| a.same_show(g)) else { return true };
        let a = added.remove(i);
        state.reminded.remove(&key(g));
        if set.moved {
            out.push(Notice {
                kind: Kind::Moved,
                title: "Sendung verschoben".into(),
                body: format!("{} mit {}: {} statt {} Uhr ({})", a.title, a.host, a.start.format("%H:%M"), g.start.format("%H:%M"), a.start.format("%d.%m.")),
            });
        }
        false
    });
    for g in gone {
        state.reminded.remove(&key(g));
        if state.cancelled.insert(key(g)) && set.cancelled {
            out.push(Notice { kind: Kind::Cancelled, title: "Sendung abgesagt".into(), body: format!("{} ({})", g.line(), g.start.format("%d.%m.")) });
        }
    }
    for a in added {
        let returned = state.cancelled.remove(&key(a));
        // Beim allerersten Blick auf einen Tag ist nichts "neu"
        if (state.days.contains(&a.start.date()) || returned) && set.added {
            out.push(Notice { kind: Kind::Added, title: "Neue Sendung".into(), body: format!("{} ({})", a.line(), a.start.format("%d.%m.")) });
        }
    }

    let today = now.date();
    state.known.retain(|p| p.start > now && !covered.contains(&p.start.date()));
    state.known.extend(fresh);
    state.days.extend(covered);
    state.days.retain(|d| *d >= today);
    let floor = today.format("%Y-%m-%d").to_string();
    state.reminded.retain(|k| *k >= floor);
    state.cancelled.retain(|k| *k >= floor);
    out
}

/// Erinnerungen, die jetzt fällig sind (10 Minuten vorher, tägliche Übersicht).
pub fn due(state: &mut State, days: &[Day], now: NaiveDateTime, set: &Notify) -> Vec<Notice> {
    let mut out = Vec::new();
    for p in &state.known {
        if now >= p.start - Duration::minutes(LEAD) && now < p.start && state.reminded.insert(key(p)) && set.reminder {
            let left = ((p.start - now).num_seconds() + 59) / 60;
            out.push(Notice {
                kind: Kind::Reminder,
                title: format!("In {left} Minuten: {}", p.title),
                body: format!("{} geht um {} Uhr auf BigTimeFM live.", p.host, p.start.format("%H:%M")),
            });
        }
    }
    let today = now.date();
    if now.hour() >= set.daily_hour && state.daily_done != Some(today) && (set.daily || set.daily_overview) {
        // Ohne gelesenen Plan für heute noch warten
        if let Some(day) = days.iter().find(|d| date_of(&d.label) == Some(today)) {
            state.daily_done = Some(today);
            let list: Vec<String> = day.shows.iter().map(|s| planned(today, s).line()).collect();
            let body = if !set.daily_overview {
                "Schalte heute wieder ein.".into()
            } else if list.is_empty() {
                "Heute sind keine Sendungen eingetragen. Das Programm läuft trotzdem.".into()
            } else {
                list.join("\n")
            };
            let title = if set.daily { "Zeit für BigTimeFM" } else { "Heute auf BigTimeFM" };
            out.push(Notice { kind: Kind::Daily, title: title.into(), body });
        }
    }
    out
}

/// Nächster Zeitpunkt, zu dem `due` etwas liefern könnte (für Android-Wecker).
pub fn next_wake(state: &State, now: NaiveDateTime, set: &Notify) -> Option<NaiveDateTime> {
    let reminder = state
        .known
        .iter()
        .filter(|p| set.reminder && !state.reminded.contains(&key(p)))
        .map(|p| p.start - Duration::minutes(LEAD));
    let daily = (set.daily || set.daily_overview)
        .then(|| {
            let mut t = now.date().and_hms_opt(set.daily_hour.min(23), 0, 0)?;
            if t <= now {
                t += Duration::days(1);
            }
            Some(t)
        })
        .flatten();
    reminder.chain(daily).filter(|t| *t > now).min()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveTime;

    fn t(s: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(s, "%Y-%m-%d %H:%M").unwrap()
    }
    fn day(shows: &[(&str, &str)]) -> Vec<Day> {
        let shows = shows
            .iter()
            .map(|(title, start)| {
                let start = NaiveTime::parse_from_str(start, "%H:%M").unwrap();
                Show { title: title.to_string(), host: "Kim".into(), start, end: start + Duration::hours(1), genre: String::new() }
            })
            .collect();
        vec![Day { label: "Donnerstag 24. Dezember 2026".into(), shows }]
    }
    fn kinds(n: &[Notice]) -> Vec<Kind> {
        n.iter().map(|n| n.kind.clone()).collect()
    }

    #[test]
    fn new_moved_cancelled_without_duplicates() {
        let (mut s, set, now) = (State::default(), Notify::default(), t("2026-12-24 09:00"));
        assert!(update(&mut s, &day(&[("A", "18:00")]), now, &set).is_empty());
        assert!(update(&mut s, &day(&[("A", "18:00")]), now, &set).is_empty());
        assert_eq!(kinds(&update(&mut s, &day(&[("A", "18:00"), ("B", "20:00")]), now, &set)), [Kind::Added]);
        assert_eq!(kinds(&update(&mut s, &day(&[("A", "19:00"), ("B", "20:00")]), now, &set)), [Kind::Moved]);
        assert_eq!(kinds(&update(&mut s, &day(&[("A", "19:00")]), now, &set)), [Kind::Cancelled]);
        assert!(update(&mut s, &day(&[("A", "19:00")]), now, &set).is_empty());
        // Seite ohne diesen Tag: keine falsche Absage
        assert!(update(&mut s, &[], now, &set).is_empty());
        assert_eq!(s.known.len(), 1);
    }

    #[test]
    fn reminder_exactly_ten_minutes_before() {
        let (mut s, set) = (State::default(), Notify { daily: false, daily_overview: false, ..Notify::default() });
        let plan = day(&[("A", "18:00")]);
        update(&mut s, &plan, t("2026-12-24 09:00"), &set);
        assert_eq!(next_wake(&s, t("2026-12-24 09:00"), &set), Some(t("2026-12-24 17:50")));
        assert!(due(&mut s, &plan, t("2026-12-24 17:49"), &set).is_empty());
        let n = due(&mut s, &plan, t("2026-12-24 17:50"), &set);
        assert_eq!(n[0].title, "In 10 Minuten: A");
        assert!(due(&mut s, &plan, t("2026-12-24 17:55"), &set).is_empty());
    }

    #[test]
    fn moved_show_gets_new_reminder_and_cancelled_none() {
        let (mut s, set) = (State::default(), Notify { daily: false, daily_overview: false, ..Notify::default() });
        update(&mut s, &day(&[("A", "18:00")]), t("2026-12-24 09:00"), &set);
        update(&mut s, &day(&[("A", "19:00")]), t("2026-12-24 09:00"), &set);
        assert!(due(&mut s, &[], t("2026-12-24 17:50"), &set).is_empty());
        assert_eq!(due(&mut s, &[], t("2026-12-24 18:50"), &set).len(), 1);
        update(&mut s, &day(&[("B", "21:00")]), t("2026-12-24 19:30"), &set);
        update(&mut s, &day(&[]), t("2026-12-24 19:40"), &set);
        assert!(due(&mut s, &[], t("2026-12-24 20:50"), &set).is_empty());
    }

    #[test]
    fn daily_overview_once_and_switches_work() {
        let (mut s, mut set) = (State::default(), Notify::default());
        let plan = day(&[("A", "18:00")]);
        assert!(due(&mut s, &plan, t("2026-12-24 09:59"), &set).is_empty());
        let n = due(&mut s, &plan, t("2026-12-24 10:00"), &set);
        assert!(n[0].body.contains("18:00 Uhr  A mit Kim"));
        assert!(due(&mut s, &plan, t("2026-12-24 12:00"), &set).is_empty());
        set.added = false;
        update(&mut s, &plan, t("2026-12-24 12:00"), &set);
        assert!(update(&mut s, &day(&[("A", "18:00"), ("B", "20:00")]), t("2026-12-24 12:00"), &set).is_empty());
    }
}
