//! The doors of a Korean train, made once for each train: the warning out of
//! the ceiling loudspeakers, the leaves and what the saloon makes of them.
//! Everything is synthesised after recordings that were only measured; which
//! ones, and what is assumed, is in docs/seoul-audio.md.
use super::bank::Region;
use super::traction::BodyMode;
use super::{TAU, ramp, sin};

/// What moves the leaves. Air blows out for as long as they travel and stops
/// with them. A motor and its screw are hardly heard before the last knock.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Drive {
    Air(&'static Air),
    Motor,
}

/// How the exhaust of a fleet sounds: level and corner of what is below 2 kHz,
/// and a band around `band` Hz, in the same unit.
#[derive(PartialEq, Debug)]
struct Air {
    body: f64,
    dark: f64,
    band: f64,
    ring: f64,
    bright: f64,
    /// What still leaks, as a part of it, from the knock to the lock.
    leak: f64,
}

/// 5000 series on Line 5, and as far as recorded 7 and 8: even, falling with
/// the frequency.
static EVEN: Air = Air { body: 0.34, dark: 900., band: 3000., ring: 0.4, bright: 0.022, leak: 0. };
/// Older trains of Line 1: a strong band at 3 to 4 kHz.
static HARSH: Air = Air { body: 0.15, dark: 1500., band: 3600., ring: 1.3, bright: 0.115, leak: 0. };
/// Line 9: thin and sharp, louder towards 10 kHz.
static SHARP: Air = Air { body: 0.12, dark: 1500., band: 13000., ring: 0.6, bright: 0.13, leak: 0.15 };

#[derive(Clone, Copy, PartialEq, Debug)]
enum Warning {
    /// A steady buzzer near 541 Hz whose third harmonic beats.
    Buzzer,
    /// 823 and 671 Hz, nine changes a second there and back.
    Warble,
    /// Pairs of bells every 0.47 s.
    Bells,
    /// Nothing: a chime before the voice, or the voice alone.
    Quiet,
}

/// What some trains play before the voice.
struct Tune {
    /// When a note starts, its frequency and level.
    notes: &'static [[f64; 3]],
    /// Seconds for which a note keeps its level, and its decay per second.
    hold: f64,
    decay: f64,
    /// Against the note: frequency, level and decay per second.
    partials: &'static Modes,
}

/// Line 9: C, E, G twice and the C above.
static NINE: Tune = Tune {
    notes: &[
        [0., 532.5, 0.17],
        [0.21, 671., 0.075],
        [0.42, 799., 0.06],
        [0.63, 532.5, 0.15],
        [0.85, 671., 0.06],
        [1.05, 799., 0.07],
        [1.4, 1066., 0.12],
    ],
    hold: 0.,
    decay: 2.3,
    partials: &[[2., 0.26, 1.2]],
};
/// Both lines of Incheon: one note, with a fifth below it.
static INCHEON: Tune =
    Tune { notes: &[[0., 569.8, 0.17]], hold: 0.45, decay: 2.2, partials: &[[0.668, 0.24, 0.], [2.682, 0.16, 1.5]] };
/// Yongin: C, G and the C above, struck like a bar.
static YONGIN: Tune = Tune {
    notes: &[[0., 532., 0.11], [0.47, 798., 0.13], [1.12, 1064.5, 0.12]],
    hold: 0.5,
    decay: 1.1,
    partials: &[[2.681, 0.4, 6.6]],
};

/// Trains with a time for it in `door_chime`.
fn tune(code: &str) -> Option<&'static Tune> {
    seoul_port::audio::door_chime(code)?;
    Some(match code.as_bytes()[1] {
        b'a' | b'b' => &INCHEON,
        b'k' => &YONGIN,
        _ => &NINE,
    })
}

