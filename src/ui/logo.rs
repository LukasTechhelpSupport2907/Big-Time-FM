//! Logo-Varianten: hell/dunkel, Akzentfarbe und Schmuck je Anlass.
//! Grundlage ist immer das Original des Senders; der Schmuck wird darübergezeichnet.
use crate::core::season::Logo;
use image::{Rgba, RgbaImage, imageops};
use resvg::{tiny_skia, usvg};

const LIGHT: &[u8] = include_bytes!("../../assets/logo/hell.png");
const DARK: &[u8] = include_bytes!("../../assets/logo/dunkel.png");
const XMAS: &[u8] = include_bytes!("../../assets/logo/weihnachten.png");

/// Ersetzt das Orange des Kabels durch die Akzentfarbe.
fn recolor(img: &mut RgbaImage, accent: [u8; 3]) {
    for p in img.pixels_mut() {
        let [r, g, b, a] = p.0;
        if a == 0 || r < 150 || b > 90 || g < 50 || g > 180 || r <= g.saturating_add(40) {
            continue;
        }
        let k = r as f32 / 244.0;
        let c = accent.map(|v| (v as f32 * k).min(255.0) as u8);
        *p = Rgba([c[0], c[1], c[2], a]);
    }
}

/// Das Weihnachtslogo ist schwarz beschriftet; für dunklen Grund wird Schwarz und Weiß getauscht.
fn invert_grey(img: &mut RgbaImage) {
    for p in img.pixels_mut() {
        let [r, g, b, a] = p.0;
        let (max, min) = (r.max(g).max(b), r.min(g).min(b));
        if max - min < 30 {
            *p = Rgba([255 - r, 255 - g, 255 - b, a]);
        }
    }
}

/// Schmuck in einem 1100×370-Feld; das Logo liegt bei (50, 70).
fn decoration(logo: Logo, accent: &str) -> Option<String> {
    let flake = |x: f32, y: f32, r: f32| {
        let mut s = format!("<g stroke='#7fb8e8' stroke-width='5' stroke-linecap='round' transform='translate({x} {y})'>");
        for a in [0, 60, 120] {
            s += &format!("<path d='M{} 0H{r}M{} {}L{} 0L{} {}' transform='rotate({a})' fill='none'/>", -r, r * 0.55, -r * 0.25, r * 0.8, r * 0.55, r * 0.25);
        }
        s + "</g>"
    };
    let burst = |x: f32, y: f32, r: f32, color: &str| {
        let mut s = format!("<g stroke='{color}' stroke-width='6' stroke-linecap='round' transform='translate({x} {y})'>");
        for i in 0..12 {
            s += &format!("<path d='M0 {}V{}' transform='rotate({})'/>", -r * 0.4, -r, i * 30);
        }
        s + "</g>"
    };
    let flower = |x: f32, y: f32, r: f32, color: &str| {
        let mut s = format!("<g transform='translate({x} {y})' fill='{color}'>");
        for i in 0..5 {
            s += &format!("<ellipse cy='{}' rx='{}' ry='{}' transform='rotate({})'/>", -r * 0.6, r * 0.36, r * 0.55, i * 72);
        }
        s + &format!("<circle r='{}' fill='#ffd23f'/></g>", r * 0.28)
    };
    let egg = |x: f32, y: f32, color: &str, turn: i32| {
        format!("<g transform='translate({x} {y}) rotate({turn})'><path d='M0 -42C22 -42 32 -5 32 10C32 30 18 40 0 40S-32 30 -32 10C-32 -5 -22 -42 0 -42Z' fill='{color}'/><path d='M-29 2l12 -9 12 9 12 -9 12 9 11 -8' fill='none' stroke='#fff' stroke-width='6'/></g>")
    };
    let leaf = |x: f32, y: f32, color: &str, turn: i32| {
        format!("<g transform='translate({x} {y}) rotate({turn})'><path d='M0 -34C28 -20 30 16 0 34C-30 16 -28 -20 0 -34Z' fill='{color}'/><path d='M0 -22V46' stroke='#7a3b12' stroke-width='4' fill='none'/></g>")
    };
    let body = match logo {
        Logo::Standard | Logo::Christmas => return None,
        Logo::Winter => [flake(45.0, 60.0, 32.0), flake(190.0, 40.0, 20.0), flake(640.0, 45.0, 26.0), flake(1040.0, 300.0, 34.0), flake(30.0, 320.0, 22.0)].concat()
            + "<path d='M62 82q30-26 62-6q20-22 52-4q-6 14-20 10q-10 22-24 2q-20 12-30 0q-18 26-26 2q-12 6-14-4z' fill='#fff' stroke='#7fb8e8' stroke-width='3'/>",
        Logo::NewYear => [burst(60.0, 60.0, 48.0, accent), burst(175.0, 40.0, 30.0, "#ffd23f"), burst(1035.0, 62.0, 55.0, "#ffd23f"), burst(1055.0, 310.0, 36.0, accent), burst(640.0, 42.0, 34.0, "#4fc3f7")].concat(),
        Logo::Spring => [flower(55.0, 70.0, 40.0, "#ff8fb1"), flower(125.0, 40.0, 24.0, "#ffb3c9"), flower(1045.0, 305.0, 44.0, "#ff8fb1"), flower(975.0, 335.0, 26.0, "#c6a4ff"), flower(40.0, 320.0, 28.0, "#c6a4ff")].concat()
            + "<path d='M70 100q30 30 20 70' stroke='#4caf50' stroke-width='8' fill='none' stroke-linecap='round'/>",
        Logo::Easter => [egg(55.0, 310.0, accent, -14), egg(120.0, 325.0, "#6cc24a", 8), egg(1045.0, 70.0, "#4fc3f7", 16), egg(985.0, 45.0, "#c6a4ff", -6)].concat(),
        Logo::Summer => {
            let mut sun = String::from("<g transform='translate(70 70)' stroke='#ffb300' stroke-width='9' stroke-linecap='round'>");
            for i in 0..8 {
                sun += &format!("<path d='M0 -44V-62' transform='rotate({})'/>", i * 45);
            }
            sun + "<circle r='32' fill='#ffd23f' stroke='none'/></g><path d='M60 345q45-28 90 0t90 0t90 0' fill='none' stroke='#29b6f6' stroke-width='10' stroke-linecap='round'/>"
        }
        Logo::Autumn => [leaf(55.0, 60.0, "#e65100", -35), leaf(140.0, 40.0, "#ffb300", 40), leaf(1040.0, 300.0, "#c62828", 25), leaf(970.0, 335.0, "#e65100", 80), leaf(40.0, 320.0, "#ffb300", 15)].concat(),
        Logo::Halloween => "<g transform='translate(70 75)'><ellipse rx='52' ry='44' fill='#ff7a00'/><ellipse rx='24' ry='44' fill='none' stroke='#c45500' stroke-width='5'/><path d='M-4 -42q0-18 16-22' stroke='#4caf50' stroke-width='10' fill='none'/><path d='M-28 -10l10-16 10 16zM10 -10l10-16 10 16zM-30 10q30 34 60 0l-12 6-8-6-10 8-10-8-8 6z' fill='#2a1400'/></g><g fill='#7b4bb3' transform='translate(1030 60)'><path d='M0 8q-10-22-44-18q14 8 10 24q14-10 22 4q6-8 12 4q6-12 12-4q8-14 22-4q-4-16 10-24q-34-4-44 18z'/></g><path d='M180 0v46' stroke='#999' stroke-width='3'/><circle cx='180' cy='54' r='11' fill='#555'/>".to_string(),
    };
    Some(format!("<svg xmlns='http://www.w3.org/2000/svg' width='1100' height='370'>{body}</svg>"))
}

