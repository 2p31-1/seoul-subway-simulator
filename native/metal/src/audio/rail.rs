//! Port of `RailMixer` in public/audio/rail.js, the mixer the web game runs
//! in its AudioWorklet. Every expression keeps the source's double precision
//! and evaluation order, so both produce the same samples from the same
//! frames and events. Only the Tokyo fleets are left out. See rail/parity.rs.
//! rail/body.rs and rail/around.rs are newer than the web game and left out of
//! that comparison.
//! Korean sound references are in docs/seoul-audio.md and docs/traction.md.
pub(crate) use seoul_port::{
    audio::{Cause, Frame, Listener as Camera},
    simulation::{Derailment, EventName as Event},
};
use std::{f64::consts::PI, sync::OnceLock};

mod around;
mod bands;
mod bank;
mod body;
mod coupler;
mod doors;
mod gate;
mod leaves;
mod lever;
mod passer;
mod pump;
#[cfg(test)]
pub(super) mod message;
mod screen;
mod seat;
mod slip;
mod space;
mod traction;
mod tunnel;
mod warning;
mod wiper;

pub(crate) use around::Around;
#[cfg(test)]
pub(crate) use seoul_port::around::{Bump, Passer, Tunnel};
use around::Surroundings;
use coupler::Coupler;
use leaves::Leaves;
use lever::Levers;
use bank::{Bank, Mix, Sample};
use body::Body;
use pump::Pump;
use slip::Slip;
use space::{DerailmentSound, Room, Space};
use tunnel::Walls;
use traction::{Axle, Drive, Motion};
use warning::Warning;
use seat::Seat;
use wiper::Blade;

const TAU: f64 = 2. * PI;
/// Frames mixed with one set of smoothed controls, as in an AudioWorklet.
pub(super) const BLOCK: usize = 128;

fn sin(turns: f64) -> f64 {
    static WAVE: OnceLock<Vec<f32>> = OnceLock::new();
    let wave = WAVE.get_or_init(|| {
        (0..16384)
            .map(|i| (TAU * f64::from(i) / 16384.).sin() as f32)
            .collect()
    });
    f64::from(wave[(turns * 16384.) as i64 as usize & 16383])
}
fn unit(x: f64) -> f64 {
    if x <= 0. {
        0.
    } else if x >= 1. {
        1.
    } else {
        x
    }
}
fn ramp(a: f64, b: f64, x: f64) -> f64 {
    let t = unit((x - a) / (b - a));
    t * t * (3. - 2. * t)
}
fn smooth(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
fn saturate(x: f64) -> f64 {
    if x.abs() < 0.7 {
        x
    } else {
        x.signum() * (0.7 + 0.23 * (1. - ((0.7 - x.abs()) / 0.23).exp()))
    }
}
fn clamp_curve(radians_per_metre: f64) -> f64 {
    (radians_per_metre * 245.).clamp(-1., 1.)
}

/// The selected vehicle: fleet code, number of the recorded formation, and
/// length of one car in metres.
pub(super) struct Train<'a> {
    pub code: &'a str,
    pub number: &'a str,
    pub length: f64,
}

struct Field {
    vent: Sample,
    platform: Sample,
    roll: Sample,
    rail: Sample,
    roar: Sample,
    draft: Sample,
    pass: Sample,
    flange: Sample,
    friction: Sample,
}

pub(super) struct Mixer {
    rate: f64,
    stock: [f64; 8],
    linear: bool,
    tyres: bool,
    levitated: bool,
    drive: Drive,
    bank: Bank,
    ratio: f64,
    field: Field,
    voices: [Sample; 32],
    walls: [usize; 2],
    space: Space,
    derailment: Option<DerailmentSound>,
    goal: Option<Frame>,
    started: bool,
    seed: i32,
    regen: f64,
    air: f64,
    pressure: f64,
    motor_level: f64,
    time: f64,
    live_time: f64,
    position: f64,
    error: f64,
    since_frame: f64,
    buzzer_at: f64,
    buzzer_phase: f64,
    speed: f64,
    power: f64,
    opening: f64,
    station: f64,
    tunnel: f64,
    steer: f64,
    outside: f64,
    front: f64,
    cab: f64,
    window: f64,
    level: f64,
    approach: f64,
    relative: f64,
    cross_speed: f64,
    cross_level: f64,
    doppler: f64,
    impact: f64,
    ringing: f64,
    metal: f64,
    bass: f64,
    floor: f64,
    contact: f64,
    flutter: f64,
    wheel: f64,
    phase: f64,
    secondary: f64,
    mesh: f64,
    fan: f64,
    auxiliary: f64,
    whistle: f64,
    last_note: f64,
    last_valve: f64,
    length: f64,
    axles: [f64; 6],
    /// The bogie of the car in front.
    ahead: [f64; 2],
    /// Curve of a turnout under the car, and how much it rocks the body.
    turning: f64,
    sway: f64,
    pump: Pump,
    /// None only as in the web game.
    body: Option<Body>,
    around: Option<Surroundings>,
    slip: Slip,
    warning: Warning,
    wiper: Blade,
    seat: Seat,
    levers: Levers,
    coupler: Coupler,
    /// Where the sound of an accident stood, and what is left of it when the
    /// train is back on the rails.
    last: [f32; 2],
    tail: [f32; 2],
    /// Between the cars, in front and at the back, and how far each is open.
    ends: [(Leaves, f64); 2],
    /// How much faster the motors turn than the train runs, in m/s, and how
    /// much of their torque they keep.
    creep: [f64; 2],
    walls_about: Walls,
}

