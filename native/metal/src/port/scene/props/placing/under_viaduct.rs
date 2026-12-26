//! What stands on the ground at two viaducts of Line 4.
//! - Gojan: the narrow gauge line kept in the grass on the south side, east of
//!   the platforms (#42739, #55609, #24296), with a train of two cars beside it
//!   (#41407, #41411, #41413), low lamps and the white name board (#55657,
//!   #41408). Cabins stand below the viaduct (#41410, #55657).
//! - Changdong: coloured posts like trees, round tubs and stones on the island
//!   below the viaduct west of exit 2 (#21356, #21357).
//!
//! The track lies 24 m from the cabins, as measured in #55657. The other places
//! and all sizes are estimates. The boards of the café are left out, and the
//! name board is blank.
use super::super::form::{Form, GLOSSY, MATTE, METAL, Made, P};
use super::sites::WITH_STREETS;
use super::yanghwa::limited;
use super::*;
use crate::geom::{Euler, Matrix4, Order, Quaternion};
use crate::material::WEB_LOOK;
use crate::scene::stations::lot::{GREY_BLOCK, Lot, Point};
use crate::scene::verge::verge_land;

/// How far off the large and the small things are drawn.
const FAR: f64 = 420.;
const SMALL: f64 = 170.;

/// A point of the line of the map and the way of its trains towards Oido.
struct Site4 {
    from: Point,
    /// Metres from the middle of the station at `from`.
    at: f64,
    way: [f64; 2],
}
const GOJAN: Site4 = Site4 { from: [-13461.605, 27669.338], at: -240., way: [-0.997708, -0.067669] };
const CHANGDONG: Site4 = Site4 { from: [6064.631, -9650.854], at: 104., way: [-0.958885, 0.283794] };
impl Site4 {
    /// `u` metres beyond the middle of the station and `v` to the right, on the map.
    fn at(&self, [u, v]: Point) -> Point {
        let ([p, q], u) = (self.way, u - self.at);
        [self.from[0] + p * u - q * v, self.from[1] + q * u + p * v]
    }
    fn local(&self, x: f64, z: f64) -> Point {
        let ([p, q], x, z) = (self.way, x - self.from[0], z - self.from[1]);
        [x * p + z * q + self.at, z * p - x * q]
    }
    /// Along the line, and to the left of it.
    fn yaw(&self) -> f64 {
        js::atan2(self.way[0], self.way[1])
    }
    fn left(&self) -> f64 {
        js::atan2(self.way[1], -self.way[0])
    }
}

/// The narrow track, from the road at its east end to the paving before exit 2.
const TRACK: [f64; 2] = [-238., -62.];
const NARROW: f64 = -20.;
const PIECE: f64 = 5.5;
/// The two cars on a track of their own behind it, the first with its cab to the west.
const TRAIN: f64 = -25.;
const CARS: [f64; 2] = [-124., -146.];
const CAR: f64 = 21.;
const BESIDE: [f64; 2] = [-158.5, -109.];
const LAMPS: f64 = -17.8;
const BOARD: Point = [-143., -17.4];
/// Middle, length and colour of the cabins, beside the piers.
const CABINS: [(f64, f64, u32); 4] = [(-122., 6., 0xd9822f), (-143., 12.2, 0x3793bd), (-157.5, 12.2, 0x3793bd), (-206., 6., 0x2f4a78)];
const BELOW: f64 = 4.4;
const CABIN: [f64; 2] = [2.45, 2.6];

/// The island at Changdong and what stands on it, `[u, v]`.
const ISLAND: [[f64; 2]; 2] = [[114., 149.], [-5.6, 3.2]];
const RED: u32 = 0xc8382c;
const ORANGE: u32 = 0xe08a2c;
const GREEN: u32 = 0x4fb03a;
const TREES: [(Point, u32); 6] =
    [([143., 2.], RED), ([139., -4.6], GREEN), ([133., 2.], ORANGE), ([128., -4.6], 0x2f6f9f), ([123., 2.], RED), ([118., -4.6], ORANGE)];
const TUBS: [Point; 4] = [[136., 1.9], [133.5, -4.4], [126., 1.9], [123., -4.4]];
const STONES: [Point; 4] = [[141., 2.1], [137., -4.5], [130.6, 2.1], [125.8, -4.6]];

