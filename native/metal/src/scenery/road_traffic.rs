//! Moving passenger cars on the streamed carriageways.
//!
//! The lanes and closed-form chainage follow `src/scene/road-traffic.ts`
//! (`lanes`, `eachVehicle`, `lanePosition`). A vehicle is a pure function
//! of the simulation time and the map row, so a paused clock freezes it,
//! and a rebuilt landscape or a split OSM edge cannot move or duplicate it.
//! Signal queues (web `RoadFlow`) are not ported: see `claim` below.
//! Body geometry is supplied separately (render/traffic.rs `body`); this
//! module only decides where each body is and which way it faces.
use crate::Mesh;
use glam::{Mat4, Quat, Vec2, Vec3, Vec3Swizzles};
use std::collections::HashMap;

/// Instances drawn per frame, nearest first.
pub(crate) const LIMIT: usize = 256;
/// Cars are drawn within this horizontal distance of the eye.
pub(crate) const RADIUS: f32 = 420.;
/// Bodies beyond this distance use the low-detail model (web: 168 m).
pub(crate) const NEAR: f32 = 65.;
/// Paint variants supplied by the body module (seed % 5, 2 = taxi).
pub(crate) const VARIANTS: usize = 5;
/// Body index of the city bus, after the passenger car variants.
pub(crate) const BUS: usize = VARIANTS;
/// Car variants plus the bus.
pub(crate) const BODIES: usize = VARIANTS + 1;
/// Bumper clearance from the body centre (web `vehicleHalf`) plus the
/// 0.18 m claim margin, and half width including mirrors (web `fleet`):
/// a saloon covers the 4.72 m model, a bus the 10.6 m body.
const CAR: (f32, f32) = (2.46 + 0.18, 1.07);
const BUS_SIZE: (f32, f32) = (5.54 + 0.18, 1.42);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lane {
    /// Deck centreline at the row's start and end (the `city_road` deck).
    a: Vec3,
    b: Vec3,
    /// Unit horizontal direction from `a` to `b`, and the row's length.
    dir: Vec2,
    length: f32,
    /// Signed lateral offset to the driver's right of `dir`.
    q: f32,
    sign: f32,
    speed: f32,
    spacing: f32,
    phase: f32,
    /// Cumulative chainage of `a` along the OSM way, in metres.
    offset: f32,
    entry: f32,
    exit: f32,
    salt: i32,
    lane: i32,
    /// Outermost lane of an urban road: may carry a bus (web `lane.bus`).
    bus: bool,
}

/// Mirror `lanes()` in road-traffic.ts. `a` and `b` are the deck ends that
/// `city_road` has just paved, so every car sits on asphalt by construction.
pub(super) fn lanes(mesh: &mut Mesh, row: &[f32; 16], a: Vec3, b: Vec3) {
    let [
        ..,
        width,
        _,
        forward,
        back,
        freeway,
        salt,
        chain,
        _,
        begin,
        end,
        _,
        _,
    ] = *row;
    let span = (b - a).xz();
    let length = span.length();
    let total = forward + back;
    if length < 1. || total < 1. || total > 8. {
        return;
    }
    let pitch = (width - 0.62) / total;
    if pitch < 2.44 {
        return;
    }
    let freeway = freeway != 0.;
    let salt_f = f64::from(salt);
    for sign in [1., -1.] {
        let count = if sign > 0. { forward } else { back } as i32;
        for i in 0..count {
            let q = sign * ((width - 0.62) * 0.5 - (i as f32 + 0.5) * pitch);
            let spacing = if freeway {
                56.
            } else if width >= 10. {
                42.
            } else {
                62.
            };
            let base = if freeway {
                18.
            } else if width >= 10. {
                10.
            } else {
                7.
            };
            let speed = base + i as f32 * 1.7 + (salt_f % 7.) as f32 * 0.26;
            // JavaScript `%` truncates, as f64 `%` does.
            let phase = ((salt_f * 17. + 31. * f64::from(i) + 73. * f64::from(sign)) % 127.) / 127.
                * f64::from(spacing);
            mesh.lanes.push(Lane {
                a,
                b,
                dir: span / length,
                length,
                q,
                sign,
                speed,
                spacing,
                phase: phase as f32,
                offset: chain * 0.1,
                entry: begin * 0.01,
                exit: end * 0.01,
                salt: salt as i32,
                lane: i,
                bus: i == 0 && !freeway && width >= 7.,
            });
        }
    }
}

