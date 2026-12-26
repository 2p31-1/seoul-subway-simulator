//! The handles of the driving desk. A step is no note: the pawl leaves its
//! notch, falls into the next one some hundredths of a second later, and the
//! handle rattles after it. Each contact is a short burst of noise, made after
//! recordings that were only measured, see docs/seoul-audio.md. How loud it is
//! against the train is an estimate.
use super::traction::BodyMode;
use super::{TAU, random};
use seoul_port::around::{Desk, Lever};

const LEVEL: f64 = 0.125;
/// Octaves of the noise, and how wide each is: too wide to be heard as a note.
const BANDS: [f64; 7] = [125., 250., 500., 1000., 2000., 4000., 8000.];
const Q: f64 = 1.4;
/// Hz above which it fades.
const DULL: f64 = 3000.;
/// Seconds between the teeth when the handle is moved over several, so that
/// each is heard by itself. A longer throw is faster, to end within `THROW`.
const NEXT: f64 = 0.1;
const THROW: f64 = 0.6;
const FASTEST: f64 = 0.055;

struct Kind {
    /// dB of each octave.
    bands: [f64; 7],
    /// Milliseconds in which it falls by 20 dB.
    falls: [f64; 7],
}
/// The combined handle: short and clear.
static SINGLE: Kind = Kind { bands: [-9., -6., -3., -1.5, -3., -12., -30.], falls: [60., 55., 50., 42., 34., 24., 20.] };
/// The one of Line 5, with less above 2 kHz.
static HOLLOW: Kind = Kind { bands: [-7., -4., -1.5, -2.5, -8., -20., -36.], falls: [70., 62., 56., 46., 34., 24., 20.] };
/// The heavy master controller of a desk with two handles.
static POWER: Kind = Kind { bands: [-3., -1.5, -2.5, -4.5, -9., -20., -36.], falls: [70., 66., 58., 48., 36., 26., 20.] };
/// The brake handle beside it.
static BRAKE: Kind = Kind { bands: [-8., -5., -2.5, -1.5, -4., -13., -30.], falls: [62., 58., 52., 44., 34., 24., 20.] };
/// The reverser.
static KEY: Kind = Kind { bands: [-16., -9., -3., -1.5, -3., -11., -28.], falls: [60., 60., 60., 54., 44., 30., 22.] };

/// How a step ends.
struct Step {
    /// Seconds from leaving one notch to falling into the next.
    lead: f64,
    weight: f64,
    /// dB an octave towards the bass.
    heavy: f64,
    /// A second knock, against the first.
    knock: f64,
}
const UP: Step = Step { lead: 0.044, weight: 1., heavy: 0., knock: 0. };
const DOWN: Step = Step { lead: 0.026, weight: 0.85, heavy: 0.4, knock: 0. };
/// Into N, where the notch is deep.
const HOME: Step = Step { lead: 0.02, weight: 1.4, heavy: 0.6, knock: 0. };
/// Against the stop at full power and at the emergency brake.
const STOP: Step = Step { lead: 0.05, weight: 1.5, heavy: 1.3, knock: 0.5 };
const TURN: Step = Step { lead: 0.04, weight: 0.62, heavy: 0., knock: 0.5 };
/// What rattles after it: when, and how much of the blow.
const RATTLE: [[f64; 2]; 3] = [[0.013, 0.42], [0.034, 0.27], [0.06, 0.15]];

/// Two hard things meet.
#[derive(Clone, Copy)]
struct Contact {
    /// On the clock of `Levers`.
    at: f64,
    levels: [f64; 7],
    fades: [f64; 7],
}

pub(super) struct Levers {
    rate: f64,
    seed: i32,
    last: Option<Lever>,
    clock: f64,
    /// When the next tooth can be struck.
    free: f64,
    contacts: [Option<Contact>; 64],
    filters: [BodyMode; 7],
    heat: [f64; 7],
    fades: [f64; 7],
    dull: [f64; 2],
}

