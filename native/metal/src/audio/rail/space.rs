//! Rooms around the listener and the terminal derailment sequence.
use super::{Derailment, Frame, TAU, ramp, saturate, sin, unit};

struct Line {
    data: Vec<f32>,
    cursor: usize,
}

impl Line {
    fn new(seconds: f64, rate: f64) -> Self {
        Self {
            data: vec![0.; (seconds * rate).round() as usize],
            cursor: 0,
        }
    }
    fn read(&self) -> f64 {
        f64::from(self.data[self.cursor])
    }
    fn write(&mut self, value: f64) {
        self.data[self.cursor] = value as f32;
        self.cursor += 1;
        if self.cursor == self.data.len() {
            self.cursor = 0;
        }
    }
}

// Independent room paths with cross-coupled, damped late reflections. As a
// portal opens the running noise loses its short tunnel slap and its tail.
pub(super) struct Space {
    rate: f64,
    a: Line,
    b: Line,
    c: Line,
    d: Line,
    hl: f64,
    hr: f64,
    low: [f64; 2],
    dc: [f64; 2],
    master: f64,
}

pub(super) struct Room {
    pub tunnel: f64,
    pub platform: f64,
    pub outside: f64,
    pub opening: f64,
}

impl Space {
    pub(super) fn new(rate: f64) -> Self {
        Self {
            rate,
            a: Line::new(0.0133, rate),
            b: Line::new(0.0191, rate),
            c: Line::new(0.0397, rate),
            d: Line::new(0.0533, rate),
            hl: 0.,
            hr: 0.,
            low: [0.; 2],
            dc: [0.; 2],
            master: 0.,
        }
    }

    pub(super) fn process(&mut self, [left, right]: [&mut [f32]; 2], room: &Room, volume: f64) {
        let &Room {
            tunnel,
            platform,
            outside,
            opening,
        } = room;
        let tail = 0.31 + 0.31 * tunnel + 0.15 * platform;
        let wet = (tunnel * 0.27 + platform * 0.062) * (0.72 + outside * 0.65);
        let damp = 1. - (-TAU * 3650. / self.rate).exp();
        let lp = 1. - (-TAU * (3750. + 9700. * outside + 2450. * opening) / self.rate).exp();
        let hp = 1. - (-TAU * 26. / self.rate).exp();
        let gain_step = (volume - self.master) / left.len() as f64;
        for (left, right) in left.iter_mut().zip(right) {
            let (l, r) = (f64::from(*left), f64::from(*right));
            let (al, br, cl, dr) = (self.a.read(), self.b.read(), self.c.read(), self.d.read());
            self.hl += damp * (cl - self.hl);
            self.hr += damp * (dr - self.hr);
            self.a.write(l + 0.27 * br);
            self.b.write(r - 0.24 * al);
            self.c
                .write(0.61 * al + 0.3 * r + tail * 0.7071 * (self.hl + self.hr));
            self.d
                .write(0.61 * br + 0.3 * l + tail * 0.7071 * (self.hl - self.hr));
            let wet_l = 0.62 * al + 0.3 * br + 0.78 * cl + 0.4 * dr;
            let wet_r = 0.58 * br + 0.3 * al + 0.82 * dr - 0.29 * cl;
            self.low[0] += lp * (l + wet * wet_l - self.low[0]);
            self.low[1] += lp * (r + wet * wet_r - self.low[1]);
            self.master += gain_step;
            for (i, out) in [left, right].into_iter().enumerate() {
                self.dc[i] += hp * (self.low[i] - self.dc[i]);
                *out = saturate((self.low[i] - self.dc[i]) * self.master) as f32;
            }
        }
    }
}

// A terminal sequence replaces the running mix. No independent source,
// timeout or queued sample can outlive the ride or start again on resume.
pub(super) struct DerailmentSound {
    duration: f64,
    car: f64,
    side: f64,
    strength: f64,
    knocks: &'static [f64],
    hz: f64,
    low: f64,
    high: f64,
    age: f64,
    next: usize,
    body: f64,
    ring: f64,
    level: f64,
    bass: f64,
    metal: f64,
    scrape: f64,
    hit: f64,
    pub stopped: bool,
}

impl DerailmentSound {
    pub(super) fn new(incident: &Derailment, hz: f64) -> Self {
        use super::Cause;
        Self {
            duration: incident.duration,
            car: incident.car as f64,
            side: incident.side,
            strength: 0.51 + 0.49 * unit(incident.speed / 110.),
            knocks: match incident.cause {
                Cause::Collision => &[0., 0.087, 0.26, 0.54, 1.03, 1.68],
                Cause::Buffer => &[0., 0.19, 0.47, 0.92],
                Cause::Overspeed => &[0., 0.13, 0.32, 0.59, 0.96, 1.45, 2.13],
            },
            hz,
            low: 1. - (-TAU * 190. / hz).exp(),
            high: 1. - (-TAU * 2300. / hz).exp(),
            age: 0.,
            next: 0,
            body: 0.,
            ring: 0.,
            level: 0.,
            bass: 0.,
            metal: 0.,
            scrape: 0.,
            hit: 0.,
            stopped: false,
        }
    }

    pub(super) fn update(&mut self, frame: &Frame) {
        self.age = self.age.max(frame.derailment.map_or(0., |d| d.elapsed));
        if frame.paused || frame.volume == 0. || self.age >= self.duration {
            self.stopped = true;
        }
    }

    pub(super) fn render(
        &mut self,
        frame: &Frame,
        mut random: impl FnMut() -> f64,
        [left, right]: [&mut [f32]; 2],
    ) {
        if self.stopped {
            return;
        }
        let distance = (frame.car as f64 - self.car).abs();
        let pan = 0.26 * self.side;
        let gain = self.strength * unit(frame.volume) / (1. + 0.12 * distance);
        let inv = 1. / self.hz;
        let step = inv * frame.rate;
        let release = (-step * 14.).exp();
        let fade = 1. - (-inv * 170.).exp();
        for (left, right) in left.iter_mut().zip(right) {
            let t = self.age;
            if t >= self.duration {
                self.stopped = true;
                break;
            }
            // The spacings grow as the car slows. A late frame skips any old
            // transients instead of stacking them into a single loud impact.
            while self.knocks.get(self.next).is_some_and(|&k| t >= k) {
                self.hit =
                    (-14. * (t - self.knocks[self.next])).exp() / (1. + 0.25 * self.next as f64);
                self.next += 1;
            }
            let remaining = 1. - t / self.duration;
            let noise = random();
            self.body += self.low * (noise - self.body);
            self.ring += self.high * (noise - self.ring);
            self.bass += (54. + 33. * self.hit) * inv;
            self.metal += (285. + 153. * remaining) * inv;
            self.scrape += (710. + 960. * remaining + 52. * self.ring) * inv;
            self.level += fade * (gain - self.level);
            let knock =
                self.hit * (0.24 * sin(self.bass) + 0.075 * sin(self.metal) + 0.17 * self.ring);
            let grind =
                ramp(0., 0.085, t) * (0.11 * (self.ring - self.body) + 0.019 * sin(self.scrape));
            let sample = self.level * remaining * remaining * (knock + grind);
            *left = (sample * (1. - pan)) as f32;
            *right = (sample * (1. + pan)) as f32;
            self.age += step;
            self.hit *= release;
        }
    }
}
