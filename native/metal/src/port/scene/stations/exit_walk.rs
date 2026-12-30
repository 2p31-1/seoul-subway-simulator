//! The pavement round the exits of underground stations.
//!
//! An exit stands on a walk that runs from the kerb of the street to a hedge or
//! a wall (20767 of Namtaeryeong, 23705 of Yangcheon Hyanggyo, 1127 of Gaerong,
//! 18999 of Beotigogae). The records place many exits some metres off the
//! street, where only a small patch was paved and the rest was lawn. Here the
//! ground between the two is paved in straight lines. How far the walk runs on
//! past the exit, and which ones have a hedge, are estimates.
use super::design_plaza::design_ground;
use super::exit_court::{court_ground, walk};
use super::exit_floor::ExitFloor;
use super::exit_form::steps_reach;
use super::line34_squares::square_ground;
use super::line78_town::landmark_ground;
use super::lot::{lot_ground, paved};
use super::plaza;
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::Mat;
use crate::scene::avenue_trees::bush;
use crate::scene::geometry::{Batch, OnStreet, random};
use crate::scene::land::Land;
use crate::scene::street_finish::{SIDEWALK, street_materials};
use crate::scene::stair_pit::roof as stair_roof;
use crate::scene::subway_entrances::{Entry, entrances_near, exit_floor, opens, threshold};

type Tile = (i32, i32);

/// The walk is paved this far at most to meet the pavement of the street. Some exits
/// that stand at the kerb lie up to 21 m from the narrower street of the map, as those
/// of Boramae Park.
const STREET: f64 = 22.;
/// How far it runs where there is no street: beside, before and behind the exit.
const BESIDE: f64 = 3.8;
const BEFORE: f64 = 7.5;
const BEHIND: f64 = 4.8;
/// Size of the pieces of the walk.
const CUT: f64 = 1.3;
/// The most that a piece rises: steeper ground is no walk. The second is for pieces half as long,
/// a little over half as much, so that the floor may still climb away from steps.
const RISES: [f64; 2] = [0.6, 0.34];
/// Beside steps the floor starts low and the pavement of the street may lie within a metre of
/// them. The last piece goes up to it as a bank, or bare ground showed there (Yeoksam 7).
const BANK: f64 = 0.75;
/// A steeper piece with paving on both hands is laid all the same, up to this rise and over this many
/// of them in a row. Left out it was a hole in the middle of the walk (Isu 10, Sosa 6). Estimates.
const FILLED: f64 = 0.9;
const ROW: usize = 5;
/// The walk belongs to a landing with rails only where it lies this near below it.
const STEP_OFF: f64 = 0.6;
/// How much farther the next way out may be, about 1.3 m on: some 60 degrees. The second is for
/// ways half as far apart, with the step of `way` in it. Estimates.
const NEXT: [f64; 2] = [2.4, 1.4];

