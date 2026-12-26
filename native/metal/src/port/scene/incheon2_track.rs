//! src/scene/incheon2-track.ts
//!
//! Incheon Line 2 runs on jointed concrete slabs, on its viaducts and in the
//! tunnels, where the same fasteners show in the front views.
//! Front views Geomdan Oryu to Wanggil, Geomam to Geombawi and Namdong-gu
//! Office to Incheon Grand Park, linked from
//! docs/seoul-elevated-platforms.md: jointed plinths under the rails, a white
//! cover over the third rail, a raised walk between the roads and a plain low
//! parapet. Sizes are estimates.
use super::geometry::*;
use super::props::placing::walk_steps;
use super::turnout::Axis;
use super::way::gap_at;
use crate::course::Course;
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
fn along(x0: Axis) -> Sweep {
    Sweep { shift: Some(x0), ..Default::default() }
}

pub fn slab_track(b: &Batch, a: f64, z: f64, x0: Axis, second: bool, rail: f64, light: f64) {
    let c = &b.course;
    let concrete = tint(SLAB, light * 1.12);
    b.sweep_with(Mat::CEMENT, a, z, &[P(-1.86, -0.41), P(1.86, -0.41)], tint(0xb5aea1, light), 2.4, 3., along(x0));
    let plinth = [P3(-1.13, -0.41, 0.55), P3(-1.1, -0.17, 0.92), P(-0.5, -0.165), P(0.5, -0.165), P3(1.1, -0.17, 0.92), P3(1.13, -0.41, 0.55)];
    b.sweep_with(Mat::CEMENT, a, z, &plinth, concrete, 2.4, 2.5, along(x0));
    every(a, z, 5.2, |d| b.box_(Mat::RUBBER, d, x0(d), -0.166, 2.2, 0.012, 0.05, 0x4b463d));
    every(a, z, 0.65, |d| {
        for s in [-1., 1.] {
            b.box_(Mat::STEEL, d, x0(d) + s * rail, -0.15, 0.38, 0.034, 0.17, tint(0x5b4030, light));
        }
    });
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
        b.sweep_with(Mat::STEEL, u, v, &bar, 0x7d7468, 1., 2.5, along(x0));
        let hood = [P(x - 0.075, -0.02), P(x - 0.085, 0.1), P(x - 0.05, 0.135), P(x + 0.05, 0.135), P(x + 0.085, 0.1), P(x + 0.075, -0.02)];
        b.sweep_with(Mat::BASE, u, v, &hood, tint(COVER, light), 1., 2.5, along(x0));
        every(u, v, 3.9, |d| b.box_(Mat::BASE, d, x0(d) + x, -0.23, 0.16, 0.36, 0.12, 0xb9b4a8));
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
    b.sweep_with(Mat::CEMENT, u, v, &deck, tint(SLAB, 1.12), 2.4, 2.5, along(mid));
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
/// Raised walk with loop handrails, where the two roads run side by side.
pub fn centre_walk(b: &Batch, a: f64, z: f64, light: f64) {
    let c = &b.course;
    let wide = |d: f64| {
        let g = js::abs(gap_at(c, d));
        g > 3.7 && g < APART
    };
    if !wide(a) || !wide(z) || !wide((a + z) / 2.) {
        return;
    }
    let mid = |d: f64| gap_at(c, d) / 2.;
    let st = c.nearest((a + z) / 2.);
    let lo = st.d - st.half - 7.;
    let hi = st.d + st.half + 7.;
    for (u, v) in [(a, js::min(z, lo)), (js::max(a, hi), z)] {
        if light == 1. {
            walk_steps(b, u, v);
        }
        if v - u < 1. {
            continue;
        }
        if on_piers(c, (u + v) / 2.) {
            let walk = [P3(-0.3, 0.43, 0.5), P3(-0.3, 0.75, 0.9), P(0.3, 0.75), P3(0.3, 0.43, 0.5), P3(-0.3, 0.43, 0.5)];
            b.sweep_with(Mat::CEMENT, u, v, &walk, tint(SLAB, light), 2.4, 2.5, along(&mid));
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
            let d = (u + v) / 2.;
            // The open cut has a flat fill between the roads and no walk.
            if c.surface_level(d) - c.frame(d).y <= -0.8 {
                bracket_walk(b, u, v, &mid);
            }
            continue;
        }
        let kerb = [P3(-0.36, -0.41, 0.6), P(-0.36, -0.03), P(0.36, -0.03), P3(0.36, -0.41, 0.6)];
        b.sweep_with(Mat::CEMENT, u, v, &kerb, tint(SLAB, light), 2.4, 2.5, along(&mid));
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

pub fn slab_parapet(b: &Batch, a: f64, z: f64, side: f64, x0: Axis) {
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
    b.sweep_with(Mat::CEMENT, a, z, &wall, tint(0xece9e5, 1.12), 2.2, 2.5, along(x0));
    if on_piers(&b.course, (a + z) / 2.) {
        let (r, o) = (0.085, x + side * 0.12);
        let mut pipe = vec![P(o - side * r * 0.6, 0.6)];
        pipe.extend((0..=6).map(f64::from).map(|i| P(o - side * r * js::cos(js::PI * i / 6.), 0.67 + r * js::sin(js::PI * i / 6.))));
        pipe.push(P(o + side * r * 0.6, 0.6));
        b.sweep_with(Mat::STEEL, a, z, &pipe, 0xc3c1ba, 1., 2.5, along(x0));
    }
    every(a, z, 5.2, |d| b.box_(Mat::RUBBER, d, x0(d) + x + side * 0.12, 0.05, 0.27, 1.12, 0.025, 0x7a7468));
}
