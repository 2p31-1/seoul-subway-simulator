//! src/scene/incheon2-track.ts
//!
//! Incheon Line 2 runs on jointed concrete slabs, on its viaducts and in the
//! tunnels, where the same fasteners show in the front views.
//! Front views Geomdan Oryu to Wanggil, Geomam to Geombawi and Namdong-gu
//! Office to Incheon Grand Park, linked from
//! docs/seoul-elevated-platforms.md: jointed plinths under the rails, a white
//! cover over the third rail, a raised walk between the roads and a plain low
//! parapet. Sizes are estimates.
use super::cut_sides::land_rise;
use super::geometry::*;
use super::props::placing::walk_steps;
use super::tunnel_links::open_links;
use super::turnout::Axis;
use super::way::gap_at;
use crate::course::Course;
use crate::geom::{Color, rgb};
use crate::js;
use crate::material::{Mat, WEB_LOOK};

pub fn slab_line(c: &Course) -> bool {
    c.line.code == "Kb"
}
const SLAB: u32 = 0xe9e5de;
const COVER: u32 = 0xe9e9e4;

/// Fixed chainages keep the joints in place over the streamed sections.
fn every(a: f64, z: f64, pitch: f64, draw: impl Fn(f64)) {
    let mut i = js::ceil(a / pitch - 1e-6);
    while i * pitch < z - 1e-6 {
        draw(i * pitch);
        i += 1.;
    }
}
/// Every inner corner twice, so that the faces of cast concrete meet in an edge. Shared corners
/// would round the light over them.
fn crisp(points: &[ProfilePoint]) -> Vec<ProfilePoint> {
    points.windows(2).flat_map(|p| [p[0], p[1]]).collect()
}
fn along(x0: Axis) -> Sweep {
    Sweep { shift: Some(x0), ..Default::default() }
}
/// 도상이 레일과 함께 기우는 각. 함께 기우는 것은 추정이다.
fn tip(b: &Batch, d: f64) -> f64 {
    if WEB_LOOK { 0. } else { b.frame(d).roll * b.layout_sign(d) }
}
/// 그만큼 기운 면이 옆으로 1 m에 오르는 높이.
fn lean(b: &Batch, d: f64) -> f64 {
    js::sin(tip(b, d))
}
/// 레일을 받치는 깔판 한 쌍.
fn pads(b: &Batch, d: f64, x: f64, rail: f64, tone: Color) {
    let k = lean(b, d);
    for s in [-1., 1.] {
        b.box_r(Mat::STEEL, d, x + s * rail, s * rail * k - 0.15, 0.38, 0.034, 0.17, tone, 0., 0., tip(b, d));
    }
}

