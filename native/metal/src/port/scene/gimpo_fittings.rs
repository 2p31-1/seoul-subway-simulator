//! Interchange wall finishes and individual fittings at Gimpo Airport.
//!
//! Installation is explicit. In the concourse and the ways use
//! `draw(w.0.b, |at, y| w.point(at, y), anchor, kind)` instead of the
//! corresponding coarse object. Keep the lift shafts and the doors.
//! A fitting has no access to route selection, station names or artwork.
use super::geometry::{Batch, UNITS, WHITE};
use crate::geom::{Matrix4, Vector3, v3};
use crate::material::Mat;
use std::cell::RefCell;

mod display;
mod equipment;
mod shop;
mod wall;

pub use display::Display;
pub use equipment::Equipment;
pub use shop::Shop;
pub use wall::Wall;

type Point = [f64; 3];
const DETAIL: f64 = 40.;
const LABEL_GAP: f64 = 0.008;

/// In metres, in the same system as Way::point. The anchor is the bottom
/// centre of the BACK, on the mounting surface. The normal points into
/// the passage. Use the raw u coordinate, before subtracting Place::mid.
#[derive(Clone, Copy, Debug)]
pub struct Anchor {
    pub at: [f64; 2],     // east from X11, then across from the B3 Line 9 track
    pub facing: [f64; 2], // east and across components, e.g. [0,1] on the north wall
    pub y: f64,           // height above B3, including the floor of this level
}

#[derive(Clone, Copy, Debug)]
pub enum Fitting {
    Wall(Wall),
    Display(Display),
    Equipment(Equipment),
    Shop(Shop),
}

/// Full width, height above the anchor, projection from the wall. A fitted
/// label uses an additional 8 mm. Slopes translate each vertical section.
pub fn size(kind: Fitting) -> Point {
    match kind {
        Fitting::Wall(k) => wall::size(k),
        Fitting::Display(k) => display::size(k),
        Fitting::Equipment(k) => equipment::size(k),
        Fitting::Shop(k) => shop::size(k),
    }
}

/// Ready to print with the caller's existing material. Corners start at
/// lower left as viewed from the room. No texture or text is generated here.
#[derive(Clone, Copy, Debug)]
pub struct Label {
    pub center: Vector3,
    pub width: f64,
    pub height: f64,
    pub yaw: f64,
    pub corners: [Vector3; 4],
}

impl Label {
    pub fn paint(&self, b: &Batch, key: Mat) {
        let [a, c, d, e] = self.corners;
        b.quad_uv(key, [(a, [0., 0.]), (c, [1., 0.]), (d, [1., 1.]), (e, [0., 1.])], WHITE);
    }
}

#[derive(Clone, Copy)]
struct Site<'a> {
    b: &'a Batch,
    origin: Vector3,
    yaw: f64,
    grade: f64,
    right: [f64; 2],
    group: Vector3,
    labels: &'a RefCell<Vec<Label>>,
}

