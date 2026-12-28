//! Another train beside the listener. Its wheels, its air and, when it is of
//! the same stock, its motors. Levels follow the player's own train as it is
//! heard from outside; what a coach keeps out is an estimate.
use super::bank::{Bank, Mix, Sample};
use super::leaves::Leaves;
use super::screen::Screen;
use super::traction::{Axle, Drive, Motion};
use super::{BLOCK, PI, TAU, bands, ramp, random, sin, smooth, unit};
use seoul_port::around::Passer;

pub(super) struct Neighbour {
    rate: f64,
    seed: i32,
    /// Rolling noise and joints of the wheels: 1, or less on tyres.
    contact: f64,
    stock: [f64; 8],
    linear: bool,
    drive: Drive,
    now: Passer,
    away: f64,
    pass: Sample,
    roll: Sample,
    rail: Sample,
    hits: [Sample; 8],
    hit: usize,
    /// Metres run past the joint beside the listener.
    run: f64,
    time: f64,
    wall: [[f64; 2]; 2],
    screen: Screen,
    leaves: Leaves,
    /// The screen doors before it.
    gates: Leaves,
    noise: [f64; 2],
    motor: f64,
    phases: [f64; 4],
}

impl Neighbour {
    pub fn new(rate: f64, code: &str, key: &str, contact: f64, seed: i32) -> Self {
        Self {
            rate,
            seed,
            contact,
            stock: bands::stock(code),
            linear: matches!(code, "Kk" | "Kp"),
            drive: Drive::new(rate, code, key),
            now: Passer::default(),
            away: 0.,
            pass: Sample::default(),
            roll: Sample::default(),
            rail: Sample::default(),
            hits: [Sample::default(); 8],
            hit: 0,
            run: 0.,
            time: 0.,
            wall: [[0.; 2]; 2],
            screen: Screen::new(rate),
            leaves: Leaves::new(rate),
            gates: Leaves::new(rate),
            noise: [0.; 2],
            motor: 0.,
            phases: [0.; 4],
        }
    }

    pub fn heard(&self, goal: Option<&Passer>) -> bool {
        goal.is_some_and(|p| p.level > 1e-3) || self.now.level > 1e-4
    }

