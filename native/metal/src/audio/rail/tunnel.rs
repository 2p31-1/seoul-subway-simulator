//! What a tunnel makes of the running train. The walls send the noise of the
//! wheels back at the car, which lets the middle of it through its doors and
//! windows. Bands and levels are from measurements on the Gyeongchun Line,
//! the difference between sections from a model, see docs/seoul-audio.md.
use super::{TAU, random, smooth, unit};
pub(super) use seoul_port::around::Tunnel;

/// dB in the saloon below 300 Hz, around 1.5 kHz and above 5 kHz, on top of
/// what the recordings of the mixer already gain below ground.
const INSIDE: [f64; 3] = [0.2, 16., 9.5];
/// Middle and upper bands beside the train, in dB: an estimate.
const BESIDE: [f64; 2] = [9., 6.];
/// dB everywhere, to leave room for the tunnels below full scale.
pub(super) const OPEN: f64 = -2.5;
/// dB which a quarter of the section and a round one add.
const NARROW: f64 = 3.;
const ROUND: f64 = 0.6;
/// A station is as wide as several tunnels: an estimate.
const STATION: f64 = 0.45;
/// Hz between the three bands.
const SPLIT: [f64; 2] = [1250., 4400.];

pub(super) fn gain(db: f64) -> f64 {
    10_f64.powf(db / 20.)
}

pub(super) struct Walls {
    rate: f64,
    goal: Tunnel,
    /// Smoothed: `Tunnel::share`, `narrow`, `round` and `walled`.
    now: [f64; 4],
    /// Of both ears, for either split.
    low: [[f64; 2]; 2],
    /// Of the three bands, at the end of the last block.
    gains: [f64; 3],
    /// Seconds since the front went through a portal, and how hard.
    since: f64,
    blow: f64,
    seed: i32,
    push: [[f64; 2]; 2],
}

impl Walls {
    pub fn new(rate: f64) -> Self {
        Self {
            rate,
            goal: Tunnel::default(),
            now: [0.; 4],
            low: [[0.; 2]; 2],
            gains: [gain(OPEN); 3],
            since: f64::INFINITY,
            blow: 0.,
            seed: 60_013,
            push: [[0.; 2]; 2],
        }
    }

    /// The air before the train gives way at a portal. `speed` in m/s.
    pub fn set(&mut self, goal: Tunnel, speed: f64) {
        if goal.nose != self.goal.nose && speed > 4. {
            self.since = 0.;
            let inwards = if goal.nose { 1. } else { 0.55 };
            self.blow = inwards * unit(speed / 25.).powi(2) * (0.6 + 0.4 * goal.narrow.max(self.goal.narrow));
        }
        self.goal = goal;
    }
    /// At once, as for a listener who was not here before.
    pub fn jump(&mut self) {
        let Tunnel { share, narrow, round, walled, .. } = self.goal;
        self.now = [share, narrow, round, walled];
        self.since = f64::INFINITY;
    }
    pub fn advance(&mut self, dt: f64) {
        let Tunnel { share, narrow, round, walled, .. } = self.goal;
        // `share` itself takes its time over a portal.
        let glide = [16., 2.5, 2.5, 6.].map(|k: f64| 1. - (-dt * k).exp());
        // Outside there is no section to change slowly from.
        let fresh = self.now[0] < 0.01;
        for (i, goal) in [share, narrow, round, walled].into_iter().enumerate() {
            self.now[i] = if fresh && i > 0 { goal } else { smooth(self.now[i], goal, glide[i]) };
        }
    }

    pub fn share(&self) -> f64 {
        self.now[0]
    }
    pub fn narrow(&self) -> f64 {
        self.now[1]
    }
    /// How much of a train on the opposite road is heard.
    pub fn across(&self) -> f64 {
        1. - 0.94 * self.now[0] * self.now[3]
    }
    /// What the floor and the walls of the car boom with it.
    pub fn boom(&self) -> f64 {
        gain(OPEN + 3.5 * self.now[0])
    }

    /// The noise of wheels, rail and motors as it comes back from the walls.
    pub fn render(&mut self, sides: [&mut [f32]; 2], [outside, station]: [f64; 2]) {
        let [share, narrow, round, _] = self.now;
        let weight = share * (1. - STATION * station);
        let more = NARROW * narrow + ROUND * round;
        // Beside the train the running mix already rises by 5–6 dB at
        // 160–250 Hz in a tunnel. Keep the extra bass lift inside the car.
        let goals = [
            (INSIDE[0] + 0.4 * more) * (1. - outside),
            smooth(INSIDE[1], BESIDE[0], outside) + more,
            smooth(INSIDE[2], BESIDE[1], outside) + more,
        ]
        .map(|boost| gain(OPEN + weight * boost));
        let n = sides[0].len() as f64;
        let split = SPLIT.map(|hz| 1. - (-TAU * hz / self.rate).exp());
        for (side, low) in sides.into_iter().zip(&mut self.low) {
            let mut g = self.gains;
            let step: [f64; 3] = std::array::from_fn(|i| (goals[i] - g[i]) / n);
            for out in side {
                let x = f64::from(*out);
                for (y, k) in low.iter_mut().zip(split) {
                    *y += k * (x - *y);
                }
                for (g, step) in g.iter_mut().zip(step) {
                    *g += step;
                }
                *out = (g[0] * low[0] + g[1] * (low[1] - low[0]) + g[2] * (x - low[1])) as f32;
            }
        }
        self.gains = goals;
    }

    /// A soft push on the ears and the windows as the train enters or leaves,
    /// later in the rear cars. An estimate, no recording was measured.
    pub fn portal(&mut self, [left, right]: [&mut [f32]; 2], dt: f64) {
        if self.since > 2.5 {
            return;
        }
        let deep = 1. - (-TAU * 95. / self.rate).exp();
        let envelope = |t: f64| self.blow * (1. - (-t / 0.09).exp()) * (-t / 0.42).exp();
        let (from, to) = (envelope(self.since), envelope(self.since + dt));
        let n = left.len() as f64;
        for (i, (left, right)) in left.iter_mut().zip(right).enumerate() {
            let level = 14. * (from + (to - from) * i as f64 / n);
            let shared = random(&mut self.seed);
            for (out, poles) in [left, right].into_iter().zip(&mut self.push) {
                let x = 0.75 * shared + 0.25 * random(&mut self.seed);
                poles[0] += deep * (x - poles[0]);
                poles[1] += deep * (poles[0] - poles[1]);
                *out += (level * poles[1]) as f32;
            }
        }
        self.since += dt;
    }
}