/// One car: a stable identity and its body transform. Local +Z is the
/// heading, +Y up, wheels at y = 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Car {
    /// (salt, lane, sign, k): constant while the car drives along its way.
    pub(crate) id: (i32, i32, i8, i32),
    pub(crate) variant: usize,
    pub(crate) pose: Mat4,
}

impl Lane {
    /// Web `eachVehicle`: the half-open interval [0, length) assigns each
    /// car on the way to exactly one row.
    fn each(&self, time: f64, mut visit: impl FnMut(i32, f32)) {
        let origin = f64::from(self.phase) + f64::from(self.sign * self.speed) * time
            - f64::from(self.offset);
        let spacing = f64::from(self.spacing);
        let length = f64::from(self.length);
        if !origin.is_finite() {
            return;
        }
        let mut k = (-origin / spacing).ceil();
        loop {
            let t = k * spacing + origin;
            if t >= length {
                return;
            }
            visit(k as i32, (t / length) as f32);
            k += 1.;
        }
    }

    /// Web `lanePosition` on the native deck. The deck is flat across its
    /// width, so the lateral offset keeps the wheels on the surface.
    fn position(&self, t: f32) -> Vec3 {
        let Self {
            q,
            length,
            entry,
            exit,
            ..
        } = *self;
        let d = length * t + q * ((1. - t) * (entry * 0.5).tan() - t * (exit * 0.5).tan());
        let right = Vec2::new(-self.dir.y, self.dir.x);
        let p = self.a.xz() + self.dir * d + right * q;
        // Follow the deck grade at the tapered chainage, not at `t`: on a
        // graded corner the web form would float or bury the wheels.
        Vec3::new(p.x, self.a.y + (self.b.y - self.a.y) * (d / length), p.y)
    }

    fn pose(&self, t: f32) -> Mat4 {
        let rise = self.b.y - self.a.y;
        let ahead = Vec3::new(self.dir.x * self.length, rise, self.dir.y * self.length);
        // Ease the heading through a mapped corner, as the web does.
        let turn = self.entry * (0.5 - t * self.length / 10.).max(0.)
            - self.exit * (0.5 - (1. - t) * self.length / 10.).max(0.);
        let forward = Quat::from_rotation_y(turn) * (ahead * self.sign).normalize();
        let side = Vec3::Y.cross(forward).normalize();
        let up = forward.cross(side);
        Mat4::from_cols(
            side.extend(0.),
            up.extend(0.),
            forward.extend(0.),
            self.position(t).extend(1.),
        )
    }

    fn car(&self, k: i32, t: f32) -> Car {
        // Web `vehicleKind`: the same id keeps the same paint on every row.
        let mut seed = self
            .salt
            .wrapping_add(self.lane.wrapping_mul(2131))
            .wrapping_add(k.wrapping_mul(34123))
            .wrapping_add(self.sign as i32 * 163)
            .wrapping_mul(0x45d9f3b);
        seed = (seed ^ ((seed as u32) >> 16) as i32).wrapping_mul(0x45d9f3b);
        // Same bus share as the web mix (r < 9 in the bus lane).
        let bus = self.bus && (seed as u32) % 100 < 9;
        Car {
            id: (self.salt, self.lane, self.sign as i8, k),
            variant: if bus {
                BUS
            } else {
                ((seed as u32) >> 10) as usize % VARIANTS
            },
            pose: self.pose(t),
        }
    }
}

