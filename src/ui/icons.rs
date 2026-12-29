//! Eigene Strich-Icons, gezeichnet statt aus Emoji-Schriften.
use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, vec2};

#[derive(Clone, Copy)]
pub enum Icon {
    Radio,
    Globe,
    Calendar,
    Clock,
    Info,
    Sliders,
    Sound,
    Team,
    Bell,
    Speaker,
}

/// Zeichnet in ein 20x20-Feld um `c`.
pub fn draw(p: &Painter, icon: Icon, c: Pos2, color: Color32) {
    let s = Stroke::new(1.6, color);
    let at = |x: f32, y: f32| c + vec2(x, y);
    let line = |a: Pos2, b: Pos2| {
        p.line_segment([a, b], s);
    };
    match icon {
        Icon::Radio => {
            for (x, h) in [(-6.0, 4.0), (-2.0, 8.0), (2.0, 5.0), (6.0, 7.0)] {
                line(at(x, -h), at(x, h));
            }
        }
        Icon::Calendar => {
            p.rect_stroke(Rect::from_min_max(at(-8.0, -6.0), at(8.0, 8.0)), 2.0, s, StrokeKind::Middle);
            line(at(-8.0, -1.5), at(8.0, -1.5));
            line(at(-4.0, -8.5), at(-4.0, -4.0));
            line(at(4.0, -8.5), at(4.0, -4.0));
        }
        Icon::Clock => {
            p.circle_stroke(c, 8.0, s);
            p.add(Shape::line(vec![at(0.0, -5.0), c, at(4.0, 2.0)], s));
        }
        Icon::Globe => {
            p.circle_stroke(c, 8.0, s);
            p.add(Shape::line(vec![at(-8.0, 0.0), at(8.0, 0.0)], s));
            p.add(Shape::line(vec![at(0.0, -8.0), at(-4.0, -3.0), at(-4.0, 3.0), at(0.0, 8.0), at(4.0, 3.0), at(4.0, -3.0), at(0.0, -8.0)], s));
        }
        Icon::Info => {
            p.circle_stroke(c, 8.0, s);
            line(at(0.0, -1.0), at(0.0, 4.5));
            p.circle_filled(at(0.0, -4.0), 1.2, color);
        }
        Icon::Sound => {
            for (x, h) in [(-7.0, 1.0), (0.0, -4.0), (7.0, 3.0)] {
                line(at(x, -8.0), at(x, 8.0));
                p.circle_filled(at(x, h), 2.6, color);
            }
        }
        Icon::Team => {
            p.circle_stroke(at(-3.0, -3.5), 3.5, s);
            p.add(Shape::line(vec![at(-9.0, 8.0), at(-7.0, 3.5), at(-3.0, 2.0), at(1.0, 3.5), at(3.0, 8.0)], s));
            p.circle_stroke(at(5.0, -4.5), 2.6, s);
            p.add(Shape::line(vec![at(4.0, 0.5), at(8.0, 2.0), at(9.0, 6.0)], s));
        }
        Icon::Bell => {
            p.add(Shape::line(vec![at(-8.0, 4.0), at(-6.0, 2.0), at(-5.5, -4.0), at(-3.0, -6.5), at(0.0, -7.5), at(3.0, -6.5), at(5.5, -4.0), at(6.0, 2.0), at(8.0, 4.0), at(-8.0, 4.0)], s));
            p.circle_filled(at(0.0, 7.0), 2.0, color);
        }
        Icon::Speaker => {
            p.rect_stroke(Rect::from_min_max(at(-6.0, -8.5), at(6.0, 8.5)), 2.0, s, StrokeKind::Middle);
            p.circle_filled(at(0.0, -4.5), 1.4, color);
            p.circle_stroke(at(0.0, 2.5), 3.2, s);
        }
        Icon::Sliders => {
            p.circle_stroke(c, 3.0, s);
            p.circle_stroke(c, 6.5, s);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                line(c + 6.5 * vec2(a.cos(), a.sin()), c + 9.0 * vec2(a.cos(), a.sin()));
            }
        }
    }
}