impl Site<'_> {
    // +x is to the viewer's right and +z projects towards the viewer.
    // Rotating the projected normal once also covers the reverse track.
    fn vector(&self, [x, y, z]: Point) -> Vector3 {
        let [rx, rz] = self.right;
        v3(rx * x - rz * z, y + self.grade * x, rz * x + rx * z)
    }

    fn at(&self, p: Point) -> Vector3 {
        let q = self.vector(p);
        v3(self.origin.x + q.x, self.origin.y + q.y, self.origin.z + q.z)
    }

    fn solid(&self, mat: Mat, p: Point, axes: [Point; 3], color: u32) {
        let center = self.at(p);
        let [u, v, w] = axes.map(|a| self.vector(a));
        let m = *Matrix4::new().make_basis(u, v, w).set_position(center.x, center.y, center.z);
        self.b.add(&UNITS.unit_box, mat, &m, color);
    }

    fn block(&self, mat: Mat, p: Point, [w, h, d]: Point, color: u32) {
        self.solid(mat, p, [[w, 0., 0.], [0., h, 0.], [0., 0., d]], color);
    }

    fn quad(&self, mat: Mat, points: [Point; 4], color: u32) {
        let [a, b, c, d] = points.map(|p| self.at(p));
        self.b.quad(mat, a, b, c, d, color, 1.);
    }

    fn bar(&self, mat: Mat, a: Point, b: Point, w: f64, h: f64, color: u32) {
        let p = std::array::from_fn(|i| (a[i] + b[i]) * 0.5);
        let d = v3(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        if d.length() < 1e-6 {
            return;
        }
        let r = d.x.hypot(d.z);
        let u = if r < 1e-9 { v3(1., 0., 0.) } else { v3(d.z / r, 0., -d.x / r) };
        let v = *Vector3::default().cross_vectors(d, u).normalize();
        self.solid(mat, p, [[u.x * w, u.y * w, u.z * w], [v.x * h, v.y * h, v.z * h], [d.x, d.y, d.z]], color);
    }

    // Share one distance switch per short section of a floor. The major
    // forms, door openings and all the printable faces remain at distance.
    fn detail(&self, draw: impl Fn(&Site<'_>)) {
        self.b.in_forms(self.group, DETAIL, |b, plain| {
            if !plain {
                draw(&Site { b, ..*self });
            }
        });
    }

    fn label(&self, p: Point, width: f64, height: f64) {
        self.face(p, width, height, 1.);
    }

    fn label_back(&self, p: Point, width: f64, height: f64) {
        self.face(p, width, height, -1.);
    }

    fn face(&self, [x, y, z]: Point, width: f64, height: f64, sign: f64) {
        let front = z + LABEL_GAP * sign;
        let corner = |u: f64, v: f64| self.at([x + u * width * sign / 2., y + v * height / 2., front]);
        self.labels.borrow_mut().push(Label {
            center: self.at([x, y, front]),
            width,
            height,
            yaw: if sign > 0. { self.yaw } else { self.yaw + std::f64::consts::PI },
            corners: [corner(-1., -1.), corner(1., -1.), corner(1., 1.), corner(-1., 1.)],
        });
    }
}

/// Returns None without drawing for an invalid installation. A valid
/// fitting may have no surfaces requiring artwork.
pub fn draw(b: &Batch, point: impl Fn([f64; 2], f64) -> Vector3, anchor: Anchor, kind: Fitting) -> Option<Vec<Label>> {
    draw_sloped(b, point, anchor, kind, 0.)
}

/// The only sloping part is the ramp lining. grade is the rise per metre
/// in local +x. Change its sign on the opposite wall. Split at landings.
pub fn draw_sloped(
    b: &Batch,
    point: impl Fn([f64; 2], f64) -> Vector3,
    anchor: Anchor,
    kind: Fitting,
    grade: f64,
) -> Option<Vec<Label>> {
    let Anchor { at, facing: [de, du], y } = anchor;
    let length = de.hypot(du);
    if !length.is_finite()
        || length < 1e-8
        || !at.into_iter().all(f64::is_finite)
        || !y.is_finite()
        || !grade.is_finite()
        || grade.abs() > 0.09
        || grade != 0. && !matches!(kind, Fitting::Wall(Wall::Ramp { .. }))
        || matches!(kind, Fitting::Wall(w) if !wall::valid(w))
    {
        return None;
    }
    let origin = point(at, y);
    let q = point([at[0] + de / length, at[1] + du / length], y);
    let (nx, nz) = (q.x - origin.x, q.z - origin.z);
    let r = nx.hypot(nz);
    if !r.is_finite() || r < 1e-8 || !finite(origin) || !finite(q) {
        return None;
    }
    Some(render(b, origin, [nz / r, -nx / r], kind, grade))
}

fn finite(p: Vector3) -> bool {
    [p.x, p.y, p.z].iter().all(|v| (*v as f32).is_finite())
}

/// Replace the finish of one ramp section between two successive slope
/// breaks. Use +1 on the north wall and -1 on the south wall. The upper
/// and lower rails of the lining follow the floor and ceiling planes.
/// Retain the backing wall, intersecting doors and existing handrails.
pub fn ramp(b: &Batch, point: impl Fn([f64; 2], f64) -> Vector3, east: [f64; 2], u: f64, room: f64, y: [f64; 2]) -> bool {
    if !east.into_iter().chain(y).chain([u]).all(f64::is_finite) || room.abs() != 1. {
        return false;
    }
    let [a, z] = [0, 1].map(|i| point([east[i], u], y[i]));
    let inside = point([east[0], u + room], y[0]);
    if !finite(a) || !finite(z) || !finite(inside) {
        return false;
    }
    let (dx, dz) = (z.x - a.x, z.z - a.z);
    let width = dx.hypot(dz);
    let panel = Wall::Ramp { width };
    let into = dx * (inside.z - a.z) - dz * (inside.x - a.x);
    if !wall::valid(panel) || into.abs() < 1e-8 {
        return false;
    }
    let scale = into.signum() / width;
    let grade = (z.y - a.y) * scale;
    if grade.abs() > 0.09 {
        return false;
    }
    let center = v3((a.x + z.x) / 2., (a.y + z.y) / 2., (a.z + z.z) / 2.);
    render(b, center, [dx * scale, dz * scale], Fitting::Wall(panel), grade);
    true
}

fn render(b: &Batch, origin: Vector3, right: [f64; 2], kind: Fitting, grade: f64) -> Vec<Label> {
    let cell = |v: f64| (v / 8.).floor() * 8. + 4.;
    let group = v3(cell(origin.x), cell(origin.y), cell(origin.z));
    let labels = RefCell::new(Vec::new());
    let s = Site { b, origin, yaw: (-right[1]).atan2(right[0]), grade, right, group, labels: &labels };
    match kind {
        Fitting::Wall(k) => wall::draw(&s, k),
        Fitting::Display(k) => display::draw(&s, k),
        Fitting::Equipment(k) => equipment::draw(&s, k),
        Fitting::Shop(k) => shop::draw(&s, k),
    }
    labels.into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Shape;
    use crate::scene::storefronts::testing::batch;

    // A reflected layout reverses the increasing east axis in the local
    // wall frame. Neither a room-facing print nor its UVs may be mirrored.
    fn project(turn: f64) -> impl Fn([f64; 2], f64) -> Vector3 + Copy {
        move |[e, u], y| v3(-17_600. + 0.8 * turn * e + 0.6 * u, 2. + y, 3900. - 0.6 * turn * e + 0.8 * u)
    }

    fn vertices(b: Batch, mut check: impl FnMut(Vector3)) {
        let mut fixed = 0;
        for draw in b.finish().draws {
            let Shape::Standard(g) = &draw.shape else { panic!("expected stationary geometry") };
            assert!(g.indices.iter().all(|&i| (i as usize) < g.vertices.len()));
            if let Some(range) = draw.range {
                assert_eq!((range.near, range.far), (0., DETAIL));
            } else {
                fixed += g.triangles() * draw.instances.len().max(1);
            }
            for i in 0..draw.instances.len().max(1) {
                let m = draw.instances.get(i).map_or_else(Matrix4::new, |i| i.matrix());
                for v in &g.vertices {
                    check(*v.p().apply_matrix4(m));
                }
            }
        }
        assert!(fixed > 0);
    }

    #[test]
    fn all_fittings_keep_their_projection_and_print_order_on_both_layouts() {
        let source = batch();
        let choices = [
            (Fitting::Wall(Wall::Panel { width: 4.2, height: 2.8 }), 0),
            (Fitting::Wall(Wall::Ramp { width: 8.5 }), 0),
            (Fitting::Wall(Wall::Pier { height: 11. }), 0),
            (Fitting::Equipment(Equipment::Hydrant), 1),
            (Fitting::Equipment(Equipment::ExitLight), 1),
            (Fitting::Equipment(Equipment::ServiceDoor), 0),
            (Fitting::Equipment(Equipment::LiftTrim), 1),
            (Fitting::Equipment(Equipment::LandingTrim), 0),
            (Fitting::Equipment(Equipment::LiftWindow), 0),
            (Fitting::Equipment(Equipment::LiftDirectory), 2),
            (Fitting::Display(Display::Directory), 1),
            (Fitting::Display(Display::Poster), 1),
            (Fitting::Display(Display::Direction), 1),
            (Fitting::Display(Display::FareMap), 2),
            (Fitting::Display(Display::Banner), 2),
            (Fitting::Display(Display::Tactile), 0),
            (Fitting::Shop(Shop::Convenience), 1),
            (Fitting::Shop(Shop::Compact), 1),
        ];
        for turn in [-1., 1.] {
            let point = project(turn);
            for (kind, count) in choices {
                let b = Batch::new(&source.course, &source.kit, "Interchange");
                let a = Anchor { at: [-156.5, 11.3], facing: [0., -1.], y: 10.7 };
                let o = point(a.at, a.y);
                let local = |p: Vector3| {
                    let (x, z) = (p.x - o.x, p.z - o.z);
                    [-0.8 * x + 0.6 * z, p.y - o.y, -0.6 * x - 0.8 * z]
                };
                let [w, h, d] = size(kind);
                let faces = draw(&b, point, a, kind).unwrap();
                assert_eq!(faces.len(), count, "{kind:?}");
                for (i, face) in faces.iter().enumerate() {
                    let sign = if i == 1 && matches!(kind, Fitting::Display(Display::Banner)) { -1. } else { 1. };
                    let [l, r, t, _] = face.corners.map(local);
                    assert!((r[0] - l[0] - sign * face.width).abs() < 1e-7);
                    assert!((t[1] - r[1] - face.height).abs() < 1e-7);
                    assert!((l[2] - r[2]).abs() < 1e-7 && (t[2] - r[2]).abs() < 1e-7);
                    assert!((face.yaw.sin() + 0.6 * sign).abs() < 1e-7 && (face.yaw.cos() + 0.8 * sign).abs() < 1e-7);
                    let [x, y, z] = local(face.center);
                    assert!((2. * x - l[0] - t[0]).abs() < 1e-7 && (2. * y - l[1] - t[1]).abs() < 1e-7 && (z - l[2]).abs() < 1e-7);
                    face.paint(&b, Mat::LIGHT);
                }
                // Vertex and instance positions are uploaded as f32.
                vertices(b, |p| {
                    let [x, y, z] = local(p);
                    assert!(x.abs() <= w / 2. + 0.002 && (-0.002..=h + 0.002).contains(&y), "{kind:?} {x}, {y}");
                    assert!((-0.002..=d + LABEL_GAP + 0.002).contains(&z), "{kind:?} {z}");
                });
            }
        }
    }

    #[test]
    fn both_ramp_linings_follow_each_landing_and_clear_the_rails() {
        let source = batch();
        let east = [-74.6, -83.4, -84.6, -93.1, -94.3, -102.8, -104., -112.5];
        for turn in [-1., 1.] {
            let point = project(turn);
            for (u, room) in [(-13.2, 1.), (-5.93, -1.)] {
                for i in 0..7 {
                    let b = Batch::new(&source.course, &source.kit, "Ramp");
                    let run = [east[i], east[i + 1]];
                    let levels = [i, i + 1].map(|k| 7.665 + ((k + 1) / 2) as f64 * (10.7 - 7.665) / 4.);
                    assert!(ramp(&b, point, run, u, room, levels));
                    let o = point([run[0], u], levels[0]);
                    let grade = (levels[1] - levels[0]) / (run[1] - run[0]);
                    let mut ends = [false; 2];
                    vertices(b, |p| {
                        let (dx, dz) = (p.x - o.x, p.z - o.z);
                        let de = turn * (0.8 * dx - 0.6 * dz);
                        let dy = p.y - o.y - grade * de;
                        let depth = room * (0.6 * dx + 0.8 * dz);
                        assert!((-0.002..=3.102).contains(&dy));
                        assert!((-0.002..=0.028).contains(&depth));
                        if dy.abs() < 0.002 {
                            for j in 0..2 {
                                ends[j] |= (de - (run[j] - run[0])).abs() < 0.002;
                            }
                        }
                    });
                    assert_eq!(ends, [true, true]);
                    let [width, height, _] = size(Fitting::Display(Display::Poster));
                    let delta = grade.abs() * width / 2.;
                    assert!(1.02 - delta > 0.88 + 0.02 + 0.07 && 1.02 + height + delta < 3.10 - 0.45);
                }
            }
        }
    }

    #[test]
    fn rejected_mounts_leave_the_existing_finish_untouched() {
        let b = batch();
        let point = project(1.);
        let a = Anchor { at: [0., 0.], facing: [1., 0.], y: 0. };
        let kind = Fitting::Shop(Shop::Compact);
        assert!(draw(&b, point, Anchor { facing: [0., 0.], ..a }, kind).is_none());
        assert!(draw(&b, point, a, Fitting::Wall(Wall::Panel { width: 0., height: 2.8 })).is_none());
        assert!(draw(&b, |_, _| Vector3::default(), a, kind).is_none());
        assert!(draw(&b, point, Anchor { y: f64::NAN, ..a }, kind).is_none());
        assert!(draw_sloped(&b, point, a, kind, 0.02).is_none());
        assert!(!ramp(&b, point, [0., 8.], 0., 1., [0., 1.]));
        assert!(!ramp(&b, point, [0., 8.], 0., 0., [0., 0.]));
        assert!(b.finish().draws.is_empty());
    }
}
