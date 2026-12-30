//! `src/scene/line1-lineside.ts`.
use super::geometry::{Batch, P, ProfilePoint, Sweep, random};
use super::guro_junction::{guro_beside, guro_beyond};
use super::guro_yard::guro_layout;
use super::off_tracks::on_siding;
use super::pine::pine;
use super::seoul_facades::tree;
use super::stations::neighbour::bush_beside;
use super::verge::{Barrier, FOLIAGE, Place, VergeLand, barrier, verge_land};
use super::way::gap_at;
use crate::course::Course;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::seoul::line1_lineside::{GROVES, Grove, House, LINESIDE, LinesideRow, LowHall, PINES, SEEN_AGAIN, SEEN_ON_FILM, SHEDS};
use crate::seoul::map::l1::open_roads;
use std::sync::{Arc, Mutex};

// Mapped and filmed walls which stand clear of the tracks, often beyond
// the sidings. Their lines are fixed in the world, so both directions and
// every service of Line 1 see the same wall.
fn style(finish: &str) -> &'static str {
    match finish {
        "block" | "retaining" => "blockWall",
        "low" => "low",
        "tall" => "upright",
        "panel" => "greenPanel",
        "greenPane" => "greenPane",
        "grey" => "grey",
        "pastel" => "pastel",
        "foldedPale" => "foldedPale",
        "greenMesh" => "greenMesh",
        "twoTier" => "twoTier",
        "darkRib" => "darkRib",
        "yellowGreen" => "yellowGreen",
        _ => unreachable!("lineside finish {finish}"),
    }
}
/// The fences between Byeongjeom and Seodongtan are bright green, on posts with
/// arms (t-geiZME6lo 162-201 s). The one at Gasan keeps its straight posts. The wall
/// opposite the platform of Namyeong has pale blue folds (19243).
fn seen_again(finish: &str, xz: &[f64]) -> Option<&'static str> {
    match finish {
        "greenMesh" if xz[0] > 5000. && xz[1] > 40000. => Some("armMesh"),
        "retaining" if xz[..2] == [-616.9, 2710.2] => Some("louvreCap"),
        _ => None,
    }
}
/// At its corner the mapped wall of Namyeong comes to 2.84 m from the outermost track,
/// into the footing of a mast there. The app has that corner half a metre farther out.
fn set_back(xz: &[f64]) -> Vec<f64> {
    const CORNER: [f64; 2] = [-615.3, 2888.8];
    xz.chunks_exact(2).flat_map(|p| [if *p == CORNER { p[0] - 0.5 } else { p[0] }, p[1]]).collect()
}
/// The fence before Seodongtan runs on across the throat of the depot in the row. The app ends it
/// before the first lead there, 3 m from its rails on the map.
fn before_the_leads(xz: &[f64]) -> &[f64] {
    const LEAD: [f64; 2] = [5832.5, 40752.1];
    xz.chunks_exact(2).position(|p| *p == LEAD).map_or(xz, |i| &xz[..2 * (i + 1)])
}
/// Chainage, distance to the right and level above the rail.
pub type Pin = [f64; 3];
#[derive(Clone, Debug, PartialEq)]
pub struct Wall {
    pub style: &'static str,
    pub shrubs: f64,
    /// Foot of the wall above the rail where it stands on a bank, or 0.
    pub bank: f64,
    pub seed: f64,
    pub pins: Vec<Pin>,
}

fn locate(c: &Course, coarse: &[[f64; 3]], x: f64, z: f64) -> Option<Pin> {
    let (mut best, mut d) = (f64::INFINITY, 0.);
    for [s, u, v] in coarse {
        let q = (x - u) * (x - u) + (z - v) * (z - v);
        if q < best {
            (best, d) = (q, *s);
        }
    }
    if best > 90. * 90. {
        return None;
    }
    let mut f = c.frame(d);
    for _ in 0..4 {
        d = js::max(0., js::min(c.length, d + (x - f.x) * f.dx + (z - f.z) * f.dz));
        f = c.frame(d);
    }
    let right = f.flat((z - f.z) * f.dx - (x - f.x) * f.dz);
    if js::abs(right) > 75. || js::abs((x - f.x) * f.dx + (z - f.z) * f.dz) > 1. {
        return None;
    }
    Some([d, right, f.y])
}