fn kind(code: &str, number: &str) -> (Drive, Warning) {
    let line = code.as_bytes().get(1).copied().unwrap_or_default();
    let drive = match line {
        b'1' if matches!(number, "311047" | "5111") => Drive::Air(&HARSH),
        b'4' | b'c' | b'd' => Drive::Air(&HARSH),
        b'5'..=b'8' | b'a' => Drive::Air(&EVEN),
        b'9' => Drive::Air(&SHARP),
        _ => Drive::Motor,
    };
    let warning = match line {
        b'2'..=b'4' | b'f' => Warning::Warble,
        b'5'..=b'8' => Warning::Bells,
        b'1' | b'c' | b'd' | b'e' | b'h' | b'i' => Warning::Buzzer,
        _ => Warning::Quiet,
    };
    (drive, warning)
}

/// Room for the knock and the warning at once. The mixer makes up for it.
const SCALE: f64 = 0.7;
/// Level of the voices which play this.
pub(super) const LEVEL: f64 = 0.68 / SCALE;

/// When the leaves move, in seconds after the door event (`Simulation::step`).
const CLOSING: [f64; 2] = [1.48, 3.38];
const OPENING: [f64; 2] = [0.15, 1.97];

/// The other three doors on this side of the car, from a seat near one: how
/// much later they are heard, in seconds, how loud and where. No two cylinders
/// or motors are quite alike.
const OTHERS: [[f64; 3]; 3] = [[0.053, 0.42, -0.7], [0.024, 0.34, 0.75], [0.091, 0.2, -0.85]];

pub(super) struct Doors {
    pub pcm: Vec<i16>,
    /// For a time rate of 1, 2 and 4: closing, opening.
    pub motion: [[Region; 2]; 3],
    /// The chime which comes before the voice, where there is one.
    pub chime: Option<[Region; 3]>,
}

/// `first` is the number of frames which come before these in the bank.
pub(super) fn render(first: usize, hz: f64, code: &str, number: &str) -> Doors {
    let (drive, warning) = kind(code, number);
    let mut pcm = Vec::new();
    let mut add = |sound: Vec<[f64; 2]>| {
        let region = [first + pcm.len() / 2, sound.len()];
        pcm.extend(sound.iter().flatten().map(|x| (32000. * (x * SCALE).tanh()) as i16));
        region
    };
    let rates = [1., 2., 4.];
    let motion = rates.map(|rate| [false, true].map(|opening| add(door(drive, warning, opening, rate, hz))));
    let chime = tune(code).map(|tune| rates.map(|rate| add(chime(tune, rate, hz))));
    Doors { pcm, motion, chime }
}

/// One movement. Moments follow the simulation, at `rate` times the pace;
/// pitches and decays do not.
fn door(drive: Drive, warning: Warning, opening: bool, rate: f64, hz: f64) -> Vec<[f64; 2]> {
    let [from, to] = if opening { OPENING } else { CLOSING };
    let sounds = !opening && warning != Warning::Quiet;
    let (start, length) = match warning {
        Warning::Buzzer => (from + 0.55, 4.15),
        Warning::Warble => (from + 0.3, 2.95),
        _ => (from + 0.05, PAIRS * PAIR + 0.3),
    };
    let end = if sounds { to + 1.6_f64.max(start + length - to) } else { to + 1.6 };
    let count = ((end / rate + 0.5) * hz) as usize;
    let mut out = vec![[0.; 2]; count];
    let mut seed = 1911;
    let moving = (((to + 1.6) / rate) * hz) as usize;
    let mut leaf = |pace: f64| {
        let travel = Travel { from, to: from + (to - from) * pace, opening, rate, hz };
        match drive {
            Drive::Air(air) => travel.air(air, moving, &mut seed),
            Drive::Motor => travel.motor(moving, &mut seed),
        }
    };
    let (near, far) = (leaf(1.), leaf(1.02));
    let mut place = |sound: &[f64], [late, level, pan]: [f64; 3]| {
        let [l, r] = [level * f64::sqrt(1. - pan), level * f64::sqrt(1. + pan)];
        for (out, x) in out[(late * hz) as usize..].iter_mut().zip(sound) {
            out[0] += l * x;
            out[1] += r * x;
        }
    };
    place(&near, [0., 1., 0.1]);
    // Motors are less in step than cylinders on one pipe.
    let spread = if drive == Drive::Motor { 1.7 } else { 1. };
    OTHERS.into_iter().for_each(|[late, level, pan]| place(&far, [spread * late, level, pan]));
    let mut speaker = vec![0.; count];
    if sounds {
        for (i, x) in speaker.iter_mut().enumerate() {
            let t = i as f64 * rate / hz - start;
            if (0. ..length).contains(&t) {
                *x = warn(warning, t, rate) * ramp(0., 0.004, t) * ramp(0., 0.03, length - t);
            }
        }
    }
    saloon(out, &speaker, hz)
}