/// Ground of both, where nothing else may grow.
pub(crate) fn under_viaduct_ground(x: f64, z: f64) -> bool {
    !WEB_LOOK && WITH_STREETS && covered(x, z)
}
fn covered(x: f64, z: f64) -> bool {
    let inside = |[u, v]: Point, [a, z]: [f64; 2], [p, q]: [f64; 2]| u > a && u < z && v > p && v < q;
    inside(GOJAN.local(x, z), [TRACK[0] - 2., TRACK[1] + 2.], [-28.5, -15.5]) || inside(CHANGDONG.local(x, z), ISLAND[0], ISLAND[1])
}

pub(crate) fn gojan_railway_park(b: &Batch) {
    if !WEB_LOOK && WITH_STREETS {
        gojan(b);
    }
}
pub(crate) fn changdong_island(b: &Batch) {
    if !WEB_LOOK && WITH_STREETS {
        changdong(b);
    }
}
/// Whether the roads and the yards leave `r` metres free around a point.
fn room(b: &Batch) -> impl Fn(Point, f64) -> bool + '_ {
    let land = verge_land(&b.course);
    move |[x, z], r| land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_some_and(|clear| clear(x, z, r))
}
/// Laid on the slope of the ground between its two ends, `long` apart.
fn laid(lot: &Lot, made: &Made, p: Point, yaw: f64, long: f64) {
    let (s, c) = js::sin_cos(yaw);
    let end = |r: f64| lot.level([p[0] + s * r, p[1] + c * r]);
    let [front, back] = [end(long / 2.), end(-long / 2.)];
    let turn = *Quaternion::default().set_from_euler(Euler::ordered(-js::atan2((front - back) / long, 1.), yaw, 0., Order::YXZ));
    made.set(lot.b, Matrix4::new().compose(v3(p[0], (front + back) / 2., p[1]), turn, v3(1., 1., 1.)));
}

