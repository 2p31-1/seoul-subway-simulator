//! src/scene/stations/arex-cheongna.ts
use crate::scene::open_concrete;
use super::arex_parts::{Shed, beam, cross_board, name_board, post};
use crate::geom::color;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::open_station::Apron;

// Cheongna International City (A071), opened 2014. A flat deck runs between
// two rows of pale blue columns. The wings rise outwards and leave daylight
// above the white wall with paired louvres. Dimensions follow the photos.
const DECK: f64 = 4.72;
const WING: f64 = 6.05;
/// The floor: a broad grey band at every pair of columns, and three narrow dark
/// bars between them that end short of the columns. Photos 18825 and 40847.
/// Widths are read against the slabs.
pub fn cheongna_bars(s: &Shed) {
    let &Shed { b, aprons, a, z, f, .. } = s;
    let pitch = (z - a) / js::round((z - a) / 8.1);
    for &Apron { left, right, .. } in aprons {
        let m = (left + right) / 2.;
        for d in js::upto(a + pitch / 2., z, pitch) {
            b.box_(Mat::BASE, d, m, f + 0.003, right - left - 1.9, 0.01, 0.95, 0x8d8b86);
            for i in 1..=3 {
                let q = d + pitch * f64::from(i) / 4.;
                if q < z - 0.5 {
                    b.box_(Mat::BASE, q, m, f + 0.004, 4.1, 0.012, 0.3, 0x55575a);
                }
            }
        }
    }
}
pub fn cheongna_roof(s: &Shed, &Apron { left, right, .. }: &Apron, hole: [f64; 2]) {
    let &Shed { b, st, labels, a, z, f, .. } = s;
    let m = (left + right) / 2.;
    let row = 2.42;
    // The deck is grey metal, much lighter than it came out (18825 and 46912).
    let [deck, purlin] = if WEB_LOOK { [color(0x74787a), color(0xa7adb0)] } else { [tint(0x8a8f91, 2.6), tint(0xa7adb0, 1.7)] };
    for [u, v] in [[a, hole[0]], [hole[1], z]] {
        if v <= u {
            continue;
        }
        b.sweep(Mat::BASE, u, v, &[P(m + row, f + DECK), P(m - row, f + DECK)], deck, 1., 3.2);
        b.sweep(open_concrete::roof(b), u, v, &[P(m - row, f + DECK + 0.3), P(m + row, f + DECK + 0.3)], 0x9ea4a7, 1., 3.2);
        for j in (-2..=2).map(f64::from) {
            let x = m + j * 0.82;
            b.sweep(
                Mat::PAINT,
                u,
                v,
                &[P(x - 0.04, f + DECK), P(x - 0.04, f + DECK - 0.11), P(x + 0.04, f + DECK - 0.11), P(x + 0.04, f + DECK)],
                purlin,
                1.,
                3.2,
            );
        }
    }
    for k in [-1., 1.] {
        let wall = (if k < 0. { left } else { right }) - k * 0.18;
        let out = wall + k * 0.115;
        let inn = wall - k * 0.115;
        let x = m + k * row;
        let low = f + 2.95;
        let head = f + 4.93;
        let tip = (if k < 0. { left } else { right }) + k * 0.95;
        b.sweep(Mat::BASE, a, z, &[P(out, low), P(out, head), P(inn, head), P(inn, low), P(out, low)], 0xe2e4e3, 1., 3.2);
        for y in [low + 0.5, head - 0.04] {
            b.sweep(Mat::STEEL, a, z, &[P(inn - k * 0.006, y), P(inn - k * 0.006, y + 0.018)], 0x979c9d, 1., 3.2);
        }
        b.sweep(Mat::BASE, a, z, &[P(tip, f + WING), P(x, f + DECK + 0.14)], 0xc5c8c7, 1., 3.2);
        b.sweep(open_concrete::roof(b), a, z, &[P(x, f + DECK + 0.3), P(tip, f + WING + 0.16), P(tip, f + WING - 0.05)], 0xa9adae, 1., 3.2);
        b.sweep(
            Mat::PAINT,
            a,
            z,
            &[P(x - 0.08, f + DECK + 0.12), P(x - 0.08, f + DECK - 0.2), P(x + 0.08, f + DECK - 0.2), P(x + 0.08, f + DECK + 0.12)],
            0xaab4b9,
            1.,
            3.2,
        );
        // 등은 지붕판 밑에 달린다. 판이 없는 계단 위로 이어지면 에스컬레이터에 탄 사람의 머리에 걸린다.
        let lit = if WEB_LOOK { vec![[a, z]] } else { vec![[a, hole[0]], [hole[1], z]] };
        for [u, v] in lit.into_iter().filter(|[u, v]| v > u) {
            b.sweep(Mat::LAMP, u, v, &[P(x - k * 0.5 - 0.05, f + DECK - 0.14), P(x - k * 0.5 + 0.05, f + DECK - 0.14)], 0xe6eef4, 1., 3.2);
        }
        // Two louvres and then a plain panel, repeated along the platform.
        let n = js::round((z - a) / 4.1);
        let pitch = (z - a) / n;
        for i in js::range(0., n) {
            let d = a + (i + 0.5) * pitch;
            for o in [-1., 1.] {
                let at = d + o * 0.86;
                let y = f + 4.12;
                b.box_(Mat::BASE, at, wall, y, 0.25, 1.18, 1.18, 0x6f6a68);
                for j in (0..6).map(f64::from) {
                    b.box_(Mat::BASE, at, wall, y - 0.48 + j * 0.19, 0.285, 0.085, 1.1, 0x9b9591);
                }
            }
            b.box_(Mat::STEEL, d + pitch / 2., inn, (low + head) / 2., 0.014, head - low, 0.02, 0x979c9d);
        }
    }
    let n = js::round((z - a) / 8.1);
    let pitch = (z - a) / n;
    for i in js::range_to(0., n * 2.) {
        let d = a + i * pitch / 2.;
        let major = i % 2. == 1.;
        let open = d > hole[0] && d < hole[1];
        if !open {
            b.box_(Mat::PAINT, d, m, f + DECK - 0.12, row * 2., if major { 0.3 } else { 0.17 }, if major { 0.22 } else { 0.12 }, 0xa3adb2);
        }
        for k in [-1., 1.] {
            let x = m + k * row;
            let tip = (if k < 0. { left } else { right }) + k * 0.8;
            beam(
                b,
                Mat::PAINT,
                d,
                x,
                f + DECK - 0.02,
                tip,
                f + WING - 0.1,
                if major { 0.24 } else { 0.14 },
                if major { 0.17 } else { 0.1 },
                0xb9c0c3,
            );
            if !major {
                continue;
            }
            post(b, d, x, f, f + DECK - 0.1, 0.18, 0xb9c9d3, 0xa5adb1, 0.05);
            if !WEB_LOOK {
                // Square posts on the wall carry the outer part of the wings (18825).
                let edge = if k < 0. { left } else { right };
                let wall = edge - k * 0.18;
                let under = f + DECK + 0.14 + (WING - DECK - 0.14) * (wall - x) / (edge + k * 0.95 - x);
                b.box_(Mat::PAINT, d, wall, (f + 4.93 + under) / 2., 0.2, under - f - 4.93, 0.2, 0xd5dadb);
            }
            let t = 0.62;
            beam(b, Mat::PAINT, d, x, f + DECK - 0.95, x + (tip - x) * t, f + DECK + (WING - DECK) * t - 0.14, 0.13, 0.12, 0xb9c0c3);
            // A bright downpipe as thick as half the column stands on its outer side at
            // every one, with a bend above the floor (18825).
            if WEB_LOOK {
                if i % 4. == 1. {
                    b.pole(Mat::PAINT, d + 0.27, x, f + DECK / 2. + 0.12, 0.055, DECK - 0.34, 0xc3c8ca);
                    b.rod(Mat::PAINT, b.coord(d + 0.27, x, f + 0.3), b.coord(d + 0.52, x, f + 0.05), 0.055, 0xc3c8ca, 0.);
                }
            } else {
                let q = x + k * 0.29;
                b.pole(Mat::PAINT, d, q, f + DECK / 2. + 0.14, 0.085, DECK - 0.72, 0xc6cacb);
                b.rod(Mat::PAINT, b.coord(d, q, f + 0.5), b.coord(d, q + k * 0.13, f + 0.28), 0.085, 0xc6cacb, 0.);
                b.rod(Mat::PAINT, b.coord(d, q + k * 0.13, f + 0.28), b.coord(d, q + k * 0.13, f), 0.085, 0xb7bcbd, 0.);
            }
            if WEB_LOOK {
                b.face(labels.pole, d - 0.2, x, f + 1.62, 0.32, 0.43, 0., WHITE, 0.);
                b.face(labels.pole, d + 0.2, x, f + 1.62, 0.32, 0.43, PI, WHITE, 0.);
            } else {
                super::ka_airport::cheongna_plate(s, d, x, m);
            }
        }
        if !major || open {
            continue;
        }
        let at = (i - 1.) / 2.;
        if at % 3. == 1. {
            name_board(b, labels, st, d + pitch / 2., m, f + 2.95, f + DECK);
        }
        if at % 3. == 2. {
            for o in [-1., 1.] {
                cross_board(
                    b,
                    if o == st.side { labels.platform } else { labels.led },
                    d + 1.2,
                    m + o * 1.7,
                    f + 2.86,
                    2.1,
                    0.42,
                    f + DECK,
                );
            }
        }
        if at % 4. == 0. {
            for o in [-1., 1.] {
                b.box_(Mat::STEEL, d + pitch / 2. + o * 0.02, m, f + 0.72, 0.62, 1.44, 0.28, 0xb8bdbf);
            }
        }
    }
}
