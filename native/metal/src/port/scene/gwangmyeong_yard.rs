//! 광명역 구내의 선로와 양 끝의 터널.
//!
//! The eight roads of the hall run on into the tunnels at both ends, where the
//! refuge roads join the high-speed pair and the shuttle roads the depot leads.
//! Everything lies on the axis of the hall instead of the player's line, so a
//! train sees the same yard in both directions. Plan: OSM, see
//! scripts/seoul/gwangmyeong-yard.py. The mouths follow
//! commons.wikimedia.org/wiki/File:Busan-bound_KTX_emerging_from_Gwangmyeong_Station's_northern_tunnel.JPG,
//! the bores in the north the section of the 광명터널 in 지하구조물 순례 (한국터널공학회지 9-4).
//! Levels and the length of the open boxes are estimates.
use crate::scene::wire_height::wire_height;
use super::geometry::{Batch, P, P3, PI, Sweep};
use super::season::turf;
use super::seoul_tunnel::{Dress, dress_wall};
use super::turnout::{Axis, junction, rail_centre};
use super::way::running_rail;
use crate::course::{Course, Frame};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::Mat;
use crate::seoul::rail_map::road_points;
use std::sync::LazyLock;

/// The middle of the hall, and the direction of its roads towards the south.
const HEART: [f64; 2] = [-8240.838, 16602.095];
const SOUTH: [f64; 2] = [-0.398451, 0.917190];
/// Road 5 through the hall lies this far east of the axis.
const FIRST: f64 = 29.77;
/// Offsets west of road 5 of the roads at the platforms, east to west: 5, 2, 4,
/// the through pair, 3, 1, 6.
pub const PLACES: [f64; 8] = [0., 3.74, 21.46, 27.10, 32.41, 39.57, 58.21, 61.22];
pub const WIDTH: f64 = PLACES[7];
/// Distance along the axis of the middle of the platforms.
pub const CENTRE: f64 = 1.68;
/// The headwalls of the tunnels.
pub const MOUTHS: [f64; 2] = [CENTRE - 222.5, CENTRE + 222.5];
/// The modelled part: from the first turnout south of the Siheung link to the
/// turnouts of the stabling roads.
pub const ENDS: [f64; 2] = [-830., 436.];
const ROADS: [&str; 8] = ["5", "2", "4", "main-down", "main-up", "3", "1", "6"];
/// The road that each one parts from.
const PARENT: [Option<usize>; 8] = [None, Some(0), Some(3), Some(0), Some(7), Some(4), Some(7), None];
const PITCH: f64 = 4.;
const ROOF: f64 = 5.86;
const LINTEL: f64 = 6.05;
/// Height of the contact wire over the intercity roads.
pub const WIRE: f64 = 5.08;
/// Metres behind the headwall before the wide side boxes divide.
const HALLWAY: f64 = 12.;

/// Half the width between the side walls of the station.
const HALF: f64 = WIDTH / 2. + 13.8;
/// Metres behind a headwall where the grass over it meets the ground.
const BANK: f64 = 6.6;
/// Height over the rails of the kerb around the open station.
const KERB: f64 = PLAZA + 0.5;

/// Height of the ground around the open station over its rails.
pub const PLAZA: f64 = 13.;
/// Offset from the middle of the station, and how far a point is inside it
/// along the roads. The ground is open over the whole of it.
pub fn pit(x: f64, z: f64) -> [f64; 2] {
    let (x, z) = (x - HEART[0], z - HEART[1]);
    let t = x * SOUTH[0] + z * SOUTH[1];
    [FIRST - x * SOUTH[1] + z * SOUTH[0] - WIDTH / 2., MOUTHS[1] - CENTRE + BANK - (t - CENTRE).abs()]
}
/// Whether a circle on the ground reaches into the open station.
pub fn open(x: f64, z: f64, radius: f64) -> bool {
    let [across, inside] = pit(x, z);
    across.abs() < HALF + radius && inside > -radius
}
/// Vertices of a grid over the station and `around` it: the grid indices,
/// the offset on the scale of the terrain mask, the rails and the room inside.
pub fn pit_nodes(grid: f64, around: f64) -> Vec<([i32; 2], [f64; 3])> {
    let (i, j) = (js::round(HEART[0] / grid) as i32, js::round(HEART[1] / grid) as i32);
    let reach = js::ceil(360. / grid) as i32;
    let mut out = vec![];
    for u in i - reach..=i + reach {
        for v in j - reach..=j + reach {
            let (x, z) = (u as f64 * grid, v as f64 * grid);
            if open(x, z, around) {
                let [across, inside] = pit(x, z);
                out.push(([u, v], [across * 6.4 / HALF, level(CENTRE), inside]));
            }
        }
    }
    out
}
/// Points 5 m apart over the open strips between the hall and the headwalls.
pub fn strips() -> Vec<[f64; 2]> {
    let mut out = vec![];
    for t in js::through(156., MOUTHS[1] - CENTRE + BANK - 2., 5.) {
        for u in js::through(3. - HALF, HALF - 3., 5.) {
            for s in [-1., 1.] {
                let (p, x) = (axis(CENTRE + s * t), WIDTH / 2. + u);
                out.push([p.x - p.dz * x, p.z + p.dx * x]);
            }
        }
    }
    out
}

