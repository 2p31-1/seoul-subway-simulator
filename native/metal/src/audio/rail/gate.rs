//! The doors of the platform, which shut after those of the train: on some
//! stations of lines 2 and 3 one note before they move and a short reed when
//! they meet. Measured in recordings from the platform, see docs/seoul-audio.md.
use super::{ramp, random, sin, unit};
use seoul_port::around::Gate;
use seoul_port::simulation::SCREEN_DOORS;

/// The note comes this long before the leaves move, and the reed this long
/// after it.
const BEFORE: f64 = 0.5;
const REED: f64 = 1.62;
/// 5 dB above the warning of the train as it reaches the platform. The reed
/// has its strongest partial 12 dB below the note.
const NOTE: f64 = 0.06;
const LOUD: f64 = 0.015;
const HZ: f64 = 532.;
const NOTES: [[f64; 2]; 3] = [[1., 1.], [2., 0.045], [3., 0.025]];
const REED_HZ: f64 = 353.2;
const REEDS: [f64; 8] = [0.06, 0.5, 1., 0.56, 0.8, 0.16, 0.03, 0.04];
const LONG: f64 = 0.72;
/// Leaves of glass on rollers, and two rubber edges. Estimates.
const ROLL: f64 = 0.02;
const KNOCK: f64 = 0.02;
const EDGE: [[f64; 3]; 4] = [[88., 0.5, 22.], [176., 0.4, 28.], [410., 0.2, 40.], [2600., 0.03, 60.]];
/// Seconds after which nothing of it is left.
const END: f64 = 5.;

pub(super) struct Gates {
    rate: f64,
    seed: i32,
    goal: Option<Gate>,
    /// Seconds of the simulation since the doors were told to shut.
    time: f64,
    low: f64,
    under: f64,
}

impl Gates {
    pub fn new(rate: f64) -> Self {
        Self { rate, seed: 90_001, goal: None, time: f64::INFINITY, low: 0., under: 0. }
    }
    /// Comes with every frame, and with `None` once the train is locked. What
    /// has begun is heard to its end.
    pub fn set(&mut self, gate: Option<Gate>, before: Option<Gate>) {
        let Some(g) = gate else { return };
        // Somebody who comes later does not hear half of it.
        if before.is_none() && (g.since < 1. || !self.heard()) {
            self.time = if g.since < 1. { g.since } else { f64::INFINITY };
        }
        self.goal = gate;
    }
    pub fn heard(&self) -> bool {
        self.time < END
    }
    /// Goes on unheard while the sound is off.
    pub fn skip(&mut self, seconds: f64) {
        self.time += seconds;
    }
    /// `pace`: seconds of the simulation in one of the listener. Pitches and
    /// decays do not follow it.
    pub fn render(&mut self, [left, right]: [&mut [f32]; 2], pace: f64) {
        let Some(g) = self.goal.filter(|_| self.heard() && pace > 0.) else { return };
        let [from, way] = SCREEN_DOORS;
        let step = pace / self.rate;
        let pole = |hz: f64| 1. - (-super::TAU * hz / self.rate).exp();
        let (top, bottom) = (pole(1300.), pole(220.));
        for (left, right) in left.iter_mut().zip(right) {
            let t = self.time;
            self.time += step;
            let since = |moment: f64| (t - moment) / pace;
            self.low += top * (random(&mut self.seed) - self.low);
            self.under += bottom * (self.low - self.under);
            let part = unit((t - from) / way);
            let mut x = if part < 1. { ROLL * sin(0.5 * part) * (self.low - self.under) } else { 0. };
            let met = since(from + way - 0.1);
            if (0. ..0.5).contains(&met) {
                let edge = unit(met / 0.002);
                x += KNOCK * edge * EDGE.iter().map(|[hz, level, decay]| level * sin(hz * met) * (-decay * met).exp()).sum::<f64>();
            }
            if g.note {
                let age = since(from - BEFORE);
                if (0. ..1.).contains(&age) {
                    let fade = ramp(0., 0.006, age) * (-9. * (age - 0.3).max(0.)).exp() * ramp(0., 0.1, 1. - age);
                    x += NOTE * fade * NOTES.iter().map(|[k, level]| level * sin(k * HZ * age)).sum::<f64>();
                }
                let age = since(from - BEFORE + REED);
                if (0. ..LONG).contains(&age) {
                    let fade = ramp(0., 0.05, age) * ramp(0., 0.09, LONG - age);
                    let reed: f64 = REEDS.iter().zip(1..).map(|(level, k)| level * sin(f64::from(k) * REED_HZ * age)).sum();
                    x += LOUD * fade * reed;
                }
            }
            let x = (g.near * x) as f32;
            *left += x;
            *right += x;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Peak in each tenth of a second.
    fn shut(note: bool, pace: f64) -> Vec<f32> {
        let mut gates = Gates::new(48000.);
        gates.set(Some(Gate { since: 0., note, near: 1. }), None);
        let (mut left, mut right) = (vec![0.; 6 * 48000], vec![0.; 6 * 48000]);
        for (l, r) in left.chunks_mut(128).zip(right.chunks_mut(128)) {
            gates.render([l, r], pace);
        }
        left.chunks(4800).map(|c| c.iter().fold(0_f32, |a, x| a.max(x.abs()))).collect()
    }

    #[test]
    fn a_note_comes_before_the_leaves_and_a_reed_when_they_meet() {
        let peaks = shut(true, 1.);
        println!("{peaks:.4?}");
        assert!(peaks[..16].iter().all(|p| *p == 0.));
        assert!((0.04..0.08).contains(&peaks[18]) && peaks[27] < 0.01);
        // By 3.7 s the knock has died away and the reed is alone.
        assert!((0.03..0.05).contains(&peaks[37]) && peaks[50..].iter().all(|p| *p == 0.));
        // Elsewhere only the leaves are heard, hardly.
        let plain = shut(false, 1.);
        assert!(plain[17] == 0. && plain.iter().all(|p| *p < 0.03) && plain[28] > 0.);
        // At twice the pace it is over in half the time.
        let fast = shut(true, 2.);
        assert!(fast[9] > 0.04 && fast[26..].iter().all(|p| *p == 0.), "{fast:.4?}");
    }

    #[test]
    fn what_shuts_without_sound_is_not_heard_later() {
        let mut gates = Gates::new(48000.);
        gates.set(Some(Gate { since: 0., note: true, near: 1. }), None);
        gates.skip(END);
        assert!(!gates.heard());
    }

    #[test]
    fn who_comes_late_hears_nothing_of_it() {
        let mut gates = Gates::new(48000.);
        gates.set(Some(Gate { since: 2.5, note: true, near: 1. }), None);
        assert!(!gates.heard());
        gates.set(Some(Gate { since: 0.02, note: true, near: 1. }), None);
        assert!(gates.heard());
    }
}
