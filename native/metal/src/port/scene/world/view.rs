//! The camera half of `RailWorld`: controls, coach poses and the eye.
use crate::course::Course;
use crate::js::{self, PI};
use crate::lines::{clamp, mix, smoothstep};
use crate::scene::buffer_stop::buffer_site;
use crate::scene::derailment::{Pose, Wreck};
use crate::scene::exterior::exterior;
use crate::scene::flight::{Flight, FlightMode};
use crate::scene::person::{Controls, Terrain};
use super::cabin::Cabin;
use super::stroll::{BERTH, Plan, UPRIGHT};
use crate::scene::wreck_view::WreckEye;
use crate::geom::{DEG2RAD, Euler, Matrix4, Order, Quaternion, Vector2, Vector3, v3};

const UP: Vector3 = v3(0., 1., 0.);

/// `CameraType`
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Passenger,
    Cab,
    Window,
    Exterior,
    Front,
    Drone,
    Free,
    Glide,
    /// Beside the line, above it, and with the emergency services: only
    /// after a derailment.
    Side,
    Top,
    Scene,
}
impl Mode {
    /// `airborneView`
    pub fn flight(self) -> Option<FlightMode> {
        match self {
            Self::Drone => Some(FlightMode::Drone),
            Self::Free => Some(FlightMode::Free),
            Self::Glide => Some(FlightMode::Glide),
            _ => None,
        }
    }
    /// Inside the saloon.
    pub fn riding(self) -> bool {
        matches!(self, Self::Passenger | Self::Window)
    }
    /// `viewSettings`: degrees.
    fn fov(self) -> f64 {
        match self {
            Self::Passenger => 65.,
            Self::Cab => 68.,
            Self::Window => 61.,
            Self::Exterior => 53.,
            Self::Front => 67.,
            Self::Drone => 57.,
            Self::Free => 66.,
            Self::Glide => 66.,
            Self::Side => 58.,
            Self::Top => 60.,
            Self::Scene => 52.,
        }
    }
    /// Outside, but not in flight.
    pub fn outside(self) -> bool {
        matches!(self, Self::Exterior | Self::Side | Self::Top | Self::Scene)
    }
}

/// The measurements of the formation the eye depends on.
#[derive(Clone, Debug)]
pub struct Body {
    pub cars: usize,
    pub length: f64,
    pub width: f64,
    pub height: f64,
    pub floor: f64,
    /// Lead-car eye positions, looking in the direction of travel.
    pub cab: Vector3,
    pub passenger: Vector3,
    /// Centre of the rearmost door people use of a leading car, and of the last one, which
    /// runs turned round.
    pub last_doors: [f64; 2],
    /// How far the cab eye may move forwards and back.
    pub reach: [f64; 2],
}

impl Body {
    fn last_door(&self, car: usize) -> f64 {
        self.last_doors[usize::from(car > 0 && car + 1 == self.cars)]
    }
    /// Where a passenger stands in a car, beside its rearmost door.
    pub fn standing(&self, car: usize) -> Vector3 {
        let Vector3 { x, y, z } = self.passenger;
        v3(x, y, z + (self.last_door(car) - self.last_doors[0]))
    }
}

/// The moment of the run that is shown.
#[derive(Clone, Copy, Debug, Default)]
pub struct Motion {
    pub position: f64,
    pub speed: f64,
    pub accel: f64,
    pub elapsed: f64,
    pub stopped: bool,
    pub progress: f64,
    /// Indices into `Course::stations`.
    pub current: usize,
    pub target: usize,
    /// Seconds since the train left the rails.
    pub incident: Option<f64>,
}

/// The attitude of an eye at `eye` facing `target`, without roll.
pub fn look_at(eye: Vector3, target: Vector3) -> Quaternion {
    *Quaternion::default().set_from_rotation_matrix(*Matrix4::default().look_at(eye, target, UP))
}
/// The direction an eye faces.
pub fn direction(rotation: Quaternion) -> Vector3 {
    let e = Matrix4::default().make_rotation_from_quaternion(rotation).elements;
    *v3(e[8], e[9], e[10]).normalize().negate()
}
fn spin(q: &mut Quaternion, axis: Vector3, angle: f64) {
    q.multiply(*Quaternion::default().set_from_axis_angle(axis, angle));
}
fn euler(x: f64, y: f64, z: f64) -> Quaternion {
    *Quaternion::default().set_from_euler(Euler::ordered(x, y, z, Order::YXZ))
}

