//! K4 Dongjak Bridge. The blue ribs and separate road girders are visible in
//! https://commons.wikimedia.org/wiki/File:Dongjak_Bridge.jpg (2010).
//! Dimensions are visual estimates from src/scene/seoul-bridges.ts.
use super::{ASPHALT, CONCRETE, Frame, LIT, Land, Mesh, Route, STEEL, block, offset, strip};
use std::ops::Range;

const BLUE: u32 = 0x3589b2;
const ROAD: f32 = 5.9; // Centre of a 10 m carriageway relative to its arch.

fn span(route: &Route) -> Range<f32> {
    if route.code != "K4" {
        return 0.0..0.0;
    }
    // Match the Ichon–Dongjak water fractions in network.ts and the 20.4 m
    // extension at each bank in bridges.ts, including on the reverse course.
    let stop = |code| route.stops.iter().find(|s| s.code == code).unwrap().d;
    let north = stop("430");
    let gap = stop("431") - north;
    let a = north + gap * 0.39;
    let b = north + gap * 0.89;
    a.min(b) - 20.4..a.max(b) + 20.4
}

pub(super) fn draw(m: &mut Mesh, route: &Route, land: &Land, start: f32, end: f32) -> Range<f32> {
    let range = span(route);
    if range.is_empty() || start >= range.end || end <= range.start {
        return range;
    }
    // Anchor panels to the entire crossing, never to the moving render window.
    let length = range.end - range.start;
    let modules = (length / 40.).round() as i32;
    let first = (modules - 6) / 2 * 8;
    let panel = length / (modules * 8) as f32;
    let at = |i| range.start + i as f32 * panel;
    for i in 0..modules * 8 {
        if at(i + 1) <= start || at(i) >= end {
            continue;
        }
        let a = route.sample(at(i));
        let b = route.sample(at(i + 1));
        let arch = (first..first + 48).contains(&i);
        let n = (i - first).rem_euclid(16);
        let footing = if arch { n == 0 } else { i % 8 == 0 };
        if footing {
            pier(m, land, a);
        }
        if i + 1 == modules * 8 {
            pier(m, land, b);
        }
        if arch {
            rib(m, a, b, n);
        }
        for side in [-1., 1.] {
            road(m, a, b, side, i);
        }
    }
    range
}

fn edge(f: Frame, side: f32) -> f32 {
    offset(f) * 0.5 + side * (f.gap * 0.5 + 2.93)
}

fn rib(m: &mut Mesh, a: Frame, b: Frame, n: i32) {
    let height = |j: i32| 0.41 + 10.65 * (j * (16 - j)) as f32 / 64.;
    let (h, k) = (height(n), height(n + 1));
    // First cross tie at 8.40 m, above the 7.93 m catenary portals.
    if (4..=12).contains(&n) {
        m.beam(
            a.at(edge(a, -1.), h, 0.),
            a.at(edge(a, 1.), h, 0.),
            0.38,
            0.4,
            BLUE,
        );
    }
    for side in [-1., 1.] {
        let (x, u) = (edge(a, side), edge(b, side));
        m.beam(a.at(x, h, 0.), b.at(u, k, 0.), 0.74, 0.9, BLUE);
        m.beam(
            a.at(x, h + 0.44, 0.),
            b.at(u, k + 0.44, 0.),
            0.84,
            0.07,
            0x6badca,
        );
        if n != 0 {
            block(m, a, [x, h * 0.5, 0.], [0.18, h, 0.21], BLUE);
            block(m, a, [x, 0.72, 0.], [0.45, 0.64, 0.39], 0x386c8a);
        }
        if (4..12).contains(&n) {
            m.beam(
                a.at(x, h, 0.),
                b.at(edge(b, -side), k, 0.),
                0.19,
                0.18,
                0x4b92b4,
            );
        }
    }
}

fn road(m: &mut Mesh, a: Frame, b: Frame, side: f32, i: i32) {
    let (x, u) = (edge(a, side), edge(b, side));
    let mut band = |r: f32, y, w: f32, h, color| {
        strip(
            m,
            a,
            b,
            x + side * r,
            u + side * r,
            y,
            y,
            side * w,
            h,
            color,
        );
    };
    band(ROAD - 5., 0.645, 10., 0., ASPHALT | 0x535456);
    band(ROAD - 5., -0.985, 10., 0., 0x666664);
    for r in [ROAD - 5., ROAD + 5.] {
        band(r, -0.985, 0., 1.63, BLUE);
    }
    for (r, y, w, h, c) in [
        (0., -0.7, 0.33, 1.95, BLUE),
        (0., 0.32, 0.46, 0.1, STEEL),
        (ROAD + 5., 1.03, 0.42, 0.86, CONCRETE),
    ] {
        m.beam(
            a.at(x + side * r, y, 0.),
            b.at(u + side * r, y, 0.),
            w,
            h,
            c,
        );
    }
    for r in [ROAD - 1.67, ROAD + 1.67] {
        let p = a.at(x + side * r, 0.67, 0.);
        let q = b.at(u + side * r, 0.67, 0.);
        m.beam(p.lerp(q, 0.26), p.lerp(q, 0.74), 0.16, 0.035, 0xe3dfcc);
    }
    if i % 4 == 0 {
        let pole = x + side * (ROAD + 4.85);
        let tip = pole - side * 2.46;
        block(m, a, [pole, 4.66, 0.], [0.094, 8., 0.094], STEEL);
        m.beam(a.at(pole, 8.66, 0.), a.at(tip, 9.26, 0.), 0.12, 0.12, STEEL);
        block(m, a, [tip, 9.26, 0.], [1.05, 0.2, 0.4], LIT | 0xffefd7);
    }
}

fn pier(m: &mut Mesh, land: &Land, f: Frame) {
    for side in [-1., 0., 1.] {
        let x = edge(f, side) + side * ROAD;
        let p = f.at(x, 0., 0.);
        let foot = (land.ground(p.x, p.z) - p.y - 1.).min(-4.);
        let w = if side == 0. { f.gap + 5.8 } else { 9. };
        block(m, f, [x, -2.09, 0.], [w + 1.2, 1.22, 3.24], 0x969080);
        block(
            m,
            f,
            [x, (foot - 2.64) * 0.5, 0.],
            [w - 0.72, -2.64 - foot, 2.64],
            0x948f86,
        );
        if side != 0. {
            for dx in [-2.9, 2.9] {
                block(m, f, [x + dx, -1.23, 0.], [1.1, 0.52, 1.32], 0x414749);
            }
        }
    }
}