impl Mixer {
    pub(super) fn new(rate: f64, train: &Train) -> Self {
        let code = train.code;
        let key = match (code, train.number) {
            ("K1", n @ ("312014" | "311047" | "5111")) => n,
            ("K1", _) => "312025",
            ("K2", n @ ("2045" | "2058")) => n,
            _ => code,
        };
        let mut seed = 3569 + i32::from(code.as_bytes()[0]) * 17881;
        let bank = Bank::new(code, train.number);
        let mut voice = |key| {
            let mut voice = Sample::looping(bank.region(key));
            voice.cursor = (0.5 + 0.48 * random(&mut seed)) * voice.region[1] as f64;
            voice
        };
        // The order fixes which random start each loop gets.
        let field = Field {
            vent: voice("vent"),
            platform: voice("platform"),
            roll: voice("roll"),
            rail: voice("rail"),
            roar: voice("roar"),
            draft: voice("draft"),
            pass: voice("pass"),
            flange: voice("flange"),
            friction: voice("friction"),
        };
        let linear = matches!(code, "Kk" | "Kp");
        let b = train.length * 0.34;
        let w = if linear { 0.94 } else { 1.055 };
        let tyres = matches!(code, "Kj" | "Kn");
        let levitated = code == "Kp";
        let contact = if levitated {
            0.15
        } else if tyres {
            0.55
        } else {
            1.
        };
        let body = Some(Body::new(rate, contact));
        let around = body.is_some().then(|| Surroundings::new(rate, code, key, contact));
        Self {
            rate,
            stock: bands::stock(code),
            linear,
            tyres,
            levitated,
            drive: Drive::new(rate, code, key),
            ratio: bank.hz / rate,
            walls: ["chime", "slide"].map(|key| bank.region(key)[0]),
            bank,
            field,
            voices: [Sample::default(); 32],
            space: Space::new(rate),
            derailment: None,
            goal: None,
            started: false,
            seed,
            regen: 0.,
            air: 0.,
            pressure: 0.,
            motor_level: 1.,
            time: 0.,
            live_time: 0.,
            position: 0.,
            error: 0.,
            since_frame: 0.,
            buzzer_at: f64::NEG_INFINITY,
            buzzer_phase: 0.,
            speed: 0.,
            power: 0.,
            opening: 0.,
            station: 0.,
            tunnel: 0.,
            steer: 0.,
            outside: 0.,
            front: 0.,
            cab: 0.,
            window: 0.,
            level: 0.,
            approach: 1.,
            relative: f64::INFINITY,
            cross_speed: 0.,
            cross_level: 0.,
            doppler: 1.,
            impact: 0.,
            ringing: 0.,
            metal: 0.,
            bass: 0.,
            floor: 0.,
            contact: 0.,
            flutter: 0.,
            wheel: 0.,
            phase: 0.,
            secondary: 0.,
            mesh: 0.,
            fan: 0.,
            auxiliary: 0.,
            whistle: 0.,
            last_note: 0.,
            last_valve: -10.,
            length: train.length,
            // Two wheelsets at each bogie, plus the closest bogie of the
            // following car.
            axles: [
                b + w,
                b - w,
                -b + w,
                -b - w,
                -train.length + b + w,
                -train.length + b - w,
            ],
            // The knocks of a turnout also carry from the bogie of the car
            // in front.
            ahead: [train.length - b + w, train.length - b - w],
            turning: 0.,
            sway: 0.,
            pump: Pump::new(code, train.number),
            body,
            around,
            slip: Slip::new(rate),
            warning: Warning::new(rate),
            wiper: Blade::new(rate),
            seat: Seat::new(rate),
            levers: Levers::new(rate),
            coupler: Coupler::new(rate),
            last: [0.; 2],
            tail: [0.; 2],
            ends: [(); 2].map(|_| (Leaves::new(rate), 0.)),
            creep: [0., 1.],
            walls_about: Walls::new(rate),
        }
    }

    fn random(&mut self) -> f64 {
        random(&mut self.seed)
    }

    /// Smoothed speed, power and regeneration of the last block.
    pub(super) fn load(&self) -> [f64; 3] {
        [self.speed, self.power, self.regen]
    }

    /// Master level of the last block, after pause and volume fades.
    pub(super) fn level(&self) -> f64 {
        self.level
    }

    fn play(&mut self, key: &str, level: f64, pitch: f64, pan: f64) {
        self.cue(key, level, pitch, pan, self.time, f64::INFINITY);
    }

    fn cue(&mut self, key: &str, level: f64, pitch: f64, pan: f64, at: f64, duration: f64) {
        let region = self.bank.region(key);
        *self.quiet() = Sample::enable(region, Mix(level, pitch, pan), at, duration);
    }

    // The first free voice, or the quietest one when all are sounding.
    fn quiet(&mut self) -> &mut Sample {
        let mut best = 0;
        for (i, voice) in self.voices.iter().enumerate() {
            if !voice.active() {
                best = i;
                break;
            }
            if voice.level < self.voices[best].level {
                best = i;
            }
        }
        &mut self.voices[best]
    }

