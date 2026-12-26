//! src/scene/stations/arex-unseo.ts
use super::arex_parts::{Shed, Skin, barrel, barrel_height, cross_board, rib, shell, stools};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::props::placing::platform::ends_arex;

// Unseo (A08). Curved tubular columns stand against the outer glazing and
// leave the side platforms clear. A swelling white soffit rises from the
// screen doors to a strip of skylight. Dimensions follow the 2026 photo.
const BASE: f64 = -0.4;
const RISE: f64 = 8.75;
const POWER: f64 = 2.35;
const PALE: u32 = 0xe5e5e1;
fn radius(s: &Shed) -> f64 {
    js::max_of(s.aprons.iter().map(|p| p.right)) - s.gap / 2. + 0.42
}
pub fn unseo_height(s: &Shed, x: f64) -> f64 {
    barrel_height(x - s.gap / 2., radius(s), BASE, RISE, POWER)
}
/// From the outer edge of a platform to the inner side of a rib at the height `y`. `half` is
/// the distance of that edge from the middle between the tracks.
pub fn rib_inset(half: f64, y: f64, thick: bool) -> f64 {
    let out = (half + 0.42) * js::pow(1. - js::pow((y - BASE) / RISE, POWER), 1. / POWER);
    half - out + 0.15 + if thick { 0.15 } else { 0.055 }
}
pub fn unseo_roof(s: &Shed) {
    let &Shed { b, st, labels, a, z, f, gap, .. } = s;
    let c = gap / 2.;
    let r = radius(s);
    let points = barrel(c, r, BASE, RISE, POWER, 20.);
    let mid = [c, 2.4];
    let height = |x: f64| unseo_height(s, x);
    let inner = gap / 2. + st.edge;
    shell(
        b,
        [a, z],
        &points,
        |i| {
            let u = js::abs((points[i as usize][0] + points[(i + 1.) as usize][0]) / 2. - c);
            let y = (points[i as usize][1] + points[(i + 1.) as usize][1]) / 2.;
            if y < f - 0.2 {
                return None;
            }
            if y > f + 0.5 && y < f + 3.7 {
                // Photos 46909 and 24756.
                return Some(Skin::Tinted(0x7fb0b2));
            }
            if u > inner + 0.6 && u < inner + 2.4 {
                return Some(Skin::Glass(0xdfeaf0));
            }
            Some(Skin::Solid { outer: 0xc6cacc, inner: 0xe6e6e2 })
        },
        mid,
        1.95,
    );
    for i in js::range(1., points.len() as f64 - 1.) {
        let [x, y] = points[i as usize];
        if y < f {
            continue;
        }
        let q = x + js::sign(c - x) * 0.08;
        b.sweep(
            Mat::PAINT,
            a,
            z,
            &[P(q - 0.03, y - 0.04), P(q - 0.03, y - 0.12), P(q + 0.03, y - 0.12), P(q + 0.03, y - 0.04)],
            PALE,
            1.,
            3.2,
        );
    }
    // Closely spaced window bars between the panel joints of the side walls.
    for pair in points.windows(2) {
        let ([x, y], [u, v]) = (pair[0], pair[1]);
        for e in [0.33, 0.67] {
            let h = y + (v - y) * e;
            let q = x + (u - x) * e;
            let k = js::sign(c - q);
            if h > f + 0.6 && h < f + 3.7 {
                let bar = [P(q + k * 0.03, h + 0.035), P(q + k * 0.1, h + 0.035), P(q + k * 0.1, h - 0.035), P(q + k * 0.03, h - 0.035)];
                b.sweep(Mat::PAINT, a, z, &bar, PALE, 1., 6.);
            }
        }
    }
    let n = js::round((z - a) / 3.15);
    let pitch = (z - a) / n;
    for i in js::range_to(0., n) {
        rib(b, a + i * pitch, &points, mid, 0.15, if i % 2. != 0. { 0.055 } else { 0.15 }, if i % 2. != 0. { 0xd1d2cf } else { PALE });
    }
    for &Apron { left, right, fence } in s.aprons {
        // Outward from the tracks.
        let k = fence;
        let edge = if k < 0. { right } else { left };
        let wall = if k < 0. { left } else { right };
        let m = (left + right) / 2.;
        let head = f + 2.95;
        let low = f + 0.52;
        b.sweep(Mat::BASE, a, z, &[P(wall, -1.3), P(wall, low), P(wall - k * 0.14, low), P(wall - k * 0.14, f)], 0xc9cac6, 1., 3.2);
        for y in [0.62, 1.02] {
            b.sweep(
                Mat::STEEL,
                a,
                z,
                &[P(wall - k * 0.42, f + y), P(wall - k * 0.42, f + y + 0.05), P(wall - k * 0.47, f + y + 0.05), P(wall - k * 0.47, f + y)],
                0xc5cacc,
                1.,
                3.2,
            );
        }
        // Fluted band, then the soffit. Its back keeps the tracks enclosed.
        let x = |u: f64| edge + k * u;
        let top = height(edge + k * 0.95) - 0.14;
        b.sweep(Mat::BASE, a, z, &[P(x(0.06), head), P(x(0.06), height(x(0.06)))], 0x8f9493, 1., 3.2);
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[
                P(x(0.3), head),
                P(x(0.3), f + 3.6),
                P(x(0.62), f + 3.68),
                P(x(1.08), f + 4.02),
                P(x(1.33), f + 4.52),
                P(x(1.36), f + 5.1),
                P(x(1.2), f + 5.7),
                P(x(0.95), top),
            ],
            PALE,
            1.,
            3.2,
        );
        for j in (0..4).map(f64::from) {
            b.sweep(
                Mat::BASE,
                a,
                z,
                &[P(x(0.31), head + 0.08 + j * 0.15), P(x(0.345), head + 0.115 + j * 0.15), P(x(0.31), head + 0.15 + j * 0.15)],
                0xa9adad,
                1.,
                3.2,
            );
        }
        let bays = js::round((z - a) / 6.3);
        let step = (z - a) / bays;
        for i in js::range(0., bays) {
            let d = a + (i + 0.5) * step;
            let q = wall - k * 0.75;
            b.pole(Mat::STEEL, d, wall - k * 0.44, f + 0.52, 0.025, 1.04, 0xc5cacc);
            // Lighting arms bolted to the columns.
            b.box_(Mat::PAINT, d, wall - k * 1.5, f + 3.62, 2.1, 0.07, 0.09, PALE);
            for o in [-1., 1.] {
                b.box_(Mat::LAMP, d + o * 0.12, wall - k * 1.9, f + 3.56, 1.15, 0.05, 0.07, 0xf4f6f2);
            }
            if js::abs(d - st.d) < 8.5 {
                continue;
            }
            // Seats and signs stop short of the wall at the end.
            let short = z - d - step / 2. <= 2.2 && ends_arex::walled(&st.stop.code);
            if i % 3. == 0. && !short {
                // Four stone cubes with timber tops in a row (photo 46909).
                stools(b, d + step / 2., q, f, 4., 0x876549);
            }
            if i % 4. == 1. {
                cross_board(b, labels.platform, d + 1.2, m, f + 2.8, 2.3, 0.46, height(m) - 0.25);
            }
            if i % 4. == 3. {
                cross_board(b, if i % 8. == 3. { labels.led } else { labels.exit }, d + 1.2, m, f + 2.8, 2.1, 0.46, height(m) - 0.25);
            }
            super::ka_airport::unseo_bay(b, i, d, edge, wall, k, f);
            // The rounded station sign stands off the glazing.
            if i % 4. == 2. && !short {
                b.box_(Mat::BASE, d + step / 2., wall - k * 0.36, f + 1.72, 0.07, 0.6, 2.7, 0x3d4852);
                b.face(labels.name_for(k * st.side > 0.), d + step / 2., wall - k * 0.405, f + 1.72, 2.5, 0.5, -k * HALF, WHITE, 0.);
            }
        }
    }
}
