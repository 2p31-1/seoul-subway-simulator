//! What was placed after photographs beside the running line keeps clear of the masts, of
//! the cases and troughs on the shoulder and of the posts of the signals. The masts and the
//! cases are those that the section of the track draws there, not a rule about them.
use super::super::form::Made;
use super::super::lineside_kr::{self, Lineside};
use super::super::trackside_kr::{self, Trackside};
use super::super::{Batch, Lod};
use super::shared_ground;
use crate::course::Course;
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::{Mat, Surfaces, WEB_LOOK};
use crate::model::{Draw, Shape};
use crate::scene::line1_lineside::{draw_wall, lineside_walls};
use crate::scene::rail_signals::Mount;
use crate::scene::rail_signals::places::sites;
use crate::scene::season::turf;
use crate::scene::seoul_facades::load_seoul_trees;
use crate::scene::stations::bubal_arch::{arches, orange_arch};
use crate::scene::verge::{barrier, barriers};
use crate::scene::way::{common, outer_axis, track_section};
use crate::scene::wayside::cross_section;
use crate::seoul::city;
use crate::seoul::line1_lineside::{LINESIDE, SEEN_AGAIN};
use crate::seoul::network::{Database, make_departure};
use crate::seoul::noise_metro::SEEN;
use crate::seoul::trunk::Home;
use std::sync::Arc;

#[path = "masts_room_g.rs"]
mod g;

/// Metres along the course, to the side and above the rail.
type Point = [f64; 3];

/// The room that a mast, a case or a post takes.
struct Body {
    kind: String,
    mast: bool,
    low: Point,
    high: Point,
    /// The way its length runs, along the course and to the side, and the ends of it that way
    /// and across. A trough beside a road that draws away from the course lies askew, and the
    /// box from `low` to `high` is wider than it.
    along: [f64; 2],
    own: [[f64; 2]; 2],
}
impl Body {
    fn around(kind: String, mast: bool, points: &[Point]) -> Self {
        Self::askew(kind, mast, points, [1.0_f64, 0.0_f64])
    }
    /// One whose length runs along `along`, of length 1.
    fn askew(kind: String, mast: bool, points: &[Point], along: [f64; 2]) -> Self {
        let edge = |of: fn(f64, f64) -> f64, from: f64| [0, 1, 2].map(|k| points.iter().map(|p| p[k]).fold(from, of));
        let turned = |of: fn(f64, f64) -> f64, from: f64| [0, 1].map(|k| points.iter().map(|p| turn(*p, along)[k]).fold(from, of));
        let own = [turned(js::min, f64::INFINITY), turned(js::max, f64::NEG_INFINITY)];
        Self { kind, mast, low: edge(js::min, f64::INFINITY), high: edge(js::max, f64::NEG_INFINITY), along, own }
    }
    /// From a point. The thing lies within both boxes, so the farther of them counts, and a
    /// point inside the thing is at 0.
    fn away(&self, at: Point) -> f64 {
        let (p, [low, high]) = (turn(at, self.along), self.own);
        let [u, v] = [0, 1].map(|k| js::max(0.0_f64, js::max(low[k] - p[k], p[k] - high[k])));
        let up: f64 = js::max(0.0_f64, js::max(self.low[2] - at[2], at[2] - self.high[2]));
        js::max(self.gap(at, at), js::hypot(&[u, v, up]))
    }
    /// From the box between two corners, never more than from any point in that box.
    fn gap(&self, low: Point, high: Point) -> f64 {
        js::hypot(&[0, 1, 2].map(|k| js::max(0.0_f64, js::max(self.low[k] - high[k], low[k] - self.high[k]))))
    }
}

