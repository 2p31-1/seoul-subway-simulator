//! Whether the things of `under.rs` rest on the floor and against the wall that
//! are drawn. The other tests hold them against the list of upright boxes. The
//! walls, their finishes and the paving are swept and are not in that list, so
//! here the triangles of the finished model are asked. The things that stand on
//! the platforms above the ground are details of the model, and their feet are
//! held against the floor in the same way. None of their parts may be inside a column
//! or a wall, and nothing may pass through a machine of a row.
use super::clear::{Drawn, drawn};
use super::overhead::{minus, tests as over, through};
use super::under::{APART, things};
use super::{PLACED, fit, open_metro, speakers, under_c, under_island, vending};
use crate::course::Course;
use crate::js;
use crate::material::{Mat, Surfaces, WEB_LOOK};
use crate::model::{Draw, Model, Shape, Topology};
use crate::scene::geometry::{Batch, BoxCall};
use crate::scene::lane_station::on_map;
use crate::scene::props::monitor_sites::Bank;
use crate::scene::station::Station;
use crate::scene::stations::nine_relief::relief_at;
use crate::scene::stations::platform_form::platform_form;
use crate::seoul::network::{Database, departure, seoul_network};
use std::cell::RefCell;
use std::collections::HashSet;
use std::sync::Arc;

type Point = [f64; 3];
/// A box of a thing. `at` is the wall behind its middle at the height of the
/// rail and `way` one metre from there onto the platform.
struct Part {
    at: Point,
    way: Point,
    /// From the wall to its back and to its front.
    out: [f64; 2],
    /// Its foot and its head above the rail.
    high: [f64; 2],
}
struct Thing {
    name: &'static str,
    floor: f64,
    parts: Vec<Part>,
}
thread_local! {
    static THINGS: RefCell<Vec<Thing>> = const { RefCell::new(vec![]) };
}
/// Called by `under::aside` for a thing that is left out of the model.
pub(super) fn note(b: &Batch, name: &'static str, [d, x, s, floor]: [f64; 4], out: f64, boxes: &[BoxCall]) {
    let part = |q: &BoxCall| {
        let [p, o] = [x, x + s].map(|x| b.coord(q.d, x, 0_f64)).map(|p| [p.x, p.y, p.z]);
        let (out, deep, tall) = ((q.x - x) * s, js::abs(q.w) / 2_f64, js::abs(q.h) / 2_f64);
        Part { at: p, way: minus(o, p), out: [out - deep, out + deep], high: [q.y - tall, q.y + tall] }
    };
    let upright = boxes.iter().filter(|q| q.rx == 0_f64 && q.ry == 0_f64 && q.rz == 0_f64);
    let mut parts: Vec<Part> = upright.map(part).collect();
    if parts.is_empty() {
        // An extinguisher or a round bin. All of these stand on the floor.
        parts.push(part(&BoxCall { key: Mat::PAINT, d, x: x + s * out, y: floor + 0.2_f64, w: 0.2, h: 0.4, l: 0.2, ry: 0., rx: 0., rz: 0. }));
    }
    THINGS.with_borrow_mut(|list| list.push(Thing { name, floor, parts }));
}

/// Gives the points of each part that is seen from close by, but for the shadows, and how
/// they are joined.
pub(super) fn bodies(model: &Model, wanted: impl Fn(&Draw) -> bool, mut take: impl FnMut(&Draw, &[u32], Vec<Point>)) {
    for draw in &model.draws {
        let far = draw.range.as_ref().is_some_and(|r| r.near > 0_f64);
        if far || !draw.visible || draw.topology != Topology::Triangles || draw.material == Mat::SHADOW || !wanted(draw) {
            continue;
        }
        let Shape::Standard(shape) = &draw.shape else { continue };
        let own: Vec<_> = shape.vertices.iter().map(|v| v.p()).collect();
        if draw.instances.is_empty() {
            take(draw, &shape.indices, own.iter().map(|p| [p.x, p.y, p.z]).collect());
        }
        for i in &draw.instances {
            let m = i.matrix();
            let moved = |p: &crate::geom::Vector3| {
                let mut p = *p;
                p.apply_matrix4(m);
                [p.x, p.y, p.z]
            };
            take(draw, &shape.indices, own.iter().map(moved).collect());
        }
    }
}
pub(super) fn triangles_of(model: &Model, wanted: impl Fn(&Draw) -> bool, mut take: impl FnMut(&Draw, [Point; 3])) {
    bodies(model, wanted, |draw, indices, list| {
        let count = if indices.is_empty() { list.len() } else { indices.len() };
        let at = |i: usize| list[if indices.is_empty() { i } else { indices[i] as usize }];
        (0..count / 3).for_each(|n| take(draw, [at(3 * n), at(3 * n + 1), at(3 * n + 2)]));
    });
}
/// The lowest and the highest of three numbers.
fn ends(t: &[Point; 3], k: usize) -> [f64; 2] {
    [js::min(t[0][k], js::min(t[1][k], t[2][k])), js::max(t[0][k], js::max(t[1][k], t[2][k]))]
}
/// Those within `REACH` of one of the places.
fn triangles(model: &Model, places: &[Point], wanted: impl Fn(&Draw) -> bool) -> Vec<[Point; 3]> {
    const REACH: f64 = 2.5;
    let near = |t: &[Point; 3]| {
        let ends: [[f64; 2]; 3] = std::array::from_fn(|k| ends(t, k));
        places.iter().any(|p| (0..3).all(|k| ends[k][0] < p[k] + REACH && ends[k][1] > p[k] - REACH))
    };
    let mut out = vec![];
    triangles_of(model, wanted, |_, t| out.extend(Some(t).filter(near)));
    out
}

