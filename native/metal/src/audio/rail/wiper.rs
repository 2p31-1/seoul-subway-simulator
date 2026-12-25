//! The wipers of the windscreen: the blade rubs, its arm knocks where it turns
//! back, and on dry glass it judders. Levels and pitches are estimates, see
//! docs/seoul-audio.md.
use super::{random, sin, smooth, unit};
use seoul_port::around::Wiper;

const RUB: f64 = 0.115;
const KNOCK: f64 = 0.115;
const JUDDER: f64 = 0.07;

pub(super) struct Blade {
    rate: f64,
    seed: i32,
    goal: Wiper,
    /// Ways in a second, as told by the frames, and smoothed.
    wanted: f64,
    speed: f64,
    dry: f64,
    /// Which way it moves: 1, -1 or 0 at rest.
    way: f64,
    /// Seconds since the last frame and the last knock.
    since: f64,
    knocked: f64,
    slow: [f64; 2],
    fast: [f64; 2],
    phase: f64,
}

impl Blade {
    pub fn new(rate: f64) -> Self {
        Self {
            rate,
            seed: 12_917,
            goal: Wiper::default(),
            wanted: 0.,
            speed: 0.,
            dry: 0.,
            way: 0.,
            since: 0.,
            knocked: f64::INFINITY,
            slow: [0.; 2],
            fast: [0.; 2],
            phase: 0.,
        }
    }
    /// Comes with every frame.
    pub fn set(&mut self, goal: Wiper) {
        let moved = goal.at - self.goal.at;
        self.goal = goal;
        self.wanted = moved.abs() / self.since.clamp(0.02, 0.2);
        self.since = 0.;
        let way = if moved.abs() < 1e-3 { 0. } else { moved.signum() };
        if self.way != 0. && way != self.way && self.knocked > 0.15 {
            self.knocked = 0.;
        }
        self.way = way;
    }
    /// `near`: how loud it is where the listener sits.
    pub fn render(&mut self, [left, right]: [&mut [f32]; 2], near: f64) {
        let inv = 1. / self.rate;
        let block = left.len() as f64 * inv;
        self.since += block;
        if self.since > 0.3 {
            // No frames: the game stands still.
            self.wanted = 0.;
        }
        let glide = 1. - (-block * 30.).exp();
        self.speed = smooth(self.speed, self.wanted, glide);
        self.dry = smooth(self.dry, self.goal.dry, glide);
        if self.speed < 1e-3 && self.knocked > 0.2 {
            return;
        }
        let run = unit(self.speed / 2.).sqrt() * unit(self.speed / 0.05);
        let [low, high] = [650., 3200.].map(|hz: f64| 1. - (-super::TAU * hz * inv).exp());
        for (left, right) in left.iter_mut().zip(right) {
            let noise = [random(&mut self.seed), random(&mut self.seed)];
            // It catches and lets go some seventy times a second.
            self.phase = (self.phase + (55. + 14. * self.speed) * inv).fract();
            let judder = 1. - 2. * self.phase;
            let mut knock = 0.;
            if self.knocked < 0.2 {
                let t = self.knocked;
                self.knocked += inv;
                knock = unit(t / 0.002) * (sin(118. * t) * (-38. * t).exp() + 0.3 * sin(640. * t) * (-90. * t).exp());
            }
            let mut out = [0.; 2];
            for (k, out) in out.iter_mut().enumerate() {
                self.slow[k] += low * (noise[k] - self.slow[k]);
                self.fast[k] += high * (noise[k] - self.slow[k] - self.fast[k]);
                let rub = self.fast[k] * (1. + 0.5 * self.dry * judder);
                *out = near * (run * (RUB * rub + JUDDER * self.dry * judder) + KNOCK * knock);
            }
            *left = (f64::from(*left) + out[0]) as f32;
            *right = (f64::from(*right) + out[1]) as f32;
        }
    }
}