/// The lens, in world coordinates. Angles of view are vertical degrees.
#[derive(Clone, Copy, Debug)]
pub struct Eye {
    pub position: Vector3,
    pub rotation: Quaternion,
    pub fov: f64,
    pub aspect: f64,
    pub near: f64,
    pub far: f64,
}
impl Eye {
    pub fn direction(&self) -> Vector3 {
        direction(self.rotation)
    }
    pub fn projection(&self) -> Matrix4 {
        let top = self.near * js::tan(DEG2RAD * 0.5 * self.fov);
        let height = 2. * top;
        let width = self.aspect * height;
        let left = -0.5 * width;
        *Matrix4::default().make_perspective(left, left + width, top, top - height, self.near, self.far)
    }
}

/// How somebody has left the view of the cab, to find it again.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Post {
    /// Where on the floor one stands, as x and z in the space of the car.
    /// None on the seat.
    pub at: Option<[f64; 2]>,
    /// How far the seat is moved back.
    pub shift: f64,
    /// The head, to the left and up in radians.
    pub turn: [f64; 2],
    /// Degrees added to the angle of view.
    pub zoom: f64,
}
/// Seconds of the way between the seat and the floor.
const EASE: f64 = 0.2;
/// How far the picture still is from where the eye goes.
#[derive(Clone, Copy, Debug, Default)]
struct Ease {
    left: f64,
    point: Vector3,
    turn: Vector2,
    fov: f64,
}
impl Ease {
    fn share(&self) -> f64 {
        smoothstep(0., 1., self.left / EASE)
    }
}

/// What the viewer has chosen, and what follows from it each frame.
#[derive(Clone, Debug)]
pub struct View {
    pub mode: Mode,
    pub eye: Eye,
    pub flight: Flight,
    /// The coach walked to; see `listener_car`.
    pub car: usize,
    pub sitting: bool,
    /// Distance along the track of the eye.
    pub eye_distance: f64,
    /// One per coach, and the soft shadow beneath it.
    pub coaches: Vec<Pose>,
    pub contacts: Vec<Pose>,
    /// How the train leaves the rails, and where that is seen from.
    pub wreck: Option<std::sync::Arc<Wreck>>,
    pub outlook: Option<WreckEye>,
    aim_side: f64,
    /// Turn and tilt by dragging.
    turn: Vector2,
    /// Which way `turn` turns the eye: 1 to the left, -1 to the right, as
    /// the cameras that go round the train or the wreck do.
    way: f64,
    desk: bool,
    fov: f64,
    offset: f64,
    seat: f64,
    /// Where the passenger has walked to, in the space of the car.
    spot: Option<[f64; 2]>,
    /// The cushion chosen, if not the usual one.
    cushion: Option<[f64; 2]>,
    /// Where one stands in the cab. None on the seat.
    upright: Option<[f64; 2]>,
    /// The view of the cab while another is shown.
    post: Post,
    ease: Ease,
}

/// The camera of a picture, see [`View::shot`].
pub type Shot = (Mode, [bool; 3]);