type Saved = (Option<Arc<VergeLand>>, Arc<Vec<Wall>>);
/// The walls of a course and the land they were set on. The second is for tests, with the side
/// tracks left out.
#[derive(Default)]
struct Cache([Mutex<Option<Saved>>; 2]);

pub fn lineside_walls(c: &Course) -> Arc<Vec<Wall>> {
    if !line_one(c) {
        return Arc::default();
    }
    let land = verge_land(c);
    let cache = c.memo.get(Cache::default);
    #[cfg(test)]
    let blind = usize::from(super::off_tracks::BLIND.get());
    #[cfg(not(test))]
    let blind = 0;
    let mut saved = cache.0[blind].lock().unwrap();
    if let Some((at, walls)) = &*saved {
        if at.as_ref().map(Arc::as_ptr) == land.as_ref().map(Arc::as_ptr) {
            return walls.clone();
        }
    }
    let walls = Arc::new(find(c, land.as_deref(), !WEB_LOOK));
    *saved = Some((land, walls.clone()));
    walls
}
/// Whether the course is one of the services of Line 1.
fn line_one(c: &Course) -> bool {
    matches!(c.line.code.as_str(), "K1" | "K1S" | "K1D" | "K1G")
}
/// Distance, x and z of the course every 40 m.
fn coarse_line(c: &Course) -> Vec<[f64; 3]> {
    let at = |d| {
        let f = c.frame(d);
        [d, f.x, f.z]
    };
    js::through(0., c.length, 40.).map(at).collect()
}
/// Half a train and the room to a wall.
const CLEAR: f64 = 1.95;
/// Axes of the roads of the line near its own level.
fn roads_at(c: &Course, d: f64) -> Vec<f64> {
    let roads = open_roads(c, d).into_iter().flatten().filter(|[_, up]| js::abs(*up) < 4.).map(|[r, _]| r);
    let yard = guro_layout(c, d).into_iter().flat_map(|yard| yard.positions);
    roads.chain([0., gap_at(c, d)]).chain(yard).collect()
}
/// Where a wall mapped at `x` stands clear of the trains on every road of the line: a little
/// further out if its mapped line brushes one, and nowhere if it runs onto the rails.
fn off_the_roads(c: &Course, d: f64, x: f64) -> Option<f64> {
    let roads = roads_at(c, d);
    let close = |x: f64| roads.iter().copied().filter(|r| js::abs(x - r) < CLEAR - 1e-6).reduce(|p, q| if js::abs(x - q) < js::abs(x - p) { q } else { p });
    let Some(road) = close(x) else { return Some(x) };
    let out = road + if x < road { -CLEAR } else { CLEAR };
    (js::abs(out - x) < 0.8 && close(out).is_none()).then_some(out)
}
fn find(c: &Course, land: Option<&VergeLand>, again: bool) -> Vec<Wall> {
    let mut walls = vec![];
    let coarse = coarse_line(c);
    let blocked = |x: f64, z: f64| {
        land.is_some_and(|l| l.water.as_ref().is_some_and(|f| f(x, z)) || l.rail_pier_clear.as_ref().is_some_and(|f| !f(x, z, 0.25)))
    };
    let more: &[LinesideRow] = if again { SEEN_AGAIN } else { &[] };
    let film: &[LinesideRow] = if again { SEEN_ON_FILM } else { &[] };
    for (seed, &(_, finish, shrubs, xz, bank)) in LINESIDE.iter().chain(more).chain(film).enumerate() {
        let xz = if again { before_the_leads(xz) } else { xz };
        let look = seen_again(finish, xz).filter(|_| again).unwrap_or_else(|| style(finish));
        let moved = (look == "louvreCap").then(|| set_back(xz));
        let xz = moved.as_deref().unwrap_or(xz);
        let mut flush = |pins: &mut Vec<Pin>, bank: f64| {
            let mut pins = std::mem::take(pins);
            if pins.len() < 2 {
                return;
            }
            if pins[0][0] > pins[pins.len() - 1][0] {
                pins.reverse();
            }
            // Drop the few pins which double back on a tight bend.
            let mut far = f64::NEG_INFINITY;
            pins.retain(|p| {
                let ahead = p[0] > far + 0.5;
                far = js::max(far, p[0]);
                ahead
            });
            if pins.len() > 1 && pins[pins.len() - 1][0] - pins[0][0] > 12. {
                walls.push(Wall { style: look, shrubs, bank, seed: seed as f64, pins });
            }
        };
        let mut pins: Vec<Pin> = vec![];
        let mut earth = bank;
        for (i, leg) in xz.windows(4).step_by(2).enumerate() {
            let [a, b, u, v] = [leg[0], leg[1], leg[2], leg[3]];
            let n = js::max(1., js::ceil(js::hypot(&[u - a, v - b]) / 9.));
            for j in js::range_to(if i > 0 { 1. } else { 0. }, n) {
                let (x, z) = (a + (u - a) * j / n, b + (v - b) * j / n);
                // Streets pass through the line of the wall.
                let Some([d, right, y]) = locate(c, &coarse, x, z).filter(|p| !c.tunnel(p[0]) && !blocked(x, z)) else {
                    flush(&mut pins, earth);
                    continue;
                };
                let Some(right) = off_the_roads(c, d, right) else {
                    flush(&mut pins, earth);
                    continue;
                };
                // Nor does it run across a road between two of its points.
                if pins.last().is_some_and(|p| roads_at(c, d).iter().any(|r| (p[1] - r) * (right - r) < 0.)) {
                    flush(&mut pins, earth);
                }
                // Beside a road without room for the earth at its foot the wall goes down on its own.
                let room = roads_at(c, d).iter().map(|r| js::abs(r - right)).fold(f64::INFINITY, js::min) - CLEAR;
                let filled = if bank != 0. && room > foot(bank)[2][0] { bank } else { 0. };
                if filled != earth {
                    let last = pins.last().copied();
                    flush(&mut pins, earth);
                    // Both parts meet in the same point.
                    pins.extend(last);
                    earth = filled;
                }
                // They stand on the formation, or higher where the ground does. The
                // footing reaches down the bank.
                let rise = land.and_then(|l| l.ground.as_ref()).map_or(-0.6, |ground| ground(x, z) - y);
                let pin = [d, right, js::or(bank, js::max(-0.6, js::min(2.4, rise)))];
                // It is open where a side track of the map runs along or through it.
                if again {
                    let from = pins.last().copied().unwrap_or(pin);
                    let steps = js::max(1., js::ceil(js::abs(d - from[0])));
                    let taken = |k: f64| on_siding(c, from[0] + (d - from[0]) * k / steps, from[1] + (right - from[1]) * k / steps);
                    if js::range_to(0., steps).any(taken) {
                        flush(&mut pins, earth);
                        if on_siding(c, d, right) {
                            continue;
                        }
                    }
                }
                pins.push(pin);
            }
        }
        flush(&mut pins, earth);
    }
    walls
}

