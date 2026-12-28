//! Rooms around the listener and the terminal derailment sequence.
use super::bank::{Bank, Mix, Sample};
use super::{Camera, Cause, Derailment, Frame, TAU, ramp, saturate, sin, smooth, unit};
use seoul_port::scene::derailment::{Blow, Impact};
use seoul_port::simulation::Blows;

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
    /// So many frames ago, fewer than the line holds.
    fn back(&self, frames: usize) -> f64 {
        let n = self.data.len();
        f64::from(self.data[(self.cursor + n - frames) % n])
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
    /// From the near and from the far wall, then the length of the room.
    a: Line,
    b: Line,
    c: Line,
    d: Line,
    /// Frames back in the second line to the wall of a single bore.
    close: usize,
    hl: f64,
    hr: f64,
    low: [f64; 2],
    dc: [f64; 2],
    master: f64,
}

pub(super) struct Room {
    pub tunnel: f64,
    /// Walls close by on both sides.
    pub narrow: f64,
    pub platform: f64,
    pub outside: f64,
}

/// The way from the wheels to a wall 1.5 m from the car and back, and to
/// that behind the opposite road.
const NEAR: f64 = 0.0103;
const FAR: f64 = 0.0347;

impl Space {
    pub(super) fn new(rate: f64) -> Self {
        Self {
            rate,
            a: Line::new(NEAR, rate),
            b: Line::new(FAR, rate),
            c: Line::new(0.0397, rate),
            d: Line::new(0.0533, rate),
            close: (0.0117 * rate) as usize,
            hl: 0.,
            hr: 0.,
            low: [0.; 2],
            dc: [0.; 2],
            master: 0.,
        }
    }

    /// Adds the reflections.
    pub(super) fn echo(&mut self, [left, right]: [&mut [f32]; 2], room: &Room) {
        let &Room { tunnel, narrow, platform, outside } = room;
        // In the open it rings on much longer than one hears in the car.
        let tail = 0.31 + tunnel * (0.33 + 0.12 * outside) + 0.13 * platform;
        let wet = (tunnel * (0.3 + 0.05 * narrow) + platform * 0.062) * (0.72 + outside * 0.65);
        let damp = 1. - (-TAU * 3650. / self.rate).exp();
        for (left, right) in left.iter_mut().zip(right) {
            let (l, r) = (f64::from(*left), f64::from(*right));
            let (al, cl, dr) = (self.a.read(), self.c.read(), self.d.read());
            let br = smooth(self.b.read(), self.b.back(self.close), narrow);
            self.hl += damp * (cl - self.hl);
            self.hr += damp * (dr - self.hr);
            self.a.write(l + 0.27 * br);
            self.b.write(r - 0.24 * al);
            self.c
                .write(0.61 * al + 0.3 * r + tail * 0.7071 * (self.hl + self.hr));
            self.d
                .write(0.61 * br + 0.3 * l + tail * 0.7071 * (self.hl - self.hr));
            *left = (l + wet * (0.62 * al + 0.3 * br + 0.78 * cl + 0.4 * dr)) as f32;
            *right = (r + wet * (0.58 * br + 0.3 * al + 0.82 * dr - 0.29 * cl)) as f32;
        }
    }

    /// What the car keeps out, and the volume.
    pub(super) fn finish(&mut self, [left, right]: [&mut [f32]; 2], [outside, opening]: [f64; 2], volume: f64) {
        let lp = 1. - (-TAU * (3750. + 9700. * outside + 2450. * opening) / self.rate).exp();
        let hp = 1. - (-TAU * 26. / self.rate).exp();
        let gain_step = (volume - self.master) / left.len() as f64;
        for (left, right) in left.iter_mut().zip(right) {
            self.master += gain_step;
            for (i, out) in [left, right].into_iter().enumerate() {
                self.low[i] += lp * (f64::from(*out) - self.low[i]);
                self.dc[i] += hp * (self.low[i] - self.dc[i]);
                *out = saturate((self.low[i] - self.dc[i]) * self.master) as f32;
            }
        }
    }
}

/// Resonances of a struck car body and of glass, in Hz, with their decay.
const BODY: [(f64, f64); 6] = [(63., 5.2), (287., 7.5), (463., 9.), (811., 12.), (1279., 16.), (1973., 21.)];
/// Who calls out, and when: region, start, pitch, level and pan.
const CRIES: [(&str, f64, f64, f64, f64); 7] = [
    ("shout", 0.42, 1.03, 0.8, 0.2),
    ("scream", 0.78, 1., 0.95, -0.28),
    ("cry", 1.62, 0.94, 0.8, 0.36),
    ("scream", 2.9, 0.87, 0.72, 0.31),
    ("shout", 3.7, 0.9, 0.62, -0.36),
    ("cry", 4.9, 1.07, 0.55, -0.16),
    ("scream", 6.1, 1.12, 0.42, 0.05),
];