/// Exits with such a walk: none for those in a wall or over the ground. The wall of exit 1 of
/// Anguk stands 7 m back from its street, which is a metre higher in the model.
fn walks(e: &Entry) -> bool {
    !e.above && (e.roof != "wall" || (e.station, e.exit) == ("안국", "1"))
}
/// Whether a plant of this width would stand on the walk of an exit.
pub fn walk_ground(x: f64, z: f64, width: f64) -> bool {
    let margin = js::min(width * 0.35, 3.);
    entrances_near(x, z).any(|e| {
        let [u, v] = local(e, x, z);
        js::abs(u) < e.width / 2. + BESIDE + margin && v > -e.length / 2. - BEFORE - margin && v < e.length / 2. + BEHIND + margin && walks(e)
    })
}
/// Whether such a plant would stand farther out, on the way from an exit to its street.
pub fn way_ground(land: &dyn Land, x: f64, z: f64, width: f64) -> bool {
    let margin = js::min(width * 0.35, 3.);
    entrances_near(x, z).filter(|e| walks(e)).any(|e| {
        let (s, c) = js::sin_cos(e.yaw);
        let paving = |[u, v]: [f64; 2]| land.paving(e.x + u * c + v * s, e.z - u * s + v * c).is_finite();
        out_to_street([e.width / 2., e.length / 2.], local(e, x, z), margin, &paving) && !land.paving(e.x, e.z).is_finite()
    })
}
fn out_to_street([half, long]: [f64; 2], [u, v]: [f64; 2], margin: f64, paving: &dyn Fn([f64; 2]) -> bool) -> bool {
    let abreast = v > -long - BEFORE - margin && v < long + BEHIND + margin;
    let across = js::abs(u) < half + BESIDE + margin;
    let ways = [(abreast, js::abs(u) - half, [js::sign(u), 0.]), (across, js::abs(v) - long, [0., js::sign(v)])];
    ways.into_iter().any(|(on, off, [du, dv])| {
        // The street may lie just inside of the plant, whose crown reaches over the walk.
        on && off > 0. && off < STREET + margin && js::upto(js::max(-margin, -off), STREET - off, 0.5).any(|d| paving([u + du * d, v + dv * d]))
    })
}
fn local(e: &Entry, x: f64, z: f64) -> [f64; 2] {
    let (s, c) = js::sin_cos(e.yaw);
    let (dx, dz) = (x - e.x, z - e.z);
    [dx * c - dz * s, dx * s + dz * c]
}

/// The way from one point of an exit out to the street: how far it is paved,
/// and the top of the pavement met there.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Reach {
    far: f64,
    top: Option<f64>,
}
/// Every way of a side, each to its own end. Where most of them meet the
/// street the others run as far as those do. A street that runs off at an
/// angle is followed from one way to the next, or a strip of bare ground
/// would be left along it. `next` is how much farther the next one may be.
fn side(ways: &[Reach], short: f64, next: f64) -> Vec<Reach> {
    let mut met: Vec<f64> = ways.iter().filter(|w| w.top.is_some()).map(|w| w.far).collect();
    met.sort_by(f64::total_cmp);
    let wide = if met.len() * 2 >= ways.len().max(1) { met[met.len() / 2] } else { short };
    let mut kept: Vec<bool> = ways.iter().map(|w| w.far <= js::max(wide + 2., short)).collect();
    let mut follow = |from: usize, to: usize| {
        let (a, b) = (ways[from], ways[to]);
        if kept[from] && a.top.is_some() && b.top.is_some() && js::abs(a.far - b.far) <= next {
            kept[to] = true;
        }
    };
    (1..ways.len()).for_each(|i| follow(i - 1, i));
    (1..ways.len()).rev().for_each(|i| follow(i, i - 1));
    ways.iter().zip(kept).map(|(w, kept)| if kept { *w } else { Reach { far: wide, top: None } }).collect()
}
/// Cuts from `a` to `b`, no longer than `most`.
fn cuts(a: f64, b: f64, most: f64) -> Vec<f64> {
    let n = js::max(1., js::ceil((b - a) / most));
    js::range_to(0., n).map(|i| a + (b - a) * i / n).collect()
}
fn join(parts: [Vec<f64>; 3]) -> Vec<f64> {
    let mut all = parts.concat();
    all.dedup_by(|a, b| js::abs(*a - *b) < 1e-6);
    all
}

