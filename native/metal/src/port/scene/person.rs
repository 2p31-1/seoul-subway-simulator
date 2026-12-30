//! src/scene/person.ts
use super::flight::FlightKey;
use super::solids::{Shell, Solids};
use crate::geom::{Euler, Order, Quaternion, Vector3};
use crate::js;
use crate::lines::clamp;

/// What surrounds a flight or a person. Heights at east / south metres are
/// not finite without data.
pub trait Terrain {
    /// The land, or the water over it.
    fn ground(&self, x: f64, z: f64) -> f64;
    /// `Skyline.ground`: the land alone, also at the bottom of a river.
    fn bed(&self, x: f64, z: f64) -> f64 {
        self.ground(x, z)
    }
    /// The land has a hole there, for the mouth of a tunnel.
    fn open(&self, x: f64, z: f64) -> bool;
    /// False while something near a place is still being built. `d` is its
    /// distance along the track.
    fn ready(&self, d: f64, x: f64, z: f64) -> bool;
    /// Changes whenever the shells do.
    fn stamp(&self) -> u64;
    fn shells(&self, d: f64, x: f64, z: f64, each: &mut dyn FnMut(&Shell));
}

/// The keys and buttons of a flight held down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Controls {
    pub forward: bool,
    pub back: bool,
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    pub fast: bool,
    /// The switch in the middle of the touch pad.
    pub crouch: bool,
}
impl From<FlightKey> for Controls {
    fn from(key: FlightKey) -> Self {
        let mut out = Self::default();
        out.press(key);
        out
    }
}
impl Controls {
    pub fn press(&mut self, key: FlightKey) {
        *self.of(key) = true;
    }
    #[must_use]
    pub fn without(mut self, key: FlightKey) -> Self {
        *self.of(key) = false;
        self
    }
    fn of(&mut self, key: FlightKey) -> &mut bool {
        match key {
            FlightKey::Forward => &mut self.forward,
            FlightKey::Back => &mut self.back,
            FlightKey::Left => &mut self.left,
            FlightKey::Right => &mut self.right,
            FlightKey::Up => &mut self.up,
            FlightKey::Down => &mut self.down,
            FlightKey::Fast => &mut self.fast,
            FlightKey::Crouch => &mut self.crouch,
        }
    }
    /// In the order of `FlightKey`.
    pub fn list(self) -> [bool; 8] {
        [self.forward, self.back, self.left, self.right, self.up, self.down, self.fast, self.crouch]
    }
    /// What either of two sets holds.
    pub fn and(self, o: Self) -> Self {
        Self {
            forward: self.forward || o.forward,
            back: self.back || o.back,
            left: self.left || o.left,
            right: self.right || o.right,
            up: self.up || o.up,
            down: self.down || o.down,
            fast: self.fast || o.fast,
            crouch: self.crouch || o.crouch,
        }
    }
    pub fn axis(plus: bool, minus: bool) -> f64 {
        f64::from(plus) - f64::from(minus)
    }
}

const RADIUS: f64 = 0.22;
pub const HEIGHT: f64 = 1.8;
pub const EYES: f64 = 1.62;
/// Climbed without a jump: two stairs, a kerb, but no railing.
const STRIDE: f64 = 0.6;
const GRAVITY: f64 = 25.;
const WALK: f64 = 4.3;
const RUN: f64 = 5.6;
const CREEP: f64 = 1.3;
const FLY: f64 = 10.9;
const DASH: f64 = 21.6;
const LIFT: f64 = 7.5;
/// How many times the usual speed a flight can be set to: a walk, and from one
/// station to the next in some seconds.
pub const SLOWEST: f64 = WALK / FLY;
pub const FASTEST: f64 = 12.;
/// Metres in one step at most, so that no wall is jumped over.
const REACH: f64 = 0.18;
const SWAY: f64 = 0.35;
/// Two presses within this many seconds are one double press.
const TWICE: f64 = 0.32;
const AROUND: [(f64, f64); 5] = [(0., 0.), (1., 0.), (-1., 0.), (0., 1.), (0., -1.)];
/// How far a foot reaches over a gap in the floor.
const SOLE: f64 = 0.28;
/// How far a head reaches out.
const CROWN: f64 = 0.2;

