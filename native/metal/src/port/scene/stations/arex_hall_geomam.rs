//! src/scene/stations/arex-hall-geomam.ts
use super::arex_hall_parts::{bar, front, ground, mass, panel, pillar, sheet, title};
use super::arex_parts::{Point, Shed, across, along, barrel, half_yard};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;

// Geomam headhouse. Two raised ribbed shells sit on the barrel roof either
// side of a green glass gap with zigzag braces. A wave of standing-seam metal
// covers the entrance on the plaza to the south. Drawn from three front
// photographs. The depth of the entrance hall is an estimate.
const SILVER: u32 = 0xb8bdc2;
const SEAM: u32 = 0x969ea4;
const GLASS: u32 = 0x31564f;
pub fn geomam_hall(s: &Shed) {
    let &Shed { gap, .. } = s;
    let c = gap / 2.;
    // Out to the walls of the barrel roof, which spans all four tracks.
    let r = half_yard(s) + 3.2;
    let lift = 1.5;
    let points = barrel(c, r + 0.55, 0.15, 9.35 + lift, 2.8, 26.);
    let deck = 2.6;
    let low = |y: f64| js::max(0., 1. - (y - deck) / (9.5 + lift - deck));
    let upper: Vec<Point> = points.iter().copied().filter(|p| p[1] > deck).collect();
    let outer = |y: f64| 12.5 + 15.5 * js::pow(low(y), 1.15);
    let inner = |y: f64| 4.3 + 3.4 * low(y);
    for k in [-1., 1.] {
        for pair in upper.windows(2) {
            let ([q, y], [u, h]) = (pair[0], pair[1]);
            let at = |t: f64, v: f64, w: f64| [k * t, v, w];
            panel(s, Mat::BASE, at(inner(y), q, y), at(outer(y), q, y), at(outer(h), u, h), at(inner(h), u, h), SILVER);
            // Closed edges down to the main roof.
            let drop = |[q, y]: [f64; 2]| [q + (c - q) * 0.05, y - lift * (0.25 + 0.75 * (1. - low(y))) - 0.3];
            let [qq, yy] = drop([q, y]);
            let [uu, hh] = drop([u, h]);
            for edge in [&inner as &dyn Fn(f64) -> f64, &outer] {
                panel(s, Mat::BASE, at(edge(y), q, y), at(edge(h), u, h), at(edge(h), uu, hh), at(edge(y), qq, yy), 0xd2d6d8);
            }
            for j in (0..=16).map(f64::from) {
                let t = 5. + j * 1.45;
                if t > outer(js::max(y, h)) || t < inner(js::min(y, h)) {
                    continue;
                }
                bar(s, at(t, q, y + 0.03), at(t, u, h + 0.03), 0.035, SEAM);
            }
            if k < 0. {
                continue;
            }
            panel(
                s,
                Mat::BASE,
                [-inner(y), q, y - 0.45],
                [inner(y), q, y - 0.45],
                [inner(h), u, h - 0.45],
                [-inner(h), u, h - 0.45],
                GLASS,
            );
        }
    }
    // White zigzag braces across the glass on both flanks.
    let south = upper.iter().take(8);
    let north = upper.iter().rev().take(8);
    for flank in [south.collect::<Vec<_>>(), north.collect()] {
        for pair in flank.windows(3).step_by(2) {
            let (a, b) = (pair[0], pair[2]);
            for k in [-1., 1.] {
                bar(s, [k * inner(b[1]), b[0], b[1] - 0.2], [0., a[0], a[1] - 0.2], 0.15, 0xe6e8e8);
                bar(s, [k * inner(b[1]), b[0], b[1] - 0.2], [0., b[0], b[1] - 0.2], 0.07, 0xe6e8e8);
            }
        }
    }
    // Wave canopy and the hall below it, on the south side.
    let wall = c - r - 0.35;
    let tip = wall - 13.5;
    let y0 = ground(s, 0., tip);
    let n = 24.;
    let m = 4.;
    let reach = 44.;
    let roof = |i: f64, j: f64| {
        let t = -reach + 2. * reach * i / n;
        let w = j / m;
        let span = js::pow(t / reach, 2.);
        let y = 1.9 - (1.9 - y0 - 4.7) * js::pow(w, 1.7) - (1.6 * span + 0.8 * span * span) * w;
        [t, wall + (tip + 3.4 * span - wall) * w, y]
    };
    sheet(s, Mat::BASE, n, m, roof, SILVER);
    for i in js::range_to(0., n * 2.) {
        for j in js::range(0., m) {
            let p = roof(i / 2., j);
            let q = roof(i / 2., j + 1.);
            bar(s, [p[0], p[1], p[2] + 0.04], [q[0], q[1], q[2] + 0.04], 0.035, SEAM);
        }
    }
    for i in js::range(0., n) {
        let p = roof(i, m);
        let q = roof(i + 1., m);
        panel(s, Mat::BASE, p, q, [q[0], q[1], q[2] - 0.62], [p[0], p[1], p[2] - 0.62], 0xd0d4d6);
        panel(
            s,
            Mat::BASE,
            [p[0], p[1], p[2] - 0.62],
            [q[0], q[1], q[2] - 0.62],
            [q[0], wall, q[2] - 0.3],
            [p[0], wall, p[2] - 0.3],
            0xcfd1cf,
        );
    }
    let face = tip + 5.2;
    front(s, -15., 15., face, y0, y0 + 3.75, 1.4, 0x4f7a74, 0x70787a);
    for k in [-1., 1.] {
        panel(
            s,
            Mat::BASE,
            [k * 15., face, y0 - 0.4],
            [k * 36., face + 1.4, y0 - 0.4],
            [k * 36., face + 1.4, y0 + 3.],
            [k * 15., face, y0 + 3.75],
            0xc9cbc8,
        );
        panel(
            s,
            Mat::BASE,
            [k * 36., face + 1.4, y0 - 0.4],
            [k * 36., wall, y0 - 0.4],
            [k * 36., wall, y0 + 3.4],
            [k * 36., face + 1.4, y0 + 3.],
            0xc9cbc8,
        );
        for t in [5., 15., 25.] {
            pillar(
                s,
                Mat::PAINT,
                k * t,
                tip + 1.7 + 3.4 * js::pow(t / reach, 2.),
                y0 - 0.2,
                y0 + 4. - 1.7 * js::pow(t / reach, 2.),
                0.27,
                0xe0e1df,
            );
        }
    }
    mass(s, Mat::GRANITE, 0., tip + 2.4, y0 - 0.14, 7., 0.3, 60., 0xb1ada5);
    let ends = [along(s, -52.), along(s, 52.)];
    let x = across(s, wall) - 0.02;
    s.b.sweep(Mat::CEMENT, js::min(ends[0], ends[1]), js::max(ends[0], ends[1]), &[P(x, y0 - 0.4), P(x, 1.9)], 0xb4b5b0, 2., 3.2);
    title(s, 0., tip - 0.12, y0 + 5.15, 7.6, -1.);
}