fn along(pins: &[Pin], k: usize) -> impl Fn(f64) -> f64 + '_ {
    move |d| {
        let mut i = 1;
        while i < pins.len() - 1 && pins[i][0] < d {
            i += 1;
        }
        let (p, q) = (pins[i - 1], pins[i]);
        let t = js::max(0., js::min(1., (d - p[0]) / (q[0] - p[0])));
        p[k] + (q[k] - p[k]) * t
    }
}

/// Section of the bank: distance out from the wall and level above the rail.
fn foot(bank: f64) -> [[f64; 2]; 3] {
    let reach = js::min(2.4, bank * 0.8);
    [[0.12, bank + 0.1], [reach * 0.45, bank * 0.62], [reach, -0.6]]
}
fn bank_at(bank: f64, out: f64) -> f64 {
    let [p, q, r] = foot(bank);
    let (u, v) = if out < q[0] { (p, q) } else { (q, r) };
    u[1] + (v[1] - u[1]) * js::min(1., (out - u[0]) / (v[0] - u[0]))
}

struct Stand {
    d: f64,
    x: f64,
    z: f64,
    height: f64,
    seed: f64,
    pine: bool,
}
struct Stands(Vec<Stand>);
/// Trees of the rows, counted along the row so that both directions agree.
fn line_trees(c: &Course) -> &[Stand] {
    let find = || {
        let mut list = vec![];
        if !line_one(c) {
            return Stands(list);
        }
        let coarse = coarse_line(c);
        let more: &[Grove] = if WEB_LOOK { &[] } else { PINES };
        for (n, &(_, height, gap, xz)) in GROVES.iter().chain(more).enumerate() {
            // The films show pines in the first grove, north of Doksan, and in the added one.
            let is_pine = !WEB_LOOK && (n == 0 || n >= GROVES.len());
            let rng = random(n as f64 * 6151. + 11.);
            let mut rest = gap * rng.next();
            for leg in xz.windows(4).step_by(2) {
                let [a, b, u, v] = [leg[0], leg[1], leg[2], leg[3]];
                let length = js::hypot(&[u - a, v - b]);
                while rest < length {
                    let t = rest / length;
                    let out = (rng.next() - 0.5) * js::min(3., gap);
                    let x = a + (u - a) * t + (v - b) / length * out;
                    let z = b + (v - b) * t - (u - a) / length * out;
                    let seed = js::floor(rng.next() * 1e9);
                    let height = height * (0.72 + rng.next() * 0.5);
                    if let Some([d, ..]) = locate(c, &coarse, x, z).filter(|p| !c.tunnel(p[0])) {
                        list.push(Stand { d, x, z, height, seed, pine: is_pine });
                    }
                    rest += gap * (0.6 + rng.next() * 0.8);
                }
                rest -= length;
            }
        }
        Stands(list)
    };
    &c.memo.peek(find).0
}