    /// The train is back on the rails, some seconds earlier.
    pub(super) fn rewind(&mut self, at: f64) {
        self.derailment = None;
        self.tail = std::mem::take(&mut self.last);
        self.voices.iter_mut().for_each(Sample::stop);
        (self.goal, self.started) = (None, false);
        (self.time, self.live_time) = (at, at);
        self.buzzer_at = f64::NEG_INFINITY;
        self.last_valve = -10.;
        self.levers.forget();
        self.level = 0.;
    }
    pub(super) fn frame(&mut self, msg: Frame) {
        let previous = self.goal.replace(msg);
        if msg.derailment.is_some() || self.derailment.is_some() {
            if self.derailment.is_none() {
                self.derailment = msg
                    .derailment
                    .map(|incident| DerailmentSound::new(&incident, self.rate));
                for v in &mut self.voices {
                    v.stop();
                }
            }
            if let Some(sound) = &mut self.derailment {
                sound.update(&msg);
            }
            self.started = true;
            self.since_frame = 0.;
            return;
        }
        if previous.is_none_or(|p| p.rate != msg.rate) {
            for v in &mut self.voices {
                if v.active()
                    && let Some(opening) = v.door
                {
                    let region = self.bank.door(opening, msg.rate);
                    v.cursor *= region[1] as f64 / v.region[1] as f64;
                    v.region = region;
                }
            }
        }
        self.time = msg.at;
        if msg.doors > 0. && msg.at >= self.buzzer_at {
            self.buzzer_at = f64::NEG_INFINITY;
        }
        self.since_frame = 0.;
        if previous.is_none() || (msg.position - self.position).abs() > 8. {
            self.position = msg.position;
            self.speed = msg.speed;
            self.station = msg.station;
            self.tunnel = f64::from(msg.tunnel);
            self.opening = msg.doors;
            self.started = true;
        }
        self.error = msg.position - self.position;
        if msg.passing.is_finite() {
            // Reconstruct signed separation from the two train centres. The other
            // train reaches the front car before the centre-to-centre distance is 0.
            match previous.filter(|p| p.passing.is_finite()) {
                None => {
                    self.approach = 1.;
                    self.cross_speed = 12. + msg.speed;
                }
                Some(p) if msg.at - p.at > 0.001 => {
                    let speed = (p.passing - msg.passing) / (msg.at - p.at);
                    if speed.abs() > 0.05 {
                        self.approach = speed.signum();
                    }
                    self.cross_speed = smooth(self.cross_speed, speed.abs().min(64.), 0.35);
                }
                Some(_) => (),
            }
            let next = msg.passing * self.approach - msg.ear_offset;
            if self.relative.is_finite() && next < self.relative && self.relative - next < 8. {
                let seam = msg.half - next;
                let before = msg.half - self.relative;
                if seam >= 0.
                    && seam <= msg.half * 2.
                    && (seam / self.length).floor() != (before / self.length).floor()
                {
                    let pitch = 1.12 + self.random() * 0.08;
                    let level = 0.135 * unit(self.cross_speed / 20.) * self.walls_about.across();
                    self.play("seam2", level, pitch, 0.74);
                }
            }
            self.relative = next;
        } else {
            self.relative = f64::INFINITY;
            self.cross_speed = 0.;
        }
        // Changing listening position is not a brake application.
        if previous.is_none_or(|p| msg.car != p.car) {
            self.pressure = msg.cylinder;
        }
        let Some(previous) = previous.filter(|_| !msg.paused) else {
            return;
        };
        // The compressor stops: the dryer blows its water out.
        if previous.pump && !msg.pump && self.pump.spin > 0.5 {
            self.pump.purge = Some(0.);
        }
        let cab = msg.camera == Camera::Cab;
        if msg.cut_out != previous.cut_out && cab {
            self.play("relay", 0.26, if msg.cut_out { 0.77 } else { 1.12 }, -0.38);
        }
        // Hiss belongs to cylinder filling and release, not the driver
        // moving the handle when electric braking takes the entire load.
        let pressure = msg.cylinder;
        let delta = pressure - self.pressure;
        if msg.speed > 0.45 && delta.abs() > 31. && msg.at - self.last_valve > 0.34 {
            let strength = 0.1 + 0.27 * unit(delta.abs() / 210.);
            let (key, pitch) = if delta > 0. {
                ("breathe", 0.94)
            } else {
                ("release", 1.08)
            };
            self.cue(key, strength, pitch, 0.27, msg.at, 0.58);
            self.last_valve = msg.at;
            self.pressure = pressure;
        } else if msg.speed <= 0.45 {
            self.pressure = pressure;
        }
    }

    /// The chime before the voice that announces the doors, on the trains
    /// which have one.
    pub(super) fn chime(&mut self, at: f64) {
        let rate = self.goal.map_or(1., |goal| goal.rate);
        if let Some(region) = self.bank.chime(rate).filter(|_| self.derailment.is_none()) {
            let fine = self.bank.fine;
            *self.quiet() = Sample::enable(region, Mix(doors::LEVEL, fine, 0.), at, f64::INFINITY);
        }
    }