/// How far a point lies along a direction and across it.
fn turn([d, x, _]: Point, [u, v]: [f64; 2]) -> [f64; 2] {
    [d * u + x * v, x * u - d * v]
}
fn local(c: &Course, p: Vector3, near: f64) -> Point {
    let (d, x) = cross_section(c, p.x, p.z, near);
    [d, x, p.y - c.frame(d).y]
}
/// The masts, cases, troughs and signal posts of the section from `a` to `z`.
fn bodies(c: &Arc<Course>, kit: &Arc<Surfaces>, [a, z]: [f64; 2], near: f64) -> Vec<Body> {
    let cases = [Trackside::RelayCase, Trackside::JunctionBox, Trackside::Trough, Trackside::Railing]
        .map(|k| (format!("{k:?}"), trackside_kr::mesh(k, Lod::Mid)))
        .into_iter()
        .chain([Lineside::TallCase, Lineside::ShortCase].map(|k| (format!("{k:?}"), lineside_kr::mesh(k, Lod::Mid))));
    let cases: Vec<(String, Arc<Made>)> = cases.collect();
    let (mut out, mut shoes, mut posts): (Vec<Body>, Vec<Body>, Vec<Body>) = (vec![], vec![], vec![]);
    for draw in &track_section(c, kit, a, z).model.draws {
        let Shape::Standard(shape) = &draw.shape else { continue };
        let case = cases.iter().find(|(_, made)| made.has(shape));
        if case.is_none() && ![Mat::BASE, Mat::CEMENT, Mat::STEEL].contains(&draw.material) {
            continue;
        }
        for i in &draw.instances {
            let turn = i.matrix();
            let corners: Vec<Vector3> = shape.vertices.iter().map(|v| *v.p().apply_matrix4(turn)).collect();
            let points = || corners.iter().map(|p| local(c, *p, near)).collect::<Vec<Point>>();
            let body = |kind: &str, mast: bool| Body::around(kind.into(), mast, &points());
            if let Some((kind, _)) = case {
                // The length of these models is their X.
                let [p, q] = [-0.5_f64, 0.5_f64].map(|x| local(c, *v3(x, 0.0_f64, 0.0_f64).apply_matrix4(turn), near));
                let long: f64 = js::hypot(&[q[0] - p[0], q[1] - p[1]]);
                out.push(Body::askew(kind.clone(), false, &points(), [(q[0] - p[0]) / long, (q[1] - p[1]) / long]));
                continue;
            }
            let top: f64 = corners.iter().map(|p| p.y).fold(f64::NEG_INFINITY, js::max);
            let tall: f64 = top - corners.iter().map(|p| p.y).fold(f64::INFINITY, js::min);
            let shoe = draw.material == Mat::CEMENT;
            let sized = if shoe { (0.5_f64..2.0_f64).contains(&tall) } else { tall >= 5.0_f64 };
            if !sized {
                continue;
            }
            let found = body(if shoe { "concrete" } else { "mast" }, true);
            let slender = [0, 1].iter().all(|&k| found.high[k] - found.low[k] < 1.0_f64);
            if slender && shoe {
                shoes.push(found);
            } else if slender && found.low[2] < 1.5_f64 && found.high[2] > 6.0_f64 {
                let list = if draw.material == Mat::STEEL { &mut posts } else { &mut out };
                list.push(found);
            }
        }
    }
    // The round posts of the airport line are of steel, 9 mm above their concrete. Other
    // tall things of steel stand in none.
    posts.retain(|p| shoes.iter().any(|s| p.gap(s.low, s.high) < 0.02_f64));
    out.append(&mut posts);
    // Only the concrete that a mast stands in.
    shoes.retain(|s| out.iter().any(|m| m.mast && m.gap(s.low, s.high) < 0.02_f64));
    out.append(&mut shoes);
    for s in sites(c, a, z).iter().filter(|s| matches!(s.mount, Mount::Post | Mount::Ground)) {
        let foot = |by: f64, y: f64| [s.d + by, s.x + by, y];
        out.push(Body::around("signal".into(), false, &[foot(-0.12_f64, -0.4_f64), foot(0.12_f64, 2.0_f64)]));
    }
    out
}

