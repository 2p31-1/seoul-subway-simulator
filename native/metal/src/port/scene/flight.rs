//! src/scene/flight.ts
use std::cell::Cell;
use std::rc::Rc;

use super::glide::{Glide, Surface};
use crate::course::Course;
use crate::js::{self, PI};
use crate::lines::clamp;
use crate::three::{Object3D, Order, Vector3, v3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlightMode {
    Drone,
    Free,
    Glide,
}

/// `flightKeys`: DOM key code to control.
pub fn flight_keys(code: &str) -> Option<&'static str> {
    Some(match code {
        "KeyW" => "forward",
        "KeyS" => "back",
        "KeyA" => "left",
        "KeyD" => "right",
        "KeyE" => "up",
        "KeyQ" => "down",
        "ShiftLeft" | "ShiftRight" => "fast",
        _ => return None,
    })
}

const VERTICAL: Vector3 = v3(0., 1., 0.);
const NORMAL_RADIUS: f64 = 78.;

/// Positions use the same east / south metre grid as Course.frame.
/// The free camera keeps its own track coordinate for streaming, even when
/// the train leaves the station. All speeds are per wall-clock second.
pub struct Flight {
    position: Rc<Cell<Vector3>>,
    pub glide: Glide,
    target: Vector3,
    pub distance: f64,
    pub sky: bool,
    yaw: f64,
    pitch: f64,
    height: f64,
    radius: f64,
    course: Rc<Course>,
    ground: Surface,
}