/// Whether a draw belongs to a detail as `add_detail` makes them.
pub(super) fn detail(draw: &Draw) -> bool {
    draw.range.as_ref().is_some_and(|r| r.near == 0_f64 && r.far <= 30_f64)
}
/// The things of the platforms and where they are, at the height of the rail.
fn spots(station: &Drawn) -> Vec<(&'static str, Point)> {
    let c = &station.c;
    // The boxes of the machine at Gaehwa are not a detail, only its front is.
    let placed = station.things.iter().filter(|t| t.0 != "open machine");
    let spot = |&(name, d, x): &(&'static str, f64, f64)| {
        let p = c.place(d, x * c.layout_sign(d), 0_f64);
        (name, [p.x, p.y, p.z])
    };
    placed.map(spot).collect()
}
/// The thing that a detail with this middle belongs to.
fn owner(things: &[(&'static str, Point)], middle: Point) -> Option<(&'static str, Point)> {
    /// From a thing to the middle of its detail. The details of the columns are
    /// placed at the face of the shaft.
    const BESIDE: f64 = 0.8;
    let off = |p: Point| js::hypot(&[p[0] - middle[0], p[2] - middle[2]]);
    things.iter().copied().min_by(|p, q| off(p.1).total_cmp(&off(q.1))).filter(|t| off(t.1) < BESIDE)
}
/// Name and foot of each detail that belongs to a thing of the platforms: the
/// middle of its lowest points.
fn feet(model: &Model, station: &Drawn) -> Vec<(&'static str, Point)> {
    let things = spots(station);
    let mut found: Vec<(Point, Vec<Point>)> = vec![];
    triangles_of(model, detail, |draw, t| {
        let Some(middle) = draw.range.as_ref().map(|r| [r.center.x, r.center.y, r.center.z]) else { return };
        match found.iter_mut().find(|f| f.0 == middle) {
            Some(f) => f.1.extend(t),
            None => found.push((middle, t.to_vec())),
        }
    });
    /// What begins higher over the platform hangs, a beam or a seat may be near its foot.
    const HANGS: f64 = 1.5;
    let deck = station.c.line.train.floor - 0.026_f64;
    let foot = |(middle, points): (Point, Vec<Point>)| {
        let (name, at) = owner(&things, middle)?;
        let low = points.iter().map(|p| p[1]).fold(f64::INFINITY, js::min);
        if low - at[1] - deck > HANGS {
            return None;
        }
        let lowest: Vec<&Point> = points.iter().filter(|p| p[1] < low + 0.02_f64).collect();
        let mean = |k: usize| lowest.iter().map(|p| p[k]).sum::<f64>() / lowest.len() as f64;
        Some((name, [mean(0), low, mean(2)]))
    };
    found.into_iter().filter_map(foot).collect()
}
/// How far the floor is below a foot, or None for what hangs. The floor is asked
/// around the foot as well, where a plinth, a seat or the edge may be in the way,
/// and the one in the middle of the answers counts.
fn below(foot: Point, floor: &[[Point; 3]]) -> Option<f64> {
    const LOOK: f64 = 0.3;
    const AROUND: f64 = 0.45;
    let mut falls = [[0_f64, 0_f64], [AROUND, 0_f64], [-AROUND, 0_f64], [0_f64, AROUND], [0_f64, -AROUND]].map(|[x, z]| {
        let from = [foot[0] + x, foot[1] + LOOK, foot[2] + z];
        let hits = floor.iter().filter_map(|t| through(t, from, [0_f64, -1_f64, 0_f64])).filter(|t| *t > 0_f64);
        hits.fold(f64::INFINITY, js::min) - LOOK
    });
    falls.sort_by(f64::total_cmp);
    Some(falls[2]).filter(|fall| *fall < LOOK)
}
/// The foot of the upright box that a detail stands on, as the sill below the lines of a
/// door. The boxes are always drawn and no part of the detail.
fn carried(c: &Course, boxes: &[BoxCall], foot: Point) -> Option<Point> {
    const TOUCH: f64 = 0.005;
    boxes.iter().filter(|q| q.rx == 0_f64 && q.ry == 0_f64 && q.rz == 0_f64).find_map(|q| {
        let [p, u, v] = [[0_f64; 3], [1_f64, 0_f64, 0_f64], [0_f64, 1_f64, 0_f64]].map(|at| point(c, q, at));
        let [along, across] = [u, v].map(|e| (foot[0] - p[0]) * (e[0] - p[0]) + (foot[2] - p[2]) * (e[2] - p[2]));
        let tall = js::abs(q.h) / 2_f64;
        let on = js::abs(along) < js::abs(q.l) / 2_f64 && js::abs(across) < js::abs(q.w) / 2_f64 && js::abs(p[1] + tall - foot[1]) < TOUCH;
        on.then(|| [foot[0], p[1] - tall, foot[2]])
    })
}
/// Whether the middle of a part is inside a column or a wall. Outside there is room to
/// at least one side and half to the left and right of it, inside there is none, or only
/// along the wall.
pub(super) fn hidden(p: Point, tris: &[[Point; 3]]) -> bool {
    /// More than the thickest column or wall.
    const FREE: f64 = 0.6;
    /// Bands and collars lie over the shafts by less, and prints on them by as little.
    const SKIN: f64 = 0.02;
    let near = |t: &&[Point; 3]| (0..3).all(|k| ends(t, k)[0] < p[k] + FREE && ends(t, k)[1] > p[k] - FREE);
    let close: Vec<&[Point; 3]> = tris.iter().filter(near).collect();
    // Eight ways, and the eight between them: a quarter of the circle has to be free, whatever
    // the bearing of the line.
    [0_f64, js::PI / 8_f64].into_iter().all(|turn| {
        let free: [bool; 8] = std::array::from_fn(|k| {
            let a = k as f64 * js::PI / 4_f64 + turn;
            let way = [js::cos(a), 0_f64, js::sin(a)];
            !close.iter().any(|t| through(t, p, way).is_some_and(|t| t > SKIN && t < FREE))
        });
        !(0..8).any(|k| [7, 0, 1].iter().all(|o| free[(k + o) % 8]))
    })
}
/// How many details of the things on the surface platforms were looked at, and those with
/// more than a third of their parts inside something. The arm of a plate may end in its post.
fn buried(model: &Model, station: &Drawn, tris: &[[Point; 3]]) -> (usize, Vec<String>) {
    /// What hangs higher over the rail is a speaker at the same column.
    const HIGH: f64 = 3.;
    let ours = |name: &str| {
        let kind = name.rsplit(' ').next();
        !name.starts_with("under ")
            && name != "wall stop"
            && matches!(kind, Some("phone" | "stop" | "hydrant" | "bottle" | "basket" | "bin" | "pair" | "call" | "plate"))
    };
    let things = spots(station);
    let mut all: Vec<(&'static str, Point, [usize; 2])> = vec![];
    bodies(model, detail, |draw, _, points| {
        let Some(middle) = draw.range.as_ref().map(|r| [r.center.x, r.center.y, r.center.z]) else { return };
        let Some((name, at)) = owner(&things, middle).filter(|t| ours(t.0) && !points.is_empty()) else { return };
        if middle[1] - at[1] > HIGH && !name.ends_with("plate") {
            return;
        }
        let mean: Point = std::array::from_fn(|k| points.iter().map(|p| p[k]).sum::<f64>() / points.len() as f64);
        let inside = usize::from(hidden(mean, tris));
        match all.iter_mut().find(|f| f.1 == middle) {
            Some(f) => f.2 = [f.2[0] + 1, f.2[1] + inside],
            None => all.push((name, middle, [1, inside])),
        }
    });
    let wrong = all.iter().filter(|f| f.2[1] * 3 > f.2[0]);
    (all.len(), wrong.map(|(name, _, [of, inside])| format!("{inside} of {of} parts of the {name} are inside something")).collect())
}

fn near(a: f64, b: f64) -> bool {
    js::abs(a - b) < 0.001_f64
}
/// Every machine and store cupboard of `vendors`, `open_metro.rs`, `open_b.rs` and `arex.rs`,
/// whichever file it was placed by: the boxes tell them by their size. Those side by side
/// across an island are not in the list of boxes.
fn machines(station: &Drawn) -> Vec<BoxCall> {
    let floor = station.c.line.train.floor - 0.026_f64;
    let sized = |q: &&BoxCall| near(q.h, 1.84_f64) && (near(q.w, 0.78_f64) && near(q.l, 1.14_f64) || near(q.w, 1.1_f64) && near(q.l, 0.78_f64));
    let mut out: Vec<BoxCall> = station.boxes.iter().filter(sized).copied().collect();
    let one = |&[d, x]: &[f64; 2]| BoxCall { key: Mat::PAINT, d, x, y: floor + 0.93_f64, w: 1.02, h: 1.84, l: 0.76, ry: 0., rx: 0., rz: 0. };
    out.extend(station.across.iter().map(one));
    out
}
/// The point `u` along the line, `v` across it and `y` over the middle of a box.
fn point(c: &Course, q: &BoxCall, [u, v, y]: [f64; 3]) -> Point {
    let p = c.place(q.d + u, (q.x + v) * c.layout_sign(q.d), q.y + y);
    [p.x, p.y, p.z]
}
/// Lines through a machine from end to end and from back to front, short of its faces.
fn grid(c: &Course, q: &BoxCall) -> Vec<[Point; 2]> {
    /// As `FINISH` below.
    const SHORT: f64 = 0.055;
    let half = [q.l, q.w, q.h].map(|size| js::abs(size) / 2_f64 - SHORT);
    let at = |p: [f64; 3]| point(c, q, std::array::from_fn(|k| p[k] * half[k]));
    let mut out = vec![];
    for y in [-1_f64, -0.33_f64, 0.33_f64, 1_f64] {
        out.extend([-1_f64, 0_f64, 1_f64].map(|v| [at([-1_f64, v, y]), at([1_f64, v, y])]));
        out.extend([-1_f64, -0.5_f64, 0_f64, 0.5_f64, 1_f64].map(|u| [at([u, -1_f64, y]), at([u, 1_f64, y])]));
    }
    out
}
fn crossed(lines: &[[Point; 2]], tris: &[[Point; 3]]) -> bool {
    lines.iter().any(|&[p, q]| tris.iter().any(|t| through(t, p, minus(q, p)).is_some_and(|t| (0_f64..=1_f64).contains(&t))))
}
/// How far the floor beside a machine is below its foot. The next machine of the row or
/// the wall may take two of the four sides.
fn beneath(c: &Course, q: &BoxCall, floor: &[[Point; 3]]) -> f64 {
    const LOOK: f64 = 0.3;
    const BESIDE: f64 = 0.12;
    let (u, v) = (js::abs(q.l) / 2_f64 + BESIDE, js::abs(q.w) / 2_f64 + BESIDE);
    let mut falls = [[u, 0_f64], [-u, 0_f64], [0_f64, v], [0_f64, -v]].map(|[u, v]| {
        let from = point(c, q, [u, v, LOOK - js::abs(q.h) / 2_f64]);
        let hits = floor.iter().filter_map(|t| through(t, from, [0_f64, -1_f64, 0_f64])).filter(|t| *t > 0_f64);
        hits.fold(f64::INFINITY, js::min) - LOOK
    });
    falls.sort_by(f64::total_cmp);
    falls[1]
}
/// Paving and tactile blocks lie over the floor by less.
const PAVED: f64 = 0.03;

/// What is wrong with a thing. `walled` tells whether it has a wall behind it and
/// `leaning` whether that wall leans in.
fn faults(thing: &Thing, tris: &[[Point; 3]], walled: bool, leaning: bool) -> Vec<String> {
    /// Skirtings, bands and rails on the walls stand out by 5 cm at most. The rest
    /// is for the rounding of the vertices.
    const FINISH: f64 = 0.055;
    /// A wall that leans in has to end at the back of a thing.
    const LEAN: f64 = 0.005;
    /// Between a thing that hangs and its wall.
    const LOOSE: f64 = 0.05;
    let mut out = vec![];
    let Some(first) = thing.parts.first() else { return out };
    let front = thing.parts.iter().map(|p| p.out[1]).fold(f64::NEG_INFINITY, js::max) + 0.02_f64;
    // The surface nearest to the platform at a height, from the nominal wall.
    let wall = |part: &Part, y: f64| {
        let from = [part.at[0] + part.way[0] * front, part.at[1] + y, part.at[2] + part.way[2] * front];
        let away = [-part.way[0], 0_f64, -part.way[2]];
        tris.iter().filter_map(|t| through(t, from, away)).filter(|t| *t > 0_f64).map(|t| front - t).fold(f64::NEG_INFINITY, js::max)
    };
    let most = if leaning { LEAN } else { FINISH };
    let low = thing.parts.iter().map(|p| p.high[0]).fold(f64::INFINITY, js::min) - thing.floor;
    // The cabinets of Line 9 hang below the name boards.
    let hangs = low > 0.5_f64 || thing.name.ends_with("goods");
    if walled {
        for part in &thing.parts {
            let [foot, head] = part.high;
            // Over the paving, which lies on the floor and is no part of the wall.
            let first = if foot - thing.floor < PAVED { js::min(thing.floor + PAVED, head - 0.008_f64) } else { foot };
            for y in [first + 0.004_f64, (foot + head) / 2_f64, head - 0.004_f64] {
                let at = wall(part, y);
                if at > js::min(part.out[0] + most, part.out[1]) {
                    out.push(format!("{:.3} m of the wall is over its back at {:.2} m", at - part.out[0], y - thing.floor));
                }
            }
        }
        // The part nearest to the wall of what hangs there.
        if let Some(back) = thing.parts.iter().filter(|_| hangs).min_by(|p, q| p.out[0].total_cmp(&q.out[0])) {
            let [foot, head] = back.high;
            let gap = [foot + 0.004_f64, (foot + head) / 2_f64, head - 0.004_f64].map(|y| back.out[0] - wall(back, y)).into_iter().fold(f64::INFINITY, js::min);
            if gap > LOOSE {
                out.push(format!("hangs {gap:.3} m off the wall"));
            }
        }
    }
    if !hangs {
        let middle = (first.out[0] + first.out[1]) / 2_f64;
        // A line may run right along the joint of two slabs, so two more beside it are asked.
        let mut falls = [0_f64, 0.02_f64, -0.02_f64].map(|o| {
            let (x, z) = (first.way[0] * (middle + o) - first.way[2] * o, first.way[2] * (middle + o) + first.way[0] * o);
            let from = [first.at[0] + x, first.at[1] + thing.floor + 0.3_f64, first.at[2] + z];
            tris.iter().filter_map(|t| through(t, from, [0_f64, -1_f64, 0_f64])).filter(|t| *t > 0_f64).fold(f64::INFINITY, js::min)
        });
        falls.sort_by(f64::total_cmp);
        let fall = falls[1];
        if js::abs(fall - 0.3_f64) > PAVED {
            out.push(format!("the floor is {:.3} m below its foot", fall - 0.3_f64));
        }
    }
    out
}

/// Rows of `under.rs` that are not in a table.
const OWN: [(&str, &str); 5] = [("Kd", "K211"), ("Kd", "K272"), ("Ke", "A042"), ("Ki", "S16"), ("Ka", "I107")];
/// Those of `open_b.rs` and `at_a_post` on other lines than the ones below.
const OPEN: [(&str, &str); 6] = [("K2S", "211-2"), ("K6", "648"), ("K8", "821"), ("K9", "901"), ("Ki", "S12"), ("Km", "G100")];
/// Machines of the station files: `open_station.rs`, and `Core::machines` of `station.rs`.
const ROWS: [(&str, &str); 8] =
    [("Kc", "K112"), ("Kc", "K113"), ("Kc", "K115"), ("Kc", "K311"), ("Kc", "K313"), ("Kc", "K314"), ("Kc", "K315"), ("K4", "430")];
/// Lines with things of `open_b.rs` or `arex.rs` at most stations above the ground.
const LIGHT: [&str; 5] = ["Kb", "Ke", "Kj", "Kk", "Kp"];

#[test]
fn a_box_is_held_against_what_is_drawn() {
    let part = |out: [f64; 2], high: [f64; 2]| Part { at: [0_f64; 3], way: [1_f64, 0_f64, 0_f64], out, high };
    let thing = |out: [f64; 2], high: [f64; 2]| Thing { name: "box", floor: 1_f64, parts: vec![part(out, high)] };
    let floor = |y: f64| [[-9_f64, y, -9_f64], [9_f64, y, -9_f64], [0_f64, y, 9_f64]];
    // A wall that stands `foot` out at the floor and `head` two metres above it.
    let wall = |foot: f64, head: f64| [[foot, 1_f64, -9_f64], [foot, 1_f64, 9_f64], [2_f64 * head - foot, 5_f64, 0_f64]];
    let stands = thing([0.06_f64, 0.46_f64], [1_f64, 3_f64]);
    assert!(faults(&stands, &[floor(1_f64), wall(0_f64, 0.04_f64)], true, true).is_empty());
    assert_eq!(faults(&stands, &[floor(1_f64), wall(0_f64, 0.08_f64)], true, true).len(), 1);
    assert_eq!(faults(&stands, &[floor(0.9_f64), wall(0_f64, 0_f64)], true, false).len(), 1);
    let hangs = thing([0_f64, 0.1_f64], [2.1_f64, 2.6_f64]);
    assert!(faults(&hangs, &[wall(0_f64, 0_f64)], true, false).is_empty());
    assert_eq!(faults(&hangs, &[wall(-0.2_f64, -0.2_f64)], true, false).len(), 1);
}

#[test]
fn a_foot_is_held_against_the_floor() {
    // A floor, and a plinth 20 cm high that covers the foot.
    let square = |y: f64, half: f64| {
        let p = |x: f64, z: f64| [x * half, y, z * half];
        [[p(-1_f64, -1_f64), p(1_f64, -1_f64), p(1_f64, 1_f64)], [p(-1_f64, -1_f64), p(1_f64, 1_f64), p(-1_f64, 1_f64)]]
    };
    let floor = [square(0_f64, 5_f64), square(0.2_f64, 0.3_f64)].concat();
    let gap = |high: f64| below([0.01_f64, high, 0.02_f64], &floor);
    assert!(gap(0_f64).is_some_and(|gap| js::abs(gap) < 0.001_f64));
    assert!(gap(0.1_f64).is_some_and(|gap| gap > PAVED) && gap(-0.1_f64).is_some_and(|gap| gap < -PAVED));
    assert!(gap(0.9_f64).is_none());
}

/// Whatever the bearing of the line, what stands in the corner of two walls is not inside
/// them, and what stands between two walls is.
#[test]
fn a_corner_is_no_inside() {
    for i in 0..24 {
        let turn = f64::from(i) * js::PI / 48_f64;
        let at = |u: f64, v: f64, y: f64| [u * js::cos(turn) - v * js::sin(turn), y, u * js::sin(turn) + v * js::cos(turn)];
        let sheet = |[a, b]: [f64; 2], [p, q]: [f64; 2]| {
            [[at(a, b, 0_f64), at(p, q, 0_f64), at(p, q, 3_f64)], [at(a, b, 0_f64), at(p, q, 3_f64), at(a, b, 3_f64)]]
        };
        let corner = [sheet([0_f64, 0_f64], [5_f64, 0_f64]), sheet([0_f64, 0_f64], [0_f64, 5_f64])].concat();
        assert!(!hidden(at(0.2_f64, 0.2_f64, 1_f64), &corner), "{i}");
        let slit = [sheet([-5_f64, 0_f64], [5_f64, 0_f64]), sheet([-5_f64, 0.4_f64], [5_f64, 0.4_f64])].concat();
        assert!(hidden(at(0_f64, 0.2_f64, 1_f64), &slit), "{i}");
    }
}

/// A foot on a sill is held against the floor from the foot of the sill.
#[test]
fn a_sill_carries_what_stands_on_it() {
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let (plan, tracks) = departure(&db, "K1", 0, 1_f64, None, None);
    let c = Course::new(&plan.line, 1_f64, &tracks);
    let sill = BoxCall { key: Mat::BASE, d: c.stations[1].d, x: 4., y: 1.13, w: 0.2, h: 0.06, l: 0.9, ry: 0., rx: 0., rz: 0. };
    let on = |u: f64, y: f64| carried(&c, &[sill], point(&c, &sill, [u, 0.05, y])).map(|p| p[1]);
    let foot = point(&c, &sill, [0_f64, 0_f64, -0.03])[1];
    assert!(on(0.3_f64, 0.03).is_some_and(|y| js::abs(y - foot) < 0.001_f64));
    assert!(on(0.6_f64, 0.03).is_none() && on(0.3_f64, 0.05).is_none());
}

#[test]
fn a_part_inside_a_column_or_a_wall_is_found() {
    // Upright sheets from one place to another, and a square column 40 cm wide.
    let sheet = |[a, b]: [f64; 2], [p, q]: [f64; 2]| {
        let at = |x: f64, y: f64, z: f64| [x, y, z];
        [[at(a, 0_f64, b), at(p, 0_f64, q), at(p, 3_f64, q)], [at(a, 0_f64, b), at(p, 3_f64, q), at(a, 3_f64, b)]]
    };
    let ring = [[-0.2_f64, -0.2_f64], [0.2_f64, -0.2_f64], [0.2_f64, 0.2_f64], [-0.2_f64, 0.2_f64]];
    let column: Vec<[Point; 3]> = (0..4).flat_map(|k| sheet(ring[k], ring[(k + 1) % 4])).collect();
    assert!(hidden([0_f64, 1_f64, 0_f64], &column) && hidden([0.15_f64, 1_f64, 0.1_f64], &column));
    assert!(!hidden([0.21_f64, 1_f64, 0_f64], &column) && !hidden([0.19_f64, 1_f64, 0_f64], &column));
    let wall = [sheet([-0.1_f64, -5_f64], [-0.1_f64, 5_f64]), sheet([0.1_f64, -5_f64], [0.1_f64, 5_f64])].concat();
    assert!(hidden([0_f64, 1_f64, 0_f64], &wall) && !hidden([0.13_f64, 1_f64, 0_f64], &wall));
    let through = |z: f64| crossed(&[[[-1_f64, 1_f64, z], [1_f64, 1_f64, z]]], &column);
    assert!(through(0.1_f64) && !through(0.3_f64));
}

/// Draws every station of the lines that has a thing, once for each model that the
/// trains of the two directions see. `least`: stations, things of `under::aside`,
/// details that stand on the floor and machines. They are counted from the rows of the
/// tables: each station once, though many have a model for either direction, each thing
/// on one platform, and what shares a column once. `hung`: cameras, one for each station
/// that has any, columns with loudspeakers and banks of screens.
fn rest(lines: &[&str], least: [usize; 4], hung: [usize; 3]) -> usize {
    if WEB_LOOK {
        return 1_usize;
    }
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let kit = Surfaces::open();
    // The app has the trees before any station (`Grounds::new`).
    crate::scene::seoul_facades::load_seoul_trees(&kit);
    let (mut wrong, mut count, mut leant) = (vec![], [0_usize; 5], 0_usize);
    let mut above = [0_usize; 3];
    let mut seen = HashSet::new();
    for (&line, dir) in lines.iter().flat_map(|line| [(line, 1_f64), (line, -1_f64)]) {
        let start = if dir > 0_f64 { 0_usize } else { db.route(line).stops.len() - 1 };
        let (plan, tracks) = departure(&db, line, start, dir, None, None);
        let c = Arc::new(Course::new(&plan.line, dir, &tracks));
        // Only one island of the Macheon branch has a row of its own.
        let trunk = if line == "K5M" { "K5" } else { line };
        for st in c.stations.iter().filter(|st| !st.absent) {
            let code = st.stop.code.as_str();
            let here = (line, code);
            let island = under_island::ROWS.iter().any(|row| (row.0, row.1) == (trunk, code));
            let goods = line == "K9" && code.parse::<u32>().is_ok_and(|code| relief_at(code).is_some());
            let under = island || goods || !things(line, code).is_empty() || !under_c::walls(line, code).is_empty() || OWN.contains(&here);
            let sold = vending(line, code).is_some() || ROWS.contains(&here);
            // Each course has the screens at the head of its own trains.
            let watched = Bank::at(line, dir, code);
            let open = sold || fit(line, code).is_some() || !open_metro::things(line, code).is_empty() || OPEN.contains(&here);
            if !under && !open && !watched && speakers::row(line, code).is_none() && !(st.outside && LIGHT.contains(&line)) {
                continue;
            }
            // On the shared map most models are those of another direction or line.
            let model = on_map(&c, st).map_or_else(
                || (c.line.code.clone(), c.dir > 0_f64, st.index),
                |stand| (stand.home.course.line.code.clone(), stand.home.course.dir > 0_f64, stand.st.index),
            );
            if !seen.insert(model) && !watched {
                continue;
            }
            PLACED.with_borrow_mut(Vec::clear);
            THINGS.with_borrow_mut(Vec::clear);
            drop(over::taken());
            drop(drawn());
            APART.set(true);
            let station = Station::new(&c, &kit, st, &net);
            APART.set(false);
            let mut bad = |what: String| wrong.push(format!("{line} {dir:+} {code} {}: {what}", st.stop.name));
            let (number, faulty) = over::faults(&station.model, &over::taken());
            (0..3).for_each(|k| above[k] += number[k]);
            faulty.into_iter().for_each(&mut bad);
            let list = THINGS.take();
            let places: Vec<Point> = list.iter().filter_map(|t| t.parts.first().map(|p| [p.at[0], p.at[1] + t.floor + 1_f64, p.at[2]])).collect();
            let tris = triangles(&station.model, &places, |_| true);
            let leaning = platform_form(line, code).is_some_and(|form| form.leans.is_some());
            count[0] += 1_usize;
            // The post at Sindap has no wall behind it.
            let walled = !island && here != ("K2S", "211-2");
            for thing in &list {
                count[1] += 1_usize;
                leant += usize::from(leaning);
                for what in faults(thing, &tris, walled, leaning) {
                    bad(format!("{} {what}", thing.name));
                }
            }
            let Some(drawn) = drawn() else {
                bad("gave no list of its things".into());
                continue;
            };
            let (feet, rows) = (feet(&station.model, &drawn), machines(&drawn));
            let mut places: Vec<Point> = feet.iter().map(|f| f.1).collect();
            places.extend(rows.iter().map(|q| point(&drawn.c, q, [0_f64; 3])));
            let floor = triangles(&station.model, &places, |draw| !detail(draw));
            let (held, inside) = buried(&station.model, &drawn, &floor);
            count[4] += held;
            inside.into_iter().for_each(&mut bad);
            for q in &rows {
                count[3] += 1_usize;
                let at = q.d - drawn.st.d;
                let gap = beneath(&drawn.c, q, &floor);
                if js::abs(gap) > PAVED {
                    bad(format!("the floor is {gap:.3} m below the machine at {at:.1}"));
                }
                if crossed(&grid(&drawn.c, q), &floor) {
                    bad(format!("something passes through the machine at {at:.1}"));
                }
            }
            for (name, foot) in feet {
                let Some(mut gap) = below(foot, &floor) else { continue };
                count[2] += 1_usize;
                if js::abs(gap) > PAVED {
                    gap = carried(&drawn.c, &drawn.boxes, foot).and_then(|foot| below(foot, &floor)).unwrap_or(gap);
                }
                if js::abs(gap) > PAVED {
                    bad(format!("the floor is {gap:.3} m below the foot of the {name}"));
                }
            }
        }
    }
    println!(
        "{lines:?}: {} stations, {} things, {} details on the floor, {} machines, {} details at columns and walls",
        count[0], count[1], count[2], count[3], count[4]
    );
    // What stands on the floor is among the details that are held against the columns.
    let enough = count.iter().zip(least).all(|(count, least)| *count >= least) && count[4] >= least[2];
    assert!(enough, "{lines:?}: {count:?} of at least {least:?}");
    println!("{lines:?}: {} cameras, {} loudspeakers, {} banks of screens", above[0], above[1], above[2]);
    assert!((0..3).all(|k| above[k] >= hung[k]), "{lines:?}: {above:?} of at least {hung:?}");
    assert!(wrong.is_empty(), "{wrong:#?}");
    leant
}

// One test for each group of lines, so that they run at the same time.
#[test]
fn the_things_rest_on_line_1() {
    rest(&["K1"], [56, 9, 34, 73], [10, 1, 1]);
}
#[test]
fn the_things_rest_on_line_1_to_sinchang() {
    rest(&["K1S"], [66, 9, 42, 87], [7, 4, 1]);
}
#[test]
fn the_things_rest_on_the_expresses_of_line_1() {
    rest(&["K1D"], [41, 9, 25, 57], [5, 2, 1]);
}
#[test]
fn the_things_rest_on_the_gyeongui_and_gyeongchun_lines() {
    rest(&["Kc", "KcS", "KcN", "Kf"], [70, 0, 59, 91], [21, 5, 0]);
}
#[test]
fn the_things_rest_on_lines_2_8_and_9() {
    rest(&["K2", "K2S", "K2D", "K8", "K9"], [67, 95, 5, 13], [0, 0, 41]);
}
#[test]
fn the_things_rest_on_lines_3_and_4() {
    rest(&["K3", "K4", "Kh"], [63, 58, 12, 34], [11, 1, 9]);
}
#[test]
fn the_things_rest_on_lines_5_to_7() {
    let leant = rest(&["K5", "K5M", "K6", "K7"], [76, 117, 3, 3], [0, 0, 6]);
    assert!(leant > 0_usize, "nothing stands at a leaning wall");
}
#[test]
fn the_things_rest_on_incheon_1_suin_bundang_and_shinbundang() {
    rest(&["Ka", "Kd", "Kg"], [45, 50, 10, 13], [7, 4, 0]);
}
#[test]
fn the_things_rest_on_the_other_lines() {
    rest(&["Kb", "Ke", "Ki", "Kj", "Kk", "Km", "Ko", "KoS", "Kp"], [35, 6, 53, 2], [0, 0, 10]);
}