pub fn slab_track(b: &Batch, a: f64, z: f64, x0: Axis, second: bool, rail: f64, light: f64) {
    let c = &b.course;
    let concrete = tint(SLAB, light * 1.12);
    b.sweep_with(Mat::CEMENT, a, z, &[P(-1.86, -0.41), P(1.86, -0.41)], tint(0xb5aea1, light), 2.4, 3., along(x0));
    let plinth = [P3(-1.13, -0.41, 0.55), P3(-1.1, -0.17, 0.92), P(-0.5, -0.165), P(0.5, -0.165), P3(1.1, -0.17, 0.92), P3(1.13, -0.41, 0.55)];
    // 받침의 윗면과 제3궤조는 레일과 함께 기울고, 받침의 밑은 평평한 바닥에 남는다.
    let tilted = |d: f64, x: f64, y: f64| if y > -0.3 { y + x * lean(b, d) } else { y };
    let leaning = Sweep { height: Some(&tilted), ..along(x0) };
    b.sweep_with(Mat::CEMENT, a, z, &crisp(&plinth), concrete, 2.4, 2.5, leaning);
    every(a, z, 5.2, |d| b.box_r(Mat::RUBBER, d, x0(d), -0.166, 2.2, 0.012, 0.05, 0x4b463d, 0., 0., tip(b, d)));
    every(a, z, 0.65, |d| pads(b, d, x0(d), rail, tint(0x5b4030, light)));
    // Between stations the conductor lies on the parapet side. Along the
    // platforms it changes to the side away from the doors.
    let st = c.nearest((a + z) / 2.);
    let near = if second { 1. } else { -1. };
    let lo = st.d - st.half - 7.;
    let hi = st.d + st.half + 7.;
    for (u, v, s) in [(a, js::min(z, lo), near), (js::max(a, lo), js::min(z, hi), -near), (js::max(a, hi), z, near)] {
        if v - u <= 0.05 {
            continue;
        }
        let x = s * 1.36;
        let bar = [P(x - 0.045, -0.06), P(x - 0.045, 0.03), P(x + 0.045, 0.03), P(x + 0.045, -0.06)];
        b.sweep_with(Mat::STEEL, u, v, &bar, 0x7d7468, 1., 2.5, leaning);
        let hood = [P(x - 0.075, -0.02), P(x - 0.085, 0.1), P(x - 0.05, 0.135), P(x + 0.05, 0.135), P(x + 0.085, 0.1), P(x + 0.075, -0.02)];
        b.sweep_with(Mat::BASE, u, v, &hood, tint(COVER, light), 1., 2.5, leaning);
        every(u, v, 3.9, |d| {
            // 바닥(-0.41 m)에서 제3궤조의 밑까지.
            let high = 0.36 + x * lean(b, d);
            b.box_(Mat::BASE, d, x0(d) + x, high / 2. - 0.41, 0.16, high, 0.12, 0xb9b4a8);
        });
    }
}

/// Between the tunnel mouths of Dokjeong and Asiad Main Stadium the walk
/// stands on piers level with the car floor, one long handrail follows its edge
/// beside the road towards Geomdan Oryu, and a pipe tops the parapets. Front
/// views D0nF5q4J4-s 750-1000 s and CzhLxpfevx8 768-876 s. The rail gauge in
/// the pictures gave the heights; the ends are read from the running time.
pub fn on_piers(c: &Course, d: f64) -> bool {
    let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code);
    let (Some(from), Some(to)) = (at("I206"), at("I208")) else { return false };
    (d - from.d) * c.dir > 1200. && (d - to.d) * c.dir < 490.
}
const PALE: u32 = 0xb9bdbd;

/// The walk of the other viaducts: a slab at knee height on splayed brackets,
/// with ladder-like loop rails along its middle. Front views D0nF5q4J4-s
/// 111-231 s and 2928-3045 s; the pitch is read from the perspective of the
/// rails, about 3 m.
fn bracket_walk(b: &Batch, u: f64, v: f64, mid: Axis) {
    let deck = [P3(-0.5, 0.29, 0.5), P3(-0.5, 0.42, 0.95), P(0.5, 0.42), P3(0.5, 0.29, 0.5), P3(-0.5, 0.29, 0.5)];
    b.sweep_with(Mat::CEMENT, u, v, &crisp(&deck), tint(SLAB, 1.12), 2.4, 2.5, along(mid));
    every(u, v, 2.6, |d| {
        b.box_(Mat::CEMENT, d, mid(d), 0.2, 0.96, 0.18, 0.22, tint(SLAB, 1.));
        b.box_(Mat::CEMENT, d, mid(d), -0.16, 0.5, 0.56, 0.2, tint(SLAB, 0.92));
    });
    every(u, v, 3.25, |d| {
        let x = mid(d);
        for k in [-1., 1.] {
            b.box_(Mat::STEEL, d, x + k * 0.2, 0.98, 0.05, 1.14, 0.05, PALE);
        }
        for y in [1.54, 0.8, 0.6] {
            b.box_(Mat::STEEL, d, x, y, 0.42, 0.05, 0.05, PALE);
        }
        b.box_(Mat::STEEL, d, x, 0.43, 0.5, 0.02, 0.12, PALE);
    });
}

