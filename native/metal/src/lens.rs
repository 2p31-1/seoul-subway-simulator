//! Camera placement of the WebGL build, for matching captures.
//!
//! Follows RailWorld.locate (src/scene/world.ts), exterior.ts and flight.ts.
//! The constants and the order of rotations must change together with those.
use crate::{Route, scenery::ground_at};
use glam::{Quat, Vec3};
use std::{f32::consts::PI, sync::OnceLock};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lens {
    pub eye: Vec3,
    pub forward: Vec3,
    pub up: Vec3,
    /// Vertical field of view in degrees.
    pub fov: f32,
    pub near: f32,
    /// Stream the scenery around the eye instead of the train.
    pub detached: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Viewpoint {
    #[default]
    Cab,
    Front,
    Passenger,
    Window,
    Exterior,
    Drone,
    Free,
    Glide,
}

struct Station {
    d: f32,
    half: f32,
    /// Platform side in layout coordinates, before mirroring.
    side: f32,
    mall: bool,
}
struct Rig {
    code: String,
    dir: i32,
    cab: [f32; 3],
    floor: f32,
    height: f32,
    length: f32,
    count: usize,
    door: f32,
    wire: bool,
    zones: Vec<(f32, bool)>,
    tube: Vec<(f32, bool)>,
    buffer: Option<f32>,
    stations: Vec<Station>,
}

/// One entry of cameras.json. Train sizes are floor, height, length and the
/// rearmost door. Stations are distance, half length, side and mall.
type Row = (
    String,
    i32,
    [f32; 3],
    [f32; 4],
    usize,
    bool,
    Vec<(f32, bool)>,
    Vec<(f32, bool)>,
    Option<f32>,
    Vec<(f32, f32, f32, bool)>,
);

/// State which moves the web camera besides the route position.
pub struct Pose {
    pub view: Viewpoint,
    pub position: f32,
    pub speed: f32,
    /// Radians, positive right and up.
    pub yaw: f32,
    pub pitch: f32,
    pub fov: Option<f32>,
    /// Free camera: metres along, right of and above the rails.
    pub spot: Option<[f32; 3]>,
    /// Drone: distance and height in metres.
    pub orbit: Option<[f32; 2]>,
    pub aspect: f32,
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn flag(list: &[(f32, bool)], d: f32) -> bool {
    list.iter()
        .rev()
        .find(|(at, _)| *at <= d)
        .or(list.first())
        .is_some_and(|v| v.1)
}
/// Horizontal heading as used by three.js, zero towards north.
fn heading(v: Vec3) -> f32 {
    (-v.x).atan2(-v.z)
}
fn aim(yaw: f32, pitch: f32) -> Quat {
    Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch)
}
/// Course.place: lateral offsets ignore the cant of the rails.
fn place(r: &Route, d: f32, lateral: f32, height: f32) -> Vec3 {
    let f = r.sample(d);
    let level = Vec3::new(-f.f.z, 0., f.f.x).normalize();
    f.p + level * lateral + Vec3::Y * height
}
/// Course.coach: a rigid body on the chord between its bogies.
fn coach(r: &Route, d: f32, length: f32) -> (Vec3, Quat) {
    let span = length * 0.348;
    let (a, b) = (r.sample(d - span), r.sample(d + span));
    let chord = b.p - a.p;
    let roll = |f: crate::Frame| (f.r.y / f.up.y.hypot(f.r.y)).asin();
    let q = aim(heading(chord), chord.y.atan2(chord.x.hypot(chord.z)))
        * Quat::from_rotation_z((roll(a) + roll(b)) * 0.5);
    (a.p.midpoint(b.p), q)
}

impl From<Row> for Rig {
    fn from((code, dir, cab, sizes, count, wire, zones, tube, buffer, stations): Row) -> Self {
        let [floor, height, length, door] = sizes;
        Self {
            code,
            dir,
            cab,
            floor,
            height,
            length,
            count,
            door,
            wire,
            zones,
            tube,
            buffer,
            stations: stations
                .into_iter()
                .map(|(d, half, side, mall)| Station {
                    d,
                    half,
                    side,
                    mall,
                })
                .collect(),
        }
    }
}

impl Rig {
    fn of(r: &Route) -> &'static Self {
        static RIGS: OnceLock<Vec<Rig>> = OnceLock::new();
        let all = RIGS.get_or_init(|| {
            let data = include_str!(concat!(env!("OUT_DIR"), "/cameras.json"));
            let rows: Vec<Row> = serde_json::from_str(data).unwrap();
            rows.into_iter().map(Self::from).collect()
        });
        all.iter()
            .find(|rig| rig.code == r.code && rig.dir == r.dir)
            .expect("camera rig")
    }
    fn nearest(&self, d: f32) -> &Station {
        self.stations
            .iter()
            .min_by(|a, b| (a.d - d).abs().total_cmp(&(b.d - d).abs()))
            .unwrap()
    }
    /// exterior.ts: distance, lateral offset and height of the outside view.
    fn exterior(
        &self,
        r: &Route,
        front: f32,
        face: f32,
        turn: f32,
        tilt: f32,
        small: f32,
    ) -> [f32; 3] {
        let station = self.nearest(front);
        let near = 1. - smooth(-3., 12., (front - station.d).abs() - station.half);
        let tube = flag(&self.tube, front);
        let angle = (-face * 0.43 + turn).clamp(-1.19, 1.19);
        let length = 5.14 + small * 2.65 + (-tilt).max(0.) * 1.6;
        let d = front + angle.cos() * length;
        let mut open = if flag(&self.zones, d) { 0. } else { 1. };
        let mut headroom = open;
        for pair in self.zones.windows(2) {
            let (at, under) = pair[1];
            if under == pair[0].1 || (d - at).abs() > 36. {
                continue;
            }
            let distance = (d - at) * if under { -1. } else { 1. };
            open = smooth(-26., 0., distance);
            headroom = smooth(0., 25., distance);
        }
        let span = mix(mix(if tube { 1.78 } else { 2.08 }, 3.55, open), 1.96, near);
        let left = if self.wire {
            mix(span, span.min(1.61), open)
        } else {
            span
        };
        let gap = r.sample(d).gap;
        let clearance = mix(1.59, (gap - 1.9).max(1.59), smooth(2.4, 3.8, gap));
        let right = span
            .min(clearance)
            .min(mix((gap * 0.5 - 0.57).max(1.21), span, open));
        let wall = smooth(0.01, 0.73, near);
        let safe = left.min(mix(1.36, span, open));
        let door = |side: f32| if station.side * side > 0. { wall } else { 0. };
        let x =
            (angle.sin() * length).clamp(-mix(safe, 1.19, door(-1.)), mix(right, 1.19, door(1.)));
        let ceiling = mix(
            mix(if tube { 2.98 } else { 3.97 }, 4.07, near),
            5.66,
            headroom,
        );
        let height = (mix(1.86, 1.72, near) - tilt * 2.7).clamp(1., ceiling);
        [d, x, height]
    }
}

