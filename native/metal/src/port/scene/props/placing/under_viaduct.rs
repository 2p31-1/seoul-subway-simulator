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
use super::super::street_kr::mesh_of;
use super::sites::WITH_STREETS;
use super::verge::ranged;
use super::yanghwa::limited;
use super::*;
use crate::geom::{Euler, Matrix4, Order, Quaternion};
use crate::material::WEB_LOOK;
use crate::scene::stations::lot::{GREY_BLOCK, Lot, Point};
use crate::scene::verge::verge_land;
use std::sync::Arc;

/// `false` takes both places away.
const ON: bool = true;
/// How far off the large and the small things are drawn.
const FAR: f64 = 420.;
const SMALL: f64 = 170.;
/// Metres to the nearest thing from where on all of them are plain. A wheel, a step or a
/// handrail is a pixel or two wide there. Added to half the length of the place.
const CLOSE: f64 = 90.;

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
const WHITE: u32 = 0xffffff;
const RED: u32 = 0xc8382c;
const ORANGE: u32 = 0xe08a2c;
const GREEN: u32 = 0x4fb03a;
const TREES: [(Point, u32); 6] =
    [([143., 2.], RED), ([139., -4.6], GREEN), ([133., 2.], ORANGE), ([128., -4.6], 0x2f6f9f), ([123., 2.], RED), ([118., -4.6], ORANGE)];
const TUBS: [Point; 4] = [[136., 1.9], [133.5, -4.4], [126., 1.9], [123., -4.4]];
const STONES: [Point; 4] = [[141., 2.1], [137., -4.5], [130.6, 2.1], [125.8, -4.6]];

/// Ground of both, where nothing else may grow.
pub(crate) fn under_viaduct_ground(x: f64, z: f64) -> bool {
    !WEB_LOOK && WITH_STREETS && ON && covered(x, z)
}
fn covered(x: f64, z: f64) -> bool {
    let inside = |[u, v]: Point, [a, z]: [f64; 2], [p, q]: [f64; 2]| u > a && u < z && v > p && v < q;
    inside(GOJAN.local(x, z), [TRACK[0] - 2., TRACK[1] + 2.], [-28.5, -15.5]) || inside(CHANGDONG.local(x, z), ISLAND[0], ISLAND[1])
}

pub(crate) fn gojan_railway_park(b: &Batch) {
    if !WEB_LOOK && WITH_STREETS && ON {
        gojan(b);
    }
}
pub(crate) fn changdong_island(b: &Batch) {
    if !WEB_LOOK && WITH_STREETS && ON {
        changdong(b);
    }
}
/// Whether the roads and the yards leave `r` metres free around a point.
fn room(b: &Batch) -> impl Fn(Point, f64) -> bool + '_ {
    let land = verge_land(&b.course);
    move |[x, z], r| land.as_ref().and_then(|l| l.rail_pier_clear.as_ref()).is_some_and(|clear| clear(x, z, r))
}
/// Builds things in full up to `turn` metres from `center` and plain from there to `far`.
fn stepped(b: &Batch, center: Vector3, turn: f64, far: f64, build: impl Fn(&Batch, Lod)) {
    for (lod, near, far) in [(Lod::Near, 0., js::min(turn, far)), (Lod::Mid, turn, far)] {
        if near < far {
            ranged(b, center, "Under a viaduct", [near, far], |b| build(b, lod));
        }
    }
}
/// Laid on the slope of the ground between its two ends, `long` apart.
fn laid(lot: &Lot, made: &Made, p: Point, yaw: f64, long: f64) {
    made.set(lot.b, &slope(lot, p, yaw, long));
}
fn slope(lot: &Lot, p: Point, yaw: f64, long: f64) -> Matrix4 {
    let (s, c) = js::sin_cos(yaw);
    let end = |r: f64| lot.level([p[0] + s * r, p[1] + c * r]);
    let [front, back] = [end(long / 2.), end(-long / 2.)];
    let turn = *Quaternion::default().set_from_euler(Euler::ordered(-js::atan2((front - back) / long, 1.), yaw, 0., Order::YXZ));
    *Matrix4::new().compose(v3(p[0], (front + back) / 2., p[1]), turn, v3(1., 1., 1.))
}