/// What lies in one cell round an exit.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Piece {
    None,
    /// The entrance itself.
    Mouth,
    /// Under the apron, which `subway_entrances` draws.
    Apron,
    /// The pavement of the street, beyond the walk.
    Street,
    Walk,
    /// Too steep, unless there is paving on both hands.
    Steep,
}
/// The cells are stored as the corners are, of which there is one more each way.
fn index([_, rows]: [usize; 2], i: usize, j: usize) -> usize {
    i * (rows + 1) + j
}
/// Steep pieces between two others become a part of the walk. The rest are left out.
fn fill(cells: &mut [Piece], size: [usize; 2]) {
    let old = cells.to_vec();
    let get = |i: isize, j: isize| {
        let on = (0..size[0] as isize).contains(&i) && (0..size[1] as isize).contains(&j);
        if on { old[index(size, i as usize, j as usize)] } else { Piece::None }
    };
    for i in 0..size[0] {
        for j in 0..size[1] {
            if old[index(size, i, j)] != Piece::Steep {
                continue;
            }
            let (i, j) = (i as isize, j as isize);
            // How many steep ones lie on this hand before the paving. None if it does not come.
            let hand = |di: isize, dj: isize| (1..=ROW as isize).find(|k| get(i + di * k, j + dj * k) != Piece::Steep).filter(|k| get(i + di * k, j + dj * k) != Piece::None);
            let between = |di: isize, dj: isize| hand(di, dj).zip(hand(-di, -dj)).is_some_and(|(a, b)| a + b - 1 <= ROW as isize);
            cells[index(size, i as usize, j as usize)] = if between(1, 0) || between(0, 1) { Piece::Walk } else { Piece::None };
        }
    }
}
/// The pieces of the walk that somebody comes to from the exit. Others hung on the retaining wall of a
/// landing, metres below or above anybody (Hangangjin 2, Madu 4). `left` tells whether one may
/// step from the apron or the entrance onto a cell, over its side to the left, right, front or back.
fn reached(cells: &[Piece], size: [usize; 2], left: &dyn Fn(usize, usize, usize) -> bool) -> Vec<bool> {
    let mut found = vec![false; cells.len()];
    let around = |i: usize, j: usize| {
        let ways = [(i > 0).then(|| (i - 1, j)), (i + 1 < size[0]).then_some((i + 1, j)), (j > 0).then(|| (i, j - 1)), (j + 1 < size[1]).then_some((i, j + 1))];
        ways.into_iter().enumerate().filter_map(|(by, at)| Some((by, at?)))
    };
    let mut next = vec![];
    for i in 0..size[0] {
        for j in 0..size[1] {
            let from = |(by, (p, q)): (usize, (usize, usize))| matches!(cells[index(size, p, q)], Piece::Mouth | Piece::Apron) && left(i, j, by);
            if cells[index(size, i, j)] == Piece::Walk && around(i, j).any(from) {
                next.push((i, j));
            }
        }
    }
    while let Some((i, j)) = next.pop() {
        if !std::mem::replace(&mut found[index(size, i, j)], true) {
            next.extend(around(i, j).map(|w| w.1).filter(|(p, q)| cells[index(size, *p, *q)] == Piece::Walk));
        }
    }
    found
}

/// The walk of one exit, in the cells between `us` and `vs`.
struct Walk<'a> {
    e: &'a Entry,
    line: &'a str,
    land: &'a dyn Land,
    floor: ExitFloor<'a>,
    others: Vec<&'static Entry>,
    us: Vec<f64>,
    vs: Vec<f64>,
    beside: [Vec<Reach>; 2],
    /// The cells that are paved, whoever does it.
    laid: Vec<bool>,
    /// Those that are drawn here.
    drawn: Vec<[[f64; 3]; 4]>,
}
/// Out from a point until the pavement of a street, or the street itself.
fn way(land: &dyn Land, floor: &ExitFloor, road: Road, from: [f64; 2], out: [f64; 2]) -> Reach {
    for d in js::upto(0., STREET, 0.5) {
        let [x, z] = floor.at(from[0] + out[0] * d, from[1] + out[1] * d);
        let top = land.paving(x, z);
        if top.is_finite() {
            let low = land.ground(x, z);
            // A street on a wall or in a cutting is not walked to.
            return if (floor.walked[0]..floor.walked[1]).contains(&(top - low)) { Reach { far: d, top: Some(top) } } else { Reach { far: js::max(0., d - 1.5), top: None } };
        }
        if road(x, z, 0.3) {
            return Reach { far: js::max(0., d - 0.5), top: None };
        }
    }
    Reach { far: STREET, top: None }
}
type Road<'a> = &'a dyn Fn(f64, f64, f64) -> bool;
type Roof<'a> = &'a dyn Fn(f64, f64) -> f64;