    /// What is heard besides the train. Comes with every frame.
    pub(super) fn around(&mut self, around: Around) {
        if let Some(place) = &mut self.around {
            place.set(around);
            let fresh = !self.started;
            self.walls_about.set(around.tunnel, self.goal.map_or(0., |g| g.speed));
            if fresh {
                self.walls_about.jump();
            }
            self.slip.set(around.grip);
            self.warning.set(around.signal);
            self.wiper.set(around.wiper);
            self.seat.set(around.seated);
            self.levers.set(around.lever);
            self.coupler.set(around.bump);
            for (door, open) in self.ends.iter_mut().zip(around.ends) {
                door.1 = open;
            }
        }
    }

    pub(super) fn event(&mut self, name: Event, at: f64, side: f64) {
        const FOREVER: f64 = f64::INFINITY;
        if self.derailment.is_some() {
            return;
        }
        if name == Event::Buzzer {
            if self.buzzer_at != at {
                self.buzzer_at = at;
                self.buzzer_phase = 0.;
            }
            return;
        }
        if matches!(name, Event::Close | Event::Unlock | Event::Depart) {
            self.buzzer_at = f64::NEG_INFINITY;
        }
        let pan = side * 0.47;
        let scatter = self.random() * 0.027;
        match name {
            Event::Close | Event::Unlock => {
                let opening = name == Event::Unlock;
                let region = self
                    .bank
                    .door(opening, self.goal.map_or(1., |goal| goal.rate));
                // The doors were told otherwise: the warning ends.
                self.voices.iter_mut().filter(|v| v.door.is_some()).for_each(|v| v.fade(at));
                let fine = self.bank.fine;
                let level = if self.body.is_some() { doors::LEVEL } else { 0.68 };
                let voice = self.quiet();
                *voice = Sample::enable(region, Mix(level, fine, pan), at, FOREVER);
                voice.door = Some(opening);
            }
            Event::Depart => {
                if self.random() > -0.18 {
                    self.cue("release", 0.22, 1.1 + scatter, -0.28, at + 0.043, 1.6);
                } else {
                    self.cue("valve", 0.192, 0.84 + scatter, -0.24, at + 0.06, 0.94);
                }
            }
            Event::Approach => self.cue("relay", 0.16, 0.87, 0.21, at, FOREVER),
            Event::Arrival => {
                self.cue("breathe", 0.29, 0.84, -0.31, at + 0.045, FOREVER);
                self.cue("valve", 0.184, 1.02 + scatter, 0.24, at + 0.15, 0.95);
            }
            Event::Brake | Event::Miss => {
                self.cue("thump", 0.4, 0.81, -0.08, at, FOREVER);
                self.cue("valve", 0.52, 1.05, -0.19, at + 0.04, FOREVER);
            }
            // A mode change has no sound but advances the random stream.
            Event::Lock | Event::Opened | Event::Buzzer | Event::Change | Event::Derail => (),
        }
    }

    // Post-lock departure buzzer. The envelope uses simulation time, while
    // the 420 Hz reed and its harmonics run on the physical audio clock.
    fn buzzer(&mut self, [left, right]: [&mut [f32]; 2], rate: f64) {
        let age = self.time - self.buzzer_at;
        // It sounds in the cab. In the saloon there is a wall before it.
        let gain = if self.body.is_some() {
            0.085 * (0.06 + 0.94 * self.cab)
        } else {
            0.085 * (0.68 + 0.32 * self.cab - 0.26 * self.outside)
        };
        for (i, (left, right)) in left.iter_mut().zip(right).enumerate() {
            let t = age + i as f64 * rate / self.rate;
            if t >= 0.8 {
                self.buzzer_at = f64::NEG_INFINITY;
                break;
            }
            if t < 0. {
                continue;
            }
            let p = self.buzzer_phase;
            let wave = sin(p) + 0.34 * sin(3. * p) + 0.16 * sin(5. * p);
            let sound = gain
                * ramp(0., 0.012, t)
                * ramp(0., 0.016, 0.8 - t)
                * wave
                * (1. + 0.13 * sin(p / 10.));
            *left = (f64::from(*left) + sound) as f32;
            *right = (f64::from(*right) + 0.94 * sound) as f32;
            self.buzzer_phase = (p + 420. / self.rate) % 10.;
        }
    }

    fn joints(&mut self, from: f64, to: f64, rate: f64) {
        let speed = self.speed;
        if self.levitated || self.tyres || speed < 0.32 || to <= from {
            return;
        }
        for (i, axle) in self.axles.into_iter().enumerate() {
            // Vary seam strength along the right of way. Most welded seams are
            // almost silent.
            let id = ((to + axle) / 25.).floor();
            if id == ((from + axle) / 25.).floor() {
                continue;
            }
            let id = id as i32;
            let wear = f64::from(id.wrapping_mul(16807).wrapping_add(47) & 255) / 255.;
            let severity = if id % 5 == 0 { 0.95 } else { 0.1 + 0.68 * wear * wear };
            let near = match i {
                0 | 1 => 1.,
                2 | 3 => 0.76 - self.cab * 0.32,
                _ => 0.31,
            };
            let grade = severity * near * (unit(speed / 15.) / rate).sqrt();
            let pan = if i < 2 { 0.21 } else { -0.27 } + self.random() * 0.117;
            let pitch = 0.84 + speed * 0.014 + self.random() * 0.087;
            self.play(["seam1", "seam2", "seam3"][i % 3], 0.46 * grade, pitch, pan);
            self.cue(
                "thump",
                (0.19 + self.outside * 0.19) * grade,
                0.61 + pitch * 0.44,
                pan,
                self.time + 0.005,
                f64::INFINITY,
            );
            self.impact = self.impact.max(grade);
            self.ringing = self.ringing.max(grade);
        }
    }