fn gojan(b: &Batch) {
    let free = room(b);
    let on = |p: Point| GOJAN.at(p);
    let Some(lot) = Lot::new(b) else { return };
    let center = lot.on(on([-150., -12.]), 0.);
    let yaw = GOJAN.yaw();
    limited(b, center, FAR, |b| {
        let Some(lot) = Lot::new(b) else { return };
        let run = |gauge: f64, [a, z]: [f64; 2], v: f64| {
            let n = js::round((z - a) / PIECE);
            let long = (z - a) / n;
            let made = track(gauge, long);
            for i in js::range(0., n) {
                let p = on([a + (i + 0.5) * long, v]);
                if free(p, 1.5) {
                    laid(&lot, &made, p, yaw, long);
                }
            }
        };
        run(0.762, TRACK, NARROW);
        run(1.435, BESIDE, TRAIN);
        for (i, u) in CARS.into_iter().enumerate() {
            let p = on([u, TRAIN]);
            if free(p, 3.) {
                laid(&lot, &car(i == 0), p, yaw, 14.);
            }
        }
        for (u, long, color) in CABINS {
            let p = on([u, BELOW]);
            if free(p, 2.) {
                laid(&lot, &cabin(long, color), p, yaw, long);
            }
        }
    });
    limited(b, center, SMALL, |b| {
        let Some(lot) = Lot::new(b) else { return };
        let low = lamp();
        for i in js::range(0., 17.) {
            let p = on([TRACK[0] + 6. + 10. * i, LAMPS]);
            if free(p, 0.3) {
                low.put(b, lot.on(p, 0.), 0.);
            }
        }
        name_board().put(b, lot.on(on(BOARD), 0.), GOJAN.left());
    });
}
/// Sleepers and two rails on a low bed. The bed goes on below the ground.
fn track(gauge: f64, long: f64) -> Made {
    let mut f = Form::default();
    f.block(MATTE, 0x9b978d, [0., -0.06, 0.], [gauge + 1.1, 0.2, long + 0.02], 0.);
    let n = (long / 0.7).round() as usize;
    for i in 0..n {
        let z = ((i as f64 + 0.5) / n as f64 - 0.5) * long;
        f.block(MATTE, 0x5d5146, [0., 0.06, z], [gauge + 0.75, 0.08, 0.2], 0.);
    }
    for s in [-0.5, 0.5] {
        f.block(MATTE, 0x6b4a38, [s * (gauge + 0.05), 0.15, 0.], [0.055, 0.1, long + 0.02], 0.);
    }
    f.done()
}
/// White below, red around the windows and blue under the roof. +Z is its cab.
fn car(cab: bool) -> Made {
    const WHITE: u32 = 0xe4e4df;
    const PANE: u32 = 0x23292e;
    let mut f = Form::default();
    let body = CAR - 0.3;
    f.block(MATTE, 0x2c2e30, [0., 0.86, 0.], [2.5, 0.42, body - 1.6], 0.);
    for z in [-7., 7.] {
        f.block(MATTE, 0x35322f, [0., 0.52, z], [2.1, 0.5, 3.1], 0.);
        for o in [-1.05, 1.05] {
            for s in [-0.74, 0.74] {
                f.rod(MATTE, 0x4a3f38, [s - 0.06, 0.63, z + o], [s + 0.06, 0.63, z + o], 0.43, 12);
            }
        }
    }
    f.block(GLOSSY, WHITE, [0., 1.58, 0.], [2.9, 1.04, body], 0.04);
    f.block(GLOSSY, 0xc02a30, [0., 2.58, 0.], [2.9, 0.98, body], 0.);
    f.block(GLOSSY, 0x27539b, [0., 3.17, 0.], [2.9, 0.2, body], 0.);
    f.tapered(GLOSSY, 0xd5d7d5, [0., 3.46, 0.], [2.86, 0.38, body], [1.7, body - 0.3], 0.);
    // Panes through the whole body, a little proud of both sides.
    for i in 0..8 {
        f.block(GLOSSY, PANE, [0., 2.6, -7.35 + 2.1 * i as f64], [2.93, 0.68, 1.55], 0.);
    }
    for z in [-9.35, 9.35] {
        f.block(GLOSSY, WHITE, [0., 2.12, z], [2.94, 2.0, 0.85], 0.);
        f.block(GLOSSY, PANE, [0., 2.62, z], [2.96, 0.7, 0.5], 0.);
    }
    for z in [-5.5, 0., 5.5] {
        f.block(MATTE, 0xc3c6c5, [0., 3.74, z], [1.5, 0.24, 1.9], 0.02);
    }
    // The way to the other car, or the front with its two panes.
    let end = body / 2.;
    f.block(MATTE, 0x232527, [0., 2.2, -end - 0.08], [1.1, 2.1, 0.2], 0.);
    if cab {
        for x in [-0.66, 0.66] {
            f.block(GLOSSY, PANE, [x, 2.62, end + 0.02], [1.18, 0.74, 0.06], 0.);
        }
        f.block(GLOSSY, 0x27539b, [0., 3.2, end + 0.02], [2.5, 0.34, 0.06], 0.);
        f.block(MATTE, 0xb5772f, [0., 0.9, end + 0.05], [2.2, 0.3, 0.2], 0.);
        for x in [-0.95, 0.95] {
            f.block(GLOSSY, 0xf0efe6, [x, 1.5, end + 0.02], [0.3, 0.2, 0.06], 0.);
        }
        // Steps up to the door on the side of the viaduct.
        for i in 0..4 {
            let y = 0.24 + 0.24 * i as f64;
            f.block(METAL, 0xb9bcbc, [-2.62 + 0.28 * i as f64, y, 9.35], [0.3, 0.05, 1.], 0.);
        }
        for z in [8.85, 9.85] {
            f.rod(MATTE, 0xe6e6e2, [-2.7, 1.1, z], [-1.5, 2.05, z], 0.025, 6);
            f.rod(MATTE, 0xe6e6e2, [-2.7, -0.1, z], [-2.7, 1.1, z], 0.025, 6);
            f.rod(MATTE, 0xe6e6e2, [-1.55, -0.1, z], [-1.55, 2.05, z], 0.025, 6);
        }
    }
    f.done()
}
/// A cabin with its door and windows towards the track, which is at +X.
fn cabin(long: f64, color: u32) -> Made {
    let mut f = Form::default();
    let [deep, high] = CABIN;
    let face = deep / 2.;
    f.block(MATTE, 0x6e6c66, [0., 0.02, 0.], [deep - 0.2, 0.24, long - 0.2], 0.);
    f.block(MATTE, color, [0., 0.12 + high / 2., 0.], [deep, high, long], 0.03);
    f.block(MATTE, 0x7a4a26, [face, 1.17, 0.4], [0.06, 2.05, 0.95], 0.);
    let windows = (long / 3.).floor() as usize;
    for i in 0..windows {
        let z = ((i as f64 + 0.5) / windows as f64 - 0.5) * (long - 0.6);
        if (z - 0.4).abs() < 1.1 {
            continue;
        }
        f.block(MATTE, 0xe9e9e4, [face, 1.62, z], [0.05, 0.86, 0.96], 0.);
        f.block(GLOSSY, 0x2a3238, [face + 0.01, 1.62, z], [0.05, 0.72, 0.82], 0.);
    }
    f.done()
}
/// A black post with a wide metal dish.
fn lamp() -> Made {
    let mut f = Form::default();
    f.rod(MATTE, 0x1d2023, [0., -0.2, 0.], [0., 0.72, 0.], 0.05, 10);
    f.turned(METAL, 0xb4b8b9, [0., 0.7, 0.], &[(0.06, 0.), (0.17, 0.11), (0.17, 0.13)], 14);
    f.done()
}
/// The old name board, white wood on two posts. Its front is +Z.
fn name_board() -> Made {
    const WOOD: u32 = 0xdcdbd4;
    let mut f = Form::default();
    for x in [-0.62, 0.62] {
        f.block(MATTE, WOOD, [x, 0.75, 0.], [0.12, 1.9, 0.12], 0.);
    }
    f.block(MATTE, WOOD, [0., 1.74, 0.], [1.75, 0.09, 0.26], 0.);
    f.block(MATTE, WOOD, [0., 0.72, 0.], [1.24, 0.1, 0.08], 0.);
    f.block(MATTE, 0xc9c8c1, [0., 1.24, 0.], [1.14, 0.88, 0.05], 0.);
    f.done()
}

