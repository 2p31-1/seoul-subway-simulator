//! src/scene/dangsan.ts
use super::dangsan_concourse::dangsan_concourse;
use super::geometry::{Batch, HALF, P, PI, WHITE};
use super::open_station::Apron;
use super::platform_access::{STAIR_HALF, underpass_steps_facing};
use super::signs::{SignKey, Signs};
use crate::course::Platform;
use crate::js;
use crate::material::{mat, Mat};

// Dangsan, Line 2. The inner-circle platform photographs show a clear run
// between the PSDs and the perimeter posts. The two platform faces have
// different vending banks, sign layouts and advertising runs. See
// docs/seoul-dangsan-platform.md for photographs and placement estimates.
// The blue folded eaves and paired translucent roof strips are visible in
// https://data.si.re.kr/photo/05t00203db3000 and /photo/05t00204db6000.
// Outer-circle driver's view gPu-4oOsXZc 24:21–24:42 and side view
// 8NF0WlOcXkQ 00:24–00:27 constrain the roof and north end cabinets.
// Dimensions and bay counts are estimates, in metres from the railhead.
const TRIM: u32 = 0x225491;
const FRAME: u32 = 0xb9b8a9;
const SASH: u32 = 0x292828;
const TILE: u32 = 0xabcddb;

pub fn dangsan_station(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, gap: f64) {
    let a = st.d - st.half;
    let z = st.d + st.half;
    let c = gap / 2.;
    let dir = b.course.dir;
    let bays = 2. * js::round(st.half / 6.);
    let pitch = (z - a) / bays;
    dangsan_concourse(b, st, aprons, labels, f, gap);
    for &Apron { left, right, fence: s } in aprons {
        let wall = if s < 0. { left } else { right };
        let mid = (left + right) / 2.;
        let inner = s * dir < 0.;
        let radius = (wall - c).abs();
        let x = |u: f64| wall - s * u;
        let y = |u: f64| 5.5 + 1.86 * u / (radius - 1.85);
        for d in [a, z] {
            b.box_(Mat::CEMENT, d, mid, (f - 1.36) / 2., right - left, f + 1.36, 0.14, 0x858685);
            for idx in 0..4 {
                let i = idx as f64;
                b.box_(Mat::STEEL, d, mid, f + 0.18 + 0.31 * i, right - left, 0.04, 0.04, 0x999a9c);
            }
            for idx in 0..6 {
                let i = idx as f64;
                b.box_(Mat::STEEL, d, left + 0.07 + i * (right - left - 0.14) / 5., f + 0.56, 0.047, 1.13, 0.06, 0x8b9291);
            }
        }
        let north = st.d + dir * (st.half - 1.32);
        for offset in [1.15, 1.96] {
            b.box_(Mat::BASE, north, x(offset), f + 1.17, 0.77, 2.34, 0.78, 0xcccac4);
            b.box_(Mat::PAINT, north - dir * 0.397, x(offset), f + 1.17, 0.722, 2.22, 0.027, 0xe4e2d9);
            b.box_(Mat::STEEL, north - dir * 0.418, x(offset + 0.235), f + 1.18, 0.054, 0.178, 0.022, 0x70716c);
            for idx in 0..5 {
                let k = idx as f64;
                b.box_(Mat::STEEL, north - dir * 0.417, x(offset), f + 0.18 + 0.039 * k, 0.57, 0.018, 0.019, 0x817f7b);
            }
        }
        let portal = st.d - dir * 31.75;
        hall(b, labels, portal, wall, s, f, 5.75, inner);
        extensions(b, st, labels, wall, s, f, inner);
        // The transfer area has additional round supports. Keep the rest
        // of the platform clear between the stairs and the screen doors.
        for k in [-14., -12., -10., -7., -5.] {
            let post = st.d + dir * k * pitch;
            let h = y(2.53) - 0.12;
            b.pole(Mat::STEEL, post, x(2.53), (h + f) / 2., 0.249, h - f, 0xafada5);
            b.pole(Mat::STEEL, post, x(2.53), f + 0.028, 0.265, 0.056, 0x676866);
            b.pole(Mat::STEEL, post, x(2.53), f + 2.694, 0.26, 0.076, 0x7a7b78);
            b.box_(Mat::PAINT, post, x(2.895), f + 2.285, 0.26, 0.25, 0.071, 0xa32430);
            b.box_r(Mat::BASE, post, x(2.895), f + 2.285, 0.051, 0.145, 0.08, 0xf6efe0, 0., 0., 0.47);
            for o in [-1., 1.] {
                b.box_(Mat::BASE, post + o * 0.305, x(2.53), f + 2.704, 0.22, 0.247, 0.135, 0x616460);
                b.box_(Mat::LIGHT, post + o * 0.383, x(2.53), f + 2.704, 0.175, 0.19, 0.03, 0xecebe3);
            }
        }
        let sos = st.d + dir * 12.24;
        b.box_(Mat::STEEL, sos, x(0.289), f + 0.869, 0.294, 1.738, 0.386, 0x95958f);
        b.box_(Mat::PAINT, sos, x(0.447), f + 0.869, 0.033, 1.702, 0.342, 0xb44042);
        b.box_(Mat::STEEL, sos, x(0.469), f + 1.115, 0.028, 0.611, 0.241, 0xb3b3ae);
        b.box_(Mat::PAINT, sos, x(0.488), f + 1.255, 0.018, 0.228, 0.117, 0x343a38);
        b.box_(Mat::BASE, sos, x(0.468), f + 0.304, 0.014, 0.244, 0.092, 0xf7ede5);
        let windows = [[-st.half, -90.35], [-84.65, -58.], [-26., 21.], [63., st.half]];
        let closes_wall = |d: f64, margin: f64| {
            let t = (d - st.d) * dir;
            windows.iter().any(|&[lo, hi]| lo + margin < t && t < hi - margin)
        };
        for [lo, hi] in windows {
            let start = st.d + if dir > 0. { lo } else { -hi };
            let stop = st.d + if dir > 0. { hi } else { -lo };
            // Louvered wall over the horizontal blue-tile dado and black sashes.
            b.sweep(
                Mat::BASE,
                start,
                stop,
                &[P(wall, f + 1.15), P(x(-0.075), f + 1.15), P(x(-0.075), -1.36), P(x(0.13), -1.36), P(x(0.13), f + 1.15)],
                0xb3b5b3,
                1.,
                3.2,
            );
            for h in [-1.01, -0.23, 0.55, 1.33, 2.11] {
                b.sweep(Mat::BASE, start, stop, &[P(x(-0.083), h), P(x(-0.083), h + 0.021)], 0x71736f, 1., 3.2);
            }
            // 33 short edges and ten long edges in the tile material.
            for idx in 0..7 {
                let k = idx as f64;
                let t = k * 0.15;
                let shade = if k == 2. { 0x95b6da } else { TILE };
                b.sweep(Mat::TILE, start, stop, &[P(x(0.14), f + 0.1 + t), P(x(0.14), f + 0.25 + t)], shade, 2.45, 3.2);
            }
            b.sweep(Mat::RUBBER, start, stop, &[P(x(0.15), f), P(x(0.15), f + 0.105)], SASH, 1., 3.2);
            b.sweep(Mat::GLASS, start, stop, &[P(x(0.065), f + 1.15), P(x(0.065), f + 2.77)], 0xc7c1be, 1., 3.2);
            for h in [1.15, 2.77] {
                b.sweep(
                    Mat::BASE,
                    start,
                    stop,
                    &[P(wall, f + h - 0.04), P(x(0.145), f + h - 0.04), P(x(0.145), f + h + 0.04), P(wall, f + h + 0.04)],
                    SASH,
                    1.,
                    3.2,
                );
            }
        }
        b.sweep(Mat::BASE, a, z, &[P(wall, f + 2.81), P(wall, 5.5)], 0x636564, 1., 3.2);
        for idx in 0..12 {
            let j = idx as f64;
            let h = f + 2.82 + j * 0.124;
            b.sweep(Mat::BASE, a, z, &[P(x(0.145), h), P(x(0.145), h + 0.023), P(x(0.012), h + 0.112)], 0xc7c6b9, 1., 3.2);
        }
        // A shallow gable spans the two tracks. The translucent
        // section runs over the walking lane.
        let ridge = radius - 1.85;
        for [u, v] in [[-0.46, 1.84], [1.84, 4.13], [4.13, ridge], [ridge, radius]] {
            let clear = u == 1.84;
            let high = if v == radius { 7.91 } else { y(v) };
            b.sweep(
                if clear { mat("dangsan-skylight") } else { Mat::BASE },
                a,
                z,
                &[P(x(u), y(u)), P(x(v), high)],
                if clear { 0xfffdf9 } else { 0x777879 },
                1.,
                3.2,
            );
            b.sweep(
                Mat::BASE,
                a,
                z,
                &[P(x(u), y(u) - 0.19), P(x(u), y(u) + 0.025), P(x(u + 0.085), y(u) + 0.025), P(x(u + 0.085), y(u) - 0.19)],
                FRAME,
                1.,
                3.2,
            );
            for d in [a, z] {
                b.rod(Mat::PAINT, b.coord(d, x(u), y(u) - 0.16), b.coord(d, x(v), high - 0.16), 0.097, TRIM, 0.35);
            }
        }
        b.sweep(Mat::PAINT, a, z, &[P(x(-0.47), 5.43), P(x(-0.47), 4.57), P(x(-0.31), 4.57)], TRIM, 1., 3.2);
        for u in [0.45, 0.53, 0.61, 0.69, 0.77, 3.94, 4.02, 4.1] {
            let h = y(u) - 0.33;
            b.sweep(Mat::STEEL, a, z, &[P(x(u), h), P(x(u + 0.021), h - 0.042), P(x(u + 0.048), h), P(x(u), h)], 0x69675f, 1., 3.2);
        }
        for idx in 0..=bays as i32 {
            let i = idx as f64;
            let d = a + i * pitch;
            b.box_(Mat::BASE, d, x(0.16), 4.684, 0.369, 1.602, 0.376, 0xb5b3a7);
            if closes_wall(d, -0.1) {
                b.box_(Mat::PAINT, d, x(0.16), (f + 5.49) / 2., 0.36, 5.49 - f, 0.37, 0xb1cbb6);
                b.box_(Mat::RUBBER, d, x(0.16), f + 0.086, 0.38, 0.172, 0.39, SASH);
            }
            b.rod(Mat::BASE, b.coord(d, x(0.2), 4.84), b.coord(d, x(1.33), y(1.33) - 0.16), 0.09, FRAME, 0.16);
            b.rod(Mat::BASE, b.coord(d, wall, 5.35), b.coord(d, x(ridge), 7.21), 0.099, FRAME, 0.21);
            b.rod(Mat::BASE, b.coord(d, x(ridge), 7.21), b.coord(d, c, 7.76), 0.099, FRAME, 0.21);
            b.rod(Mat::STEEL, b.coord(d, x(0.1), 4.99), b.coord(d, x(4.35), y(4.35) - 0.14), 0.041, 0x787868, 0.093);
            for u in [0.63, 4.02] {
                b.box_(Mat::STEEL, d, x(u), y(u) - 0.386, 0.52, 0.047, 0.065, FRAME);
                for k in [-1., 1.] {
                    b.box_(Mat::STEEL, d, x(u + k * 0.23), y(u) - 0.199, 0.027, 0.372, 0.062, FRAME);
                }
            }
            for k in [-1., 1.] {
                b.rod(
                    Mat::RUBBER,
                    b.coord(d + dir * k * 0.056, x(0.63), y(0.63) - 0.326),
                    b.coord(d + dir * k * 0.056, x(1.71), y(1.71) - 0.407),
                    0.017,
                    SASH,
                    0.,
                );
                b.rod(
                    Mat::RUBBER,
                    b.coord(d + dir * k * 0.056, x(1.71), y(1.71) - 0.407),
                    b.coord(d + dir * k * 0.056, x(4.02), y(4.02) - 0.339),
                    0.017,
                    SASH,
                    0.,
                );
            }
            if closes_wall(d, -0.1) {
                b.box_(Mat::BASE, d, x(0.425), f + 2.68, 0.17, 0.36, 0.48, 0x55564e);
                b.box_r(Mat::LIGHT, d, x(0.52), f + 2.68, 0.033, 0.31, 0.42, 0xfff7e0, 0., 0., -s * 0.31);
                b.box_(Mat::PAINT, d, x(0.348), f + 0.322, 0.028, 0.19, 0.215, 0xdaddd3);
                b.box_(Mat::LIGHT, d, x(0.369), f + 0.322, 0.016, 0.146, 0.177, 0x60a687);
                for k in [-1., 1.] {
                    b.box_r(
                        Mat::LIGHT,
                        d - dir * 0.021,
                        x(0.381),
                        f + 0.322 + k * 0.022,
                        0.012,
                        0.017,
                        0.071,
                        0xe7fff5,
                        0.,
                        k * 0.68,
                        0.,
                    );
                }
            }
            if i == bays {
                continue;
            }
            let at = d + pitch / 2.;
            for idx in 1..5 {
                let j = idx as f64;
                let at = d + j * pitch / 5.;
                b.box_(Mat::BASE, at, x(0.072), 4.695, 0.16, 1.59, 0.055, FRAME);
                if !closes_wall(at, 0.05) {
                    continue;
                }
                b.box_(Mat::BASE, at, x(0.076), f + 1.96, 0.105, 1.6, 0.072, SASH);
                if j == 2. && closes_wall(at + pitch / 10., pitch / 10.) {
                    let length = pitch / 5. - 0.087;
                    for h in [1.29, 2.66] {
                        b.box_(Mat::BASE, at + pitch / 10., x(0.13), f + h, 0.058, 0.054, length, SASH);
                    }
                    for o in [-0.5, 0.5] {
                        b.box_(Mat::BASE, at + pitch / 10. + o * length, x(0.13), f + 1.975, 0.058, 1.42, 0.054, SASH);
                    }
                    b.box_(Mat::STEEL, at + pitch / 10., x(0.183), f + 1.32, 0.055, 0.039, 0.19, FRAME);
                }
            }
            for idx in 1..20 {
                let j = idx as f64;
                let at = d + j * pitch / 20.;
                b.rod(Mat::BASE, b.coord(at, x(1.84), y(1.84) - 0.06), b.coord(at, x(4.13), y(4.13) - 0.06), 0.041, 0xd5d6cd, 0.082);
                if j % 2. == 0. {
                    b.rod(Mat::BASE, b.coord(at, x(4.13), y(4.13) - 0.03), b.coord(at, x(ridge), 7.33), 0.022, 0x595956, 0.057);
                }
            }
            if (if dir > 0. { i } else { bays - i }) % 3. == 1. {
                camera(b, d, x(4.14), y(4.14) - 0.11, f);
            }
            let bay = if dir > 0. { i } else { bays - 1. - i };
            if bay % 3. == 2. {
                b.box_(Mat::BASE, d, x(3.82), 5.845, 0.148, 0.369, 0.174, 0xc4c4b9);
                b.pole(Mat::STEEL, d, x(3.82), 6.097, 0.016, 0.198, FRAME);
                for k in [-1., 1.] {
                    b.box_(Mat::RUBBER, d + k * 0.09, x(3.82), 5.848, 0.119, 0.325, 0.015, SASH);
                }
            }
            let t = (at - st.d) * dir;
            if !closes_wall(at, 2.62) || (t + 66.).abs() < 3.3 || (t - 15.6).abs() < 3.3 || inner && (t - 2.95).abs() < 5.5 {
                continue;
            }
            if bay % 3. == 0. && t.abs() < 99. {
                seat(b, labels, at, wall, s, f, s != st.side, inner);
            }
            // The far platform has its own once both directions share the station.
            if bay % 6. == 1. && (s == st.side || labels.both()) {
                board(b, labels.led_at(s == st.side), at, mid, f, s);
            }
            if bay % 6. == 4. {
                guide(b, labels, at, mid, f, s, s != st.side);
            }
        }
    }
}