/// Oriented footprints in 14 m bins (web `VehicleGrid`). Unconnected OSM
/// lane chains can put two cars in one junction; the later claim is not
/// drawn. Claims are made in a stable id order, so the same car wins on
/// every frame and after every landscape rebuild.
#[derive(Default)]
struct Grid {
    bins: HashMap<(i32, i32), Vec<(Vec3, Vec2, f32, f32)>>,
}
impl Grid {
    fn claim(&mut self, p: Vec3, heading: Vec2, (l, w): (f32, f32)) -> bool {
        let (i, j) = ((p.x / 14.).floor() as i32, (p.z / 14.).floor() as i32);
        for u in i - 1..=i + 1 {
            for v in j - 1..=j + 1 {
                for &(o, h, ol, ow) in self.bins.get(&(u, v)).into_iter().flatten() {
                    if (p.y - o.y).abs() > 3.46 {
                        continue;
                    }
                    let d = (p - o).xz();
                    let c = heading.dot(h).abs();
                    let s = heading.perp_dot(h).abs();
                    let n = heading.perp();
                    let m = h.perp();
                    if d.dot(heading).abs() < l + ol * c + ow * s
                        && d.dot(n).abs() < w + ow * c + ol * s
                        && d.dot(h).abs() < ol + l * c + w * s
                        && d.dot(m).abs() < ow + w * c + l * s
                    {
                        return false;
                    }
                }
            }
        }
        self.bins
            .entry((i, j))
            .or_default()
            .push((p, heading, l, w));
        true
    }
}

/// Every car within `RADIUS` of the eye at `time`, deduplicated and
/// limited to the nearest `LIMIT`.
pub(crate) fn cars(lanes: &[Lane], eye: Vec3, time: f64) -> Vec<Car> {
    let mut found = Vec::new();
    for lane in lanes {
        let mid = (lane.a + lane.b).xz() * 0.5;
        if mid.distance_squared(eye.xz()) > (RADIUS + lane.length * 0.5).powi(2) {
            continue;
        }
        lane.each(time, |k, t| {
            let car = lane.car(k, t);
            if car.pose.w_axis.truncate().xz().distance_squared(eye.xz()) < RADIUS * RADIUS {
                found.push(car);
            }
        });
    }
    // A row repeated in two cells yields an identical car: keep one.
    found.sort_by_key(|c| c.id);
    found.dedup_by(|a, b| a.id == b.id);
    let mut grid = Grid::default();
    found.retain(|car| {
        let p = car.pose.w_axis.truncate();
        let size = if car.variant == BUS { BUS_SIZE } else { CAR };
        grid.claim(
            p,
            car.pose.z_axis.truncate().xz().normalize_or(Vec2::Y),
            size,
        )
    });
    if found.len() > LIMIT {
        let d = |c: &Car| c.pose.w_axis.truncate().xz().distance_squared(eye.xz());
        found.select_nth_unstable_by(LIMIT, |a, b| d(a).total_cmp(&d(b)));
        found.truncate(LIMIT);
    }
    found
}

/// Sort cars into `2 * BODIES` instance groups: near bodies first.
pub(crate) fn append(lanes: &[Lane], eye: Vec3, time: f64, groups: &mut [Vec<Mat4>; 2 * BODIES]) {
    for car in cars(lanes, eye, time) {
        let far = car.pose.w_axis.truncate().distance(eye) >= NEAR;
        groups[car.variant + if far { BODIES } else { 0 }].push(car.pose);
    }
}

