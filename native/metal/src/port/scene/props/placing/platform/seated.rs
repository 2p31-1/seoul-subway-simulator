//! Whether the things of `under.rs` rest on the floor and against the wall that
//! are drawn. The other tests hold them against the list of upright boxes. The
//! walls, their finishes and the paving are swept and are not in that list, so
//! here the triangles of the finished model are asked.
use super::clear::drawn;
use super::under::{APART, things};
use super::{PLACED, under_c, under_island};
use crate::course::Course;
use crate::js;
use crate::material::{Mat, Surfaces, WEB_LOOK};
use crate::model::{Model, Shape, Topology};
use crate::scene::geometry::{Batch, BoxCall};
use crate::scene::station::Station;
use crate::scene::stations::platform_form::platform_form;
use crate::seoul::network::{Database, departure, seoul_network};
use std::cell::RefCell;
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
/// Called by `under::draw` for a thing that is left out of the model.
pub(super) fn note(b: &Batch, name: &'static str, [x, s, floor]: [f64; 3], boxes: &[BoxCall]) {
    let part = |q: &BoxCall| {
        let [p, o] = [x, x + s].map(|x| b.coord(q.d, x, 0_f64)).map(|p| [p.x, p.y, p.z]);
        let (out, deep, tall) = ((q.x - x) * s, js::abs(q.w) / 2_f64, js::abs(q.h) / 2_f64);
        Part { at: p, way: minus(o, p), out: [out - deep, out + deep], high: [q.y - tall, q.y + tall] }
    };
    let upright = boxes.iter().filter(|q| q.rx == 0_f64 && q.ry == 0_f64 && q.rz == 0_f64);
    let parts = upright.map(part).collect();
    THINGS.with_borrow_mut(|list| list.push(Thing { name, floor, parts }));
}

fn minus(p: Point, q: Point) -> Point {
    std::array::from_fn(|k| p[k] - q[k])
}
fn dot(p: Point, q: Point) -> f64 {
    p[0] * q[0] + p[1] * q[1] + p[2] * q[2]
}
fn cross(p: Point, q: Point) -> Point {
    [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]]
}
/// How far along `way` a line from `from` goes through a triangle, seen from either side.
fn through([a, b, c]: &[Point; 3], from: Point, way: Point) -> Option<f64> {
    let (e, g) = (minus(*b, *a), minus(*c, *a));
    let p = cross(way, g);
    let det = dot(e, p);
    if js::abs(det) < 1e-9_f64 {
        return None;
    }
    let t = minus(from, *a);
    let u = dot(t, p) / det;
    let q = cross(t, e);
    let v = dot(way, q) / det;
    (u >= 0_f64 && v >= 0_f64 && u + v <= 1_f64).then(|| dot(g, q) / det)
}
/// The triangles seen from close by within `REACH` of one of the places.
fn triangles(model: &Model, places: &[Point]) -> Vec<[Point; 3]> {
    const REACH: f64 = 2.5;
    let near = |t: &[Point; 3]| {
        let ends: [[f64; 2]; 3] = std::array::from_fn(|k| [js::min(t[0][k], js::min(t[1][k], t[2][k])), js::max(t[0][k], js::max(t[1][k], t[2][k]))]);
        places.iter().any(|p| (0..3).all(|k| ends[k][0] < p[k] + REACH && ends[k][1] > p[k] - REACH))
    };
    let mut out = vec![];
    for draw in &model.draws {
        let far = draw.range.as_ref().is_some_and(|r| r.near > 0_f64);
        if far || !draw.visible || draw.topology != Topology::Triangles || draw.material == Mat::SHADOW {
            continue;
        }
        let Shape::Standard(shape) = &draw.shape else { continue };
        let own: Vec<_> = shape.vertices.iter().map(|v| v.p()).collect();
        let count = if shape.indices.is_empty() { own.len() } else { shape.indices.len() };
        let mut add = |list: &[Point]| {
            let at = |i: usize| list[if shape.indices.is_empty() { i } else { shape.indices[i] as usize }];
            out.extend((0..count / 3).map(|n| [at(3 * n), at(3 * n + 1), at(3 * n + 2)]).filter(near));
        };
        if draw.instances.is_empty() {
            add(&own.iter().map(|p| [p.x, p.y, p.z]).collect::<Vec<_>>());
        }
        for i in &draw.instances {
            let m = i.matrix();
            let moved = |p: &crate::geom::Vector3| {
                let mut p = *p;
                p.apply_matrix4(m);
                [p.x, p.y, p.z]
            };
            add(&own.iter().map(moved).collect::<Vec<_>>());
        }
    }
    out
}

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
    /// Paving and tactile blocks lie over the floor by less.
    const PAVED: f64 = 0.03;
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
    if walled {
        for part in &thing.parts {
            let [foot, head] = part.high;
            for y in [foot + 0.004_f64, (foot + head) / 2_f64, head - 0.004_f64] {
                let at = wall(part, y);
                if at > js::min(part.out[0] + most, part.out[1]) {
                    out.push(format!("{:.3} m of the wall is over its back at {:.2} m", at - part.out[0], y - thing.floor));
                }
            }
        }
        // The part nearest to the wall of what hangs there.
        if let Some(back) = thing.parts.iter().filter(|_| low > 0.5_f64).min_by(|p, q| p.out[0].total_cmp(&q.out[0])) {
            let [foot, head] = back.high;
            let gap = [foot + 0.004_f64, (foot + head) / 2_f64, head - 0.004_f64].map(|y| back.out[0] - wall(back, y)).into_iter().fold(f64::INFINITY, js::min);
            if gap > LOOSE {
                out.push(format!("hangs {gap:.3} m off the wall"));
            }
        }
    }
    if low < 0.5_f64 {
        let middle = (first.out[0] + first.out[1]) / 2_f64;
        let from = [first.at[0] + first.way[0] * middle, first.at[1] + thing.floor + 0.3_f64, first.at[2] + first.way[2] * middle];
        let fall = tris.iter().filter_map(|t| through(t, from, [0_f64, -1_f64, 0_f64])).filter(|t| *t > 0_f64).fold(f64::INFINITY, js::min);
        if js::abs(fall - 0.3_f64) > PAVED {
            out.push(format!("the floor is {:.3} m below its foot", fall - 0.3_f64));
        }
    }
    out
}