/// `roof` tells how high a house stands over a point, `road` whether cars drive
/// within a distance of one.
pub fn exit_walks(b: &Batch, land: &dyn Land, tile: Tile, roof: Roof, road: &OnStreet) {
    let middle = |i: i32| (f64::from(i) + 0.5) * 176.;
    let here = |e: &&Entry| ((e.x / 176.).floor() as i32, (e.z / 176.).floor() as i32) == tile;
    for e in entrances_near(middle(tile.0), middle(tile.1)).filter(here) {
        if let Some(walk) = Walk::of(&b.course.line.code, land, e, roof, &**road) {
            walk.draw(b, roof, &**road);
        }
    }
}
/// The pieces of the walk that `exit_walks` draws at an exit, on the map.
pub(crate) fn walk_faces(line: &str, land: &dyn Land, e: &Entry, roof: Roof, road: Road) -> Vec<[Vector3; 4]> {
    Walk::of(line, land, e, roof, road).map_or(vec![], |w| w.drawn.iter().map(|c| w.floor.world(*c)).collect())
}
impl<'a> Walk<'a> {
    fn of(line: &'a str, land: &'a dyn Land, e: &'a Entry, roof: Roof, road: Road) -> Option<Self> {
        let taken = lot_ground(line, e.x, e.z) || square_ground(e.x, e.z, 0.) || design_ground(e.x, e.z, 0.) || landmark_ground(e.x, e.z, 0.);
        // One that stands on the pavement needs no more.
        if !walks(e) || taken || land.paving(e.x, e.z).is_finite() || !opens(land, line, e) {
            return None;
        }
        let floor = exit_floor(land, e)?;
        let (half, front, back) = (e.width / 2., -e.length / 2., e.length / 2.);
        let way = |from: [f64; 2], out: [f64; 2]| way(land, &floor, road, from, out);
        // Straight ahead of the mouth the street counts if most of the front meets it.
        let ahead = side(&[-half, 0., half].map(|u| way([u, front], [0., -1.])), BEFORE, NEXT[0]);
        let deep = ahead.iter().map(|w| w.far).fold(BEFORE, js::max);
        // Smaller ones where the floor goes under steps. No cell lies across the edge of the apron.
        let fine = usize::from(!floor.flights.is_empty());
        let (most, next) = ([CUT, CUT / 2.][fine], NEXT[fine]);
        let cuts = |a: f64, b: f64| cuts(a, b, most);
        let [u0, u1, v0, v1] = floor.bounds();
        let vs = through(join([cuts(front - deep, front), cuts(front, back), cuts(back, back + BEHIND)]), &floor.seam(v0, v1));
        let beside = [-1., 1.].map(|o| side(&vs.iter().map(|v| way([o * half, *v], [o, 0.])).collect::<Vec<_>>(), BESIDE, next));
        let wide = |ways: &[Reach]| ways.iter().map(|w| w.far).fold(BESIDE, js::max);
        let [left, right] = [wide(&beside[0]), wide(&beside[1])];
        let us = through(join([cuts(-half - left, -half), cuts(-half, half), cuts(half, half + right)]), &floor.seam(u0, u1));
        let before = side(&us.iter().map(|u| way([*u, front], [0., -1.])).collect::<Vec<_>>(), BEFORE, next);
        let behind = side(&us.iter().map(|u| way([*u, back], [0., 1.])).collect::<Vec<_>>(), BEHIND, next);
        // Whether a corner lies inside the walk, by the edges it is measured from.
        let inside = |i: usize, j: usize| {
            let (u, v) = (us[i], vs[j]);
            let across = js::abs(u) <= half || js::abs(u) - half < beside[usize::from(u > 0.)][j].far + 0.01;
            let along = if v < front { front - v < before[i].far + 0.01 } else { v <= back || v - back < behind[i].far + 0.01 };
            across && along
        };
        let others: Vec<&Entry> = entrances_near(e.x, e.z).filter(|o| !std::ptr::eq(*o, e) && js::hypot(&[o.x - e.x, o.z - e.z]) < 40.).collect();
        // Somebody else's ground: a mouth, a street, a square, a railway.
        let shut = |u: f64, v: f64| {
            let [x, z] = floor.at(u, v);
            road(x, z, 0.) || others.iter().any(|o| {
                let [p, q] = local(o, x, z);
                js::abs(p) < o.width / 2. + 0.02 && js::abs(q) < o.length / 2. + 0.02
            })
        };
        // Each corner belongs to four cells.
        let open: Vec<bool> = us.iter().flat_map(|u| vs.iter().map(|v| (*u, *v))).map(|(u, v)| !shut(u, v)).collect();
        let tops: Vec<f64> = us.iter().flat_map(|u| vs.iter().map(|v| (*u, *v))).map(|(u, v)| floor.level(u, v)).collect();
        let n = |[i, j]: [usize; 2]| i * vs.len() + j;
        let corners = |i: usize, j: usize| [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]];
        let middle = |i: usize, j: usize| ((us[i] + us[i + 1]) / 2., (vs[j] + vs[j + 1]) / 2.);
        let mut cells = vec![Piece::None; us.len() * vs.len()];
        for i in 0..us.len() - 1 {
            for j in 0..vs.len() - 1 {
                let (cu, cv) = middle(i, j);
                let corners = corners(i, j);
                if js::abs(cu) < half && cv > front && cv < back {
                    cells[n([i, j])] = Piece::Mouth;
                    continue;
                }
                // The last row goes under the edge of the pavement.
                if !corners.iter().any(|&[i, j]| inside(i, j)) || closed(line, land, floor.at(cu, cv)) || !corners.iter().all(|c| open[n(*c)]) {
                    if floor.paving(cu, cv).is_some() {
                        cells[n([i, j])] = Piece::Street;
                    }
                    continue;
                }
                let heights = corners.map(|c| tops[n(c)]);
                let rise = js::max_of(heights) - js::min_of(heights);
                let street = || corners.iter().any(|&[i, j]| floor.paving(us[i], vs[j]).is_some());
                cells[n([i, j])] = if rise <= RISES[fine] || rise < BANK && street() {
                    if floor.within(cu, cv) { Piece::Apron } else { Piece::Walk }
                } else if rise < FILLED {
                    Piece::Steep
                } else {
                    Piece::None
                };
            }
        }
        let size = [us.len() - 1, vs.len() - 1];
        fill(&mut cells, size);
        // Where the walk leaves the entrance and its apron, at the height of either.
        let left = |i: usize, j: usize, by: usize| {
            let Some(high) = floor.apron.flat else { return true };
            let (u, v) = middle(i, j);
            let (u, v) = match by {
                0 => (us[i], v),
                1 => (us[i + 1], v),
                2 => (u, vs[j]),
                _ => (u, vs[j + 1]),
            };
            js::abs(floor.level(u, v) - high) < STEP_OFF
        };
        let reached = reached(&cells, size, &left);
        // 낮은 땅을 따라간 길이 출구 뒤로 이어진 계단의 천장 밑으로 내려오지 않게 한다(남부터미널 4). 판 한 장이 천장의 꺾인 곳을
        // 가로지르면 0.18 m까지 낮아지므로 그만큼 띄운다. 계단을 덮는 콘크리트는 천장에서 0.11 m 위라 그 위에 놓인다.
        const OVER: f64 = 0.2;
        let stairs = land.dug_to(e).zip(threshold(land, e));
        let over = |u: f64, v: f64| stairs.and_then(|(far, level)| Some(level + stair_roof(e, far, u, v)? + OVER)).unwrap_or(f64::NEG_INFINITY);
        let (mut laid, mut drawn) = (vec![false; us.len() * vs.len()], vec![]);
        for i in 0..size[0] {
            for j in 0..size[1] {
                let at = n([i, j]);
                if cells[at] != Piece::Apron && !(cells[at] == Piece::Walk && reached[at]) {
                    continue;
                }
                laid[at] = true;
                let (cu, cv) = middle(i, j);
                let corners = corners(i, j);
                let clear = corners.iter().any(|&[i, j]| {
                    let [x, z] = floor.at(us[i], vs[j]);
                    roof(x, z) == f64::NEG_INFINITY
                });
                // `exit_court` paves the whole way to the street at some exits.
                let court = floor.apron.court && walk(e).is_some() && {
                    let [x, z] = floor.at(cu, cv);
                    court_ground(x, z, 0.)
                };
                if !floor.within(cu, cv) && clear && !court {
                    let above = js::abs(cu) < half;
                    drawn.push(corners.map(|c| {
                        let (u, v, y) = (us[c[0]], vs[c[1]], tops[n(c)]);
                        [u, if above { js::max(y, over(u, v)) } else { y }, v]
                    }));
                }
            }
        }
        Some(Self { e, line, land, floor, others, us, vs, beside, laid, drawn })
    }
    fn draw(&self, b: &Batch, roof: Roof, road: Road) {
        let Self { e, line, land, floor, others, us, vs, beside, laid, drawn } = self;
        let front = -e.length / 2.;
        // The way to another exit stays open.
        let passed = |u: f64, v: f64| {
            let [x, z] = floor.at(u, v);
            others.iter().any(|o| {
                let [p, q] = local(o, x, z);
                js::abs(p) < o.width / 2. + 2.4 && q > -o.length / 2. - 5. && q < o.length / 2. + 1.
            })
        };
        street_materials(&b.kit);
        // The blocks of the pavement that it runs on from.
        let [x, z] = floor.at(0., front);
        let tone = crate::scene::props::placing::paving(v3(x, land.ground(x, z), z)).blocks;
        for cell in drawn {
            let [p, q, r, t] = floor.world(*cell);
            paved(b, SIDEWALK, [p, q, r], tone);
            paved(b, SIDEWALK, [p, r, t], tone);
        }
        if !floor.apron.court {
            guide_way(b, *land, e, floor, road);
        }
        // Away from the street the walk ends at a kerb, with a hedge behind some.
        let rng = random(js::abs(e.x * 7. + e.z * 13.) + 5.);
        let green = rng.next() < 0.45;
        let open = walk(e).filter(|_| floor.apron.court).map(|w| w[0]);
        for (o, i) in [(-1., 0), (1., us.len() - 2)] {
            // There the pavement goes on to the street, and the studs with it.
            if open == Some(o) {
                continue;
            }
            let ways = &beside[usize::from(o > 0.)];
            let edge = if o < 0. { us[0] } else { us[us.len() - 1] };
            for j in 0..vs.len() - 1 {
                let mid = (vs[j] + vs[j + 1]) / 2.;
                let [x, z] = floor.at(edge + o * 0.5, mid);
                let end = ways[j].top.is_none() && ways[j + 1].top.is_none() && laid[i * vs.len() + j];
                if !end || land.paving(x, z).is_finite() || road(x, z, 0.6) || roof(x, z) > f64::NEG_INFINITY || closed(line, *land, [x, z]) || passed(edge + o * 0.5, mid) {
                    continue;
                }
                let y = floor.level(edge, mid);
                let [p, q] = floor.at(edge + o * 0.06, mid);
                b.block(Mat::GRANITE, p, y + 0.01, q, 0.12, 0.16, vs[j + 1] - vs[j], 0xb3b1aa, e.yaw);
                // None beside the way out itself, where a hedge would hide the sign.
                if green && mid > front - 1. {
                    let n = js::max(1., js::round((vs[j + 1] - vs[j]) / 0.62));
                    for k in js::range(0., n) {
                        let [p, q] = floor.at(edge + o * 0.52, vs[j] + (vs[j + 1] - vs[j]) * (k + 0.5) / n);
                        bush(b, true, v3(p, land.ground(p, q), q), [0.86 + rng.next() * 0.14, 0.78 + rng.next() * 0.12], [rng.next(), rng.next()]);
                    }
                }
            }
        }
    }
}
fn closed(line: &str, land: &dyn Land, [x, z]: [f64; 2]) -> bool {
    land.water(x, z) || land.on_track(x, z, 1., 1., 0.) || plaza::paved(x, z, 0.) || square_ground(x, z, 0.) || lot_ground(line, x, z)
}
/// The cuts with those of the apron instead of their own as far as it reaches. The ends stay.
fn through(mut all: Vec<f64>, seam: &[f64]) -> Vec<f64> {
    let (first, last) = (all[0], all[all.len() - 1]);
    let (a, b) = (seam[0], seam[seam.len() - 1]);
    all.retain(|x| *x == first || *x == last || *x < a || *x > b);
    all.extend(seam.iter().copied().filter(|x| *x > first && *x < last));
    all.sort_by(f64::total_cmp);
    join([all, vec![], vec![]])
}

