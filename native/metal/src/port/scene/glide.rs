//! src/scene/glide.ts
use crate::js;
use crate::lines::clamp;
use crate::geom::{Euler, Order, Quaternion, Vector3};

/// Heights at east / south metres. The result is not finite without data.
pub trait Terrain {
    /// What a flight stays above: the land, or the water over it.
    fn ground(&self, x: f64, z: f64) -> f64;
    /// `Skyline.ground`: the land alone, also at the bottom of a river.
    fn bed(&self, x: f64, z: f64) -> f64;
    fn roof(&self, x: f64, z: f64) -> f64;
}

/// The flight keys held down, as signed axes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Controls {
    /// W +1, S -1
    pub forward: f64,
    /// D +1, A -1
    pub lateral: f64,
    /// E +1, Q -1
    pub lift: f64,
    pub fast: bool,
}

const GRAVITY: f64 = 9.81;
const CLEARANCE: f64 = 9.;
const CRUISE: f64 = 26.;
const TRIM: f64 = -0.11;

/// Point-mass glider in metres and seconds. The eye can turn ahead of the
/// velocity vector. Pitch control asks for lift, limited by airspeed.
#[derive(Clone, Debug)]
pub struct Glide {
    pub speed: f64,
    pub height: f64,
    pub boost: f64,
    pub boosting: bool,
    depleted: bool,
    cooldown: f64,
    heading: f64,
    path: f64,
    bank: f64,
    yaw: f64,
    pitch: f64,
    fallback: f64,
}

impl Default for Glide {
    fn default() -> Self {
        Self {
            speed: CRUISE,
            height: 0.,
            boost: 1.,
            boosting: false,
            depleted: false,
            cooldown: 0.,
            heading: 0.,
            path: TRIM,
            bank: 0.,
            yaw: 0.,
            pitch: TRIM,
            fallback: 0.,
        }
    }
}

