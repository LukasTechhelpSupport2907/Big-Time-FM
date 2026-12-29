//! Liest eine Unterseite des Senders als schlichte Folge aus Überschriften,
//! Absätzen und Links, damit die App sie selbst darstellen kann.
use scraper::{Html, Node, Selector};

#[derive(Clone, Debug, PartialEq)]
pub enum Block {
    Heading(String),
    Text(String),
    Bullet(String),
    Link(String, String),
}

pub const JUNIOR_STREAM: &str = "https://stream.bigtimefm.de/btfm_junior.mp3";

fn squeeze<'a>(parts: impl Iterator<Item = &'a str>) -> String {
    parts.collect::<Vec<_>>().join(" ").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Relative Adressen der Seite in vollständige verwandeln.
fn target(href: &str) -> Option<String> {
    if href.starts_with("https://") {
        return Some(href.into());
    }
    let path = href.trim_start_matches('.').trim_start_matches('/');
    (!href.starts_with('#') && !href.contains(':') && !path.is_empty()).then(|| format!("/{path}"))
}

pub fn read(html: &str) -> Vec<Block> {
    let doc = Html::parse_document(html);
    let wanted = Selector::parse("h1, h2, h3, h4, h5, h6, p, li, a, summary, div, span, strong").unwrap();
    let mut out: Vec<Block> = Vec::new();
    for el in doc.select(&wanted) {
        // Kopf, Fuß und Menü wiederholen sich auf jeder Seite
        let chrome = el.ancestors().filter_map(|n| match n.value() {
            Node::Element(e) => Some(e.name()),
            _ => None,
        });
        if chrome.into_iter().any(|n| matches!(n, "header" | "footer" | "nav" | "script" | "style")) {
            continue;
        }
        let name = el.value().name();
        // Lose Kästen nur, wenn sie selbst den Text tragen und nicht schon in einem Absatz stecken
        if matches!(name, "div" | "span" | "strong") {
            let inside = el.ancestors().filter_map(|n| match n.value() {
                Node::Element(e) => Some(e.name()),
                _ => None,
            });
            let used = inside.into_iter().any(|n| matches!(n, "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "p" | "li" | "a" | "summary" | "button"));
            if used {
                continue;
            }
        }
        // Bei losen Kästen nur der eigene Text, sonst käme der Inhalt doppelt
        let text = if matches!(name, "div" | "span" | "strong") {
            squeeze(el.children().filter_map(|c| c.value().as_text().map(|t| &**t)))
        } else {
            squeeze(el.text())
        };
        if text.chars().filter(|c| c.is_alphanumeric()).count() == 0 {
            continue;
        }
        let block = match name {
            "a" => match el.value().attr("href").and_then(target) {
                Some(url) => Block::Link(text, url),
                None => continue,
            },
            "li" => Block::Bullet(text),
            "p" | "div" | "span" | "strong" => Block::Text(text),
            _ => Block::Heading(text),
        };
        if !out.contains(&block) {
            out.push(block);
        }
    }
    out.truncate(300);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_real_career_page() {
        let blocks = read(include_str!("../../recherche/seite-karriere.html"));
        assert!(blocks.iter().any(|b| matches!(b, Block::Heading(h) if h == "Werde Teil unseres Teams")), "{blocks:?}");
        assert!(blocks.iter().any(|b| matches!(b, Block::Text(t) | Block::Heading(t) if t.contains("Verschiedene Musikrichtungen"))), "{blocks:?}");
        assert!(blocks.iter().any(|b| matches!(b, Block::Bullet(t) if t.contains("150 legal"))), "{blocks:?}");
    }

    #[test]
    fn skips_menu_and_builds_links() {
        let blocks = read(r##"<nav><p>Menü</p></nav><p>Text</p><a href="./junior">Junior</a><a href="#x">Anker</a>"##);
        assert_eq!(blocks, [Block::Text("Text".into()), Block::Link("Junior".into(), "/junior".into())]);
    }
}
