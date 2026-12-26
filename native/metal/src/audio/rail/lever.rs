//! The handles of the driving desk: a pawl falls into the next tooth at every
//! step, harder at N and at the stop of the emergency brake. Frequencies and
//! decays follow recordings of four desks, see docs/seoul-audio.md. How loud
//! it is against the train is an estimate.
use super::{random, sin, unit};
use seoul_port::around::{Desk, Lever};

const LEVEL: f64 = 0.3;
/// Seconds between the teeth when the handle is moved over several, so that
/// each is heard by itself. A longer throw is faster, to end within `THROW`.
/// Both are estimates: hands on one desk took about 80 to 140 ms.
const NEXT: f64 = 0.1;
const THROW: f64 = 0.6;
const FASTEST: f64 = 0.055;
/// The pawl bounces once: when, and how much of what is higher than this.
const BOUNCE: [f64; 3] = [0.031, 0.3, 700.];
/// Nothing is left of a blow after so many seconds.
const LONG: f64 = 0.3;

/// Frequency, level and decay per second of each mode, and the clatter.
struct Kind {
    modes: &'static [[f64; 3]],
    rough: f64,
}
/// The combined handle of the airport railroad.
static SINGLE: Kind = Kind {
    modes: &[
        [181., 0.5, 30.],
        [232., 0.42, 31.],
        [478., 0.34, 33.],
        [935., 0.34, 40.],
        [1481., 0.42, 48.],
        [2112., 0.42, 54.],
        [3140., 0.36, 66.],
        [5434., 0.26, 90.],
    ],
    rough: 1.,
};
/// The one of Line 5: hollow, without much above 2 kHz.
static HOLLOW: Kind = Kind {
    modes: &[
        [204., 0.25, 34.],
        [416., 0.3, 38.],
        [632., 0.75, 41.],
        [846., 0.4, 47.],
        [1426., 0.26, 60.],
        [1836., 0.46, 64.],
        [2850., 0.2, 85.],
    ],
    rough: 0.45,
};
/// The master controller with a ball, on a desk with two handles.
static POWER: Kind = Kind {
    modes: &[
        [84., 0.3, 30.],
        [246., 0.7, 32.],
        [449., 0.38, 38.],
        [866., 0.46, 45.],
        [1291., 0.26, 56.],
        [4250., 0.4, 82.],
        [5480., 0.38, 98.],
    ],
    rough: 0.85,
};
/// The brass handle of the brake valve beside it.
static BRAKE: Kind = Kind {
    modes: &[
        [246., 0.42, 40.],
        [372., 0.6, 44.],
        [768., 0.25, 55.],
        [2774., 0.25, 95.],
        [3258., 0.5, 100.],
        [3574., 0.5, 105.],
        [3790., 0.42, 110.],
        [4857., 0.2, 130.],
    ],
    rough: 0.9,
};
/// The reverser: small and light.
static KEY: Kind = Kind {
    modes: &[[354., 0.4, 55.], [741., 0.45, 70.], [2650., 0.3, 110.], [4149., 0.25, 130.], [5956., 0.45, 150.]],
    rough: 0.75,
};

#[derive(Clone, Copy)]
struct Blow {
    kind: &'static Kind,
    /// Seconds since it fell, below 0 while it is still to come.
    since: f64,
    weight: f64,
    pitch: f64,
}

pub(super) struct Levers {
    rate: f64,
    seed: i32,
    last: Option<Lever>,
    blows: [Option<Blow>; 16],
    low: f64,
    dull: f64,
}