/// The corners of everything drawn but the grass, which lies under all of it.
fn triangles(b: Batch, near: f64) -> Vec<[Point; 3]> {
    let (c, grass) = (b.course.clone(), turf(&b, Mat::STONE));
    let mut out = vec![];
    for draw in b.finish().draws.iter().filter(|r| r.material != grass) {
        let Shape::Standard(g) = &draw.shape else { continue };
        let order: Vec<usize> = if g.indices.is_empty() { (0..g.vertices.len()).collect() } else { g.indices.iter().map(|i| *i as usize).collect() };
        let mut take = |draw: &Draw, turn: Option<usize>| {
            let points: Vec<Point> = g
                .vertices
                .iter()
                .map(|v| {
                    let mut p = v.p();
                    if let Some(i) = turn {
                        p.apply_matrix4(draw.instances[i].matrix());
                    }
                    local(&c, p, near)
                })
                .collect();
            out.extend(order.chunks_exact(3).map(|t| [points[t[0]], points[t[1]], points[t[2]]]));
        };
        if draw.instances.is_empty() {
            take(draw, None);
        }
        for i in 0..draw.instances.len() {
            take(draw, Some(i));
        }
    }
    out
}
/// Whether a face between two corners is level and all under a body, which then stands on it: the
/// slab from the foot of the fence before Gulbongsan lies 16 mm under the concrete of the masts.
fn under(body: &Body, low: Point, high: Point) -> bool {
    const LEVEL: f64 = 0.001;
    high[2] - low[2] < LEVEL && high[2] <= body.low[2]
}
/// The least gap to one of the bodies, up to a metre.
fn nearest<'a>(all: &[[Point; 3]], bodies: &'a [Body]) -> Option<(f64, &'a Body)> {
    const STEP: f64 = 0.1;
    let mut best: Option<(f64, &Body)> = None;
    for [p, q, r] in all {
        let [low, high] = [js::min as fn(f64, f64) -> f64, js::max].map(|of| [0, 1, 2].map(|k| of(p[k], of(q[k], r[k]))));
        for body in bodies {
            let least = |best: &Option<(f64, &Body)>| best.map_or(1.0_f64, |b| b.0);
            if under(body, low, high) || body.gap(low, high) >= least(&best) {
                continue;
            }
            let long = [[p, q], [q, r], [r, p]].map(|[p, q]| js::hypot(&[p[0] - q[0], p[1] - q[1], p[2] - q[2]]));
            let n = js::max(1.0_f64, js::ceil(js::max_of(long) / STEP)) as usize;
            for i in 0..=n {
                for j in 0..=n - i {
                    let (u, v) = (i as f64 / n as f64, j as f64 / n as f64);
                    let at = [0, 1, 2].map(|k| p[k] + (q[k] - p[k]) * u + (r[k] - p[k]) * v);
                    let gap: f64 = body.away(at);
                    if gap < least(&best) {
                        best = Some((gap, body));
                    }
                }
            }
        }
    }
    best
}

