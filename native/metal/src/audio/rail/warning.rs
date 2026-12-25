//! The voice of the signal equipment in the cab: a buzzer while the train is
//! too fast, and a chime when the speed shown changes. The pitches are
//! estimates, see docs/seoul-audio.md.
use super::{ramp, sin, unit};
use seoul_port::around::Signal;

/// Set by what they add in a standing cab, out of a small loudspeaker, which
/// is loudest where they sound.
const BUZZER: f64 = 0.022;
const CHIME: f64 = 0.02;
/// Changes within so many seconds after the chime are told by the next one.
const APART: f64 = 5.;

pub(super) struct Warning {
    rate: f64,
    goal: Signal,
    /// Seconds of the buzzer, and whether it still sounds.
    time: f64,
    level: f64,
    phase: f64,
    /// Seconds since the chime, and whether for a lower speed.
    age: f64,
    lower: bool,
    /// The speed of the last chime, or the first that was shown.
    told: Option<f64>,
}

impl Warning {
    pub fn new(rate: f64) -> Self {
        Self { rate, goal: Signal::default(), time: 0., level: 0., phase: 0., age: f64::INFINITY, lower: false, told: None }
    }
    pub fn set(&mut self, goal: Signal) {
        let was = std::mem::replace(&mut self.goal, goal);
        if !goal.shown {
            self.told = None;
        } else if goal.limit > 0. {
            let told = *self.told.get_or_insert(goal.limit);
            if goal.limit != told && self.age > APART {
                (self.age, self.lower) = (0., goal.limit < told);
                self.told = Some(goal.limit);
            }
        }
        if goal.alarm && !was.alarm {
            self.time = 0.;
        }
    }
    /// `cab`: how much the listener sits there. Little goes through its wall.
    pub fn render(&mut self, [left, right]: [&mut [f32]; 2], cab: f64) {
        if !self.goal.alarm && self.level < 1e-4 && self.age > 1. {
            self.age += left.len() as f64 / self.rate;
            return;
        }
        let gain = 0.04 + 0.96 * cab;
        let inv = 1. / self.rate;
        for (left, right) in left.iter_mut().zip(right) {
            self.level += (f64::from(self.goal.alarm) - self.level) * 400. * inv;
            self.time += inv;
            self.phase = (self.phase + 1960. * inv).fract();
            // Five a second.
            let beat = (self.time * 5.).fract() / 5.;
            let on = ramp(0., 0.004, beat) * (1. - ramp(0.1, 0.106, beat));
            let buzzer = BUZZER * self.level * on * (sin(self.phase) + 0.3 * sin(3. * self.phase));
            let mut chime = 0.;
            let t = self.age;
            self.age += inv;
            if t < 1. {
                // Up for more speed, down for less.
                let [first, then] = if self.lower { [1318.5, 1046.5] } else { [1046.5, 1318.5] };
                for (hz, at) in [(first, 0.), (then, 0.16)] {
                    let s = t - at;
                    if s > 0. {
                        let ring = sin(hz * s) + 0.22 * sin(2.76 * hz * s) * (-9. * s).exp();
                        chime += CHIME * unit(s / 0.003) * (-7. * s).exp() * ring;
                    }
                }
            }
            let x = gain * (buzzer + chime);
            *left = (f64::from(*left) + 0.9 * x) as f32;
            *right = (f64::from(*right) + x) as f32;
        }
    }
}
