//! src/scene/flight.ts
use super::glide::{Controls, Glide, Terrain};
use super::world::view::{direction, look_at};
use crate::course::Course;
use crate::js::{self, PI};
use crate::lines::clamp;
use crate::geom::{Euler, Order, Quaternion, Vector3, v3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlightMode {
    Drone,
    Free,
    Glide,
}

/// `flightKeys`: the control of a DOM key code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlightKey {
    Forward,
    Back,
    Left,
    Right,
    Up,
    Down,
    Fast,
}
pub fn flight_key(code: &str) -> Option<FlightKey> {
    Some(match code {
        "KeyW" => FlightKey::Forward,
        "KeyS" => FlightKey::Back,
        "KeyA" => FlightKey::Left,
        "KeyD" => FlightKey::Right,
        "KeyE" => FlightKey::Up,
        "KeyQ" => FlightKey::Down,
        "ShiftLeft" | "ShiftRight" => FlightKey::Fast,
        _ => return None,
    })
}

const NORMAL_RADIUS: f64 = 78.;

/// Positions use the same east / south metre grid as Course.frame.
/// The free camera keeps its own track coordinate for streaming, even when
/// the train leaves the station. All speeds are per wall-clock second.
#[derive(Clone, Debug)]
pub struct Flight {
    pub position: Vector3,
    pub glide: Glide,
    target: Vector3,
    pub distance: f64,
    pub sky: bool,
    yaw: f64,
    pitch: f64,
    height: f64,
    radius: f64,
    /// `stand` has put the eye where the land would not let it be.
    fixed: bool,
}

/// Where a capture puts the eye. Angles are radians, to the right and up.
#[derive(Clone, Copy, Debug)]
pub enum Stand {
    /// Around the train, with the usual radius and height where none is given.
    Orbit { radius: Option<f64>, height: Option<f64> },
    /// Looking from a point of the world at another.
    World { eye: Vector3, target: Vector3 },
    /// From the nose of the train: along the track, to the right and up.
    Track { along: f64, right: f64, up: f64 },
}

impl Default for Flight {
    fn default() -> Self {
        Self {
            position: Vector3::default(),
            glide: Glide::default(),
            target: Vector3::default(),
            distance: 0.,
            sky: false,
            yaw: 0.,
            pitch: 0.,
            height: 54.,
            radius: NORMAL_RADIUS,
            fixed: false,
        }
    }
}