impl Glide {
    fn terrain(&self, land: &impl Terrain, x: f64, z: f64) -> f64 {
        let y = land.ground(x, z);
        if y.is_finite() { y } else { self.fallback }
    }
    /// The pitch defaults to a trimmed glide.
    pub fn reset(&mut self, land: &impl Terrain, p: &mut Vector3, track_y: f64, yaw: f64, pitch: Option<f64>) {
        self.yaw = yaw;
        self.heading = yaw;
        self.pitch = clamp(pitch.unwrap_or(TRIM), -1.18, 0.86);
        self.path = self.pitch;
        self.cooldown = 0.;
        self.bank = 0.;
        self.speed = CRUISE;
        self.boost = 1.;
        self.boosting = false;
        self.depleted = false;
        self.update(land, p, track_y);
    }
    pub fn look(&mut self, dx: f64, dy: f64) {
        self.yaw -= dx * 0.005;
        self.pitch = clamp(self.pitch - dy * 0.004, -1.18, 0.86);
    }
    /// Turn the craft itself, as a capture does.
    pub(super) fn turn(&mut self, left: f64, up: f64) {
        self.yaw += left;
        self.heading = self.yaw;
        self.pitch += up;
        self.path = self.pitch;
    }
    pub fn update(&mut self, land: &impl Terrain, p: &mut Vector3, track_y: f64) {
        self.fallback = js::max(0., track_y);
        let roof = land.roof(p.x, p.z);
        self.check_terrain(land, p, if roof.is_finite() { roof + 4. } else { f64::NEG_INFINITY });
    }
    fn check_terrain(&mut self, land: &impl Terrain, p: &mut Vector3, roof_floor: f64) {
        let y = self.terrain(land, p.x, p.z);
        let floor = js::max(y + CLEARANCE, roof_floor);
        // A missing tile or an abrupt seam must never put the eye underground.
        if p.y <= floor {
            p.y = floor;
            self.path = js::max(0., self.path);
        }
        self.height = p.y - y;
    }
    // Probe roofs outside the physics loop. Two lookaheads plus the final eye
    // check in update() keep building lookups independent of substep count.
    fn climb_over_roofs(&self, land: &impl Terrain, p: Vector3) -> f64 {
        let v = self.speed * js::cos(self.path);
        let (dx, dz) = (-js::sin(self.heading) * v, -js::cos(self.heading) * v);
        let mut climb = f64::NEG_INFINITY;
        for t in [0.55, 1.5] {
            let roof = land.roof(p.x + dx * t, p.z + dz * t);
            if roof.is_finite() {
                climb = js::max(climb, (roof + 6. - p.y) / t);
            }
        }
        climb
    }
    fn thrust(&mut self, dt: f64, held: bool) -> f64 {
        self.boosting = held && !self.depleted;
        if self.boosting {
            self.boost = js::max(0., self.boost - dt / 1.2);
            self.depleted = self.boost <= 0.;
            self.cooldown = 0.65;
        } else {
            self.cooldown -= dt;
            if self.cooldown <= 0. {
                self.boost = js::min(1., self.boost + dt / 3.);
            }
            if self.boost >= 1. {
                self.depleted = false;
            }
        }
        if self.boosting { 30. } else { 0. }
    }
    // Negated on purpose: NaN returns as well.
    #[allow(clippy::neg_cmp_op_on_partial_ord)]
    pub fn advance(&mut self, land: &impl Terrain, p: &mut Vector3, seconds: f64, held: Controls) {
        if !(seconds > 0.) {
            return;
        }
        let (throttle, turn, lift) = (held.forward, -held.lateral, held.lift);
        let avoid = self.climb_over_roofs(land, *p);
        let duration = js::min(seconds, 0.25);
        let steps = (duration * 120.).ceil();
        let dt = duration / steps;
        for _ in 0..steps as usize {
            let v = self.speed;
            let error = self.yaw - self.heading;
            let delta = js::atan2(js::sin(error), js::cos(error));
            let roll = clamp(turn + delta * 1.6, -1.04, 1.04);
            self.bank += (roll - self.bank) * (1. - js::exp(-5. * dt));
            let rudder = turn * 0.92 * dt;
            self.yaw += rudder;
            self.heading += clamp(delta * 2.8 + js::tan(self.bank) * GRAVITY / v, -1.75, 1.75) * dt;

            let (dx, dz) = (-js::sin(self.heading), -js::cos(self.heading));
            // Draw out of a dive early, looking up to a second ahead on rising ground.
            let ahead = v * js::cos(self.path);
            let ridge = self.terrain(land, p.x + ahead * dx, p.z + ahead * dz);
            let floor_angle = js::atan2(ridge + CLEARANCE + 3. - p.y, js::max(1., ahead));
            let request = clamp(js::max(js::max(self.pitch + lift * 0.72, floor_angle), js::atan2(avoid, v)), -1.2, 0.92);
            // Lift is in multiples of g. Banking tilts lift away from vertical.
            let pressure = js::pow(v / CRUISE, 2.);
            let wanted = js::cos(self.path) + (request - self.path) * v * 1.85 / GRAVITY;
            let load = clamp(wanted, -0.65 * pressure, 2.6 * pressure);
            let normal = GRAVITY * (load * js::cos(self.bank) - js::cos(self.path));
            self.path = clamp(self.path + normal * dt / v, -1.28, 1.05);
            let drag = 0.14 + 0.73 * pressure + 0.21 * load * load / pressure;
            let drive = throttle * (if throttle > 0. { 5. } else { 9. }) + self.thrust(dt, held.fast);
            self.speed = clamp(v + (drive - drag - GRAVITY * js::sin(self.path)) * dt, 8., 84.);
            let travel = (v + self.speed) * dt * 0.5;
            let horizontal = travel * js::cos(self.path);
            p.x += dx * horizontal;
            p.z += dz * horizontal;
            p.y += js::max(travel * js::sin(self.path), avoid * dt);
            self.check_terrain(land, p, f64::NEG_INFINITY);
        }
    }
    /// The attitude of the eye.
    pub fn rotation(&self) -> Quaternion {
        *Quaternion::default().set_from_euler(Euler::ordered(
            self.pitch + 0.32 * (self.path - self.pitch),
            self.yaw,
            self.bank * 0.62,
            Order::YXZ,
        ))
    }
}
