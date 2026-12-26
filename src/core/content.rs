//! Team- und Karriereseite des Senders. Wird von der Webseite gelesen, damit
//! Änderungen von selbst erscheinen; der mitgebaute Stand dient als Rückfall.
use scraper::{ElementRef, Html, Selector};

#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub name: String,
    pub about: String,
    pub people: Vec<(String, String)>,
}

#[derive(Clone, Debug, Default)]
pub struct Career {
    pub intro: String,
    pub offers: Vec<(String, String)>,
    pub requirements: Vec<String>,
}

const TEAM: &str = include_str!("../../recherche/seite-team.html");
const CAREER: &str = include_str!("../../recherche/seite-karriere.html");

fn words(el: ElementRef) -> String {
    el.text().collect::<Vec<_>>().join(" ").split_whitespace().collect::<Vec<_>>().join(" ")
}

fn body_lines(html: &str) -> Vec<String> {
    let doc = Html::parse_document(html);
    let body = Selector::parse("body").unwrap();
    let Some(body) = doc.select(&body).next() else { return Vec::new() };
    body.text().map(|t| t.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|t| !t.is_empty()).collect()
}

/// Muster im Text: Gruppenname, Beschreibung ("Wir ..."), dann Name, Rolle, "Mehr Infos".
pub fn parse_team(html: &str) -> Option<Vec<Group>> {
    let lines = body_lines(html);
    let mut groups: Vec<Group> = Vec::new();
    for i in 0..lines.len() {
        if lines[i].starts_with("Wir ") && i > 0 && lines[i].ends_with('.') {
            groups.push(Group { name: lines[i - 1].clone(), about: lines[i].clone(), people: Vec::new() });
        } else if lines[i] == "Mehr Infos"
            && i >= 2
            && let Some(g) = groups.last_mut()
        {
            g.people.push((lines[i - 2].clone(), lines[i - 1].clone()));
        }
    }
    groups.retain(|g| !g.people.is_empty());
    (!groups.is_empty()).then_some(groups)
}

pub fn parse_career(html: &str) -> Option<Career> {
    let doc = Html::parse_document(html);
    let lines = body_lines(html);
    let at = lines.iter().position(|l| l == "Werde Teil unseres Teams")?;
    let mut career = Career { intro: lines.get(at + 1)?.clone(), ..Career::default() };
    if let Some(from) = lines.iter().position(|l| l == "Über uns") {
        let mut i = from + 1;
        while i + 1 < lines.len() && lines[i].chars().count() < 40 && lines[i + 1].chars().count() > 40 && career.offers.len() < 6 {
            career.offers.push((lines[i].clone(), lines[i + 1].clone()));
            i += 2;
        }
    }
    let item = Selector::parse("li").unwrap();
    career.requirements = doc.select(&item).map(words).filter(|t| t.starts_with("Du ")).collect();
    Some(career)
}

pub fn team() -> Vec<Group> {
    parse_team(TEAM).unwrap_or_default()
}
pub fn career() -> Career {
    parse_career(CAREER).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_real_pages() {
        let team = team();
        assert!(team.len() >= 4, "{team:?}");
        assert_eq!(team[0].name, "Radioleitung");
        assert_eq!(team[0].people[0].0, "DJipgen");
        let c = career();
        assert!(c.intro.starts_with("Wir suchen"));
        assert!(c.offers.len() >= 3, "{:?}", c.offers);
        assert!(c.requirements.len() >= 3, "{:?}", c.requirements);
    }
}
