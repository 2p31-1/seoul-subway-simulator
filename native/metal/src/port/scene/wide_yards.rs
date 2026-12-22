//! `src/scene/wide-yards.ts`.
use super::geometry::{Batch, P, P3, ProfilePoint, Sweep};
use super::platform_finish::{OPEN_PAVING, ROOF_DECK};
use super::way::{gap_at, siding_at};
use crate::course::{Course, Frame, Platform};
use crate::js;
use crate::lines::{clamp, smoothstep};
use crate::material::Mat;

// Suwon has four islands. Line 1 uses the outer two (#28003, #798). Between
// them are two low ones for the Gyeongbu line, with four roads (#29933).
// Offsets are from the road for Cheonan towards the west, read from the OSM
// tracks. t is in metres from the stopping centre away from Seoul.
#[rustfmt::skip]
const SUWON: &[&[f64]] = &[
    &[-300., 14.5, 28.8, 35.6, 44.5], &[-250., 16.1, 28.6, 33.5, 47.9], &[-200., 17.3, 31.4, 36.9, 49.3], &[-150., 18.9, 32.6, 38.1, 50.6],
    &[-100., 19.1, 32.5, 37.9, 50.], &[-50., 18.9, 31.9, 37.3, 48.9], &[0., 18.8, 31.4, 36.8, 47.9], &[50., 18.9, 31.1, 36.4, 47.],
    &[100., 19.1, 31., 36.2, 46.3], &[150., 19.4, 30.9, 36., 45.6], &[200., 19.6, 30.8, 35.9, 45.], &[250., 19.9, 30.8, 35.7, 44.4],
    &[300., 20.2, 30.7, 35.6, 43.7],
];
// Dujeong (#18861): three roads of the Gyeongbu line between the two islands,
// whose outer roads are 40 m apart.
#[rustfmt::skip]
const DUJEONG: &[&[f64]] = &[
    &[-150., 15.8, 20.5, 23.8], &[-100., 15.9, 20.7, 23.9], &[-50., 15.5, 20.5, 24.1], &[0., 15.1, 20.3, 24.], &[50., 15., 20.2, 24.],
    &[100., 15., 20.1, 24.1], &[150., 15., 20., 24.2],
];
struct Plan {
    roads: &'static [&'static [f64]],
    // Outer roads: the open-line spacing, the station's, and where it changes.
    open: f64,
    gap: f64,
    rise: [f64; 2],
    fall: [f64; 2],
}
static AT_SUWON: Plan = Plan { roads: SUWON, open: 4.3, gap: 64.2, rise: [-540., -195.], fall: [290., 760.] };
static AT_DUJEONG: Plan = Plan { roads: DUJEONG, open: 12.6, gap: 40.7, rise: [-420., -110.], fall: [130., 520.] };
// The two middle roads at Suwon are the Gyeongbu main line. South of the station they
// close up to the inner pair of the four-track line, every 25 m from 300 m.
// Distances from the player's own road: the nearer main road, then the other.
#[rustfmt::skip]
const THROAT: [[[f64; 15]; 2]; 2] = [
    [
        [30.7, 30.1, 29.2, 28., 26.8, 25.1, 23.2, 20.9, 18.1, 14.8, 11.5, 8.3, 6.5, 5.4, 4.6],
        [35.6, 35.1, 34.2, 33.2, 31.9, 30.4, 28.6, 26.5, 24.1, 21.7, 19.1, 16.7, 14.7, 13.2, 12.1],
    ],
    [
        [28.6, 27.6, 26., 24.1, 22., 19.8, 17.6, 15.5, 13.3, 11.1, 9.1, 7.4, 6.2, 5.5, 5.1],
        [33.5, 32.5, 31.1, 29.3, 27.1, 25.1, 23., 21., 19.3, 18., 16.7, 15.8, 14.4, 13.3, 13.1],
    ],
];
const JOINED: f64 = 650.;
const FIRST: f64 = -300.;
const LAST: f64 = 300.;
// The low platforms. Their length is an estimate for the longest trains.
const FROM: f64 = -170.;
const TO: f64 = 215.;
const HEIGHT: f64 = 0.5;
const RIM: f64 = 1.72;
/// Room for a mast.
const ROOM: f64 = 0.4;

fn plan_of(c: &Course, st: &Platform) -> Option<&'static Plan> {
    if !c.line.code.starts_with("K1") {
        return None;
    }
    match &*st.stop.code {
        "P155" => Some(&AT_SUWON),
        "P168" => Some(&AT_DUJEONG),
        _ => None,
    }
}