impl Flight {
    pub fn new(course: Rc<Course>, ground: Surface, roof: Option<Surface>) -> Self {
        let position = Rc::new(Cell::new(Vector3::default()));
        Self {
            glide: Glide::new(position.clone(), ground.clone(), roof),
            position,
            target: Vector3::default(),
            distance: 0.,
            sky: false,
            yaw: 0.,
            pitch: 0.,
            height: 54.,
            radius: NORMAL_RADIUS,
            course,
            ground,
        }
    }
    pub fn position(&self) -> Vector3 {
        self.position.get()
    }
    fn mall(&self, d: f64) -> bool {
        let st = self.course.nearest(d);
        st.stop.name == "용산" && (st.d - d).abs() < 215.
    }
    pub fn reset(&mut self, mode: FlightMode, d: f64, from: Option<&Object3D>) {
        let course = self.course.clone();
        self.distance = d;
        if mode == FlightMode::Glide {
            let p = course.frame(d);
            if let Some(from) = from {
                self.position.set(from.position.get());
                let look = from.get_world_direction();
                self.target = look;
                self.glide.reset(p.y, js::atan2(-look.x, -look.z), Some(js::asin(clamp(look.y, -1., 1.))));
            } else {
                let y = (self.ground)(p.x, p.z);
                self.position.set(v3(p.x, js::max(p.y, if y.is_finite() { y } else { 0. }) + 115., p.z));
                self.glide.reset(p.y, p.yaw, None);
            }
        } else if mode == FlightMode::Drone {
            if self.mall(d) {
                // Start south of the I'Park Mall deck, looking past the apron.
                self.radius = 274.;
                self.height = 102.;
                self.yaw = if course.dir == 1. { 2.93 } else { -0.21 };
            } else {
                self.radius = NORMAL_RADIUS;
                self.height = 54.;
                self.yaw = 0.86;
            }
        } else if let Some(from) = from {
            self.position.set(from.position.get());
            let v = from.get_world_direction();
            self.target = v;
            self.yaw = js::atan2(-v.x, -v.z);
            self.pitch = js::asin(clamp(v.y, -1., 1.));
        } else if self.mall(d) {
            self.distance = d + course.dir * 245.;
            let p = course.frame(self.distance);
            self.position.set(v3(p.x, p.y + 31., p.z));
            self.yaw = p.yaw + if course.dir == 1. { PI } else { 0. };
            self.pitch = -0.26;
        } else {
            self.distance = d + course.half_train + 1.;
            let p = course.frame(self.distance);
            let tunnel = course.tunnel(self.distance);
            let side = if tunnel { 0. } else { 12. };
            self.position.set(v3(p.x - p.dz * side, p.y + if tunnel { 2.55 } else { 13. }, p.z + p.dx * side));
            self.yaw = if tunnel { p.yaw } else { p.yaw + PI - 0.62 };
            self.pitch = if tunnel { 0. } else { -0.44 };
        }
        self.update(mode, d);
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
    pub fn zoom(&mut self, delta: f64) {
        self.radius = clamp(self.radius * js::exp(delta * 0.0016), 5., 350.);
    }
    pub fn r#move(&mut self, mode: FlightMode, dt: f64, held: &dyn Fn(&str) -> bool) {
        if mode == FlightMode::Glide {
            return self.glide.r#move(dt, held);
        }
        let axis = |a: &str, b: &str| f64::from(held(a)) - f64::from(held(b));
        let (forward, lateral, lift) = (axis("forward", "back"), axis("right", "left"), axis("up", "down"));
        let seconds = clamp(dt, 0., 0.2) * if held("fast") { 3. } else { 1. };
        if mode == FlightMode::Drone {
            self.height = clamp(self.height + lift * seconds * 26., 3., 320.);
            self.radius = clamp(self.radius - forward * seconds * 36., 5., 350.);
            self.yaw -= lateral * seconds * 1.1;
        } else {
            let step = seconds * 14. / js::max(1., js::hypot(&[forward, lateral, lift]));
            let mut p = self.position.get();
            p.x += step * (lateral * js::cos(self.yaw) - forward * js::sin(self.yaw));
            p.z -= step * (lateral * js::sin(self.yaw) + forward * js::cos(self.yaw));
            p.y += step * lift;
            self.position.set(p);
        }
    }
    pub fn update(&mut self, mode: FlightMode, d: f64) {
        let c = self.course.clone();
        let mut v = self.position.get();
        if mode == FlightMode::Drone {
            let nose = d + c.half_train;
            if c.tunnel(nose) {
                // An underground line may have no surface map at all. Use a
                // forward tether below the contact wire and within the track bore.
                self.distance = nose + clamp(self.radius * 0.1, 3.5, 18.);
                let eye = c.place(self.distance, js::sin(self.yaw) * 1.12, clamp(self.height * 0.063, 1., 3.65));
                let front = c.frame(nose - 1.);
                self.target.set(front.x, front.y + 1.9, front.z);
                self.position.set(v3(eye.x, eye.y, eye.z));
                self.sky = false;
                return;
            }
            self.distance = d;
            let p = c.frame(d);
            let centre = (self.ground)(p.x, p.z);
            self.target.set(p.x, if centre.is_finite() { js::max(p.y + 2., centre) } else { p.y + 2. }, p.z);
            v.set(
                p.x + js::sin(p.yaw + self.yaw) * self.radius,
                self.target.y + self.height,
                p.z + js::cos(p.yaw + self.yaw) * self.radius,
            );
            let terrain = (self.ground)(v.x, v.z);
            if terrain.is_finite() {
                v.y = js::max(v.y, terrain + 2.);
            }
            self.position.set(v);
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
                self.glide.update(track.y);
                return;
            }
            let sampled = (self.ground)(v.x, v.z);
            let earth = if sampled.is_finite() { sampled } else { track.y };
            self.sky = sampled.is_finite() && (!c.tunnel(self.distance) || v.y > js::max(track.y + 6., earth - 0.3));
            let floor = if self.sky { earth + 0.6 } else { track.y + 0.3 };
            v.y = clamp(v.y, floor, if sampled.is_finite() { js::max(earth, track.y) + 460. } else { track.y + 4.2 });
            self.position.set(v);
        }
    }
    pub fn place(&self, camera: &Object3D, mode: FlightMode) {
        camera.position.set(self.position.get());
        camera.up.set(VERTICAL);
        match mode {
            FlightMode::Glide => self.glide.place(camera),
            FlightMode::Drone => camera.look_at(self.target),
            FlightMode::Free => camera.set_rotation_order(self.pitch, self.yaw, 0., Order::YXZ),
        }
    }
}
