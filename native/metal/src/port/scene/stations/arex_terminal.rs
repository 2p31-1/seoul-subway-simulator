//! src/scene/stations/arex-terminal.ts
use super::arex_hall_parts::{Spot, bar_in, mass, panel, pillar, tiled};
use super::arex_parts::{Shed, across, along};
use crate::geom::{Shade, color};
use crate::js;
use crate::material::{Mat, Material};
use crate::scene::airport_stations::DAYLIGHT;
use crate::scene::geometry::*;

// Incheon Int'l Airport Terminal 1 (A10). Both islands stand in one tall
// room under a waffle slab, with free-standing air drums and head boxes over
// the doors that stop short of the slab (photos 24760, 27988 and 28488).
// Towards Seoul the slab gives way to a glazed lattice vault (25730, 28852
// and 24142). The express island lies 4 to 12 m beyond the near track in
// OSM. Height, extent and position of the vault are estimates.
const WEST: f64 = -11.6;
const ROAD: f64 = -5.;
const EDGE: f64 = -6.65;
/// Vault: from, to, its springing lines, their height and the rise.
const FROM: f64 = -61.;
const TO: f64 = -28.;
const NEAR: f64 = -7.6;
const FAR: f64 = 10.7;
const LOW: f64 = 6.9;
const RISE: f64 = 5.1;
const CONCRETE: u32 = 0x9c9a94;
/// Strips from springing to springing.
const N: f64 = 16.;

pub fn under_vault(t: f64, margin: f64) -> bool {
    t > FROM - margin && t < TO + margin
}
/// A point of the vault, `u` running from the near springing to the far one.
fn vault(t: f64, u: f64, k: f64) -> Spot {
    let (m, w) = ((NEAR + FAR) / 2., (FAR - NEAR) / 2.);
    let e = PI * (1. - u);
    [t, m + w * k * js::cos(e), LOW + RISE * k * js::pow(js::sin(e), 0.86)]
}

pub fn terminal_hall(s: &Shed, roof: f64, wells: &[[f64; 2]], centre: f64) {
    let &Shed { b, f, gap, st, .. } = s;
    let half = st.half;
    let east = gap + 2.48;
    if !b.kit.has(DAYLIGHT) {
        b.kit.set("arex-skylight", Material { color: color(0xc5e7ff), ..Material::basic() });
    }
    slab(s, roof, wells, centre, east);
    let whole = |key: Mat, line: &[ProfilePoint], color: Shade, step: f64, tile: f64| run(s, key, [-half, half], line, color, step, tile);
    // Head box over the doors, with a flat lid at eye level from above.
    for (q, k) in [(st.edge, 1.), (gap - st.edge, -1.)] {
        let line = [P(q + k * 0.31, f + 2.94), P(q + k * 0.31, f + 3.42), P(q - k * 0.12, f + 3.42), P(q - k * 0.12, f + 2.94)];
        whole(Mat::PAINT, &line, 0xa9adb0.into(), 6.5, 1.);
    }

    // Second road and the express island, with no doors on this side.
    whole(Mat::BED, &[P(EDGE, -0.41), P(-2.4, -0.41)], 0x4f4e4c.into(), 8., 2.8);
    for o in [-0.75, 0.75] {
        let c = ROAD + o;
        whole(Mat::GRIME, &[P(c - 0.06, -0.15), P(c - 0.03, -0.013), P(c + 0.03, -0.013), P(c + 0.06, -0.15)], 0x724c36.into(), 6.5, 1.);
        whole(Mat::CHROME, &[P(c - 0.033, -0.013), P(c, 0.), P(c + 0.033, -0.013)], 0xd7c9b5.into(), 6.5, 1.);
    }
    whole(Mat::CEMENT, &[P(EDGE, -0.41), P(EDGE, f - 0.16)], 0x8b8983.into(), 6.5, 2.);
    whole(crate::scene::platform_finish::PAVING, &[P3(EDGE, f - 0.16, 0.6), P(EDGE, f), P(WEST, f)], 0xaaa69d.into(), 6.5, 1.2);
    whole(Mat::BUMPS, &[P(EDGE - 0.9, f + 0.0105), P(EDGE - 0.6, f + 0.0105)], 0xf0c26a.into(), 6.5, 0.3);
    let high = roof + 0.42;
    whole(Mat::CEMENT, &[P3(WEST, f, 0.5), P3(WEST, roof, 0.3), P3(WEST, high, 0.2)], 0x77766f.into(), 6.5, 2.4);
    for t in js::upto(-half + 4., half, 8.) {
        if js::abs(t - 3.) > 7. {
            pillar(s, Mat::PAINT, t, -8.35, f, roof, 0.42, 0xb9b5aa);
        }
    }
    mass(s, Mat::CEMENT, 3., -9.2, (f + roof) / 2., 3.6, roof - f, 11., 0xa5a197);
    // Poles between the roads carry the wire of the second one and, under the
    // vault, the clamps of the near one, which fall every 10 m from the middle.
    for t in js::upto(-js::floor(half / 10.) * 10., half, 10.) {
        pillar(s, Mat::STEEL, t, -2.62, -0.4, 6.5, 0.085, 0xa3a7a8);
        if under_vault(t, 0.) {
            bar_in(s, Mat::STEEL, [t, -2.62, 6.42], [t, 0.3, 6.42], 0.09, 0x9da1a3);
        }
        bar_in(s, Mat::STEEL, [t, -2.62, 5.05], [t, ROAD, 5.05], 0.09, 0x9da1a3);
        for k in [0., 1., 2.] {
            pillar(s, Mat::BASE, t, -3.2 - k * 0.13, 4.98, 5.12, 0.07, 0x5f4b40);
        }
    }
    whole(Mat::STEEL, &[P(ROAD - 0.03, 4.97), P(ROAD + 0.03, 4.97)], 0x966344.into(), 6.5, 1.);
    lattice(s, roof, east);
    for t in [-half, half] {
        let k = if t < 0. { 1. } else { -1. };
        tiled(s, Mat::CEMENT, [[t, WEST, -0.41], [t, -7.5, -0.41], [t, -7.5, high], [t, WEST, high]], 0x77766f, 2.);
        tiled(s, Mat::CEMENT, [[t, -7.5, 5.1], [t, east, 5.1], [t, east, high], [t, -7.5, high]], 0x77766f, 2.);
        let q = t - k * 0.3;
        panel(s, Mat::RUBBER, [q, -7.5, -0.41], [q, -2.4, -0.41], [q, -2.4, 5.1], [q, -7.5, 5.1], 0x0b0c0d);
    }
}

