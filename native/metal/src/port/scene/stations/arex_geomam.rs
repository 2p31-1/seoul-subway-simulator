//! src/scene/stations/arex-geomam.ts
use super::arex_parts::{LINING_LIGHT, Shed, Skin, barrel, barrel_height, cross_board, half_yard, name_board, post, rib, shell, skylight, stools};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;

// Geomam (A07). One barrel covers both islands and all four tracks. Its sides
// turn down past the outer tracks. Tree columns carry the ribs and a service
// beam with two strips of light. Dimensions are estimated from the photos.
const BASE: f64 = 0.15;
const RISE: f64 = 9.35;
const POWER: f64 = 2.8;
const PALE: u32 = 0xdfe0dc;
pub fn geomam_height(s: &Shed, x: f64) -> f64 {
    barrel_height(x - s.gap / 2., half_yard(s) + 3.2, BASE, RISE, POWER)
}
pub fn geomam_roof(s: &Shed) {
    let &Shed { b, st, labels, a, z, f, gap, .. } = s;
    let c = gap / 2.;
    let r = half_yard(s) + 3.2;
    let points = barrel(c, r, BASE, RISE, POWER, 22.);
    let mid = [c, 1.5];
    let height = |x: f64| geomam_height(s, x);
    shell(
        b,
        [a, z],
        &points,
        |i| {
            let x = (points[i as usize][0] + points[(i + 1.) as usize][0]) / 2.;
            let y = (points[i as usize][1] + points[(i + 1.) as usize][1]) / 2.;
            if js::abs(x - c) < 2.5 {
                return None;
            }
            if y > 1.7 && y < 4.9 {
                return Some(Skin::Glass(0xc7d9dc));
            }
            Some(Skin::Solid { outer: 0xc3c7c9, inner: if y < 2. { 0xb5ada2 } else { 0xb3b4b0 } })
        },
        mid,
        LINING_LIGHT,
    );
    for i in js::range(1., points.len() as f64) {
        if js::abs((points[i as usize][0] + points[(i - 1.) as usize][0]) / 2. - c) < 2.5 {
            skylight(b, a, z, points[(i - 1.) as usize], points[i as usize], js::round((z - a) / 3.4));
        }
    }
    // Longitudinal rails across the side glazing, and purlins above it.
    for i in js::range(1., points.len() as f64 - 1.) {
        let [x, y] = points[i as usize];
        let q = x + js::sign(c - x) * 0.09;
        b.sweep(
            Mat::PAINT,
            a,
            z,
            &[P(q - 0.035, y - 0.05), P(q - 0.035, y - 0.13), P(q + 0.035, y - 0.13), P(q + 0.035, y - 0.05)],
            PALE,
            1.,
            3.2,
        );
    }
    for k in [-1., 1.] {
        let x = c + k * (r - 0.06);
        b.sweep(
            Mat::CEMENT,
            a,
            z,
            &[P(x + k * 0.3, -1.3), P(x + k * 0.3, 0.5), P(x - k * 0.1, 0.5), P(x - k * 0.1, -1.3)],
            0xb2b1aa,
            2.,
            3.2,
        );
    }
    let n = js::round((z - a) / 3.4);
    let pitch = (z - a) / n;
    for i in js::range_to(0., n) {
        let d = a + i * pitch;
        rib(b, d, &points, mid, 0.16, 0.085, PALE);
        if i % 2. != 0. {
            continue;
        }
        rib(b, d, &points[6..=16], mid, 0.62, 0.05, PALE);
        for j in (6..16).map(f64::from) {
            let at = |p: [f64; 2], drop: f64| {
                let l = js::hypot(&[mid[0] - p[0], mid[1] - p[1]]);
                b.coord(d, p[0] + (mid[0] - p[0]) * drop / l, p[1] + (mid[1] - p[1]) * drop / l)
            };
            b.rod(
                Mat::PAINT,
                at(points[j as usize], if j % 2. != 0. { 0.62 } else { 0.16 }),
                at(points[(j + 1.) as usize], if j % 2. != 0. { 0.16 } else { 0.62 }),
                0.034,
                PALE,
                0.068,
            );
        }
    }
    for end in [a, z] {
        rib(b, end, &points, mid, 0.05, 0.2, 0xc9cccd);
    }
    for &Apron { left, right, .. } in s.aprons {
        let m = (left + right) / 2.;
        let tray = f + 3.72;
        b.sweep(
            Mat::BASE,
            a,
            z,
            &[P(m - 0.3, tray + 0.3), P(m - 0.24, tray), P(m + 0.24, tray), P(m + 0.3, tray + 0.3), P(m - 0.3, tray + 0.3)],
            0xe6e6e2,
            1.,
            3.2,
        );
        for k in [-1., 1.] {
            b.sweep(Mat::LAMP, a, z, &[P(m + k * 0.42 - 0.05, tray + 0.02), P(m + k * 0.42 + 0.05, tray + 0.02)], 0xf2f5f3, 1., 3.2);
        }
        let bays = js::round((z - a) / 8.6);
        let step = (z - a) / bays;
        for i in js::range(0., bays) {
            let d = a + (i + 0.5) * step;
            let stair = js::abs(d - st.d) < 8.6;
            for &k in if stair && WEB_LOOK { &[-1.42, 1.42][..] } else { &[0.] } {
                post(b, d, m + k, f, tray + 0.05, 0.2, 0xe4e4e0, 0x8d9091, 0.1);
            }
            if stair && WEB_LOOK {
                b.box_(Mat::PAINT, d, m, tray + 0.12, 3.3, 0.22, 0.24, PALE);
            }
            // Branches spread from the head of the column to the ribs.
            for k in [-1., 1.] {
                let top = height(m + k * 3.5) - 0.2;
                let arc =
                    [0., 0.3, 0.6, 0.85, 1.].map(|t| b.coord(d, m + k * 3.5 * t * t, tray + 0.2 + (top - tray - 0.2) * js::sin(t * HALF)));
                for pair in arc.windows(2) {
                    b.rod(Mat::PAINT, pair[0], pair[1], 0.085, PALE, 0.);
                }
            }
            if stair {
                continue;
            }
            for o in [-1., 1.] {
                if WEB_LOOK {
                    b.face(labels.pole, d, m + o * 0.21, f + 1.62, 0.34, 0.46, o * HALF, WHITE, 0.);
                } else {
                    super::ka_survey::bent_plate(b, "A07", [d, m], 0.2, f + 1.8, 1.32, o * HALF);
                }
            }
            if i % 3. == 0. {
                // On the far side of the column where the stairs open.
                let stairs = !WEB_LOOK && js::abs(d + step / 2. - st.d) < 8.6;
                stools(b, d + if stairs { -step / 2. } else { step / 2. }, m, f, 5., 0x855c45);
            }
            if i % 3. == 1. {
                name_board(b, labels, st, d + step / 2., m, f + 2.85, tray);
            }
            if i % 3. == 2. {
                for o in [-1., 1.] {
                    cross_board(
                        b,
                        if o == st.side { labels.platform } else { labels.led },
                        d + 1.5,
                        m + o * 1.9,
                        f + 2.85,
                        2.1,
                        0.42,
                        height(m + o * 1.9) - 0.3,
                    );
                }
            }
        }
    }
}
