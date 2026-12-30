//! Builds the sections of the track that have a wall, a fence or a railing of the tables and
//! asks where they are drawn. The other tests ask the tables and `stands_at` only, so a wall
//! that is not drawn, or not there, passes them.
use super::geometry::Batch;
use super::gyeongwon_river::gyeongwon_crossings;
use super::ground_walls;
use super::guro_yard::wall_road_at;
use super::gyeongwon_yard::spur_beside;
use super::off_tracks::ROOM;
use super::open_concrete::OPEN;
use super::other_lines::line_beside;
use super::pieces::{Piece, pieces};
use super::props::placing::platform::ends_decks::opened;
use super::rail_signals::places::rails;
use super::rail_signals::plan_head;
use super::road_rail::level_openings;
use super::seongsu::{Screen, screen_at};
use super::seoul_facades::load_seoul_trees;
use super::stations::chowol_viaduct::{tower_line, tower_sites};
use super::stations::neighbour::open_parts;
use super::verge::{Barrier, barriers, open_fence, room_beyond, route_barriers, stands_at, stands_beside};
use super::way::{common, outer_axis, track_section};
use super::wayside::post_position;
use super::wayside_plan::{Control, MarkerKind, SignalRole, WaysidePlan, WaysideSite};
use super::yeongdeungpo::{outer_line, outer_runs};
use crate::course::{Course, Frame, Platform};
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::{Mat, Surfaces, WEB_LOOK, mat};
use crate::model::{Model, Shape};
use crate::seoul::city;
use crate::seoul::map::own_decks;
use crate::seoul::network::{Database, ROUTES, departure};
use crate::seoul::noise::SECTIONS;
use crate::seoul::trunk::Home;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, LazyLock};

static DATA: LazyLock<Arc<Database>> = LazyLock::new(|| Database::read(&city::read("data/seoul.json").unwrap()).unwrap());
/// Length of the sections that the world builds.
const SECTION: f64 = 60.0;
/// How far from its place in the table a wall may be drawn.
const OFF: f64 = 0.2;
/// Two walls this close to each other on one side are one wall too many.
const PAIR: f64 = 1.0;
/// Above the rail: where a train would meet a thing beside the track.
const BODY: [f64; 2] = [0.4, 3.5];

/// A line in a cross section, `x` to the right of the course and `y` above the rail.
#[derive(Clone, Copy)]
struct Line {
    /// Which piece it is a part of.
    piece: usize,
    from: [f64; 2],
    to: [f64; 2],
    material: Mat,
    /// A swept wall, or a box as long as a piece of one.
    long: bool,
}
impl Line {
    /// Its lowest and highest point between two places. None if it lies elsewhere.
    fn within(&self, [left, right]: [f64; 2]) -> Option<[f64; 2]> {
        let ([p, a], [q, b]) = if self.from[0] <= self.to[0] { (self.from, self.to) } else { (self.to, self.from) };
        if q < left || p > right {
            return None;
        }
        if q - p < 1e-6_f64 {
            return Some([a.min(b), a.max(b)]);
        }
        let at = |x: f64| a + (b - a) * (x.clamp(p, q) - p) / (q - p);
        let (u, v) = (at(left), at(right));
        Some([u.min(v), u.max(v)])
    }
}
/// Along the track from the frame, to the right of the course and above the rail.
fn place(f: &Frame, sign: f64, p: &Vector3) -> [f64; 3] {
    let (x, z) = (p.x - f.x, p.z - f.z);
    [x * f.dx + z * f.dz, f.flat(z * f.dx - x * f.dz) * sign, p.y - f.y]
}
/// All but the plants, the shadows and the forms for far off. A tree or a bush in the place of a
/// wall must not pass for it. The creeper of the tables is a wall and stays.
fn solid(model: &Model) -> Vec<Piece<'_>> {
    const PLANTS: [Mat; 12] = [
        mat("Seoul foliage"),
        mat("Seoul bark"),
        mat("blade"),
        mat("Gyeongwon ivy"),
        super::flora::WEEDS,
        super::avenue_trees::LEAVES,
        super::avenue_trees::NEEDLES,
        super::avenue_trees::TWIGS,
        super::avenue_trees::WOOD,
        super::clipped_leaves::LEAVES,
        super::clipped_leaves::NEEDLES,
        Mat::SHADOW,
    ];
    let far = |p: &Piece| p.draw.range.as_ref().is_some_and(|r| r.near > 0.0_f64);
    pieces(model).into_iter().filter(|p| p.draw.visible && !far(p) && !PLANTS.contains(&p.draw.material)).collect()
}
/// What the plane across the track at `d` cuts, up to 60 m to either side.
fn cut(c: &Course, all: &[Piece], d: f64) -> Vec<Line> {
    // The walls beyond the side tracks of the map stand some 30 m out.
    const WIDE: f64 = 60.0;
    let (f, sign) = (c.frame(d), c.layout_sign(d));
    let mut out: Vec<Line> = vec![];
    for (piece, p) in all.iter().enumerate() {
        let along = |q: &Vector3| (q.x - f.x) * f.dx + (q.z - f.z) * f.dz;
        let reach = p.points.iter().map(along).fold([f64::INFINITY, f64::NEG_INFINITY], |[a, z], t| [a.min(t), z.max(t)]);
        if reach[0] > 0.0_f64 || reach[1] < 0.0_f64 {
            continue;
        }
        let long: bool = p.origin.is_none() || span(p) >= 2.0_f64;
        for t in p.triangles() {
            let at = [along(&t[0]), along(&t[1]), along(&t[2])];
            if at.iter().all(|t| *t >= 0.0_f64) || at.iter().all(|t| *t < 0.0_f64) {
                continue;
            }
            let mut ends: Vec<[f64; 2]> = vec![];
            for (i, j) in [(0_usize, 1_usize), (1_usize, 2_usize), (2_usize, 0_usize)] {
                if (at[i] < 0.0_f64) == (at[j] < 0.0_f64) {
                    continue;
                }
                let k: f64 = at[i] / (at[i] - at[j]);
                let ([_, x, y], [_, u, v]) = (place(&f, sign, &t[i]), place(&f, sign, &t[j]));
                ends.push([x + (u - x) * k, y + (v - y) * k]);
            }
            let &[from, to] = ends.as_slice() else { continue };
            if from[0].abs().min(to[0].abs()) < WIDE {
                out.push(Line { piece, from, to, material: p.draw.material, long });
            }
        }
    }
    out
}
/// How long a piece is on the map.
fn span(p: &Piece) -> f64 {
    let wide = |k: fn(&Vector3) -> f64| {
        let [low, high] = p.points.iter().map(k).fold([f64::INFINITY, f64::NEG_INFINITY], |[a, z], v| [a.min(v), z.max(v)]);
        high - low
    };
    wide(|q| q.x).hypot(wide(|q| q.z))
}
/// The upright faces of concrete: how far to the right, the foot and the top. The two triangles
/// of a face are cut apart, so what lies at one place of one piece counts together.
fn faces(lines: &[Line]) -> Vec<[f64; 3]> {
    const CONCRETE: [Mat; 3] = [Mat::CEMENT, Mat::COLUMN, OPEN];
    const HIGH: f64 = 0.7;
    let upright = |l: &&Line| l.long && CONCRETE.contains(&l.material) && (l.from[0] - l.to[0]).abs() < 0.02_f64;
    let all: Vec<&Line> = lines.iter().filter(upright).collect();
    let mut out: Vec<[f64; 3]> = vec![];
    for l in &all {
        let same = all.iter().filter(|o| o.piece == l.piece && (o.from[0] - l.from[0]).abs() < 0.02_f64);
        let [low, high] =
            same.fold([f64::INFINITY, f64::NEG_INFINITY], |[a, z], o| [a.min(o.from[1]).min(o.to[1]), z.max(o.from[1]).max(o.to[1])]);
        if high - low >= HIGH {
            out.push([l.from[0], low, high]);
        }
    }
    out
}