/// A long low building: its two ends along the line and across it, its height
/// and its depth.
struct Shed {
    ends: [f64; 2],
    across: [f64; 2],
    top: f64,
    depth: f64,
    house: Option<House>,
}
struct Sheds(Vec<Shed>);
fn line_sheds(c: &Course) -> &[Shed] {
    let find = || {
        if !line_one(c) {
            return Sheds(vec![]);
        }
        let coarse = coarse_line(c);
        let shed = |&(_, top, depth, [x, z, u, v], house): &LowHall| {
            let (p, q) = (locate(c, &coarse, x, z)?, locate(c, &coarse, u, v)?);
            if c.tunnel(p[0]) || p[1] * q[1] <= 0. {
                return None;
            }
            let (n, f) = if p[0] < q[0] { (p, q) } else { (q, p) };
            Some(Shed { ends: [n[0], f[0]], across: [n[1], f[1]], top, depth, house })
        };
        Sheds(SHEDS.iter().filter_map(shed).collect())
    };
    &c.memo.peek(find).0
}
fn draw_shed(b: &Batch, a: f64, z: f64, &Shed { ends: [first, last], across: [p, q], top, depth, house }: &Shed) {
    let (from, to) = (js::max(a, first), js::min(z, last));
    if from >= to {
        return;
    }
    let s = js::sign(p);
    let x = |d: f64| p + (q - p) * (d - first) / (last - first);
    let sweep = |key: Mat, points: &[ProfilePoint], color: u32| {
        b.sweep_with(key, from, to, points, color, 2.4, 8., Sweep { shift: Some(&x), ..Sweep::default() });
    };
    let strip = |low: f64, high: f64, out: f64, color: u32, key: Mat| sweep(key, &[P(-s * out, low), P(-s * out, high)], color);
    let outline = [P(0., -5.), P(0., top), P(s * depth, top), P(s * depth, -5.)];
    if let Some(House { floors, wall, band }) = house {
        let storey = (top - 0.5) / floors;
        sweep(Mat::BASE, &outline, wall);
        strip(top - 0.3, top, 0.12, band, Mat::BASE);
        for i in js::range(0., floors) {
            let y = i * storey + 0.95;
            strip(y, y + 1.35, 0.03, 0x55676b, Mat::STEEL);
            strip(y + 1.35, y + 1.6, 0.09, band, Mat::BASE);
            strip(y - 0.14, y, 0.09, band, Mat::BASE);
        }
        // Brickwork between the windows, counted from one end.
        let n = js::max(2., js::round((last - first) / 3.));
        let bay = (last - first) / n;
        for i in js::range_to(0., n) {
            let d = first + i * bay;
            if d >= from && d <= to {
                b.box_(Mat::BASE, d, x(d) - s * 0.03, top / 2., 0.12, top - 0.3, if i % n != 0. { 0.55 } else { 0.9 }, wall);
            }
        }
        for d in [first, last] {
            if d >= from && d <= to {
                b.box_(Mat::BASE, d, x(d) + s * depth / 2., (top - 5.) / 2., depth, top + 5., 0.12, wall);
            }
        }
        return;
    }
    sweep(Mat::BASE, &outline, 0xdcdcd6);
    sweep(Mat::BASE, &[P(-s * 0.35, top + 0.12), P(s * (depth + 0.35), top + 0.12)], 0x7f9b90);
    strip(top - 0.35, top + 0.12, 0.35, 0x6d8a80, Mat::BASE);
    strip(top - 1.35, top - 0.6, 0.03, 0x8d5248, Mat::BASE);
    strip(top - 2.5, top - 2.05, 0.03, 0x8d5248, Mat::BASE);
    strip(top - 3.9, top - 2.8, 0.03, 0x66787f, Mat::STEEL);
    for i in (0..).map(f64::from).take_while(|i| first + 2. + i * 3.2 < last) {
        let d = first + 2. + i * 3.2;
        if d >= from && d < to {
            b.box_(Mat::BASE, d, x(d) - s * 0.05, top - 3.35, 0.1, 1.14, if i % 3. != 0. { 0.1 } else { 0.75 }, 0xdcdcd6);
        }
    }
    for d in [first, last] {
        if d >= from && d <= to {
            b.box_(Mat::BASE, d, x(d) + s * depth / 2., (top - 5.) / 2., depth, top + 5., 0.12, 0xd3d3cd);
        }
    }
}

