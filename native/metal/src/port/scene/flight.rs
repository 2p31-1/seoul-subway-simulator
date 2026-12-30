//! src/scene/flight.ts
use super::passages::Arrival;
use super::person::{Controls, EYES, Person, Terrain};
use super::world::seam::PAST;
use super::world::view::{direction, look_at};
use crate::course::Course;
use crate::js::{self, PI};
use crate::lines::clamp;
use crate::material::WEB_LOOK;
use crate::geom::{Quaternion, Vector3, v3};

/// On foot in `Free`, in the air in `Glide`. A double jump changes between
/// them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlightMode {
    Drone,
    Free,
    Glide,
}
impl FlightMode {
    /// A person, and not the drone.
    pub fn person(self) -> bool {
        self != Self::Drone
    }
}

/// The controls of a flight, by their names in the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlightKey {
    Forward,
    Back,
    Left,
    Right,
    Up,
    Down,
    Fast,
    Crouch,
}
const NORMAL_RADIUS: f64 = 78.;

/// How much higher or lower than the floor of the train a platform may be.
const LEVEL: f64 = 0.3;

/// Positions use the same east / south metre grid as Course.frame.
/// The free camera keeps its own track coordinate for streaming, even when
/// the train leaves the station. All speeds are per wall-clock second.
#[derive(Clone, Debug)]
pub struct Flight {
    pub position: Vector3,
    pub person: Person,
    target: Vector3,
    pub distance: f64,
    pub sky: bool,
    yaw: f64,
    /// Look for a free place to stand as soon as the surroundings are there.
    unsettled: bool,
    way: Option<Vec<Vector3>>,
    /// Where to stand on the platform by an open door, the best place first.
    spots: Vec<Vector3>,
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
    /// From the middle of the train: along the track, to the right and up.
    Track { along: f64, right: f64, up: f64 },
}

impl Default for Flight {
    fn default() -> Self {
        Self {
            position: Vector3::default(),
            person: Person::default(),
            target: Vector3::default(),
            distance: 0.,
            sky: false,
            yaw: 0.,
            unsettled: false,
            way: None,
            spots: vec![],
            height: 54.,
            radius: NORMAL_RADIUS,
            fixed: false,
        }
    }
}

/// Along the track and across it.
const AROUND: [(f64, f64); 8] = [(1., 0.), (-1., 0.), (0., 1.), (0., -1.), (0.7, 0.7), (-0.7, 0.7), (0.7, -0.7), (-0.7, -0.7)];
/// 몸이 겨우 드는 자리에서 어느 쪽으로든 걸어 나갈 수 있는지. 속이 빈 기둥 안에서는 나갈 수 없다.
fn leads_on(person: &mut Person, land: &impl Terrain, [dx, dz]: [f64; 2], [x, feet, z]: [f64; 3]) -> bool {
    // 걸음마다 몸의 너비보다 짧게 나아가야 얇은 벽을 건너뛰지 않는다.
    const STEP: f64 = 0.3;
    const DROP: f64 = 0.6;
    let Some(floor) = person.footing(land, x, feet, z, DROP, None) else { return false };
    AROUND.into_iter().any(|(a, b)| {
        let mut at = floor;
        (1..=6).all(|i| {
            let r = f64::from(i) * STEP;
            let next = person.footing(land, x + (dx * a - dz * b) * r, at, z + (dz * a + dx * b) * r, DROP, None);
            at = next.unwrap_or(at);
            next.is_some()
        })
    })
}