/// Where a wall is meant to stand: its line, its lowest and highest point, and the road that it
/// stands beside.
#[derive(Clone, Copy)]
struct Spot {
    x: f64,
    reach: [f64; 2],
    outer: f64,
}
/// The yards draw the walls of the tables on lines of their own: at Seongsu beside the outer of the
/// four roads, south of Sindorim beside the outermost road of the yard. Everywhere else a wall
/// stands beside the outer road of the course.
fn spot(c: &Course, run: &Barrier, side: f64, d: f64) -> Spot {
    if let Some(Screen { x, reach, road, .. }) = screen_at(c, run, side, d) {
        return Spot { x, reach, outer: road };
    }
    let outer: f64 = wall_road_at(c, d, side).unwrap_or_else(|| outer_axis(c, d, side));
    let (x, reach) = stands_beside(c, run, side, d, outer);
    Spot { x, reach, outer }
}
/// The roads at `d` with the height of their rails. West of Seongsu the branch goes down until its
/// trains pass under the deck that carries the walls of the mains.
fn roads_at(c: &Course, run: &Barrier, side: f64, d: f64) -> Vec<[f64; 2]> {
    let four = screen_at(c, run, side, d).map(|s| s.roads);
    let level = |x: f64| {
        let near = four.iter().flatten().filter(|r| (r[0] - x).abs() < 1.0_f64);
        near.min_by(|p, q| (p[0] - x).abs().total_cmp(&(q[0] - x).abs())).map_or(0.0_f64, |r| r[1])
    };
    rails(c, d).into_iter().map(|x| [x, level(x)]).chain(four.iter().flatten().copied()).collect()
}
/// Where the masts of the wires stand on the map. Each kind has a base plate or a footing of one
/// size (`catenary.rs`), which comes up to 0.66 m above the rail. They stand between the track and
/// the wall and are no part of it.
fn masts(all: &[Piece]) -> Vec<[f64; 2]> {
    /// Across the track, up and along it, all with the mast in the middle.
    const FEET: [(Mat, [f64; 3]); 8] = [
        // The plate of the steel masts, and that of the portals of the airport line.
        (Mat::BASE, [0.62, 0.09, 0.6]),
        (Mat::BASE, [0.5, 0.05, 0.5]),
        // The tubes of a portal: on a deck, on the ground and their plate.
        (Mat::BASE, [0.56, 0.2, 0.6]),
        (Mat::CEMENT, [0.62, 0.93, 0.66]),
        (Mat::BASE, [0.53, 0.077, 0.57]),
        // A single post, whose footing goes deeper on Line 1, and its plate.
        (Mat::CEMENT, [0.596, 0.923, 0.635]),
        (Mat::CEMENT, [0.596, 1.253, 0.635]),
        (Mat::BASE, [0.51, 0.077, 0.55]),
    ];
    let foot = |p: &&Piece| {
        let kinds = || FEET.iter().filter(|(material, _)| p.draw.material == *material);
        let Some([x, _, z]) = p.origin.filter(|_| kinds().next().is_some()) else { return false };
        let [low, high] = p.levels();
        let wide: f64 = p.points.iter().map(|q| (q.x - x).hypot(q.z - z)).fold(0.0_f64, f64::max);
        let like = |[w, h, l]: [f64; 3]| (high - low - h).abs() < 0.002_f64 && (wide - w.hypot(l) / 2.0_f64).abs() < 0.005_f64;
        kinds().any(|(_, size)| like(*size))
    };
    all.iter().filter(foot).filter_map(|p| p.origin).map(|[x, _, z]| [x, z]).collect()
}
/// The post of a board or of a signal of the metro, where `wayside.rs` puts it, and how far its
/// parts have their middles from it, across the track and along it.
struct Post {
    d: f64,
    x: f64,
    reach: [f64; 2],
}
/// Those around `d`. They stand by a clearance of their own, nearer than any wall.
fn posts(c: &Course, d: f64) -> Vec<Post> {
    // A post stands up to 4.2 m from the distance of its board.
    let sites = WaysidePlan::of(c);
    let post = |s: &WaysideSite| match s {
        WaysideSite::Marker(m) => {
            let at: f64 = m.post.unwrap_or(m.d);
            let margin: f64 = if matches!(m.kind, MarkerKind::Metres { .. }) { 0.124 } else { 0.345 };
            // The stone of a curve is up to 3 m away.
            let long: f64 = if matches!(m.kind, MarkerKind::Curve { .. }) { 3.2 } else { 0.7 };
            post_position(c, at, false, margin, 2.12_f64, false).map(|x| Post { d: at, x, reach: [0.05, long] })
        }
        WaysideSite::Signal(h) if !plan_head::applies(c, h) => {
            let low = h.control == Control::Mixed || h.role == SignalRole::Route;
            let top: f64 = if h.role == SignalRole::Circuit { 1.88 } else if low { 2.74 } else { 3.8 };
            post_position(c, h.d, h.reverse, 0.231_f64, top, false).map(|x| Post { d: h.d, x, reach: [0.16, 0.8] })
        }
        _ => None,
    };
    sites.sites_in(d - 8.0_f64, d + 8.0_f64).iter().filter_map(post).collect()
}
/// Which of the small pieces belong to a mast or to such a post. They are neither the wall nor
/// too near the track because of it. No wall stands as close as 0.4 m to a mast.
fn aside(c: &Course, d: f64, all: &[Piece]) -> Vec<bool> {
    let (f, sign) = (c.frame(d), c.layout_sign(d));
    let (masts, posts) = (masts(all), posts(c, d));
    let of_one = |p: &Piece| {
        let Some([x, y, z]) = p.origin else { return false };
        let [t, at, _] = place(&f, sign, &v3(x, y, z));
        let post = |q: &Post| (at - q.x).abs() < q.reach[0] && (t - (q.d - d)).abs() < q.reach[1];
        (masts.iter().any(|[u, v]| (x - u).hypot(z - v) < 0.4_f64) || posts.iter().any(post)) && span(p) < 2.0_f64
    };
    all.iter().map(of_one).collect()
}

