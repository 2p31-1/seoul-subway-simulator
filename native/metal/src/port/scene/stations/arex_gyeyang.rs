//! src/scene/stations/arex-gyeyang.ts
use super::arex_parts::{LINING_LIGHT, Point, Shed, Skin, cross_board, rib, shell, skylight, stools};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;

// Gyeyang (A06). Broad columns clad in white panels, green-tinted windows
// above a low wall and a shallow arch over the whole station. Skylights
// follow the inner platform edges. Dimensions follow the 2025 photos.
const PALE: u32 = 0xdedfdb;
const RISE: f64 = 3.35;
fn radius(s: &Shed) -> f64 {
    js::max_of(s.aprons.iter().map(|p| p.right)) - s.gap / 2. + 0.3
}
pub fn gyeyang_height(s: &Shed, x: f64) -> f64 {
    s.f + 3.72 + RISE * (1. - js::pow((x - s.gap / 2.) / radius(s), 2.))
}
pub fn gyeyang_roof(s: &Shed) {
    let &Shed { b, st, labels, a, z, f, gap, .. } = s;
    let c = gap / 2.;
    let r = radius(s);
    let spring = f + 3.72;
    let height = |x: f64| gyeyang_height(s, x);
    let n = 16.;
    let points: Vec<Point> = js::range_to(0., n)
        .map(|i| {
            let x = c - r + 2. * r * i / n;
            [x, height(x)]
        })
        .collect();
    let mid = [c, -6.];
    let open = |i: f64| {
        let u = js::abs((points[i as usize][0] + points[(i + 1.) as usize][0]) / 2. - c);
        let edge = st.edge + gap / 2.;
        // One narrow row of skylights along either platform edge (photo 24696).
        js::abs(u - edge - 0.4) < r / n
    };
    shell(b, [a, z], &points, |i| (!open(i)).then_some(Skin::Solid { outer: 0xbfc3c4, inner: 0x9b9e92 }), mid, LINING_LIGHT);
    for i in js::range(0., n) {
        if open(i) {
            skylight(b, a, z, points[i as usize], points[(i + 1.) as usize], js::round((z - a) / 4.3));
        }
    }
    for i in js::range(1., n) {
        let [x, y] = points[i as usize];
        b.sweep(
            Mat::PAINT,
            a,
            z,
            &[P(x - 0.03, y - 0.06), P(x - 0.03, y - 0.15), P(x + 0.03, y - 0.15), P(x + 0.03, y - 0.06)],
            0xc9cac4,
            1.,
            3.2,
        );
    }
    let bays = js::round((z - a) / 4.3);
    let pitch = (z - a) / bays;
    for i in js::range_to(0., bays) {
        let d = a + i * pitch;
        rib(b, d, &points, mid, 0.2, 0.095, PALE);
        if i % 2. != 0. {
            continue;
        }
        // A flatter lower chord crosses the tracks, tied to the arch.
        let lower = |x: f64| spring + 1.15 + (RISE - 1.95) * (1. - js::pow((x - c) / (r * 0.72), 2.));
        let w = r * 0.72;
        let m = 8.;
        for j in js::range(0., m) {
            let x = c - w + 2. * w * j / m;
            let q = c - w + 2. * w * (j + 1.) / m;
            b.rod(
                Mat::PAINT,
                b.coord(d, x, js::min(lower(x), height(x) - 0.2)),
                b.coord(d, q, js::min(lower(q), height(q) - 0.2)),
                0.065,
                PALE,
                0.13,
            );
            if j > 0. {
                b.rod(Mat::PAINT, b.coord(d, x, lower(x)), b.coord(d, x, height(x) - 0.2), 0.035, PALE, 0.07);
            }
        }
    }
    for &Apron { left, right, fence } in s.aprons {
        let k = fence;
        let wall = if k < 0. { left } else { right };
        let m = (left + right) / 2. + k * 0.12;
        let x = wall - k * 0.13;
        let sill = f + 0.98;
        let mid = f + 2.02;
        let head = f + 3.1;
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P(wall + k * 0.05, -1.3), P(wall + k * 0.05, sill), P(x - k * 0.05, sill), P(x - k * 0.05, f)],
            0xd4d5d0,
            1.,
            3.2,
        );
        b.sweep(Mat::GLASS, a, z, &[P(wall, sill), P(wall, head)], 0x9fcfc4, 1., 3.2);
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P(wall + k * 0.05, head), P(wall + k * 0.05, height(wall)), P(x, height(wall)), P(x, head), P(wall + k * 0.05, head)],
            0xd4d5d0,
            1.,
            3.2,
        );
        for y in [sill, mid, head] {
            b.sweep(
                Mat::PAINT,
                a,
                z,
                &[P(wall + k * 0.05, y - 0.035), P(wall + k * 0.05, y + 0.035), P(x, y + 0.035), P(x, y - 0.035)],
                PALE,
                1.,
                3.2,
            );
        }
        for y in [0.82, 1.1] {
            b.sweep(
                Mat::STEEL,
                a,
                z,
                &[P(x - k * 0.1, f + y), P(x - k * 0.1, f + y + 0.045), P(x - k * 0.15, f + y + 0.045), P(x - k * 0.15, f + y)],
                0xb9bfc1,
                1.,
                3.2,
            );
        }
        let panes = js::round((z - a) / 1.44);
        let pane = (z - a) / panes;
        for i in js::range_to(0., panes) {
            b.box_(
                Mat::PAINT,
                a + i * pane,
                wall - k * 0.04,
                (sill + head) / 2.,
                0.13,
                head - sill,
                if i % 3. != 0. { 0.05 } else { 0.12 },
                PALE,
            );
        }
        let count = js::round((z - a) / 9.4);
        let step = (z - a) / count;
        for i in js::range(0., count) {
            let d = a + (i + 0.5) * step;
            // Outer tubular post carrying the arch, clear of the windows.
            let (q, r) = if WEB_LOOK { (x - k * 0.12, 0.1) } else { (x - k * 0.2, 0.16) };
            b.rod(Mat::PAINT, b.coord(d + step / 2., q, f), b.coord(d + step / 2., q, height(x) - 0.15), r, PALE, r * 2.);
            // 4348, 33164, 35965, 41287.
            if !WEB_LOOK {
                super::ka_survey::bent_plate(b, "A06", [d + step / 2., q], r, f + 1.62, 1.04, -k * HALF);
            }
            if js::abs(d - st.d) < 9. {
                continue;
            }
            let top = height(m) - 0.2;
            let radius = 0.56;
            b.pole(Mat::PAINT, d, m, (f + top) / 2., radius, top - f, 0xf0f0ec);
            b.pole(Mat::PAINT, d, m, f + 0.06, radius + 0.008, 0.12, 0x2c2b2c);
            for y in js::upto(f + 0.98, top, 0.98) {
                b.pole(Mat::PAINT, d, m, y, radius + 0.004, 0.014, 0x8c908f);
            }
            for [u, v] in [[1., 0.], [-1., 0.], [0., 1.], [0., -1.]] {
                b.box_(Mat::STEEL, d + v * radius, m + u * radius, (f + top) / 2., 0.014, top - f - 0.2, 0.014, 0x8c908f);
            }
            b.face(Mat::SHADOW, d, m, f + 0.03, 3.4, 3.4, 0., 0xffffff, -HALF);
            b.box_(Mat::BASE, d, m - k * (radius + 0.012), f + 1.66, 0.03, 0.78, 0.6, 0x4a3f57);
            b.face(labels.pole, d, m - k * (radius + 0.03), f + 1.66, 0.56, 0.75, -k * HALF, WHITE, 0.);
            if i % 2. == 0. {
                stools(b, d + step / 2., wall - k * 0.55, f, 6., 0x926044);
            } else {
                super::ka_survey::gyeyang_wall(b, i, d + step / 2., wall, k, f);
            }
            if i % 3. == 1. {
                cross_board(b, labels.platform, d + 2.4, m, f + 2.9, 2.6, 0.52, height(m) - 0.25);
            }
            if i % 3. == 2. {
                cross_board(b, if i % 2. != 0. { labels.led } else { labels.exit }, d + 2.4, m, f + 2.9, 2.2, 0.5, height(m) - 0.25);
            }
            b.box_(Mat::LAMP, d + step / 2., m - k * 0.9, height(m - k * 0.9) - 0.42, 0.36, 0.07, 1.25, 0xf2f6f4);
        }
    }
}