// 3F plan, Seoul Metro drawing 237. In the upper plan the three
// staircases sit in extensions beyond the long window wall. The last
// two descend towards a common 2F landing.
fn extensions(b: &Batch, st: &Platform, labels: &Signs, wall: f64, s: f64, f: f64, inner: bool) {
    let dir = b.course.dir;
    let x = |u: f64| wall + s * u;
    for [t, step] in [[-47.5, 1.], [32., 1.], [52., -1.]] {
        let d = st.d + dir * t;
        entrance(b, labels, d, x(1.32), s, f, dir * step);
        for k in [-1., 1.] {
            let side = x(1.32 + k * 1.239);
            b.box_(Mat::CEMENT, d, side, (f - 1.36) / 2., 0.162, f + 1.36, 14., 0x9c9e97);
            b.box_(Mat::STEEL, d, side, f + 0.068, 0.162, 0.136, 14., 0x75797a);
            b.box_(Mat::BASE, d, side, f + 2.846, 0.217, 0.122, 14., FRAME);
        }
        let mouth = d - dir * step * 8.18;
        b.box_(Mat::RIBS, mouth, x(-2.083), f + 0.012, 5.73, 0.016, 0.28, 0xffffff);
        b.box_(Mat::BUMPS, mouth, x(-4.86), f + 0.018, 0.41, 0.017, 0.34, 0xffffff);
        b.box_(Mat::STEEL, mouth, x(0.035), f + 2.717, 0.172, 0.215, 2.32, FRAME);
        b.box_(Mat::LIGHT, mouth, x(-0.061), f + 2.68, 0.027, 0.121, 0.298, 0x359760);
    }
    // Cover the 2F landings and continue the outside skin around them.
    for [a, z] in [[-58., -54.5], [-40.5, -37.5], [21., 25.], [39., 45.], [59., 63.]] {
        let d = st.d + dir * (a + z) / 2.;
        let len = z - a;
        b.box_(Mat::CEMENT, d, x(1.32), (f - 1.36) / 2., 2.64, f + 1.36, len, 0xb1b2aa);
        b.box_(Mat::BASE, d, x(1.32), f + 2.846, 2.64, 0.122, len, FRAME);
        b.box_(Mat::TILE, d, x(2.588), f + 0.485, 0.104, 0.97, len, TILE);
        b.box_(Mat::GLASS, d, x(2.588), f + 1.89, 0.048, 1.84, len, 0xa7c3c2);
        b.box_(Mat::STEEL, d, x(2.588), f + 0.961, 0.124, 0.057, len, SASH);
        if a == -58. || a == 21. || a == 59. {
            for idx in 0..5 {
                let j = idx as f64;
                let at = d + (j - 2.) * len / 5.;
                let width = len / 5. - 0.043;
                b.box_(Mat::PAINT, at, x(2.562), f + 1.886, 0.038, 1.784, width, 0x65a790);
                b.box_(Mat::BASE, at, x(2.518), f + 1.279, 0.061, 0.526, width, 0x4a514b);
                b.box_(Mat::PAINT, at, x(2.48), f + 1.278, 0.026, 0.389, width - 0.102, 0x80b38c);
                b.box_(Mat::STEEL, at, x(2.442), f + 1.134, 0.089, 0.036, 0.153, FRAME);
            }
            b.box_(Mat::STEEL, d, x(2.462), f + 1.563, 0.079, 0.051, len, FRAME);
            b.box_(Mat::STEEL, d, x(2.462), f + 0.967, 0.079, 0.037, len, FRAME);
            for k in [-1., 1.] {
                b.box_(Mat::LIGHT, d + k * 0.873, x(1.36), f + 2.749, 1.64, 0.077, 0.184, 0xfff9ef);
            }
        }
        for k in [-1., 0., 1.] {
            b.box_(Mat::STEEL, d + k * (len / 2. - 0.04), x(2.588), f + 1.865, 0.105, 1.81, 0.078, FRAME);
        }
    }
    for t in [-58., -37.5, 21., 63.] {
        b.box_(Mat::TILE, st.d + dir * t, x(1.32), f + 0.485, 2.64, 0.97, 0.08, TILE);
        b.box_(Mat::GLASS, st.d + dir * t, x(1.32), f + 1.89, 2.64, 1.84, 0.044, 0xa7c3c2);
        b.box_(Mat::STEEL, st.d + dir * t, x(1.32), f + 0.961, 2.64, 0.057, 0.116, SASH);
    }
    // Line 2 lift beside the north stairs, separate Line 9 lift in
    // the glazed projection near the south end of the station.
    lift(b, st.d + dir * 50., x(-1.41), f, -dir);
    let d = st.d - dir * 87.5;
    b.box_(Mat::CEMENT, d, x(1.79), f - 0.308, 3.58, 0.616, 5.7, 0x939894);
    b.box_(Mat::BASE, d, x(1.79), f + 3.643, 3.58, 0.168, 5.7, 0x878b8e);
    b.box_(Mat::GLASS, d, x(3.53), f + 1.793, 0.045, 3.58, 5.7, 0x70a495);
    b.box_(Mat::STEEL, d, x(3.53), f + 0.29, 0.091, 0.58, 5.7, 0x72777a);
    b.pipe(Mat::STEEL, d - 2.835, d + 2.835, x(3.36), f + 0.959, 0.036, FRAME);
    for k in [-1., 0., 1.] {
        b.box_(Mat::STEEL, d + k * 1.418, x(3.53), f + 1.79, 0.083, 3.58, 0.087, FRAME);
    }
    for k in [-1., 1.] {
        b.box_(Mat::STEEL, d + k * 2.835, x(1.79), f + 0.29, 3.58, 0.58, 0.065, 0x72777a);
        b.box_(Mat::STEEL, d + k * 2.835, x(1.79), f + 1.79, 0.091, 3.58, 0.104, FRAME);
        b.box_(Mat::GLASS, d + k * 2.835, x(1.79), f + 1.793, 3.58, 3.58, 0.034, 0x70a495);
        b.box_(Mat::STEEL, d + k * 2.835, x(3.53), f + 1.793, 0.105, 3.58, 0.11, FRAME);
    }
    lift(b, d - dir * 1.42, x(2.12), f, -dir);
    if inner {
        let store = st.d + dir * 2.95;
        b.box_(Mat::TILE, store, x(-1.44), f + 1.433, 2.88, 2.866, 5.22, TILE);
        b.box_(Mat::STEEL, store, x(-1.44), f + 2.924, 2.97, 0.119, 5.25, FRAME);
        b.box_(Mat::BASE, store, x(-2.895), f + 1.056, 0.078, 2.112, 0.959, 0x787c78);
        b.box_(Mat::PAINT, store, x(-2.94), f + 1.047, 0.028, 2.044, 0.899, 0xbdbcb6);
        b.box_(Mat::STEEL, store + dir * 0.326, x(-2.985), f + 0.946, 0.09, 0.045, 0.124, FRAME);
        for idx in 0..6 {
            let i = idx as f64;
            b.box_(Mat::STEEL, store, x(-2.959), f + 0.12 + 0.051 * i, 0.018, 0.03, 0.664, 0x797a78);
        }
    }
    vending(b, st.d - dir * 66., x(-0.81), s, f, inner);
    vending(b, st.d + dir * 15.6, x(-0.81), s, f, inner);
}

