//! src/scene/stations/sangbong.ts
use crate::course::{Course, Platform};
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::concourse::station_hall;
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;
use crate::scene::platform_access::{UNDERPASS_DROP, Well, underpass_steps_facing};
use crate::scene::signs::SignKey;
use crate::scene::turnout::platform_end;

const DANGSAN_SKYLIGHT: Mat = mat("dangsan-skylight");

// Sangbong, platforms 4 and 5 of the Gyeongchun Line: one wide island between
// the two tracks. Stairs and escalators lead down to the concourse
// (docs/seoul-station-survey.md). Lengths and places along the platform are
// estimates.
pub fn sangbong(line: &str, code: &str) -> bool {
    line.starts_with("Kf") && code == "K120"
}
// Platforms 1 and 2 of the Gyeongui–Jungang Line. Platform 2 is an island with
// the refuge track (No. 3) at its back, 12.2 m from the main line. Platform 1
// is a side platform. Widths are estimates from the mapped track centres.
pub fn sangbong_jungang(line: &str, code: &str) -> bool {
    line == "Kc" && code == "K120"
}
pub fn sangbong_aprons(c: &Course, st: &Platform, gap: f64) -> Vec<Apron> {
    let e = st.edge;
    let (island, single) = (12.2 - e, e + 5.8);
    if c.dir > 0. {
        vec![Apron { left: -island, right: -e, fence: 0. }, Apron { left: gap + e, right: gap + single, fence: 1. }]
    } else {
        vec![Apron { left: -single, right: -e, fence: -1. }, Apron { left: gap + e, right: gap + island, fence: 0. }]
    }
}
/// Upright bars with a ribbed metal sheet leaning over the platform.
pub fn sangbong_fence(b: &Batch, a: f64, z: f64, x: f64, s: f64, f: f64) {
    b.sweep(Mat::CEMENT, a, z, &[P3(x, -1.3, 0.5), P(x, f + 0.12), P(x - s * 0.16, f + 0.12), P(x - s * 0.16, f)], 0x9b9c98, 2., 3.2);
    let (low, high, lean) = (f + 1.3, f + 2.2, 0.5);
    for h in [f + 0.2, low] {
        b.sweep(Mat::STEEL, a, z, &[P(x, h), P(x, h + 0.05), P(x - s * 0.05, h + 0.05)], 0x9aa0a3, 1., 3.2);
    }
    let sheet = [P(x, low + 0.05), P(x - s * lean, high)];
    b.sweep(Mat::PAINT, a, z, &sheet, 0xc3c8c8, 2., 3.2);
    b.sweep(Mat::PAINT, a, z, &[sheet[1], sheet[0]], 0xe6e9e8, 2., 3.2);
    let trim = [P(x - s * lean, high - 0.05), P(x - s * lean, high + 0.03), P(x - s * (lean - 0.05), high + 0.03)];
    b.sweep(Mat::STEEL, a, z, &trim, 0xb9bdbd, 1., 3.2);
    for d in js::upto(a, z, 2.4) {
        b.box_(Mat::STEEL, d, x, f + 0.68, 0.08, 1.3, 0.07, 0x8f9699);
    }
    for d in js::upto(a + 0.16, z, 0.16) {
        let p = |o: f64, y: f64| b.coord(d + o, x, y);
        b.quad(Mat::STEEL, p(-0.014, f + 0.22), p(0.014, f + 0.22), p(0.014, low), p(-0.014, low), 0xb4b9bb, 1.);
    }
    for d in js::upto(a + 0.3, z, 0.3) {
        let p = |o: f64, t: f64| b.coord(d + o, x - s * (lean * t + 0.012), low + 0.05 + (high - low - 0.05) * t);
        b.quad(Mat::STEEL, p(-0.018, 0.), p(0.018, 0.), p(0.018, 1.), p(-0.018, 1.), 0xb7bdbd, 1.);
    }
}
/// A way down from the island. `dir` points down the flight.
pub struct Descent {
    pub opening: Well,
    pub dir: f64,
    /// Two escalators beside a narrow flight.
    moving: bool,
}
pub fn sangbong_wells(c: &Course, st: &Platform) -> [Descent; 2] {
    let east = c.dir;
    [
        Descent { opening: Well::new(st.d - 27. * east, 1.75), dir: east, moving: false },
        Descent { opening: Well::new(st.d + 27. * east, 2.3), dir: -east, moving: true },
    ]
}
pub fn sangbong_island(b: &Batch, st: &Platform, x: f64, f: f64, roof: f64, exit: SignKey) {
    let c = &b.course;
    let side = c.layout_sign(st.d) * c.dir;
    for Descent { opening: Well { d, half, .. }, dir, moving } in sangbong_wells(c, st) {
        // The fixed flight is on the platform 4 side of the two escalators.
        let flight = if moving { 1. } else { half };
        let at = if moving { x + side * (half - flight) } else { x };
        underpass_steps_facing(b, d, at, f, dir, flight);
        if moving {
            let mid = x - side * flight;
            let wide = half - flight;
            b.box_(Mat::RUBBER, d, mid, f - 6.17, 2. * wide, 0.039, 14.02, 0x202423);
            b.box_(Mat::CEMENT, d, x - side * half, f - 3., 0.052, 6., 14., 0xa9adab);
            b.box_(Mat::STEEL, d - dir * 6.62, mid, f - 0.05, 2. * wide - 0.06, 0.1, 0.88, 0x8d9294);
            for k in [-0.5, 0.5] {
                let q = mid + k * wide;
                let n = 30.;
                for i in js::range(0., n) {
                    let t = (i + 0.5) / n;
                    b.box_(Mat::STEEL, d + dir * (-6.2 + 12.4 * t), q, f - 0.12 - UNDERPASS_DROP * t, 0.62, 0.24, 0.415, 0x474b4e);
                }
                for o in [-1., 1.] {
                    let u = q + o * 0.42;
                    let p = |t: f64, h: f64| b.coord(d + dir * (-6.2 + 12.4 * t), u, f + h - UNDERPASS_DROP * t);
                    let pane = |t: f64, v: f64, h: f64, k: f64, material: Mat, color: u32| {
                        for [m, n] in [[t, v], [v, t]] {
                            b.quad(material, p(m, h), p(n, h), p(n, k), p(m, k), color, 1.);
                        }
                    };
                    pane(0., 1., -0.12, 0.3, Mat::STEEL, 0xbfc3c4);
                    pane(0., 1., 0.3, 0.88, Mat::GLASS, 0xb9c8c9);
                    b.rod(Mat::RUBBER, p(0., 0.92), p(1., 0.92), 0.045, 0x1b1d1f, 0.);
                    // Level head of the balustrade over the comb plate.
                    let head = d - dir * 6.7;
                    b.box_(Mat::STEEL, head, u, f + 0.15, 0.05, 0.3, 1., 0xbfc3c4);
                    b.box_(Mat::GLASS, head, u, f + 0.59, 0.03, 0.58, 1., 0xb9c8c9);
                    b.box_(Mat::RUBBER, head, u, f + 0.92, 0.07, 0.07, 1.06, 0x1b1d1f);
                    b.box_(Mat::RUBBER, d - dir * 7.22, u, f + 0.52, 0.07, 0.74, 0.07, 0x1b1d1f);
                }
            }
        }
        let hall = !moving && station_hall(c, st).is_some_and(|h| h.doors);
        landing(b, d + dir * 7., dir, x, half, f, hall);
        // White frames on a black stone curb: a mint panel below, clear glass above.
        for s in [-1., 1.] {
            let q = x + s * (half + 0.12);
            b.box_(Mat::GRANITE, d, q, f + 0.15, 0.24, 0.3, 14.5, 0x2a2b2d);
            b.sweep(DANGSAN_SKYLIGHT, d - 7.1, d + 7.1, &[P(q, f + 0.36), P(q, f + 1.12)], 0xa9d8d3, 1., 3.2);
            b.sweep(Mat::GLASS, d - 7.1, d + 7.1, &[P(q, f + 1.2), P(q, f + 2.24)], 0xcfdadb, 1., 3.2);
            for h in [0.33, 1.16, 2.28] {
                b.sweep(
                    Mat::PAINT,
                    d - 7.1,
                    d + 7.1,
                    &[P(q - 0.03, f + h - 0.03), P(q - 0.03, f + h + 0.03), P(q + 0.03, f + h + 0.03), P(q + 0.03, f + h - 0.03)],
                    0xe4e5e2,
                    1.,
                    3.2,
                );
            }
            for i in js::range_to(0., 10.) {
                b.box_(Mat::PAINT, d - 7.1 + 1.42 * i, q, f + 1.29, 0.07, 1.98, 0.07, 0xe4e5e2);
            }
            for h in [0.72, 0.98] {
                b.rod(
                    Mat::STEEL,
                    b.coord(d - dir * 6.9, q - s * 0.2, f + h),
                    b.coord(d + dir * 6.6, q - s * 0.2, f + h - UNDERPASS_DROP * 0.98),
                    0.026,
                    0xd3d6d6,
                    0.,
                );
            }
            // Hazard stripes on the posts at the mouth.
            for i in js::range(0., 8.) {
                b.box_(
                    Mat::PAINT,
                    d - dir * 7.1,
                    q,
                    f + 0.36 + 0.15 * i,
                    0.085,
                    0.075,
                    0.085,
                    if i % 2. != 0. { 0x26272a } else { 0xe7b52d },
                );
            }
        }
        let foot = d + dir * 7.2;
        b.box_(Mat::GRANITE, foot, x, f + 0.15, 2. * half + 0.48, 0.3, 0.24, 0x2a2b2d);
        b.box_(DANGSAN_SKYLIGHT, foot, x, f + 0.74, 2. * half + 0.24, 0.76, 0.03, 0xa9d8d3);
        b.box_(Mat::GLASS, foot, x, f + 1.72, 2. * half + 0.24, 1.04, 0.03, 0xcfdadb);
        for h in [1.16, 2.28] {
            b.box_(Mat::PAINT, foot, x, f + h, 2. * half + 0.24, 0.06, 0.06, 0xe4e5e2);
        }
        b.box_(Mat::BUMPS, d - dir * 7.45, x, f + 0.013, 2. * half, 0.025, 0.4, WHITE);
        let mouth = d - dir * 7.3;
        b.box_(Mat::RUBBER, mouth, x, f + 2.62, 3.1, 0.52, 0.17, 0x1d4f9f);
        for o in [-1., 1.] {
            b.face(exit, mouth + o * 0.09, x, f + 2.62, 2.28, 0.5, if o > 0. { PI } else { 0. }, WHITE, 0.);
        }
        for o in [-1., 1.] {
            b.box_(Mat::STEEL, mouth, x + o * 1.2, (roof + f + 2.88) / 2., 0.05, roof - f - 2.88, 0.05, 0x777f89);
        }
    }
    shop(b, st.d + 9. * c.dir, x, f, side);
    screen(b, platform_end(c, st, -1.), platform_end(c, st, 1.), if c.dir > 0. { -1. } else { 1. }, 2. * x);
    kiosk(b, st.d - 7. * c.dir, x, f, false);
}
/// Floor at the foot of a flight: up to the doors of the hall, or a short tiled
/// passage without one.
fn landing(b: &Batch, at: f64, dir: f64, x: f64, half: f64, f: f64, hall: bool) {
    let y = f - UNDERPASS_DROP;
    let head = y + 2.5;
    let run = if hall { 0.24 } else { 2.6 };
    let mid = at + dir * run / 2.;
    let w = 2. * half;
    b.box_(Mat::GRANITE, mid, x, y - 0.066, w, 0.132, run, 0xb7b7b2);
    b.box_(Mat::CEMENT, at + dir * 0.05, x, (f - 0.15 + head) / 2., w, f - 0.15 - head, 0.1, 0xa9adab);
    if hall {
        return;
    }
    b.box_(Mat::BASE, mid, x, head + 0.06, w, 0.12, run, 0xd8d8d2);
    b.box_(Mat::LAMP, mid, x, head - 0.02, 0.16, 0.04, 1.8, 0xf6f3e8);
    b.box_(Mat::BASE, at + dir * run, x, (y + head) / 2., w, head - y, 0.1, 0xd5d3ca);
    for s in [-1., 1.] {
        b.box_(Mat::BASE, mid, x + s * half, (y + head) / 2., 0.06, head - y, run, 0xd5d3ca);
    }
}