/// 초월과 곤지암 사이 사장교의 탑인 조각. 난간벽이 그 속으로 들어가므로 탑의 바깥 면은 둘째 벽이 아니다. 탑의
/// 가운데에 놓인 상자만 센다.
fn towers(c: &Course, d: f64, all: &[Piece]) -> Vec<bool> {
    let (f, sign) = (c.frame(d), c.layout_sign(d));
    let near: Vec<f64> = tower_sites(c).into_iter().filter(|t| (t - d).abs() < 4.0_f64).collect();
    let of_one = |p: &Piece| {
        let Some([x, y, z]) = p.origin.filter(|_| p.draw.material == Mat::CEMENT) else { return false };
        let [t, at, _] = place(&f, sign, &v3(x, y, z));
        near.iter().any(|site| (t - (site - d)).abs() < 0.05_f64 && [-1.0_f64, 1.0_f64].into_iter().any(|side| (at - tower_line(c, *site, side)).abs() < 0.05_f64))
    };
    all.iter().map(of_one).collect()
}
/// What is wrong with one wall in one cross section: the kind and the numbers.
type Fault = (&'static str, String);
fn look(c: &Course, run: &Barrier, side: f64, d: f64, all: &[Piece]) -> Vec<Fault> {
    look_at(c, run, side, d, spot(c, run, side, d), all)
}
/// The same for a wall whose place is given.
fn look_at(c: &Course, run: &Barrier, side: f64, d: f64, Spot { x, reach: [low, high], outer }: Spot, all: &[Piece]) -> Vec<Fault> {
    let mut out: Vec<Fault> = vec![];
    let aside = aside(c, d, all);
    let lines: Vec<Line> = cut(c, all, d).into_iter().filter(|l| !aside[l.piece]).collect();
    // The plinth may go deep into the bank, and a wall on a cutting begins above the rail.
    let foot: f64 = low.max(0.0_f64).min(high - 0.8_f64);
    // A wall that stops in the open is stepped down towards its end, and the head of some
    // leans in over the track.
    let share: f64 = if (d - run.first).min(run.last - d) < 9.0_f64 { 0.25 } else { 0.5 };
    let need: f64 = foot + (high - foot) * share;
    let top = |x: f64| lines.iter().filter_map(|l| l.within([x - OFF, x + OFF])).map(|r| r[1]).fold(f64::NEG_INFINITY, f64::max);
    let found: f64 = top(x);
    if found < need {
        // Where else within 1.5 m something is as high.
        let near = (-15_i32..=15_i32).map(|i| f64::from(i) * 0.1_f64).filter(|u| top(x + u) >= need);
        let near = near.min_by(|p, q| p.abs().total_cmp(&q.abs()));
        out.push(("not at its place", format!("{found:.2} m high at {x:.2}, not {need:.2}, the nearest {near:.1?} m aside")));
    }
    // The other side of the track has its own walls, and the dividers between two tracks theirs.
    let axes = roads_at(c, run, side, d);
    // Not what stands under a deck. The foot of a wall on a cutting is higher than a train is low.
    let least: f64 = low.min(BODY[0]);
    // From the roads whose trains reach the height `y`.
    let nearest = |x: f64, y: f64| {
        let there = axes.iter().filter(|[_, up]| (BODY[0]..BODY[1]).contains(&(y - up)));
        there.map(|[axis, _]| (axis - x).abs()).fold(f64::INFINITY, f64::min)
    };
    let beside = |x0: f64| side * (x0 - outer) > 0.0_f64 && (x0 - x).abs() < 1.5_f64;
    let mut close: f64 = f64::INFINITY;
    for l in lines.iter().filter(|l| l.long) {
        for i in 0_i32..=4_i32 {
            let k: f64 = f64::from(i) / 4.0_f64;
            let [p, y] = [0_usize, 1_usize].map(|j| l.from[j] + (l.to[j] - l.from[j]) * k);
            if beside(p) && y > least {
                close = close.min(nearest(p, y));
            }
        }
    }
    let (f, sign) = (c.frame(d), c.layout_sign(d));
    // Its posts and heads are boxes that the plane may miss.
    for (p, _) in all.iter().zip(&aside).filter(|(_, aside)| !**aside) {
        let Some([ox, oy, oz]) = p.origin else { continue };
        let [t, at, _] = place(&f, sign, &v3(ox, oy, oz));
        if t.abs() > 2.0_f64 || (at - x).abs() > 0.6_f64 || p.points.len() > 24_usize {
            continue;
        }
        for [_, q, y] in p.points.iter().map(|q| place(&f, sign, q)) {
            if beside(q) && y > least {
                close = close.min(nearest(q, y));
            }
        }
    }
    // The points are 32-bit numbers and the plane is flat, so a centimetre is no fault.
    if close < ROOM - 0.01_f64 {
        out.push(("in the way of a train", format!("{close:.2} m from a track, the wall at {x:.2}")));
    }
    // A second wall. One that a closed wall before it hides from the trains does not count.
    let hidden = |[p, y]: [f64; 2]| side * (p - x) > 0.0_f64 && y <= high && !open_fence(run.style);
    // The plain retaining wall gives way within a metre from the middle of one to the middle of the
    // other (`ground_walls.rs`), so it is asked by its middle too, and not by the face on this side.
    let plain: f64 = ground_walls::foot(c, d, 0_usize, own_decks(c, d), side);
    let apart: bool = (plain - x).abs() >= PAIR && ground_walls::stands(c, d, 0_usize, side);
    // 위를 건너는 다른 노선의 상판(검암의 인천2호선)은 벽이 아니다. 밑면이 이 벽보다도, 열차보다도 높은 면만 뺀다.
    let overhead: f64 = high.max(BODY[1]);
    let second = |f: &[f64; 3]| {
        (OFF + 0.05_f64..PAIR).contains(&(f[0] - x).abs())
            && f[2] > 0.05_f64
            && f[1] < overhead
            && side * (f[0] - outer) > 0.0_f64
            && !hidden([f[0], f[2]])
            && !(apart && (f[0] - plain).abs() < 0.25_f64)
    };
    let towers = towers(c, d, all);
    let walls: Vec<Line> = lines.iter().filter(|l| !towers[l.piece]).copied().collect();
    if let Some([p, _, y]) = faces(&walls).into_iter().filter(second).max_by(|p, q| p[2].total_cmp(&q[2])) {
        out.push(("two walls", format!("concrete up to {y:.2} m at {p:.2}, the wall at {x:.2}")));
    }
    out
}
/// What stands on the line of a wall at `d`, where a road crosses it.
fn on_road(c: &Course, run: &Barrier, side: f64, d: f64, lines: &[Line]) -> Option<Fault> {
    let x: f64 = spot(c, run, side, d).x;
    let there = lines.iter().filter(|l| l.long).filter_map(|l| l.within([x - PAIR, x + PAIR]));
    let on = there.filter(|[low, high]| *high > BODY[0] && *low < BODY[1]).count();
    (on > 0_usize).then(|| ("on a road", format!("{on} faces at {x:.2}")))
}
/// Yeongdeungpo, where its model draws the way at `d` (`way.rs`). It has walls of its own
/// there, on their own line, in the place of those of the tables.
fn station_model(c: &Course, d: f64) -> Option<&Platform> {
    let here = |s: &&Platform| s.stop.code == "139" && (d - s.d).abs() < 475.0_f64;
    c.stations.iter().find(here).filter(|_| c.line.code.starts_with("K1"))
}
/// Whether the wall of the table is meant to be drawn at `d`. The side tracks of the map are not
/// there without the land, so the openings for them are left to `off_road.rs`.
fn meant(c: &Course, run: &Barrier, side: f64, d: f64) -> bool {
    let (a, z) = (d - 1.0_f64, d + 1.0_f64);
    let whole = |parts: &[(f64, f64)]| parts.iter().map(|(u, v)| v - u).sum::<f64>() > z - a - 0.01_f64;
    // The walls at Seongsu have a place of their own and no openings.
    if screen_at(c, run, side, d).is_some() {
        return !c.tunnel(d);
    }
    // The yard south of Sindorim asks for its own openings only, not for the lines beside it.
    let yard = wall_road_at(c, d, side).is_some();
    let edge: f64 = outer_axis(c, d, side) + side * 2.83_f64;
    // 성수 서쪽의 갈림 구조에서 지선의 장면은 본선의 표로 벽을 세운다(`screens_of_the_main`).
    let of_the_main = c.line.code == "K2S" && crate::seoul::seongsu::seongsu_cell(c, a, z).is_some();
    !c.tunnel(d)
        && !of_the_main
        && station_model(c, d).is_none()
        && whole(&open_parts(c, [run.first, run.last], a, z, room_beyond(run.style), |d| spot(c, run, side, d).x))
        && opened(c, side, [a, z]).iter().map(|[u, v]| v - u).sum::<f64>() > z - a - 0.01_f64
        && (yard || !line_beside(c, d, edge) && !spur_beside(c, d, edge))
}
fn sides(run: &Barrier) -> Vec<f64> {
    if run.side == 0.0_f64 { vec![-1.0_f64, 1.0_f64] } else { vec![run.side] }
}
/// The roads that meet the line at its own level: the middle and half of what they take.
fn roads(c: &Course) -> Vec<[f64; 2]> {
    level_openings(c).into_iter().chain(gyeongwon_crossings(c).0.iter().map(|p| [p.d, p.width / 2.0_f64])).collect()
}

/// The faults of the walls between `a` and `z`, and how many cross sections were asked.
struct Found {
    asked: usize,
    crossed: usize,
    faults: Vec<(f64, &'static str, f64, Fault)>,
}
fn ask(c: &Course, [a, z]: [f64; 2], models: &[Model], found: &mut Found) {
    const STEP: f64 = 4.0;
    let all: Vec<Piece> = models.iter().flat_map(solid).collect();
    for run in barriers(c, a, z) {
        for side in sides(&run) {
            for d in js::through(run.a + 0.7_f64, run.z - 0.7_f64, STEP).filter(|d| meant(c, &run, side, *d)) {
                found.asked += 1;
                found.faults.extend(look(c, &run, side, d, &all).into_iter().map(|f| (d, run.style, side, f)));
            }
        }
    }
    // The walls of the model of Yeongdeungpo.
    let station = c.stations.iter().find(|s| s.stop.code == "139" && c.line.code.starts_with("K1"));
    for (st, run) in station.into_iter().flat_map(|st| outer_runs(c, st).map(|run| (st, run))) {
        let [from, to] = [run.first.max(a), run.last.min(z)];
        let top: f64 = SECTIONS.iter().find(|s| s.0 == run.style).unwrap().1.top;
        for d in js::through(from + 0.7_f64, to - 0.7_f64, STEP).filter(|d| !c.tunnel(*d)) {
            found.asked += 1;
            let place = Spot { x: outer_line(c, st, d), reach: [0.0_f64, top], outer: outer_axis(c, d, run.side) };
            let faults = look_at(c, &run, run.side, d, place, &all);
            found.faults.extend(faults.into_iter().map(|f| (d, run.style, run.side, f)));
        }
    }
    // The rows go on over a road. What is drawn does not.
    for [at, half] in roads(c) {
        for r in route_barriers(c).into_iter().filter(|r| r.first < at && r.last > at) {
            let run = Barrier { first: r.first, last: r.last, side: r.side, style: r.style, a: r.first, z: r.last };
            for d in [-0.8_f64, 0.0_f64, 0.8_f64].map(|k| at + k * half).into_iter().filter(|d| *d > a && *d < z && !c.tunnel(*d)) {
                let lines = cut(c, &all, d);
                for side in sides(&run) {
                    found.crossed += 1;
                    found.faults.extend(on_road(c, &run, side, d, &lines).map(|f| (d, run.style, side, f)));
                }
            }
        }
    }
}

fn course(line: &str, dir: f64) -> Arc<Course> {
    let start = if dir > 0.0_f64 { 0_usize } else { DATA.route(line).stops.len() - 1_usize };
    let (plan, tracks) = departure(&DATA, line, start, dir, None, None);
    Arc::new(Course::new(&plan.line, dir, &tracks))
}
/// The sections with the start, the middle and the end of every row, and the roads over it.
/// They are built as the app does it, and the course they are built on is asked. Where both
/// directions have one course, a place is built once.
fn check(line: &str, walled: bool) {
    if WEB_LOOK {
        println!("not in the look of the web");
        return;
    }
    let kit = Surfaces::open();
    // Some verges have trees, and ask for their materials.
    load_seoul_trees(&kit);
    let mut wrong: Vec<String> = vec![];
    let (mut asked, mut built) = (0_usize, 0_usize);
    let mut done: Vec<(String, f64, f64)> = vec![];
    for dir in [1.0_f64, -1.0_f64] {
        let c = course(line, dir);
        let roads = roads(&c);
        let mut cells: Vec<(i64, f64)> = vec![];
        for r in route_barriers(&c) {
            let end: f64 = 1.5_f64.min((r.last - r.first) / 2.0_f64);
            let over = roads
                .iter()
                .filter(|p| r.first < p[0] && r.last > p[0])
                .flat_map(|[at, half]| [at - half - 1.0_f64, *at, at + half + 1.0_f64]);
            let places = [r.first + end, (r.first + r.last) / 2.0_f64, r.last - end].into_iter().chain(over);
            cells.extend(places.filter(|d| (0.0_f64..c.length).contains(d) && !c.tunnel(*d)).map(|d| ((d / SECTION).floor() as i64, d)));
        }
        cells.sort_by(|p, q| p.0.cmp(&q.0).then(p.1.total_cmp(&q.1)));
        let mut found = Found { asked: 0, crossed: 0, faults: vec![] };
        let (mut sections, mut last) = (0_usize, i64::MIN);
        for (cell, d) in cells {
            let a: f64 = cell as f64 * SECTION;
            let z: f64 = (a + SECTION).min(c.length);
            let home = Home::of(&c, a, z, common);
            let h = &home.course;
            let at: f64 = home.reference(d);
            let known = done.iter().any(|(code, way, p)| code.as_str() == &*h.line.code && *way == h.dir && (p - at).abs() < 10.0_f64);
            done.push((h.line.code.to_string(), h.dir, at));
            if known || cell == last {
                continue;
            }
            last = cell;
            sections += 1;
            let before = found.faults.len();
            // A bay is drawn in one piece by the section that it starts in, so the first metres of
            // this one may belong to the section before it, or after it on the way back.
            let around = [(a - SECTION, a), (a, z), (z, (z + SECTION).min(c.length))];
            let models: Vec<Model> =
                around.into_iter().filter(|(u, v)| *u >= 0.0_f64 && v > u).map(|(u, v)| track_section(&c, &kit, u, v).model).collect();
            ask(h, home.span(a, z), &models, &mut found);
            // One row for each fault of a wall in a section, with the first place of it.
            let mut rows: BTreeMap<(&str, &str, bool), (usize, f64, String)> = BTreeMap::new();
            for (d, style, side, (what, how)) in &found.faults[before..] {
                rows.entry((*what, *style, *side > 0.0_f64)).or_insert((0_usize, *d, how.clone())).0 += 1_usize;
            }
            for ((what, style, right), (n, d, how)) in rows {
                let st = h.nearest(d);
                let hand = if right { "right" } else { "left" };
                let wall = format!("{style} on the {hand}, {n} times from {d:.0}, {:+.0} m from {}", d - st.d, st.stop.name);
                wrong.push(format!("{line} {dir:+} on {} {:+} {what}: {wall}: {how}", h.line.code, h.dir));
            }
        }
        println!(
            "{line} {dir:+}: {sections} sections, {} cross sections, {} on roads, {} faults",
            found.asked,
            found.crossed,
            found.faults.len()
        );
        asked += found.asked;
        built += sections;
    }
    for what in ["not at its place", "in the way of a train", "on a road", "two walls"] {
        println!("{line} {what}: {}", wrong.iter().filter(|w| w.contains(what)).count());
    }
    assert!(!walled || asked > 0_usize, "{line} has no wall");
    assert!(built == 0_usize || asked > 0_usize, "{line} has rows in the open, and none of them was asked");
    assert!(wrong.is_empty(), "{} {wrong:#?}", wrong.len());
}

/// A line each, so that they run side by side.
macro_rules! lines {
    ($($name:ident: $line:literal;)+) => {
        $(#[test]
        fn $name() {
            check($line, true);
        })+
        const NAMED: &[&str] = &[$($line),+];
    };
}
lines! {
    walls_of_line_1_are_drawn_where_they_belong: "K1";
    walls_of_line_1_south_are_drawn_where_they_belong: "K1S";
    walls_to_seodongtan_are_drawn_where_they_belong: "K1D";
    walls_of_line_2_are_drawn_where_they_belong: "K2";
    walls_of_the_seongsu_branch_are_drawn_where_they_belong: "K2S";
    walls_of_line_3_are_drawn_where_they_belong: "K3";
    walls_of_line_4_are_drawn_where_they_belong: "K4";
    walls_of_line_6_are_drawn_where_they_belong: "K6";
    walls_of_incheon_line_2_are_drawn_where_they_belong: "Kb";
    walls_of_the_jungang_line_are_drawn_where_they_belong: "Kc";
    walls_to_seoul_station_are_drawn_where_they_belong: "KcS";
    walls_of_the_suin_bundang_line_are_drawn_where_they_belong: "Kd";
    walls_of_the_airport_line_are_drawn_where_they_belong: "Ke";
    walls_of_the_gyeongchun_line_are_drawn_where_they_belong: "Kf";
    walls_from_gwangun_are_drawn_where_they_belong: "KfG";
    walls_of_the_gyeonggang_line_are_drawn_where_they_belong: "Kh";
    walls_of_the_everline_are_drawn_where_they_belong: "Kk";
}
/// Every other line, so that a new one is looked at as well.
#[test]
fn walls_of_the_other_lines_are_drawn_where_they_belong() {
    let file: HashMap<String, serde::de::IgnoredAny> = serde_json::from_slice(&city::read("data/seoul.json").unwrap()).unwrap();
    for line in ROUTES.iter().map(|r| r.0).filter(|line| file.contains_key(*line) && !NAMED.contains(line)) {
        check(line, false);
    }
}

/// The questions see a wall that is missing, one that stands aside, one too near the track and
/// a second one, and one across a road, whether they are swept or put there as boxes.
#[test]
fn each_fault_is_seen() {
    if WEB_LOOK {
        return;
    }
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    for dir in [1.0_f64, -1.0_f64] {
        let c = course("K1", dir);
        let rows = route_barriers(&c).into_iter().filter(|r| r.style == "grey" && r.last - r.first > 40.0_f64);
        let mut runs = rows.map(|r| Barrier { first: r.first, last: r.last, side: r.side, style: r.style, a: r.first, z: r.last });
        let middle = |r: &Barrier| (r.first + r.last) / 2.0_f64;
        let run = runs.find(|r| meant(&c, r, sides(r)[0], middle(r))).unwrap();
        let (side, d): (f64, f64) = (sides(&run)[0], middle(&run));
        let (x, [_, high]) = stands_at(&c, &run, side, d);
        // Walls of concrete `aside` from the place in the table, away from the track.
        let built = |aside: &[f64], mesh: bool| -> Model {
            let b = Batch::new(&c, &kit, "walls");
            for u in aside {
                let at: f64 = x + side * u;
                if mesh {
                    let p = |d: f64, y: f64| b.coord(d, at, y);
                    let (a, z) = (d - 3.0_f64, d + 3.0_f64);
                    b.quad(Mat::CEMENT, p(a, -1.0_f64), p(z, -1.0_f64), p(z, high), p(a, high), 0xffffff_u32, 1.0_f64);
                } else {
                    b.box_(Mat::CEMENT, d, at, (high - 1.0_f64) / 2.0_f64, 0.1_f64, high + 1.0_f64, 6.0_f64, 0xffffff_u32);
                }
            }
            let model = b.finish();
            assert!(model.draws.iter().all(|r| matches!(&r.shape, Shape::Standard(_))));
            model
        };
        let kinds = |aside: &[f64], mesh: bool| -> Vec<&'static str> {
            look(&c, &run, side, d, &solid(&built(aside, mesh))).into_iter().map(|f| f.0).collect()
        };
        // The same walls, if a road crossed the line there.
        let crossed = |aside: &[f64], mesh: bool| on_road(&c, &run, side, d, &cut(&c, &solid(&built(aside, mesh)), d)).map(|f| f.0);
        let inside: f64 = 2.2_f64 - side * (x - outer_axis(&c, d, side));
        for mesh in [false, true] {
            assert!(kinds(&[0.0_f64], mesh).is_empty(), "{dir} {mesh}: {:?}", kinds(&[0.0_f64], mesh));
            assert_eq!(kinds(&[], mesh), ["not at its place"], "{dir} {mesh}");
            assert_eq!(kinds(&[0.0_f64, -0.5_f64], mesh), ["two walls"], "{dir} {mesh}");
            assert!(kinds(&[1.2_f64], mesh).contains(&"not at its place"), "{dir} {mesh}");
            assert!(kinds(&[0.0_f64, inside], mesh).contains(&"in the way of a train"), "{dir} {mesh}");
            for aside in [0.0_f64, 0.8_f64, -0.5_f64] {
                assert_eq!(crossed(&[aside], mesh), Some("on a road"), "{dir} {mesh} {aside}");
            }
            assert_eq!(crossed(&[], mesh), None, "{dir} {mesh}");
            assert_eq!(crossed(&[1.5_f64], mesh), None, "{dir} {mesh}");
        }
    }
}

/// 사장교의 탑은 둘째 벽이 아니고, 탑에서 0.2 m 비켜 선 같은 상자는 둘째 벽이다.
#[test]
fn a_tower_of_the_bridge_is_no_second_wall() {
    if WEB_LOOK {
        return;
    }
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let c = course("Kh", 1.0_f64);
    let sites = tower_sites(&c);
    assert_eq!(sites.len(), 2);
    for d in sites {
        let run = barriers(&c, d - 1.0_f64, d + 1.0_f64).into_iter().find(|r| r.style == "bridgeWall").expect("난간벽이 없음");
        for side in sides(&run) {
            let (x, [_, high]) = stands_at(&c, &run, side, d);
            let kinds = |along: f64| -> Vec<&'static str> {
                let b = Batch::new(&c, &kit, "walls");
                b.box_(Mat::CEMENT, d, x, (high - 1.0_f64) / 2.0_f64, 0.1_f64, high + 1.0_f64, 6.0_f64, 0xffffff_u32);
                b.box_(Mat::CEMENT, d + along, tower_line(&c, d, side), 5.3_f64, 0.95_f64, 6.2_f64, 2.1_f64, 0xffffff_u32);
                look(&c, &run, side, d, &solid(&b.finish())).into_iter().map(|f| f.0).collect()
            };
            assert!(kinds(0.0_f64).is_empty(), "{side:+} {d:.0}: {:?}", kinds(0.0_f64));
            assert_eq!(kinds(0.2_f64), ["two walls"], "{side:+} {d:.0}");
        }
    }
}

