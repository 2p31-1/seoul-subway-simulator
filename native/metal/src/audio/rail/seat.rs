//! Sitting down on a bench of the saloon and getting up again: clothes on the
//! cushion, and the weight which it takes. Estimates, see docs/seoul-audio.md.
use super::{random, sin, unit};

const CLOTH: f64 = 0.1;
const WEIGHT: f64 = 0.11;

pub(super) struct Seat {
    rate: f64,
    seed: i32,
    /// `None` where there is no seat to take.
    seated: Option<bool>,
    since: f64,
    low: f64,
    under: f64,
}

impl Seat {
    pub fn new(rate: f64) -> Self {
        Self { rate, seed: 7_321, seated: None, since: f64::INFINITY, low: 0., under: 0. }
    }
    /// Comes with every frame.
    pub fn set(&mut self, seated: Option<bool>) {
        if self.seated.is_some() && seated.is_some() && seated != self.seated {
            self.since = 0.;
        }
        self.seated = seated;
    }
    pub fn render(&mut self, [left, right]: [&mut [f32]; 2]) {
        const LONG: f64 = 0.7;
        if self.since > LONG {
            return;
        }
        let inv = 1. / self.rate;
        let down = self.seated == Some(true);
        let [dark, floor] = [2100., 420.].map(|hz: f64| 1. - (-super::TAU * hz * inv).exp());
        for (left, right) in left.iter_mut().zip(right) {
            let t = self.since;
            self.since += inv;
            self.low += dark * (random(&mut self.seed) - self.low);
            self.under += floor * (self.low - self.under);
            // Down: the coat, the bench, then settling. Up: one long brush.
            let swell = |from: f64, long: f64| {
                let s = unit((t - from) / long);
                (std::f64::consts::PI * s).sin().powi(2)
            };
            let cloth = if down { 0.6 * swell(0., 0.2) + swell(0.14, 0.24) + 0.35 * swell(0.42, 0.22) } else { 0.75 * swell(0., 0.38) };
            let s = t - 0.17;
            let weight = if down && s > 0. {
                unit(s / 0.006) * (sin(58. * s) * (-17. * s).exp() + 0.5 * sin(121. * s) * (-26. * s).exp())
            } else {
                0.
            };
            let x = CLOTH * cloth * (self.low - self.under) + WEIGHT * weight;
            *left += x as f32;
            *right += x as f32;
        }
    }
}