struct Road {
    first: f64,
    x: Vec<f64>,
}
static YARD: LazyLock<[Road; 8]> = LazyLock::new(|| {
    ROADS.map(|name| {
        let points = road_points(&format!("gwangmyeong-{name}"));
        let at = |p: &[f64; 3]| {
            let (x, z) = (p[0] - HEART[0], p[1] - HEART[1]);
            [x * SOUTH[0] + z * SOUTH[1], FIRST - x * SOUTH[1] + z * SOUTH[0]]
        };
        Road { first: js::round(at(&points[0])[0] / PITCH), x: points.iter().map(|p| at(p)[1]).collect() }
    })
});
/// Offset of a road, or that of the road it has joined.
pub fn road(i: usize, t: f64) -> f64 {
    let r = &YARD[i];
    let u = t / PITCH - r.first;
    let last = r.x.len() as f64 - 1.;
    if u < 0. || u > last {
        return PARENT[i].map_or_else(|| r.x[if u < 0. { 0 } else { r.x.len() - 1 }], |p| road(p, t));
    }
    // Catmull-Rom through the points of the map.
    let k = js::min(u.floor(), last - 1.);
    let f = u - k;
    let p = |j: f64| r.x[js::max(0., js::min(last, k + j)) as usize];
    let (a, b, c, d) = (p(-1.), p(0.), p(1.), p(2.));
    b + 0.5 * f * (c - a + f * (2. * a - 5. * b + 4. * c - d + f * (3. * (b - c) + d - a)))
}
fn level(t: f64) -> f64 {
    static LEVEL: LazyLock<Vec<[f64; 2]>> = LazyLock::new(|| {
        let along = |p: &[f64; 3]| (p[0] - HEART[0]) * SOUTH[0] + (p[1] - HEART[1]) * SOUTH[1];
        road_points("gwangmyeong-down").iter().map(|p| [along(p), p[2]]).collect()
    });
    let i = LEVEL.partition_point(|p| p[0] < t).clamp(1, LEVEL.len() - 1);
    let ([a, y], [b, z]) = (LEVEL[i - 1], LEVEL[i]);
    mix(y, z, js::min(1., js::max(0., (t - a) / (b - a))))
}
/// The frame of the yard: metres south along the hall, offsets west of road 5.
pub fn axis(t: f64) -> Frame {
    let [dx, dz] = SOUTH;
    let yaw = js::atan2(-dx, -dz);
    Frame {
        x: HEART[0] + t * dx + FIRST * dz,
        y: level(t),
        z: HEART[1] + t * dz - FIRST * dx,
        dx,
        dz,
        yaw,
        ..Frame::default()
    }
}
/// Distance along the yard of a place on the player's line, if it is there.
pub fn along(c: &Course, d: f64) -> Option<f64> {
    if c.line.code != "K1G" {
        return None;
    }
    let st = c.stations.iter().find(|s| s.stop.code == "P144-1")?;
    if (d - st.d).abs() > 1200. {
        return None;
    }
    let p = c.frame(d);
    Some((p.x - HEART[0]) * SOUTH[0] + (p.z - HEART[1]) * SOUTH[1])
}
/// The player's distance at a place of the yard.
pub fn distance(c: &Course, t: f64) -> f64 {
    let st = c.stations.iter().find(|s| s.stop.code == "P144-1").expect("no Gwangmyeong");
    let mut d = st.d;
    for _ in 0..12 {
        d += (t - along(c, d).unwrap_or(t)) * c.dir;
    }
    d
}
/// The player's distances between which the yard is drawn from the map, in order.
pub fn yard(c: &Course) -> Option<[f64; 2]> {
    struct Known(Option<[f64; 2]>);
    let find = || {
        along(c, c.stations.iter().find(|s| s.stop.code == "P144-1")?.d)?;
        let mut ends = ENDS.map(|t| distance(c, t));
        if c.dir != 1. {
            ends.reverse();
        }
        Some(ends)
    };
    c.memo.peek(|| Known(find())).0
}
/// The road of the player and its place among the roads.
fn own(c: &Course) -> usize {
    if c.dir == 1. { 0 } else { 7 }
}
/// Offset of a road of the yard from the player's line.
pub fn offset(c: &Course, i: usize, d: f64) -> Option<f64> {
    let t = along(c, d).filter(|t| *t > ENDS[0] && *t < ENDS[1])?;
    // The line leans up to eight degrees against the axis. Find the place of
    // the road square to the train.
    let p = c.frame(d);
    let mut at = t;
    for _ in 0..6 {
        let q = place(i, at);
        at += ((p.x - q[0]) * p.dx + (p.z - q[1]) * p.dz) * c.dir;
    }
    let q = place(i, at);
    Some(p.flat((q[1] - p.z) * p.dx - (q[0] - p.x) * p.dz) * c.layout_sign(d))
}
/// World coordinates of a road.
pub fn place(i: usize, t: f64) -> [f64; 2] {
    let (p, x) = (axis(t), road(i, t));
    [p.x - p.dz * x, p.z + p.dx * x]
}