impl Levers {
    pub fn new(rate: f64) -> Self {
        Self { rate, seed: 27_644_437, last: None, blows: [None; 16], low: 0., dull: 0. }
    }
    /// The handles stand elsewhere, and nobody moved them there.
    pub fn forget(&mut self) {
        self.last = None;
    }
    /// Comes with every frame. `None` where nobody drives.
    pub fn set(&mut self, lever: Option<Lever>) {
        let last = std::mem::replace(&mut self.last, lever);
        let (Some(from), Some(to)) = (last, lever) else { return };
        if from.desk != to.desk {
            return;
        }
        let waiting = self.blows.iter().flatten().filter(|b| b.since < 0.).count() as f64;
        let steps = (to.notch - from.notch).abs() + (to.reverser - from.reverser).abs();
        let gap = (THROW / (waiting + f64::from(steps)).max(1.)).clamp(FASTEST, NEXT);
        let way = (to.notch - from.notch).signum();
        let mut at = from.notch;
        while at != to.notch {
            let before = at;
            at += way;
            let kind = match to.desk {
                Desk::Single => &SINGLE,
                Desk::Hollow => &HOLLOW,
                Desk::Twin if at.max(before) > 0 => &POWER,
                Desk::Twin => &BRAKE,
            };
            let (weight, pitch) = match at {
                0 => (1.25, 0.92),
                -9 => (1.45, 0.8),
                _ => (1., 1.),
            };
            self.strike(kind, weight, pitch, gap);
        }
        for _ in 0..(to.reverser - from.reverser).abs() {
            self.strike(&KEY, 0.8, 1., gap);
        }
    }
    fn strike(&mut self, kind: &'static Kind, weight: f64, pitch: f64, gap: f64) {
        // No two teeth are quite alike.
        let weight = weight * (1. + 0.13 * random(&mut self.seed));
        let pitch = pitch * (1. + 0.035 * random(&mut self.seed));
        let before = self.blows.iter().flatten().map(|b| b.since).fold(f64::INFINITY, f64::min);
        let since = (before - gap).min(0.);
        // All are taken only after a dozen steps: the oldest gives way.
        let free = self.blows.iter().position(Option::is_none).unwrap_or_else(|| {
            let age = |i: &usize| self.blows[*i].map_or(0., |b| b.since);
            (0..self.blows.len()).max_by(|a, b| age(a).total_cmp(&age(b))).unwrap()
        });
        self.blows[free] = Some(Blow { kind, since, weight, pitch });
    }
    /// `cab`: how much the listener sits at the desk.
    pub fn render(&mut self, [left, right]: [&mut [f32]; 2], cab: f64) {
        if self.blows.iter().all(Option::is_none) {
            return;
        }
        // Little of it comes through the wall behind the driver.
        let gain = LEVEL * (0.02 + 0.98 * cab);
        let inv = 1. / self.rate;
        let [low, dull] = [900., 7500.].map(|hz: f64| 1. - (-super::TAU * hz * inv).exp());
        for (left, right) in left.iter_mut().zip(right) {
            let noise = random(&mut self.seed);
            self.dull += dull * (noise - self.dull);
            self.low += low * (self.dull - self.low);
            let rough = self.dull - self.low;
            let mut x = 0.;
            for blow in &mut self.blows {
                let Some(b) = blow else { continue };
                let t = b.since;
                b.since += inv;
                if t < 0. {
                    continue;
                }
                if t > LONG {
                    *blow = None;
                    continue;
                }
                let ring = |t: f64, above: f64| -> f64 {
                    if t < 0. {
                        return 0.;
                    }
                    let of = |[hz, level, decay]: &[f64; 3]| level * sin(hz * b.pitch * t) * (-decay * t).exp();
                    unit(t / 0.0006) * b.kind.modes.iter().filter(|m| m[0] > above).map(of).sum::<f64>()
                };
                let clatter = unit(t / 0.0003) * (1.1 * (-330. * t).exp() + 0.75 * (-58. * t).exp());
                let [later, share, above] = BOUNCE;
                x += b.weight * (ring(t, 0.) + share * ring(t - later, above) + b.kind.rough * clatter * rough);
            }
            let x = gain * x;
            // Both hands are in front, the left one a little nearer.
            *left = (f64::from(*left) + 1.05 * x) as f32;
            *right = (f64::from(*right) + 0.95 * x) as f32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const RATE: usize = 48_000;

    fn at(desk: Desk, notch: i32, reverser: i32) -> Option<Lever> {
        Some(Lever { desk, notch, reverser })
    }
    /// A second after the handles went from one place to another.
    fn moved(from: Option<Lever>, to: Option<Lever>, cab: f64) -> Vec<f32> {
        let mut levers = Levers::new(RATE as f64);
        levers.set(from);
        levers.set(to);
        let (mut left, mut right) = (vec![0.; RATE], vec![0.; RATE]);
        for (l, r) in left.chunks_mut(128).zip(right.chunks_mut(128)) {
            levers.render([l, r], cab);
        }
        left
    }
    fn power(x: &[f32], from: f64, to: f64) -> f32 {
        let x = &x[(from * RATE as f64) as usize..(to * RATE as f64) as usize];
        x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32
    }
    fn peak(x: &[f32]) -> f32 {
        x.iter().fold(0., |a, x| a.max(x.abs()))
    }

    #[test]
    fn a_step_is_one_short_blow() {
        for desk in [Desk::Single, Desk::Hollow, Desk::Twin] {
            for way in [1, -1] {
                let x = moved(at(desk, 2 * way, 1), at(desk, 3 * way, 1), 1.);
                let start = power(&x, 0., 0.008);
                let falls = [0.03, 0.06, 0.12].map(|t| 10. * (start / power(&x, t, t + 0.008)).log10());
                println!("{desk:?} {way:+}: peak {:.3}, after 30, 60 and 120 ms {falls:.0?} dB less", peak(&x));
                assert!((0.2..0.8).contains(&peak(&x)));
                // It does not scrape on, as the sample before it did.
                assert!(falls[0] > 3. && falls[1] > 10. && falls[2] > 22., "{falls:?}");
                assert!(x[RATE / 2..].iter().all(|x| *x == 0.));
            }
        }
    }

    #[test]
    fn a_throw_strikes_every_tooth() {
        let x = moved(at(Desk::Twin, 1, 1), at(Desk::Twin, 5, 1), 1.);
        for i in 0..4 {
            let t = NEXT * f64::from(i);
            let (now, before) = (power(&x, t, t + 0.006), if i > 0 { power(&x, t - 0.008, t - 0.002) } else { 0. });
            assert!(now > 3. * before, "{i}: {now} {before}");
        }
        assert!(power(&x, 0.7, 0.75) < 1e-9);
        // From full power to the emergency brake: the last one is not late.
        let x = moved(at(Desk::Single, 4, 1), at(Desk::Single, -9, 1), 1.);
        let (blow, before) = (power(&x, 0.66, 0.68), power(&x, 0.648, 0.658));
        assert!(blow > 3. * before && power(&x, 0.98, 1.) < 1e-9, "{before} {blow}");
    }

    #[test]
    fn places_differ_and_only_the_driver_hears_them() {
        let of = |from, to| moved(at(Desk::Single, from, 1), at(Desk::Single, to, 1), 1.);
        let level = |x: &[f32]| power(x, 0., 0.15);
        let (step, home, stop) = (level(&of(-3, -4)), level(&of(-1, 0)), level(&of(-8, -9)));
        let key = level(&moved(at(Desk::Single, 0, 0), at(Desk::Single, 0, 1), 1.));
        println!("step {step:.5}, N {home:.5}, emergency {stop:.5}, reverser {key:.5}");
        assert!(stop > step && home > step && key < step);
        assert!(peak(&of(-8, -9)) < 1.);
        let behind = moved(at(Desk::Single, 0, 1), at(Desk::Single, 1, 1), 0.);
        assert!(peak(&behind) < 0.03);
    }

    #[test]
    fn taking_the_desk_makes_no_sound() {
        assert!(moved(None, at(Desk::Single, -7, 1), 1.).iter().all(|x| *x == 0.));
        assert!(moved(at(Desk::Single, -7, 1), None, 1.).iter().all(|x| *x == 0.));
        assert!(moved(at(Desk::Single, 0, 1), at(Desk::Twin, 3, 1), 1.).iter().all(|x| *x == 0.));
    }
}
