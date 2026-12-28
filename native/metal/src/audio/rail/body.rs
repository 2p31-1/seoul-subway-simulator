//! What the car body adds inside: the boom of its floor and walls below
//! 160 Hz, and the hum of the transformers and blowers under it. Measured in
//! recordings of lines 1, 4, 5 and 7, see docs/seoul-audio.md.
use super::{random, sin, traction::BodyMode, unit};

/// Centre and quality of the two groups of body modes, and their level.
const BOOM: [(f64, f64, f64); 2] = [(66., 1.15, 3.2), (112., 1.9, 1.8)];
/// Auxiliary power is 60 Hz: orders of it, and their level. The cores of its
/// transformers move twice in a period.
const MAINS: [(f64, f64); 4] = [(1., 0.22), (2., 1.), (4., 0.5), (6., 0.15)];
/// The four-pole blower motors slip a little behind it. Shaft and blades.
const BLOWER: f64 = 29.45;
const BLADES: [(f64, f64); 2] = [(1., 0.35), (4., 0.8)];
const HUM: f64 = 0.012;
/// What a large bridge adds to either group: 3.1 and 1.6 dB on the Dongjak
/// bridge, against the ground.
const BRIDGE: [f64; 2] = [0.43, 0.2];

pub(super) struct Body {
    seed: i32,
    /// The first group is one motion of the whole car, the second differs
    /// between the sides.
    modes: [BodyMode; 3],
    gain: [f64; 2],
    hum: f64,
    mains: f64,
    blower: f64,
    /// White noise carries less power per hertz at a higher rate.
    density: f64,
    /// How much of the track the running gear passes on.
    contact: f64,
}

impl Body {
    pub fn new(rate: f64, contact: f64) -> Self {
        let mode = |i: usize| BodyMode::new(rate, BOOM[i].0, BOOM[i].1);
        Self {
            // Its own noise: the rest of the mix draws the same as before.
            seed: 90_481,
            modes: [mode(0), mode(1), mode(1)],
            gain: [0.; 2],
            hum: 0.,
            mains: 0.,
            blower: 0.,
            density: (rate / 48000.).sqrt(),
            contact,
        }
    }

    pub fn render(&mut self, [left, right]: [&mut [f32]; 2], speed: f64, [outside, bridge, walls]: [f64; 3], rate: f64) {
        // Standing, the machines below still shake the floor. The boom rises
        // to line speed; what rolls adds the rest.
        let run = unit(speed / 20.).powf(0.8);
        // The floor of a large bridge booms with it, also beside the train.
        let rolling = self.density * 0.8 * self.contact * run;
        let level = BRIDGE.map(|more| {
            (1. - outside) * (0.2 * self.density + walls * rolling) * (1. + more * bridge) + 0.5 * outside * bridge * rolling
        });
        let slew = 1. - (-1. / (rate * 0.03)).exp();
        let hum = HUM * (1. - 0.58 * outside);
        let (mains, blower) = (60. / rate, BLOWER / rate);
        let wrap = |phase: &mut f64, step: f64| {
            *phase += step;
            if *phase >= 1. {
                *phase -= 1.;
            }
        };
        let orders =
            |list: &[(f64, f64)], p: f64| list.iter().map(|(n, a)| a * sin(n * p)).sum::<f64>();
        for (left, right) in left.iter_mut().zip(right) {
            for (gain, level) in self.gain.iter_mut().zip(level) {
                *gain += slew * (level - *gain);
            }
            let [deep, upper] = self.gain;
            self.hum += slew * (hum - self.hum);
            wrap(&mut self.mains, mains);
            wrap(&mut self.blower, blower);
            let [floor, l, r] = &mut self.modes;
            let floor = BOOM[0].2 * floor.sample(random(&mut self.seed));
            let l = BOOM[1].2 * l.sample(random(&mut self.seed));
            let r = BOOM[1].2 * r.sample(random(&mut self.seed));
            let hum = self.hum * (orders(&MAINS, self.mains) + orders(&BLADES, self.blower));
            *left = (f64::from(*left) + deep * floor + upper * l + hum) as f32;
            *right = (f64::from(*right) + deep * floor + upper * r + 0.9 * hum) as f32;
        }
    }
}