/// The derailment replaces the running mix: every blow to the train, the
/// wheels in the ballast, the passengers, and the sirens afterwards. All of
/// it follows the clock of the derailment, so a pause holds it and nothing
/// can outlive the ride.
pub(super) struct DerailmentSound {
    duration: f64,
    side: f64,
    strength: f64,
    blows: Blows,
    hz: f64,
    low: f64,
    high: f64,
    edge: f64,
    age: f64,
    next: usize,
    body: f64,
    ring: f64,
    air: f64,
    level: f64,
    modes: [f64; BODY.len()],
    phases: [f64; BODY.len()],
    scrape: f64,
    hit: f64,
    glass: f64,
    shard: f64,
    chirp: f64,
    crowd: Sample,
    murmur: Sample,
    voices: [Sample; CRIES.len()],
    called: usize,
    wail: f64,
    horn: f64,
    muffle: [f64; 2],
    pub paused: bool,
}

impl DerailmentSound {
    pub(super) fn new(incident: &Derailment, hz: f64) -> Self {
        let mut blows = incident.impacts;
        if blows[0].is_none() {
            // Without a scene, the usual blows for the cause.
            let usual: &[f64] = match incident.cause {
                Cause::Collision => &[0., 0.087, 0.26, 0.54, 1.03, 1.68],
                Cause::Buffer => &[0., 0.19, 0.47, 0.92],
                Cause::Overspeed => &[0., 0.13, 0.32, 0.59, 0.96, 1.45, 2.13],
            };
            for (i, (slot, at)) in blows.iter_mut().zip(usual).enumerate() {
                let force = 1. / (1. + 0.25 * i as f64);
                *slot = Some(Impact { at: *at, force, car: incident.car, kind: Blow::Crash });
            }
        }
        Self {
            duration: incident.duration,
            side: incident.side,
            strength: 0.51 + 0.49 * unit(incident.speed / 110.),
            blows,
            hz,
            low: 1. - (-TAU * 190. / hz).exp(),
            high: 1. - (-TAU * 2300. / hz).exp(),
            edge: 1. - (-TAU * 5200. / hz).exp(),
            age: 0.,
            next: 0,
            body: 0.,
            ring: 0.,
            air: 0.,
            level: 0.,
            modes: [0.; 6],
            phases: [0.; 6],
            scrape: 0.,
            hit: 0.,
            glass: 0.,
            shard: 0.,
            chirp: 0.,
            crowd: Sample::default(),
            murmur: Sample::default(),
            voices: Default::default(),
            called: 0,
            wail: 0.,
            horn: 0.,
            muffle: [0.; 2],
            paused: false,
        }
    }

    pub(super) fn update(&mut self, frame: &Frame) {
        self.age = self.age.max(frame.derailment.map_or(0., |d| d.elapsed) + frame.after);
        self.paused = frame.paused || frame.volume == 0.;
    }