fn apart(i: usize, t: f64) -> bool {
    PARENT[i].is_none_or(|p| (road(i, t) - road(p, t)).abs() > 0.069)
}
/// How a road and its western neighbour are divided.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Between {
    /// They share the box, or the rails.
    Open,
    /// A thin wall halfway.
    Wall,
    /// Bores of their own, with ground in between.
    Ground,
}
fn between(i: usize, t: f64) -> Between {
    let gap = road(i + 1, t) - road(i, t);
    let inside = js::max(MOUTHS[0] - t, t - MOUTHS[1]);
    match i {
        // Road 4 and the pair part with the parapets of the hall in line.
        2 | 4 => if gap >= 4.7 { Between::Wall } else { Between::Open },
        // Behind the headwall the outer roads and the refuge road share a box.
        1 | 5 => if inside > HALLWAY && gap >= 6.2 { Between::Ground } else { Between::Open },
        3 => if gap >= 8. { Between::Ground } else { Between::Open },
        _ => Between::Open,
    }
}
/// Everywhere in the tunnels that a wall begins or ends.
static CUTS: LazyLock<Vec<f64>> = LazyLock::new(|| {
    let state = |t: f64| std::array::from_fn::<_, 7, _>(|i| between(i, t));
    let mut out = vec![ENDS[0], MOUTHS[0], MOUTHS[1], ENDS[1]];
    for [from, to] in [[ENDS[0], MOUTHS[0]], [MOUTHS[1], ENDS[1]]] {
        let mut t = from + 0.5;
        while t + 0.5 < to {
            if state(t) != state(t + 0.5) {
                let (mut a, mut z) = (t, t + 0.5);
                for _ in 0..20 {
                    let m = (a + z) / 2.;
                    if state(m) == state(t) { a = m } else { z = m }
                }
                out.push(z);
            }
            t += 0.5;
        }
    }
    js::sort_by(&mut out, |a, b| a - b);
    out
});
/// One box or bore: its outermost roads, and what lies past either.
#[derive(Clone, Copy)]
struct Room {
    east: usize,
    west: usize,
    sides: [Option<Between>; 2],
}
fn rooms(t: f64) -> Vec<Room> {
    let mut out = vec![];
    let (mut east, mut side) = (0, None);
    for i in 0..8 {
        let next = (i < 7).then(|| between(i, t));
        if next == Some(Between::Open) {
            continue;
        }
        out.push(Room { east, west: i, sides: [side, next] });
        (east, side) = (i + 1, next);
    }
    out
}
impl Room {
    /// Offset of the face of a wall: 0 is the eastern one.
    fn wall(&self, side: usize, t: f64) -> f64 {
        let (i, s) = if side == 0 { (self.east, -1.) } else { (self.west, 1.) };
        let x = road(i, t);
        let gap = || (road((i as f64 + s) as usize, t) - x).abs();
        x + s * match self.sides[side] {
            Some(Between::Wall) => (gap() - 0.32) / 2.,
            // The tunnel on from here is narrower on this side.
            Some(_) => js::min(mix(2.26, 2.75, smoothstep(ENDS[0], ENDS[0] + 14., t)), (gap() - 0.3) / 2.),
            None => 2.94,
        }
    }
}