/// Between the axes of two roads side by side, at most. The measured ones sway up to 5 m apart, as
/// just past Wanggil, and `track_spacing::adjacent` has the same limit.
const APART: f64 = if WEB_LOOK { 4.4 } else { 5.4 };
/// Where a flat fill lies between the roads instead of the walk: between the retaining walls at
/// Dokjeong and at Asiad Main Stadium (D0nF5q4J4-s 738 and 1011-1014 s) and in the second open
/// stretch before Unyeon (3078-3108 s). At the mouths past Wanggil, Namdong-gu Office and
/// Incheon Grand Park the walk goes on between the walls (252-258, 2925 and 3048-3051 s).
fn flat_fill(c: &Course, d: f64) -> bool {
    let past = |from: &str, to: &str, metres: f64| {
        let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).map(|s| s.d);
        let (Some(from), Some(to)) = (at(from), at(to)) else { return false };
        let way = js::sign(to - from);
        (d - from) * way > metres && (d - to) * way < 0.
    };
    past("I206", "I209", 0.) || past("I226", "I227", 600.)
}
/// That fill: pale concrete almost level with the plinths, with a gutter along each of them
/// (738, 1005-1014 and 3081-3105 s). The widths are estimates.
fn centre_slab(b: &Batch, a: f64, z: f64) {
    const TOP: f64 = -0.19;
    const GUTTER: f64 = 0.2;
    let c = &b.course;
    let mid = |d: f64| gap_at(c, d) / 2.;
    let half = |d: f64| js::abs(gap_at(c, d)) / 2. - 1.13 - GUTTER;
    let clear = |d: f64| {
        let st = c.nearest(d);
        js::abs(d - st.d) > st.half + 7. && half(d) > 0.3
    };
    if ![a, (a + z) / 2., z].into_iter().all(clear) {
        return;
    }
    let slab = [P3(-1., -0.41, 0.6), P(-1., TOP), P(1., TOP), P3(1., -0.41, 0.6)];
    let along = Sweep { shift: Some(&mid), stretch: Some(&half), ..Default::default() };
    b.sweep_with(Mat::CEMENT, a, z, &crisp(&slab), tint(SLAB, 1.12), 2.4, 2.5, along);
    every(a, z, 5.2, |d| b.box_(Mat::RUBBER, d, mid(d), TOP - 0.004, half(d) * 2., 0.012, 0.05, 0x4b463d));
}
/// From the front of a mouth to the end of the walk before it, est. (258 and 3051 s).
const MOUTH: f64 = 2.5;
/// Raised walk with loop handrails, where the two roads run side by side.
pub fn centre_walk(b: &Batch, a: f64, z: f64, light: f64) {
    let c = &b.course;
    if light == 1. && slab_line(c) && !on_piers(c, (a + z) / 2.) && flat_fill(c, (a + z) / 2.) {
        return centre_slab(b, a, z);
    }
    let wide = |d: f64| {
        let g = js::abs(gap_at(c, d));
        g > 3.7 && g < APART
    };
    if !wide(a) || !wide(z) || !wide((a + z) / 2.) {
        return;
    }
    let mid = |d: f64| gap_at(c, d) / 2.;
    let st = c.nearest((a + z) / 2.);
    let (mut lo, mut hi) = (st.d - st.half - 7., st.d + st.half + 7.);
    // It ends at the crossover before a station and leaves room up to the platforms (D0nF5q4J4-s 99 and 2970 s).
    for l in open_links(c).iter().filter(|l| c.nearest(l.low).d == st.d) {
        if l.high < st.d { lo = js::min(lo, l.low - 2.) } else { hi = js::max(hi, l.high + 2.) }
    }
    for (u, v) in [(a, js::min(z, lo)), (js::max(a, hi), z)] {
        if light == 1. {
            walk_steps(b, u, v);
        }
        if v - u < 1. {
            continue;
        }
        if on_piers(c, (u + v) / 2.) {
            let walk = [P3(-0.3, 0.43, 0.5), P3(-0.3, 0.75, 0.9), P(0.3, 0.75), P3(0.3, 0.43, 0.5), P3(-0.3, 0.43, 0.5)];
            b.sweep_with(Mat::CEMENT, u, v, &crisp(&walk), tint(SLAB, light), 2.4, 2.5, along(&mid));
            every(u, v, 2.6, |d| b.box_(Mat::CEMENT, d, mid(d), 0.01, 0.3, 0.86, 0.34, tint(SLAB, light * 0.8)));
            let edge = |d: f64| mid(d) + c.dir * js::sign(gap_at(c, d)) * 0.26;
            every(u, v, 2.6, |d| b.pole(Mat::STEEL, d, edge(d), 1.32, 0.024, 1.14, PALE));
            for y in [1.12, 1.5, 1.88] {
                let ring = [P(-0.022, y), P(0., y + 0.022), P(0.022, y), P(0., y - 0.022), P(-0.022, y)];
                b.sweep_with(Mat::STEEL, u, v, &ring, PALE, 1., 2.5, along(&edge));
            }
            continue;
        }
        if light == 1. {
            // Up to the pier of the mouth.
            let from = if c.tunnel(u - 0.5) { u + MOUTH } else { u };
            let to = if c.tunnel(v + 0.5) { v - MOUTH } else { v };
            if to - from > 1. {
                bracket_walk(b, from, to, &mid);
            }
            continue;
        }
        let kerb = [P3(-0.36, -0.41, 0.6), P(-0.36, -0.03), P(0.36, -0.03), P3(0.36, -0.41, 0.6)];
        b.sweep_with(Mat::CEMENT, u, v, &crisp(&kerb), tint(SLAB, light), 2.4, 2.5, along(&mid));
        every(u, v, 7.8, |d| {
            if d - 0.4 < u || d + 0.4 > v {
                return;
            }
            for k in [-1., 1.] {
                b.pole(Mat::STEEL, d + k * 0.3, mid(d), 0.48, 0.024, 1.02, 0xb9bdbd);
            }
            b.pipe(Mat::STEEL, d - 0.3, d + 0.3, mid(d), 0.99, 0.024, 0xb9bdbd);
            b.pipe(Mat::STEEL, d - 0.3, d + 0.3, mid(d), 0.52, 0.018, 0xb9bdbd);
        });
    }
}

