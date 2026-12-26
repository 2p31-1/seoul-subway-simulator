//! Jangam's temporary side platform and the enclosed route to exit 1.
//! The running line, slab, tactile strip, screen doors and depot are placed by
//! the station builder. The old green footbridge is not this red crossing.
use crate::course::{Frame, Platform};
use crate::geom::{Vector3, v3};
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::props::platform_korail::TextFace;

mod fixtures;
mod hall;
mod passage;
mod platform;

// One switch for all four assemblies. Keep the far form out of the platform
// while a passenger walks from either end to the hall.
const DETAIL: f64 = 175.;

/// Tangent at the stop, independent of travel direction.
/// The skywalk and the hall must stay straight and level away from the track.
#[derive(Clone, Copy)]
struct Basis {
    origin: Vector3,
    dx: f64,
    dz: f64,
    side: f64,
    yaw: f64,
}

impl Basis {
    fn new(frame: Frame, dir: f64, outward: f64) -> Self {
        let dx = frame.dx * dir;
        let dz = frame.dz * dir;
        Self {
            origin: v3(frame.x, frame.y, frame.z),
            dx,
            dz,
            side: outward * dir,
            yaw: (-dx).atan2(-dz),
        }
    }

    fn plan(self, p: Vector3) -> [f64; 2] {
        let (dx, dz) = (p.x - self.origin.x, p.z - self.origin.z);
        [dx * self.dx + dz * self.dz, (dz * self.dx - dx * self.dz) * self.side]
    }

    fn point(self, t: f64, x: f64, y: f64) -> Vector3 {
        v3(
            self.origin.x + self.dx * t - self.dz * x * self.side,
            self.origin.y + y,
            self.origin.z + self.dz * t + self.dx * x * self.side,
        )
    }
}

/// Purpose of a panel. Its wording and graphics belong to the station.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sign {
    Station,
    ExitNumber,
    Exit,
    Direction,
    Monitor,
    Directory,
    Map(u8),
    Emergency,
    Entrance,
    Boarding,
}

/// Already offset towards the viewer. World corners run from bottom left to
/// bottom right, top right, top left, as read on this particular side. For an
/// upright print one may use `plane` with the batch's world-space solid helper.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SignFace {
    pub kind: Sign,
    pub near: bool,
    pub corners: [Vector3; 4],
    pub normal: Vector3,
    pub plane: TextFace,
}

impl SignFace {
    fn from_panel(kind: Sign, near: bool, panel: [Vector3; 4]) -> Self {
        let [a, b, c, d] = panel;
        let (dx, dz) = (b.x - a.x, b.z - a.z);
        let width = dx.hypot(dz);
        let height = d.y - a.y;
        debug_assert!(width > 0. && height > 0.);
        let normal = v3(-dz / width, 0., dx / width);
        // Even several kilometres from the world origin the print must be
        // clear of the backing after each f32 conversion.
        let lift = |p: Vector3| v3(p.x + 0.01 * normal.x, p.y, p.z + 0.01 * normal.z);
        let center = lift(v3((a.x + c.x) * 0.5, (a.y + c.y) * 0.5, (a.z + c.z) * 0.5));
        let plane = TextFace {
            center,
            yaw: normal.x.atan2(normal.z),
            width,
            height,
        };
        Self {
            kind,
            near,
            normal,
            corners: panel.map(lift),
            plane,
        }
    }
}

/// Local metres. t increases towards Dobongsan. x increases from the running
/// rail axis towards the depot. The entrance is across the tracks, at x < 0.
struct Site<'a> {
    b: &'a Batch,
    lettering: &'a dyn Fn(&Batch, SignFace),
    axis: Basis,
    station: f64,
    curved: bool,
    lo: f64,
    hi: f64,
    edge: f64,
    back: f64,
    f: f64,
    ground: f64,
    entry: f64,
    exit: f64,
    hall_x: f64,
    hall_t: f64,
    near: bool,
}

fn crossing_center(entry: f64, exit: f64) -> f64 {
    (entry + exit) * 0.5 + 3.5
}