// Acoustic screen behind the platform 5 track, green over blue.
fn screen(b: &Batch, a: f64, z: f64, s: f64, gap: f64) {
    let x = if s < 0. { -3.16 } else { gap + 3.16 };
    b.sweep(Mat::CEMENT, a, z, &[P(x - 0.16, -1.36), P(x - 0.16, 0.3), P(x + 0.16, 0.3), P(x + 0.16, -1.36)], 0xa9a59b, 2., 3.2);
    for (u, v, color) in [(0.3, 1.9, 0x5fa9cf), (1.9, 3.25, 0x7dbb55)] {
        let n = js::round((v - u) / 0.45);
        let mut line = Vec::with_capacity(3 * n as usize);
        for i in js::range(0., n) {
            line.extend([
                P3(x - s * 0.03, u + (v - u) * i / n, 0.5),
                P3(x - s * 0.06, u + (v - u) * i / n + 0.03, 1.),
                P3(x - s * 0.06, u + (v - u) * (i + 1.) / n, 0.86),
            ]);
        }
        if s >= 0. {
            line.reverse();
        }
        b.sweep(Mat::PAINT, a, z, &line, color, 2., 3.2);
        b.sweep(Mat::PAINT, a, z, &[P(x + s * 0.04, u), P(x + s * 0.04, v)], color, 2., 3.2);
    }
    b.sweep(Mat::PAINT, a, z, &[P(x - 0.08, 3.2), P(x - 0.08, 3.32), P(x + 0.08, 3.32), P(x + 0.08, 3.2)], 0x4f8f5c, 2., 3.2);
    let n = js::round((z - a) / 2.5);
    for i in js::range_to(0., n) {
        b.box_(Mat::STEEL, a + (z - a) * i / n, x, 1.8, 0.14, 3., 0.12, 0x74867a);
    }
}
// Convenience store: glazed on both sides under an orange fascia, no brand.
fn shop(b: &Batch, d: f64, x: f64, f: f64, side: f64) {
    let w = 2.7;
    let l = 8.4;
    b.box_(Mat::BASE, d, x, f + 2.62, w + 0.12, 0.58, l + 0.12, 0xdb5b27);
    b.box_(Mat::BASE, d, x, f + 2.95, w, 0.08, l, 0x565a5c);
    b.box_(Mat::BASE, d + l / 2., x, f + 1.17, w, 2.34, 0.1, 0x36393c);
    b.box_(Mat::BASE, d - l / 2., x, f + 1.17, w, 2.34, 0.1, 0x36393c);
    for s in [-1., 1.] {
        let q = x + s * w / 2.;
        b.box_(Mat::GLASS, d, q, f + 1.3, 0.03, 2.08, l - 0.1, 0x93a4a8);
        b.box_(Mat::BASE, d, q, f + 0.13, 0.08, 0.26, l, 0x4a4e50);
        b.box_(Mat::PAINT, d, q + s * 0.02, f + 1.02, 0.03, 0.2, l - 0.1, 0xe0662c);
        for i in js::range_to(0., 6.) {
            b.box_(Mat::STEEL, d + (i / 6. - 0.5) * l, q, f + 1.17, 0.07, 2.34, 0.07, 0xa9adae);
        }
    }
    // Shelves behind the panes.
    for i in js::range(0., 5.) {
        for h in [0.5, 0.95, 1.4, 1.8] {
            b.box_(
                Mat::BASE,
                d - 3.2 + 1.6 * i,
                x,
                f + h,
                1.5,
                0.22,
                1.25,
                [0x9c4a3f, 0x4a7f9c, 0xb98f3e, 0x6d8f55, 0xc3bdb0][((i + js::round(h * 3.)) % 5.) as usize],
            );
        }
    }
    b.box_(Mat::LAMP, d, x, f + 2.3, 0.3, 0.03, l - 1., 0xf1f2ea);
    b.box_(Mat::LIGHT, d + l / 2. + 0.06, x - side * 0.5, f + 1.4, 1., 0.9, 0.03, 0xdfe6e4);
}
/// Machines under one red hood, or in the charcoal frame with amber ends.
pub fn kiosk(b: &Batch, d: f64, x: f64, f: f64, amber: bool) {
    let w = 1.7;
    let l = 4.6;
    b.sweep(
        Mat::PAINT,
        d - l / 2.,
        d + l / 2.,
        &[
            P(x - w / 2., f),
            P(x - w / 2., f + 1.95),
            P(x - w / 2. + 0.2, f + 2.2),
            P(x + w / 2. - 0.2, f + 2.2),
            P(x + w / 2., f + 1.95),
            P(x + w / 2., f),
        ],
        if amber { 0x4b4d50 } else { 0xb3262a },
        1.,
        3.2,
    );
    for s in [-1., 1.] {
        b.box_(Mat::PAINT, d + s * l / 2., x, f + 1.02, w - 0.02, 2.04, 0.04, if amber { 0x4b4d50 } else { 0xa92327 });
        if amber {
            b.box_(Mat::PAINT, d + s * (l / 2. + 0.022), x, f + 1.02, 0.62, 2.02, 0.02, 0xe39a2b);
        }
        for i in js::range(0., 3.) {
            let q = x + s * (w / 2. + 0.02);
            let u = d - 1.4 + 1.4 * i;
            b.box_(Mat::BASE, u, q, f + 1.02, 0.04, 1.72, 1.16, [0xd9d8d2, 0x2c3034, 0xd9d5bf][i as usize]);
            b.box_(Mat::LIGHT, u - 0.1, q + s * 0.02, f + 1.32, 0.02, 0.86, 0.8, 0xdfe6e4);
            for j in js::range(0., 3.) {
                b.box_(
                    Mat::BASE,
                    u - 0.1,
                    q + s * 0.034,
                    f + 1.06 + 0.26 * j,
                    0.012,
                    0.13,
                    0.7,
                    [0x9c4a3f, 0x4a7f9c, 0xb98f3e][j as usize],
                );
            }
            b.box_(Mat::RUBBER, u - 0.1, q + s * 0.025, f + 0.46, 0.02, 0.2, 0.7, 0x22262a);
        }
    }
}