/// The plinth and the fasteners of a crossover.
pub fn link_bed(b: &Batch, a: f64, z: f64, axis: Axis) {
    if z - a < 0.05 {
        return;
    }
    let plinth = [P3(-1.13, -0.41, 0.55), P3(-1.1, -0.172, 0.92), P(1.1, -0.172), P3(1.13, -0.41, 0.55)];
    let tilted = |d: f64, x: f64, y: f64| if y > -0.3 { y + x * lean(b, d) } else { y };
    let leaning = Sweep { height: Some(&tilted), ..along(axis) };
    b.sweep_with(Mat::CEMENT, a, z, &crisp(&plinth), tint(SLAB, 1.12), 2.4, 1., leaning);
    every(a, z, 0.65, |d| pads(b, d, axis(d), 0.75, Color::of(0x5b4030)));
}
/// A railing of three bars on the parapet beside the crossovers: on the side of the road for
/// Wanggil from the roof of Geomdan Oryu to past the points (D0nF5q4J4-s 93-99 s, gone by 102 s),
/// and on the other side before Incheon Grand Park (2970-2973 s). The top is read against the
/// rail gauge, the pitch and the ends are estimates.
pub fn switch_rail(b: &Batch, a: f64, z: f64) {
    const STEEL: u32 = 0xaeb3b5;
    // From and to in metres towards Unyeon, and the direction of the road beside it.
    const ROWS: [(&str, f64, f64, f64); 2] = [("I201", 26., 105., 1.), ("I226", -152., -26., -1.)];
    let c = &*b.course;
    for (code, from, to, road) in ROWS {
        let Some(st) = c.stations.iter().find(|s| s.stop.code == code) else { continue };
        let ends = [from, to].map(|m| st.d + c.dir * m);
        let (u, v) = (js::max(a, js::min(ends[0], ends[1])), js::min(z, js::max(ends[0], ends[1])));
        if v - u < 0.05 {
            continue;
        }
        // Over the middle of the parapet of the outer flank of that road.
        let own = c.dir == road;
        let x = |d: f64| {
            let gap = gap_at(c, d);
            if own { -js::sign(gap) * 2.6 } else { gap + js::sign(gap) * 2.6 }
        };
        every(u, v, 2., |d| b.pole(Mat::STEEL, d, x(d), 1.25, 0.026, 1.3, STEEL));
        for y in [1.04, 1.46, 1.88] {
            let ring = [P(-0.022, y), P(0., y + 0.022), P(0.022, y), P(0., y - 0.022), P(-0.022, y)];
            b.sweep_with(Mat::STEEL, u, v, &ring, STEEL, 1., 2.5, along(&x));
        }
    }
}