fn run(s: &Shed, key: Mat, [from, to]: [f64; 2], line: &[ProfilePoint], color: Shade, step: f64, tile: f64) {
    if to - from < 0.05 {
        return;
    }
    let (p, q) = (along(s, from), along(s, to));
    let line: Vec<_> = line.iter().map(|&[q, y, k]| P3(across(s, q), y, k)).collect();
    s.b.sweep(key, js::min(p, q), js::max(p, q), &line, color, tile, step);
}

/// Slab, ribs and rafters, leaving out the vault and the stair openings.
fn slab(s: &Shed, roof: f64, wells: &[[f64; 2]], centre: f64, east: f64) {
    let half = s.st.half;
    let high = roof + 0.42;
    let pitch = 1.55;
    let cells = js::round((east - WEST) / pitch);
    let bay = (east - WEST) / cells;
    let solid =
        |t: f64, q: f64| !under_vault(t, 0.) && !(js::abs(q - centre) < 1.5 && wells.iter().any(|&[p, o]| t > p && t < o));
    let mut breaks = vec![-half, FROM, TO];
    breaks.extend(wells.iter().flatten());
    breaks.push(half);
    js::sort_by(&mut breaks, |p, q| p - q);
    let lanes = [[WEST, centre - 1.5], [centre - 1.5, centre + 1.5], [centre + 1.5, east]];
    for pair in breaks.windows(2) {
        let [from, to] = [pair[0], pair[1]];
        let t = (from + to) / 2.;
        if to - from < 0.05 {
            continue;
        }
        for [l, r] in lanes {
            let m = (l + r) / 2.;
            if solid(t, m) {
                run(s, Mat::LIGHT, [from, to], &[P(l, high), P3(m, high, 0.93), P(r, high)], tint(CONCRETE, 0.36).into(), 6.5, 1.);
            }
        }
        for k in js::range_to(0., cells) {
            let q = WEST + k * bay;
            if solid(t, q) {
                let rib = [P3(q - 0.17, high, 0.5), P(q - 0.11, roof), P(q + 0.11, roof), P3(q + 0.17, high, 0.5)];
                run(s, Mat::LIGHT, [from, to], &rib, tint(CONCRETE, 0.6).into(), 13., 1.);
            }
        }
    }
    for t in js::upto(-half + 0.6, half, pitch) {
        if under_vault(t, 0.1) {
            continue;
        }
        let rafter =
            |l: f64, r: f64| mass(s, Mat::LIGHT, t, (l + r) / 2., (roof + high) / 2., r - l, high - roof, 0.22, tint(CONCRETE, 0.54));
        if solid(t, centre) {
            rafter(WEST, east);
        } else {
            rafter(lanes[0][0], lanes[0][1]);
            rafter(lanes[2][0], lanes[2][1]);
        }
    }
}