impl Site<'_> {
    fn crossing(&self) -> f64 {
        crossing_center(self.entry, self.exit)
    }

    fn label(&self, kind: Sign, corners: [[f64; 3]; 4]) {
        let panel = corners.map(|[t, x, y]| self.p(t, x, y));
        (self.lettering)(self.b, SignFace::from_panel(kind, self.near, panel));
    }

    fn bay_count(&self) -> usize {
        ((self.hi - self.lo) / 6.).round().max(1.) as usize
    }

    fn bay(&self, i: usize) -> f64 {
        self.lo + (i as f64 + 0.5) * (self.hi - self.lo) / self.bay_count() as f64
    }

    // Follow the same path as the slab and screen doors. At the platform ends
    // a single tangent would miss the west edge by more than five metres.
    fn rail(&self, t: f64) -> Basis {
        let dir = self.b.course.dir;
        Basis::new(self.b.frame(self.station + dir * t), dir, self.axis.side * dir)
    }

    /// Project the curved rear edge into the straight skywalk frame.
    fn rear(&self, t: f64) -> [f64; 2] {
        self.axis.plan(self.rail(t).point(0., self.back, 0.))
    }

    /// Deck at the curved edge, in heights relative to the central rail.
    fn rear_y(&self, t: f64) -> f64 {
        self.rail(t).origin.y - self.axis.origin.y + self.f
    }

    fn p(&self, t: f64, x: f64, y: f64) -> Vector3 {
        if self.curved {
            self.rail(t).point(0., x, y)
        } else {
            self.axis.point(t, x, y)
        }
    }

    // For the surveyed arc a six-metre chord has a sagitta of about 7 mm.
    fn pieces(&self, span: f64) -> usize {
        if self.curved {
            (span.abs() / 6.).ceil().max(1.) as usize
        } else {
            1
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn part(&self, key: Mat, t0: f64, t1: f64, x0: f64, x1: f64, y0: f64, y1: f64, color: u32) {
        let (x, y) = ((x0 + x1) * 0.5, (y0 + y1) * 0.5);
        let (w, h, length) = ((x1 - x0).abs(), (y1 - y0).abs(), (t1 - t0).abs());
        debug_assert!(w > 0. && h > 0. && length > 0.);
        if !self.curved || length < 0.4 {
            let t = (t0 + t1) * 0.5;
            let (p, yaw) = if self.curved {
                let frame = self.rail(t);
                (frame.point(0., x, y), frame.yaw)
            } else {
                (self.axis.point(t, x, y), self.axis.yaw)
            };
            self.b.block(key, p.x, p.y, p.z, w, h, length, color, yaw);
            return;
        }
        let n = self.pieces(length);
        let mut a = self.p(t0, x, y);
        for i in 1..=n {
            let z = self.p(t0 + (t1 - t0) * i as f64 / n as f64, x, y);
            let (dx, dz) = (z.x - a.x, z.z - a.z);
            self.b.block(
                key,
                (a.x + z.x) * 0.5,
                (a.y + z.y) * 0.5,
                (a.z + z.z) * 0.5,
                w,
                h,
                dx.hypot(dz),
                color,
                dx.atan2(dz),
            );
            a = z;
        }
    }

    /// A zero width denotes a round tube whose diameter is the full height.
    fn bar(&self, key: Mat, a: [f64; 3], b: [f64; 3], width: f64, height: f64, color: u32) {
        let n = self.pieces(b[0] - a[0]);
        let mut from = self.p(a[0], a[1], a[2]);
        for i in 1..=n {
            let [t, x, y] = interpolate(a, b, i, n);
            let to = self.p(t, x, y);
            self.b.rod(key, from, to, 0.5 * height, color, width);
            from = to;
        }
    }

    fn sheet(&self, key: Mat, points: [[f64; 3]; 4], color: u32) {
        let [a, b, c, d] = points;
        let [a, b, c, d] = if (d[0] - a[0]).abs() > (b[0] - a[0]).abs() {
            [b, c, d, a]
        } else {
            points
        };
        let n = self.pieces((a[0] - b[0]).abs().max((c[0] - d[0]).abs()));
        let at = |[t, x, y]: [f64; 3]| self.p(t, x, y);
        let (mut u, mut v) = (at(a), at(d));
        for i in 1..=n {
            let (l, r) = (at(interpolate(a, b, i, n)), at(interpolate(d, c, i, n)));
            self.b.quad(key, u, l, r, v, color, 1.);
            (u, v) = (l, r);
        }
    }
}

fn interpolate(a: [f64; 3], b: [f64; 3], i: usize, n: usize) -> [f64; 3] {
    if i == n {
        b
    } else {
        std::array::from_fn(|k| a[k] + (b[k] - a[k]) * i as f64 / n as f64)
    }
}

/// Mounting points of the crossing, in station metres. The station builder can
/// adjust them without changing the track or constructing a second model.
#[derive(Clone, Copy, Debug)]
pub struct Placement {
    /// Gap in the rear fence, ordered towards Dobongsan on both courses.
    pub opening: [f64; 2],
    /// [t, x] where the low corridor meets the depot-facing side of the hall.
    pub hall: [f64; 2],
    /// Optional transverse closures, terminal end first and Dobongsan end second.
    /// Leave off where a screen-door assembly already closes off that end.
    pub end_walls: [bool; 2],
}

impl Placement {
    /// The estimated 23 m stair bay spans -79.5 through -56.5.
    pub fn new(opening: [f64; 2]) -> Self {
        // The original pitched entrance stays beside the parking area when
        // the platform moves. The low corridor meets its wall 3.5 m in.
        Self {
            opening,
            hall: [-24.5, -42.6],
            end_walls: [false; 2],
        }
    }

    /// Use instead of `jangam_model` when the entrance or the ends differ.
    pub fn draw(self, b: &Batch, st: &Platform, edge: f64, back: f64, f: f64, ground: f64) {
        self.draw_with(b, st, edge, back, f, ground, |_, _| {});
    }

    /// As `draw`, with each blank panel offered to the lettering pass in the
    /// corresponding distance band. Use the supplied batch, not the parent.
    /// For the rear of a board place a new print, never mirror the front.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_with(self, b: &Batch, st: &Platform, edge: f64, back: f64, f: f64, ground: f64, lettering: impl Fn(&Batch, SignFace)) {
        let [entry, exit] = self.opening;
        let [hall_t, hall_x] = self.hall;
        let edge = edge * back.signum();
        // The landing is 2 m from the bridge axis, followed by a 6.56 m
        // flight and a 2.30 m return. The low corridor starts 1.70 m before
        // the hall link and needs room for at least two lit bays.
        let crossing = crossing_center(entry, exit);
        if ![st.d, st.half, edge, back, f, ground, entry, exit, hall_t, hall_x]
            .iter()
            .all(|v| v.is_finite())
            || !(0. < edge && back.abs() - edge >= 3.5 && -st.half <= entry && exit - entry >= 17. && exit <= st.half && hall_x < 0.)
            || crossing.abs() + 2. + 6.56 + 2.30 > st.half
            || hall_t - 1.70 - (crossing + 2.) < 2. * 0.14
        {
            return;
        }
        let axis = Basis::new(b.frame(st.d), b.course.dir, back.signum() * b.layout_sign(st.d));
        let back = back.abs();
        let center = axis.point(0., (edge + back) / 2., f);
        b.in_forms(center, DETAIL, |part, plain| {
            let mut site = Site {
                curved: true,
                station: st.d,
                b: part,
                lettering: &lettering,
                axis,
                lo: -st.half,
                hi: st.half,
                edge,
                back,
                f,
                ground,
                entry,
                exit,
                hall_x,
                hall_t,
                near: !plain,
            };
            platform::draw(&site);
            fixtures::draw(&site);
            for (end, enabled) in self.end_walls.into_iter().enumerate() {
                if enabled {
                    fixtures::end_wall(&site, end == 1);
                }
            }
            site.curved = false;
            passage::draw(&site);
            hall::draw(&site);
        });
    }
}