/// The rails of the yard besides the player's own, its tunnels and turnouts,
/// between two distances along the axis. Between the headwalls the station
/// draws the hall.
pub fn draw_yard(b: &Batch, a: f64, z: f64, own: usize) {
    for (from, to) in [(a, js::min(z, MOUTHS[0])), (js::max(a, MOUTHS[1]), z)] {
        if to <= from + 0.001 {
            continue;
        }
        for i in (0..8).filter(|&i| i != own) {
            lay(b, i, from, to);
        }
        let mut cuts: Vec<f64> = CUTS.iter().copied().filter(|t| *t > from && *t < to).collect();
        cuts.insert(0, from);
        cuts.push(to);
        for pair in cuts.windows(2) {
            let (p, q) = (pair[0], pair[1]);
            for room in rooms((p + q) / 2.) {
                lining(b, room, p, q);
            }
        }
    }
    for t in CUTS.iter().copied().filter(|t| *t >= a && *t < z && !MOUTHS.contains(t)) {
        ends(b, t);
    }
    points(b, a, z);
    if z > ENDS[1] - 0.5 {
        // The roads go on for the stabling yard. Trains leave the scene in the dark.
        b.box_(Mat::LIGHT, z - 0.1, WIDTH / 2., ROOF / 2., WIDTH + 12., ROOF + 1.2, 0.1, 0);
    }
}
/// `draw_yard` between two distances of the player's line.
pub fn section(b: &Batch, a: f64, z: f64) {
    let c = &b.course;
    if z <= a {
        return;
    }
    let (Some(p), Some(q)) = (along(c, a), along(c, z)) else { return };
    b.on_axis(axis, || draw_yard(b, js::min(p, q), js::max(p, q), own(c)));
}
/// Calls `draw` with the stretches where a road has rails of its own.
fn stretches(i: usize, a: f64, z: f64, mut draw: impl FnMut(f64, f64)) {
    let n = js::max(1., js::ceil((z - a) / 2.));
    let mut from = apart(i, a).then_some(a);
    for k in js::through(1., n, 1.) {
        let t = a + (z - a) * k / n;
        match (from, apart(i, t)) {
            (None, true) => from = Some(t),
            (Some(start), false) => {
                draw(start, t);
                from = None;
            }
            _ => {}
        }
    }
    if let Some(start) = from {
        draw(start, z);
    }
}
fn lay(b: &Batch, i: usize, a: f64, z: f64) {
    let x = |t: f64| road(i, t);
    let gauge = rail_centre(1.435);
    let worn = |t: f64, _: f64, _: f64| dusk(t);
    stretches(i, a, z, |a, z| {
        let along = Sweep { shift: Some(&x), lum: Some(&worn), ..Sweep::default() };
        let bed = [P3(-1.82, -0.35, 0.4), P3(-1.34, -0.274, 0.8), P(0., -0.28), P3(1.34, -0.274, 0.8), P3(1.82, -0.35, 0.4)];
        b.sweep_with(Mat::BED, a, z, &bed, 0x77756f, 2.4, 2.5, along);
        for s in [-1., 1.] {
            running_rail(b, a, z, gauge * s, &x, true, false);
        }
        // Where two roads still share their sleepers, the first one lays them.
        for t in js::upto(js::ceil(a / 0.625) * 0.625, z, 0.625) {
            let beside = PARENT[i].map_or(9., |p| road(p, t) - x(t));
            let shared = if beside.abs() < 2.47 { beside } else { 0. };
            b.box_(Mat::SLEEPER, t, x(t) + shared / 2., -0.24 - 0.004 * (i % 3) as f64, 2.47 + shared.abs(), 0.18, 0.26, shade(0x8c857a, dusk(t)));
            for q in [-gauge, gauge] {
                b.box_(Mat::STEEL, t, x(t) + q, -0.144, 0.266, 0.018, 0.151, shade(0x50382b, dusk(t)));
            }
        }
        wires(b, i, a, z);
    });
}
/// 받침 사이의 간격. 홀의 기둥과 같게 놓았다. 터널의 간격은 추정이다.
const SPAN: f64 = 30.;
/// 받침에서 전선이 선로의 가운데에서 비켜 있는 거리. 받침마다 쪽이 바뀐다.
const ZIGZAG: f64 = 0.2;
/// 터널의 받침에서 조가선이 전차선보다 높은 길이. 추정.
pub const MESSENGER: f64 = 0.48;
/// 홀의 가운데에서 `k`번째 받침에서 전선이 서쪽으로 비켜 있는 거리.
pub fn zigzag(k: f64) -> f64 {
    if js::round(k) % 2. == 0. { ZIGZAG } else { -ZIGZAG }
}
/// 전선의 한 칸: 두 끝의 거리와 옆자리와 높이. 끝은 받침이거나 터널의 어귀이거나 옆 선로에 붙는 자리다.
#[derive(Clone, Copy, Debug)]
struct Span([[f64; 3]; 2]);
impl Span {
    fn at(&self, t: f64) -> [f64; 2] {
        let [[a, x, h], [z, y, k]] = self.0;
        let u = js::min(1., js::max(0., (t - a) / js::max(z - a, 1e-6)));
        [mix(x, y, u), mix(h, k, u)]
    }
    /// 조가선은 받침에서 가장 높고 칸의 가운데에서 처진다.
    fn messenger(&self, t: f64) -> f64 {
        let [a, z] = self.0.map(|p| p[0]);
        let u = (t - a) / js::max(z - a, 1e-6);
        self.at(t)[1] + MESSENGER - 4. * u * (1. - u) * 0.27 * js::pow((z - a) / SPAN, 2.)
    }
}
/// `t`를 지나는 `i`번 선로의 전선. `low`는 셔틀의 전선 높이.
fn span_at(i: usize, t: f64, low: f64) -> Span {
    let mut ends = [js::floor((t - CENTRE) / SPAN), js::floor((t - CENTRE) / SPAN) + 1.].map(|k| {
        let s = CENTRE + k * SPAN;
        [s, road(i, s) + zigzag(k), contact(low, i, s)]
    });
    // 어귀에서는 홀의 전선과 가운데에서 만난다.
    for m in MOUTHS {
        if ends[0][0] < m && m < ends[1][0] {
            ends[if m <= t { 0 } else { 1 }] = [m, road(i, m), contact(low, i, m)];
        }
    }
    let Some(parent) = PARENT[i] else { return Span(ends) };
    for k in 0..2 {
        if apart(i, ends[k][0]) {
            continue;
        }
        // 옆 선로에 붙는 자리에서 그 전선에 닿는다.
        let (mut on, mut off) = (ends[k][0], t);
        for _ in 0..24 {
            let m = (on + off) / 2.;
            if apart(i, m) { off = m } else { on = m }
        }
        let [x, h] = span_at(parent, off, low).at(off);
        ends[k] = [off, x, h];
    }
    Span(ends)
}
/// Contact wire over a road. The intercity pantographs reach higher than those
/// of the shuttle, and the wire comes down where a road joins the shuttle's.
fn contact(low: f64, i: usize, t: f64) -> f64 {
    let lead = if i < 4 { 0 } else { 7 };
    mix(low, WIRE, smoothstep(0.5, 4., (road(i, t) - road(lead, t)).abs()))
}
fn wires(b: &Batch, i: usize, a: f64, z: f64) {
    let low = wire_height(&b.course, (a + z) / 2.);
    let mut from = a;
    while from < z - 1e-6 {
        let span = span_at(i, js::min((from + z) / 2., from + 1e-3), low);
        let to = js::max(js::min(z, span.0[1][0]), from + 1e-3);
        let x = |t: f64| span.at(t)[0];
        let shoe = |t: f64, _: f64, y: f64| span.at(t)[1] + y;
        let high = |t: f64, _: f64, y: f64| span.messenger(t) + y;
        let lower = Sweep { shift: Some(&x), height: Some(&shoe), ..Sweep::default() };
        let upper = Sweep { shift: Some(&x), height: Some(&high), ..Sweep::default() };
        b.sweep_with(Mat::STEEL, from, to, &[P(-0.014, 0.023), P(0., 0.), P(0.014, 0.023)], 0x99684e, 1., 6., lower);
        b.sweep_with(Mat::STEEL, from, to, &[P(-0.012, 0.02), P(0., 0.), P(0.012, 0.02)], 0x4c4640, 1., 4., upper);
        for t in js::upto(js::ceil((from - CENTRE) / 6.) * 6. + CENTRE, to, 6.) {
            b.rod(Mat::STEEL, b.coord(t, x(t), span.at(t)[1] + 0.015), b.coord(t, x(t), span.messenger(t)), 0.007, 0x575854, 0.);
        }
        from = to;
    }
    // 천장에서 내려온 관이 조가선과 곡선당김쇠를 든다. 치수는 추정.
    for t in js::upto(js::ceil((a - CENTRE) / SPAN) * SPAN + CENTRE, z, SPAN) {
        let span = span_at(i, t, low);
        let ([x, h], top) = (span.at(t), span.messenger(t));
        let foot = x - js::sign(x - road(i, t)) * 1.1;
        b.box_(Mat::STEEL, t, foot, ROOF - 0.03, 0.34, 0.06, 0.34, 0x89908f);
        b.pole(Mat::BASE, t, foot, (h + 0.22 + ROOF) / 2., 0.042, ROOF - h - 0.22, 0x8c9293);
        b.rod(Mat::BASE, b.coord(t, foot, top), b.coord(t, mix(foot, x, 0.35), top), 0.055, 0x968c6e, 0.);
        b.rod(Mat::BASE, b.coord(t, foot, top), b.coord(t, x, top), 0.024, 0x858b8c, 0.);
        b.rod(Mat::BASE, b.coord(t, foot, h + 0.28), b.coord(t, x, h + 0.02), 0.017, 0x858b8c, 0.);
    }
}
fn shade(color: u32, by: f64) -> u32 {
    [16, 8, 0].iter().map(|k| (js::round((color >> k & 255) as f64 * by) as u32) << k).sum()
}
/// The first metres of the tunnels look black from the bright station.
fn dusk(t: f64) -> f64 {
    let depth = js::max(MOUTHS[0] - t, t - MOUTHS[1]);
    1. - 0.68 * smoothstep(0., 16., depth) * (1. - smoothstep(90., 170., depth))
}
fn lining(b: &Batch, room: Room, a: f64, z: f64) {
    let glow = |t: f64, _: f64, y: f64| {
        let pool = 0.5 + 0.5 * js::cos(2. * PI * (t - 1.25) / 15.);
        dusk(t) * (0.5 + 0.6 * pool * pool) * (0.65 + 0.35 * js::min(1., js::max(0., y) / 1.5))
    };
    let faces: [Axis; 2] = [&|t| room.wall(0, t), &|t| room.wall(1, t)];
    let middle = |t: f64| (faces[0](t) + faces[1](t)) / 2.;
    let across = |t: f64| faces[1](t) - faces[0](t);
    for (side, face) in faces.into_iter().enumerate() {
        let s = if side == 0 { 1. } else { -1. };
        let profile = [P3(0., -0.4, 0.5), P(0., 1.), P(0., ROOF - 0.55), P3(s * 0.41, ROOF, 0.76)];
        let lit = Sweep { shift: Some(face), lum: Some(&glow), ..Sweep::default() };
        b.sweep_with(Mat::CEMENT, a, z, &profile, 0xaaa7a0, 4.8, 2., lit);
        // Kerb at the foot, clear of the cars where a wall comes close.
        b.sweep_with(Mat::CEMENT, a, z, &[P(0., -0.05), P(s * 0.4, -0.05), P(s * 0.4, -0.4)], 0x7d7b75, 3., 2., lit);
        if room.sides[side] != Some(Between::Wall) {
            dress_wall(b, a, z, -s, face, &Dress { nine: false, boxed: true, tube: false, cy: 0., pitch: 15., lamp: 2.84, lean: 0. });
        }
    }
    let (flat, dim) = (|t: f64| across(t) - 0.82, |t: f64, _: f64, _: f64| 0.6 * dusk(t));
    let worn = |t: f64, _: f64, _: f64| dusk(t);
    let ceiling = Sweep { shift: Some(&middle), stretch: Some(&flat), lum: Some(&dim), ..Sweep::default() };
    b.sweep_with(Mat::CEMENT, a, z, &[P(-0.5, ROOF), P(0.5, ROOF)], 0x9b9891, 4.8, 2., ceiling);
    let floor = Sweep { shift: Some(&middle), stretch: Some(&across), lum: Some(&worn), ..Sweep::default() };
    b.sweep_with(Mat::BED, a, z, &[P(-0.5, -0.38), P(0.5, -0.38)], 0x5a5955, 3., 2., floor);
    // Joints of the poured bays.
    for t in js::upto(js::ceil(a / 10.) * 10., z, 10.) {
        let (l, r) = (faces[0](t), faces[1](t));
        b.box_(Mat::RUBBER, t, (l + r) / 2., ROOF - 0.004, r - l - 0.82, 0.014, 0.03, 0x504f4b);
        for x in [l, r] {
            b.box_(Mat::RUBBER, t, x, ROOF / 2. - 0.3, 0.014, ROOF - 0.5, 0.03, 0x504f4b);
        }
    }
}
/// Close the ground or the wall between two boxes where it begins or ends.
fn ends(b: &Batch, t: f64) {
    if t == ENDS[0] || t == ENDS[1] {
        return;
    }
    // Which side of the plane has more walls.
    for i in 0..7 {
        let (before, after) = (between(i, t - 0.01), between(i, t + 0.01));
        if before == after {
            continue;
        }
        let s = if before == Between::Open { 1. } else { -1. };
        let inner = rooms(t + s * 0.01);
        let Some(k) = inner.iter().position(|r| r.west == i) else { continue };
        let (l, r) = (inner[k].wall(1, t), inner[k + 1].wall(0, t));
        b.box_(Mat::CEMENT, t + s * 0.14, (l + r) / 2., ROOF / 2. - 0.2, r - l + 0.02, ROOF + 0.4, 0.28, 0xb0ada5);
        // The end also closes the haunches under the roof.
        for (x, side) in [(l, -1.), (r, 1.)] {
            b.box_r(Mat::CEMENT, t + s * 0.14, x + side * 0.073, ROOF - 0.176, 0.68, 0.33, 0.28, 0xb0ada5, 0., 0., side * 0.93);
        }
        // Hazard stripes would hide the edge of the wall. Korail paints it white.
        for x in [l + 0.05, r - 0.05] {
            b.box_(Mat::PAINT, t, x, 1.1, 0.12, 1.6, 0.02, 0xe2e0d8);
        }
    }
}
/// The turnouts: where a road comes within 7 cm of its parent.
fn points(b: &Batch, a: f64, z: f64) {
    for i in 0..8 {
        let Some(p) = PARENT[i] else { continue };
        for (toe, end) in toes(i) {
            if toe >= a && toe < z {
                junction(b, toe, end, &|t| road(p, t), &|t| road(i, t));
            }
        }
    }
}
/// Toe of every turnout of a road, and where it is clear of its parent.
fn toes(i: usize) -> Vec<(f64, f64)> {
    let Some(p) = PARENT[i] else { return vec![] };
    let off = |t: f64| (road(i, t) - road(p, t)).abs();
    let mut out = vec![];
    for s in [-1., 1.] {
        // From the platforms outwards.
        let mut t = 0.;
        let stop = if s < 0. { ENDS[0] } else { ENDS[1] };
        while (stop - t) * s > 0. && off(t) > 0.03 {
            t += s;
        }
        if (stop - t) * s <= 0. {
            continue;
        }
        let mut end = t;
        while off(end) < 2.2 {
            end -= s;
        }
        out.push((t, end));
    }
    out
}

