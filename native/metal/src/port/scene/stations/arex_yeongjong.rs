//! src/scene/stations/arex-yeongjong.ts
use crate::scene::open_concrete;
use super::arex_parts::{Shed, beam, cross_board, lamps, name_board, post};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;

// Yeongjong (A072), opened 2016. Two islands stand under separate roofs that
// fall to a gutter along the column line. Above the screen doors a solid
// wall with louvred openings is grey inside and sea green outside.
// Heights and bay lengths are estimated from the platform photographs.
const GREEN: u32 = 0x83aaa7;
const FRAME: u32 = 0x8d9b9f;
const INSIDE: u32 = 0xd3d5d5;
pub const WALL_HEAD: f64 = 5.15;
const EAVES: f64 = 5.;
const VALLEY: f64 = 4.28;
/// Outside of the passage over the stairs (arex_hall_yeongjong.rs), from their middle.
const CASE: f64 = 2.5;
/// The columns stand in two rows beside the escalators (6709, 6711). An estimate.
const ASIDE: f64 = 1.9;
/// One of them, with its yellow and black guard at the height of a chest.
fn striped(b: &Batch, d: f64, x: f64, f: f64, top: f64) {
    post(b, d, x, f, top, 0.19, 0xb7c2c8, 0x9da5a8, 0.06);
    for i in (0..8).map(f64::from) {
        b.pole(Mat::PAINT, d, x, f + 0.85 + (i + 0.5) * 0.1, 0.197, 0.1, if i % 2. == 0. { 0xe0b428 } else { 0x202325 });
    }
}
pub fn yeongjong_roof(s: &Shed, &Apron { left, right, .. }: &Apron, hole: [f64; 2]) {
    let &Shed { b, st, labels, a, z, f, .. } = s;
    let m = (left + right) / 2.;
    for k in [-1., 1.] {
        let wall = (if k < 0. { left } else { right }) - k * 0.18;
        let out = wall + k * 0.115;
        let inn = wall - k * 0.115;
        let low = f + 2.95;
        let head = f + WALL_HEAD + 0.42;
        b.sweep(Mat::BASE, a, z, &[P(inn, f + EAVES + 0.1), P(inn, low), P(out, low)], INSIDE, 1., 3.2);
        b.sweep(Mat::BASE, a, z, &[P(out, low), P(out, head), P(inn, head), P(inn, f + EAVES)], GREEN, 1., 3.2);
        b.sweep(
            Mat::STEEL,
            a,
            z,
            &[P(out + k * 0.03, head - 0.02), P(out + k * 0.03, head + 0.05), P(inn - k * 0.03, head + 0.05)],
            0xb9c2c3,
            1.,
            3.2,
        );
        for y in [0.62, 2.06] {
            b.sweep(Mat::BASE, a, z, &[P(out + k * 0.006, low + y), P(out + k * 0.006, low + y + 0.022)], 0xc4d8d5, 1., 3.2);
        }
        let n = js::round((z - a) / 3.34);
        let pitch = (z - a) / n;
        for i in js::range(0., n) {
            let d = a + (i + 0.5) * pitch;
            let y = f + 4.32;
            b.box_(Mat::BASE, d, wall, y, 0.25, 1.34, 1.84, 0x55827f);
            for j in (0..6).map(f64::from) {
                b.box_(Mat::BASE, d, wall, y - 0.55 + j * 0.22, 0.285, 0.1, 1.76, 0x93bdb8);
            }
            b.box_(Mat::BASE, d + pitch / 2., out, (low + head) / 2., 0.014, head - low, 0.022, 0xc4d8d5);
        }
        // Deck, standing seams and purlins of one half of the roof.
        // It goes on beside the opening, up to the passage over it (6711, 6798).
        let beside = CASE / js::abs(inn - m);
        for [u, v, from] in [[a, hole[0], 0.], [hole[1], z, 0.], [hole[0], hole[1], beside]] {
            if u >= v || WEB_LOOK && from > 0. {
                continue;
            }
            let (x0, y0) = (m + (inn - m) * from, f + VALLEY + (EAVES - VALLEY) * from);
            b.sweep(open_concrete::roof(b), u, v, &[P(inn, f + EAVES + 0.2), P(x0, y0 + 0.2)], 0x6b7074, 1., 3.2);
            b.sweep(Mat::BASE, u, v, &[P(x0, y0 + 0.12), P(inn, f + EAVES + 0.12)], 0xc6c1b8, 1., 3.2);
            for j in (1..5).map(f64::from) {
                let t = j / 4.6;
                if t < from + 0.02 {
                    continue;
                }
                let x = m + (inn - m) * t;
                let y = f + VALLEY + (EAVES - VALLEY) * t + 0.1;
                b.sweep(
                    Mat::PAINT,
                    u,
                    v,
                    &[P(x - 0.05, y), P(x - 0.05, y - 0.13), P(x + 0.05, y - 0.13), P(x + 0.05, y)],
                    0xa9b2b4,
                    1.,
                    3.2,
                );
            }
            let c = js::ceil((v - u) / 0.92);
            for j in js::range_to(0., c) {
                beam(b, Mat::STEEL, u + (v - u) * j / c, x0, y0 + 0.23, inn, f + EAVES + 0.23, 0.05, 0.05, 0x868b8f);
            }
        }
    }
    b.sweep(
        Mat::STEEL,
        a,
        hole[0],
        &[P(m - 0.3, f + VALLEY + 0.27), P(m - 0.16, f + VALLEY + 0.2), P(m + 0.16, f + VALLEY + 0.2), P(m + 0.3, f + VALLEY + 0.27)],
        0x4d5255,
        1.,
        3.2,
    );
    b.sweep(
        Mat::STEEL,
        hole[1],
        z,
        &[P(m - 0.3, f + VALLEY + 0.27), P(m - 0.16, f + VALLEY + 0.2), P(m + 0.16, f + VALLEY + 0.2), P(m + 0.3, f + VALLEY + 0.27)],
        0x4d5255,
        1.,
        3.2,
    );
    let n = js::round((z - a) / 8.1);
    let pitch = (z - a) / n;
    for i in js::range_to(0., 2. * n) {
        let d = a + i * pitch / 2.;
        let major = i % 2. == 1.;
        if d > hole[0] && d < hole[1] {
            if !WEB_LOOK {
                for x in [left + 0.3, right - 0.3] {
                    let k = js::sign(x - m);
                    let q = m + k * if major { ASIDE } else { CASE };
                    let y = f + VALLEY + (EAVES - VALLEY) * (q - m) / (x - m) - 0.1;
                    let (deep, long) = if major { (0.34, 0.24) } else { (0.2, 0.13) };
                    beam(b, Mat::PAINT, d, q, y, x, f + EAVES - 0.1, deep, long, FRAME);
                    if major {
                        striped(b, d, q, f, y);
                    }
                }
            }
            continue;
        }
        for x in [left + 0.3, right - 0.3] {
            beam(
                b,
                Mat::PAINT,
                d,
                m,
                f + VALLEY - 0.1,
                x,
                f + EAVES - 0.1,
                if major { 0.34 } else { 0.2 },
                if major { 0.24 } else { 0.13 },
                FRAME,
            );
        }
        if !major {
            continue;
        }
        post(b, d, m, f, f + VALLEY - 0.05, 0.19, 0xb7c2c8, 0x9da5a8, 0.06);
        b.box_(Mat::PAINT, d, m, f + VALLEY - 0.24, 0.52, 0.3, 0.52, FRAME);
        lamps(b, d + 0.42, m, f + 3.42, 0.78);
        let k = (i - 1.) / 2.;
        if k % 2. != 0. {
            b.pole(Mat::PAINT, d + 0.3, m, f + VALLEY / 2., 0.06, VALLEY - 0.1, 0xc9ced0);
        }
        if k % 3. == 1. {
            name_board(b, labels, st, d + pitch / 2., m, f + 2.98, f + VALLEY);
        } else if k % 3. == 2. {
            for o in [-1., 1.] {
                cross_board(
                    b,
                    if o == st.side { labels.platform } else { labels.led },
                    d + 1.4,
                    m + o * 1.95,
                    f + 2.86,
                    2.1,
                    0.42,
                    f + VALLEY + 0.2,
                );
            }
        }
        if WEB_LOOK {
            for o in [-1., 1.] {
                b.face(labels.pole, d, m + o * 0.2, f + 1.62, 0.32, 0.43, o * PI / 2., WHITE, 0.);
            }
        } else {
            super::ka_airport::yeongjong_post(s, m, d, k);
        }
    }
    b.sweep(
        Mat::PAINT,
        a,
        hole[0],
        &[P(m - 0.09, f + VALLEY + 0.05), P(m - 0.09, f + VALLEY - 0.28), P(m + 0.09, f + VALLEY - 0.28), P(m + 0.09, f + VALLEY + 0.05)],
        FRAME,
        1.,
        3.2,
    );
    b.sweep(
        Mat::PAINT,
        hole[1],
        z,
        &[P(m - 0.09, f + VALLEY + 0.05), P(m - 0.09, f + VALLEY - 0.28), P(m + 0.09, f + VALLEY - 0.28), P(m + 0.09, f + VALLEY + 0.05)],
        FRAME,
        1.,
        3.2,
    );
}