/// A walker who can take off. Metres and seconds; `eye` is the camera.
#[derive(Clone, Debug)]
pub struct Person {
    pub yaw: f64,
    pub pitch: f64,
    pub flying: bool,
    /// Held by the switch in the middle of the touch pad.
    pub crouched: bool,
    pub running: bool,
    pub grounded: bool,
    pub eye: Vector3,
    pub feet: f64,
    /// Along the track, for what is built around it.
    pub along: f64,
    vx: f64,
    vy: f64,
    vz: f64,
    /// How far the eye trails behind a step.
    lag: f64,
    /// Where the keys want to go, in metres a second.
    pub wish: (f64, f64),
    /// Seconds spent walking against something.
    pub stuck: f64,
    /// A place passed lately and the seconds spent within `SWAY` of it. Between
    /// two posts a person swings from one to the other without getting on.
    mark: (f64, f64),
    around: f64,
    clock: f64,
    jumped: f64,
    strode: f64,
    /// Up, forward and crouch in the frame before.
    was: [bool; 3],
    /// How many times the usual speed a flight has.
    times: f64,
    solids: Solids,
}
impl Default for Person {
    fn default() -> Self {
        Self {
            yaw: 0.,
            pitch: 0.,
            flying: false,
            crouched: false,
            running: false,
            grounded: false,
            eye: Vector3::default(),
            feet: 0.,
            along: 0.,
            vx: 0.,
            vy: 0.,
            vz: 0.,
            lag: 0.,
            wish: (0., 0.),
            stuck: 0.,
            mark: (0., 0.),
            around: 0.,
            clock: 0.,
            jumped: -1.,
            strode: -1.,
            was: [false; 3],
            times: 1.,
            solids: Solids::default(),
        }
    }
}