/// Guide blocks from the foot of the mouth to the pavement of the street, where
/// `subway_entrances` leaves them in the middle of the walk (1127, 1125).
fn guide_way(b: &Batch, land: &dyn Land, e: &Entry, floor: &ExitFloor, road: Road) {
    let way = |from: [f64; 2], out: [f64; 2]| way(land, floor, road, from, out);
    let (half, front) = (e.width / 2., -e.length / 2.);
    let steps = floor.steps;
    let foot = front - if steps > 0. { steps_reach(e, steps) + 0.45 } else { e.apron[2] };
    let ahead = way([0., front], [0., -1.]);
    let beside = |o: f64, v: f64| way([o * half, v], [o, 0.]);
    // A pavement this near has its own way already.
    let near = [-1., 1.].map(|o| beside(o, front - 0.9)).into_iter().any(|w| w.top.is_some() && w.far <= 5.);
    if near || ahead.top.is_some() && ahead.far <= e.apron[2] + 6. && steps == 0. {
        return;
    }
    let turn = js::min(foot - 0.6, front - e.apron[2] - 0.15);
    // Straight on, or round one corner to the nearer side.
    let mut points = vec![[0., foot]];
    if ahead.top.is_some() {
        points.push([0., front - ahead.far - 0.9]);
    } else {
        let near = [-1., 1.].map(|o| (o, beside(o, turn))).into_iter().filter(|w| w.1.top.is_some()).min_by(|a, b| a.1.far.total_cmp(&b.1.far));
        let Some((o, w)) = near else { return };
        points.extend([[0., turn], [o * (half + w.far + 0.9), turn]]);
    }
    let last = points[points.len() - 1];
    if floor.paving(last[0], last[1]).is_none() {
        return;
    }
    for (k, leg) in points.windows(2).enumerate() {
        let ([u0, v0], [u1, v1]) = (leg[0], leg[1]);
        let long = js::hypot(&[u1 - u0, v1 - v0]);
        if long < 0.3 {
            continue;
        }
        let (du, dv) = ((u1 - u0) / long, (v1 - v0) / long);
        // The corner is a square of studs.
        let (from, to) = (if k > 0 { 0.3 } else { 0. }, if k + 2 < points.len() { long - 0.3 } else { long });
        let shut = |x: f64, z: f64| road(x, z, 0.1);
        let on = |t: f64| [u0 + du * t, v0 + dv * t];
        floor.strip(b, Mat::RIBS, on(from), on(to), 0.15, &shut);
        if k + 2 < points.len() {
            floor.strip(b, Mat::BUMPS, on(long - 0.3), on(long + 0.3), 0.3, &shut);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_walk_runs_on_to_the_street_beside_it() {
        let met = |far: f64| Reach { far, top: Some(1.) };
        let none = Reach { far: STREET, top: None };
        // Most ways meet the street, so the one that passes a gap ends with them.
        assert_eq!(side(&[met(6.), met(6.5), none], BESIDE, NEXT[0]), [met(6.), met(6.5), Reach { far: 6.5, top: None }]);
        // One corner alone does not draw the whole walk out to it.
        assert_eq!(side(&[met(9.), none, none], BESIDE, NEXT[0]), [Reach { far: BESIDE, top: None }; 3]);
        assert_eq!(side(&[met(2.), none, none], BESIDE, NEXT[0])[0], met(2.));
        // A street at an angle is met all along, up to the first jump.
        let skew: Vec<_> = (0..12).map(|i| met(2. + f64::from(i))).collect();
        assert_eq!(side(&skew, BESIDE, NEXT[0]), skew);
        assert_eq!(side(&[met(4.), met(4.), met(4.), met(9.)], BESIDE, NEXT[0])[3], Reach { far: 4., top: None });
        // A street aslant is met all along, one round a corner is not.
        let slant = [met(1.), met(2.5), met(4.), met(5.5), met(7.)];
        assert_eq!(side(&slant, BESIDE, NEXT[0]), slant);
        assert_eq!(side(&[met(1.), met(1.), met(1.), met(15.)], BESIDE, NEXT[0])[3], Reach { far: 1., top: None });
    }

    /// A map of cells, row by row: `m`outh, `a`pron, `s`treet, `w`alk, steep `/`.
    fn cells(rows: &[&str]) -> (Vec<Piece>, [usize; 2]) {
        let size = [rows.len(), rows[0].len()];
        let mut out = vec![Piece::None; (size[0] + 1) * (size[1] + 1)];
        for (i, row) in rows.iter().enumerate() {
            for (j, c) in row.chars().enumerate() {
                out[index(size, i, j)] = match c {
                    'm' => Piece::Mouth,
                    'a' => Piece::Apron,
                    's' => Piece::Street,
                    'w' => Piece::Walk,
                    '/' => Piece::Steep,
                    _ => Piece::None,
                };
            }
        }
        (out, size)
    }
    #[test]
    fn steep_ground_leaves_no_hole_in_the_walk() {
        let (mut all, size) = cells(&["mww/ws", "aw//w.", "ww///."]);
        fill(&mut all, size);
        // Between paving they are laid, at the outer edge they are not.
        assert_eq!(all, cells(&["mwwwws", "awwww.", "ww...."]).0);
        // A whole bank is no hole.
        let (mut all, size) = cells(&["w//////w"]);
        fill(&mut all, size);
        assert_eq!(all, cells(&["w......w"]).0);
    }
    #[test]
    fn nothing_is_paved_where_nobody_comes_from_the_exit() {
        let (all, size) = cells(&["maww.w", "aaww.w", "....ww"]);
        let count = |left: &dyn Fn(usize, usize, usize) -> bool| reached(&all, size, left).iter().filter(|r| **r).count();
        assert_eq!(count(&|_, _, _| true), 4);
        assert_eq!(count(&|_, _, _| false), 0);
    }

    #[test]
    fn nothing_grows_between_an_exit_and_its_street() {
        // The street runs along the side of the exit, 16 m from its wall.
        let street = |[u, _]: [f64; 2]| (18. ..21.).contains(&u);
        let stands = |at: [f64; 2]| !out_to_street([2., 4.], at, 1., &street);
        assert!(!stands([9., 0.]) && !stands([17., -8.]));
        // On the other side, past its ends and beyond the street.
        assert!(stands([-9., 0.]) && stands([9., 20.]) && stands([30., 0.]));
        // One that is too far off is not walked to.
        assert!(!out_to_street([2., 4.], [9., 0.], 1., &|[u, _]| u > 26.));
    }

    #[test]
    fn cuts_keep_the_edges_of_the_exit() {
        let all = join([cuts(-5., -1.5, CUT), cuts(-1.5, 1.5, CUT), cuts(1.5, 9., CUT)]);
        assert!(all.contains(&-1.5) && all.contains(&1.5) && all[0] == -5. && all[all.len() - 1] == 9.);
        assert!(all.windows(2).all(|w| w[1] > w[0] && w[1] - w[0] < 1.31));
        // Along the apron the walk has its cuts and no others.
        let seam = [-3., -1., 1., 3.];
        let met = through(all.clone(), &seam);
        assert!(met[0] == -5. && met[met.len() - 1] == 9. && met.windows(2).all(|w| w[1] > w[0]));
        assert_eq!(met.iter().copied().filter(|x| (-3. ..=3.).contains(x)).collect::<Vec<_>>(), seam);
    }
}