fn random(seed: &mut i32) -> f64 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    f64::from(*seed) / 2147483648.
}

/// Struck steel: frequency, level and decay per second of its modes.
type Modes = [[f64; 3]];

fn struck(modes: &Modes, age: f64) -> f64 {
    if !(0. ..0.6).contains(&age) {
        return 0.;
    }
    modes.iter().map(|[f, level, decay]| level * sin(f * age) * (-decay * age).exp()).sum()
}

/// The leaves meet: rubber edges, then two panels of 30 kg on their hanger.
const MEET: &Modes = &[
    [71., 0.42, 15.],
    [118., 0.5, 17.],
    [187., 0.36, 21.],
    [263., 0.42, 25.],
    [391., 0.24, 33.],
    [642., 0.12, 46.],
];
/// The body of the car after an electric door.
const BOOM: &Modes = &[[50., 0.25, 6.], [70., 0.2, 6.5], [128., 0.08, 11.], [233., 0.1, 12.]];
const LATCH: &Modes = &[[93., 0.2, 24.], [131., 0.26, 28.], [1240., 0.03, 70.], [2870., 0.024, 95.]];

struct Travel {
    from: f64,
    to: f64,
    opening: bool,
    rate: f64,
    hz: f64,
}

impl Travel {
    /// Seconds of the listener since a moment of the simulation.
    fn since(&self, i: usize, moment: f64) -> f64 {
        i as f64 / self.hz - moment / self.rate
    }

    fn speed(&self, t: f64) -> f64 {
        ramp(0., 0.3, t - self.from) * ramp(0., 0.42, self.to - t)
    }

    fn air(&self, air: &Air, count: usize, seed: &mut i32) -> Vec<f64> {
        let pole = |f: f64| 1. - (-TAU * f / self.hz).exp();
        let (dark, floor, slack, rattle) = (pole(air.dark), pole(240.), pole(90.), pole(1900.));
        let mut clack = 0.;
        let mut band = BodyMode::new(self.hz, air.band, air.ring);
        let (mut low, mut under, mut deep, mut wander) = (0., 0., 0., 0.);
        let mut gate = 0.;
        // The valve turns a little before the leaves start.
        let valve = self.from - 0.06;
        // It is let go when the leaves have met, with a last breath.
        let shut = pole(9.);
        (0..count)
            .map(|i| {
                let t = i as f64 * self.rate / self.hz;
                let noise = random(seed);
                low += dark * (noise - low);
                under += floor * (low - under);
                deep += slack * (noise - deep);
                wander += 0.0006 * (random(seed) - wander);
                let open = if (valve..self.to + 0.03).contains(&t) {
                    1.
                } else if !self.opening && (self.to..self.to + 1.12).contains(&t) {
                    air.leak
                } else {
                    0.
                };
                gate += if open > gate { 0.02 } else { shut } * (open - gate);
                let age = self.since(i, valve);
                let pop = if age < 0. { 0. } else { 1. + 2.6 * (-age * 32.).exp() + 0.35 * (-age * 1.6).exp() };
                let hiss = gate * pop * (1. + 6. * wander);
                let mut x = hiss * (air.body * (low - under) + air.bright * band.sample(noise));
                // Hangers on their rail.
                x += self.speed(t) * 0.5 * deep;
                x += 0.4 * struck(&[[1010., 0.3, 60.], [173., 0.3, 40.]], self.since(i, valve));
                let stop = self.since(i, self.to);
                x += if self.opening { 0.45 } else { 0.65 } * struck(MEET, stop);
                if stop > 0. {
                    x += 0.35 * (low - under) * (-stop * 30.).exp();
                }
                // The lock falls in when the cylinder has emptied, twice.
                if !self.opening {
                    for (after, level) in [(1.12, 0.75), (1.18, 0.6)] {
                        let age = self.since(i, self.to + after);
                        x += 1.3 * level * struck(LATCH, age);
                        // Sheet metal rattles as loud as the exhaust was,
                        // from 500 Hz to 4 kHz.
                        if (0. ..0.3).contains(&age) {
                            clack += rattle * (noise - clack);
                            x += level * (0.26 * (clack - under) + 0.004 * noise) * (-age * 26.).exp();
                        }
                    }
                }
                x
            })
            .collect()
    }