/// The lines whose stations have a row in one of the tables.
const LINES: [&str; 21] =
    ["K1", "K1S", "K1D", "K2", "K2S", "K2D", "K3", "K4", "K5", "K5M", "K6", "K7", "K8", "K9", "Ka", "Kd", "Ke", "Kg", "Ki", "Ko", "KoS"];
/// Rows of `under.rs` that are not in a table.
const OWN: [(&str, &str); 4] = [("Kd", "K211"), ("Ke", "A042"), ("Ki", "S16"), ("Ka", "I107")];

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
fn the_things_rest_on_the_floor_and_the_wall() {
    if WEB_LOOK {
        return;
    }
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let net = seoul_network(&db);
    let kit = Surfaces::open();
    // The app has the trees before any station (`Grounds::new`).
    crate::scene::seoul_facades::load_seoul_trees(&kit);
    let (mut wrong, mut stations, mut looked, mut leant) = (vec![], 0_usize, 0_usize, 0_usize);
    for line in LINES {
        let (plan, tracks) = departure(&db, line, 0_usize, 1_f64, None, None);
        let c = Arc::new(Course::new(&plan.line, 1_f64, &tracks));
        // Only one island of the Macheon branch has a row of its own.
        let trunk = if line == "K5M" { "K5" } else { line };
        for st in c.stations.iter().filter(|st| !st.absent) {
            let code = st.stop.code.as_str();
            let island = under_island::ROWS.iter().any(|row| (row.0, row.1) == (trunk, code));
            if !island && things(line, code).is_empty() && under_c::walls(line, code).is_empty() && !OWN.contains(&(line, code)) {
                continue;
            }
            PLACED.with_borrow_mut(Vec::clear);
            THINGS.with_borrow_mut(Vec::clear);
            drop(drawn());
            APART.set(true);
            let station = Station::new(&c, &kit, st, &net);
            APART.set(false);
            drop(drawn());
            let list = THINGS.take();
            let places: Vec<Point> = list.iter().filter_map(|t| t.parts.first().map(|p| [p.at[0], p.at[1] + t.floor + 1_f64, p.at[2]])).collect();
            let tris = triangles(&station.model, &places);
            let leaning = platform_form(line, code).is_some_and(|form| form.leans.is_some());
            stations += 1_usize;
            for thing in &list {
                looked += 1_usize;
                leant += usize::from(leaning);
                for what in faults(thing, &tris, !island, leaning) {
                    wrong.push(format!("{line} {code} {}: {} {what}", st.stop.name, thing.name));
                }
            }
        }
    }
    println!("{stations} stations, {looked} things");
    assert!(stations > 150_usize && looked > 300_usize && leant > 0_usize, "{stations} stations, {looked} things, {leant} at a leaning wall");
    assert!(wrong.is_empty(), "{wrong:#?}");
}