    // Every axle meets the tip of the blades, the entry of the guard rail and
    // the gap in front of the nose of the crossing. Over the gap a wheel drops
    // off one rail and climbs the next one: two blows, a gap apart.
    fn turnouts(&mut self, from: f64, to: f64, goal: &Frame, rate: f64) {
        self.turning = 0.;
        if self.levitated || self.tyres {
            return;
        }
        let speed = self.speed;
        let last = goal.car as f64 >= (2. * goal.half / self.length + 0.5).floor() - 1.;
        for t in goal.turnouts.iter().flatten() {
            let gap = 0.027 * t.number;
            let near = t.toe.min(t.frog) - 1.;
            let far = t.toe.max(t.frog) + 12.;
            let curved = if t.turn != 0. { 1.2 } else { 1. };
            for i in 0..8 {
                // No car behind the last one and none before the first.
                if if i > 5 { goal.car == 0 } else { i > 3 && last } {
                    continue;
                }
                let axle = if i > 5 { self.ahead[i - 6] } else { self.axles[i] };
                let (a, b) = (from + axle, to + axle);
                if t.turn != 0. && i < 4 && b > near && b < far {
                    self.turning += 0.25 * t.turn;
                }
                if b <= a || speed < 0.32 {
                    continue;
                }
                let distance = match i {
                    0 | 1 => 1.,
                    2 | 3 => 0.8 - self.cab * 0.3,
                    4 | 5 => 0.34,
                    _ => 0.37 + 0.1 * self.cab,
                };
                let force = distance * curved * (unit(speed / 15.) / rate).sqrt();
                let pan = if !(2..=5).contains(&i) { 0.19 } else { -0.24 };
                let passed = |d: f64| a < d && d <= b;
                if passed(t.toe) {
                    self.strike("seam2", 0.41 * force, 1.13, 0.9, pan);
                }
                if passed(t.frog - 2.6) {
                    self.strike("seam3", 0.27 * force, 1.52, 1.12, -pan);
                }
                if passed(t.frog - gap) {
                    self.strike("seam1", 0.99 * force, 0.93, 0.74, pan);
                }
                if passed(t.frog + gap) {
                    self.strike("seam3", 0.81 * force, 1.04, 0.86, pan);
                }
            }
        }
    }
    fn strike(&mut self, key: &str, grade: f64, pitch: f64, depth: f64, pan: f64) {
        let scatter = self.random() * 0.05;
        self.play(key, 0.46 * grade, pitch + scatter, pan);
        self.play("thump", (0.23 + self.outside * 0.17) * grade, depth + scatter, pan);
        self.impact = self.impact.max(grade);
        self.ringing = self.ringing.max(grade);
    }