fn gojan(b: &Batch) {
    let free = room(b);
    let on = |p: Point| GOJAN.at(p);
    let Some(lot) = Lot::new(b) else { return };
    let center = lot.on(on([-150., -12.]), 0.);
    let yaw = GOJAN.yaw();
    let turn = CLOSE + (TRACK[1] - TRACK[0]) / 2.;
    stepped(b, center, turn, FAR, |b, lod| {
        let Some(lot) = Lot::new(b) else { return };
        let run = |gauge: f64, [a, z]: [f64; 2], v: f64| {
            let n = js::round((z - a) / PIECE);
            let long = (z - a) / n;
            let made = track(gauge, long, lod);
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
                laid(&lot, &car(i == 0, lod), p, yaw, 14.);
            }
        }
        for (u, long, color) in CABINS {
            let p = on([u, BELOW]);
            if free(p, 2.) {
                // The deck keeps rain and snow off them (#41410).
                cabin(long, color, lod).sheltered_at(b, &slope(&lot, p, yaw, long), WHITE);
            }
        }
    });
    stepped(b, center, turn, SMALL, |b, _| {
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
/// Sleepers and two rails on a low bed. The bed goes on below the ground. Of a plain one
/// the sleepers show their tops alone.
fn track(gauge: f64, long: f64, lod: Lod) -> Arc<Made> {
    mesh_of(&format!("park track {gauge} {long}"), lod, |f, near| track_form(f, near, gauge, long))
}
fn track_form(f: &mut Form, near: bool, gauge: f64, long: f64) {
    f.block(MATTE, 0x9b978d, [0., -0.06, 0.], [gauge + 1.1, 0.2, long + 0.02], 0.);
    let n = (long / 0.7).round() as usize;
    for i in 0..n {
        let z = ((i as f64 + 0.5) / n as f64 - 0.5) * long;
        if near {
            f.block(MATTE, 0x5d5146, [0., 0.06, z], [gauge + 0.75, 0.08, 0.2], 0.);
        } else {
            let (x, y) = ((gauge + 0.75) / 2., 0.1);
            f.quad(MATTE, 0x5d5146, [[-x, y, z + 0.1], [x, y, z + 0.1], [x, y, z - 0.1], [-x, y, z - 0.1]]);
        }
    }
    for s in [-0.5, 0.5] {
        f.block(MATTE, 0x6b4a38, [s * (gauge + 0.05), 0.15, 0.], [0.055, 0.1, long + 0.02], 0.);
    }
}
/// White below, red around the windows and blue under the roof. +Z is its cab. A plain one
/// has no wheels, steps or handrails.
fn car(cab: bool, lod: Lod) -> Arc<Made> {
    mesh_of(if cab { "park car with a cab" } else { "park car" }, lod, |f, near| car_form(f, near, cab))
}
fn car_form(f: &mut Form, near: bool, cab: bool) {
    const WHITE: u32 = 0xe4e4df;
    const PANE: u32 = 0x23292e;
    let body = CAR - 0.3;
    f.block(MATTE, 0x2c2e30, [0., 0.86, 0.], [2.5, 0.42, body - 1.6], 0.);
    for z in [-7., 7.] {
        f.block(MATTE, 0x35322f, [0., 0.52, z], [2.1, 0.5, 3.1], 0.);
        for o in if near { &[-1.05, 1.05][..] } else { &[] } {
            for s in [-0.74, 0.74] {
                f.rod(MATTE, 0x4a3f38, [s - 0.06, 0.63, z + o], [s + 0.06, 0.63, z + o], 0.43, 12);
            }
        }
    }
    f.block(GLOSSY, WHITE, [0., 1.58, 0.], [2.9, 1.04, body], if near { 0.04 } else { 0. });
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
        f.block(MATTE, 0xc3c6c5, [0., 3.74, z], [1.5, 0.24, 1.9], if near { 0.02 } else { 0. });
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
        if !near {
            return;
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
}
/// A cabin with its door and windows towards the track, which is at +X.
fn cabin(long: f64, color: u32, lod: Lod) -> Arc<Made> {
    mesh_of(&format!("park cabin {long} {color:x}"), lod, |f, near| cabin_form(f, near, long, color))
}
fn cabin_form(f: &mut Form, near: bool, long: f64, color: u32) {
    let [deep, high] = CABIN;
    let face = deep / 2.;
    f.block(MATTE, 0x6e6c66, [0., 0.02, 0.], [deep - 0.2, 0.24, long - 0.2], 0.);
    f.block(MATTE, color, [0., 0.12 + high / 2., 0.], [deep, high, long], if near { 0.03 } else { 0. });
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
    });
    let turn = CLOSE + (z - a) / 2.;
    stepped(b, center, turn, FAR, |b, lod| {
        let Some(lot) = Lot::new(b) else { return };
        let post = tree_post(lod);
        for (i, (p, color)) in TREES.into_iter().enumerate() {
            // All of the island lies below the deck.
            post.sheltered(b, lot.on(on(p), LIFT), i as f64 * 0.7, color);
        }
    });
    stepped(b, center, turn, SMALL, |b, lod| {
        let Some(lot) = Lot::new(b) else { return };
        let [tub, stone] = [tub(lod), stone(lod)];
        for p in TUBS {
            tub.sheltered(b, lot.on(on(p), LIFT), 0., WHITE);
        }
        for (i, p) in STONES.into_iter().enumerate() {
            stone.sheltered(b, lot.on(on(p), LIFT), i as f64 * 1.1, WHITE);
        }
    });
}
/// A straight trunk and six limbs that rise from it at two heights. White, so that one shape
/// serves for all colours.
fn tree_post(lod: Lod) -> Arc<Made> {
    mesh_of("park tree of steel", lod, tree_form)
}
fn tree_form(f: &mut Form, near: bool) {
    f.rod(GLOSSY, WHITE, [0., -0.2, 0.], [0., 4.4, 0.], 0.11, if near { 12 } else { 6 });
    for i in 0..6 {
        let (s, c) = js::sin_cos(i as f64 * js::PI / 3.);
        let (low, r) = if i % 2 == 0 { (2.9, 1.15) } else { (3.3, 0.85) };
        let tip: P = [s * r, low + 0.95, c * r];
        f.rod(GLOSSY, WHITE, [0., low, 0.], tip, 0.055, if near { 8 } else { 5 });
    }
}
fn tub(lod: Lod) -> Arc<Made> {
    mesh_of("park tub", lod, tub_form)
}
fn tub_form(f: &mut Form, near: bool) {
    f.turned(MATTE, 0xaaa79f, [0., -0.1, 0.], &[(0.62, 0.), (0.7, 0.82), (0.6, 0.82), (0.6, 0.76)], if near { 20 } else { 10 });
    f.turned(MATTE, 0x4f6a35, [0., 0.64, 0.], &[(0.59, 0.), (0.55, 0.26), (0.3, 0.44), (0., 0.48)], if near { 12 } else { 7 });
}
fn stone(lod: Lod) -> Arc<Made> {
    mesh_of("park stone", lod, stone_form)
}
fn stone_form(f: &mut Form, near: bool) {
    let sides = if near { 18 } else { 9 };
    f.oval(MATTE, 0x8f908e, [0., -0.05, 0.], &[(0.42, 0.), (0.6, 0.2), (0.52, 0.42), (0.26, 0.53), (0., 0.55)], sides, 0.8);
}

#[cfg(test)]
mod tests {
    use super::super::super::form::FINISHES;
    use super::super::super::weathered::DRY;
    use super::super::viaduct::tests::{courses, flat};
    use super::*;
    use crate::course::Course;
    use crate::material::{Mat, Surfaces};
    use crate::scene::stations::lot::lot_ground;
    use crate::scene::subway_entrances::entrances;
    use crate::scene::verge::set_verge_land;

    /// Half of a pier with its paint, across the line.
    const PIER: f64 = 1.2;

    fn thing(key: Mat) -> bool {
        FINISHES.contains(&key) || DRY.iter().any(|d| d.1 == key)
    }
    /// Places of all but the paving, on open ground or with roads everywhere.
    fn built(c: &std::sync::Arc<Course>, level: f64, open: bool, build: fn(&Batch)) -> Vec<[f64; 3]> {
        set_verge_land(c, flat(level, if open { 9. } else { 0. }));
        let b = Batch::new(c, &Surfaces::open(), "under the viaduct");
        build(&b);
        let draws = b.finish().draws;
        assert!(draws.iter().all(|d| d.range.is_some_and(|r| r.far <= FAR && r.near < r.far)));
        let things = draws.iter().filter(|d| thing(d.material)).flat_map(|d| &d.instances);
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
    /// Snow lies on the train and the track in the grass, and not on what stands below a deck.
    #[test]
    fn the_decks_keep_the_snow_off() {
        use crate::scene::weather::WeatherEffects;
        let c = &courses("K4")[0];
        for (site, level, build, both) in [(&GOJAN, 9.9, gojan as fn(&Batch), true), (&CHANGDONG, 23., changdong as fn(&Batch), false)] {
            set_verge_land(c, flat(level, 9.));
            let kit = Surfaces::open();
            let b = Batch::new(c, &kit, "snow");
            build(&b);
            let snow = WeatherEffects { ground: [0., 1.], ..WeatherEffects::default() };
            snow.cover_ground(&kit, std::iter::empty(), None);
            let [mut open, mut below] = [0, 0];
            for draw in b.finish().draws.iter().filter(|d| thing(d.material)) {
                let white = kit.material(draw.material).weather.is_some();
                for i in &draw.instances {
                    let [x, _, z] = i.columns[3].map(f64::from);
                    // Everything at Gojan but the cabins is more than 17 m from the line.
                    let under = js::abs(site.local(x, z)[1]) < 6.;
                    assert_eq!(white, !under && !WEB_LOOK, "{:?} at {x} {z}", draw.material);
                    *if under { &mut below } else { &mut open } += 1;
                }
            }
            assert!(below > 0 && (open > 0) == both, "{open} {below}");
        }
    }
    /// The shapes from afar take the same room as those nearby, for much less.
    #[test]
    fn things_get_plainer_from_afar() {
        type Shape = fn(Lod) -> Arc<Made>;
        let park: [(&str, Shape); 7] = [
            ("track", |lod| track(0.762, PIECE, lod)),
            ("cab", |lod| car(true, lod)),
            ("car", |lod| car(false, lod)),
            ("cabin", |lod| cabin(12.2, CABINS[1].2, lod)),
            ("post", tree_post),
            ("tub", tub),
            ("stone", stone),
        ];
        for (name, shape) in park {
            let [near, mid] = [Lod::Near, Lod::Mid].map(shape);
            println!("{name} {} {}", near.triangles(), mid.triangles());
            assert!(mid.triangles() * 4 < near.triangles() * 3, "{name}");
            let ([low, high], [a, z]) = (near.bounds(), mid.bounds());
            // The steps stand 1.2 m out from the side of the car.
            let most: f64 = if name == "cab" { 1.3_f64 } else { 0.1_f64 };
            assert!((0_usize..3_usize).all(|k| js::abs(low[k] - a[k]) < most && js::abs(high[k] - z[k]) < most), "{name} {a:?} {z:?}");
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