/// The headwall over the roads, and the walls between the openings.
pub fn headwall(b: &Batch, side: usize) {
    let (t, out) = (MOUTHS[side], if side == 0 { -1. } else { 1. });
    let (l, r) = (-14., WIDTH + 14.);
    let (middle, wide) = ((l + r) / 2., r - l);
    // Two lifts of smooth concrete with a joint in between, from the photograph.
    for (y, h, shade) in [(LINTEL + 1.02, 2.04, 0xd9d6cd), (LINTEL + 3.4, 2.68, 0xe2dfd6)] {
        b.box_(Mat::CEMENT, t + out * 0.3, middle, y, wide, h, 0.6, shade);
    }
    b.box_(Mat::RUBBER, t - out * 0.004, middle, LINTEL + 2.05, wide, 0.03, 0.02, 0x57554f);
    b.box_(Mat::CEMENT, t + out * 0.3, middle, LINTEL + 4.82, wide + 0.1, 0.16, 0.76, 0xe9e7df);
    for k in js::through(-3., 3., 1.) {
        b.box_(Mat::RUBBER, t - out * 0.004, middle + k * 12.3, LINTEL + 2.37, 0.03, 4.74, 0.02, 0x57554f);
    }
    // The end of the box is shallower than the headwall.
    b.box_(Mat::CEMENT, t + out * 0.62, middle, (ROOF + LINTEL) / 2. + 0.1, wide, LINTEL - ROOF + 0.2, 0.1, 0x8d8a83);
    let rooms = rooms(t + out * 0.01);
    let mut edge = l;
    for room in rooms.iter() {
        pier(b, t, out, edge, room.wall(0, t));
        edge = room.wall(1, t);
        for (x, s) in [(room.wall(0, t), 1.), (edge, -1.)] {
            b.box_r(Mat::CEMENT, t + out * 0.3, x + s * 0.2, LINTEL - 0.2, 0.78, 0.3, 0.58, 0xd0cdc4, 0., 0., s * PI / 4.);
        }
    }
    pier(b, t, out, edge, r);
    bank(b, t, out);
}
/// The grass between the headwall and the ground, with its stairs, lamps and
/// the kerb and fence on top. After the same photograph.
fn bank(b: &Batch, t: f64, out: f64) {
    let foot = LINTEL + 4.78;
    let (near, far) = (t + out * 0.6, t + out * BANK);
    let (p, q) = (js::min(near, far), js::max(near, far));
    let slope = |d: f64, _: f64, y: f64| y + mix(foot, KERB - 0.75, js::min(1., js::max(0., (d - near) / (far - near))));
    let grown = Sweep { height: Some(&slope), ..Sweep::default() };
    b.sweep_with(turf(b, Mat::STONE), p, q, &[P(-13.8, 0.), P(WIDTH + 13.8, 0.)], 0x9cc19a, 4., 1.5, grown);
    let middle = WIDTH / 2.;
    b.box_(Mat::CEMENT, far + out * 0.1, middle, KERB - 0.75, WIDTH + 28.2, 1.5, 0.3, 0xb0ada4);
    for x in js::through(-13.8, WIDTH + 13.8, 2.52) {
        b.box_(Mat::STEEL, far + out * 0.1, x, KERB + 0.95, 0.06, 1.9, 0.06, 0x8c9294);
    }
    for y in [0.25, 1., 1.85] {
        b.box_(Mat::STEEL, far + out * 0.1, middle, KERB + y, WIDTH + 27.6, 0.04, 0.04, 0x8c9294);
    }
    for k in js::through(-2., 2., 1.) {
        let x = middle + k * 17.4;
        b.pole(Mat::BASE, t + out * 0.95, x, foot + 1.5, 0.055, 3., 0xe6e7e4);
        b.pole(Mat::LIGHT, t + out * 0.95, x, foot + 3.1, 0.17, 0.3, 0xf4efe0);
    }
    // Two flights side by side in the middle, with green railings.
    let steps = 14.;
    for k in js::range(0., steps) {
        let d = mix(near, far, (k + 0.5) / steps);
        b.box_(Mat::CEMENT, d, middle, slope(d, 0., 0.) + 0.05, 2.5, 0.24, (BANK - 0.6) / steps + 0.02, 0xb7b6b0);
    }
    for x in [middle - 1.3, middle, middle + 1.3] {
        let (low, high) = (slope(near, 0., 0.), slope(far, 0., 0.));
        for y in [0.55, 1.] {
            b.rod(Mat::BASE, b.coord(near, x, low + y), b.coord(far, x, high + y), 0.05, 0x378a7c, 0.);
        }
    }
}
/// The middle of the canopy of the bus terminal behind the northern headwall,
/// from its record among the buildings (112 by 30 m, no height).
const TERMINAL: [f64; 2] = [-264., 16.6];
/// Whether the record of a building is that of the terminal.
pub fn terminal_site(x: f64, z: f64) -> bool {
    let p = axis(TERMINAL[0]);
    js::hypot(&[x - p.x + p.dz * TERMINAL[1], z - p.z - p.dx * TERMINAL[1]]) < 4.
}
/// Nine barrel vaults of steel on columns, open to every side. The number and
/// the shape are from the photograph of the tunnel, the heights are estimates.
pub fn terminal(b: &Batch) {
    let ground = PLAZA;
    let ([middle, x], pitch) = (TERMINAL, 112. / 9.);
    let (a, z) = (middle - 15., middle + 15.);
    let (foot, rise, parts) = (ground + 4.3, 3.1, 10.);
    let bend = |k: f64| foot + rise * js::sin(PI * k / parts);
    for i in js::range(0., 9.) {
        let left = x - 56. + i * pitch;
        let at = |k: f64| left + pitch * k / parts;
        for k in js::range(0., parts) {
            b.sweep(Mat::PAINT, a, z, &[P(at(k), bend(k)), P(at(k + 1.), bend(k + 1.))], 0x9a9c98, 1., 5.);
            for d in js::through(a, z, 6.) {
                // Lattice arches: two chords and the braces between them.
                let low = |k: f64| b.coord(d, at(k), bend(k) - 0.75);
                b.rod(Mat::BASE, b.coord(d, at(k), bend(k) - 0.08), b.coord(d, at(k + 1.), bend(k + 1.) - 0.08), 0.07, 0xa9a294, 0.);
                b.rod(Mat::BASE, low(k), low(k + 1.), 0.06, 0xa9a294, 0.);
                b.rod(Mat::BASE, low(k), b.coord(d, at(k + 0.5), bend(k + 0.5) - 0.08), 0.035, 0xa9a294, 0.);
                b.rod(Mat::BASE, b.coord(d, at(k + 0.5), bend(k + 0.5) - 0.08), low(k + 1.), 0.035, 0xa9a294, 0.);
            }
        }
    }
    for i in js::range_to(0., 9.) {
        let q = x - 56. + i * pitch;
        b.sweep(Mat::BASE, a, z, &[P(q - 0.2, foot + 0.05), P(q - 0.2, foot - 0.25), P(q + 0.2, foot - 0.25), P(q + 0.2, foot + 0.05)], 0xa3a19a, 1., 6.);
        for d in js::through(a, z, 6.) {
            b.pole(Mat::BASE, d, q, (ground + foot) / 2. - 0.5, 0.17, foot - ground + 1., 0xc6c8c5);
        }
    }
    // The waiting rooms in the middle, with a blue band under the eaves.
    b.box_(Mat::BASE, middle, x, ground + 1.4, 46., 2.8, 7., 0xb9bcb8);
    for s in [-1., 1.] {
        b.box_(Mat::GLASS, middle + s * 3.52, x, ground + 1.35, 45., 2.1, 0.06, 0x7f99a3);
        b.box_(Mat::PAINT, middle + s * 3.55, x, ground + 2.75, 46.2, 0.7, 0.12, 0x24488c);
    }
}

