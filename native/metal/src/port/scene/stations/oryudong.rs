//! src/scene/stations/oryudong.ts
use super::gyeongin::shell;
use super::gyeongin_halls::{SLAB, middle, oryu_deck::*};
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::seoul_facades::{FOLIAGE, tree};
use crate::scene::way::{gap_at, siding_at};

/// Ascending.
fn pair(p: f64, q: f64) -> [f64; 2] {
    [js::min(p, q), js::max(p, q)]
}
// Oryu-dong park deck and passages. Aerial photographs of January 2020 and
// platform views of the white clad piers (docs/seoul-line1-surface-stations.md).
// The pier pitch, the deck height and the planting are estimates.
/// Returns the covered stretch of the line.
pub fn oryu_dong(b: &Batch, st: &Platform, aprons: &[Apron], f: f64) -> [f64; 2] {
    let c = &*b.course;
    let axis = |d: f64| middle(c, d);
    let at = |u: f64| st.d + c.dir * u;
    let [a, z] = pair(at(FROM), at(TO));
    let [l, r] = if c.dir > 0. { [LEFT, RIGHT] } else { [-RIGHT, -LEFT] };
    // Sweeps follow the middle of the four tracks.
    let sweep = |key: Mat, a: f64, z: f64, points: &[ProfilePoint], color: u32, tile: f64| {
        b.sweep_with(key, a, z, points, color, tile, 8., Sweep { shift: Some(&axis), ..Default::default() });
    };
    shell(b, a, z, l, r, SOFFIT + 0.55, TOP, 0xa9a69e, &axis, Mat::CEMENT);
    // Precast girders run across the tracks between the lines of piers.
    for d in js::upto(a + 1.2, z, 2.4) {
        b.box_(Mat::CEMENT, d, axis(d) + (l + r) / 2., SOFFIT + 0.28, r - l - 0.6, 0.56, 0.62, 0x817e78);
    }
    let lines = 5.;
    let bay = (z - a) / lines;
    for i in js::through(0., lines, 1.) {
        let d = a + js::min(z - a - 1.1, js::max(1.1, i * bay));
        b.box_(Mat::CEMENT, d, axis(d) + (l + r) / 2., SOFFIT - 0.24, r - l - 0.6, 0.5, 1.7, 0x96938b);
        let half = gap_at(c, d) / 2.;
        for x in [half + 9.6, half + 19.4, -(half + 9.6), -(half + 19.4)] {
            b.box_(Mat::CEMENT, d, axis(d) + x, (SOFFIT - 1.9) / 2., 1.1, SOFFIT + 0.9, 1.3, 0xaaa79e);
        }
        // The platforms end 105 m out. The piers stand on their centre lines.
        for p in aprons {
            let x = (p.left + p.right) / 2.;
            let on = js::abs(d - st.d) < st.half - 1.;
            let low = if on { f } else { -0.6 };
            // The four roads draw together beyond the platforms.
            let (gap, siding) = (gap_at(c, d), siding_at(c, d));
            if !on && [0., gap, siding, gap - siding].iter().any(|q| js::abs(q - x) < 2.6) {
                continue;
            }
            // About 1.7 m thick against the railing in #29197.
            let thick = if on { 0.84 } else { 0.68 };
            b.pole(Mat::BASE, d, x, (low + SOFFIT - 0.4) / 2., thick, SOFFIT - 0.4 - low, 0xe9ebeb);
            for y in js::upto(low + 1.1, SOFFIT - 0.5, 1.24) {
                b.pole(Mat::BASE, d, x, y, thick + 0.004, 0.022, 0x8d9394);
            }
            b.pole(Mat::BASE, d, x, low + 0.09, thick + 0.01, 0.18, 0x2c2f31);
            if on {
                b.face(Mat::SHADOW, d, x, f + 0.034, 2.9, 2.9, 0., 0xffffff, -HALF);
            }
        }
    }
    let start = js::max(a, st.d - st.half);
    let end = js::min(z, st.d + st.half);
    for p in aprons {
        for s in [-1., 1.] {
            let x = (p.left + p.right) / 2. + s * ((p.right - p.left) / 2. - 1.2);
            for d in js::upto(start + 2., end - 1., 4.8) {
                b.box_(Mat::LAMP, d, x, SOFFIT - 1.5, 0.2, 0.08, 0.62, 0xdce8f9);
                b.box_(Mat::STEEL, d, x, SOFFIT - 0.75, 0.035, 1.5, 0.035, 0x7d8384);
            }
        }
    }
    // A closed wall with art panels follows the car park. On the other side
    // the lawn slopes down to the station square.
    let [street, park] = if c.dir > 0. { [l, r] } else { [r, l] };
    let out = c.dir;
    sweep(Mat::CEMENT, a, z, &[P3(street, -2.6, 0.8), P(street, TOP)], 0xb9b5ab, 2.4);
    let turf = crate::scene::season::turf(b, Mat::BASE);
    sweep(turf, a, z, &[P(park, TOP + 0.01), P(park + out * 7., TOP - 0.4), P(park + out * 31., -2.2)], 0x7d8650, 1.);
    for d in [a + 2.6, z - 2.6] {
        b.box_(Mat::BASE, d, axis(d) + street - out * 2.6, TOP / 2. + 0.4, 5.2, TOP + 5.6, 5.4, 0xb79f8f);
        b.box_(Mat::STEEL, d, axis(d) + street - out * 2.6, TOP / 2. + 0.6, 5.3, TOP + 1.4, 2.7, 0x3f6a64);
    }
    // Fascia, handrail and the coloured panels on the street side.
    for (x, s) in [(l, -1.), (r, 1.)] {
        let fascia = [P(x, TOP - 0.02), P(x, TOP + 0.62), P(x - s * 0.3, TOP + 0.62), P(x - s * 0.3, TOP)];
        sweep(Mat::BASE, a, z, &fascia, 0xc9c6bd, 2.);
        sweep(Mat::STEEL, a, z, &[P(x - s * 0.15, TOP + 1.16), P(x - s * 0.15, TOP + 1.22)], 0xa9afae, 1.);
        if s * c.dir > 0. {
            continue;
        }
        for d in js::upto(a + 6., z - 5., 11.5) {
            b.box_(Mat::BASE, d, axis(d) + x + s * 0.06, 3.9, 0.12, 3.6, 7.6, 0xc98d62);
        }
    }
    for d in [a, z] {
        b.box_(Mat::BASE, d, axis(d) + (l + r) / 2., TOP + 0.3, r - l, 0.64, 0.3, 0xc9c6bd);
    }
    // Paved square near the station, lawn and pines farther along.
    for (u, v, p, q, color, y) in [
        (TO - 3., TO - 44., -30., 36., 0xb6b3a9, 0.05),
        (TO - 45., FROM + 4., -40., 44., 0x8f8d58, 0.05),
        (TO - 3., TO - 44., -44., -31., 0x7d8650, 0.05),
        (TO - 3., TO - 44., 37., 49., 0x7d8650, 0.05),
        (TO - 46., FROM + 5., -7., -3., 0xc5beb0, 0.16),
    ] {
        let x = pair(c.dir * p, c.dir * q);
        let d = pair(at(u), at(v));
        sweep(if y < 0.1 && color != 0xb6b3a9 { turf } else { Mat::BASE }, d[0], d[1], &[P(x[0], TOP + y), P(x[1], TOP + y)], color, 1.);
    }
    if b.kit.has(FOLIAGE) {
        let rng = random(144.);
        for i in 0..26 {
            let edge = i % 2 == 0;
            let u = TO - 6. - rng.next() * (TO - FROM - 12.);
            let v = if edge { (if i % 4 != 0 { -1. } else { 1. }) * (35. + rng.next() * 8.) } else { -24. + rng.next() * 50. };
            if !edge && u > TO - 46. {
                continue;
            }
            let d = at(u);
            let p = b.coord(d, axis(d) + c.dir * v, TOP);
            let height = 3.4 + rng.next() * 2.6;
            tree(b, p.x, p.y, p.z, height, &rng, 3.2, false);
        }
    }
    // Passages from the ticket hall to both streets, with tiled lean-to roofs.
    let d = at(45.);
    let m = axis(d);
    for (p, q) in [(-43.6, -14.2), (14.2, 47.6)] {
        let x = pair(c.dir * p, c.dir * q);
        let across = |y: f64, h: f64, w: f64, color: u32, key: Mat| {
            b.box_(key, d, m + (x[0] + x[1]) / 2., y, x[1] - x[0], h, w, color);
        };
        across(SLAB + 0.5, 1., 5.2, 0x8b8984, Mat::CEMENT);
        across(SLAB + 1.75, 1.5, 5., 0xc08f86, Mat::BASE);
        across(SLAB + 3.15, 1.3, 4.9, 0x3f6a64, Mat::STEEL);
        across(SLAB + 4., 0.4, 5., 0xc08f86, Mat::BASE);
        for s in [-1., 1.] {
            let end = |x: f64| b.coord(d + s * 1.5, m + x, SLAB + 4.75);
            b.rod(Mat::BASE, end(x[0]), end(x[1]), 0.09, 0x7c3f35, 3.4);
        }
        for t in [0.22, 0.62, 0.98] {
            let k = if p < 0. { p + (q - p) * (1. - t) } else { p + (q - p) * t };
            let post = c.dir * k;
            if js::abs(post) > gap_at(c, d) / 2. + 3. {
                b.box_(Mat::CEMENT, d, m + post, (SLAB - 2.4) / 2., 0.8, SLAB + 2.4, 0.8, 0xb1aea6);
            }
        }
    }
    [a, z]
}