/// Clean grey concrete. The cement print is brown, so the tint leans to blue.
const GREY: Color = rgb(1.22, 1.32, 1.52);
/// The retaining walls start where the land comes this near to the rails.
pub fn in_cut(c: &Course, d: f64) -> bool {
    land_rise(c, d) > -0.8
}
/// Top of the retaining walls over the rails. They start level with the parapet.
fn wall_top(c: &Course, d: f64) -> f64 {
    js::max(0.6, land_rise(c, d) + 0.84)
}
/// From the outer road to the back of the retaining walls. The land is left out as far as this.
pub const WALL_BACK: f64 = 3.2;
const WALL_FACE: f64 = 2.62;

/// A retaining wall of the ramps to the tunnels: smooth grey concrete in one slope from the
/// parapet to the mouth, with the lines of the formwork and no coping. Front views
/// D0nF5q4J4-s 255, 738 and 1011-1014 s. The spacing of the lines and the thickness are estimates.
pub fn cut_wall(b: &Batch, u: f64, v: f64, s: f64, axis: Axis) {
    const FOOT: f64 = -1.6;
    let c = &b.course;
    let top = |d: f64| wall_top(c, d);
    let rows = js::ceil(js::max_of([u, (u + v) / 2., v].map(top)) - FOOT + 0.2);
    // Counted down from the top, so that the print keeps its size on a wall that grows.
    let mut face: Vec<ProfilePoint> = (0..=rows as usize).rev().map(|i| P(s * WALL_FACE, -(i as f64))).collect();
    face.extend([P(s * WALL_FACE, 0.), P(s * (WALL_BACK + 0.02), 0.), P(s * (WALL_BACK + 0.02), 0.), P(s * (WALL_BACK + 0.02), -1.)]);
    let height = |d: f64, _: f64, h: f64| js::max(FOOT, top(d) + h);
    let shade = |_: f64, _: f64, y: f64| 0.82 + 0.18 * js::min(1., js::max(0., y + 0.4) / 1.6);
    b.sweep_with(Mat::CEMENT, u, v, &face, GREY, 2.6, 2., Sweep { shift: Some(axis), height: Some(&height), lum: Some(&shade), ..Default::default() });
    let x = s * (WALL_FACE - 0.004);
    every(u, v, 2.4, |d| {
        let h = top(d);
        b.box_(Mat::BASE, d, axis(d) + x, (h + FOOT) / 2., 0.012, h - FOOT, 0.022, 0x85858a);
    });
    if [u, v].into_iter().all(|d| top(d) > 2.4) {
        let line = [P(x, -1.84), P(x, -1.81)];
        b.sweep_with(Mat::BASE, u, v, &line, 0x85858a, 1., 2., Sweep { shift: Some(axis), height: Some(&height), ..Default::default() });
    }
}