/// Evaluate the web camera for a train standing or running at the pose.
pub fn web(r: &Route, pose: &Pose) -> Lens {
    use Viewpoint::*;
    let rig = Rig::of(r);
    let d = pose.position;
    let half = rig.count as f32 * rig.length * 0.5;
    let front = d + half;
    let small = (1.28 - pose.aspect).max(0.);
    let base = match pose.view {
        Cab => 68.,
        Front => 67.,
        Passenger => 65.,
        Window => 61.,
        Exterior => 53.,
        Drone => 57.,
        Free => 66.,
        Glide => 80.,
    };
    let mut fov = pose.fov.unwrap_or(base + small * 17.).clamp(25., 112.);
    let (turn, tilt) = (-pose.yaw, pose.pitch);
    // Served stops either side of the train, as in Simulation.calls.
    let served = |i: &usize| r.stops[*i].serve;
    let here = (0..r.stops.len())
        .filter(served)
        .rfind(|i| r.stops[*i].d <= d + 1.25)
        .unwrap_or(0);
    let next = (here + 1..r.stops.len()).find(served).unwrap_or(here);
    let stopped = pose.speed == 0. && (r.stops[here].d - d).abs() <= 1.25;
    let door = r.stops[if stopped { here } else { next }].side;
    let detached = matches!(pose.view, Free | Glide);
    let aerial = |eye: Vec3, at: f32| {
        let altitude = eye.y - ground_at(r, at, eye.x, eye.z);
        ((altitude - 20.) * 0.023).clamp(0.035, 8.)
    };
    let rigid = |eye: Vec3, q: Quat, fov: f32, near: f32| Lens {
        eye,
        forward: q * Vec3::NEG_Z,
        up: q * Vec3::Y,
        fov,
        near,
        detached,
    };
    let toward = |eye: Vec3, focus: Vec3, fov: f32, near: f32| {
        let forward = (focus - eye).normalize();
        let right = forward.cross(Vec3::Y).normalize_or(Vec3::X);
        Lens {
            eye,
            forward,
            up: right.cross(forward),
            fov,
            near,
            detached,
        }
    };
    let mall = {
        let s = rig.nearest(d);
        s.mall && (s.d - d).abs() < 215.
    };
    let dir = r.dir as f32;
    match pose.view {
        Cab | Front | Passenger | Window => {
            let (p, body) = coach(r, front - rig.length * 0.5, rig.length);
            let (mut seat, yaw, pitch) = match pose.view {
                Cab => (Vec3::from(rig.cab), 0., -0.17),
                Front => (
                    Vec3::new(0., rig.floor + 1.36, -rig.length * 0.5 - 0.22),
                    0.,
                    -0.046,
                ),
                Passenger => (
                    Vec3::new(-0.038, rig.floor + 1.48, rig.door + 0.055),
                    0.,
                    -0.089,
                ),
                _ => (
                    Vec3::new(0.12 * door, rig.floor + 1.4, rig.door - 0.08),
                    -door * 1.32,
                    -0.04,
                ),
            };
            if matches!(pose.view, Passenger | Window) {
                let rear = if rig.count == 1 { 2.92 } else { 1. };
                seat.z = seat
                    .z
                    .clamp(-rig.length * 0.5 + 2.9, rig.length * 0.5 - rear);
            }
            let q = body * aim(yaw + turn, (pitch + tilt).clamp(-1.46, 1.46));
            rigid(p + body * seat, q, fov, 0.035)
        }
        Exterior => {
            let side = |i: usize| r.stops[i].side * r.sample(r.stops[i].d).side;
            let face = if stopped {
                side(here)
            } else {
                let run = (r.stops[next].d - r.stops[here].d).max(1.);
                let t = ((d - r.stops[here].d) / run).clamp(0., 1.);
                mix(side(here), side(next), smooth(0.24, 0.76, t))
            };
            let [at, x, height] = rig.exterior(r, front, face, turn, tilt, small);
            let sign = r.sample(at).side;
            let mut eye = place(r, at, x * sign, height);
            let focus = place(
                r,
                front - 1.62,
                x * sign * 0.24,
                rig.height * 0.5 + tilt * 0.9,
            );
            if let Some(end) = rig.buffer
                && flag(&rig.zones, end)
                && at > end + 1.94
            {
                eye = place(r, end + 1.94, 0.86 * r.sample(front).side, 2.7);
                fov = fov.max(87.);
            }
            toward(eye, focus, fov, 0.035)
        }
        Drone => {
            let (mut radius, mut height, mut yaw) = if mall {
                (274., 102., if dir > 0. { 2.93 } else { -0.21 })
            } else {
                (78., 54., 0.86)
            };
            if let Some([distance, above]) = pose.orbit {
                (radius, height) = (distance, above);
            }
            yaw += turn;
            if flag(&rig.zones, front) {
                let at = front + (radius * 0.1).clamp(3.5, 18.);
                let eye = place(r, at, yaw.sin() * 1.12, (height * 0.063).clamp(1., 3.65));
                let focus = r.sample(front - 1.).p + Vec3::Y * 1.9;
                return toward(eye, focus, fov, 0.035);
            }
            let f = r.sample(d);
            let mut focus = f.p;
            focus.y = (f.p.y + 2.).max(ground_at(r, d, f.p.x, f.p.z));
            let around = heading(f.f) + yaw;
            let mut eye = focus + Vec3::new(around.sin() * radius, height, around.cos() * radius);
            eye.y = eye.y.max(ground_at(r, d, eye.x, eye.z) + 2.);
            toward(eye, focus, fov, aerial(eye, d))
        }
        Free => {
            let (at, mut eye, mut yaw, mut pitch);
            if let Some([along, right, up]) = pose.spot {
                at = d + along;
                eye = place(r, at, right, up);
                yaw = heading(r.sample(at).f);
                pitch = 0.;
            } else if mall {
                at = d + dir * 245.;
                eye = place(r, at, 0., 31.);
                yaw = heading(r.sample(at).f) + if dir > 0. { PI } else { 0. };
                pitch = -0.26;
            } else {
                at = front + 1.;
                let tunnel = flag(&rig.zones, at);
                eye = if tunnel {
                    place(r, at, 0., 2.55)
                } else {
                    place(r, at, 12., 13.)
                };
                yaw = heading(r.sample(at).f) + if tunnel { 0. } else { PI - 0.62 };
                pitch = if tunnel { 0. } else { -0.44 };
            }
            yaw += turn;
            pitch += tilt;
            let track = r.sample(at).p.y;
            let earth = ground_at(r, at, eye.x, eye.z);
            let sky = !flag(&rig.zones, at) || eye.y > (track + 6.).max(earth - 0.3);
            let floor = if sky { earth + 0.6 } else { track + 0.3 };
            eye.y = eye.y.clamp(floor, earth.max(track).max(floor) + 460.);
            let near = if sky { aerial(eye, at) } else { 0.035 };
            rigid(eye, aim(yaw, pitch), fov, near)
        }
        Glide => {
            let f = r.sample(d);
            let mut eye = f.p;
            eye.y = f.p.y.max(ground_at(r, d, f.p.x, f.p.z)) + 115.;
            let q = aim(heading(f.f) + turn, tilt - 0.11);
            rigid(eye, q, fov, aerial(eye, d))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pose(view: Viewpoint, position: f32) -> Pose {
        Pose {
            view,
            position,
            speed: 0.,
            yaw: 0.,
            pitch: 0.,
            fov: None,
            spot: None,
            orbit: None,
            aspect: 16. / 9.,
        }
    }

    // Values read from the WebGL camera at the same stop. The route table is
    // sampled every 4 m, hence the centimetre tolerance.
    #[test]
    fn oksu_cab_matches_the_web_camera() {
        let routes = Route::catalog();
        let r = routes.iter().find(|r| r.code == "K3" && r.dir == 1);
        let r = r.unwrap();
        let stop = r.stops.iter().find(|s| s.name == "옥수").unwrap();
        let lens = web(r, &pose(Viewpoint::Cab, stop.d));
        let eye = Vec3::new(3523.358, 30.330, 2788.763);
        let forward = Vec3::new(0.467_684, -0.169_182, 0.867_553);
        assert!(lens.eye.distance(eye) < 0.02, "{:?}", lens.eye);
        assert!(lens.forward.angle_between(forward) < 0.001);
        assert_eq!((lens.fov, lens.near), (68., 0.035));
    }

    #[test]
    fn every_route_has_finite_views() {
        use Viewpoint::*;
        for r in &Route::catalog() {
            let d = r.stops[r.default_stop].d;
            for view in [Cab, Front, Passenger, Window, Exterior] {
                let lens = web(r, &pose(view, d));
                assert!(lens.eye.is_finite() && lens.forward.is_normalized());
                assert!(lens.up.dot(lens.forward).abs() < 1e-4);
                assert!(lens.eye.distance(r.sample(d).p) < 130.);
            }
        }
    }
}