    pub(super) fn render(
        &mut self,
        frame: &Frame,
        bank: &Bank,
        ratio: f64,
        mut random: impl FnMut() -> f64,
        [left, right]: [&mut [f32]; 2],
    ) {
        if self.paused && self.level < 0.00001 {
            return;
        }
        let quiet = frame.quiet;
        let inside = frame.camera != Camera::Exterior;
        let inv = 1. / self.hz;
        let gain = if self.paused { 0. } else { 0.56 * self.strength * unit(frame.volume) };
        let fade = 1. - (-inv * 170.).exp();
        let (release, shatter, tick) = ((-inv * 11.).exp(), (-inv * 3.4).exp(), (-inv * 620.).exp());
        self.voices(bank, ratio, [&mut *left, &mut *right], quiet, inside);
        // The walls of a car hold the voices back when heard from outside.
        let muffle = if inside { 1. } else { 1. - (-TAU * 1500. * inv).exp() };
        for (left, right) in left.iter_mut().zip(right) {
            let t = self.age;
            // A late frame skips old blows instead of stacking them into one.
            while let Some(blow) = self.blows.get(self.next).copied().flatten().filter(|k| t >= k.at) {
                self.next += 1;
                let late = t - blow.at;
                if late < 0.5 {
                    let distance = (frame.car as f64 - blow.car as f64).abs();
                    let force = blow.force * (-11. * late).exp() / (1. + 0.16 * distance)
                        * if quiet { 0.42 } else { 1. }
                        * if blow.kind == Blow::Derail { 0.6 } else { 1. };
                    self.hit = (self.hit * 0.5 + force).min(1.);
                    for mode in &mut self.modes {
                        *mode = (*mode * 0.5 + force * (0.55 + 0.45 * random().abs())).min(1.);
                    }
                    if blow.kind == Blow::Break || blow.kind == Blow::Crash && blow.force > 0.3 {
                        self.glass = (self.glass + force * 0.8).min(1.);
                    }
                }
            }
            let rest = (1. - t / self.duration).max(0.);
            let (noise, crack) = (random(), random());
            self.body += self.low * (noise - self.body);
            self.ring += self.high * (noise - self.ring);
            self.air += self.edge * (noise - self.air);
            let mut metal = 0.;
            for k in 0..BODY.len() {
                self.phases[k] += BODY[k].0 * (1. + 0.05 * self.hit) * inv;
                metal += self.modes[k] * sin(self.phases[k]);
            }
            self.scrape += (640. + 930. * rest + 61. * self.ring) * inv;
            // Splinters: short high pings, thinning out as the glass settles.
            if crack > 1. - 0.012 * self.glass {
                self.shard = self.glass * (0.5 + 0.5 * noise.abs());
                self.chirp = 0.6 + 0.4 * crack;
            }
            let splinter = self.shard * (noise - self.air) * self.chirp;
            self.level += fade * (gain - self.level);
            let knock = 0.24 * metal + self.hit * (0.62 * self.ring + 1.9 * self.body);
            let drag = ramp(0., 0.085, t) * rest * rest * if quiet { 0.5 } else { 1. };
            let grind = drag
                * (0.23 * (self.ring - self.body)
                    + 1.5 * self.body
                    + 0.034 * sin(self.scrape) * (1. + 0.6 * self.ring));
            let mut siren = 0.;
            if t > self.duration {
                // A fire engine rises and falls, an ambulance alternates two
                // tones.
                let u = t - self.duration;
                let near = ramp(0.2, 4., u)
                    * (0.35 + 0.65 * (1. - ramp(14., 24., u)))
                    * (1. - ramp(60., 75., u));
                let swing = (u / 4.4) % 1.;
                let rise =
                    if swing < 0.55 { ramp(0., 0.55, swing) } else { 1. - ramp(0.55, 1., swing) };
                self.wail += (480. + 760. * rise) * inv;
                self.horn += if (u * 1.35) % 1. < 0.5 { 960. } else { 770. } * inv;
                siren = near
                    * (0.030 * (sin(self.wail) + 0.42 * sin(3. * self.wail) + 0.16 * sin(5. * self.wail))
                        + 0.017 * (sin(self.horn) + 0.35 * sin(3. * self.horn)) * ramp(2.5, 7., u))
                    * if quiet { 0.6 } else { 1. };
            }
            let pan = 0.26 * self.side * rest;
            let sample = knock + grind + 0.55 * splinter;
            let [l, r] = &mut self.muffle;
            *l += muffle * (f64::from(*left) - *l);
            *r += muffle * (f64::from(*right) - *r);
            *left = saturate(self.level * (*l + sample * (1. - pan) + siren * 1.12)) as f32;
            *right = saturate(self.level * (*r + sample * (1. + pan) + siren * 0.88)) as f32;
            if !self.paused {
                self.age += inv;
            }
            self.hit *= release;
            self.glass *= shatter;
            self.shard *= tick;
            for (mode, (_, decay)) in self.modes.iter_mut().zip(BODY) {
                *mode *= 1. - decay * inv;
            }
        }
    }

    /// The people on board, louder inside the train.
    fn voices(&mut self, bank: &Bank, ratio: f64, [left, right]: [&mut [f32]; 2], quiet: bool, inside: bool) {
        if self.paused {
            return;
        }
        let t = self.age;
        let volume = if quiet {
            0.
        } else if inside {
            1.
        } else {
            0.6
        };
        if !self.crowd.active() && t < self.duration {
            self.crowd = Sample::looping(bank.region("panic"));
            self.murmur = Sample::looping(bank.region("crowd"));
        }
        let after = t - self.duration;
        let panic = volume
            * 0.72
            * ramp(0.25, 1.3, t)
            * (1. - 0.55 * ramp(self.duration * 0.7, self.duration + 2., t))
            * (1. - ramp(3., 16., after));
        let rest = volume * 0.42 * ramp(1.6, 4., t) * (1. - ramp(6., 26., after));
        self.crowd.mix(bank, [&mut *left, &mut *right], t, ratio, Mix(panic, 0.97, 0.1 * self.side));
        self.murmur.mix(bank, [&mut *left, &mut *right], t, ratio, Mix(rest, 0.92, -0.18 * self.side));
        while let Some((key, at, pitch, level, pan)) = CRIES.get(self.called).copied().filter(|c| t >= c.1) {
            // Fewer call out when the train only just leaves the rails.
            if t - at < 0.4 && at < self.duration + 0.5 && (self.called < 2 || self.strength > 0.68) {
                self.voices[self.called] =
                    Sample::enable(bank.region(key), Mix(level, pitch, pan), at, f64::INFINITY);
            }
            self.called += 1;
        }
        for v in self.voices.iter_mut().filter(|v| v.active()) {
            let mix = Mix(v.level * volume * 0.85, v.pitch, v.pan);
            v.mix(bank, [&mut *left, &mut *right], t, ratio, mix);
        }
    }
}