struct Row {
    name: &'static str,
    lines: &'static [&'static str],
    /// The stretches of a course that have it.
    places: fn(&Course) -> Vec<[f64; 2]>,
    /// How far it goes on past the section that draws it.
    past: f64,
    draw: fn(&Batch, f64, f64),
}
/// `far` metres to either side of a station.
fn around(c: &Course, code: &str, far: f64) -> Vec<[f64; 2]> {
    c.stations.iter().filter(|s| s.stop.code == code && !s.absent).map(|s| [s.d - far, s.d + far]).collect()
}
/// The runs of the tables that have a style, and the drawing of them on their own side.
fn styled(c: &Course, style: &str) -> Vec<[f64; 2]> {
    barriers(c, 0.0_f64, c.length).iter().filter(|r| r.style == style).map(|r| [r.first - 1.0_f64, r.last + 1.0_f64]).collect()
}
fn draw_styled(b: &Batch, a: f64, z: f64, style: &str) {
    for run in barriers(&b.course, a, z).iter().filter(|r| r.style == style) {
        barrier(b, run, run.side, &|d| outer_axis(&b.course, d, run.side), None);
    }
}
const ROWS: [Row; 9] = [
    Row {
        name: "orange arches",
        lines: &["Kh"],
        places: |c| arches(c).into_iter().flatten().map(|s| [s.a - 12.0_f64, s.z + 12.0_f64]).collect(),
        past: 95.,
        draw: orange_arch,
    },
    Row {
        name: "plate girders",
        lines: &["K2"],
        places: |c| {
            let runs = barriers(c, 0.0_f64, c.length).into_iter().filter(|r| r.style == "plateGirder");
            runs.map(|r| [r.first - 1.0_f64, r.last + 1.0_f64]).collect()
        },
        past: 0.,
        draw: |b, a, z| {
            let c = &*b.course;
            for run in barriers(c, a, z).iter().filter(|r| r.style == "plateGirder") {
                for side in [-1.0_f64, 1.0_f64] {
                    barrier(b, run, side, &|d| outer_axis(c, d, side), None);
                }
            }
        },
    },
    Row {
        name: "tunnel fronts",
        lines: &["Kh", "K3", "K4", "Kf"],
        places: |c| {
            let mouths = c.track.zones.iter().map(|z| z[0]).filter(|d| super::portal_faced(c, *d));
            mouths.map(|d| [d - 31.0_f64, d + 31.0_f64]).collect()
        },
        past: 8.,
        draw: |b, a, z| super::portal_faces(b, a, z),
    },
    Row { name: "yard at Seobinggo", lines: &["Kc"], places: |c| around(c, "K112", 230.0_f64), past: 8., draw: super::seobinggo::beside_yard },
    Row {
        name: "wall north of Sungkyunkwan University",
        lines: &["K1S", "K1D"],
        places: |c| styled(c, "patchTall"),
        past: 0.,
        draw: |b, a, z| draw_styled(b, a, z, "patchTall"),
    },
    Row {
        name: "fence before the river at Yongdap",
        lines: &["K2S"],
        places: |c| styled(c, "greyFold"),
        past: 0.,
        draw: |b, a, z| draw_styled(b, a, z, "greyFold"),
    },
    Row {
        name: "walls of Namyeong and Singil",
        lines: &["K1", "K1D"],
        places: |c| {
            let walls = lineside_walls(c);
            let seen = walls.iter().filter(|w| (LINESIDE.len()..LINESIDE.len() + SEEN_AGAIN.len()).contains(&(w.seed as usize)) || w.style == "louvreCap");
            // A wing slopes down from a free end.
            seen.map(|w| [w.pins[0][0] - 10.0_f64, w.pins[w.pins.len() - 1][0] + 10.0_f64]).collect()
        },
        past: 9.,
        draw: |b, a, z| {
            let walls = lineside_walls(&b.course);
            for wall in walls.iter().filter(|w| (LINESIDE.len()..LINESIDE.len() + SEEN_AGAIN.len()).contains(&(w.seed as usize)) || w.style == "louvreCap") {
                draw_wall(b, &walls, wall, a, z);
            }
        },
    },
    Row {
        name: "plants between four roads",
        lines: &["K1", "K1S", "K1D"],
        places: |c| around(c, if c.line.code == "K1" { "159" } else { "P153" }, 260.0_f64),
        past: 2.,
        draw: super::four_roads::between_roads,
    },
    Row {
        name: "fence of the cuttings",
        lines: &["Kh"],
        places: |c| {
            const STEP: f64 = 10.;
            let mut out: Vec<[f64; 2]> = vec![];
            for d in js::upto(0.0_f64, c.length, STEP).filter(|d| super::cut_fenced(c, *d)) {
                match out.last_mut() {
                    Some(run) if d - run[1] < 1.5_f64 * STEP => run[1] = d + STEP,
                    _ => out.push([d - STEP, d + STEP]),
                }
            }
            out
        },
        past: 0.,
        draw: |b, a, z| {
            for side in [-1.0_f64, 1.0_f64] {
                super::cut_fence(b, a, z, side, &|d| outer_axis(&b.course, d, side));
            }
        },
    },
];