/// Distance between the two Line 1 roads near a station with other roads in
/// between.
pub fn wide_spread(c: &Course, st: &Platform, d: f64) -> Option<f64> {
    let Plan { open, gap, rise, fall, .. } = plan_of(c, st)?;
    let t = (d - st.d) * c.dir;
    Some(open + (gap - open) * smoothstep(rise[0], rise[1], t) * (1. - smoothstep(fall[0], fall[1], t)))
}
/// The value at `u` between the neighbours in a row.
fn between(at: impl Fn(usize) -> f64, len: usize, u: f64) -> f64 {
    let k = js::min(len as f64 - 2., js::floor(u));
    let n = k as usize;
    at(n) + (at(n + 1) - at(n)) * (u - k)
}
fn mapped(plan: &Plan, t: f64, n: usize) -> f64 {
    let len = plan.roads.len();
    between(|k| plan.roads[k][n], len, clamp((t - plan.roads[0][0]) / 50., 0., len as f64 - 1.))
}
/// One of the roads in between, from 1 in the east, in the player's frame. All
/// of them keep clear of the inner roads of the two islands.
fn wide_road(c: &Course, st: &Platform, plan: &Plan, d: f64, n: usize) -> f64 {
    let t = (d - st.d) * c.dir;
    let gap = gap_at(c, d);
    let inner = siding_at(c, d) + 4.3;
    let at = |n: usize| clamp(mapped(plan, t, n), inner, gap - inner);
    let mut x = at(n);
    // Three roads: the middle one is centred along the platforms.
    if n == 2 && plan.roads[0].len() == 4 {
        x += ((at(1) + at(3)) / 2. - x) * (1. - smoothstep(112., 150., js::abs(t)));
    }
    if c.dir == 1. { x } else { gap - x }
}

fn in_throat(c: &Course, t: f64, far: usize) -> f64 {
    let row = &THROAT[if c.dir > 0. { 0 } else { 1 }][far];
    between(|k| row[k], row.len(), clamp((t - LAST) / 25., 0., row.len() as f64 - 1.))
}
/// The main road for one direction, or nothing where it is not modelled.
pub fn suwon_main(c: &Course, st: &Platform, d: f64, down: bool) -> Option<f64> {
    let plan = plan_of(c, st)?;
    let t = (d - st.d) * c.dir;
    let near = down == (c.dir == 1.);
    let inner = siding_at(c, d);
    if t < FIRST {
        return None;
    }
    let join = if near { inner } else { gap_at(c, d) - inner };
    if t >= JOINED {
        return Some(join);
    }
    let road = || wide_road(c, st, plan, d, if down { 2 } else { 3 });
    if t <= LAST - 30. {
        return Some(road());
    }
    let x = in_throat(c, t, if near { 0 } else { 1 });
    Some(if t < LAST {
        road() * (LAST - t) / 30. + x * (1. - (LAST - t) / 30.)
    } else {
        x + (join - x) * smoothstep(JOINED - 90., JOINED, t)
    })
}