fn changdong(b: &Batch) {
    let free = room(b);
    let on = |p: Point| CHANGDONG.at(p);
    let Some(lot) = Lot::new(b) else { return };
    let [[a, z], [p, q]] = ISLAND;
    let center = lot.on(on([(a + z) / 2., (p + q) / 2.]), 0.);
    // Nothing without the island between the two roads of the map.
    if !free(on([(a + z) / 2., p]), 0.5) || !free(on([(a + z) / 2., q]), 0.5) {
        return;
    }
    const LIFT: f64 = 0.15;
    limited(b, center, FAR, |b| {
        let Some(lot) = Lot::new(b) else { return };
        lot.patch(GREY_BLOCK, &[on([a, p]), on([z, p]), on([z, q]), on([a, q])], LIFT);
        for (i, (p, color)) in TREES.into_iter().enumerate() {
            tree_post(color).put(b, lot.on(on(p), LIFT), i as f64 * 0.7);
        }
    });
    limited(b, center, SMALL, |b| {
        let Some(lot) = Lot::new(b) else { return };
        let [tub, stone] = [tub(), stone()];
        for p in TUBS {
            tub.put(b, lot.on(on(p), LIFT), 0.);
        }
        for (i, p) in STONES.into_iter().enumerate() {
            stone.put(b, lot.on(on(p), LIFT), i as f64 * 1.1);
        }
    });
}
/// A straight trunk and six limbs that rise from it at two heights.
fn tree_post(color: u32) -> Made {
    let mut f = Form::default();
    f.rod(GLOSSY, color, [0., -0.2, 0.], [0., 4.4, 0.], 0.11, 12);
    for i in 0..6 {
        let (s, c) = js::sin_cos(i as f64 * js::PI / 3.);
        let (low, r) = if i % 2 == 0 { (2.9, 1.15) } else { (3.3, 0.85) };
        let tip: P = [s * r, low + 0.95, c * r];
        f.rod(GLOSSY, color, [0., low, 0.], tip, 0.055, 8);
    }
    f.done()
}
fn tub() -> Made {
    let mut f = Form::default();
    f.turned(MATTE, 0xaaa79f, [0., -0.1, 0.], &[(0.62, 0.), (0.7, 0.82), (0.6, 0.82), (0.6, 0.76)], 20);
    f.turned(MATTE, 0x4f6a35, [0., 0.64, 0.], &[(0.59, 0.), (0.55, 0.26), (0.3, 0.44), (0., 0.48)], 12);
    f.done()
}
fn stone() -> Made {
    let mut f = Form::default();
    f.oval(MATTE, 0x8f908e, [0., -0.05, 0.], &[(0.42, 0.), (0.6, 0.2), (0.52, 0.42), (0.26, 0.53), (0., 0.55)], 18, 0.8);
    f.done()
}

#[cfg(test)]
mod tests {
    use super::super::super::form::FINISHES;
    use super::super::viaduct::tests::{courses, flat};
    use super::*;
    use crate::course::Course;
    use crate::material::Surfaces;
    use crate::scene::stations::lot::lot_ground;
    use crate::scene::subway_entrances::entrances;
    use crate::scene::verge::set_verge_land;

    /// Half of a pier with its paint, across the line.
    const PIER: f64 = 1.2;