impl View {
    pub fn new(course: &Course, mode: Mode, aspect: f64) -> Self {
        let korean = course.line.code.starts_with('K');
        Self {
            mode,
            eye: Eye {
                position: Vector3::default(),
                rotation: Quaternion::default(),
                fov: 65.,
                aspect,
                near: 0.035,
                far: if korean { 13000. } else { 2410. },
            },
            flight: Flight::default(),
            car: 0,
            sitting: false,
            eye_distance: 0.,
            coaches: Vec::new(),
            contacts: Vec::new(),
            wreck: None,
            outlook: None,
            aim_side: 1.,
            turn: Vector2::default(),
            way: 1.,
            desk: false,
            fov: 0.,
            offset: 0.,
            seat: 0.,
            spot: None,
            cushion: None,
            upright: None,
            post: Post::default(),
            ease: Ease::default(),
        }
    }
    pub fn flying(&self) -> bool {
        self.mode.flight().is_some()
    }
    /// Stays the same as long as the eye goes on without a jump, however near
    /// the next place is. Taking off and landing on foot is one way, and so is
    /// walking to the next car.
    pub fn shot(&self) -> Shot {
        let mode = if self.mode == Mode::Glide { Mode::Free } else { self.mode };
        (mode, [self.sitting, self.desk, self.outlook.is_some()])
    }
    /// `listenerCar`: the coach whose interior is shown and heard.
    pub fn listener_car(&self) -> usize {
        if self.mode.riding() { self.car } else { 0 }
    }
    /// The car around the eye, if it is in one.
    pub fn cabin(&self, body: &Body) -> Option<Cabin> {
        let aboard = (self.mode.riding() || self.mode == Mode::Cab) && self.outlook.is_none();
        let car = self.coaches.get(self.listener_car()).filter(|_| aboard)?;
        Some(Cabin::new(car.matrix(), body))
    }
    /// How loud the train is from where the viewer flies.
    pub fn audibility(&self) -> f64 {
        if !self.flying() {
            return 1.;
        }
        let nearest = self.coaches.iter().map(|c| self.eye.position.distance_to_squared(c.position)).fold(f64::INFINITY, f64::min);
        f64::min(1., 25. / (nearest + 1.).sqrt())
    }
    /// What the pointer has changed, as JSON, for comparisons.
    pub fn sight(&self) -> String {
        let (turn, flight) = (self.turn, self.flight.aim());
        let (fov, offset) = (self.fov, self.offset);
        format!(r#"{{"turn":{:?},"fov":{fov:?},"offset":{offset:?},"flight":{flight:?}}}"#, [turn.x, turn.y])
    }
    /// Turned by dragging, in radians.
    pub fn turned(&self) -> [f64; 2] {
        [self.turn.x, self.turn.y]
    }
    /// People take off and land by themselves, which changes the mode.
    pub fn move_flight(&mut self, course: &Course, land: &impl Terrain, dt: f64, held: Controls) {
        if let Some(mode) = self.mode.flight() {
            self.mode = match self.flight.advance(course, land, mode, dt, held) {
                FlightMode::Drone => Mode::Drone,
                FlightMode::Free => Mode::Free,
                FlightMode::Glide => Mode::Glide,
            };
        }
    }
    /// The eye in the cab, in the space of the car.
    fn cab_point(&self, body: &Body) -> Vector3 {
        match self.upright {
            Some([x, z]) => v3(x, body.floor + UPRIGHT, z),
            None => v3(body.cab.x, body.cab.y, body.cab.z + self.offset),
        }
    }
    /// Change the view of the cab. The picture follows within a moment.
    fn ease_to(&mut self, body: &Body, change: impl FnOnce(&mut Self)) {
        let state = |v: &Self| {
            let k = v.ease.share();
            let mut point = v.cab_point(body);
            point.add(*v.ease.point.clone().multiply_scalar(k));
            (point, [v.turn.x + v.ease.turn.x * k, v.turn.y + v.ease.turn.y * k], v.fov + v.ease.fov * k)
        };
        let (from, turn, fov) = state(self);
        self.ease = Ease::default();
        change(self);
        let mut point = from;
        point.sub(self.cab_point(body));
        self.ease = Ease { left: EASE, point, turn: Vector2::new(turn[0] - self.turn.x, turn[1] - self.turn.y), fov: fov - self.fov };
    }
    /// `dt` seconds go by.
    pub fn settle_down(&mut self, dt: f64) {
        self.ease.left = f64::max(0., self.ease.left - dt);
    }
    /// The eye is in the cab, and neither at the dispatch screen nor looking
    /// at a wreck.
    pub fn in_cab(&self) -> bool {
        self.mode == Mode::Cab && !self.desk && self.wreck.is_none()
    }
    /// Walk by metres over the floor of the cab. Whoever sits gets up first.
    /// Returns how far it went.
    pub fn pace(&mut self, plan: &Plan, others: &[[f64; 2]], body: &Body, by: [f64; 2]) -> f64 {
        if !self.in_cab() {
            return 0.;
        }
        let from = self.upright.unwrap_or_else(|| {
            let at = plan.stand([body.cab.x, body.cab.z + self.offset]);
            self.ease_to(body, |v| v.upright = Some(at));
            at
        });
        let to = plan.step(from, by, others);
        self.upright = Some(to);
        (to[0] - from[0]).hypot(to[1] - from[1])
    }
    /// Back onto the seat of the driver, looking the same way.
    pub fn sit_down(&mut self, body: &Body) {
        if self.in_cab() && self.upright.is_some() {
            self.ease_to(body, |v| {
                v.upright = None;
                v.offset = 0.;
                // The neck of somebody who sits turns only so far.
                let x = v.turn.x;
                v.turn.x = js::sin(x).atan2(js::cos(x));
                v.rotate(0., 0.);
            });
            // By the shorter way.
            let x = self.ease.turn.x;
            self.ease.turn.x = js::sin(x).atan2(js::cos(x));
        }
    }
    /// The view of the cab as a trip begins with it. False if another view is
    /// shown.
    pub fn sit_anew(&mut self, body: &Body) -> bool {
        if !self.in_cab() {
            return false;
        }
        self.turn.x = js::sin(self.turn.x).atan2(js::cos(self.turn.x));
        self.ease_to(body, Self::centre);
        true
    }
    /// How the view of the cab is, or was when it was left.
    pub fn post(&self) -> Post {
        if !self.in_cab() {
            return self.post;
        }
        let x = self.turn.x;
        Post { at: self.upright, shift: self.offset, turn: [js::sin(x).atan2(js::cos(x)), self.turn.y], zoom: self.fov }
    }
    /// Keep the view of the cab for later.
    pub fn leave_post(&mut self) {
        self.post = self.post();
    }
    /// Find the view of the cab as it was once. A place off the floor of this
    /// cab, or in the middle of something, counts as the seat.
    pub fn take_post(&mut self, plan: Option<&Plan>, body: &Body, mut post: Post) {
        if post.at.is_some_and(|at| plan.is_none_or(|p| !p.free(at))) {
            post = Post::default();
        }
        post.shift = clamp(post.shift, body.reach[0], body.reach[1]);
        self.post = post;
        if self.in_cab() {
            self.assume();
        }
    }
    fn assume(&mut self) {
        let Post { at, shift, turn, zoom } = self.post;
        (self.upright, self.offset, self.fov) = (at, shift, zoom);
        self.turn = Vector2::new(turn[0], turn[1]);
        self.rotate(0., 0.);
        self.ease = Ease::default();
    }
    /// `up` and `down` along the cab floor.
    pub fn move_cab(&mut self, body: &Body, metres: f64) {
        if self.mode == Mode::Cab {
            self.offset = clamp(self.offset + metres, body.reach[0], body.reach[1]);
        }
    }
    pub fn turn_head(&mut self, left: f64, up: f64) {
        let gain = js::min(1., self.eye.fov / 65.);
        match self.mode.flight() {
            Some(mode) => self.flight.drag(mode, -left * gain / 0.005, -up * gain / 0.004),
            None => self.rotate(left * gain, up * gain),
        }
    }
    /// Radians for a point in the middle of a picture so many points high. A
    /// finger which turns the view by this stays on what it touches there.
    pub fn per_point(&self, height: f64) -> f64 {
        2. * js::tan(DEG2RAD * 0.5 * self.eye.fov) / height
    }
    /// The same for a mouse, whose way does not depend on the window.
    pub fn per_count(&self) -> f64 {
        0.002 * js::min(1., self.eye.fov / 65.)
    }
    /// Turn at once by radians to the right and down, the same way in every
    /// view.
    pub fn swing(&mut self, right: f64, down: f64) {
        match self.mode.flight() {
            Some(mode) => self.flight.swing(mode, right, down),
            None => self.rotate(-right, -down),
        }
    }
    fn base_fov(&self, course: &Course) -> f64 {
        let aspect = self.eye.aspect;
        let extra = if self.desk && course.line.code != "K6" { clamp(1. - aspect, 0., 1.) * 15. } else { 0. };
        self.mode.fov() + js::max(0., 1.28 - aspect) * 17. + extra
    }
    pub fn zoom(&mut self, course: &Course, amount: f64) {
        if self.mode == Mode::Drone {
            self.flight.zoom(amount);
        } else {
            let base = self.base_fov(course);
            self.fov = clamp(self.fov + amount * 0.033, 25. - base, 112. - base);
        }
    }
    /// Fix the angle of view, in degrees.
    pub fn set_fov(&mut self, course: &Course, fov: f64) {
        self.fov = fov - self.base_fov(course);
    }
    /// Radians to the left and up, as the eye turns.
    fn rotate(&mut self, left: f64, up: f64) {
        self.turn.x += left * self.way;
        self.turn.y = clamp(self.turn.y + up, -1.18, 1.18);
        match self.mode {
            // Somebody who stands turns round altogether.
            Mode::Cab if self.upright.is_none() => self.turn.x = clamp(self.turn.x, -2.1, 2.1),
            Mode::Front => self.turn.x = clamp(self.turn.x, -1.46, 1.46),
            _ => {}
        }
    }
    /// Face an angle off the straight ahead, in radians, as a capture does.
    pub fn aim(&mut self, turn: f64, tilt: f64) {
        self.turn = Vector2::new(turn, tilt);
    }
    pub fn switch_to(&mut self, course: &Course, land: &impl Terrain, sim: &Motion, mode: Mode) {
        self.leave_post();
        if let Some(flight) = mode.flight() {
            let from = (mode != Mode::Drone && self.flying() && self.mode != mode).then_some((self.eye.position, self.eye.rotation));
            self.flight.reset(course, land, flight, sim.position, from);
        }
        self.desk = false;
        self.mode = mode;
        self.centre();
        if self.in_cab() {
            self.assume();
        }
        self.sitting = false;
        self.aim_side = course.door_side(&course.stations[if sim.stopped { sim.current } else { sim.target }]);
    }
    fn centre(&mut self) {
        self.fov = 0.;
        self.turn = Vector2::default();
        self.offset = 0.;
        self.seat = 0.;
        self.cushion = None;
        self.upright = None;
        self.ease = Ease::default();
    }
    pub fn passenger_choice(&mut self, course: &Course, land: &impl Terrain, sim: &Motion, body: &Body, index: usize, sitting: bool) {
        if self.car != index.min(body.cars - 1) {
            self.spot = None;
        }
        self.cushion = None;
        self.car = index.min(body.cars - 1);
        if self.mode == Mode::Window && sitting {
            self.switch_to(course, land, sim, Mode::Passenger);
        }
        self.sitting = sitting;
        self.offset = 0.;
        self.seat = 0.;
        self.turn = Vector2::default();
    }
    pub fn walk(&mut self, body: &Body, forward: f64, across: f64) {
        if !self.mode.riding() || self.sitting {
            return;
        }
        let yaw = self.turn.x - if self.mode == Mode::Window { self.aim_side * 1.32 } else { 0. };
        self.offset =
            clamp(self.offset + forward * js::cos(yaw) - across * js::sin(yaw), -body.length * 0.68, body.length * 0.07);
        self.seat = clamp(self.seat + across * js::cos(yaw) + forward * js::sin(yaw), -0.56, 0.58);
    }
    /// The eye of a passenger over the floor of the car, before it walks.
    fn standing(&self, body: &Body) -> [f64; 2] {
        if self.mode == Mode::Window {
            return [0.12 * self.aim_side, body.last_door(self.car) - 0.08];
        }
        let Vector3 { x, z, .. } = body.standing(self.car);
        [x, z]
    }
    /// The place in the car walked to, and the cushion sat on.
    pub fn whereabouts(&self) -> Option<[f64; 2]> {
        self.spot
    }
    /// Go straight to a place in the car.
    pub fn put(&mut self, at: [f64; 2]) {
        self.spot = Some(at);
    }
    /// Metres `forward` and `right` of where the passenger looks, in the
    /// space of the car.
    pub fn bearing(&self, forward: f64, right: f64) -> [f64; 2] {
        let yaw = self.turn.x - if self.mode == Mode::Window { self.aim_side * 1.32 } else { 0. };
        let (s, c) = (js::sin(yaw), js::cos(yaw));
        [right * c - forward * s, -right * s - forward * c]
    }
    /// Step out onto a platform at the first of `spots` that is free, still
    /// looking the same way.
    pub fn alight(&mut self, spots: Vec<Vector3>, d: f64) {
        let v = self.eye.direction();
        let pitch = js::asin(clamp(v.y, -1., 1.));
        self.centre();
        (self.mode, self.desk, self.sitting, self.spot) = (Mode::Free, false, false, None);
        self.flight.step_out(spots, d, js::atan2(-v.x, -v.z), pitch);
    }
    /// Step into a car from a platform. `Self::put` says where.
    pub fn board(&mut self, car: usize) {
        let (yaw, pitch) = (self.flight.person.yaw, self.flight.person.pitch);
        let heading = Euler::default().set_from_quaternion(self.coaches[car].rotation, Order::YXZ).y;
        let turn = yaw - heading;
        self.centre();
        (self.mode, self.desk, self.sitting, self.car) = (Mode::Passenger, false, false, car);
        // A passenger looks down a little when not told otherwise.
        self.turn = Vector2::new(js::sin(turn).atan2(js::cos(turn)), clamp(pitch + 0.089, -1.18, 1.18));
    }
    /// Walk `forward` and `right` metres over the floor. Returns how far it
    /// went, and whether the passenger has come to another car.
    pub fn stroll(&mut self, plan: &Plan, others: &[[f64; 2]], body: &Body, forward: f64, right: f64) -> (f64, bool) {
        if !self.mode.riding() || self.sitting {
            return (0., false);
        }
        let from = self.spot.unwrap_or_else(|| plan.stand(self.standing(body)));
        let to = plan.step(from, self.bearing(forward, right), others);
        let far = (to[0] - from[0]).hypot(to[1] - from[1]);
        self.spot = Some(to);
        let half = body.length / 2.;
        let next = match () {
            () if to[1] < -half && self.car > 0 => self.car - 1,
            () if to[1] > half && self.car + 1 < body.cars => self.car + 1,
            () => return (far, false),
        };
        // The two cars may stand at an angle.
        let [old, new] = [self.car, next].map(|i| self.coaches[i]);
        let mut p = v3(to[0], body.floor, to[1]);
        p.apply_quaternion(old.rotation).add(old.position);
        p.sub(new.position).apply_quaternion(*new.rotation.clone().invert());
        let heading = |pose: Pose| Euler::default().set_from_quaternion(pose.rotation, Order::YXZ).y;
        let bend = heading(old) - heading(new);
        self.turn.x += js::sin(bend).atan2(js::cos(bend));
        self.car = next;
        self.spot = Some([p.x.clamp(-0.1, 0.1), p.z.clamp(0.001 - half, half - 0.001)]);
        (far, true)
    }
    /// Sit down on the nearest empty cushion, or stand up from it. False if
    /// there is none within reach.
    pub fn settle(&mut self, plan: &Plan, others: &[[f64; 2]], body: &Body) -> bool {
        let at = self.spot.unwrap_or_else(|| plan.stand(self.standing(body)));
        if self.sitting {
            let from = self.cushion.take().unwrap_or(at);
            self.spot = Some(plan.stand([from[0] * 0.3, from[1]]));
            self.sitting = false;
            return true;
        }
        let Some(cushion) = plan.seat(at, others) else { return false };
        self.mode = Mode::Passenger;
        (self.spot, self.cushion, self.sitting) = (Some(at), Some(cushion), true);
        self.turn = Vector2::default();
        true
    }
    /// Look down at the dispatch screen. Only lines 2 to 8 have one.
    pub fn focus_dispatch(&mut self, course: &Course) {
        self.leave_post();
        self.centre();
        self.desk = true;
        let six = course.line.code == "K6";
        self.turn = if six { Vector2::new(-0.724, -0.076) } else { Vector2::new(-0.75, -0.166) };
        self.fov = if six { -34. } else { -36. };
    }
    pub fn reset(&mut self, course: &Course, land: &impl Terrain, sim: &Motion) {
        if let Some(mode) = self.mode.flight() {
            self.flight.reset(course, land, mode, sim.position, None);
        }
        self.spot = None;
        self.desk = false;
        self.centre();
    }

    /// Place every coach on the rails.
    fn place_coaches(&mut self, c: &Course, body: &Body, sim: &Motion, shake: bool) {
        let time = sim.elapsed;
        let strength = if shake && sim.incident.is_none() { js::min(1., sim.speed * 0.12) } else { 0. };
        let korean = c.line.code.starts_with('K');
        self.coaches.clear();
        self.contacts.clear();
        for i in 0..body.cars {
            let pos = c.car(sim.position, i as f64);
            let p = c.coach(pos);
            let sway = strength
                * (js::sin((time + i as f64 * 0.3) * 4.7) * 0.003 + js::sin(pos * 0.59) * 0.0019 + js::sin(pos * 0.32) * 0.0015);
            let cant =
                if korean { p.roll } else { -clamp(c.curvature(pos) * (sim.speed * sim.speed) * 0.014, -0.036, 0.036) };
            let mut car = Pose {
                position: v3(p.x, p.y + js::cos(pos * 3.87) * strength * 0.0017, p.z),
                rotation: euler(p.pitch + strength * js::sin(time * 3.8) * 0.0008, p.yaw, sway + cant),
            };
            let mut flat = car.rotation;
            if let (Some(wreck), Some(elapsed)) = (&self.wreck, sim.incident) {
                car = wreck.pose(i, elapsed, body.width);
                // The web copies Euler angles, which costs a conversion.
                flat = *Quaternion::default().set_from_euler(*Euler::default().set_from_quaternion(car.rotation, Order::YXZ));
            }
            spin(&mut flat, v3(1., 0., 0.), -PI / 2.);
            let mut ground = car.position;
            ground.y += 0.034;
            self.contacts.push(Pose { position: ground, rotation: flat });
            self.coaches.push(car);
        }
    }

    /// `locate`: move the coaches, then the eye.
    /// `seat` gives side and z of a cushion near the preferred side.
    pub fn locate(
        &mut self,
        c: &Course,
        land: &impl Terrain,
        body: &Body,
        sim: &Motion,
        shake: bool,
        seat: impl Fn(usize, f64) -> (f64, f64),
    ) {
        self.place_coaches(c, body, sim, shake);

        let length = body.length;
        let car = self.coaches[self.listener_car()];
        let aspect = self.eye.aspect;
        let small = js::max(0., 1.28 - aspect);
        let portrait = if self.desk { clamp(1. - aspect, 0., 1.) } else { 0. };
        self.eye.fov = clamp(self.base_fov(c) + self.fov + self.ease.fov * self.ease.share(), 25., 112.);
        // At aerial heights the cab's 35 mm near plane loses metres of
        // depth precision across the Han, causing the river bed to flicker.
        let above = self.flight.position;
        let altitude = if self.flying() && self.flight.sky { above.y - land.bed(above.x, above.z) } else { 0. };
        self.eye.near = clamp((altitude - 20.) * 0.023, 0.035, 8.);
        if self.in_cab() && self.upright.is_some() {
            // The corners of a wide picture would reach into the wall.
            let half = js::tan(DEG2RAD * 0.5 * self.eye.fov);
            let corner = 1_f64.hypot(half.hypot(half * aspect));
            self.eye.near = js::min(self.eye.near, BERTH / corner);
        }
        let (current, target) = (&c.stations[sim.current], &c.stations[sim.target]);
        let face =
            if sim.stopped { current.side } else { mix(current.side, target.side, smoothstep(0.24, 0.76, sim.progress)) };
        let ease = self.ease.share();
        let turn = self.turn.x + self.ease.turn.x * ease - portrait * 0.1;
        let tilt = self.turn.y + self.ease.turn.y * ease;
        if let Some(mode) = self.mode.flight() {
            self.eye_distance = self.flight.distance;
            self.eye.position = self.flight.position;
            self.eye.rotation = self.flight.rotation(mode);
            return;
        }
        self.way = 1.;
        if let Some(o) = &self.outlook {
            self.way = -1.;
            self.eye_distance = o.distance;
            self.eye.fov = clamp(o.fov + self.fov, 20., 112.);
            self.eye.position = o.eye;
            self.eye.rotation = *Quaternion::default().set_from_rotation_matrix(*Matrix4::default().look_at(o.eye, o.focus, o.up));
            return;
        }
        if self.mode.outside() {
            let frame = |d: f64, x: f64, y: f64| {
                let p = c.place(d, x, y);
                v3(p.x, p.y, p.z)
            };
            // 첫 차의 앞머리. 거리로 더하면 굽은 곳에서 바깥의 눈이 차 안에 들어간다.
            let front = c.shift(sim.position, c.half_train);
            let out = exterior(c, front, face, turn, tilt, small);
            let (delta, pd) = (out.x, out.d);
            // It looks back at the train.
            self.way = -c.layout_sign(pd);
            self.eye_distance = pd;
            let mut point = frame(pd, delta * c.layout_sign(pd), out.height);
            let focus = frame(front - 1.62, delta * c.layout_sign(pd) * 0.24, body.height * 0.5 + tilt * 0.9);
            let wall = buffer_site(c).filter(|stop| stop.dir == 1. && c.tunnel(stop.face) && pd > stop.face + 1.94);
            if let Some(stop) = &wall {
                // Keep both the free camera and impact replay inside the tunnel.
                self.eye_distance = stop.face + 1.94;
                point = frame(self.eye_distance, 0.86 * c.layout_sign(front), 2.7);
                self.eye.fov = js::max(self.eye.fov, 87.);
            }
            self.eye.position = point;
            self.eye.rotation = look_at(point, focus);
            return;
        }
        let (mut point, yaw, pitch);
        match self.mode {
            Mode::Passenger if self.sitting && self.cushion.is_some() => {
                point = v3(0., body.floor + 1.13, 0.);
                yaw = js::sign(self.cushion.map_or(0., |c| c[0])) * 1.42;
                pitch = -0.012;
            }
            Mode::Cab => {
                point = self.cab_point(body);
                point.add(*self.ease.point.clone().multiply_scalar(ease));
                yaw = 0.;
                pitch = if c.line.code.starts_with('K') { -0.17 } else { -0.127 };
            }
            Mode::Front => {
                point = v3(0., body.floor + 1.36, -length / 2. - 0.22);
                yaw = 0.;
                pitch = -0.046;
            }
            Mode::Passenger if self.sitting => {
                let (side, z) = seat(self.listener_car(), -self.aim_side);
                point = v3(side * (body.width / 2. - 0.432), body.floor + 1.13, z);
                yaw = side * 1.16;
                pitch = -0.012;
            }
            Mode::Passenger => {
                point = body.standing(self.car);
                yaw = 0.;
                pitch = -0.089;
            }
            _ => {
                point = v3(0.12 * self.aim_side, body.floor + 1.4, body.last_door(self.car) - 0.08);
                yaw = -self.aim_side * 1.32;
                pitch = -0.04;
            }
        }
        if let Some([x, z]) = if self.sitting { self.cushion } else { self.spot }.filter(|_| self.mode.riding()) {
            (point.x, point.z) = (x, z);
        } else if self.mode.riding() {
            let rear = if self.car == body.cars - 1 { 2.92 } else { 1. };
            point.z = clamp(point.z + self.offset, -length / 2. + 2.9, length / 2. - rear);
            point.x += self.seat;
        }
        // 차와 같이 레일의 길이로 잰다. 굽은 곳에서는 거리로 더한 값과 몇 m 다르다.
        self.eye_distance = c.shift(c.car(sim.position, self.listener_car() as f64), -point.z);
        self.eye.position = *point.apply_quaternion(car.rotation).add(car.position);
        let mut rotation = car.rotation;
        spin(&mut rotation, UP, yaw + turn);
        spin(&mut rotation, v3(1., 0., 0.), clamp(pitch + tilt - 0.0015 * sim.accel, -1.46, 1.46));
        self.eye.rotation = rotation;
    }
}

/// `resize`: pixels of the drawing buffer for a window of CSS size.
pub fn buffer_size(w: f64, h: f64, pixel_ratio: f64, quality: crate::seoul::environment::Quality, scale: f64) -> (u32, u32) {
    use crate::seoul::environment::Quality;
    let (most, cap) = match quality {
        Quality::High => (2., 4200000.),
        Quality::Low => (1., 960000.),
        Quality::Auto | Quality::Medium => (1.55, 2500000.),
    };
    let ratio = js::min(most, js::or(pixel_ratio, 1.));
    let m = scale * js::min(ratio, (cap / (w * h)).sqrt());
    (js::round(w * m) as u32, js::round(h * m) as u32)
}