    fn motor(&self, count: usize, seed: &mut i32) -> Vec<f64> {
        let pole = |f: f64| 1. - (-TAU * f / self.hz).exp();
        let (dark, floor, snap) = (pole(900.), pole(160.), pole(3600.));
        let (mut low, mut under, mut click) = (0., 0., 0.);
        let (mut shaft, mut roller) = (0., 0.);
        (0..count)
            .map(|i| {
                let t = i as f64 * self.rate / self.hz;
                let noise = random(seed);
                low += dark * (noise - low);
                under += floor * (low - under);
                click += snap * (noise - click);
                let speed = self.speed(t);
                // The motor runs up, creeps over the last centimetres and
                // drives a screw by a toothed belt.
                shaft += (38. + 214. * speed) / self.hz;
                roller += (4. + 17. * speed) / self.hz;
                let moving = ramp(0., 0.06, t - self.from) * ramp(0., 0.03, self.to - t);
                let mut x = moving
                    * (0.011 * sin(shaft) + 0.008 * sin(2. * shaft) + 0.006 * sin(7.02 * shaft) + 0.004 * sin(14. * shaft));
                x += speed * (0.11 + 0.035 * sin(roller)) * (low - under);
                // The lock lets go.
                let free = self.since(i, self.from - 0.1);
                x += if self.opening { 0.7 } else { 0.24 } * struck(LATCH, free);
                if self.opening && free > 0. {
                    x += 0.32 * click * (-free * 75.).exp() + 0.12 * (low - under) * (-free * 20.).exp();
                }
                let stop = self.since(i, self.to);
                x += if self.opening { 0.3 } else { 0.5 } * struck(MEET, stop);
                if stop > 0. {
                    x += if self.opening {
                        0.255 * click * (-stop * 85.).exp() + 0.15 * (low - under) * (-stop * 26.).exp()
                    } else {
                        // The side of the car booms and its panels rattle for
                        // a quarter of a second.
                        let fade = ramp(0., 0.02, stop) * (1. - ramp(0.12, 0.34, stop));
                        let hit = 0.6 * click * (-stop * 85.).exp() + 0.4 * (low - under) * (-stop * 26.).exp();
                        hit + fade * (0.055 * click + 0.17 * (low - under)) * (-stop * 4.).exp() + struck(BOOM, stop)
                    };
                }
                // The latch of the screw, and the relay above the door.
                if !self.opening {
                    for (after, level) in [(0.2, 0.42), (0.262, 0.22)] {
                        let age = self.since(i, self.to + after);
                        x += level * struck(LATCH, age);
                        if (0. ..0.1).contains(&age) {
                            x += 0.2 * level * click * (-age * 140.).exp();
                        }
                    }
                }
                x
            })
            .collect()
    }
}

/// Seconds from one pair of bells to the next: 0.46 to 0.48 in the cars of
/// lines 5, 6 and 7.
const PAIR: f64 = 0.47;
const PAIRS: f64 = 5.;
/// Milliseconds of 823 and 671 Hz in turn, as the device steps them.
const STEPS: [f64; 16] = [63., 40., 63., 49., 63., 62., 42., 63., 63., 44., 63., 49., 63., 62., 46., 61.];