/// One of the `walls` between `a` and `z`, without its bank and its shrubs.
pub(crate) fn draw_wall(b: &Batch, walls: &[Wall], wall: &Wall, a: f64, z: f64) {
    let pins = &wall.pins;
    let (first, last) = (pins[0][0], pins[pins.len() - 1][0]);
    if first >= z || last <= a {
        return;
    }
    let (x, lift) = (along(pins, 1), along(pins, 2));
    let side = if x((first + last) / 2.) < 0. { -1. } else { 1. };
    let run = Barrier { first, last, side, style: wall.style, a: js::max(a, first), z: js::min(z, last) };
    // A pier or a street in its line parts a wall, but does not end it.
    let ends = [pins[0], pins[pins.len() - 1]];
    let free = ends.map(|p| {
        !walls.iter().any(|w| {
            let (near, far) = (w.pins[0], w.pins[w.pins.len() - 1]);
            w.pins != *pins && [near, far].iter().any(|q| js::abs(q[0] - p[0]) < 24. && js::abs(q[1] - p[1]) < 3.)
        })
    });
    barrier(b, &run, side, &x, Some(Place { x: &x, lift: &lift, deep: 7., free }));
}

/// Does the crown of this tree reach into a train on one of the roads beside it? `planting_clear`
/// looks round the trunk only, and does not know the raised roads south of Guro, nor those which run on
/// past the end of the fork.
fn in_a_train(c: &Course, t: &Stand, ground: f64, crown: f64) -> bool {
    const TRAIN: [f64; 2] = [1.8, 4.1];
    let roads = [[0., 0.], [gap_at(c, t.d), c.beside(t.d)]].into_iter().chain(open_roads(c, t.d).into_iter().flatten());
    let roads = roads.chain(guro_beside(c, t.d)).chain(guro_beyond(c, t.d));
    let rail = c.frame(t.d).y;
    let mut level = roads.filter(|[_, rise]| (ground - TRAIN[1]..ground + t.height).contains(&(rail + rise)));
    level.any(|[x, _]| {
        let p = c.place(t.d, x * c.layout_sign(t.d), 0.);
        js::hypot(&[p.x - t.x, p.z - t.z]) < crown + TRAIN[0]
    })
}

