//! 상봉역 역사: 망우로를 따라 선 2층 건물. 물결처럼 휜 은빛 지붕, 위층의 초록 유리 띠,
//! 갈색 벽돌, 동쪽 끝의 옥상 마당과 파란 역명 기둥.
//!
//! 자리와 크기는 seoul-buildings.bin의 윤곽(51 x 15 m), 모양은 21585(동쪽 보도), 28157(길 건너),
//! 19845·19846(남서쪽 상공), 3730(8번 출구), 27016(밤)에서 읽었다. 높이는 사람과 문으로 어림했다.
use super::house_parts::{Site, Spot, glazed};
use super::houses_plaza::doors;
use super::pole_sign::pole_print;
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::geometry::WHITE;
use crate::scene::signs::Signs;

const HALF: f64 = 25.5;
const FRONT: f64 = 7.5;
/// End of the upper floor. Beyond it lies the open terrace.
const TERRACE: f64 = 16.5;
const FLOOR: f64 = 5.6;
const BRICK: u32 = 0x8c5140;
const PANEL: u32 = 0xe4e6e4;
const RIB: u32 = 0xb3b7b7;
const FASCIA: u32 = 0xc4c8c8;
const GREEN: u32 = 0x4f9288;

/// Eaves along the front: level in the west, a shallow dip, then up to the eastern peak.
fn eaves(u: f64) -> f64 {
    let k = js::max(0., js::min(1., (u + 9.) / (TERRACE + 11.)));
    9.4 - 0.45 * js::sin(PI * js::min(1., (u + HALF + 1.) / 24.)) + 3.1 * k * k * (3. - 2. * k)
}

