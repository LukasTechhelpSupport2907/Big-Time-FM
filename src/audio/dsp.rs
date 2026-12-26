//! Klang: Equalizer, Verstärkung mit Begrenzer und Spektrum für die Anzeige.
//! Läuft direkt im Audio-Callback, damit Regler sofort wirken.
use std::f32::consts::PI;
use std::sync::atomic::{AtomicU32, Ordering};

pub const EQ_HZ: [f32; 6] = [60.0, 170.0, 400.0, 1000.0, 3500.0, 10000.0];
pub const EQ_NAMES: [&str; 6] = ["60", "170", "400", "1k", "3,5k", "10k"];
pub const EQ_RANGE: f32 = 12.0;
pub const BARS: usize = 32;

/// Von Oberfläche und Audio-Callback gemeinsam genutzte Werte (f32 als Bits).
#[derive(Default)]
pub struct Sound {
    eq: [AtomicU32; 6],
    boost: AtomicU32,
    spectrum: [AtomicU32; BARS],
}

fn put(a: &AtomicU32, v: f32) {
    a.store(v.to_bits(), Ordering::Relaxed);
}
fn get(a: &AtomicU32) -> f32 {
    f32::from_bits(a.load(Ordering::Relaxed))
}

impl Sound {
    /// `eq` und `boost` in Dezibel.
    pub fn set(&self, eq: [f32; 6], boost: f32) {
        for (a, v) in self.eq.iter().zip(eq) {
            put(a, v.clamp(-EQ_RANGE, EQ_RANGE));
        }
        put(&self.boost, boost.clamp(0.0, EQ_RANGE));
    }
    pub fn spectrum(&self) -> [f32; BARS] {
        std::array::from_fn(|i| get(&self.spectrum[i]))
    }
    pub fn clear_spectrum(&self) {
        self.spectrum.iter().for_each(|a| put(a, 0.0));
    }
}

#[derive(Clone, Copy, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn set(&mut self, b: [f32; 3], a: [f32; 3]) {
        (self.b0, self.b1, self.b2) = (b[0] / a[0], b[1] / a[0], b[2] / a[0]);
        (self.a1, self.a2) = (a[1] / a[0], a[2] / a[0]);
    }
    /// Glockenfilter nach dem "Audio EQ Cookbook" von R. Bristow-Johnson.
    fn peak(&mut self, rate: f32, hz: f32, q: f32, db: f32) {
        let a = 10f32.powf(db / 40.0);
        let w = 2.0 * PI * hz.min(rate * 0.45) / rate;
        let alpha = w.sin() / (2.0 * q);
        self.set([1.0 + alpha * a, -2.0 * w.cos(), 1.0 - alpha * a], [1.0 + alpha / a, -2.0 * w.cos(), 1.0 - alpha / a]);
    }
    fn band(&mut self, rate: f32, hz: f32, q: f32) {
        let w = 2.0 * PI * hz.min(rate * 0.45) / rate;
        let alpha = w.sin() / (2.0 * q);
        self.set([alpha, 0.0, -alpha], [1.0 + alpha, -2.0 * w.cos(), 1.0 - alpha]);
    }
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

/// Unterhalb von 0,8 unverändert, darüber weich auf höchstens 1,0 begrenzt.
pub fn limit(x: f32) -> f32 {
    let a = x.abs();
    if a <= 0.8 { x } else { x.signum() * (0.8 + 0.2 * ((a - 0.8) / 0.2).tanh()) }
}

pub struct Dsp {
    rate: f32,
    eq: [[Biquad; 2]; 6],
    applied: [f32; 6],
    bars: [Biquad; BARS],
    peaks: [f32; BARS],
    gain: f32,
}

impl Dsp {
    pub fn new(rate: u32) -> Self {
        let rate = rate as f32;
        let mut bars = [Biquad::default(); BARS];
        for (i, f) in bars.iter_mut().enumerate() {
            f.band(rate, 45.0 * (14000.0f32 / 45.0).powf(i as f32 / (BARS - 1) as f32), 4.0);
        }
        Self { rate, eq: Default::default(), applied: [f32::NAN; 6], bars, peaks: [0.0; BARS], gain: 1.0 }
    }

    /// Einmal pro Audioblock: Regler übernehmen.
    pub fn prepare(&mut self, sound: &Sound) {
        for i in 0..6 {
            let db = get(&sound.eq[i]);
            if db != self.applied[i] {
                for f in &mut self.eq[i] {
                    f.peak(self.rate, EQ_HZ[i], 1.0, db);
                }
                self.applied[i] = db;
            }
        }
        self.gain = 10f32.powf(get(&sound.boost) / 20.0);
        self.peaks = [0.0; BARS];
    }

    pub fn frame(&mut self, mut left: f32, mut right: f32, volume: f32) -> (f32, f32) {
        for [l, r] in &mut self.eq {
            left = l.run(left);
            right = r.run(right);
        }
        left *= self.gain;
        right *= self.gain;
        let mono = (left + right) * 0.5;
        for (f, peak) in self.bars.iter_mut().zip(&mut self.peaks) {
            *peak = peak.max(f.run(mono).abs());
        }
        (limit(left) * volume, limit(right) * volume)
    }

    pub fn publish(&self, sound: &Sound) {
        for (a, p) in sound.spectrum.iter().zip(self.peaks) {
            put(a, (p * 2.2).min(1.0).sqrt());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn loudness(eq: [f32; 6], boost: f32, hz: f32) -> f32 {
        let sound = Sound::default();
        sound.set(eq, boost);
        let mut dsp = Dsp::new(44100);
        dsp.prepare(&sound);
        (0..8000)
            .map(|i| {
                let x = 0.1 * (2.0 * PI * hz * i as f32 / 44100.0).sin();
                dsp.frame(x, x, 1.0).0.abs()
            })
            .skip(2000)
            .fold(0.0, f32::max)
    }

    #[test]
    fn equalizer_and_boost() {
        assert!((loudness([0.0; 6], 0.0, 1000.0) - 0.1).abs() < 0.002);
        let mut eq = [0.0; 6];
        eq[3] = 6.0;
        assert!((loudness(eq, 0.0, 1000.0) - 0.2).abs() < 0.01);
        assert!((loudness([0.0; 6], 6.0, 1000.0) - 0.2).abs() < 0.01);
    }

    #[test]
    fn limiter_never_clips() {
        for x in [-9.0, -1.0, 0.5, 1.0, 40.0] {
            assert!(limit(x).abs() <= 1.0);
        }
        assert_eq!(limit(0.5), 0.5);
    }
}
