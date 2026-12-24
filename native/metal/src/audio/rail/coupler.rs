//! The couplers meet those of a train which stands ahead: steel on steel, the
//! thud of the draft gear behind it, and its way back. No recording was
//! measured, see docs/seoul-audio.md.
use super::{random, sin, unit};
use seoul_port::around::Bump;

/// At 8 km/h, in the first car. From there on it is an accident.
const BLOW: f64 = 0.5;
const HARD: f64 = 8.;
/// Until the blow has come through a car, in seconds, and what a car takes.
const LATER: f64 = 0.02;
const LESS: f64 = 0.35;
/// Frequency, level and decay per second.
const STEEL: [[f64; 3]; 4] = [[212., 0.4, 19.], [487., 0.34, 27.], [913., 0.22, 38.], [1730., 0.12, 60.]];
const GEAR: [[f64; 3]; 2] = [[41., 0.9, 11.], [78., 0.6, 16.]];
/// The springs of the gear push back: when, and how much of the blow.
const BACK: [f64; 2] = [0.21, 0.3];

pub(super) struct Coupler {
    rate: f64,
    seed: i32,
    /// When the last blow fell. The outer `None` before the first frame, as
    /// a blow from before is not heard again.
    last: Option<Option<f64>>,
    since: f64,
    /// Level of the thud, and of the steel, which fades sooner on its way.
    level: [f64; 2],
    low: f64,
}

impl Coupler {
    pub fn new(rate: f64) -> Self {
        Self { rate, seed: 61_681, last: None, since: f64::INFINITY, level: [0.; 2], low: 0. }
    }
    /// Comes with every frame.
    pub fn set(&mut self, bump: Option<Bump>) {
        let at = bump.map(|b| b.at);
        if let Some(b) = bump.filter(|_| self.last.is_some_and(|last| last != at)) {
            let cars = b.cars as f64;
            let level = BLOW * unit(b.speed / HARD) / (1. + LESS * cars);
            self.level = [level, level / (1. + LESS * cars)];
            self.since = -LATER * cars;
        }
        self.last = Some(at);
    }
    pub fn render(&mut self, [left, right]: [&mut [f32]; 2]) {
        const LONG: f64 = 1.;
        if self.since > LONG {
            return;
        }
        let inv = 1. / self.rate;
        let dull = 1. - (-super::TAU * 1400. * inv).exp();
        let ring = |modes: &[[f64; 3]], t: f64| -> f64 {
            let edge = unit(t / 0.0015);
            edge * modes.iter().map(|[hz, level, decay]| level * sin(hz * t) * (-decay * t).exp()).sum::<f64>()
        };
        for (left, right) in left.iter_mut().zip(right) {
            let t = self.since;
            self.since += inv;
            if t < 0. {
                continue;
            }
            self.low += dull * (random(&mut self.seed) - self.low);
            let [thud, steel] = self.level;
            let mut x = thud * ring(&GEAR, t) + steel * (ring(&STEEL, t) + 0.8 * self.low * (-45. * t).exp());
            let back = t - BACK[0];
            if back > 0. {
                x += BACK[1] * (thud * ring(&GEAR, back) + 0.5 * steel * ring(&STEEL, back));
            }
            // Nothing is left to cut off at the end.
            let x = x * unit((LONG - t) / 0.1);
            *left += x as f32;
            *right += x as f32;
        }
    }
}
