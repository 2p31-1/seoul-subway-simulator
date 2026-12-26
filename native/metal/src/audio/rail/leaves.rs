//! The doors of another train which stands beside the listener, and those of
//! the platform before it: air while the
//! leaves move and a knock where they stop. No recording was measured, see
//! docs/seoul-audio.md.
use super::{random, sin, smooth, unit};

const HISS: f64 = 0.055;
const KNOCK: f64 = 0.17;
/// Panels against their frame: frequency, level and decay per second.
const STEEL: [[f64; 3]; 5] = [[74., 0.8, 15.], [163., 0.6, 22.], [391., 0.5, 33.], [642., 0.4, 46.], [1240., 0.16, 70.]];
/// The doors further along: how much later in seconds, and how loud.
const ALONG: [[f64; 2]; 3] = [[0., 1.], [0.07, 0.45], [0.16, 0.28]];

pub(super) struct Leaves {
    rate: f64,
    seed: i32,
    open: f64,
    /// Seconds since they last moved, and since they last came to their end.
    still: f64,
    ended: f64,
    shut: bool,
    air: f64,
    low: f64,
    under: f64,
}

impl Leaves {
    pub fn new(rate: f64) -> Self {
        Self { rate, seed: 40_503, open: 0., still: f64::INFINITY, ended: f64::INFINITY, shut: false, air: 0., low: 0., under: 0. }
    }

    /// `open` is from 0 to 1 and comes with the frames.
    pub fn render(&mut self, [left, right]: [&mut [f32]; 2], open: f64, level: f64, pan: f64) {
        let inv = 1. / self.rate;
        let moved = open - self.open;
        self.open = open;
        // Another train took the place of the last one.
        if moved.abs() > 0.5 {
            (self.still, self.ended) = (f64::INFINITY, f64::INFINITY);
        } else if moved != 0. {
            self.still = 0.;
            if open <= 0. || open >= 1. {
                (self.ended, self.shut) = (0., open <= 0.);
            }
        }
        // Frames are further apart than blocks.
        let moving = self.still < 0.1 && self.ended > 0.1;
        self.still += left.len() as f64 * inv;
        if !moving && self.air < 1e-4 && self.ended > 0.8 {
            self.air = 0.;
            return;
        }
        let glide = 1. - (-inv * if moving { 40. } else { 9. }).exp();
        let [dark, floor] = [2600., 260.].map(|hz: f64| 1. - (-super::TAU * hz * inv).exp());
        let sides = [(1. - pan).sqrt(), (1. + pan).sqrt()];
        for (left, right) in left.iter_mut().zip(right) {
            let noise = random(&mut self.seed);
            self.low += dark * (noise - self.low);
            self.under += floor * (self.low - self.under);
            self.air = smooth(self.air, f64::from(moving), glide);
            let mut x = HISS * self.air * (self.low - self.under);
            for [late, share] in ALONG {
                let t = self.ended - late;
                if (0. ..0.6).contains(&t) {
                    let steel: f64 = STEEL.iter().map(|[hz, level, decay]| level * sin(hz * t) * (-decay * t).exp()).sum();
                    let rubber = 2. * (self.low - self.under) * (-38. * t).exp();
                    x += KNOCK * share * if self.shut { 1. } else { 0.55 } * unit(t / 0.002) * (steel + rubber);
                }
            }
            self.ended += inv;
            *left += (level * sides[0] * x) as f32;
            *right += (level * sides[1] * x) as f32;
        }
    }
}