pub fn compose(logo: Logo, dark: bool, accent: [u8; 3]) -> RgbaImage {
    let bytes = match logo {
        Logo::Christmas => XMAS,
        _ if dark => DARK,
        _ => LIGHT,
    };
    let mut base = image::load_from_memory(bytes).expect("eingebautes Logo").to_rgba8();
    if logo == Logo::Christmas {
        base = imageops::resize(&base, 1001, 1001 * base.height() / base.width(), imageops::FilterType::Lanczos3);
        if dark {
            invert_grey(&mut base);
        }
    }
    recolor(&mut base, accent);
    let hex = format!("#{:02x}{:02x}{:02x}", accent[0], accent[1], accent[2]);
    let Some(svg) = decoration(logo, &hex) else { return base };
    let mut canvas = RgbaImage::new(1100, 370);
    imageops::overlay(&mut canvas, &base, 50, 70);
    if let Ok(tree) = usvg::Tree::from_str(&svg, &usvg::Options::default())
        && let Some(mut pix) = tiny_skia::Pixmap::new(1100, 370)
    {
        resvg::render(&tree, tiny_skia::Transform::identity(), &mut pix.as_mut());
        let data = pix.pixels().iter().flat_map(|c| {
            let c = c.demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        });
        if let Some(deco) = RgbaImage::from_raw(1100, 370, data.collect()) {
            imageops::overlay(&mut canvas, &deco, 0, 0);
        }
    }
    canvas
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_variant_renders_and_takes_accent() {
        for logo in Logo::ALL {
            for dark in [false, true] {
                let img = compose(logo, dark, [30, 158, 106]);
                assert!(img.width() >= 1000, "{logo:?}");
                assert!(img.pixels().any(|p| p.0 == [30, 158, 106, 255] || (p.0[1] > 120 && p.0[0] < 60)), "{logo:?}");
            }
        }
    }

    /// Zum Ansehen: BTFM_LOGOS=ziel.png cargo test logo_sheet
    #[test]
    fn logo_sheet() {
        let Ok(path) = std::env::var("BTFM_LOGOS") else { return };
        let mut sheet = RgbaImage::new(1100, 370 * 9);
        for (x, y, p) in sheet.enumerate_pixels_mut() {
            let _ = (x, y);
            *p = Rgba([0, 0, 0, 0]);
        }
        let mut both = RgbaImage::from_pixel(2200, 370 * 9, Rgba([244, 242, 238, 255]));
        for (i, logo) in Logo::ALL.into_iter().enumerate() {
            imageops::overlay(&mut both, &compose(logo, false, [244, 113, 0]), 0, 370 * i as i64);
            imageops::overlay(&mut both, &RgbaImage::from_pixel(1100, 370, Rgba([17, 17, 20, 255])), 1100, 370 * i as i64);
            imageops::overlay(&mut both, &compose(logo, true, [123, 92, 240]), 1100, 370 * i as i64);
        }
        both.save(path).unwrap();
    }
}