/// The mouth between those walls: a flush front of the same concrete over two openings with a
/// pier between them (D0nF5q4J4-s 255-258 and 3057 s). `h` is the ceiling and `wall` the distance
/// from the outer roads to the sides of the box.
pub fn slab_mouth(b: &Batch, d: f64, left: f64, right: f64, wall: f64, h: f64) {
    let c = &b.course;
    let top = js::max(wall_top(c, d), h + 1.74);
    let (l, r) = (left - WALL_BACK, right + WALL_BACK);
    b.box_(Mat::CEMENT, d, (l + r) / 2., (h + top) / 2., r - l, top - h, 0.6, GREY);
    for (from, to) in [(l, left - wall), (right + wall, r)] {
        b.box_(Mat::CEMENT, d, (from + to) / 2., (h - 0.6) / 2., to - from, h + 0.6, 0.6, GREY);
    }
    // The crossover before Unyeon passes through a mouth without a pier (3111 s).
    if right - left > 3.6 && !open_links(c).iter().any(|l| d > l.low && d < l.high) {
        b.box_(Mat::CEMENT, d, (left + right) / 2., (h - 0.4) / 2., 0.42, h + 0.4, 0.9, GREY);
    }
}

/// The parapet of the viaducts. The retaining walls of a cutting take its place.
pub fn slab_parapet(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) {
    let pieces = js::max(1., js::ceil((z - a) / 4.));
    let at = |i: f64| a + i * (z - a) / pieces;
    let mut from = None;
    for i in js::range(0., pieces) {
        let open = !in_cut(&b.course, (at(i) + at(i + 1.)) / 2.);
        match from {
            None if open => from = Some(at(i)),
            Some(u) if !open => {
                parapet(b, u, at(i), side, x0);
                from = None;
            }
            _ => {}
        }
    }
    if let Some(u) = from {
        parapet(b, u, z, side, x0);
    }
}
/// Closes its hollow where a wall takes its place.
pub fn parapet_end(b: &Batch, d: f64, side: f64, x0: Axis) {
    if !in_cut(&b.course, d) {
        b.box_(Mat::CEMENT, d, x0(d) + side * 2.6, -0.3, 0.24, 1.8, 0.04, tint(0xece9e5, 1.12));
    }
}
fn parapet(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) {
    let x = side * 2.48;
    let wall = [
        P3(x, -0.41, 0.7),
        P(x, 0.46),
        P(x - side * 0.05, 0.48),
        P(x - side * 0.05, 0.6),
        P(x + side * 0.3, 0.6),
        P(x + side * 0.3, 0.46),
        P(x + side * 0.24, 0.44),
        P(x + side * 0.24, -1.2),
    ];
    b.sweep_with(Mat::CEMENT, a, z, &crisp(&wall), tint(0xece9e5, 1.12), 2.2, 2.5, along(x0));
    if on_piers(&b.course, (a + z) / 2.) {
        let (r, o) = (0.085, x + side * 0.12);
        let mut pipe = vec![P(o - side * r * 0.6, 0.6)];
        pipe.extend((0..=6).map(f64::from).map(|i| P(o - side * r * js::cos(js::PI * i / 6.), 0.67 + r * js::sin(js::PI * i / 6.))));
        pipe.push(P(o + side * r * 0.6, 0.6));
        b.sweep_with(Mat::STEEL, a, z, &pipe, 0xc3c1ba, 1., 2.5, along(x0));
    }
    every(a, z, 5.2, |d| b.box_(Mat::RUBBER, d, x0(d) + x + side * 0.12, 0.05, 0.27, 1.12, 0.025, 0x7a7468));
}