// Window-mounted green wayfinding rail, timber slats and brushed feet.
fn seat(b: &Batch, labels: &Signs, d: f64, wall: f64, s: f64, f: f64, far: bool, inner: bool) {
    let x = |u: f64| wall - s * u;
    b.box_(Mat::PAINT, d, x(0.26), f + 1.79, 0.071, 0.205, 5.16, 0x1d6f46);
    for h in [1.69, 1.89] {
        b.box_(Mat::STEEL, d, x(0.26), f + h, 0.084, 0.017, 5.19, 0xbcbcb9);
    }
    let side = if inner { s } else { -s };
    let park = if far { labels.far_hangang } else { labels.hangang };
    if let Some(park) = park {
        b.box_(Mat::RUBBER, d + side * 1.386, x(0.19), f + 0.585, 0.086, 1.024, 0.704, 0x202124);
        b.face(park, d + side * 1.386, x(0.24), f + 0.585, 0.66, 0.98, -s * HALF, WHITE, 0.);
    }
    for o in [-1., 1.] {
        b.box_(Mat::STEEL, d + o * 1.84, x(0.245), f + 0.875, 0.086, 1.75, 0.086, 0xb6b7b6);
        for h in [0.24, 1.048] {
            b.box_(Mat::STEEL, d + o * 1.84, x(0.186), f + h, 0.111, 0.052, 0.091, 0xaaa69c);
        }
        b.box_(Mat::STEEL, d + o * 1.84, x(0.245), f + 0.028, 0.175, 0.055, 0.165, 0x999a99);
        b.box_(Mat::STEEL, d + o * 0.73, x(0.53), f + 0.205, 0.423, 0.41, 0.077, 0x93938b);
        b.box_(Mat::STEEL, d + o * 0.73, x(0.293), f + 0.594, 0.068, 0.406, 0.058, 0x90908e);
    }
    // The socket and the bench fixing plate sit just above the skirting.
    b.box_(Mat::PAINT, d - side * 1.33, x(0.164), f + 0.294, 0.046, 0.123, 0.098, 0xe2dfd6);
    for k in [-1., 1.] {
        b.box_(Mat::RUBBER, d - side * 1.33 + k * 0.017, x(0.19), f + 0.294, 0.009, 0.016, 0.013, 0x504f4c);
    }
    b.face(labels.name_for(far), d, x(0.305), f + 1.79, 5.16, 0.61, -s * HALF, WHITE, 0.);
    for idx in 0..4 {
        let j = idx as f64;
        b.box_(Mat::BASE, d, x(0.337 + j * 0.132), f + 0.445, 0.127, 0.085, 1.94, if j % 2. == 0. { 0x936b41 } else { 0x9c744b });
    }
    b.box_(Mat::BASE, d, x(0.794), f + 0.445, 0.034, 0.026, 1.94, 0x926a43);
    for k in [-1., 1.] {
        b.box_r(Mat::BASE, d, x(0.793), f + 0.445 + k * 0.023, 0.023, 0.025, 1.94, 0x85613f, 0., 0., k * 0.59);
        for h in [0.734, 0.815] {
            b.box_(Mat::RUBBER, d + k * 0.732, x(0.374), f + h, 0.01, 0.023, 0.022, SASH);
        }
    }
    b.box_(Mat::BASE, d, x(0.34), f + 0.774, 0.061, 0.179, 1.94, 0x956837);
    b.face(Mat::SHADOW, d, x(0.543), f + 0.024, 1.33, 2.5, 0., 0xffffff, -HALF);
}