    /// `away`: 1 in the open, 0 behind the walls of a coach.
    pub fn render(&mut self, out: [&mut [f32]; 2], bank: &Bank, goal: Option<&Passer>, away: f64) {
        let n = out[0].len();
        let dt = n as f64 / self.rate;
        if !self.pass.active() {
            let mut start = |key| {
                let mut voice = Sample::looping(bank.region(key));
                voice.cursor = (0.5 + 0.48 * random(&mut self.seed)) * voice.region[1] as f64;
                voice
            };
            (self.pass, self.roll, self.rail) = (start("pass"), start("roll"), start("rail"));
        }
        // One that is gone fades where it was.
        let goal = goal.copied().unwrap_or(Passer { level: 0., beside: 0., ..self.now });
        let screened = goal.wall;
        if self.now.level < 1e-4 {
            self.now = Passer { level: self.now.level, ..goal };
        }
        let (glide, now) = (1. - (-dt * 14.).exp(), &mut self.now);
        for (a, b) in [
            (&mut now.level, goal.level),
            (&mut now.speed, goal.speed),
            (&mut now.closing, goal.closing),
            (&mut now.gain, goal.gain),
            (&mut now.beside, goal.beside),
            (&mut now.pan, goal.pan),
        ] {
            *a = smooth(*a, b, glide);
        }
        (now.length, now.alike, now.wall, now.doors) = (goal.length, goal.alike, goal.wall, goal.doors);
        self.away = smooth(self.away, away, glide);
        self.time += dt;
        let Passer { level, speed, closing, gain, beside, pan, length, alike, .. } = self.now;
        let contact = if alike { self.contact } else { 1. };

        let (mut l, mut r) = ([0_f32; BLOCK], [0_f32; BLOCK]);
        let (l, r) = (&mut l[..n], &mut r[..n]);
        let ratio = bank.hz / self.rate;
        let shift = 343. / (343. - closing.clamp(-90., 90.));
        let run = unit(speed / 20.);
        let moving = ramp(0.18, 4., speed);
        let quick = 1. + 0.5 * ramp(20., 45., speed);
        let mut mix = |voice: &mut Sample, level, pitch| voice.mix(bank, [&mut *l, &mut *r], self.time, ratio, Mix(level, pitch * shift, pan));
        mix(&mut self.pass, level * 0.62 * quick * ramp(2., 20., speed), 0.9 + 0.1 * run);
        mix(&mut self.roll, level * 0.34 * moving * (1. - 0.4 * run) * contact, 0.7 + 0.52 * run);
        mix(&mut self.rail, level * 0.42 * moving * (0.15 + 0.85 * run) * quick * contact, 0.67 + 0.46 * run);

        // Every axle of a car strikes the joint nearest to the listener.
        let from = self.run;
        self.run += speed * dt;
        if beside > 0. && speed > 0.5 && contact > 0.9 {
            for (i, axle) in [0.16 * length - 1.05, 0.16 * length + 1.05, 0.84 * length - 1.05, 0.84 * length + 1.05].into_iter().enumerate() {
                if from < axle && self.run >= axle {
                    let force = 0.4 * level * beside * (speed / 15.).min(1.5).sqrt();
                    for (key, share, pitch) in [(["seam1", "seam2"][i % 2], 1., 0.9 + 0.012 * speed), ("thump", 0.6, 0.95)] {
                        let pitch = pitch + 0.05 * random(&mut self.seed);
                        self.hits[self.hit] = Sample::enable(bank.region(key), Mix(force * share, pitch, pan), self.time, f64::INFINITY);
                        self.hit = (self.hit + 1) % self.hits.len();
                    }
                }
            }
        }
        if self.run >= length.max(5.) {
            self.run = 0.;
        }
        for hit in &mut self.hits {
            if hit.active() {
                let Sample { level, pitch, pan, .. } = *hit;
                hit.mix(bank, [&mut *l, &mut *r], self.time, ratio, Mix(level, pitch, pan));
            }
        }
        if alike {
            self.motors([&mut *l, &mut *r], level, [speed, gain, shift, pan]);
        }
        // Match the player's running noise outside. Inside, the coach filters
        // the passing train below, and the idle saloon keeps its own level.
        let open = smooth(1., super::tunnel::gain(super::tunnel::OPEN), self.away) as f32;
        l.iter_mut().chain(r.iter_mut()).for_each(|x| *x *= open);

        self.leaves.render([&mut *l, &mut *r], self.now.doors, level, pan);
        self.screen.pass([&mut *l, &mut *r], screened);
        // They move with it and stand on this side of their glass.
        self.gates.render([&mut *l, &mut *r], self.now.doors, 0.6 * level * screened, pan);

        // A coach keeps out what is high, twice over.
        let cut = 1. - (-TAU * (800. + 11_000. * self.away) / self.rate).exp();
        let kept = 0.6 + 0.4 * self.away;
        for (k, (out, x)) in out.into_iter().zip([l, r]).enumerate() {
            for (out, x) in out.iter_mut().zip(x) {
                let w = &mut self.wall[k];
                w[0] += cut * (f64::from(*x) - w[0]);
                w[1] += cut * (w[0] - w[1]);
                *out += (kept * w[1]) as f32;
            }
        }
    }

    /// As in `Mixer::traction`, by the change of speed instead of the notch.
    fn motors(&mut self, [left, right]: [&mut [f32]; 2], level: f64, [speed, gain, shift, pan]: [f64; 4]) {
        let [diameter, gear, cycles, _, _, _, mechanical, _] = self.stock;
        let (power, regen) = (unit((gain - 0.08) / 0.6), unit((-gain - 0.08) / 0.6));
        let wheel = speed / (PI * diameter);
        let rotor = wheel * gear;
        let hz = if self.linear { speed * 6.8 } else { rotor * cycles };
        let motion = Motion { speed, outside: 1., linear: self.linear, level: 1.2 * mechanical };
        self.drive.prepare(&motion, power, regen);
        let steps = [hz, hz * 1.0039 + 0.41, wheel, rotor * 14.].map(|hz| hz * shift / self.rate);
        let (soft, rattle) = (self.drive.color, 1. - (-TAU * 1460. / self.rate).exp());
        let target = level * if self.contact < 0.2 { 0.6 } else { 1. };
        let (a, b) = ((1. - pan).sqrt(), (1. + pan).sqrt());
        let slope = (target - self.motor) / left.len() as f64;
        for (left, right) in left.iter_mut().zip(right) {
            let [x, y] = [random(&mut self.seed), random(&mut self.seed)];
            self.noise[0] += soft * (x - self.noise[0]);
            self.noise[1] += rattle * (y - self.noise[1]);
            for (phase, step) in self.phases.iter_mut().zip(steps) {
                *phase = (*phase + step).fract();
            }
            let [flutter, contact] = self.noise;
            let [phase, secondary, wheel, mesh] = self.phases;
            let wobble = 0.027 * sin(wheel) + flutter * 0.37;
            let axle = Axle { flutter, secondary, wheel, mesh, contact };
            let sound = self.drive.sample(&axle, phase + 0.024 * flutter, wobble);
            self.motor += slope;
            *left += (self.motor * a * sound) as f32;
            *right += (self.motor * b * sound) as f32;
        }
    }
}