    /// Places of all but the paving, on open ground or with roads everywhere.
    fn built(c: &std::sync::Arc<Course>, level: f64, open: bool, build: fn(&Batch)) -> Vec<[f64; 3]> {
        set_verge_land(c, flat(level, if open { 9. } else { 0. }));
        let b = Batch::new(c, &Surfaces::open(), "under the viaduct");
        build(&b);
        let draws = b.finish().draws;
        assert!(draws.iter().all(|d| d.range.is_some_and(|r| r.far <= FAR && r.near < r.far)));
        let things = draws.iter().filter(|d| FINISHES.contains(&d.material)).flat_map(|d| &d.instances);
        let mut out: Vec<_> = things.map(|i| [0, 1, 2].map(|k| f64::from(i.columns[3][k]))).collect();
        out.sort_by(|p, q| p.partial_cmp(q).unwrap());
        out
    }
    /// The nearest point of the track of a course, with its height.
    fn nearest(c: &Course, station: &str, [x, _, z]: [f64; 3]) -> [f64; 3] {
        let d = c.stations.iter().find(|s| s.stop.name == station).unwrap().d;
        let points = js::range(-600., 601.).map(|i| c.frame(d + i * 0.5)).map(|p| [p.x, p.y, p.z]);
        points.min_by(|p, q| js::hypot(&[p[0] - x, p[2] - z]).total_cmp(&js::hypot(&[q[0] - x, q[2] - z]))).unwrap()
    }
    /// The same both ways, off the piers, below the beams and out of the exits.
    fn stand(station: &str, level: f64, tall: f64, build: fn(&Batch)) -> Vec<[f64; 3]> {
        let pair = courses("K4");
        let list = built(&pair[0], level, true, build);
        assert_eq!(list, built(&pair[1], level, true, build), "{station}");
        assert!(built(&pair[0], level, false, build).len() < list.len());
        for &at in &list {
            let [p, q] = [0, 1].map(|i| nearest(&pair[i], station, at));
            let middle = [(p[0] + q[0]) / 2., (p[2] + q[2]) / 2.];
            let off = js::hypot(&[at[0] - middle[0], at[2] - middle[1]]);
            assert!(off > PIER + 0.3, "{station} {at:?} {off}");
            // The deck and its crossheads hang no more than 3.2 m below the rails.
            assert!(off > 6. || at[1] + tall < p[1] - 3.2, "{station} {at:?} {}", p[1]);
            let door = entrances().filter(|e| e.station == station).map(|e| js::hypot(&[e.x - at[0], e.z - at[2]]));
            assert!(door.fold(99., js::min) > 8., "{station} {at:?}");
        }
        list
    }
    #[test]
    fn the_park_at_gojan_leaves_the_piers_and_the_exits_free() {
        let list = stand("고잔", 9.9, CABIN[1] + 0.2, gojan);
        assert!(list.len() > 60, "{}", list.len());
        assert_eq!(list, built(&courses("Kd")[0], 9.9, true, gojan));
        // The wide cabins beside the piers.
        let below: Vec<f64> = list.iter().map(|p| GOJAN.local(p[0], p[2])[1]).filter(|v| *v > 0.).collect();
        assert!(!below.is_empty());
        let pair = courses("K4");
        for (u, ..) in CABINS {
            let [x, z] = GOJAN.at([u, BELOW]);
            let [p, q] = [0, 1].map(|i| nearest(&pair[i], "고잔", [x, 0., z]));
            let off = js::hypot(&[x - (p[0] + q[0]) / 2., z - (p[2] + q[2]) / 2.]);
            assert!(off > PIER + CABIN[0] / 2., "{u} {off}");
        }
    }
    #[test]
    fn the_posts_at_changdong_stand_on_their_island() {
        let list = stand("창동", 23., 4.6, changdong);
        for at in &list {
            assert!(covered(at[0], at[2]), "{at:?}");
        }
        let all = TREES.iter().map(|t| t.0).chain(TUBS).chain(STONES).collect::<Vec<_>>();
        for (i, p) in all.iter().enumerate() {
            assert!(all[..i].iter().all(|q| js::hypot(&[p[0] - q[0], p[1] - q[1]]) > 1.3), "{p:?}");
        }
    }
    #[test]
    fn nothing_grows_on_the_track() {
        for (p, inside) in [([-150., NARROW], true), ([-124., TRAIN], true), ([-150., -8.], false), ([-30., NARROW], false)] {
            let [x, z] = GOJAN.at(p);
            assert_eq!(covered(x, z), inside, "{p:?}");
            for line in ["K4", "Kd"] {
                assert_eq!(lot_ground(line, x, z), under_viaduct_ground(x, z));
            }
        }
    }
}