fn camera(b: &Batch, d: f64, x: f64, h: f64, f: f64) {
    let y = f + 2.48;
    b.pole(Mat::BASE, d, x, (h + y) / 2., 0.023, h - y, FRAME);
    b.pole(Mat::PAINT, d, x, y, 0.109, 0.157, 0xddd9cc);
    b.pole(Mat::RUBBER, d, x, y - 0.113, 0.071, 0.077, 0x191c22);
    b.box_(Mat::STEEL, d, x, h - 0.086, 0.18, 0.167, 0.25, 0x717474);
}

fn board(b: &Batch, led: SignKey, d: f64, x: f64, f: f64, s: f64) {
    let y = f + 2.69;
    b.box_(Mat::RUBBER, d, x, y, 2.47, 0.722, 0.188, 0x26272d);
    for o in [-1., 1.] {
        b.face(led, d + o * 0.099, x, y, 2.35, 0.626, if o > 0. { PI } else { 0. }, WHITE, 0.);
        let top = 6.2 - s * o * 0.193;
        b.pole(Mat::RUBBER, d, x + o * 0.78, (top + y) / 2., 0.029, top - y, SASH);
    }
}

fn guide(b: &Batch, labels: &Signs, d: f64, x: f64, f: f64, s: f64, far: bool) {
    let y = f + 2.61;
    b.box_(Mat::BASE, d, x, y, 3.64, 0.396, 0.115, 0xd6d6c9);
    for o in [-1., 1.] {
        let face = if o > 0. { PI } else { 0. };
        b.face(
            if far { labels.far_platform.unwrap_or(labels.platform) } else { labels.platform },
            d + o * 0.062,
            x,
            y,
            3.54,
            0.35,
            face,
            WHITE,
            0.,
        );
        let top = 6.2 - s * o * 0.286;
        b.pole(Mat::STEEL, d, x + o * 1.16, (top + y) / 2., 0.014, top - y, FRAME);
    }
}