/// The former static city bus from `city_road`, unchanged, in the local
/// car frame (wheels at y = 0, +Z heading). Kept so the moving traffic
/// does not lose the buses the static streets used to show.
pub(crate) fn bus_body(m: &mut Mesh) {
    use super::{LIT, REFLECT};
    let (right, up, f) = (Vec3::NEG_X, Vec3::Y, Vec3::Z);
    let len = 10.6;
    let half = 1.205;
    let loc = |x: f32, y: f32, z: f32| right * x + up * y + f * z;
    m.cuboid(
        up * 0.59,
        right,
        up,
        f,
        Vec3::new(2.41, 0.85, len),
        0x2359ad,
    );
    m.cuboid(
        loc(0., 1.86, 0.),
        right,
        up,
        f,
        Vec3::new(2.37, 1.76, 10.36),
        0x344351 | REFLECT,
    );
    m.cuboid(
        loc(0., 2.76, 0.),
        right,
        up,
        f,
        Vec3::new(2.4, 0.18, 10.55),
        0xebebe2,
    );
    m.cuboid(
        loc(0., 2.95, -1.47),
        right,
        up,
        f,
        Vec3::new(1.75, 0.26, 2.84),
        0xc9ccc7,
    );
    for z in [-4.99, -3.43, -1.71, 0., 1.71, 3.43, 4.99] {
        m.cuboid(
            loc(0., 1.86, z),
            right,
            up,
            f,
            Vec3::new(2.399, 1.67, 0.086),
            0x232d37,
        );
    }
    for s in [-1., 1.] {
        let y = 0.51;
        let z = s * len * 0.501;
        let light = if s > 0. {
            LIT | 0xffebc7
        } else {
            LIT | 0xcd361f
        };
        for side in [-1., 1.] {
            let wheel = loc(half * side, y, z * 0.616);
            m.cuboid(
                loc(half * side * 0.71, 0.746, z),
                right,
                up,
                f,
                Vec3::new(0.37, 0.14, 0.068),
                light,
            );
            for j in 0..4 {
                let spoke = |k: i32| {
                    let a = k as f32 * std::f32::consts::FRAC_PI_4;
                    wheel + (f * a.sin() + up * a.cos()) * y
                };
                m.quad(
                    spoke(2 * j),
                    spoke(2 * j + 1),
                    spoke(2 * j + 2),
                    wheel,
                    0x202428,
                );
            }
            m.cuboid(
                wheel + right * side * 0.01,
                right,
                up,
                f,
                Vec3::new(0.051, y * 0.8, y * 0.8),
                0x929493,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn east(offset: f32, length: f32) -> [f32; 16] {
        // x, z, u, v, width, bridge, forward, back, freeway, salt, chain(dm)
        let mut row = [0.; 16];
        row[0] = offset;
        row[2] = offset + length;
        row[4] = 14.;
        row[6] = 2.;
        row[7] = 2.;
        row[9] = 872.;
        row[10] = offset * 10.;
        row
    }
    fn build(rows: &[[f32; 16]]) -> Vec<Lane> {
        let mut mesh = Mesh::default();
        for row in rows {
            let a = Vec3::new(row[0], 8., row[1]);
            let b = Vec3::new(row[2], 8., row[3]);
            lanes(&mut mesh, row, a, b);
        }
        mesh.lanes
    }

    #[test]
    fn keeps_right_and_matches_web_lane_layout() {
        let lanes = build(&[east(0., 70.)]);
        assert_eq!(lanes.len(), 4);
        for lane in &lanes {
            let p = lane.position(0.5);
            // East-bound traffic is on +Z (driver's right), within the deck.
            assert!(p.z * lane.sign > 0. && p.z.abs() < 7.);
            assert_eq!(p.y, 8.);
            // The body faces its direction of travel.
            assert!(lane.pose(0.5).z_axis.x * lane.sign > 0.99);
        }
    }

    #[test]
    fn split_rows_preserve_identity_and_position() {
        let whole = build(&[east(0., 70.)]);
        let split = build(&[east(0., 42.), east(42., 28.)]);
        for time in [0., 4., 570.91, 1826.3] {
            let ids = |lanes: &[Lane]| {
                let mut v = Vec::new();
                for lane in lanes {
                    lane.each(time, |k, t| {
                        let c = lane.car(k, t);
                        let p = c.pose.w_axis;
                        v.push((
                            c.id,
                            c.variant,
                            (p.x * 100.).round() as i32,
                            (p.z * 100.).round() as i32,
                        ));
                    });
                }
                v.sort();
                v
            };
            assert_eq!(ids(&whole), ids(&split));
        }
    }

    #[test]
    fn continuous_motion_without_jumps_or_reversal() {
        let lanes = build(&[east(0., 42.), east(42., 28.), east(70., 55.)]);
        let positions = |time: f64| {
            let mut m = HashMap::new();
            for lane in &lanes {
                lane.each(time, |k, t| {
                    m.insert(lane.car(k, t).id, (lane.position(t), lane.sign, lane.speed));
                });
            }
            m
        };
        let dt = 0.05;
        let mut seen = 0;
        for step in 0..2000 {
            let time = 31.7 + step as f64 * dt;
            let (now, next) = (positions(time), positions(time + dt));
            for (id, (p, sign, speed)) in &now {
                if let Some((q, ..)) = next.get(id) {
                    let travel = (q.x - p.x) * sign;
                    assert!((travel - speed * dt as f32).abs() < 1e-3, "{id:?} {p} {q}");
                    assert!((q.z - p.z).abs() < 1e-4 && (q.y - p.y).abs() < 1e-4);
                    seen += 1;
                }
            }
        }
        assert!(seen > 1000);
    }

    #[test]
    fn duplicate_rows_and_crossing_chains_never_overlap() {
        let mut rows = vec![east(0., 120.), east(0., 120.)];
        // A crossing way through the same space.
        let mut cross = [0.; 16];
        cross[0] = 60.;
        cross[1] = -60.;
        cross[2] = 60.;
        cross[3] = 60.;
        cross[4] = 14.;
        cross[6] = 2.;
        cross[7] = 2.;
        cross[9] = 1234.;
        rows.push(cross);
        let lanes = build(&rows);
        for step in 0..400 {
            let found = cars(&lanes, Vec3::new(60., 8., 0.), step as f64 * 0.25);
            for (i, a) in found.iter().enumerate() {
                for b in &found[i + 1..] {
                    assert_ne!(a.id, b.id);
                    let d = a
                        .pose
                        .w_axis
                        .truncate()
                        .xz()
                        .distance(b.pose.w_axis.truncate().xz());
                    // Bodies 4.72 x 1.88 m: centres closer than the width
                    // would interpenetrate in any orientation.
                    assert!(d > 1.88, "{:?} {:?} {d}", a.id, b.id);
                }
            }
        }
    }

    #[test]
    fn frozen_time_freezes_every_pose() {
        let lanes = build(&[east(0., 300.)]);
        let eye = Vec3::new(150., 8., 0.);
        assert_eq!(cars(&lanes, eye, 12.5), cars(&lanes, eye, 12.5));
        assert_ne!(cars(&lanes, eye, 12.5), cars(&lanes, eye, 13.5));
    }

    #[test]
    fn buses_drive_in_the_outer_urban_lane_without_overlap() {
        let lanes = build(&[east(0., 600.)]);
        let eye = Vec3::new(300., 8., 0.);
        let mut buses = 0;
        for step in 0..600 {
            let found = cars(&lanes, eye, step as f64 * 0.5);
            for car in found.iter().filter(|c| c.variant == BUS) {
                // Outer lane only: lane index 0, at the kerb side.
                assert_eq!(car.id.1, 0);
                assert!(car.pose.w_axis.z.abs() > 4.);
                buses += 1;
            }
            for (i, a) in found.iter().enumerate() {
                for b in &found[i + 1..] {
                    let (pa, pb) = (a.pose.w_axis, b.pose.w_axis);
                    if (pa.z - pb.z).abs() < 1. {
                        let gap = if a.variant == BUS || b.variant == BUS {
                            8.
                        } else {
                            4.72
                        };
                        assert!((pa.x - pb.x).abs() > gap);
                    }
                }
            }
        }
        assert!(buses > 0);
        // Freeways and narrow streets never carry a bus.
        let mut freeway = east(0., 600.);
        freeway[8] = 1.;
        let lanes = build(&[freeway]);
        for step in 0..200 {
            assert!(
                cars(&lanes, eye, step as f64)
                    .iter()
                    .all(|c| c.variant != BUS)
            );
        }
    }
}