/// The warnings before the loudspeaker. `t` runs with the simulation; the
/// oscillators in the time of the listener.
fn warn(warning: Warning, t: f64, rate: f64) -> f64 {
    let real = t / rate;
    match warning {
        Warning::Buzzer => {
            // It trembles a little. Two lines 17 Hz apart are the third harmonic.
            let shake = 0.05 * sin(5.3 * real) + 0.03 * sin(17.4 * real) + 0.02 * sin(23.1 * real + 0.3);
            let p = 541. * real + shake;
            0.135 * (1. + 0.13 * sin(4.3 * real) + 0.08 * sin(21.7 * real)) * sin(p)
                + 0.052 * (sin(1621. * real + shake) + 0.85 * sin(1638. * real + shake))
                + 0.0025 * sin(5. * p)
        }
        Warning::Warble => {
            // Steps keep their length in the time of the listener.
            let mut age = 1000. * real % STEPS.iter().sum::<f64>();
            let mut high = true;
            for step in STEPS {
                if age < step {
                    break;
                }
                age -= step;
                high = !high;
            }
            let edge = ramp(0., 3., age);
            let low = [[671., 0.165], [1342., 0.0165], [2013., 0.0055]];
            let up = [[823.5, 0.18], [1647., 0.0034], [2470.5, 0.003]];
            let of = |tones: &[[f64; 2]; 3]| tones.iter().map(|[f, a]| a * sin(f * real)).sum::<f64>();
            let (now, before) = if high { (of(&up), of(&low)) } else { (of(&low), of(&up)) };
            before + edge * (now - before)
        }
        Warning::Bells => {
            let age = t % PAIR;
            // Of the pair before, which is still heard.
            let past = if t < PAIR { -1. } else { age + PAIR };
            let age = if t < PAIRS * PAIR { age } else { -1. };
            [age, past].into_iter().filter(|x| *x >= 0.).map(|x| pair(x, rate)).sum()
        }
        Warning::Quiet => 0.,
    }
}

fn bell(age: f64, rate: f64, hold: f64, partials: &Modes) -> f64 {
    if age < 0. {
        return 0.;
    }
    let real = age / rate;
    let fade = (age - hold).max(0.);
    // It falls faster and faster, as in the recordings.
    let level = ramp(0., 0.004, real) * (-6. * fade - 14. * fade * fade).exp();
    level * partials.iter().map(|[f, a, _]| a * sin(f * real)).sum::<f64>()
}

fn pair(age: f64, rate: f64) -> f64 {
    const HIGH: &Modes = &[[836., 1., 0.], [1672., 0.03, 0.], [2508., 0.066, 0.], [3064., 0.02, 0.], [3344., 0.025, 0.], [4730., 0.012, 0.]];
    const LOW: &Modes = &[[698., 1., 0.], [417.5, 0.063, 0.], [1396., 0.045, 0.], [2094., 0.045, 0.], [2792., 0.022, 0.], [3490., 0.018, 0.], [4590., 0.012, 0.]];
    let after = age - 0.12;
    let damped = if after > 0. { (-9. * after).exp() } else { 1. };
    0.15 * damped * bell(age, rate, 0.1, HIGH) + 0.2 * bell(after, rate, 0.14, LOW)
}

fn chime(tune: &Tune, rate: f64, hz: f64) -> Vec<[f64; 2]> {
    let count = ((3. / rate + 0.5) * hz) as usize;
    let mut speaker = vec![0.; count];
    for (i, x) in speaker.iter_mut().enumerate() {
        let t = i as f64 * rate / hz;
        for [at, f, level] in tune.notes {
            let age = t - at;
            if age >= 0. {
                let real = age / rate;
                let over = tune.partials.iter().map(|[by, level, decay]| level * sin(by * f * real) * (-decay * age).exp());
                let tone = sin(f * real) + over.sum::<f64>();
                let fade = (-tune.decay * (age - tune.hold).max(0.)).exp();
                *x += level * ramp(0., 0.006, real) * fade * tone * ramp(0., 0.3, 3. - t);
            }
        }
    }
    saloon(vec![[0.; 2]; count], &speaker, hz)
}

/// Late reflections of the saloon: four crossed delays, 0.35 s to -60 dB, less
/// above 3 kHz where seats, coats and people swallow them.
struct Saloon {
    lines: [(Vec<f64>, usize, f64); 4],
    damp: f64,
}