fn entrance(b: &Batch, labels: &Signs, d: f64, x: f64, s: f64, f: f64, dir: f64) {
    underpass_steps_facing(b, d, x, f, dir, STAIR_HALF);
    b.box_(Mat::BUMPS, d - dir * 7.33, x, f + 0.014, 2.18, 0.025, 0.4, 0xffffff);
    b.box_(Mat::RIBS, d - dir * 7.73, x - s * 0.93, f + 0.015, 1.71, 0.024, 0.3, 0xffffff);
    for o in [-1., 1.] {
        let q = x + o * 1.095;
        b.sweep(
            Mat::TILE,
            d - 7.,
            d + 7.,
            &[P(q - o * 0.065, f), P(q - o * 0.065, f + 0.92), P(q + o * 0.065, f + 0.92), P(q + o * 0.065, f)],
            TILE,
            2.45,
            3.2,
        );
        b.box_(Mat::STEEL, d, q, f + 0.94, 0.154, 0.047, 14.1, 0xb2b4b3);
        b.box_(Mat::GLASS, d, q, f + 1.842, 0.032, 1.75, 13.98, 0xaad2c7);
        b.box_(Mat::STEEL, d, q, f + 2.8, 0.157, 0.195, 14.1, 0xb4b3ac);
        for idx in 0..=7 {
            let i = idx as f64;
            b.box_(Mat::STEEL, d + dir * (-7. + 2. * i), q, f + 1.84, 0.078, 1.79, 0.073, 0x82827d);
        }
        b.pipe(Mat::STEEL, d - 7.12, d + 7.12, q - o * 0.154, f + 0.82, 0.032, 0xbfc0b9);
        for idx in 0..=7 {
            let i = idx as f64;
            b.box_(Mat::STEEL, d + dir * (-7. + 2. * i), q - o * 0.094, f + 0.82, 0.133, 0.036, 0.043, FRAME);
        }
        b.box_(Mat::STEEL, d - dir * 7., q, f + 0.47, 0.141, 0.94, 0.057, FRAME);
        b.box_(Mat::GLASS, d, q + o * 0.029, f + 1.257, 0.012, 0.568, 13.98, 0x3cd49a);
        b.box_(Mat::STEEL, d, q, f + 1.55, 0.079, 0.044, 13.97, 0x595e5c);
        for idx in 0..3 {
            let i = idx as f64;
            let at = d - dir * (6.66 - 0.655 * i);
            b.box_(Mat::PAINT, at, q + o * 0.031, f + 1.254, 0.028, 0.49, 0.623, 0x65a787);
            b.box_(Mat::BASE, at, q + o * 0.047, f + 1.008, 0.055, 0.048, 0.64, SASH);
            b.box_(Mat::STEEL, at, q + o * 0.078, f + 1.041, 0.055, 0.035, 0.132, FRAME);
            b.box_(Mat::BASE, at + dir * 0.321, q + o * 0.039, f + 1.247, 0.049, 0.562, 0.039, SASH);
        }
        b.box_(Mat::PAINT, d - dir * 5.7, q + o * 0.076, f + 0.554, 0.018, 0.32, 0.73, 0xe0e3df);
        for idx in 0..4 {
            let k = idx as f64;
            b.box_(Mat::BASE, d - dir * 5.7, q + o * 0.088, f + 0.473 + k * 0.051, 0.012, 0.013, 0.519, 0x777d83);
        }
    }
    b.box_(Mat::BASE, d, x, f + 2.875, 2.19, 0.07, 14.08, 0xb8b8ae);
    for idx in 0..16 {
        let j = idx as f64;
        b.box_(Mat::BASE, d, x - 0.99 + 0.132 * j, f + 2.827, 0.017, 0.024, 14., 0x767674);
    }
    for step in [-5.95, -1.95, 2.05, 6.05] {
        b.box_(Mat::LAMP, d + dir * step, x, f + 2.776, 1.29, 0.061, 0.101, 0xfff9df);
    }
    b.box_(Mat::TILE, d + dir * 6.99, x, f + 0.47, 2.2, 0.94, 0.112, TILE);
    b.box_(Mat::GLASS, d + dir * 6.99, x, f + 1.846, 2.17, 1.809, 0.041, 0x92b6b2);
    b.box_(Mat::STEEL, d + dir * 6.99, x, f + 2.8, 2.29, 0.19, 0.15, FRAME);
    b.box_(Mat::BASE, d - dir * 7.11, x, f + 2.646, 2.35, 0.567, 0.171, 0xb7b6ad);
    b.face(labels.exit, d - dir * 7.205, x, f + 2.646, 2.27, 0.529, if dir > 0. { 0. } else { PI }, WHITE, 0.);
    // Emergency phone facing the platform.
    let post = x - s * 1.227;
    b.box_(Mat::PAINT, d - dir * 6.15, post, f + 2.196, 0.108, 0.377, 0.372, 0xa13631);
    b.box_r(Mat::BASE, d - dir * 6.15, post - s * 0.061, f + 2.19, 0.059, 0.2, 0.068, 0xf3f2e9, 0., 0.46, 0.);
    b.box_(Mat::STEEL, d - dir * 6.15, post, f + 2.535, 0.049, 0.379, 0.04, 0xadb2b2);
    b.box_(Mat::STEEL, d - dir * 6.15, x - s * 1.16, f + 2.732, 0.17, 0.064, 0.042, 0xaab0ae);
    b.pole(Mat::PAINT, d - dir * 7.48, x - s * 1.42, f + 0.304, 0.116, 0.552, 0xb42f30);
    b.pole(Mat::RUBBER, d - dir * 7.48, x - s * 1.42, f + 0.588, 0.055, 0.088, SASH);
    b.box_(Mat::STEEL, d - dir * 7.48, x - s * 1.42, f + 0.654, 0.237, 0.034, 0.035, FRAME);
}
fn vending(b: &Batch, d: f64, machine: f64, s: f64, f: f64, inner: bool) {
    let dir = b.course.dir;
    super::props::street_sites::at_vending(b, d, machine, s, f, inner);
    if !inner {
        let other = d + dir * 1.1;
        b.box_(Mat::PAINT, other, machine, f + 0.95, 0.799, 1.92, 1.35, 0x226645);
        b.box_(Mat::RUBBER, other, machine - s * 0.407, f + 1.095, 0.024, 1.42, 1.197, 0x253839);
        b.box_(Mat::GLASS, other, machine - s * 0.461, f + 1.095, 0.018, 1.406, 1.186, 0xaad5cd);
        for k in [-1., 1.] {
            b.box_(Mat::LIGHT, other + k * 0.575, machine - s * 0.425, f + 1.1, 0.031, 1.41, 0.025, 0xe6fdff);
        }
        for idx in 0..4 {
            let row = idx as f64;
            let h = f + 0.53 + row * 0.326;
            b.box_(Mat::STEEL, other, machine - s * 0.425, h, 0.052, 0.037, 1.14, FRAME);
            for idx in 0..7 {
                let j = idx as f64;
                b.box_(
                    Mat::PAINT,
                    other + (j - 3.) * 0.148,
                    machine - s * 0.43,
                    h + 0.124,
                    0.044,
                    0.184,
                    0.109,
                    if j % 2. == 0. { 0x9a4c32 } else { 0x5d9378 },
                );
            }
        }
    }
    b.box_(Mat::BASE, d, machine, f + 0.95, 0.8, 1.9, 0.72, 0x8c7962);
    b.box_(Mat::PAINT, d, machine - s * 0.406, f + 0.95, 0.021, 1.84, 0.68, 0xbd822c);
    b.box_(Mat::RUBBER, d, machine - s * 0.422, f + 1.249, 0.016, 0.445, 0.61, SASH);
    b.box_(Mat::STEEL, d, machine - s * 0.433, f + 0.78, 0.032, 0.197, 0.362, 0x434444);
    for idx in 0..6 {
        let i = idx as f64;
        b.box_(Mat::LIGHT, d + dir * (-0.22 + 0.088 * i), machine - s * 0.434, f + 1.286, 0.015, 0.051, 0.046, 0xc0de98);
    }
}