impl Flight {
    /// Yaw, pitch, radius and height, for comparisons.
    pub(crate) fn aim(&self) -> [f64; 4] {
        [self.yaw, self.person.pitch, self.radius, self.height]
    }
    /// Stand or hang at `position`.
    fn put(&mut self, yaw: f64, pitch: f64, flying: bool) {
        self.person.eye = self.position;
        self.person.place(yaw, pitch, flying);
    }
    fn mall(course: &Course, d: f64) -> bool {
        let st = course.nearest(d);
        st.stop.name == "용산" && (st.d - d).abs() < 215.
    }
    /// `from` is the eye to continue from, as position and rotation.
    pub fn reset(&mut self, course: &Course, land: &impl Terrain, mode: FlightMode, d: f64, from: Option<(Vector3, Quaternion)>) {
        self.fixed = false;
        self.distance = d;
        self.unsettled = false;
        self.way = None;
        self.spots.clear();
        if mode == FlightMode::Drone {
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
            self.put(js::atan2(-v.x, -v.z), js::asin(clamp(v.y, -1., 1.)), mode == FlightMode::Glide);
        } else if mode == FlightMode::Glide {
            let p = course.frame(d);
            let y = land.ground(p.x, p.z);
            self.position = v3(p.x, js::max(p.y, if y.is_finite() { y } else { 0. }) + 115., p.z);
            self.put(p.yaw, -0.11, true);
        } else {
            self.alight(course, d);
        }
        self.update(course, land, mode, d);
    }
    /// On the platform beside the first car, or by the track ahead of the
    /// train.
    fn alight(&mut self, c: &Course, d: f64) {
        // 첫 차의 앞머리. 거리로 더하면 굽은 굴에서 차 안에 내려선다.
        let front = c.shift(d, c.half_train);
        let st = c.nearest(front - 14.);
        if (st.d - front + 14.).abs() < st.half - 2. {
            self.distance = front - 14.;
            let x = st.side * (st.edge + 1.3) * c.layout_sign(self.distance);
            let p = c.place(self.distance, x, c.line.train.floor + EYES);
            self.position = v3(p.x, p.y, p.z);
            self.put(c.frame(self.distance).yaw + js::sign(x) * 0.5, -0.06, false);
            self.unsettled = true;
            return;
        }
        self.distance = front + 1.;
        let (p, tunnel) = (c.frame(self.distance), c.tunnel(self.distance));
        let side = if tunnel { 0. } else { 12. };
        self.position = v3(p.x - p.dz * p.onto(side), p.y + if tunnel { 2.55 } else { 13. }, p.z + p.dx * p.onto(side));
        self.put(if tunnel { p.yaw } else { p.yaw + PI - 0.62 }, if tunnel { 0. } else { -0.44 }, false);
    }
    /// Come out at another place, facing along the track or into the street.
    pub fn arrive(&mut self, to: Arrival) {
        self.position = v3(to.feet.x, to.feet.y + EYES, to.feet.z);
        self.distance = to.d;
        self.put(to.yaw, -0.1, false);
        self.unsettled = true;
        self.way = to.way;
        self.spots.clear();
    }
    /// Come out of a train, looking along `yaw` and `pitch`. `d` is the place
    /// along the track.
    pub fn step_out(&mut self, spots: Vec<Vector3>, d: f64, yaw: f64, pitch: f64) {
        self.arrive(Arrival { feet: spots[0], yaw, d, way: None });
        self.person.pitch = pitch;
        self.spots = spots;
    }
    /// Columns and benches differ from station to station. Take the nearest
    /// gap.
    fn settle(&mut self, c: &Course, land: &impl Terrain) {
        let Vector3 { x, y, z } = self.position;
        let feet = y - EYES;
        let way = self.way.take();
        let spots = std::mem::take(&mut self.spots);
        let person = &mut self.person;
        // Beside an open door may be the well of a stair, a bench or a wall.
        // Only the platform itself will do, if need be a narrow place on it.
        for room in [Some(0.45), None] {
            for p in &spots {
                if let Some(floor) = person.footing(land, p.x, p.y, p.z, LEVEL, room).filter(|floor| floor - p.y < LEVEL) {
                    person.eye.set(p.x, floor + EYES, p.z);
                    person.feet = floor;
                    return;
                }
            }
        }
        let p = c.frame(self.distance);
        let street = js::abs(feet - land.ground(x, z) - 0.2) < 0.01;
        let narrow = !WEB_LOOK && !street && way.is_none() && leads_on(person, land, [p.dx, p.dz], [x, feet, z]);
        // The wide room keeps out of hollow columns, too.
        let mut to = |x: f64, y: f64, z: f64, room: Option<f64>| {
            let floor = person.footing(land, x, y, z, 1.6, room);
            if let Some(floor) = floor {
                person.eye.set(x, floor + EYES, z);
                person.feet = floor;
            }
            floor.is_some()
        };
        if let Some(way) = way {
            let mut last = false;
            'walk: for (k, leg) in way.windows(2).enumerate() {
                let (a, b) = (leg[0], leg[1]);
                let n = (((b.x - a.x) * (b.x - a.x) + (b.z - a.z) * (b.z - a.z)).sqrt() / 0.4).ceil();
                for i in usize::from(k > 0)..=n as usize {
                    let i = i as f64;
                    if to(a.x + (b.x - a.x) * i / n, a.y + (b.y - a.y) * i / n + 0.1, a.z + (b.z - a.z) * i / n, None) {
                        last = true;
                    } else if last || k > 0 {
                        // Before that something may stand at the foot of the
                        // stairs.
                        break 'walk;
                    }
                }
            }
            if last {
                return;
            }
        }
        if to(x, feet, z, Some(0.45)) {
            return;
        }
        // The pavement of a street may lie well above the land it was laid on.
        // Whoever comes out of a station stands on it, not in it.
        if street && to(x, feet + 1.2, z, Some(0.45)) {
            return;
        }
        // 폭이 1 m가 안 되는 계단과 에스컬레이터에서는 넓은 자리가 벽 너머의 대합실 바닥이나 승강장 덮개 위에만 있다.
        if narrow && to(x, feet, z, None) {
            return;
        }
        let mut r = 0.8;
        while r < 8. {
            for (a, b) in AROUND {
                if to(x + (p.dx * a - p.dz * b) * r, feet, z + (p.dz * a + p.dx * b) * r, Some(0.45)) {
                    return;
                }
            }
            r += 0.8;
        }
    }
    pub fn look(&mut self, mode: FlightMode, dx: f64, dy: f64) {
        if mode.person() {
            return self.person.look(dx, dy);
        }
        self.yaw -= dx * 0.005;
        self.height = clamp(self.height + dy * 0.32, 3., 320.);
    }
    /// `look` by a drag or the arrow keys, which turn the eye the same way
    /// everywhere.
    pub fn drag(&mut self, mode: FlightMode, dx: f64, dy: f64) {
        if mode == FlightMode::Drone && !self.sky {
            // On the tether in a tunnel the eye swings from side to side in
            // front of the train and looks back.
            let side = clamp(js::asin(js::sin(self.yaw)) + dx * 0.005, -PI / 2., PI / 2.);
            self.look(mode, 0., dy);
            self.yaw = side;
        } else {
            self.look(mode, dx, dy);
        }
    }
    /// Radians to the right and down. The drone turns around the train.
    pub fn swing(&mut self, mode: FlightMode, right: f64, down: f64) {
        if mode.person() {
            self.person.yaw -= right;
            self.person.pitch = clamp(self.person.pitch - down, -1.56, 1.56);
        } else if self.sky {
            self.yaw -= right;
            self.height = clamp(self.height + self.radius * down, 3., 320.);
        } else {
            self.drag(mode, right / 0.005, down / 0.004);
        }
    }
    /// `arrange` of js/host/index.js, after `reset`. `d` is the position of
    /// the train.
    pub fn stand(&mut self, c: &Course, land: &impl Terrain, mode: FlightMode, d: f64, stand: Option<Stand>, turn: f64, tilt: f64) {
        self.unsettled = false;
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
                self.put(js::atan2(eye.x - target.x, eye.z - target.z), js::atan2(target.y - eye.y, flat), false);
                // Sets `sky`. A fixed view may stand below ground.
                self.update(c, land, mode, d);
                self.position = eye;
                self.person.eye = eye;
                self.fixed = true;
            }
            Some(Stand::Track { along, right, up }) if mode == FlightMode::Free => {
                self.distance = d + along;
                let at = c.place(self.distance, right, up);
                self.position = v3(at.x, at.y, at.z);
                self.put(c.frame(self.distance).yaw, 0., false);
            }
            _ => {}
        }
        match mode {
            FlightMode::Drone => self.yaw -= turn,
            FlightMode::Free => self.put(self.person.yaw - turn, self.person.pitch + tilt, false),
            FlightMode::Glide => {
                self.person.yaw -= turn;
                self.person.pitch += tilt;
            }
        }
    }
    pub fn zoom(&mut self, delta: f64) {
        self.radius = clamp(self.radius * js::exp(delta * 0.0016), 5., 350.);
    }
    /// Returns the mode afterwards: people take off and land.
    pub fn advance(&mut self, c: &Course, land: &impl Terrain, mode: FlightMode, dt: f64, held: Controls) -> FlightMode {
        if mode.person() {
            self.person.along = self.distance;
            if self.unsettled && land.ready(self.distance, self.position.x, self.position.z) {
                self.unsettled = false;
                self.settle(c, land);
            }
            self.person.advance(land, dt, held);
            self.position = self.person.eye;
            return if self.person.flying { FlightMode::Glide } else { FlightMode::Free };
        }
        let (forward, lateral) = (Controls::axis(held.forward, held.back), Controls::axis(held.right, held.left));
        let lift = Controls::axis(held.up, held.down);
        let seconds = clamp(dt, 0., 0.2) * if held.fast { 3. } else { 1. };
        self.height = clamp(self.height + lift * seconds * 26., 3., 320.);
        self.radius = clamp(self.radius - forward * seconds * 36., 5., 350.);
        self.yaw -= lateral * seconds * 1.1;
        mode
    }
    pub fn update(&mut self, c: &Course, land: &impl Terrain, mode: FlightMode, d: f64) {
        if self.fixed {
            return;
        }
        let mut v = self.position;
        if mode == FlightMode::Drone {
            let nose = c.shift(d, c.half_train);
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
            // A circle goes on at its other end.
            if c.closed_circuit() && !(-PAST..=c.length + PAST).contains(&self.distance) {
                self.distance -= js::sign(self.distance) * c.length;
            }
            let track = c.frame(self.distance);
            let sampled = land.ground(v.x, v.z);
            let earth = if sampled.is_finite() { sampled } else { track.y };
            self.sky = sampled.is_finite() && (!c.tunnel(self.distance) || v.y > js::max(track.y + 6., earth - 0.3));
            self.person.within(js::min(track.y, earth) - 40., js::max(earth, track.y) + 460.);
            self.position = self.person.eye;
        }
    }
    /// The attitude of the eye, which is at `position`.
    pub fn rotation(&self, mode: FlightMode) -> Quaternion {
        if mode.person() { self.person.rotation() } else { look_at(self.position, self.target) }
    }
}