struct Spot<'a> {
    st: &'a Platform,
    plan: &'static Plan,
    d: f64,
    t: f64,
    p: Frame,
    x: f64,
}
/// Indices of the stations with a plan.
struct Near(Vec<usize>);
fn locate(c: &Course, x: f64, z: f64) -> Option<Spot<'_>> {
    let near = c.memo.get(|| Near(c.stations.iter().enumerate().filter(|(_, st)| plan_of(c, st).is_some()).map(|(i, _)| i).collect()));
    let close = |st: &&Platform| js::pow(x - st.stop.x, 2.) + js::pow(z - st.stop.y, 2.) < 760. * 760.;
    let st = near.0.iter().map(|&i| &c.stations[i]).find(close)?;
    let mut d = st.d;
    let mut p = c.frame(d);
    for _ in 0..4 {
        d += (x - p.x) * p.dx + (z - p.z) * p.dz;
        p = c.frame(d);
    }
    let across = (z - p.z) * p.dx - (x - p.x) * p.dz;
    Some(Spot { st, plan: plan_of(c, st).unwrap(), d, t: (d - st.d) * c.dir, p, x: across })
}
/// A mapped side track between the Line 1 roads, and whether it is one of the
/// Gyeongbu roads. These stay and the rest give way to the modelled sidings.
pub fn wide_row(c: &Course, row: [f64; 4]) -> Option<([f64; 4], bool)> {
    let Some(at) = locate(c, (row[0] + row[2]) / 2., (row[1] + row[3]) / 2.) else { return Some((row, false)) };
    let plan = at.plan;
    if at.st.stop.code == "P155" && at.t > LAST && at.t < JOINED {
        let inner = siding_at(c, at.d);
        let (near, far) = (at.x - inner, gap_at(c, at.d) - inner - at.x);
        let own = [0, 1].iter().any(|&n| js::abs(in_throat(c, at.t, n) - at.x) < 1.1) && js::min(near, far) > 1.5;
        return Some((row, own));
    }
    if at.t < plan.roads[0][0] || at.t > plan.roads[plan.roads.len() - 1][0] {
        return Some((row, false));
    }
    let gap = gap_at(c, at.d);
    let q = if c.dir == 1. { at.x } else { gap - at.x };
    if q < 2.6 || q > gap - 2.6 {
        return Some((row, false));
    }
    let n = (1..plan.roads[0].len()).find(|&n| js::abs(mapped(plan, at.t, n) - q) < 1.3)?;
    let end = |x: f64, z: f64| {
        let e = locate(c, x, z).unwrap();
        let from = mapped(plan, e.t, n);
        let shift = wide_road(c, e.st, plan, e.d, n) - if c.dir == 1. { from } else { gap_at(c, e.d) - from };
        [x - shift * e.p.dz, z + shift * e.p.dx]
    };
    let ([x, z], [u, v]) = (end(row[0], row[1]), end(row[2], row[3]));
    Some(([x, z, u, v], true))
}
/// On one of the low platforms, with some room for a mast.
pub fn on_suwon_island(c: &Course, x: f64, z: f64) -> bool {
    let Some(at) = locate(c, x, z) else { return false };
    if at.st.stop.code != "P155" || at.t < FROM - ROOM || at.t > TO + ROOM {
        return false;
    }
    [1, 3].into_iter().any(|n| {
        let (a, b) = (wide_road(c, at.st, at.plan, at.d, n), wide_road(c, at.st, at.plan, at.d, n + 1));
        at.x > js::min(a, b) + 1.2 - ROOM && at.x < js::max(a, b) - 1.2 + ROOM
    })
}