impl Levers {
    pub fn new(rate: f64) -> Self {
        Self {
            rate,
            seed: 27_644_437,
            last: None,
            clock: 0.,
            free: 0.,
            contacts: [None; 64],
            filters: Self::filters(rate),
            heat: [0.; 7],
            fades: [0.; 7],
            dull: [0.; 2],
        }
    }
    fn filters(rate: f64) -> [BodyMode; 7] {
        BANDS.map(|hz| BodyMode::new(rate, hz, Q))
    }
    /// The handles stand elsewhere, and nobody moved them there.
    pub fn forget(&mut self) {
        self.last = None;
    }
    /// Comes with every frame. `None` where nobody drives.
    pub fn set(&mut self, lever: Option<Lever>) {
        let last = std::mem::replace(&mut self.last, lever);
        let (Some(from), Some(to)) = (last, lever) else { return };
        let turns = (to.reverser - from.reverser).abs();
        let mut left = (to.notch - from.notch).abs() + turns;
        if from.desk != to.desk || left == 0 {
            return;
        }
        let waiting = (self.free - self.clock).max(0.) / NEXT;
        let gap = (THROW / (waiting + f64::from(left))).clamp(FASTEST, NEXT);
        let way = (to.notch - from.notch).signum();
        let mut at = from.notch;
        while at != to.notch {
            let before = at;
            at += way;
            left -= 1;
            let kind = match to.desk {
                Desk::Single => &SINGLE,
                Desk::Hollow => &HOLLOW,
                Desk::Twin if at.max(before) > 0 => &POWER,
                Desk::Twin => &BRAKE,
            };
            let step = match at {
                0 => &HOME,
                5 | -9 => &STOP,
                _ if at.abs() > before.abs() => &UP,
                _ => &DOWN,
            };
            self.strike(kind, step, gap, left > 0);
        }
        for i in 1..=turns {
            self.strike(&KEY, &TURN, gap, i < turns);
        }
    }
    /// `passing`: the handle does not come to rest there.
    fn strike(&mut self, kind: &'static Kind, step: &Step, gap: f64, passing: bool) {
        let start = self.clock.max(self.free);
        self.free = start + gap;
        // No two teeth are quite alike.
        let weight = 1. + 0.16 * random(&mut self.seed);
        let pace = 1. + 0.22 * random(&mut self.seed);
        if passing {
            self.touch(kind, start, 0.7 * weight, 0., 1.5);
            self.touch(kind, start + 0.019 * pace, 0.28 * weight, -0.5, 1.5);
            return;
        }
        self.touch(kind, start, 0.26 * weight * step.weight.min(1.), -1., 1.);
        let (fall, weight) = (start + step.lead * pace, weight * step.weight);
        self.touch(kind, fall, weight, step.heavy, 1.);
        if step.knock > 0. {
            self.touch(kind, fall + 0.03 * pace, step.knock * weight, 0., 1.);
        }
        for [after, share] in RATTLE {
            let after = after * (1. + 0.25 * random(&mut self.seed));
            let share = share * (1. + 0.3 * random(&mut self.seed));
            self.touch(kind, fall + after, share * weight, -0.6, 1.3);
        }
    }
    fn touch(&mut self, kind: &Kind, at: f64, weight: f64, heavy: f64, quick: f64) {
        let Some(free) = self.contacts.iter().position(Option::is_none) else { return };
        let mut levels = [0.; 7];
        for (i, level) in levels.iter_mut().enumerate() {
            let db = kind.bands[i] + 1.8 * random(&mut self.seed) + heavy * (3. - i as f64);
            *level = weight * 10_f64.powf(db / 20.);
        }
        self.contacts[free] = Some(Contact { at, levels, fades: kind.falls.map(|ms| quick * 2303. / ms) });
    }
    /// `cab`: how much the listener sits at the desk.
    pub fn render(&mut self, [left, right]: [&mut [f32]; 2], cab: f64) {
        let inv = 1. / self.rate;
        if self.contacts.iter().all(Option::is_none) && self.heat.iter().all(|h| *h < 1e-4) {
            self.clock += left.len() as f64 * inv;
            if self.heat != [0.; 7] {
                (self.heat, self.dull, self.filters) = ([0.; 7], [0.; 2], Self::filters(self.rate));
            }
            return;
        }
        // Little of it comes through the wall behind the driver.
        let gain = LEVEL * (0.02 + 0.98 * cab);
        // Noise of level 1 in each octave, and a push which starts it.
        let even = BANDS.map(|hz| (3. * self.rate * Q / (0.5 * TAU * hz)).sqrt());
        let push = BANDS.map(|hz| 0.6 * Q * self.rate / (TAU * hz));
        let dull = 1. - (-TAU * DULL * inv).exp();
        for (left, right) in left.iter_mut().zip(right) {
            let mut start = [0.; 7];
            for slot in &mut self.contacts {
                let Some(contact) = slot.filter(|c| c.at <= self.clock) else { continue };
                for i in 0..7 {
                    self.heat[i] = self.heat[i].hypot(contact.levels[i]);
                    start[i] += contact.levels[i] * push[i];
                }
                self.fades = contact.fades;
                *slot = None;
            }
            self.clock += inv;
            let noise = random(&mut self.seed);
            let mut x = 0.;
            for i in 0..7 {
                x += self.filters[i].sample(noise * self.heat[i] * even[i] + start[i]);
                self.heat[i] *= 1. - self.fades[i] * inv;
            }
            self.dull[0] += dull * (x - self.dull[0]);
            self.dull[1] += dull * (self.dull[0] - self.dull[1]);
            let x = gain * self.dull[1];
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
    /// A second after the handles went from one place to another. Every `turn`
    /// is another blow.
    fn moved(from: Option<Lever>, to: Option<Lever>, cab: f64, turn: i32) -> Vec<f32> {
        let mut levers = Levers::new(RATE as f64);
        levers.seed += 7919 * turn;
        levers.set(from);
        levers.set(to);
        let (mut left, mut right) = (vec![0.; RATE], vec![0.; RATE]);
        for (l, r) in left.chunks_mut(128).zip(right.chunks_mut(128)) {
            levers.render([l, r], cab);
        }
        left
    }
    fn power(x: &[f32], from: f64, to: f64) -> f64 {
        let x = &x[(from * RATE as f64) as usize..(to * RATE as f64) as usize];
        x.iter().map(|x| f64::from(x * x)).sum::<f64>() / x.len() as f64
    }
    /// Of a dozen blows.
    fn mean(from: Option<Lever>, to: Option<Lever>, [a, b]: [f64; 2]) -> f64 {
        (0..12).map(|turn| power(&moved(from, to, 1., turn), a, b)).sum::<f64>() / 12.
    }
    fn peak(x: &[f32]) -> f32 {
        x.iter().fold(0., |a, x| a.max(x.abs()))
    }
    /// Seconds until the loudest hundredth, and its power.
    fn loudest(x: &[f32]) -> (f64, f64) {
        let last = 200 * x.len() / RATE - 2;
        (0..last).map(|i| 0.005 * i as f64).map(|t| (t, power(x, t, t + 0.01))).max_by(|a, b| a.1.total_cmp(&b.1)).unwrap()
    }

    #[test]
    fn a_step_leaves_one_notch_and_falls_into_the_next() {
        for desk in [Desk::Single, Desk::Hollow, Desk::Twin] {
            for way in [1, -1] {
                for turn in 0..8 {
                    let x = moved(at(desk, 2 * way, 1), at(desk, 3 * way, 1), 1., turn);
                    let (when, blow) = loudest(&x);
                    let below = |t: f64| 10. * (blow / power(&x, t, t + 0.01)).log10();
                    println!("{desk:?} {way:+}: {when:.3} s, peak {:.2}, leaving {:.0}, after 0.15 s {:.0} dB less", peak(&x), below(0.), below(when + 0.15));
                    assert!((0.025..0.085).contains(&when) && (0.1..0.9).contains(&peak(&x)));
                    // It is heard at once, and does not scrape on.
                    assert!((3. ..35.).contains(&below(0.)) && below(when + 0.15) > 20.);
                    assert!(x[RATE * 7 / 10..].iter().all(|x| *x == 0.));
                }
            }
        }
    }

    /// dB by which the strongest line stands above a third of an octave around
    /// it, weighted by how strong that part is. Recorded ones have 5 to 8, and
    /// a blow made of sines had 9.5 to 10.
    fn note(x: &[f32]) -> f64 {
        let first = ((loudest(x).0 - 0.005).max(0.) * RATE as f64) as usize;
        let part: Vec<f64> = (0..4096).map(|i| f64::from(x[first + i]) * (0.5 + 0.5 * (0.5 * TAU * i as f64 / 4096.).cos())).collect();
        let line = |hz: f64| {
            let turn = TAU * hz / RATE as f64;
            let (a, b) = part.iter().enumerate().fold((0., 0.), |(a, b), (i, x)| (a + x * (turn * i as f64).cos(), b + x * (turn * i as f64).sin()));
            a * a + b * b
        };
        let lines: Vec<(f64, f64)> = (28..540).map(|i| 6. * f64::from(i)).map(|hz| (hz, line(hz))).collect();
        let (mut sum, mut all) = (0., 0.);
        for i in 0..24 {
            let hz = 210. * 2_f64.powf(f64::from(i) / 6.4);
            let near: Vec<f64> = lines.iter().filter(|l| (hz / 1.19..hz * 1.19).contains(&l.0)).map(|l| l.1).collect();
            let whole: f64 = near.iter().sum();
            sum += whole * 10. * (near.iter().fold(0., |a: f64, x| a.max(*x)) * near.len() as f64 / whole).log10();
            all += whole;
        }
        sum / all
    }

    #[test]
    fn no_note_is_heard_in_it() {
        for (desk, from, to) in [(Desk::Single, 2, 3), (Desk::Hollow, -1, 0), (Desk::Twin, 2, 1), (Desk::Twin, -8, -9)] {
            let mean = (0..5).map(|turn| note(&moved(at(desk, from, 1), at(desk, to, 1), 1., turn))).sum::<f64>() / 5.;
            println!("{desk:?} {from} to {to}: {mean:.1} dB");
            assert!(mean < 7.5, "{desk:?} {from} {mean}");
        }
    }

    #[test]
    fn a_throw_strikes_every_tooth() {
        let x = |turn| moved(at(Desk::Twin, 0, 1), at(Desk::Twin, 4, 1), 1., turn);
        for turn in 0..6 {
            let x = x(turn);
            for i in 0..3 {
                let t = NEXT * f64::from(i);
                let (now, before) = (power(&x, t, t + 0.015), if i > 0 { power(&x, t - 0.015, t) } else { 0. });
                assert!(now > 3. * before, "{turn} {i}: {now} {before}");
            }
            let (when, _) = loudest(&x[(0.29 * RATE as f64) as usize..]);
            assert!((0.03..0.1).contains(&when), "{when}");
        }
        // From full power to the emergency brake: the last one is not late.
        let x = moved(at(Desk::Single, 5, 1), at(Desk::Single, -9, 1), 1., 0);
        let (when, _) = loudest(&x);
        assert!((0.7..0.86).contains(&when) && peak(&x) < 1., "{when}");
    }

    #[test]
    fn places_differ_and_only_the_driver_hears_them() {
        let of = |from, to| mean(at(Desk::Single, from, 1), at(Desk::Single, to, 1), [0., 0.2]);
        let (step, back, home, stop) = (of(-3, -4), of(-4, -3), of(-1, 0), of(-8, -9));
        let key = mean(at(Desk::Single, 0, 0), at(Desk::Single, 0, 1), [0., 0.2]);
        println!("step {step:.5}, back {back:.5}, N {home:.5}, emergency {stop:.5}, reverser {key:.5}");
        assert!(stop > step && home > step && back < step && key < step);
        let behind = moved(at(Desk::Single, 0, 1), at(Desk::Single, 1, 1), 0., 0);
        assert!(peak(&behind) < 0.03);
    }

    #[test]
    fn taking_the_desk_makes_no_sound() {
        let silent = |from, to| moved(from, to, 1., 0).iter().all(|x| *x == 0.);
        assert!(silent(None, at(Desk::Single, -7, 1)));
        assert!(silent(at(Desk::Single, -7, 1), None));
        assert!(silent(at(Desk::Single, 0, 1), at(Desk::Twin, 3, 1)));
    }
}
