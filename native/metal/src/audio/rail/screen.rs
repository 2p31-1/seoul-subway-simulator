//! Screen doors between a train and somebody on the platform. A measurement on
//! Line 2 found 10 dB less behind the shut doors at 63 to 100 Hz, 18 to 19 dB
//! less from 315 Hz on and 14 dB at 2.5 kHz, where the glass rings along.
//! One to two of them are for the distance. See docs/seoul-audio.md.
use super::traction::BodyMode;
use super::{TAU, smooth};

const GLASS: f64 = 0.13;
const LOW: f64 = 0.2;
const RINGING: f64 = 0.1;

struct Side {
    low: f64,
    pane: BodyMode,
}

pub(super) struct Screen {
    cut: f64,
    rate: f64,
    wall: f64,
    sides: [Side; 2],
}

impl Screen {
    pub fn new(rate: f64) -> Self {
        let side = || Side { low: 0., pane: BodyMode::new(rate, 2500., 1.4) };
        Self { cut: 1. - (-TAU * 150. / rate).exp(), rate, wall: 0., sides: [side(), side()] }
    }

    /// `wall`: the share that has to go through the glass, see `Around::wall`.
    pub fn pass(&mut self, sound: [&mut [f32]; 2], wall: f64) {
        if wall == 0. && self.wall < 1e-4 {
            self.wall = 0.;
            return;
        }
        let from = self.wall;
        let count = sound[0].len() as f64;
        self.wall = smooth(from, wall, 1. - (-9. * count / self.rate).exp());
        let slope = (self.wall - from) / count;
        for (side, sound) in self.sides.iter_mut().zip(sound) {
            let mut wall = from;
            for y in sound {
                wall += slope;
                let x = f64::from(*y);
                side.low += self.cut * (x - side.low);
                let through = GLASS * x + LOW * side.low + RINGING * side.pane.sample(x);
                *y = (x + wall * (through - x)) as f32;
            }
        }
    }
}