/// 낮은 울타리 위를 건너는 상판의 옆면은 둘째 벽이 아니고, 같은 상자가 열차의 높이까지 내려오면 둘째 벽이다.
#[test]
fn a_deck_overhead_is_no_second_wall() {
    if WEB_LOOK {
        return;
    }
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let c = course("Ke", 1.0_f64);
    let middle = |r: &Barrier| (r.a + r.z) / 2.0_f64;
    let mut runs = barriers(&c, 0.0_f64, c.length).into_iter().filter(|r| r.style == "lowFence" && r.z - r.a > 8.0_f64);
    let run = runs.find(|r| meant(&c, r, sides(r)[0], middle(r))).expect("낮은 울타리가 없음");
    let (side, d): (f64, f64) = (sides(&run)[0], middle(&run));
    let Spot { x, reach: [_, high], .. } = spot(&c, &run, side, d);
    // 울타리 자리의 벽과, 0.5 m 바깥에서 밑면이 `foot`에 있는 높이 0.98 m의 상판.
    let kinds = |foot: f64| -> Vec<&'static str> {
        let b = Batch::new(&c, &kit, "walls");
        b.box_(Mat::CEMENT, d, x, (high - 1.0_f64) / 2.0_f64, 0.1_f64, high + 1.0_f64, 6.0_f64, 0xffffff_u32);
        b.box_(Mat::CEMENT, d, x + side * 0.5_f64, foot + 0.49_f64, 0.1_f64, 0.98_f64, 6.0_f64, 0xffffff_u32);
        look(&c, &run, side, d, &solid(&b.finish())).into_iter().map(|f| f.0).collect()
    };
    let over: f64 = high.max(BODY[1]);
    for foot in [9.6_f64, over + 0.05_f64] {
        assert!(kinds(foot).is_empty(), "{foot:.2}: {:?}", kinds(foot));
    }
    for foot in [0.1_f64, over - 0.05_f64] {
        assert_eq!(kinds(foot), ["two walls"], "{foot:.2}");
    }
}