pub fn wide_yards(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    for st in &c.stations {
        let Some(plan) = plan_of(c, st) else { continue };
        // Ballast between the roads, where the plain between two banks would show.
        let [from, to] = [plan.roads[0][0] - 30., plan.roads[plan.roads.len() - 1][0] + 60.].map(|t| st.d + c.dir * t);
        let (s, e) = (js::max(a, js::min(from, to)), js::min(z, js::max(from, to)));
        let half = plan.gap / 2. - 1.5;
        if e - s > 0.05 {
            let axis = |d: f64| gap_at(c, d) / 2.;
            let width = |d: f64| (gap_at(c, d) / 2. - 1.5) / half;
            let bed = Sweep { shift: Some(&axis), stretch: Some(&width), ..Sweep::default() };
            b.sweep_with(Mat::STONE, s, e, &[P(-half, -0.6), P(half, -0.6)], 0xa8a29a, 2.2, 4., bed);
        }
        if st.stop.code == "P155" {
            low_platforms(b, st, plan, a, z);
        }
    }
}
fn low_platforms(b: &Batch, st: &Platform, plan: &Plan, a: f64, z: f64) {
    let c = &*b.course;
    let span = |p: f64, q: f64| {
        let (u, v) = (st.d + c.dir * p, st.d + c.dir * q);
        [js::max(a, js::min(u, v)), js::min(z, js::max(u, v))]
    };
    let [p, q] = span(FROM, TO);
    if q - p < 0.05 {
        return;
    }
    let hall = span(-161., -57.);
    let steps = 4.;
    for n in [1, 3] {
        let road = |d: f64, n: usize| wide_road(c, st, plan, d, n);
        let axis = |d: f64| (road(d, n) + road(d, n + 1)) / 2.;
        let half = |d: f64| js::abs(road(d, n + 1) - road(d, n)) / 2. - RIM;
        let paved = |d: f64| half(d) / 4.4;
        let block = [P(-1., -0.6), P(-1., HEIGHT - 0.1), P(1., HEIGHT - 0.1), P(1., -0.6)];
        let along = |stretch| Sweep { shift: Some(&axis), stretch: Some(stretch), ..Sweep::default() };
        b.sweep_with(Mat::CEMENT, p, q, &block, 0x9a958b, 0.5, steps, along(&half));
        let floor = [P(-4.4, HEIGHT - 0.1), P(-4.4, HEIGHT), P(4.4, HEIGHT), P(4.4, HEIGHT - 0.1)];
        b.sweep_with(OPEN_PAVING, p, q, &floor, 0x8f8d88, 2.1, steps, along(&paved));
        for side in [-1., 1.] {
            let edge = |d: f64| axis(d) + side * half(d);
            let line = [P(-side * 0.02 - 0.06, HEIGHT + 0.012), P(-side * 0.02 + 0.06, HEIGHT + 0.012)];
            b.sweep_with(Mat::PAINT, p, q, &line, 0xe2ded2, 1., steps, Sweep { shift: Some(&edge), ..Sweep::default() });
            let studs = [P(-side * 0.95 - 0.15, HEIGHT + 0.014), P(-side * 0.95 + 0.15, HEIGHT + 0.014)];
            b.sweep_with(Mat::BUMPS, p, q, &studs, 0xffffff, 0.6, steps, Sweep { shift: Some(&edge), ..Sweep::default() });
        }
        // A pitched roof on one row of square posts, white over a cyan foot as on
        // the Line 1 island beside it. The hall covers the rest.
        for [u, v] in clip([p, q], hall) {
            let w = |d: f64| half(d) - 0.25;
            let along = || Sweep { shift: Some(&axis), stretch: Some(&w), ..Sweep::default() };
            let sheet = |h: f64, k: f64| -> [ProfilePoint; 3] { [P3(-1., 4.32 + h, k), P3(0., 4.92 + h, k), P3(1., 4.32 + h, k)] };
            b.sweep_with(ROOF_DECK, u, v, &sheet(0., 2.2), 0x8d9190, 0.8, steps, along());
            b.sweep_with(Mat::BASE, u, v, &sheet(0.09, 1.), 0x87a5b3, 1., steps, along());
            for side in [-1., 1.] {
                let edge = |d: f64| axis(d) + side * w(d);
                let tube = |d: f64| axis(d) + side * w(d) * 0.6;
                let fascia = [P(-0.03, 4.18), P(-0.03, 4.5), P(0.03, 4.5), P(0.03, 4.18)];
                b.sweep_with(Mat::PAINT, u, v, &fascia, 0x6f8f9f, 1., steps, Sweep { shift: Some(&edge), ..Sweep::default() });
                let lamp = [P(-0.05, 4.42), P(-0.05, 4.38), P(0.05, 4.38), P(0.05, 4.42)];
                b.sweep_with(Mat::LAMP, u, v, &lamp, 0xdce8f9, 1., steps, Sweep { shift: Some(&tube), ..Sweep::default() });
            }
        }
        let lo = st.d + c.dir * FROM;
        let pitch = 9.6;
        for i in js::range_to(0., js::floor((TO - FROM - 3.) / pitch)) {
            let d = lo + c.dir * (1.5 + i * pitch);
            if d < p || d >= q {
                continue;
            }
            let under = d >= hall[0] && d < hall[1];
            let x = axis(d);
            let top = if under { 6.2 } else { 4.8 };
            b.box_(Mat::BASE, d, x, (top + HEIGHT) / 2., 0.52, top - HEIGHT, 0.52, 0xdfe0dc);
            b.box_(Mat::PAINT, d, x, HEIGHT + 0.55, 0.54, 1.1, 0.54, 0x4fb5c0);
            b.box_(Mat::RUBBER, d, x, HEIGHT + 0.07, 0.56, 0.14, 0.56, 0x2b2d2e);
            if under {
                b.box_(Mat::LAMP, d, x + 1.2, 5., 0.15, 0.05, 1.3, 0xdce8f9);
            } else {
                b.box_(Mat::PAINT, d, x, 4.3, half(d) * 2. - 0.6, 0.16, 0.14, 0x9aa4a6);
            }
            if i % 3. == 1. {
                b.box_(Mat::BASE, d + c.dir * 3., x, HEIGHT + 0.43, 0.45, 0.07, 1.8, 0x995e32);
                b.box_(Mat::STEEL, d + c.dir * 3., x, HEIGHT + 0.2, 0.3, 0.4, 1.5, 0x3f4344);
            }
        }
    }
}
/// `[a, z]` without the part between `p` and `q`.
fn clip([a, z]: [f64; 2], [p, q]: [f64; 2]) -> Vec<[f64; 2]> {
    if q <= p || q <= a || p >= z {
        return vec![[a, z]];
    }
    let mut out = vec![];
    if p - a > 0.05 {
        out.push([a, p]);
    }
    if z - q > 0.05 {
        out.push([q, z]);
    }
    out
}