impl Flight {
    /// Yaw, pitch, radius and height, for comparisons.
    pub(crate) fn aim(&self) -> [f64; 4] {
        [self.yaw, self.pitch, self.radius, self.height]
    }
    fn mall(course: &Course, d: f64) -> bool {
        let st = course.nearest(d);
        st.stop.name == "용산" && (st.d - d).abs() < 215.
    }
    /// `from` is the eye to continue from, as position and rotation.
    pub fn reset(&mut self, course: &Course, land: &impl Terrain, mode: FlightMode, d: f64, from: Option<(Vector3, Quaternion)>) {
        self.fixed = false;
        self.distance = d;
        if mode == FlightMode::Glide {
            let p = course.frame(d);
            if let Some((eye, rotation)) = from {
                self.position = eye;
                let look = direction(rotation);
                self.glide.reset(land, &mut self.position, p.y, js::atan2(-look.x, -look.z), Some(js::asin(clamp(look.y, -1., 1.))));
            } else {
                let y = land.ground(p.x, p.z);
                self.position = v3(p.x, js::max(p.y, if y.is_finite() { y } else { 0. }) + 115., p.z);
                self.glide.reset(land, &mut self.position, p.y, p.yaw, None);
            }
        } else if mode == FlightMode::Drone {
            if Self::mall(course, d) {
                // Start south of the I'Park Mall deck, looking past the apron.
                self.radius = 274.;
                self.height = 102.;
                self.yaw = if course.dir == 1. { 2.93 } else { -0.21 };
            } else {
                self.radius = NORMAL_RADIUS;
                self.height = 54.;
                self.yaw = 0.86;
            }
        } else if let Some((eye, rotation)) = from {
            self.position = eye;
            let v = direction(rotation);
            self.yaw = js::atan2(-v.x, -v.z);
            self.pitch = js::asin(clamp(v.y, -1., 1.));
        } else if Self::mall(course, d) {
            self.distance = d + course.dir * 245.;
            let p = course.frame(self.distance);
            self.position = v3(p.x, p.y + 31., p.z);
            self.yaw = p.yaw + if course.dir == 1. { PI } else { 0. };
            self.pitch = -0.26;
        } else {
            self.distance = d + course.half_train + 1.;
            let p = course.frame(self.distance);
            let tunnel = course.tunnel(self.distance);
            let side = if tunnel { 0. } else { 12. };
            self.position = v3(p.x - p.dz * side, p.y + if tunnel { 2.55 } else { 13. }, p.z + p.dx * side);
            self.yaw = if tunnel { p.yaw } else { p.yaw + PI - 0.62 };
            self.pitch = if tunnel { 0. } else { -0.44 };
        }
        self.update(course, land, mode, d);
    }
    pub fn look(&mut self, mode: FlightMode, dx: f64, dy: f64) {
        if mode == FlightMode::Glide {
            return self.glide.look(dx, dy);
        }
        self.yaw -= dx * 0.005;
        if mode == FlightMode::Drone {
            self.height = clamp(self.height + dy * 0.32, 3., 320.);
        } else {
            self.pitch = clamp(self.pitch - dy * 0.004, -1.56, 1.56);
        }
    }
    /// `arrange` of js/host/index.js, after `reset`. `d` is the position of
    /// the train.
    pub fn stand(&mut self, c: &Course, land: &impl Terrain, mode: FlightMode, d: f64, stand: Option<Stand>, turn: f64, tilt: f64) {
        match stand {
            Some(Stand::Orbit { radius, height }) if mode == FlightMode::Drone => {
                self.radius = radius.unwrap_or(self.radius);
                self.height = height.unwrap_or(self.height);
            }
            Some(Stand::World { eye, target }) if mode == FlightMode::Free => {
                let flat = js::hypot(&[target.x - eye.x, target.z - eye.z]);
                let mut best = f64::INFINITY;
                let mut at = 0.;
                while at <= c.length {
                    let q = c.frame(at);
                    let r = js::hypot(&[q.x - eye.x, q.z - eye.z]);
                    if r < best {
                        best = r;
                        self.distance = at;
                    }
                    at += 8.;
                }
                self.position = eye;
                self.yaw = js::atan2(eye.x - target.x, eye.z - target.z);
                self.pitch = js::atan2(target.y - eye.y, flat);
                // Sets `sky`. A fixed view may stand below ground.
                self.update(c, land, mode, d);
                self.position = eye;
                self.fixed = true;
            }
            Some(Stand::Track { along, right, up }) if mode == FlightMode::Free => {
                self.distance = d + along;
                let at = c.place(self.distance, right, up);
                self.position = v3(at.x, at.y, at.z);
                self.yaw = c.frame(self.distance).yaw;
                self.pitch = 0.;
            }
            _ => {}
        }
        match mode {
            FlightMode::Drone => self.yaw -= turn,
            FlightMode::Free => {
                self.yaw -= turn;
                self.pitch += tilt;
            }
            FlightMode::Glide => self.glide.turn(-turn, tilt),
        }
    }
    pub fn zoom(&mut self, delta: f64) {
        self.radius = clamp(self.radius * js::exp(delta * 0.0016), 5., 350.);
    }
    pub fn advance(&mut self, land: &impl Terrain, mode: FlightMode, dt: f64, held: Controls) {
        if mode == FlightMode::Glide {
            return self.glide.advance(land, &mut self.position, dt, held);
        }
        let Controls { forward, lateral, lift, fast } = held;
        let seconds = clamp(dt, 0., 0.2) * if fast { 3. } else { 1. };
        if mode == FlightMode::Drone {
            self.height = clamp(self.height + lift * seconds * 26., 3., 320.);
            self.radius = clamp(self.radius - forward * seconds * 36., 5., 350.);
            self.yaw -= lateral * seconds * 1.1;
        } else {
            let step = seconds * 14. / js::max(1., js::hypot(&[forward, lateral, lift]));
            let p = &mut self.position;
            p.x += step * (lateral * js::cos(self.yaw) - forward * js::sin(self.yaw));
            p.z -= step * (lateral * js::sin(self.yaw) + forward * js::cos(self.yaw));
            p.y += step * lift;
        }
    }
    pub fn update(&mut self, c: &Course, land: &impl Terrain, mode: FlightMode, d: f64) {
        if self.fixed {
            return;
        }
        let mut v = self.position;
        if mode == FlightMode::Drone {
            let nose = d + c.half_train;
            if c.tunnel(nose) {
                // An underground line may have no surface map at all. Use a
                // forward tether below the contact wire and within the track bore.
                self.distance = nose + clamp(self.radius * 0.1, 3.5, 18.);
                let eye = c.place(self.distance, js::sin(self.yaw) * 1.12, clamp(self.height * 0.063, 1., 3.65));
                let front = c.frame(nose - 1.);
                self.target.set(front.x, front.y + 1.9, front.z);
                self.position = v3(eye.x, eye.y, eye.z);
                self.sky = false;
                return;
            }
            self.distance = d;
            let p = c.frame(d);
            let centre = land.ground(p.x, p.z);
            self.target.set(p.x, if centre.is_finite() { js::max(p.y + 2., centre) } else { p.y + 2. }, p.z);
            v.set(
                p.x + js::sin(p.yaw + self.yaw) * self.radius,
                self.target.y + self.height,
                p.z + js::cos(p.yaw + self.yaw) * self.radius,
            );
            let terrain = land.ground(v.x, v.z);
            if terrain.is_finite() {
                v.y = js::max(v.y, terrain + 2.);
            }
            self.position = v;
            self.sky = true;
        } else {
            // Project onto the local tangent rather than jumping to a later
            // crossing of the same route on the other side of a loop.
            let p = c.frame(self.distance);
            let step = (v.x - p.x) * p.dx + (v.z - p.z) * p.dz;
            self.distance = clamp(self.distance + clamp(step, -40., 40.), -180., c.length + 180.);
            let track = c.frame(self.distance);
            if mode == FlightMode::Glide {
                self.sky = true;
                self.glide.update(land, &mut self.position, track.y);
                return;
            }
            let sampled = land.ground(v.x, v.z);
            let earth = if sampled.is_finite() { sampled } else { track.y };
            self.sky = sampled.is_finite() && (!c.tunnel(self.distance) || v.y > js::max(track.y + 6., earth - 0.3));
            let floor = if self.sky { earth + 0.6 } else { track.y + 0.3 };
            v.y = clamp(v.y, floor, if sampled.is_finite() { js::max(earth, track.y) + 460. } else { track.y + 4.2 });
            self.position = v;
        }
    }
    /// The attitude of the eye, which is at `position`.
    pub fn rotation(&self, mode: FlightMode) -> Quaternion {
        match mode {
            FlightMode::Glide => self.glide.rotation(),
            FlightMode::Drone => look_at(self.position, self.target),
            FlightMode::Free => *Quaternion::default().set_from_euler(Euler::ordered(self.pitch, self.yaw, 0., Order::YXZ)),
        }
    }
}