/// Beside the yards a wall is asked for where the yard draws it. One that is missing there is a
/// fault, and so is one on the line of the tables. A mast before the wall is none.
#[test]
fn a_missing_wall_beside_a_yard_is_seen() {
    if WEB_LOOK {
        return;
    }
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    for (line, style) in [("K2", "silver"), ("K2", "blue"), ("K1", "copedWall")] {
        let c = course(line, 1.0_f64);
        let runs = barriers(&c, 0.0_f64, c.length).into_iter().filter(|r| r.style == style);
        let places = runs.flat_map(|r| sides(&r).into_iter().map(move |side| (r, side)));
        let moved = |run: &Barrier, side: f64, d: f64| (spot(&c, run, side, d).x - stands_at(&c, run, side, d).0).abs() > 0.4_f64;
        let mut found = places.flat_map(|(r, side)| js::through(r.a + 12.0_f64, r.z - 12.0_f64, 4.0_f64).map(move |d| (r, side, d)));
        let Some((run, side, d)) = found.find(|(r, side, d)| moved(r, *side, *d) && meant(&c, r, *side, *d)) else {
            panic!("{line} {style}: no wall beside the yard");
        };
        let Spot { x, reach: [_, high], .. } = spot(&c, &run, side, d);
        let table: f64 = stands_at(&c, &run, side, d).0;
        // The feet of the masts: how far before the line of the wall, then the middle above the rail
        // and the size of each box.
        type Foot<'a> = (f64, &'a [(Mat, [f64; 4])]);
        let feet: [Foot; 4] = [
            (0.53, &[(Mat::CEMENT, [0.0, 0.72, 1.182, 0.8]), (Mat::BASE, [0.617, 0.62, 0.09, 0.6])]),
            (0.58, &[(Mat::BASE, [0.48, 0.56, 0.2, 0.6])]),
            (0.58, &[(Mat::CEMENT, [-0.02, 0.62, 0.93, 0.66])]),
            (0.58, &[(Mat::CEMENT, [-0.0185, 0.596, 0.923, 0.635])]),
        ];
        // A wall at each place, and one of the feet.
        let kinds = |walls: &[f64], mast: Option<&Foot>| -> Vec<&'static str> {
            let b = Batch::new(&c, &kit, "walls");
            for at in walls {
                b.box_(Mat::CEMENT, d, *at, (high - 1.0_f64) / 2.0_f64, 0.1_f64, high + 1.0_f64, 6.0_f64, 0xffffff_u32);
            }
            for (before, boxes) in mast {
                for (material, [y, w, h, l]) in *boxes {
                    b.box_(*material, d, x - side * before, *y, *w, *h, *l, 0xffffff_u32);
                }
            }
            look(&c, &run, side, d, &solid(&b.finish())).into_iter().map(|f| f.0).collect()
        };
        println!("{line} {style} {d:.0}: at {x:.2}, in the tables at {table:.2}");
        assert_eq!(kinds(&[x], None), Vec::<&str>::new(), "{line} {style}");
        assert_eq!(kinds(&[], None), ["not at its place"], "{line} {style}");
        for (i, foot) in feet.iter().enumerate() {
            assert_eq!(kinds(&[x], Some(foot)), Vec::<&str>::new(), "{line} {style}: mast {i} is taken for the wall");
            assert_eq!(kinds(&[], Some(foot)), ["not at its place"], "{line} {style}: mast {i} is taken for the wall");
        }
        assert!(kinds(&[table], None).contains(&"not at its place"), "{line} {style}");
    }
}