/// Lattice vault between two concrete bands with round holes.
fn lattice(s: &Shed, roof: f64, east: f64) {
    let span = [FROM, TO];
    for (q, k) in [(NEAR, 1.), (FAR, -1.)] {
        let band = [P3(q - k * 0.5, roof - 0.75, 0.55), P3(q, roof - 0.75, 0.6), P3(q + k * 0.12, roof - 0.1, 0.9), P3(q, LOW + 0.05, 1.)];
        run(s, Mat::LIGHT, span, &band, tint(CONCRETE, 0.62).into(), 6.5, 1.);
        for t in js::upto(FROM + 3., TO, 6.) {
            mass(s, Mat::LIGHT, t, q + k * 0.09, roof - 0.2, 0.02, 0.24, 0.5, 0x33312d);
        }
    }
    // Low ceilings over the recesses behind both bands.
    run(s, Mat::LIGHT, span, &[P(WEST, roof - 0.7), P(NEAR - 0.4, roof - 0.7)], tint(CONCRETE, 0.3).into(), 6.5, 1.);
    run(s, Mat::LIGHT, span, &[P(FAR + 0.4, roof), P(east, roof)], tint(CONCRETE, 0.36).into(), 6.5, 1.);
    for i in js::range(0., N) {
        let (u, v) = (i / N, (i + 1.) / N);
        panel(s, DAYLIGHT, vault(FROM, u, 1.), vault(TO, u, 1.), vault(TO, v, 1.), vault(FROM, v, 1.), 0xffffff);
    }
    let lean = 11.;
    let step = lean * 2. / N;
    for (k, wide, color) in [(0.985, 0.07, 0x7d7a72), (0.92, 0.095, 0xb3afa3)] {
        for o in [-1., 1.] {
            for t in js::upto(FROM - lean, TO + lean, step) {
                for i in js::range(0., N) {
                    let p = t + (if k < 0.95 { step / 2. } else { 0. }) + o * lean * (i / N - 0.5) * 2.;
                    let q = p + o * lean * 2. / N;
                    if js::min(p, q) >= FROM && js::max(p, q) <= TO {
                        let (u, v) = (i / N, (i + 1.) / N);
                        let at = |t: f64, u: f64| vault(t, u, k);
                        panel(s, Mat::LIGHT, at(p - wide, u), at(p + wide, u), at(q + wide, v), at(q - wide, v), color);
                    }
                }
            }
        }
    }
    // Struts from every other outer node to the inner nodes beside it. With
    // the bars one bay apart both layers cross at the same t.
    let mut k = 1.;
    while FROM + k * step < TO {
        for i in js::upto(1. + k % 2., N, 2.) {
            for o in [-1., 1.] {
                let t = FROM + k * step;
                let a = vault(t, i / N, 0.985);
                let (u, v) = (vault(t, i / N, 0.92), vault(t, (i + o) / N, 0.92));
                let (q, y) = ((u[1] + v[1]) / 2., (u[2] + v[2]) / 2.);
                let w = 0.045;
                panel(s, Mat::LIGHT, [t - w, a[1], a[2]], [t + w, a[1], a[2]], [t + w, q, y], [t - w, q, y], 0x8f8b81);
            }
        }
        k += 1.;
    }
    for i in js::range(1., N) {
        let [_, q, y] = vault(0., i / N, 0.95);
        run(s, Mat::LIGHT, span, &[P(q - 0.05, y), P(q + 0.05, y)], 0x99968c.into(), 33., 1.);
    }
    // Travelling cradle on its two rails.
    for u in [0.3, 0.7] {
        bar_in(s, Mat::PAINT, vault(FROM, u, 0.9), vault(TO, u, 0.9), 0.09, 0x6d6b66);
    }
    let cradle = (FROM + TO) / 2. - 4.;
    let [_, l, h] = vault(0., 0.3, 0.88);
    let r = vault(0., 0.7, 0.88)[1];
    for o in [-0.55, 0.55] {
        for y in [h, h - 0.8] {
            bar_in(s, Mat::PAINT, [cradle + o, l - 0.5, y], [cradle + o, r + 0.5, y], 0.07, 0xb9b4a6);
        }
        for i in js::range(0., 8.) {
            let [p, q] = [i, i + 1.].map(|j| l + (r - l) * j / 8.);
            let (from, to) = if i % 2. != 0. { (h, h - 0.8) } else { (h - 0.8, h) };
            bar_in(s, Mat::PAINT, [cradle + o, p, from], [cradle + o, q, to], 0.04, 0xb9b4a6);
        }
    }
    for q in [l - 0.5, r + 0.5] {
        mass(s, Mat::PAINT, cradle, q, h - 0.4, 0.45, 1., 1.5, 0xb9b4a6);
    }
    let m = (NEAR + FAR) / 2.;
    mass(s, Mat::PAINT, cradle, m, h + 0.55, 0.75, 1.3, 0.75, 0x3c5f86);
    for o in [-1., 1.] {
        mass(s, Mat::PAINT, cradle, m + o * 0.75, h + 0.15, 0.5, 0.8, 0.8, 0x9a968a);
    }
    // End walls of the vault above the slab.
    for t in span {
        for i in js::range(0., N) {
            let ([_, q, y], [_, v, x]) = (vault(t, i / N, 1.), vault(t, (i + 1.) / N, 1.));
            panel(s, Mat::LIGHT, [t, q, roof], [t, v, roof], [t, v, x], [t, q, y], tint(CONCRETE, 0.5));
        }
    }
}