/// The course as trains run now and on the shared map, and off that map as well for the
/// line of the two arches, whose masts then stand elsewhere for each direction.
fn courses(data: &Arc<Database>, line: &str, dir: f64) -> Vec<Arc<Course>> {
    let mut out = shared_ground::courses(data, line, dir);
    if line == "Kh" && out.iter().all(|c| c.line.shared) {
        let start = if dir > 0.0_f64 { 0_usize } else { data.route(line).stops.len() - 1 };
        let (plan, tracks) = make_departure(data, line, start, dir, None, None, false);
        out.push(Arc::new(Course::new(&plan.line, dir, &tracks)));
    }
    out
}

/// The two arches of Bubal stay off the masts that the wires hang from, and so do the
/// girders, tunnel fronts, wagons, heaps, shrubs, walls and fences, which also leave the
/// cases alone.
#[test]
fn nothing_beside_the_line_stands_in_a_mast_or_a_case() {
    const SECTION: f64 = 60.;
    /// The masts nearest to a front are 5 cm from it.
    const LEAST: f64 = 0.02;
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let mut wrong: Vec<String> = vec![];
    SEEN.set(Some(true));
    for row in &ROWS {
        let (mut drawn, mut masts, mut others): (usize, usize, usize) = (0, 0, 0);
        for (line, dir) in row.lines.iter().flat_map(|line| [(*line, 1.0_f64), (*line, -1.0_f64)]) {
            for c in courses(&data, line, dir) {
                let shared = c.line.shared;
                for [first, last] in (row.places)(&c) {
                    let (mut a, end) = (js::max(first, 0.0_f64), js::min(last, c.length));
                    let mut best: Option<(f64, String)> = None;
                    while a < end - 0.01_f64 {
                        let z: f64 = js::min(a + SECTION, end);
                        // As `track_section` finds the course that the scenery is built on.
                        let home = Home::of(&c, a, z, common);
                        let [from, to] = home.span(a, z);
                        let host = &home.course;
                        let near: f64 = (from + to + row.past) / 2.0_f64;
                        let b = Batch::new(host, &kit, "");
                        (row.draw)(&b, from, to);
                        let things = triangles(b, near);
                        drawn += things.len();
                        a = z;
                        if things.is_empty() {
                            continue;
                        }
                        let round = [js::max(0.0_f64, from - 8.0_f64), js::min(host.length, to + row.past + 8.0_f64)];
                        let found = bodies(host, &kit, round, near);
                        masts += found.iter().filter(|m| m.mast).count();
                        others += found.iter().filter(|m| !m.mast).count();
                        if let Some((gap, body)) = nearest(&things, &found)
                            && best.as_ref().is_none_or(|b| gap < b.0)
                        {
                            best = Some((
                                gap,
                                format!("{} at {:.1}, {:.2}", body.kind, (body.low[0] + body.high[0]) / 2.0_f64, (body.low[1] + body.high[1]) / 2.0_f64),
                            ));
                        }
                    }
                    let text = best.as_ref().map_or("nothing within a metre".into(), |(gap, what)| format!("{gap:.2} m from a {what}"));
                    println!("{} {line} {dir:+} shared {shared}, {first:.0} to {last:.0}: {text}", row.name);
                    if best.is_some_and(|b| b.0 < LEAST) {
                        wrong.push(format!("{} {line} {dir:+} shared {shared}, {first:.0} to {last:.0}: {text}", row.name));
                    }
                }
            }
        }
        println!("{}: {drawn} triangles, {masts} parts of masts, {others} cases and posts", row.name);
        // Without these the row would say nothing. Some of them only the app has.
        if !WEB_LOOK && (drawn == 0 || masts == 0) {
            wrong.push(format!("{}: {drawn} triangles beside {masts} parts of masts", row.name));
        }
    }
    SEEN.set(None);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A trough at Geomam, 4.7 degrees askew, lies 23 cm from the kerb of the fence beside it, though the
/// box along the course around it reaches 1 cm into that. What does stand in it is still found.
#[test]
fn a_trough_askew_is_measured_as_it_lies() {
    /// Half the length and the width of the trough, and its height.
    const HALF: [f64; 2] = [1.5, 0.205];
    const TALL: f64 = 0.2;
    const LEAST: f64 = 0.02;
    let slope: f64 = js::hypot(&[1.0_f64, 0.0817_f64]);
    let along = [1.0_f64 / slope, 0.0817_f64 / slope];
    // From metres along the trough and across it.
    let at = |u: f64, v: f64, y: f64| -> Point { [u * along[0] - v * along[1], 24.0_f64 + u * along[1] + v * along[0], y] };
    let corners: Vec<Point> = [-1.0_f64, 1.0_f64]
        .into_iter()
        .flat_map(|s| [-1.0_f64, 1.0_f64].map(|t| (s * HALF[0], t * HALF[1])))
        .flat_map(|(u, v)| [0.0_f64, TALL].map(|y| at(u, v, y)))
        .collect();
    // An upright face between two places.
    let face = |[a, b]: [f64; 2], [u, v]: [f64; 2]| {
        let [p, q, r, s] = [at(a, b, 0.0_f64), at(u, v, 0.0_f64), at(u, v, 1.0_f64), at(a, b, 1.0_f64)];
        vec![[p, q, r], [p, r, s]]
    };
    let askew = [Body::askew("Trough".into(), false, &corners, along)];
    let straight = [Body::around("Trough".into(), false, &corners)];
    let gap = |face: &[[Point; 3]], bodies: &[Body]| nearest(face, bodies).map_or(1.0_f64, |b| b.0);
    let kerb = HALF[1] + 0.232_f64;
    let beside = face([-4.0_f64, kerb], [4.0_f64, kerb]);
    assert!(gap(&beside, &straight) < LEAST);
    assert!((gap(&beside, &askew) - 0.232_f64).abs() < 0.001_f64, "{}", gap(&beside, &askew));
    // Along it 3 cm inside, across its end, and only a corner of it.
    let inside = HALF[1] - 0.03_f64;
    let cut = face([-4.0_f64, inside], [4.0_f64, inside]);
    let end = face([HALF[0] - 0.05_f64, -1.0_f64], [HALF[0] - 0.05_f64, 1.0_f64]);
    let corner = face([HALF[0] - 0.2_f64, HALF[1] + 0.1_f64], [HALF[0] + 0.1_f64, HALF[1] - 0.2_f64]);
    for (name, face) in [("cut", cut), ("end", end), ("corner", corner)] {
        assert!(gap(&face, &askew) < LEAST, "{name}: {}", gap(&face, &askew));
    }
}

/// The slab that concrete stands on is no gap to it. One that cuts into the concrete still is, and
/// so is a level face beside it or a slope under it.
#[test]
fn a_slab_under_the_concrete_is_what_it_stands_on() {
    let base = [Body::around("concrete".into(), true, &[[0.0_f64, 2.4_f64, -0.494_f64], [0.66_f64, 3.02_f64, 0.454_f64]])];
    // From 2.6 to 2.99 m beside the track, at the heights of its two edges.
    let slab = |y: f64, z: f64| [[[-9.0_f64, 2.6_f64, y], [9.0_f64, 2.6_f64, y], [0.0_f64, 2.99_f64, z]]];
    assert!(nearest(&slab(-0.51_f64, -0.51_f64), &base).is_none());
    assert!(nearest(&slab(-0.45_f64, -0.45_f64), &base).is_some_and(|b| b.0 < 0.02_f64));
    assert!(nearest(&slab(-0.51_f64, -0.5_f64), &base).is_some_and(|b| b.0 < 0.02_f64));
}