/// `u` runs east, to the right as seen from the road.
pub fn sangbong_house(s: &Site, labels: &Signs) {
    // Ground floor: ribbed grey panels in the west, white panels and green panes in
    // the middle, brick round the porch in the east.
    s.box_(Mat::BASE, 0., -0.3, 2.3, 2. * HALF, 2. * FRONT - 0.6, 6.6, PANEL);
    let face = FRONT;
    s.box_(Mat::BASE, -17.5, face - 0.25, 2.9, 16., 0.5, 5.2, RIB);
    for y in js::upto(0.6, 5.4, 0.3) {
        s.box_(Mat::BASE, -17.5, face + 0.01, y, 16., 0.04, 0.05, 0x8f9494);
    }
    for u in js::upto(-21.5, -9.6, 4.) {
        s.box_(Mat::BASE, u, face + 0.02, 2.9, 0.06, 0.04, 5.2, 0x8f9494);
    }
    s.box_(Mat::BASE, -7., face - 0.25, 1.4, 5., 0.5, 2.6, PANEL);
    glazed(s, -7., face - 0.05, 5., 2.9, 5.4, 1.25, 0x37474a);
    // The way down to the platforms of both lines, in a white frame (3730).
    s.box_(Mat::RUBBER, -1., face - 0.06, 1.9, 5.2, 0.14, 3.8, 0x26292b);
    for u in [-4.1, 2.1] {
        s.box_(Mat::BASE, u, face + 0.1, 2., 1., 0.9, 4., 0xa9774f);
    }
    s.box_(Mat::BASE, -1., face + 0.55, 4.1, 8., 1.7, 0.55, 0xf0f1ef);
    s.band(-1., face + 1.42, 4.1, 4.6, 0.05, 0.42, 0x1f6fc0);
    for [u, w] in [[5.2, 4.8], [10.6, 4.8]] {
        s.box_(Mat::BASE, u, face + 0.02, 0.7, w, 0.1, 1.2, 0xf0f1ef);
        glazed(s, u, face, w, 1.3, 4.6, 1.2, GREEN);
    }
    s.box_(Mat::BASE, 13.6, face + 0.03, 2.8, 1., 0.1, 5.2, 0xf0f1ef);
    s.box_(Mat::BASE, 17., face - 0.2, 2.8, 5.6, 0.6, 5.6, BRICK);
    glazed(s, 17., face + 0.12, 4.2, 3., 5.2, 1.4, 0x3a4c50);
    s.box_(Mat::BASE, 17., face + 0.7, 2.75, 5.8, 1.5, 0.3, 0xe9ebea);
    s.band(17., face + 1.46, 2.75, 5.8, 0.04, 0.28, 0x2a66b8);
    doors(s, 17., face + 0.12, 3.4, 2.5, 4.);
    // Courses of the brick on both faces of the corner.
    let brick = |u: f64, w: f64, lo: f64, hi: f64| {
        for y in js::upto(lo + 0.3, hi, 0.3) {
            s.box_(Mat::BASE, u, face + 0.105, y, w, 0.02, 0.025, 0x6f3e31);
        }
    };
    brick(17., 5.6, 2.9, 5.6);
    // The porch is cut out of the south-east corner, open to both sides.
    s.box_(Mat::RUBBER, 22.6, face + 0.02, 2.5, 5.4, 0.08, 5., 0x2b2725);
    s.box_(Mat::RUBBER, HALF + 0.02, 3.6, 2.5, 0.08, 7., 5., 0x2b2725);
    s.box_(Mat::BASE, HALF - 0.4, face - 0.4, 2.6, 0.9, 0.9, 5.4, BRICK);
    s.box_(Mat::BASE, HALF + 0.05, -4., 2.8, 0.12, 6.4, 5.6, BRICK);
    // Pale ledge between the floors, deeper over the porch.
    s.box_(Mat::BASE, -4.5, 0.3, FLOOR + 0.1, 42.6, 2. * FRONT + 1.4, 0.5, FASCIA);
    s.box_(Mat::BASE, 21.2, 0.6, FLOOR + 0.1, 10.4, 2. * FRONT + 2.6, 0.6, 0x7d5b49);
    s.box_(Mat::BASE, 21.2, 0.6, FLOOR + 0.5, 10.5, 2. * FRONT + 2.7, 0.24, FASCIA);

    // Upper floor under the wave: brick between long bands of green glass.
    let floor = FLOOR + 0.35;
    let mid = (TERRACE - HALF) / 2.;
    s.box_(Mat::BASE, mid, -0.3, (floor + 8.6) / 2., HALF + TERRACE, 2. * FRONT - 1.4, 8.6 - floor, BRICK);
    let front = face - 0.6;
    let step = 1.75;
    let wall = |u: f64, glass: bool, v: f64, y: f64| {
        let w = js::min(u + step, TERRACE);
        let (a, b) = (eaves(u), eaves(w));
        let color = if glass { GREEN } else { BRICK };
        let turn = |p: [Spot; 4]| if v > 0. { p } else { [p[1], p[0], p[3], p[2]] };
        s.quad(color, &turn([[u, v, y], [w, v, y], [w, v, b], [u, v, a]]));
        if !glass || v < 0. {
            return;
        }
        s.rod([u, v + 0.05, y], [u, v + 0.05, a], 0.05, 0xdfe5e4);
        for h in js::upto(y + 1.5, js::min(a, b), 1.5) {
            s.rod([u, v + 0.05, h], [w, v + 0.05, h], 0.035, 0xdfe5e4);
        }
    };
    for u in js::upto(-HALF, TERRACE - 0.1, step) {
        // Brick stands at the west end, between the two bands and under the peak.
        let at = u + step / 2.;
        let glass = (-23.4..-14.).contains(&at) || (-10.8..15.).contains(&at);
        wall(u, glass, front, floor + if glass { 0.35 } else { 0. });
        wall(u, false, -FRONT + 0.4, floor);
    }
    // The tall eastern end is glass from side to side.
    let peak = eaves(TERRACE);
    s.box_(Mat::PAINT, TERRACE + 0.02, 0., (floor + peak) / 2., 0.1, 2. * FRONT - 1.6, peak - floor, GREEN);
    for v in js::through(-6.4, 6.4, 1.6) {
        s.box_(Mat::STEEL, TERRACE + 0.1, v, (floor + peak) / 2., 0.1, 0.09, peak - floor, 0xdfe5e4);
    }
    for y in js::upto(floor + 1.5, peak, 1.5) {
        s.box_(Mat::STEEL, TERRACE + 0.1, 0., y, 0.1, 2. * FRONT - 1.6, 0.08, 0xdfe5e4);
    }
    s.box_(Mat::BASE, -HALF - 0.02, 0., (floor + 9.) / 2., 0.1, 2. * FRONT - 1.6, 9. - floor, BRICK);

    // The roof: ribbed metal with a deep pale edge, sloping a little to the rear.
    let (near, far) = (FRONT + 1.3, -FRONT - 0.9);
    let (a, z) = (-HALF - 1.1, TERRACE + 2.4);
    let n = 30.;
    let top = |u: f64, v: f64| eaves(u) + 0.62 - if v < 0. { 0.5 } else { 0. };
    for i in js::range(0., n) {
        let (u, w) = (a + (z - a) * i / n, a + (z - a) * (i + 1.) / n);
        s.quad(0xa9aeae, &[[u, near, top(u, near)], [w, near, top(w, near)], [w, far, top(w, far)], [u, far, top(u, far)]]);
        s.quad(0xd3d6d5, &[[u, far, top(u, far) - 0.6], [w, far, top(w, far) - 0.6], [w, near, top(w, near) - 0.6], [u, near, top(u, near) - 0.6]]);
        s.quad(FASCIA, &[[u, near, top(u, near) - 0.6], [w, near, top(w, near) - 0.6], [w, near, top(w, near)], [u, near, top(u, near)]]);
        s.quad(FASCIA, &[[w, far, top(w, far) - 0.6], [u, far, top(u, far) - 0.6], [u, far, top(u, far)], [w, far, top(w, far)]]);
        for k in [0., 0.5] {
            let m = u + (w - u) * k;
            s.rod([m, near, top(m, near) + 0.02], [m, far, top(m, far) + 0.02], 0.045, 0x949a9a);
        }
    }
    for (u, turn) in [(a, false), (z, true)] {
        let mut p = [[u, far, top(u, far) - 0.6], [u, near, top(u, near) - 0.6], [u, near, top(u, near)], [u, far, top(u, far)]];
        if turn {
            p.reverse();
        }
        s.quad(FASCIA, &p);
    }

    // Terrace behind a screen of brown slats.
    let high = FLOOR + 0.62;
    let (l, r) = (TERRACE + 0.6, HALF + 0.8);
    let (rear, edge) = (-FRONT - 0.5, FRONT + 1.6);
    for i in js::range(0., 7.) {
        let y = high + 0.16 + 0.22 * i;
        s.box_(Mat::BASE, (l + r) / 2., edge, y, r - l, 0.07, 0.12, 0x6e473a);
        s.box_(Mat::BASE, r, (rear + edge) / 2., y, 0.07, edge - rear, 0.12, 0x6e473a);
    }
    for i in js::range_to(0., 5.) {
        s.box_(Mat::STEEL, l + (r - l) * i / 5., edge - 0.1, high + 0.8, 0.07, 0.07, 1.6, 0x4d3a33);
        s.box_(Mat::STEEL, r - 0.1, rear + (edge - rear) * i / 5., high + 0.8, 0.07, 0.07, 1.6, 0x4d3a33);
    }
    // Blue post with the name read downwards, at the corner of the porch.
    let (u, v) = (r + 0.5, FRONT - 0.2);
    s.box_(Mat::BASE, u, v, 4., 0.42, 1.7, 8., 0x22509a);
    s.box_(Mat::BASE, u, v, 0.1, 0.6, 1.9, 0.9, 0x8d9092);
    let key = pole_print(s.b, s.stop);
    let on = |v: f64, y: f64| s.at([u + 0.23, v, y]);
    s.b.quad_uv(key, [(on(v + 0.82, 1.5), [0., 0.]), (on(v - 0.82, 1.5), [1., 0.]), (on(v - 0.82, 7.7), [1., 1.]), (on(v + 0.82, 7.7), [0., 1.])], WHITE);
    // Free-standing letters over the western end of the roof.
    let y = eaves(-19.) + 0.6;
    for u in [-23., -20.5, -18., -15.5] {
        s.box_(Mat::STEEL, u, 3.3, y + 0.8, 0.08, 0.08, 1.9, 0x8f9698);
        s.rod([u, 3.3, y + 1.5], [u, 1.9, y], 0.04, 0x8f9698);
    }
    s.box_(Mat::STEEL, -19.2, 3.3, y + 0.55, 8.4, 0.08, 0.08, 0x8f9698);
    s.sign(labels.exterior, -19.2, 3.5, y + 1.55, 9., 1.8);
    s.sign_back(labels.exterior, -19.2, 3.1, y + 1.55, 9., 1.8);
}