/// A board before a wall is neither the wall nor a fault of it. The same thing a little nearer to
/// the wall than the post of the board is one.
#[test]
fn a_board_before_a_wall_is_no_part_of_it() {
    if WEB_LOOK {
        return;
    }
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let c = course("Kk", 1.0_f64);
    let plan = WaysidePlan::of(&c);
    let boards = plan.sites.iter().filter_map(|s| if let WaysideSite::Marker(m) = s { Some(m.post.unwrap_or(m.d)) } else { None });
    let boards: Vec<f64> = boards.collect();
    let mut found: Option<(Barrier, f64, Post)> = None;
    for run in barriers(&c, 0.0_f64, c.length) {
        for side in sides(&run) {
            for &d in boards.iter().filter(|d| **d > run.a + 5.0_f64 && **d < run.z - 5.0_f64) {
                let Spot { x, outer, .. } = spot(&c, &run, side, d);
                let before = |p: &Post| (p.d - d).abs() < 0.01_f64 && side * (p.x - outer) > 0.0_f64 && (p.x - x).abs() < 0.4_f64;
                if found.is_none() && meant(&c, &run, side, d) {
                    found = posts(&c, d).into_iter().find(before).map(|p| (run, side, p));
                }
            }
        }
    }
    let (run, side, post) = found.expect("no board before a wall on Kk");
    let (d, Spot { x, reach: [_, high], .. }) = (post.d, spot(&c, &run, side, post.d));
    let kinds = |wall: bool, board: Option<f64>| -> Vec<&'static str> {
        let b = Batch::new(&c, &kit, "walls");
        if wall {
            b.box_(Mat::CEMENT, d, x, (high - 1.0_f64) / 2.0_f64, 0.1_f64, high + 1.0_f64, 6.0_f64, 0xffffff_u32);
        }
        if let Some(at) = board {
            b.box_(Mat::BASE, d, at, 1.6_f64, 0.42_f64, 0.42_f64, 0.05_f64, 0xffffff_u32);
        }
        look(&c, &run, side, d, &solid(&b.finish())).into_iter().map(|f| f.0).collect()
    };
    println!("{} {d:.0}: the wall at {x:.2}, the post at {:.2}", run.style, post.x);
    assert_eq!(kinds(true, None), Vec::<&str>::new());
    assert_eq!(kinds(true, Some(post.x)), Vec::<&str>::new());
    assert_eq!(kinds(false, Some(post.x)), ["not at its place"]);
    assert_eq!(kinds(true, Some(post.x + side * 0.1_f64)), ["in the way of a train"]);
}