// Static enclosures. The door faces the nearest stair landing.
fn lift(b: &Batch, d: f64, x: f64, f: f64, o: f64) {
    for side in [-1., 1.] {
        b.box_(Mat::GLASS, d, x + side * 1.04, f + 1.42, 0.036, 2.84, 2.37, 0x52b2a3);
        b.box_(Mat::STEEL, d, x + side * 1.04, f + 0.215, 0.092, 0.43, 2.39, 0xbebfbe);
        for k in [-1., 1.] {
            b.box_(Mat::STEEL, d + k * 1.18, x + side * 1.04, f + 1.42, 0.094, 2.84, 0.095, 0xa0a39c);
        }
        b.box_(Mat::BASE, d - o * 1.18, x + side * 0.31, f + 1.09, 0.61, 2.18, 0.1, 0x777c77);
        b.box_(Mat::STEEL, d - o * 1.18, x + side * 0.83, f + 1.09, 0.417, 2.18, 0.127, 0xbabeba);
    }
    b.box_(Mat::GLASS, d + o * 1.18, x, f + 1.42, 2.07, 2.84, 0.045, 0x389677);
    b.box_(Mat::STEEL, d - o * 1.18, x, f + 2.44, 2.1, 0.52, 0.122, 0xb2b6af);
    b.box_(Mat::LIGHT, d - o * 1.248, x, f + 2.42, 0.36, 0.14, 0.027, 0x4c735d);
    b.box_(Mat::STEEL, d, x, f + 2.799, 2.21, 0.202, 2.54, 0x989d98);
    b.box_(Mat::PAINT, d, x, f + 3.215, 2.15, 0.64, 2.43, 0x427866);
    for k in [-1., 1.] {
        b.box_(Mat::RUBBER, d + k * 1.222, x, f + 3.218, 1.32, 0.448, 0.022, 0x2c3937);
        for idx in 0..6 {
            let j = idx as f64;
            b.box_(Mat::STEEL, d + k * 1.241, x, f + 3.024 + j * 0.074, 1.27, 0.039, 0.035, 0x96a29d);
        }
    }
    b.box_(Mat::BUMPS, d - o * 1.625, x, f + 0.014, 1.32, 0.026, 0.324, 0xffffff);
}