    /// The wheels and the air go to the first pair, what sounds in the car
    /// or on the platform to the second.
    fn recordings(&mut self, [left, right]: [&mut [f32]; 2], [near_left, near_right]: [&mut [f32]; 2], goal: &Frame) {
        let &mut Self {
            station,
            tunnel,
            outside,
            window,
            cab,
            front,
            speed,
            steer,
            sway,
            opening,
            ratio,
            time: t,
            ..
        } = self;
        let movement = ramp(0.18, 4., speed);
        let fast = ramp(5., 19., speed);
        let run = unit(speed / 20.);
        let side = goal.side;
        let lfo = sin(self.live_time * 0.29);
        let track = self.position * 0.001;
        let rough = 1. + 0.075 * sin(track * 9.86) + 0.034 * sin(track * 24.33);
        let tube = tunnel * (1. - 0.69 * station);
        let cabin = 1. - outside * 0.72 - window * 0.13;
        let pace = 0.82 + 0.19 * run;
        let platform = station
            * (0.12 + 0.37 * opening + outside * 0.58 + window * 0.14)
            * (1. - 0.32 * cab - 0.27 * front);
        let contact = if self.levitated {
            0.
        } else if self.tyres {
            0.19
        } else {
            1.
        };
        let slow =
            movement * (1. - 0.58 * fast) * (0.24 + 0.23 * run) * (1. - 0.34 * outside) * contact;
        let rail =
            movement * (0.07 + run * 0.43) * (0.81 + 0.25 * tube) * (1. - 0.44 * outside) * contact;
        let roar = tube * (0.08 + 0.29 * fast) * movement * if self.linear { 1.17 } else { 1. };
        let draft = movement
            * (0.12 + 0.88 * run)
            * (0.044 + 0.15 * window + 0.07 * tube + 0.48 * outside + 0.17 * front + 0.02 * cab);
        // The curve of a turnout is much sharper than the line's own.
        let bend = steer + 0.0034 * sway;
        let flange = if self.levitated || self.tyres {
            0.
        } else {
            unit(bend.abs() * 212.) * ramp(3., 10., speed)
        };
        // Let the descending regenerative sound lead. Only bring up sustained pad
        // friction for the low-speed portion of the stop.
        let braking = self.air * ramp(0.05, 0.83, speed) * (1.47 - 0.69 * ramp(2.3, 8.35, speed));
        let pressure = 0.83 + 0.17 * sin(0.44 * self.live_time).powi(2);
        let friction = (braking * pressure * 0.22 + flange * 0.071)
            * (0.86 + 0.33 * outside + 0.18 * window)
            * contact;
        let bend = clamp_curve(bend);
        let (bank, field) = (&self.bank, &mut self.field);
        let mut near = |voice: &mut Sample, level, pitch, pan| {
            voice.mix(bank, [&mut *near_left, &mut *near_right], t, ratio, Mix(level, pitch, pan));
        };
        let mut mix = |voice: &mut Sample, level, pitch, pan| {
            voice.mix(
                bank,
                [&mut *left, &mut *right],
                t,
                ratio,
                Mix(level, pitch, pan),
            );
        };
        near(&mut field.vent, cabin * (0.193 + 0.021 * lfo), 0.997, -0.04);
        near(&mut field.platform, platform, 0.985, side * 0.29);
        mix(&mut field.roll, slow * rough, 0.7 + run * 0.52, 0.09);
        mix(&mut field.rail, rail * rough, 0.67 + run * 0.46, -0.19);
        mix(&mut field.roar, roar * rough, pace * 0.986, 0.16);
        mix(
            &mut field.draft,
            draft * rough,
            0.8 + run * 0.37,
            side * 0.29 * window,
        );
        mix(
            &mut field.flange,
            flange * if self.linear { 0.53 } else { 0.31 },
            0.86 + 0.15 * run,
            -0.4 * bend,
        );
        mix(
            &mut field.friction,
            friction,
            0.79 + 0.16 * run + 0.017 * lfo,
            -0.34 * bend,
        );
        // Air displacement, wheels and the two ends of an opposing train follow
        // its relative position. Leave the field voice turning between encounters.
        let met = self.relative.is_finite();
        let longitudinal = if met {
            self.relative - self.since_frame * self.cross_speed * goal.rate
        } else {
            0.
        };
        let gap = if met {
            longitudinal.abs() - goal.half
        } else {
            f64::INFINITY
        };
        let incidence = longitudinal / longitudinal.hypot(12.);
        let push = (0.21 * (1. - ramp(3., 78., gap))
            + 0.71 * (1. - ramp(-4., 9., gap))
            + 0.27 * (1. - ramp(0., 9., gap.abs())))
            * ramp(0.9, 9., self.cross_speed);
        let pass = push
            * (0.59 + 0.59 * outside + 0.26 * window + 0.12 * cab)
            * (1. + 0.12 * sin(longitudinal / self.length));
        self.cross_level = smooth(self.cross_level, pass, 0.08);
        self.doppler = smooth(
            self.doppler,
            343. / (343. - self.cross_speed * incidence),
            0.035,
        );
        let cross_pan = smooth(0.66, -side * incidence * 0.43, window);
        // One in a bore of its own is not.
        mix(&mut field.pass, self.cross_level * self.walls_about.across(), self.doppler, cross_pan);
        for v in &mut self.voices {
            if v.active() {
                let wall = self.walls.contains(&v.region[0]) || v.door.is_some();
                let level = v.level
                    * if wall {
                        1. - 0.26 * cab - 0.17 * outside - 0.32 * front
                    } else {
                        1.
                    };
                let (pitch, pan) = (v.pitch, v.pan * (1. - 0.6 * window));
                if wall {
                    near(v, level, pitch, pan);
                } else {
                    mix(v, level, pitch, pan);
                }
            }
        }
    }