pub fn line1_lineside(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let land = verge_land(c);
    for shed in line_sheds(c) {
        draw_shed(b, a, z, shed);
    }
    if let Some((land, ground)) = land.as_ref().and_then(|l| Some((l, l.ground.as_ref()?)))
        && b.kit.has(FOLIAGE)
    {
        for t in line_trees(c).iter().filter(|t| t.d >= a && t.d < z) {
            let low = t.height < 4.3;
            let width = t.height * if low { 1.05 } else { 0.72 };
            if in_a_train(c, t, ground(t.x, t.z), width / 2.) {
                continue;
            }
            if (land.planting_clear)(t.x, t.z, if low { 0.8 } else { width * 0.4 }) {
                let y = ground(t.x, t.z) - 0.12;
                if t.pine {
                    pine(b, t.x, y, t.z, t.height, &random(t.seed));
                } else {
                    tree(b, t.x, y, t.z, t.height, &random(t.seed), width, low);
                }
            }
        }
    }
    let walls = lineside_walls(c);
    for wall in walls.iter() {
        let (pins, shrubs, bank) = (&wall.pins, wall.shrubs, wall.bank);
        let (first, last) = (pins[0][0], pins[pins.len() - 1][0]);
        if first >= z || last <= a {
            continue;
        }
        let (x, lift) = (along(pins, 1), along(pins, 2));
        let side = if x((first + last) / 2.) < 0. { -1. } else { 1. };
        draw_wall(b, &walls, wall, a, z);
        // Earth runs from the foot of the wall down to the formation.
        if bank != 0. {
            let mut slope = foot(bank).map(|[u, y]| P(-side * u, y));
            if side > 0. {
                slope.reverse();
            }
            b.sweep_with(Mat::STONE, js::max(a, first), js::min(z, last), &slope, 0x7b7c69, 2.4, 2., Sweep { shift: Some(&x), ..Sweep::default() });
        }
        if shrubs == 0. || !b.kit.has(FOLIAGE) {
            continue;
        }
        let dense = shrubs > 1.;
        // Slots are counted from the same end in both directions.
        let hedge = bank > 0. && dense;
        let pitch = if hedge { 0.8 } else if dense { 1.7 } else { 4.3 };
        let origin = if c.dir > 0. { first } else { last };
        for i in (0..).map(f64::from).take_while(|i| i * pitch < last - first) {
            let rng = random(js::imul(wall.seed as i32 + 1, 7919) as f64 + i * 104729.);
            let d = origin + c.dir * (i + rng.next() * 0.8) * pitch;
            if d < a || d >= z || d < first || d > last || rng.next() < if dense { 0.08 } else { 0.3 } {
                continue;
            }
            let width = if hedge { 2.3 } else { 1.7 } + rng.next() * 1.1;
            let out = if hedge {
                0.35 + rng.next() * 1.7
            } else if bank != 0. {
                0.7 + rng.next() * 1.3
            } else {
                1.35 + rng.next() * 0.5
            };
            let p = b.coord(d, x(d) - side * out, if bank != 0. { bank_at(bank, out) - 0.1 } else { lift(d) - 0.1 });
            if land.as_ref().is_some_and(|l| !(l.planting_clear)(p.x, p.z, width)) {
                continue;
            }
            // The twigs stay clear of the trains on the nearest road.
            let height = if hedge { 2. } else if dense { 1.7 } else { 1.1 } + rng.next() * 1.1;
            let Some(width) = bush_beside(c, d, x(d) - side * out, width) else { continue };
            tree(b, p.x, p.y, p.z, height, &rng, width, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::rail_signals::places::rails;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use crate::seoul::noise::SECTIONS;

    /// The fences towards Seodongtan have arms that lean away from the track, for trains
    /// of both directions. Every other wall stays as it was.
    #[test]
    fn arms_of_the_seodongtan_fence_lean_away() {
        // `barrier` counts across from the line of the posts, away from the track.
        let head = |name: &str| {
            let section = &SECTIONS.iter().find(|s| s.0 == name).unwrap().1;
            let high = section.strips.iter().flat_map(|s| &s.points).filter(|p| p[1] > section.top - 0.15);
            high.map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max)
        };
        assert!(head("armMesh") > head("greenMesh") + 0.25);
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { data.route("K1D").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "K1D", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let (old, mut new) = (find(&c, None, false), find(&c, None, true));
            // The rows that only this one has are looked at below.
            new.retain(|w| w.seed < LINESIDE.len() as f64);
            assert_eq!(old.len(), new.len());
            let (mut fences, mut stopped) = (0, 0);
            for (p, q) in old.iter().zip(&new) {
                if q.style == "louvreCap" {
                    // The same wall with its corner a little farther out.
                    assert_eq!((p.style, p.pins.len(), p.shrubs, p.bank), ("blockWall", q.pins.len(), q.shrubs, q.bank));
                    assert!(p.pins.iter().zip(&q.pins).all(|(p, q)| js::hypot(&[p[0] - q[0], p[1] - q[1]]) < 0.6_f64));
                    continue;
                }
                assert_eq!((p.shrubs, p.bank), (q.shrubs, q.bank));
                // The fence stops before the leads of the depot, and is the same up to there.
                let short = q.style == "armMesh" && q.pins.len() < p.pins.len();
                assert!(if short { q.pins.iter().all(|pin| p.pins.contains(pin)) } else { p.pins == q.pins });
                stopped += usize::from(short);
                if q.style != "armMesh" {
                    assert_eq!(p.style, q.style);
                    continue;
                }
                assert_eq!(p.style, "greenMesh");
                fences += 1;
            }
            assert!((2..=4).contains(&fences), "{dir}: {fences}");
            assert_eq!(stopped, 1, "{dir}");
        }
    }

    /// The walls of Namyeong and Singil read from photographs: found by the trains of both
    /// directions, on one side, one after the other, and clear of every track.
    #[test]
    fn walls_of_namyeong_and_singil_stand_clear() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut wrong: Vec<String> = vec![];
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { data.route("K1").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "K1", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let mut walls = find(&c, None, true);
            let again = LINESIDE.len()..LINESIDE.len() + SEEN_AGAIN.len();
            walls.retain(|w| again.contains(&(w.seed as usize)) || w.style == "louvreCap");
            // Style and the least length in metres.
            for (style, least) in [("louvreCap", 200.0_f64), ("twoTier", 25.0_f64), ("darkRib", 18.0_f64), ("greenPane", 55.0_f64)] {
                let of: Vec<&Wall> = walls.iter().filter(|w| w.style == style).collect();
                let long: f64 = of.iter().map(|w| w.pins[w.pins.len() - 1][0] - w.pins[0][0]).sum::<f64>();
                println!("{dir} {style}: {} walls, {long:.0} m", of.len());
                if long < least {
                    wrong.push(format!("{dir} {style}: {long:.0} m"));
                }
                for pin in of.iter().flat_map(|w| &w.pins) {
                    let near: f64 = rails(&c, pin[0]).into_iter().map(|x| (x - pin[1]).abs()).fold(f64::INFINITY, f64::min);
                    if near < 2.35_f64 + 0.15_f64 {
                        wrong.push(format!("{dir} {style} {:.0}: {near:.2} m from a track", pin[0]));
                    }
                }
            }
            let mut row: Vec<&Wall> = walls.iter().filter(|w| w.style != "louvreCap").collect();
            row.sort_by(|p, q| p.pins[0][0].total_cmp(&q.pins[0][0]));
            for pair in row.windows(2) {
                let (p, q) = (pair[0].pins[pair[0].pins.len() - 1], pair[1].pins[0]);
                if (q[0] - p[0]).abs() > 12.0_f64 || p[1] * q[1] <= 0.0_f64 {
                    wrong.push(format!("{dir}: {} ends at {p:.1?}, {} begins at {q:.1?}", pair[0].style, pair[1].style));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
}