/// Call once in place of the old Jangam shed, furniture and hall.
/// Pass the signed platform edges in Batch coordinates (track first), the
/// floor and ground above the rail datum, and the gap in the rear fence in
/// metres relative to the stop, ordered towards Dobongsan on both courses.
pub fn jangam_model(b: &Batch, st: &Platform, edge: f64, back: f64, f: f64, ground: f64, opening: [f64; 2]) {
    Placement::new(opening).draw(b, st, edge, back, f, ground);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::model::Shape;
    use crate::seoul::network::Database;

    const GAP: [f64; 2] = [-79.5, -56.5];

    #[test]
    fn entrance_and_track_side_do_not_turn_with_the_train() {
        // The local +x direction points towards the depot and +t to Dobongsan.
        let frame = Frame {
            x: 6632.41,
            z: -14908.75,
            y: 32.,
            dx: -0.64,
            dz: (1.0_f64 - 0.64 * 0.64).sqrt(),
            ..Frame::default()
        };
        let a = Basis::new(frame, 1., 1.);
        let b = Basis::new(
            Frame {
                dx: -frame.dx,
                dz: -frame.dz,
                ..frame
            },
            -1.,
            -1.,
        );
        let plan = Placement::new(GAP);
        let [link, wall] = plan.hall;
        for [t, x] in [[link, wall], [link - 3.5, wall - 6.], [-65., 0.], [12., 5.85], [83., 1.65]] {
            let p = a.point(t, x, 1.13);
            assert_eq!(p, b.point(t, x, 1.13));
            let [u, v] = b.plan(p);
            assert!((u - t).abs() < 1e-8 && (v - x).abs() < 1e-8);
            assert!((p.y - 33.13).abs() < 1e-8);
        }
        let front = a.point(link - 3.5, wall - 6., 0.);
        let hall = a.point(link, wall - 6., 0.);
        let depot = a.point(0., 5.85, 0.);
        assert!(front.x > hall.x && front.z < hall.z);
        assert!(depot.x < frame.x && depot.z < frame.z);
    }

    #[test]
    fn opposed_prints_read_left_to_right_on_their_own_faces() {
        let mut normals = vec![];
        for sign in [1., -1.] {
            let p = |right: f64, up: f64| v3(6632. + sign * right, 32. + up, -14908. + sign * 0.06);
            let face = SignFace::from_panel(Sign::Direction, true, [p(-1., 0.), p(1., 0.), p(1., 0.3), p(-1., 0.3)]);
            let [a, b, _, d] = face.corners;
            assert_eq!(face.plane.width, 2.);
            assert!((face.plane.height - 0.3).abs() < 1e-8);
            assert!((a.z - p(-1., 0.).z - 0.01 * sign).abs() < 1e-8);
            assert!((b.x - a.x) * sign > 0. && d.y > a.y);
            assert!((face.plane.yaw.cos() - sign).abs() < 1e-8);
            normals.push(face.normal);
        }
        assert_eq!(normals[0].z, -normals[1].z);
    }

    #[test]
    fn invalid_mounts_leave_the_platform_empty() {
        let b = crate::scene::storefronts::testing::batch();
        let st = Platform {
            half: 83.,
            ..Platform::default()
        };
        for (edge, back, opening) in [
            (1.65, -5.85, GAP),
            (1.65, 2.3, GAP),
            (1.65, 5.85, [-84., -60.]),
            (1.65, 5.85, [-50., -72.]),
            (1.65, 5.85, [-43.2, -20.2]),
            (1.65, 5.85, [0., 20.]),
            (1.65, 5.85, [f64::NAN, -50.]),
        ] {
            jangam_model(&b, &st, edge, back, 1.13, 0., opening);
        }
        assert!(b.finish().draws.is_empty());
    }

    fn costs(b: Batch) -> [usize; 2] {
        let mut counts = [0; 2];
        for draw in b.finish().draws {
            let range = draw.range.expect("one range per form");
            let far = range.near == DETAIL;
            assert_eq!((range.near, range.far), if far { (DETAIL, f64::INFINITY) } else { (0., DETAIL) });
            let Shape::Standard(shape) = draw.shape else {
                panic!("station part must use a static mesh")
            };
            assert!(
                shape
                    .vertices
                    .iter()
                    .all(|v| v.position.iter().chain(&v.normal).all(|x| x.is_finite()))
            );
            assert!(shape.indices.iter().all(|&i| (i as usize) < shape.vertices.len()));
            for instance in &draw.instances {
                assert!(instance.columns.iter().flatten().all(|x| x.is_finite()));
                for col in &instance.columns[..3] {
                    assert!(col.iter().any(|v| v.abs() > 1e-6));
                }
            }
            counts[usize::from(far)] += shape.triangles() * draw.instances.len().max(1);
        }
        assert!(counts[0] > counts[1] && counts[1] > 0, "{counts:?}");
        counts
    }

    #[test]
    fn transverse_terminal_screen_is_opt_in_for_both_lods() {
        let st = Platform {
            half: 83.,
            ..Platform::default()
        };
        let draw = |optional: bool| {
            let b = crate::scene::storefronts::testing::batch();
            if optional {
                let mut plan = Placement::new(GAP);
                plan.end_walls = [true, false];
                plan.draw(&b, &st, 1.65, 5.85, 1.13, 0.);
            } else {
                jangam_model(&b, &st, 1.65, 5.85, 1.13, 0., GAP);
            }
            costs(b)
        };
        let [near, far] = draw(false);
        assert_eq!(draw(true), [near + 172, far + 124]);
        println!("709, 166 m, no end walls: {near}/{far} triangles");
    }

    #[test]
    fn both_routes_follow_the_relocated_platform_and_meet_the_link() {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
        for c in db.trunk("K7") {
            let st = c.stations.iter().find(|s| s.stop.code == "709").unwrap();
            assert_eq!(st.half, 85.);
            assert_eq!(c.door_side(st), c.dir);
            let b = Batch::new(&c, &Surfaces::open(), "Jangam");
            let width = st.width.unwrap();
            let back = st.edge + width;
            let axis = Basis::new(b.frame(st.d), c.dir, st.side * b.layout_sign(st.d));
            assert_eq!(axis.side, 1.);
            let [entry, exit] = GAP;
            let [hall_t, hall_x] = Placement::new(GAP).hall;
            let s = Site {
                b: &b,
                lettering: &|_, _| {},
                axis,
                station: st.d,
                curved: true,
                lo: -st.half,
                hi: st.half,
                edge: st.edge,
                back,
                f: c.line.train.floor - 0.026,
                ground: c.surface_level(st.d) - axis.origin.y,
                entry,
                exit,
                hall_t,
                hall_x,
                near: true,
            };
            assert!((s.f - 1.124).abs() < 1e-6);
            for t in [s.lo, entry, -65., exit, 0., s.hi] {
                let d = st.d + c.dir * t;
                let outer = b.coord(d, st.side * back, s.f);
                assert!(outer.distance_to(s.p(t, back, s.f)) < 1e-6);
                let inner = b.coord(d, st.side * st.edge, s.f);
                assert!((inner.distance_to(outer) - width).abs() < 1e-6);
                let [u, v] = s.rear(t);
                let join = axis.point(u, v, s.rear_y(t));
                assert!(join.distance_to(outer) < 1e-6);
            }
            assert!(s.rear(-65.)[1] < back - 1.);
            assert!(s.rear(entry)[0] < s.crossing() - 4.58);
            assert!(s.rear(exit)[0] > s.crossing() + 2.);
            assert_eq!(s.crossing(), -64.5);
            assert_eq!(s.pieces(s.hi - s.lo), (2. * st.half / 6.).ceil() as usize);
            let labels = std::cell::RefCell::new(Vec::new());
            Placement::new(GAP).draw_with(&b, st, st.side * st.edge, st.side * back, s.f, s.ground, |_, face| {
                labels.borrow_mut().push(face)
            });
            let labels = labels.into_inner();
            for near in [true, false] {
                let faces = |kind| labels.iter().filter(move |face| face.kind == kind && face.near == near);
                let front = faces(Sign::Entrance).next().unwrap();
                let [t, x] = axis.plan(front.plane.center);
                assert!((t + 30.148).abs() < 0.02 && (x + 48.6).abs() < 0.02);
                assert!((front.plane.width - 6.34).abs() < 0.01);
                assert!(front.normal.x * axis.dx + front.normal.z * axis.dz < -0.999);
                assert_eq!(faces(Sign::Station).count(), 6);
                assert_eq!(faces(Sign::ExitNumber).count(), 2);
                assert_eq!(faces(Sign::Exit).count(), 5);
                assert_eq!(faces(Sign::Direction).count(), 6);
                assert_eq!(faces(Sign::Monitor).count(), 4 + usize::from(near));
                assert_eq!(faces(Sign::Boarding).count(), usize::from(near));
                assert_eq!(faces(Sign::Emergency).count(), usize::from(near));
                assert_eq!(faces(Sign::Directory).count(), 1);
                for map in 0..4 {
                    assert_eq!(faces(Sign::Map(map)).count(), 1);
                }
                for face in faces(Sign::Station).chain(faces(Sign::Boarding)) {
                    let across = face.normal.z * axis.dx - face.normal.x * axis.dz;
                    assert!(across < -0.98);
                }
                for face in labels.iter().filter(|face| face.near == near) {
                    let [a, b, c, d] = face.corners;
                    assert!(face.plane.width > 0. && face.plane.height > 0.);
                    assert!(a.y < d.y && b.y < c.y);
                    assert!((face.normal.x - face.plane.yaw.sin()).abs() < 1e-6);
                    assert!((face.normal.z - face.plane.yaw.cos()).abs() < 1e-6);
                }
                let (mut towards, mut away) = (0, 0);
                for face in faces(Sign::Direction) {
                    if face.normal.x * axis.dx + face.normal.z * axis.dz > 0. {
                        towards += 1;
                    } else {
                        away += 1;
                    }
                }
                assert!(towards > 0 && towards == away);
            }
            let [near, far] = costs(b);
            println!("709 dir {} length {} width {width} triangles {near}/{far}", c.dir, 2. * st.half);
        }
    }
}