    fn traction(&mut self, [left, right]: [&mut [f32]; 2], dt: f64) {
        let &mut Self {
            speed,
            power,
            outside,
            cab,
            opening,
            tunnel,
            regen: regeneration,
            ..
        } = self;
        let [diameter, gear, cycles, ..] = self.stock;
        let [creep, torque] = self.creep;
        let (rim, power, regeneration) = ((speed + creep).max(0.), power * torque, regeneration * torque);
        let inv = 1. / self.rate;
        let progress = unit(speed / 22.);
        let moving = ramp(0.2, 4., speed);
        let torque = power + 0.75 * regeneration;
        let wheel_hz = rim / (PI * diameter);
        let rotor = wheel_hz * gear;
        let drift = (power - regeneration)
            * if cycles == 2. && !self.drive.synchronous {
                2.25
            } else {
                0.
            };
        // A linear-motor train has no gear mesh. For the rotating machines the
        // electrical and mechanical orders follow wheel speed independently.
        let motor_hz = if self.linear {
            rim * 6.8 + 3.7 * torque
        } else {
            (rotor * cycles + drift).max(0.)
        };
        let motor_step = motor_hz * inv;
        let mesh_step = rotor * 14. * inv;
        let bass = if self.levitated {
            0.
        } else {
            moving * (0.31 + 0.83 * progress) * (0.88 + 0.21 * tunnel)
        };
        let tread = if self.tyres {
            moving * (0.042 + 0.096 * progress)
        } else {
            0.
        };
        // The hum of 50 Hz of the web game. Here it is in the body.
        let hum = if self.body.is_some() { 0. } else { 0.0048 * (1. - 0.58 * outside) };
        let seal = 4. * opening * (1. - opening);
        // The doors have their own motors, see doors.rs.
        let own = if self.body.is_some() { 0. } else { 1. };
        let friction = if self.levitated || self.tyres {
            0.
        } else {
            ramp(0.15, 1.15, speed) * (1. - ramp(2., 6., speed)) * self.air
        };
        let door_step = (264. + 133. * seal) * inv;
        let lock_step = (1655. + 46. * speed + 23. * sin(self.live_time * 0.87)) * inv;
        let creak = 0.13
            * self.sway.abs()
            * ramp(0.8, 7., speed)
            * (1. - 0.8 * outside)
            * (0.62 + 0.38 * sin(1.15 * self.live_time));
        let airborne = progress * progress * (0.006 + outside * 0.016);
        let impact_decay = (-inv * 21.).exp();
        let ring_decay = (-inv * 58.).exp();
        let inertia = 1. - (-inv * TAU * 118.).exp();
        let lower = 1. - (-inv * TAU * 36.).exp();
        let rattle = 1. - (-inv * TAU * 1460.).exp();
        let tone_flutter = 0.32 + 0.68 * sin(self.live_time * 0.88).powi(2);
        let phase_delta = (motor_step - self.last_note) / left.len() as f64;
        let wheels = wheel_hz * inv;
        let converter = (0.95 + 0.29 * outside - 0.1 * cab - 0.3 * self.front) * self.motor_level;
        let motion = Motion {
            speed: rim,
            outside,
            linear: self.linear,
            level: if self.levitated { 0.66 } else { self.stock[6] } * converter,
        };
        self.drive.prepare(&motion, power, regeneration);
        let wrap = |phase: &mut f64, step: f64| {
            *phase += step;
            if *phase >= 1. {
                *phase -= 1.;
            }
        };
        for (left, right) in left.iter_mut().zip(right) {
            let noise = random(&mut self.seed);
            let other = random(&mut self.seed);
            self.bass += lower * (noise - self.bass);
            self.floor += inertia * (noise - self.floor);
            self.contact += rattle * (noise - self.contact);
            self.flutter += self.drive.color * (other - self.flutter);
            self.last_note += phase_delta;
            wrap(&mut self.wheel, wheels);
            wrap(&mut self.phase, self.last_note);
            wrap(&mut self.secondary, motor_step * 1.0039 + 0.41 * inv);
            wrap(&mut self.mesh, mesh_step);
            wrap(&mut self.metal, 583. * inv);
            wrap(&mut self.fan, 49.97 * inv);
            wrap(&mut self.auxiliary, door_step);
            wrap(&mut self.whistle, lock_step * (1. + self.flutter * 0.22));
            let rotor_wobble = 0.027 * sin(self.wheel) + self.flutter * 0.37;
            let p = self.phase + 0.024 * self.flutter;
            let axle = Axle {
                flutter: self.flutter,
                secondary: self.secondary,
                wheel: self.wheel,
                mesh: self.mesh,
                contact: self.contact,
            };
            let motor = self.drive.sample(&axle, p, rotor_wobble);
            let far = self.drive.far;
            let bogie = (self.floor - self.bass) * bass * (1. + 0.097 * sin(self.wheel * 2.))
                + tread * (self.contact - self.floor);
            let wheel_impact = self.impact
                * (0.83 * (self.floor - self.bass) + 0.16 * self.contact)
                + self.ringing
                    * (0.045 * sin(self.metal) + 0.024 * sin(3. * self.metal) + 0.041 * noise);
            self.impact *= impact_decay;
            self.ringing *= ring_decay;
            let fan = hum * (sin(self.fan) + 0.64 * sin(2. * self.fan) + 0.47 * sin(3. * self.fan));
            let servo = own * seal * (0.008 * sin(self.auxiliary) + 0.014 * self.contact);
            let brake_tone = 0.011
                * friction
                * tone_flutter
                * (sin(self.whistle) + 0.23 * sin(self.whistle * 2. + rotor_wobble));
            let body = creak * (self.contact - self.floor);
            let center = fan + bogie + wheel_impact + servo + brake_tone + body;
            *left = (f64::from(*left) + (center + motor + airborne * noise + 0.23 * far)) as f32;
            *right = (f64::from(*right) + (center + 0.84 * motor + airborne * other + 0.43 * far))
                as f32;
        }
        self.live_time += dt;
    }

    /// Whether it has what the web game has not.
    pub(super) fn has_body(&self) -> bool {
        self.body.is_some()
    }