// The two Line 9 transfer vestibules open directly off the platform.
// The upper landing opens into the covered passage back south.
fn hall(b: &Batch, labels: &Signs, d: f64, wall: f64, s: f64, f: f64, pitch: f64, inner: bool) {
    let dir = b.course.dir;
    let x = |u: f64| wall + s * u;
    let w = 2. * pitch;
    passage(b, d - dir * pitch, wall, s, f);
    b.box_(Mat::BASE, d, x(3.83), f - 0.107, 7.66, 0.214, w, 0xc3c1bb);
    b.box_(Mat::CEMENT, d, x(3.83), f - 0.395, 7.66, 0.372, w, 0x9b9d9d);
    b.box_(Mat::GLASS, d, x(3.83), f + 2.885, 7.66, 0.072, w, 0xbad4d2);
    b.box_(Mat::GLASS, d, x(7.602), f + 1.405, 0.043, 2.8, w, 0x99bfc1);
    b.box_(Mat::STEEL, d, x(7.62), f + 0.177, 0.077, 0.354, w, 0x767c7c);
    b.pipe(Mat::STEEL, d - pitch, d + pitch, x(7.315), f + 0.94, 0.035, FRAME);
    for idx in 0..=10 {
        let j = idx as f64;
        let at = d - pitch + j * w / 10.;
        b.box_(Mat::STEEL, at, x(7.602), f + 1.484, 0.108, 2.985, 0.077, FRAME);
        b.box_(Mat::STEEL, at, x(7.315), f + 0.47, 0.042, 0.94, 0.039, FRAME);
        b.box_(Mat::STEEL, at, x(3.83), f + 2.796, 7.66, 0.161, 0.19, FRAME);
        b.box_(Mat::STEEL, at, x(7.59), f + 1.208, 0.078, 0.554, 0.057, SASH);
    }
    for idx in 0..10 {
        let j = idx as f64;
        let at = d - pitch + (j + 0.5) * w / 10.;
        for h in [0.96, 1.47] {
            b.box_(Mat::BASE, at, x(7.564), f + h, 0.062, 0.051, w / 10., SASH);
        }
    }
    for idx in 0..10 {
        let j = idx as f64;
        b.box_(Mat::BASE, d, x(0.22 + j * 0.796), f + 2.738, 0.048, 0.094, w, FRAME);
    }
    for k in [-1., 1.] {
        b.box_(Mat::GLASS, d + k * pitch, x(1.58), f + 1.41, 3.17, 2.82, 0.035, 0xacc4c5);
        b.box_(Mat::STEEL, d + k * pitch, x(1.58), f + 0.127, 3.17, 0.254, 0.061, 0x727778);
        b.pole(Mat::STEEL, d + k * pitch * 0.86, x(0.35), f + 1.377, 0.174, 2.75, 0xa9a9a8);
        b.box_(Mat::LIGHT, d + k * pitch * 0.55, x(3.87), f + 2.67, 6.91, 0.075, 0.088, 0xebeae0);
    }
    b.box_(Mat::GLASS, d + dir * pitch, x(5.42), f + 1.41, 4.48, 2.82, 0.035, 0xacc4c5);
    b.box_(Mat::STEEL, d + dir * pitch, x(5.42), f + 0.127, 4.48, 0.254, 0.061, 0x727778);
    b.box_(Mat::STEEL, d, x(0.13), f + 2.642, 0.27, 0.294, w, 0xb0b3b2);
    let sign = d - dir * 2.25;
    b.box_(Mat::RUBBER, sign, x(0.036), f + 2.445, 0.127, 0.383, 2.65, 0x363c3b);
    if let Some(transfer) = labels.dangsan_transfer {
        b.face(transfer, sign, x(-0.041), f + 2.445, 2.6, 0.34, -s * HALF, WHITE, 0.);
    }
    let kiosk = d + dir * 2.75;
    b.box_(Mat::BASE, kiosk, x(0.729), f + 1.28, 1.534, 2.56, 3.32, 0xa6a69f);
    // The shop counter returns around the corner towards the passage.
    let corner = kiosk - dir * 1.682;
    b.box_(Mat::PAINT, corner, x(0.729), f + 2.335, 1.534, 0.3, 0.053, 0x284451);
    b.box_(Mat::LIGHT, corner, x(0.729), f + 2.215, 1.534, 0.033, 0.061, 0x6ac3ce);
    b.box_(Mat::RUBBER, corner, x(0.729), f + 1.051, 1.38, 1.94, 0.057, 0x2c3435);
    for j in 0..4 {
        b.box_(Mat::STEEL, corner - dir * 0.058, x(0.729), f + 0.215 + j as f64 * 0.44, 1.29, 0.041, 0.151, FRAME);
        for k in 0..6 {
            let q = x(0.212 + k as f64 * 0.205);
            let h = f + 0.352 + j as f64 * 0.44;
            b.pole(Mat::PAINT, corner - dir * 0.057, q, h, 0.069, 0.224, if (j + k) % 2 == 0 { 0x6a9681 } else { 0xb08866 });
            b.pole(Mat::BASE, corner - dir * 0.057, q, h + 0.127, 0.037, 0.03, 0xe4dfc2);
        }
    }
    b.box_(Mat::GLASS, corner - dir * 0.146, x(0.729), f + 1.051, 1.33, 1.906, 0.022, 0xbad3d9);
    b.box_(Mat::PAINT, kiosk, x(-0.042), f + 2.335, 0.05, 0.3, 3.33, 0x284451);
    b.box_(Mat::LIGHT, kiosk, x(-0.075), f + 2.215, 0.027, 0.033, 3.33, 0x6ac3ce);
    b.box_(Mat::GLASS, kiosk, x(-0.066), f + 1.068, 0.038, 2.07, 3.17, 0x86a7aa);
    for k in [-1., 1.] {
        b.box_(Mat::STEEL, kiosk + k * 1.59, x(-0.096), f + 1.071, 0.079, 2.12, 0.081, 0x9a9c96);
    }
    if !inner {
        for idx in 0..22 {
            let j = idx as f64;
            b.box_(Mat::STEEL, kiosk, x(-0.091), f + 0.065 + j * 0.095, 0.03, 0.08, 3.12, 0xb9b8b3);
        }
    }
    if inner {
        for idx in 0..4 {
            let j = idx as f64;
            b.box_(Mat::BASE, kiosk, x(-0.143), f + 0.248 + j * 0.408, 0.241, 0.073, 2.74, 0x74797d);
            for idx in 0..9 {
                let k = idx as f64;
                b.box_(
                    Mat::PAINT,
                    kiosk + (k - 4.) * 0.281,
                    x(-0.158),
                    f + 0.382 + j * 0.408,
                    0.165,
                    0.179,
                    0.226,
                    if j % 2. == 0. { 0x9a4c32 } else { 0x5d9378 },
                );
            }
        }
        b.box_(Mat::PAINT, sign, x(-1.805), f + 0.009, 3.61, 0.009, 0.109, 0x399964);
        b.box_(Mat::PAINT, sign - dir * 23., x(-3.66), f + 0.009, 0.135, 0.009, 46., 0x399964);
        b.box_(Mat::PAINT, sign - dir * 3.1, x(-3.13), f + 0.009, 0.134, 0.009, 6.1, 0x399964);
    }
}

