//! Liest den Sendeplan direkt aus der Seite bigtimefm.de/sendeplan.
//! Sender veröffentlichen dafür keine dokumentierte Schnittstelle, deshalb wird
//! der sichtbare Text ausgewertet statt fester CSS-Klassen.
use chrono::{Datelike, NaiveDate, NaiveTime};
use scraper::{ElementRef, Html, Selector};

#[derive(Debug, Clone, PartialEq)]
pub struct Show {
    pub title: String,
    pub host: String,
    pub start: NaiveTime,
    pub end: NaiveTime,
    pub genre: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Day {
    /// z. B. "Mittwoch 23. Dezember 2026"; leer, wenn die Seite keine Tage trennt
    pub label: String,
    pub shows: Vec<Show>,
}

fn lines(el: ElementRef) -> Vec<String> {
    el.text()
        .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|t| !t.is_empty())
        .collect()
}

fn time_range(line: &str) -> Option<(NaiveTime, NaiveTime)> {
    let line = line.strip_suffix("Uhr")?.trim();
    let (a, b) = line.split_once(" bis ")?;
    let parse = |s: &str| NaiveTime::parse_from_str(s.trim(), "%H:%M").ok();
    Some((parse(a)?, parse(b)?))
}

/// Muster je Sendung: Titel, "mit Name", "20:00 bis 21:00 Uhr", Genre
fn shows_in(lines: &[String]) -> Vec<Show> {
    let mut shows = Vec::new();
    for i in 2..lines.len() {
        let Some((start, end)) = time_range(&lines[i]) else { continue };
        // "mit" und Name können in getrennten Elementen stehen
        let (host, title_at) = if let Some(h) = lines[i - 1].strip_prefix("mit ") {
            (h.to_string(), i - 2)
        } else if i >= 3 && lines[i - 2] == "mit" {
            (lines[i - 1].clone(), i - 3)
        } else {
            continue;
        };
        let genre = lines
            .get(i + 1)
            .filter(|g| g.chars().count() <= 30 && time_range(g).is_none())
            .cloned()
            .unwrap_or_default();
        shows.push(Show { title: lines[title_at].clone(), host, start, end, genre });
    }
    shows
}

/// `None`, wenn die Seite gar nicht wie ein Sendeplan aussieht.
pub fn parse(html: &str) -> Option<Vec<Day>> {
    let doc = Html::parse_document(html);
    let links = Selector::parse("a[href^='#step']").unwrap();
    let any = Selector::parse("[id]").unwrap();
    let mut days = Vec::new();
    for link in doc.select(&links) {
        let target = link.value().attr("href")?.trim_start_matches('#');
        let label = lines(link).join(" ");
        if label.is_empty() || days.iter().any(|d: &Day| d.label == label) {
            continue;
        }
        if let Some(pane) = doc.select(&any).find(|e| e.value().attr("id") == Some(target)) {
            days.push(Day { label, shows: shows_in(&lines(pane)) });
        }
    }
    if !days.is_empty() {
        return Some(days);
    }
    let shows = shows_in(&lines(doc.root_element()));
    (!shows.is_empty()).then(|| vec![Day { label: String::new(), shows }])
}

/// Feste Inhalte der Startseite, die sich ändern dürfen.
#[derive(Debug, Clone, Default)]
pub struct Home {
    /// (Titel, Rhythmus)
    pub regulars: Vec<(String, String)>,
    /// (Frage, Antwort)
    pub faq: Vec<(String, String)>,
}

pub fn parse_home(html: &str) -> Home {
    let doc = Html::parse_document(html);
    let body = Selector::parse("body").unwrap();
    let text = doc.select(&body).next().map(lines).unwrap_or_default();
    let mut home = Home::default();
    for pair in text.windows(2) {
        if pair[0].starts_with("Jeden ") && pair[0].contains("Uhr") {
            home.regulars.push((pair[1].clone(), pair[0].clone()));
        }
    }
    if let Some(at) = text.iter().position(|l| l == "Häufige Fragen") {
        let mut i = at + 1;
        while i + 1 < text.len() && text[i].ends_with('?') {
            home.faq.push((text[i].clone(), text[i + 1].clone()));
            i += 2;
        }
    }
    home
}

/// "Mittwoch 23. Dezember 2026" -> Datum
pub fn date_of(label: &str) -> Option<NaiveDate> {
    const MONTHS: [&str; 12] = [
        "Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September",
        "Oktober", "November", "Dezember",
    ];
    let mut words = label.split_whitespace().rev();
    let year = words.next()?.parse().ok()?;
    let month = MONTHS.iter().position(|m| Some(*m) == words.clone().next())? as u32 + 1;
    words.next();
    let day = words.next()?.trim_end_matches('.').parse().ok()?;
    NaiveDate::from_ymd_opt(year, month, day).filter(|d| d.year() == year)
}

impl Show {
    pub fn is_on(&self, now: NaiveTime) -> bool {
        if self.end > self.start {
            now >= self.start && now < self.end
        } else {
            now >= self.start // läuft über Mitternacht
        }
    }
    pub fn time_text(&self) -> String {
        format!("{} – {}", self.start.format("%H:%M"), self.end.format("%H:%M"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r##"<ul><li><a href="#step-0">Mittwoch 23. Dezember 2026</a></li>
      <li><a href="#step-1">Donnerstag 24. Dezember 2026</a></li></ul>
      <div id="step-0"><img src="a.png"><h6>Abendsendung</h6><p>mit Alex</p>
        <p>20:00 bis 21:00 Uhr</p><p>Mixed</p></div>
      <div id="step-1"><p>Es sind noch keine Sendungen für diesen Tag eingetragen</p></div>"##;

    #[test]
    fn reads_days_and_shows() {
        let days = parse(PAGE).unwrap();
        assert_eq!(days.len(), 2);
        assert_eq!(days[0].shows[0].title, "Abendsendung");
        assert_eq!(days[0].shows[0].host, "Alex");
        assert_eq!(days[0].shows[0].genre, "Mixed");
        assert!(days[1].shows.is_empty());
        assert_eq!(date_of(&days[0].label), NaiveDate::from_ymd_opt(2026, 12, 23));
    }

    #[test]
    fn split_host_and_no_panes() {
        let days = parse("<h6>Nacht</h6><span>mit</span><b>Kim</b><p>23:00 bis 01:00 Uhr</p>").unwrap();
        assert_eq!(days[0].shows[0].host, "Kim");
        assert!(days[0].shows[0].is_on(NaiveTime::from_hms_opt(23, 30, 0).unwrap()));
    }

    #[test]
    fn reads_regulars_and_faq() {
        let h = parse_home("<body><p>Jeden Freitag von 20 bis 21 Uhr</p><p>Freitagsshow</p><h4>Häufige Fragen</h4><b>Wie?</b><p>So.</p><p>Ende</p></body>");
        assert_eq!(h.regulars, [("Freitagsshow".to_string(), "Jeden Freitag von 20 bis 21 Uhr".to_string())]);
        assert_eq!(h.faq, [("Wie?".to_string(), "So.".to_string())]);
    }

    #[test]
    fn unrelated_page_is_rejected() {
        assert!(parse("<p>Wartungsarbeiten</p>").is_none());
    }
}
