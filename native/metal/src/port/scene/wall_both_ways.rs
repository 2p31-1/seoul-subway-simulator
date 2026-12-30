//! The walls beside the line, seen by the trains out and by those back. Everything on
//! them is counted from the end that a train down the line meets first.
use super::acoustic_wall::{Reach, bays_of, sheets_of};
use super::geometry::Batch;
use super::verge::{Barrier, barrier};
use super::wayside::cross_section;
use crate::course::Course;
use crate::material::{Mat, Surfaces, WEB_LOOK};
use crate::model::Shape;
use crate::seoul::city;
use crate::seoul::network::{Database, departure};
use std::sync::Arc;

/// A wall past Jeongok, from the stop of a train down the line. Its length is no whole number
/// of bays, pickets, waves or loops.
const ENDS: [f64; 2] = [100.3, 161.6];

struct Side {
    course: Arc<Course>,
    first: f64,
    last: f64,
    side: f64,
}
/// `out` is the course down the line, on which the place of the wall is counted. The trains back
/// stop elsewhere along the line, so theirs is the point across from it.
fn side(data: &Arc<Database>, dir: f64, out: Option<&Side>) -> Side {
    let start = if dir > 0.0_f64 { 0 } else { data.route("K1").stops.len() - 1 };
    let (plan, tracks) = departure(data, "K1", start, dir, None, None);
    let course = Arc::new(Course::new(&plan.line, dir, &tracks));
    let at: f64 = course.stations.iter().find(|s| s.stop.name == "전곡").unwrap().d;
    let from: f64 = out.map_or(at + dir * ENDS[0], |out| {
        let p = out.course.frame(out.first);
        cross_section(&course, p.x, p.z, at + dir * ENDS[0]).0
    });
    let [p, q] = [from, from + dir * (ENDS[1] - ENDS[0])];
    let (first, last): (f64, f64) = (p.min(q), p.max(q));
    // The right of someone who looks down the line.
    let side: f64 = dir * course.layout_sign((first + last) / 2.0_f64);
    Side { course, first, last, side }
}
/// Material, metres from the end down the line, metres above the rail, and the place in
/// the texture along the wall.
type Point = (Mat, f64, f64, f64);
fn points(b: Batch, s: &Side) -> (usize, Vec<Point>) {
    let c = &*s.course;
    let model = b.finish();
    let mut out: Vec<Point> = vec![];
    for draw in model.draws.iter().filter(|r| r.instances.is_empty()) {
        let Shape::Standard(g) = &draw.shape else { continue };
        for v in &g.vertices {
            let [x, y, z] = v.position.map(f64::from);
            let mut d: f64 = (s.first + s.last) / 2.0_f64;
            for _ in 0..6 {
                let p = c.frame(d);
                d += (x - p.x) * p.dx + (z - p.z) * p.dz;
            }
            let along: f64 = if c.dir > 0.0_f64 { d - s.first } else { s.last - d };
            out.push((draw.material, along, y - c.frame(d).y, f64::from(v.uv[1])));
        }
    }
    (model.draws.len(), out)
}
/// How many of `these` have none of `those` at their place, with the same texture where
/// `drawn` says that the material has one along the wall.
fn alone(these: &[Point], those: &[Point], drawn: impl Fn(Mat) -> bool) -> usize {
    let same = |p: &Point, q: &Point| {
        p.0 == q.0 && (p.1 - q.1).abs() < 0.03_f64 && (p.2 - q.2).abs() < 0.03_f64 && (!drawn(p.0) || (p.3 - q.3).abs() < 0.03_f64)
    };
    these.iter().filter(|p| !those.iter().any(|q| same(p, q))).count()
}

/// The same metre of a wall has the same part of the texture, the same pickets and the same
/// loops of wire out and back, in full and in the form for far off. The web has them turned
/// round, so the default run only sees that the two are the same wall.
#[test]
fn a_wall_is_the_same_both_ways() {
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let out = side(&data, 1.0_f64, None);
    let back = side(&data, -1.0_f64, Some(&out));
    let ways = [out, back];
    let mut wrong: Vec<String> = vec![];
    let [here, there] = [ways[0].course.frame(ways[0].first), ways[1].course.frame(ways[1].last)];
    let gap: f64 = (here.x - there.x).hypot(here.z - there.z);
    if gap > 12.0_f64 {
        wrong.push(format!("{gap:.1} m between the two walls"));
    }
    let mut compare = |name: String, built: [(usize, Vec<Point>); 2], drawn: &dyn Fn(Mat) -> bool| {
        let [(n, out), (m, back)] = &built;
        let missing = [alone(out, back, drawn), alone(back, out, drawn)];
        println!("{name}: {n} and {m} draws, {} and {} points, {missing:?} alone", out.len(), back.len());
        if out.is_empty() || n != m || !WEB_LOOK && missing != [0_usize; 2] {
            wrong.push(format!("{name}: {n} and {m} draws, {} and {} points, {missing:?} alone", out.len(), back.len()));
        }
    };
    for style in ["grey", "sand", "mint", "greyTall"] {
        for plain in [false, true] {
            let built = ways.each_ref().map(|s| {
                let b = Batch::new(&s.course, &Surfaces::open(), "");
                let reach = Reach { first: s.first, last: s.last, step: [false; 2] };
                let axis = |_: f64| s.side * 5.0_f64;
                bays_of(&b, sheets_of(style).expect("sheets"), reach, [s.first, s.last], s.side, &axis, &|_| 0.0_f64, plain);
                points(b, s)
            });
            compare(format!("{style}, plain {plain}"), built, &|key| key != Mat::STEEL && key != Mat::CEMENT);
        }
    }
    for style in ["stoneRib", "tan", "ivyFence", "picketFence", "wireCoil", "waveRail"] {
        let built = ways.each_ref().map(|s| {
            let kit = Surfaces::open();
            super::open_concrete::load(&kit);
            let b = Batch::new(&s.course, &kit, "");
            let run = Barrier { first: s.first, last: s.last, side: s.side, style, a: s.first, z: s.last };
            let axis = |d: f64| super::way::outer_axis(&s.course, d, s.side);
            barrier(&b, &run, s.side, &axis, None);
            points(b, s)
        });
        // The slab and the plain steel go on beyond the wall and keep the count of the track.
        compare(style.into(), built, &|key| key != Mat::STEEL && key != Mat::CEMENT);
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