/// The side walls beside the open strips, up to the ground around them.
pub fn sides(b: &Batch, hall: [f64; 2]) {
    for [p, q] in [[MOUTHS[0] - BANK, hall[0]], [hall[1], MOUTHS[1] + BANK]] {
        for (x, s) in [(-13.8, 1.), (WIDTH + 13.8, -1.)] {
            let wall = [P(x, -0.48), P(x, KERB)];
            let back = [P(x - s * 0.4, KERB), P(x - s * 0.4, KERB - 1.5)];
            let faces = [wall, [P(x, KERB), P(x - s * 0.4, KERB)], back];
            for mut face in faces {
                if s < 0. {
                    face.reverse();
                }
                b.sweep(Mat::CEMENT, p, q, &face, 0xd6d3ca, 2.2, 3.2);
            }
            // Joints of the pours, every 6 m along and halfway up.
            for d in js::upto(p + 3., q, 6.) {
                b.box_(Mat::RUBBER, d, x + s * 0.006, KERB / 2., 0.014, KERB, 0.03, 0x67645d);
            }
            b.box_(Mat::RUBBER, (p + q) / 2., x + s * 0.006, 6.6, 0.014, 0.03, q - p, 0x67645d);
            for d in js::upto(p + 1., q, 2.5) {
                b.box_(Mat::STEEL, d, x - s * 0.2, KERB + 0.95, 0.06, 1.9, 0.06, 0x8c9294);
            }
            for y in [0.25, 1., 1.85] {
                b.box_(Mat::STEEL, (p + q) / 2., x - s * 0.2, KERB + y, 0.04, 0.04, q - p, 0x8c9294);
            }
        }
    }
}
fn pier(b: &Batch, t: f64, out: f64, l: f64, r: f64) {
    b.box_(Mat::CEMENT, t + out * 0.3, (l + r) / 2., LINTEL / 2. - 0.23, r - l, LINTEL + 0.5, 0.6, 0xd3d0c7);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Half the width of a KTX and of a commuter car with what they need beside them.
    const GAUGE: f64 = 1.95;

    #[test]
    fn the_hall_keeps_its_roads_straight() {
        for (i, place) in PLACES.iter().enumerate() {
            for t in js::through(MOUTHS[0], MOUTHS[1], 5.) {
                assert!((road(i, t) - place).abs() < 0.02, "road {} at {t}: {}", ROADS[i], road(i, t));
            }
        }
    }
    #[test]
    fn every_road_runs_on_through_the_mouths() {
        for i in 0..8 {
            let mut last: Option<f64> = None;
            for t in js::through(ENDS[0], ENDS[1], 0.5) {
                let x = road(i, t);
                assert!(last.is_none_or(|l| (x - l).abs() < 0.1), "road {} jumps at {t}", ROADS[i]);
                last = Some(x);
            }
        }
    }
    /// No rail meets a wall, and a car passes every one.
    #[test]
    fn walls_clear_the_cars() {
        let mut checked = 0;
        for t in js::through(ENDS[0] + 0.01, ENDS[1] - 0.01, 0.25) {
            if t > MOUTHS[0] && t < MOUTHS[1] {
                continue;
            }
            let rooms = rooms(t);
            assert_eq!(rooms.last().unwrap().west, 7);
            for i in 0..8 {
                let room = rooms.iter().find(|r| i >= r.east && i <= r.west).unwrap();
                let x = road(i, t);
                for (side, s) in [(0, -1.), (1, 1.)] {
                    let clear = (room.wall(side, t) - x) * s;
                    assert!(clear >= GAUGE, "road {} at {t}: {clear:.2} m", ROADS[i]);
                    checked += 1;
                }
            }
            for pair in rooms.windows(2) {
                assert!(pair[1].wall(0, t) - pair[0].wall(1, t) > 0.29, "wall at {t}");
            }
        }
        assert!(checked > 10000);
    }
    /// 전선은 선로 위의 집전판 안에 있고, 칸이 바뀌어도, 어귀에서도, 옆 선로에 붙는 자리에서도 이어진다.
    #[test]
    fn the_wires_run_on_over_their_roads() {
        for i in 0..8 {
            let (mut last, mut worst): (Option<[f64; 3]>, f64) = (None, 0.);
            for t in js::through(ENDS[0] + 0.01, ENDS[1] - 0.01, 0.25) {
                if t > MOUTHS[0] && t < MOUTHS[1] || !apart(i, t) {
                    last = None;
                    continue;
                }
                let span = span_at(i, t, 5.);
                let [x, h] = span.at(t);
                worst = js::max(worst, (x - road(i, t)).abs());
                if let Some([at, y, k]) = last {
                    assert!((x - y).abs() < 0.05 && (h - k).abs() < 0.02, "road {} breaks between {at} and {t}", ROADS[i]);
                }
                assert!(span.messenger(t) > h + 0.1 && span.messenger(t) < ROOF - 0.1, "road {} at {t}", ROADS[i]);
                last = Some([t, x, h]);
            }
            println!("{}: {worst:.2}", ROADS[i]);
            assert!(worst < 0.55, "road {}: {worst:.2} m", ROADS[i]);
        }
        for i in [2, 3, 4, 5] {
            for m in MOUTHS {
                let t = if m < CENTRE { m - 1e-3 } else { m + 1e-3 };
                assert!((span_at(i, t, 5.).at(t)[0] - PLACES[i]).abs() < 0.03, "road {} at the mouth", ROADS[i]);
            }
        }
    }
    /// The hole in the ground ends at the kerb on every side.
    #[test]
    fn the_ground_opens_over_the_station() {
        for t in [MOUTHS[0] - BANK, MOUTHS[1] + BANK] {
            let p = axis(t);
            let at = |x: f64, k: f64| open(p.x - p.dz * x + p.dx * k, p.z + p.dx * x + p.dz * k, 0.);
            let s = js::sign(CENTRE - t);
            assert!(at(WIDTH / 2., 0.1 * s) && !at(WIDTH / 2., -0.1 * s));
            assert!(at(-13.7, 30. * s) && !at(-13.9, 30. * s) && at(WIDTH + 13.7, 30. * s) && !at(WIDTH + 13.9, 30. * s));
        }
        assert!(strips().iter().all(|[x, z]| open(*x, *z, 0.)));
    }
    #[test]
    fn turnouts_join_their_roads() {
        let toes: Vec<_> = (0..8).map(|i| toes(i).len()).collect();
        // The stabling turnouts lie past the modelled end.
        assert_eq!(toes, [0, 1, 2, 1, 1, 2, 1, 0]);
    }
}