// From the transfer sign turn towards Yeongdeungpo-gu Office.
// Both sides use a glazed passage with a covered, descending bank.
// The model ends at the first escalator enclosure.
fn passage(b: &Batch, d: f64, wall: f64, s: f64, f: f64) {
    let dir = b.course.dir;
    let x = |u: f64| wall + s * u;
    let centre = x(5.42);
    b.box_(Mat::CEMENT, d - dir * 4.25, centre, f - 0.362, 4.48, 0.724, 8.5, 0xa8aaa5);
    b.box_(Mat::GLASS, d - dir * 4.25, centre, f + 2.896, 4.48, 0.067, 8.5, 0xd1d3cc);
    for k in [-1., 1.] {
        let side = centre + s * k * 2.169;
        b.box_(Mat::GLASS, d - dir * 4.25, side, f + 1.44, 0.031, 2.88, 8.5, 0xbdced0);
        b.box_(Mat::STEEL, d - dir * 4.25, side, f + 0.363, 0.11, 0.726, 8.5, 0x697173);
        for idx in 0..8 {
            let j = idx as f64;
            b.box_(Mat::BASE, d - dir * 4.25, side - s * k * 0.06, f + 0.065 + j * 0.085, 0.052, 0.026, 8.5, 0x4f5554);
        }
        b.pipe(Mat::STEEL, d - dir * 4.25 - 4.25, d - dir * 4.25 + 4.25, side - s * k * 0.171, f + 0.895, 0.035, FRAME);
        b.box_(Mat::LIGHT, d - dir * 4.25, centre + s * k * 0.845, f + 2.684, 0.071, 0.056, 8.5, 0xe7e8e2);
    }
    for idx in 0..=10 {
        let j = idx as f64;
        let at = d - dir * j * 0.85;
        b.box_(Mat::STEEL, at, centre, f + 2.809, 4.48, 0.144, 0.19, FRAME);
        for k in [-1., 1.] {
            b.box_(Mat::STEEL, at, centre + s * k * 2.169, f + 1.44, 0.133, 2.88, 0.13, FRAME);
            b.box_(Mat::STEEL, at, centre + s * k * 2.016, f + 0.447, 0.044, 0.894, 0.038, FRAME);
        }
    }
    let start = d - dir * 8.5;
    b.box_(Mat::BUMPS, start + dir * 0.49, centre, f + 0.012, 3.97, 0.021, 0.39, 0xffffff);
    b.box_(Mat::STEEL, start, centre, f + 2.526, 4.45, 0.492, 0.281, 0x818681);
    for idx in 0..20 {
        let j = idx as f64;
        let at = start - dir * (0.195 + j * 0.39);
        let y = f - j * 0.216;
        b.box_(Mat::CEMENT, at, centre, y - 0.518, 4.48, 0.644, 0.391, 0x959696);
        b.box_(Mat::RUBBER, at, centre, y - 0.23, 4.16, 0.28, 0.39, 0x31373b);
        b.box_(Mat::STEEL, at, centre, y - 0.134, 4.16, 0.084, 0.383, 0x757a7c);
        b.box_(Mat::PAINT, at + dir * 0.168, centre, y - 0.087, 4.16, 0.014, 0.043, 0xe2ad3f);
        for k in [-1., 1.] {
            b.box_(Mat::GLASS, at, centre + s * k * 2.17, y + 1.353, 0.036, 3.106, 0.39, 0xbcd2d2);
            b.box_(Mat::STEEL, at, centre + s * k * 2.17, y + 1.353, 0.114, 3.106, 0.064, FRAME);
        }

        b.box_(Mat::STEEL, at + dir * 0.177, centre, y + 2.93, 4.51, 0.261, 0.081, FRAME);
    }
    let slope = dir * 0.50578;
    b.box_r(Mat::GLASS, start - dir * 3.9, centre, f + 0.822, 4.48, 0.073, 8.917, 0xacbebe, 0., slope, 0.);
    for k in [-3., -1., 1., 3.] {
        let side = centre + s * k * 0.688;
        b.box_r(Mat::STEEL, start - dir * 3.9, side, f - 1.84, 0.113, 0.964, 8.917, 0x90948f, 0., slope, 0.);
        b.box_r(Mat::RUBBER, start - dir * 3.9, side, f - 1.38, 0.087, 0.107, 8.917, 0x2d3130, 0., slope, 0.);
        b.box_(Mat::STEEL, start + dir * 0.288, side, f + 0.327, 0.141, 0.802, 0.61, 0x919693);
        b.box_(Mat::RUBBER, start + dir * 0.288, side, f + 0.756, 0.11, 0.081, 0.61, 0x272c28);
    }
    b.box_(Mat::BASE, start - dir * 7.82, centre, f - 2.957, 4.48, 3.48, 0.117, 0x23262b);
}

// Door panels follow the spaces between pairs of PSD openings. The
// published A/B panel dimensions are outer frame sizes, not image sizes.
#[allow(clippy::too_many_arguments)]
pub fn dangsan_doors(b: &Batch, st: &Platform, labels: &Signs, positions: &[f64], edge: f64, s: f64, f: f64, width: f64) {
    let x = edge + s * 0.36;
    let dir = b.course.dir;
    let bays = if s * dir < 0. { [-60, -50, -40, -30, 20, 30, 40] } else { [-60, -50, -40, -30, -20, -10, 40] };
    for pair in positions.windows(2) {
        let (a, z) = (pair[0], pair[1]);
        let d = (a + z) / 2.;
        let t = js::round((d - st.d) * dir) as i32;
        let Some(index) = bays.iter().position(|&v| v == t) else { continue };
        let span = (z - a - width - 0.18).min(if t % 20 == 0 { 3.336 } else { 2.537 });
        if span < 2. {
            continue;
        }
        b.box_(Mat::BASE, d, x, f + 1.24, 0.107, 1.472, span, 0x686d6e);
        b.face(labels.ads[index % 4], d, x + s * 0.059, f + 1.24, span - 0.078, 1.39, s * HALF, WHITE, 0.);
        for k in [-1., 1.] {
            b.box_(Mat::STEEL, d + span * 0.392 * k, x, f + 0.258, 0.072, 0.516, 0.06, 0x6a7275);
        }
    }
}