impl Person {
    /// Over the ground, in metres a second.
    pub fn speed(&self) -> f64 {
        js::hypot(&[self.vx, self.vz])
    }
    pub fn height(&self, land: &impl Terrain) -> f64 {
        let y = land.ground(self.eye.x, self.eye.z);
        if y.is_finite() { js::max(0., self.feet - y) } else { 0. }
    }
    /// Stand or hang where `eye` is now.
    pub fn place(&mut self, yaw: f64, pitch: f64, flying: bool) {
        (self.yaw, self.pitch, self.flying) = (yaw, pitch, flying);
        (self.crouched, self.running, self.grounded) = (false, false, false);
        (self.vx, self.vy, self.vz, self.lag) = (0., 0., 0., 0.);
        (self.wish, self.stuck, self.around) = ((0., 0.), 0., 0.);
        (self.jumped, self.strode) = (-1., -1.);
        self.feet = self.eye.y - EYES;
    }
    /// Fly at so many times the usual speed.
    pub fn set_flight(&mut self, times: f64) {
        self.times = if times.is_finite() { clamp(times, SLOWEST, FASTEST) } else { 1. };
    }
    /// The speed over the ground in metres a second that a flight has now, or
    /// at a run.
    pub fn flight(&self, running: bool) -> f64 {
        self.times * if running { DASH } else { FLY }
    }
    fn take_off(&mut self, flying: bool) {
        self.flying = flying;
        (self.crouched, self.grounded) = (false, false);
        self.vy = 0.;
        // Clear of the floor, which would end the flight at once.
        if flying {
            self.feet += 0.05;
        }
    }
    /// Not out of the world. Falling out of it ends beside `low`.
    pub fn within(&mut self, low: f64, high: f64) {
        let y = clamp(self.feet, low, high);
        if y == self.feet {
            return;
        }
        self.eye.y += y - self.feet;
        self.feet = y;
        self.vy = 0.;
        self.take_off(true);
    }
    pub fn look(&mut self, dx: f64, dy: f64) {
        self.yaw -= dx * 0.005;
        self.pitch = clamp(self.pitch - dy * 0.004, -1.56, 1.56);
    }
    fn gather(&mut self, land: &impl Terrain, x: f64, y: f64, z: f64) {
        let stamp = land.stamp();
        if self.solids.stale(x, y, z, stamp) {
            let solids = &mut self.solids;
            solids.clear(x, y, z, stamp);
            land.shells(self.along, x, z, &mut |shell| solids.add(shell));
        }
    }
    /// The floor where a person fits at a place, at most `drop` below it.
    pub fn footing(&mut self, land: &impl Terrain, x: f64, feet: f64, z: f64, drop: f64, room: Option<f64>) -> Option<f64> {
        self.gather(land, x, feet, z);
        let floor = self.floor(land, x, z, feet + STRIDE);
        let free = floor >= feet - drop
            && self.solids.touch(x, z, floor + STRIDE, floor + HEIGHT, room.unwrap_or(RADIUS)).is_none()
            && !self.buried(land, x, z, floor);
        free.then_some(floor)
    }
    /// Whether a step to a place would be a fall.
    pub fn brink(&self, land: &impl Terrain, x: f64, feet: f64, z: f64) -> bool {
        self.floor(land, x, z, feet + STRIDE) < feet - STRIDE
    }
    // Negated on purpose: NaN returns as well.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    pub fn advance(&mut self, land: &impl Terrain, seconds: f64, held: Controls) {
        if !(seconds > 0.) {
            return;
        }
        let was = std::mem::replace(&mut self.was, [held.up, held.forward, held.crouch]);
        self.clock += seconds;
        if held.up && !was[0] {
            if self.clock - self.jumped < TWICE {
                self.take_off(!self.flying);
                self.jumped = -1.;
            } else {
                self.jumped = self.clock;
            }
        }
        if held.forward && !was[1] {
            if self.clock - self.strode < TWICE {
                self.running = true;
            }
            self.strode = self.clock;
        }
        if held.crouch && !was[2] {
            self.crouched = !self.crouched;
        }
        if !held.forward {
            self.running = false;
        }
        if held.forward && held.fast {
            self.running = true;
        }
        if !land.ready(self.along, self.eye.x, self.eye.z) {
            return;
        }
        let total = js::min(seconds, 0.2);
        let fastest = if self.flying { js::max(self.speed(), self.flight(self.running)) } else { 0. };
        let steps = (total * js::max(120., fastest / REACH)).ceil();
        let dt = total / steps;
        for _ in 0..steps as usize {
            self.step(land, dt, held);
        }
        self.eye.y = self.feet + EYES - self.lag;
    }
    fn step(&mut self, land: &impl Terrain, dt: f64, held: Controls) {
        self.gather(land, self.eye.x, self.feet, self.eye.z);
        let (forward, lateral) = (Controls::axis(held.forward, held.back), Controls::axis(held.right, held.left));
        let low = held.down || self.crouched;
        let pace = match (self.flying, self.running) {
            (true, running) => self.flight(running),
            _ if low => CREEP,
            (false, true) => RUN,
            (false, false) => WALK,
        };
        let share = pace / js::max(1., js::hypot(&[forward, lateral]));
        let (sin, cos) = (js::sin(self.yaw), js::cos(self.yaw));
        let ease = 1. - js::exp(-(if self.flying { 7. } else if self.grounded { 14. } else { 3. }) * dt);
        self.wish = (share * (lateral * cos - forward * sin), -share * (lateral * sin + forward * cos));
        let wish = self.wish;
        self.vx += (wish.0 - self.vx) * ease;
        self.vz += (wish.1 - self.vz) * ease;
        let before = self.feet;
        let from = self.eye;
        self.slide(land, self.vx * dt, self.vz * dt, low);
        let (x, z) = (self.eye.x, self.eye.z);
        let gain = (x - from.x) * wish.0 + (z - from.z) * wish.1;
        self.around = if wish == (0., 0.) || js::hypot(&[x - self.mark.0, z - self.mark.1]) > SWAY {
            self.mark = (x, z);
            0.
        } else {
            self.around + dt
        };
        let slow = gain < 0.2 * dt * (wish.0 * wish.0 + wish.1 * wish.1);
        self.stuck = if slow || self.around > 0.5 { self.stuck + dt } else { 0. };
        if self.flying {
            let lift = Controls::axis(held.up, low);
            self.vy += (lift * LIFT * clamp(self.times, 0.5, 6.) - self.vy) * (1. - js::exp(-9. * dt));
            self.rise(land, self.vy * dt);
            let floor = self.floor(land, x, z, before + STRIDE);
            if self.feet <= floor {
                self.lag += floor - self.feet;
                self.feet = floor;
                self.vy = 0.;
                if lift < 0. {
                    (self.flying, self.crouched, self.grounded) = (false, false, true);
                }
            }
        } else {
            if self.grounded && held.up {
                self.vy = (2. * GRAVITY * 1.25f64).sqrt();
                self.grounded = false;
            }
            let step = if self.grounded { STRIDE } else { 0.1 };
            let floor = self.floor(land, x, z, before + step);
            if self.grounded && floor >= before - STRIDE {
                self.lag += floor - before;
                self.feet = floor;
                self.vy = 0.;
            } else {
                self.grounded = false;
                self.vy = js::max(-55., self.vy - GRAVITY * dt);
                self.rise(land, self.vy * dt);
                if self.vy <= 0. && self.feet <= floor {
                    self.feet = floor;
                    self.vy = 0.;
                    self.grounded = true;
                }
            }
        }
        let rest = if low && !self.flying { 0.25 } else { 0. };
        self.lag = rest + (self.lag - rest) * js::exp(-13. * dt);
    }
    /// Up to the next ceiling, or down.
    fn rise(&mut self, land: &impl Terrain, mut dy: f64) {
        let (x, z, top) = (self.eye.x, self.eye.z, self.feet + HEIGHT);
        if dy > 0. {
            let mut roof = f64::INFINITY;
            for (u, v) in AROUND {
                roof = js::min(roof, self.solids.ceiling(x + u * CROWN, z + v * CROWN, top - 0.3));
            }
            let earth = land.ground(x, z);
            if top <= earth && !land.open(x, z) {
                roof = js::min(roof, earth);
            }
            let room = js::max(0., roof - top - 0.02);
            if dy > room {
                dy = room;
                self.vy = 0.;
            }
        }
        self.feet += dy;
    }
    fn floor(&self, land: &impl Terrain, x: f64, z: f64, top: f64) -> f64 {
        let mut best = f64::NEG_INFINITY;
        for (u, v) in AROUND {
            best = js::max(best, self.solids.floor(x + u * SOLE, z + v * SOLE, top));
        }
        let earth = land.ground(x, z);
        if earth <= top && earth > best && !land.open(x, z) { earth } else { best }
    }
    /// Inside the earth: below the land, with nothing built overhead or
    /// underfoot.
    fn buried(&self, land: &impl Terrain, x: f64, z: f64, feet: f64) -> bool {
        feet < land.ground(x, z) - STRIDE
            && !land.open(x, z)
            && self.solids.ceiling(x, z, feet + HEIGHT - 0.3) == f64::INFINITY
            && self.solids.floor(x, z, feet + STRIDE) < feet - STRIDE
    }
    fn slide(&mut self, land: &impl Terrain, dx: f64, dz: f64, low: bool) {
        if dx == 0. && dz == 0. {
            return;
        }
        let (x, z) = (self.eye.x, self.eye.z);
        for (u, v) in [(dx, dz), (dx, 0.), (0., dz)] {
            let to = if u != 0. || v != 0. { self.push(x + u, z + v) } else { None };
            let Some((a, b)) = to else { continue };
            // On tiptoe nobody steps over an edge.
            if low && self.grounded && self.floor(land, a, b, self.feet + STRIDE) < self.feet - STRIDE {
                continue;
            }
            if self.buried(land, a, b, self.feet) && !self.buried(land, x, z, self.feet) {
                continue;
            }
            (self.eye.x, self.eye.z) = (a, b);
            return;
        }
        // Something was built around the feet. Let them walk out of it.
        if self.push(x, z).is_none() {
            (self.eye.x, self.eye.z) = (x + dx, z + dz);
        } else {
            (self.vx, self.vz) = (0., 0.);
        }
    }
    /// The nearest free place, sliding along walls.
    fn push(&mut self, mut x: f64, mut z: f64) -> Option<(f64, f64)> {
        let lo = self.feet + if self.grounded || self.flying { STRIDE } else { 0.1 };
        let hi = self.feet + HEIGHT;
        for _ in 0..5 {
            let Some((d, u, v)) = self.solids.touch(x, z, lo, hi, RADIUS - 1e-4) else { return Some((x, z)) };
            if d < 0.001 {
                return None;
            }
            x = u + (x - u) * RADIUS / d;
            z = v + (z - v) * RADIUS / d;
        }
        if self.solids.touch(x, z, lo, hi, RADIUS - 1e-3).is_some() { None } else { Some((x, z)) }
    }
    /// The triangles in the way of a person `ahead` metres on, at the height
    /// of the body and just over the head.
    #[cfg(any(test, feature = "oracle"))]
    pub fn obstacles(&self, ahead: f64) -> Vec<[f64; 9]> {
        let (x, z) = (self.eye.x - self.yaw.sin() * ahead, self.eye.z - self.yaw.cos() * ahead);
        self.solids.touching(x, z, self.feet + STRIDE, self.feet + HEIGHT + 0.25, RADIUS)
    }
    /// Whether something stands upright in the way within a metre towards
    /// `yaw`, rather than a lid that closes down over the stairs.
    #[cfg(any(test, feature = "oracle"))]
    pub fn walled(&self, yaw: f64) -> bool {
        [0.3, 0.5, 0.7, 0.9].into_iter().any(|ahead| {
            let (x, z) = (self.eye.x - yaw.sin() * ahead, self.eye.z - yaw.cos() * ahead);
            !self.solids.touching(x, z, self.feet + STRIDE + 0.3, self.feet + 1.4, RADIUS).is_empty()
        })
    }
    /// The attitude of the eye.
    pub fn rotation(&self) -> Quaternion {
        *Quaternion::default().set_from_euler(Euler::ordered(self.pitch, self.yaw, 0., Order::YXZ))
    }
}