    /// Mix one block of at most `BLOCK` frames.
    pub(super) fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.train(left, right);
        if self.tail != [0.; 2] {
            let fall = (-300. / self.rate).exp() as f32;
            for (left, right) in left.iter_mut().zip(right.iter_mut()) {
                *left += self.tail[0];
                *right += self.tail[1];
                self.tail = self.tail.map(|x| if x.abs() < 1e-5 { 0. } else { x * fall });
            }
        }
        let silent = !self.started || self.since_frame > 0.85 || self.goal.is_none_or(|g| g.paused);
        if let Some(place) = &mut self.around {
            place.behind([&mut *left, &mut *right]);
            let pace = self.goal.map_or(1., |g| g.rate.max(0.1));
            place.render([left, right], &self.bank, silent, [self.speed, self.cab, pace]);
        }
    }

    fn train(&mut self, left: &mut [f32], right: &mut [f32]) {
        left.fill(0.);
        right.fill(0.);
        let Some(g) = self.goal.filter(|_| self.started) else {
            return;
        };
        let dt = left.len() as f64 / self.rate;
        let paused = g.paused || self.since_frame > 0.85;
        self.since_frame += dt;
        if let Some(sound) = &mut self.derailment {
            sound.paused |= paused;
            let seed = &mut self.seed;
            sound.render(&g, &self.bank, self.ratio, || random(seed), [&mut *left, &mut *right]);
            self.last = [left, right].map(|side| side.last().copied().unwrap_or(0.));
            return;
        }
        let volume = if paused { 0. } else { 1.12 * unit(g.volume) };
        self.level = smooth(self.level, volume, 1. - (-dt * 118.).exp());
        if volume == 0. && self.level < 0.00001 {
            self.level = 0.;
        }
        if paused && self.level == 0. {
            return;
        }
        let fast = 1. - (-dt * 27.).exp();
        let slow = 1. - (-dt * 7.).exp();
        self.speed = smooth(self.speed, g.speed, fast);
        self.power = smooth(self.power, g.power, 1. - (-dt * 9.).exp());
        let regen = if g.cut_out { 0. } else { unit(g.regen * 1.7) };
        self.regen = smooth(self.regen, regen, fast);
        self.air = smooth(
            self.air,
            0.52 * g.air + 0.48 * unit(g.cylinder / 360.),
            fast,
        );
        self.motor_level = smooth(self.motor_level, if g.motor { 1.13 } else { 0.69 }, slow);
        self.opening = smooth(self.opening, g.doors, fast);
        self.tunnel = smooth(self.tunnel, f64::from(g.tunnel), slow);
        self.station = smooth(self.station, g.station, slow);
        self.steer = smooth(self.steer, g.curve, slow);
        let is = |camera| f64::from(g.camera == camera);
        let outside = matches!(g.camera, Camera::Front | Camera::Exterior);
        self.outside = smooth(self.outside, f64::from(outside), slow);
        self.front = smooth(self.front, is(Camera::Front), slow);
        self.cab = smooth(self.cab, is(Camera::Cab), slow);
        self.window = smooth(self.window, is(Camera::Window), slow);
        let rate = g.rate.max(0.1);
        let correction = self.error * fast;
        self.error -= correction;
        let next = self.position + (self.speed * dt * rate + correction).max(0.);
        self.joints(self.position, next, rate);
        self.turnouts(self.position, next, &g, rate);
        self.sway = smooth(self.sway, self.turning, 1. - (-dt * 5.).exp());
        self.position = next;
        self.creep = self.slip.advance(dt);
        self.walls_about.advance(dt);
        let (mut l, mut r) = ([0_f32; BLOCK], [0_f32; BLOCK]);
        let near = [&mut l[..left.len()], &mut r[..right.len()]];
        self.recordings([left, right], near, &g);
        self.traction([left, right], dt);
        self.slip.render([left, right], self.speed, self.stock[0], [self.outside, self.cab]);
        let ear = pump::Ear { at: g.pump_at, outside: self.outside, cab: self.cab, window: self.window };
        let seed = &mut self.seed;
        self.pump.render([left, right], g.pump, &ear, [self.rate, dt, rate], || random(seed));
        self.walls_about.render([left, right], [self.outside, self.station]);
        if let Some(body) = &mut self.body {
            let bridge = self.around.as_ref().map_or(0., Surroundings::bridge);
            let boom = self.walls_about.boom();
            body.render([left, right], self.speed, [self.outside, bridge, boom], self.rate);
        }
        for (out, x) in left.iter_mut().zip(&l).chain(right.iter_mut().zip(&r)) {
            *out += x;
        }
        let room = Room {
            tunnel: self.walls_about.share(),
            narrow: self.walls_about.narrow(),
            platform: self.station,
            outside: self.outside,
        };
        self.space.echo([left, right], &room);
        // What is in the cab or the saloon does not come back from the walls.
        self.walls_about.portal([left, right], dt);
        if self.buzzer_at != f64::NEG_INFINITY {
            self.buzzer([left, right], if paused { 0. } else { rate });
        }
        self.warning.render([left, right], self.cab);
        self.wiper.render([left, right], self.cab + 0.1 * self.front);
        self.seat.render([left, right]);
        self.levers.render([left, right], self.cab);
        self.coupler.render([left, right]);
        for (door, open) in &mut self.ends {
            door.render([left, right], *open, 0.6 * (1. - self.outside), 0.);
        }
        self.space.finish([left, right], [self.outside, self.opening], self.level);
        if !paused {
            self.time += dt * rate;
        }
    }
}

fn random(seed: &mut i32) -> f64 {
    let mut n = *seed;
    n ^= n << 13;
    n ^= (n as u32 >> 17) as i32;
    n ^= n << 5;
    *seed = n;
    f64::from(n) / 2147483648.
}