impl Saloon {
    const DECAY: f64 = 0.35;

    fn new(hz: f64) -> Self {
        let line = |seconds: f64| (vec![0.; (seconds * hz) as usize], 0, 0.);
        Self {
            lines: [0.0117, 0.0163, 0.0229, 0.0311].map(line),
            damp: 1. - (-TAU * 3000. / hz).exp(),
        }
    }

    fn step(&mut self, input: [f64; 2], hz: f64) -> [f64; 2] {
        let mut out = [0.; 4];
        for (out, (line, at, low)) in out.iter_mut().zip(&mut self.lines) {
            *low += self.damp * (line[*at] - *low);
            *out = *low * 10_f64.powf(-3. * line.len() as f64 / hz / Self::DECAY);
        }
        let half = 0.5 * out.iter().sum::<f64>();
        for (i, (line, at, _)) in self.lines.iter_mut().enumerate() {
            line[*at] = input[i % 2] + out[i] - half;
            *at = (*at + 1) % line.len();
        }
        [out[0] - out[2], out[1] - out[3]]
    }
}

/// The leaves as they are and the warning out of loudspeakers of 12 cm above
/// the ceiling, both in the room. The recorded tones of the car are 1 to 4 dB
/// stronger at 1.6 to 2.5 kHz against 540 to 820 Hz than the tones themselves.
fn saloon(mut out: Vec<[f64; 2]>, speaker: &[f64], hz: f64) -> Vec<[f64; 2]> {
    let mut cone = BodyMode::new(hz, 2100., 0.9);
    let step = |f: f64| 1. - (-TAU * f / hz).exp();
    let (bottom, top) = (step(330.), step(5200.));
    let (mut under, mut deeper, mut a, mut b) = (0., 0., 0., 0.);
    let paper: Vec<f64> = speaker
        .iter()
        .map(|x| {
            under += bottom * (x - under);
            let x = x - under;
            deeper += bottom * (x - deeper);
            let x = x - deeper;
            let x = x + 0.4 * cone.sample(x);
            // A small amplifier near its limit.
            let x = 0.42 * (x / 0.42).tanh();
            a += top * (x - a);
            b += top * (a - b);
            3. * b
        })
        .collect();
    // The two nearest loudspeakers, 2.1 and 3.4 m away, and the next ones.
    let tap = |i: usize, seconds: f64| i.checked_sub((seconds * hz) as usize).map_or(0., |j| paper[j]);
    let mut room = Saloon::new(hz);
    for (i, out) in out.iter_mut().enumerate() {
        let direct = [
            0.62 * tap(i, 0.) + 0.4 * tap(i, 0.0041) + 0.17 * tap(i, 0.0152),
            0.62 * tap(i, 0.0004) + 0.36 * tap(i, 0.0046) + 0.19 * tap(i, 0.0127),
        ];
        let tail = room.step([0.5 * direct[0] + 0.3 * out[0], 0.5 * direct[1] + 0.3 * out[1]], hz);
        for ((out, direct), tail) in out.iter_mut().zip(direct).zip(tail) {
            *out += direct + 0.55 * tail;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const HZ: f64 = 48000.;

    /// Level in dB of what lies around `hz` between two moments.
    fn level(sound: &[i16], hz: f64, q: f64, [from, to]: [f64; 2]) -> f64 {
        let mut band = BodyMode::new(HZ, hz, q);
        let heard = sound.as_chunks::<2>().0.iter().map(|[l, _]| band.sample(f64::from(*l) / 32768.));
        let part = heard.skip((from * HZ) as usize).take(((to - from) * HZ) as usize);
        10. * (part.map(|x| x * x).sum::<f64>() / ((to - from) * HZ) + 1e-12).log10()
    }

    fn closing(code: &str, number: &str) -> Vec<i16> {
        let doors = render(0, HZ, code, number);
        let [at, frames] = doors.motion[0][0];
        doors.pcm[2 * at..2 * (at + frames)].to_vec()
    }

    #[test]
    fn air_blows_for_as_long_as_the_leaves_move() {
        for (code, number) in [("K5", "5101"), ("K9", "9017"), ("K1", "311047")] {
            let sound = closing(code, number);
            let hiss = |at| level(&sound, 10000., 4., at);
            let [before, early, late, after] = [[1., 1.3], [1.6, 2.2], [2.6, 3.3], [3.75, 4.3]].map(hiss);
            println!("{code} {before:.0} {early:.0} {late:.0} {after:.0}");
            assert!(early > before + 25. && late > early - 6. && late > after + 8., "{code}");
        }
        let sound = closing("K2", "2017");
        let [moving, shut] = [[1.7, 3.2], [3.38, 3.44]].map(|at| level(&sound, 10000., 4., at));
        println!("K2 {moving:.0} {shut:.0}");
        assert!(shut > moving + 12.);
    }

    #[test]
    fn warnings_keep_the_measured_time() {
        let changes = |code: &str, number, [a, b]: [f64; 2], from: f64, seconds: f64| {
            let sound = closing(code, number);
            let mut high = false;
            let steps = (0..(seconds / 0.01) as usize).filter(|i| {
                let at = from + *i as f64 * 0.01;
                let part = [at, at + 0.02];
                let [up, low] = [a, b].map(|hz| level(&sound, hz, 9., part));
                let now = up > low && up > -33.;
                !std::mem::replace(&mut high, now) && now
            });
            steps.count()
        };
        let warble = changes("K2", "2017", [823.5, 671.], 1.9, 2.5);
        let bells = changes("K5", "5101", [836., 698.], 1.45, 2.8);
        println!("warble {warble}, bells {bells}");
        assert!((21..=24).contains(&warble) && bells == 5);
        let sound = closing("K1", "312025");
        let [first, third] = [541., 1629.].map(|hz| level(&sound, hz, 12., [4., 6.]));
        println!("Buzzer {first:.1} {third:.1}");
        assert!((0. ..8.).contains(&(first - third)));
        // The airport line has the same one, and no chime before the voice.
        assert!(closing("Ke", "2001") == closing("Ki", "2001"));
        assert!(render(0, HZ, "Ke", "2001").chime.is_none());
    }

    #[test]
    fn each_company_has_its_own_notes_before_the_voice() {
        let first = |code: &str, hz, at| {
            let doors = render(0, HZ, code, "101");
            let [from, frames] = doors.chime.unwrap()[0];
            level(&doors.pcm[2 * from..2 * (from + frames)], hz, 20., at)
        };
        // Incheon stays on its note, Yongin and Line 9 rise.
        for (code, late) in [("Ka", 569.8), ("Kb", 569.8), ("Kk", 1064.5), ("K9", 1066.)] {
            let early = if late == 569.8 { late } else { 532. };
            let [a, b] = [early, 798.].map(|hz| first(code, hz, [0.05, 0.2]));
            let [c, d] = [late, 440.].map(|hz| first(code, hz, [1.5, 1.8]));
            println!("{code} {a:.0} {b:.0}, {c:.0} {d:.0}");
            assert!(a > b + 12. && c > d + 8., "{code}");
        }
        // The voice alone.
        for code in ["Kg", "Kl", "Km"] {
            assert!(render(0, HZ, code, "101").chime.is_none(), "{code}");
        }
    }

    #[test]
    fn it_ends_in_silence_and_keeps_below_full_scale() {
        for (code, number) in [("K1", "312025"), ("K2", "2017"), ("K5", "5101"), ("K9", "9017"), ("Ka", "101"), ("Kk", "101"), ("Kj", "A10")] {
            let doors = render(0, HZ, code, number);
            let regions = doors.motion.into_iter().flatten().chain(doors.chime.into_iter().flatten());
            for [at, frames] in regions {
                let sound = &doors.pcm[2 * at..2 * (at + frames)];
                let peak = |part: &[i16]| part.iter().map(|x| x.unsigned_abs()).max().unwrap();
                assert!((3000..30000).contains(&peak(sound)), "{code} {}", peak(sound));
                assert!(peak(&sound[sound.len() - 480..]) < 40, "{code}");
            }
        }
    }
}
