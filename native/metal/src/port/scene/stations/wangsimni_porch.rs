//! 왕십리역 민자역사의 광장 쪽 정면: 둥근 구멍이 난 넓은 처마와 역명, 그 밑의 큰 계단과 상가,
//! 처마에서 광장으로 건너가는 보행 다리와 승강기탑.
//!
//! 모양은 26932·21475(광장), 22248(남서쪽 처마 밑), 22249(북서쪽)에서 읽었다. 높이와 폭은 사진 속
//! 사람의 키로 어림했고, 보행 다리의 끝자리는 지도의 차로를 비켜 잡은 추정이다. 상점 이름은 넣지 않는다.
use super::cheongnyangni_house::{Plan, Spot};
use crate::canvas::{Align, Font, canvas_map, css};
use crate::course::Platform;
use crate::js::{self, PI};
use crate::material::{Mat, mat};
use crate::scene::geometry::{Batch, WHITE};
use crate::scene::verge::verge_land;
use std::sync::Arc;

/// Middle of the station and the direction of the line, as in `wangsimni_plaza`.
const MIDDLE: [f64; 2] = [5342.2, 516.6];
const NORTH: [f64; 2] = [-0.16, -0.987];
const TAN: u32 = 0xc3a78a;
const PALE: u32 = 0xd6c2a8;
const DARK: u32 = 0x3b3835;
const GREEN: u32 = 0x3f7566;
/// South and north end of the porch, its front edge and the wall behind it.
const ENDS: [f64; 2] = [-26., 21.8];
const FRONT: f64 = -50.5;
const BACK: f64 = -28.4;

pub fn wangsimni_porch(b: &Batch, st: &Platform) {
    if !b.course.line.shared {
        return;
    }
    let s = &Plan::new(b, b.course.frame(st.d).y, MIDDLE, NORTH);
    let land = verge_land(&b.course);
    let ground = land.as_ref().and_then(|l| l.ground.as_ref());
    let street = |t: f64, w: f64| {
        let p = s.at([t, w, 0.]);
        ground.map_or(-0.8, |g| g(p.x, p.z) - s.rail)
    };
    let g = street(-2., -40.);
    canopy(s, g);
    under(s, g);
    bridge(s, g, street(-31., -74.));
}

/// The slab with its leaning front, the round opening and the name.
fn canopy(s: &Plan, g: f64) {
    let (low, top) = (g + 10.2, g + 15.);
    let [a, z] = ENDS;
    let foot = FRONT + 1.9;
    // Round opening: a ring of quads between the circle and a square about it.
    let (ct, cw, r) = (-8., -40.6, 4.3);
    let half = r + 0.7;
    for (y, front, color) in [(low, foot, PALE), (top, FRONT, 0xaaa59b)] {
        for [t, u, w, x] in [[a, ct - half, front, BACK], [ct + half, z, front, BACK], [ct - half, ct + half, front, cw - half], [ct - half, ct + half, cw + half, BACK]] {
            s.sheet(Mat::BASE, [[t, w, y], [u, w, y], [u, x, y], [t, x, y]], color);
        }
        let n = 32.;
        let ring = |i: f64, square: bool| -> Spot {
            let (co, si) = (js::cos(i * 2. * PI / n), js::sin(i * 2. * PI / n));
            let k = if square { half / js::max(js::abs(co), js::abs(si)) } else { r };
            [ct + k * co, cw + k * si, y]
        };
        for i in js::range(0., n) {
            s.sheet(Mat::BASE, [ring(i, false), ring(i + 1., false), ring(i + 1., true), ring(i, true)], color);
            if y == low {
                let up = |[t, w, _]: Spot| [t, w, top];
                let (p, q) = (ring(i, false), ring(i + 1., false));
                s.sheet(Mat::BASE, [p, q, up(q), up(p)], 0xb0957a);
            }
        }
    }
    s.sheet(Mat::BASE, [[a, foot, low], [z, foot, low], [z, FRONT, top], [a, FRONT, top]], TAN);
    for t in ENDS {
        s.sheet(Mat::BASE, [[t, foot, low], [t, BACK, low], [t, BACK, top], [t, FRONT, top]], TAN);
    }
    // Joints of the panels on the front.
    for i in js::range(1., 4.) {
        let k = i / 4.;
        let w = foot + (FRONT - foot) * k - 0.02;
        s.rod([a, w, low + (top - low) * k], [z, w, low + (top - low) * k], 0.018, 0x9c846c);
    }
    for t in js::upto(a + 2.4, z, 2.4) {
        s.rod([t, foot - 0.02, low], [t, FRONT - 0.02, top], 0.018, 0x9c846c);
    }
    // Kerb and handrail round the terrace on top.
    s.block(Mat::CEMENT, ENDS, [FRONT - 0.1, FRONT + 0.4], [top, top + 0.35], PALE);
    s.block(Mat::CEMENT, [a - 0.1, a + 0.4], [FRONT, BACK], [top, top + 0.35], PALE);
    rail(s, [a, FRONT + 0.2, top + 0.35], [z, FRONT + 0.2, top + 0.35]);
    // The bridge leaves at the corner, so the side rail starts behind it.
    rail(s, [a + 0.2, FRONT + 4.6, top + 0.35], [a + 0.2, BACK, top + 0.35]);
    // Small lamps in the soffit.
    for t in js::upto(a + 4., z, 5.2) {
        for w in [-46., -34.] {
            s.block(Mat::LAMP, [t - 0.16, t + 0.16], [w - 0.16, w + 0.16], [low - 0.05, low], 0xfff0d6);
        }
    }
    // Blue letters stand before the leaning front.
    let key = mat("Wangsimni porch name");
    let kit = &s.b.kit;
    if !kit.has(key) {
        let map = canvas_map(1024., 288., |p, _, _| {
            p.set_fill_style(css("#3a8fc6"));
            p.set_text_align(Align::Center);
            p.set_font(Font::new(&["sans-serif"], 700, 180.));
            p.fill_text("왕십리역", 512., 170., 1000.);
            p.set_font(Font::new(&["sans-serif"], 600, 62.));
            p.fill_text("Wangsimni Station", 512., 258., 980.);
        });
        kit.sign("Wangsimni porch name", &Arc::new(map), 1.);
        kit.edit(key, false, |m| m.alpha_test = 0.48);
    }
    s.b.own_sign(key);
    let (from, wide, y) = (13.5, 10.6, low + 1.25);
    let lean = |y: f64| foot + (FRONT - foot) * (y - low) / (top - low) - 0.3;
    let p = |t: f64, y: f64| s.at([t, lean(y), y]);
    let high = wide * 288. / 1024.;
    s.b.quad_uv(
        key,
        [(p(from, y), [0., 0.]), (p(from - wide, y), [1., 0.]), (p(from - wide, y + high), [1., 1.]), (p(from, y + high), [0., 1.])],
        WHITE,
    );
    // Two dark piers at the kerb, clear of the traffic lanes.
    for t in [z - 2.2, a + 5.] {
        let free = js::upto(foot + 0.9, -36., 0.5).find(|&w| {
            let p = s.at([t, w, 0.]);
            !s.b.on_street(p.x, p.z, 1.)
        });
        if let Some(w) = free {
            s.block(Mat::GRANITE, [t - 0.65, t + 0.65], [w - 0.75, w + 0.75], [g - 1., low], 0x6b5d52);
            s.block(Mat::BASE, [t - 1.2, t + 1.2], [w - 1.1, w + 1.1], [low - 0.7, low], TAN);
        }
    }
}
fn rail(s: &Plan, p: Spot, q: Spot) {
    for h in [0.3, 0.65, 1.05] {
        s.rod([p[0], p[1], p[2] + h], [q[0], q[1], q[2] + h], 0.03, 0xb79c80);
    }
    let long = js::hypot(&[q[0] - p[0], q[1] - p[1], q[2] - p[2]]);
    let n = js::max(1., js::round(long / 1.8));
    for i in js::range_to(0., n) {
        let [t, w, y] = [0, 1, 2].map(|k| p[k] + (q[k] - p[k]) * i / n);
        s.rod([t, w, y], [t, w, y + 1.05], 0.035, 0xb79c80);
    }
}

/// Dark stone walls, the great stair to the ticket hall and the shops.
fn under(s: &Plan, g: f64) {
    let [a, z] = ENDS;
    let low = g + 10.2;
    s.block(Mat::GRANITE, [a, z], [BACK - 0.4, BACK], [g - 1., low], DARK);
    s.block(Mat::GRANITE, [z - 0.4, z], [-43., BACK], [g - 1., low], DARK);
    // The hall behind the stair glows a little.
    let (from, to, rise) = (-3., 12., 5.2);
    s.block(Mat::PAINT, [from, to], [BACK - 0.5, BACK - 0.4], [g + rise, low - 0.6], 0x262a2d);
    for i in js::range(0., 4.) {
        let w = from + 0.9 + i * 3.6;
        s.block(Mat::LAMP, [w, w + 2.6], [BACK - 0.56, BACK - 0.5], [low - 1.5, low - 1.36], 0xffefd2);
    }
    let foot = -37.6;
    let n = 26.;
    for i in js::range(0., n) {
        let w = foot + (BACK - 0.6 - foot) * i / n;
        let h = g + rise * (i + 1.) / n;
        s.block(Mat::GRANITE, [from + 4.2, to], [w, BACK - 0.4], [h - rise / n - 0.04, h], 0x8d8984);
    }
    for t in [from + 4.2, (from + 4.2 + to) / 2., to] {
        s.rod([t, foot, g + 0.95], [t, BACK - 0.6, g + rise + 0.95], 0.035, 0xc4c9c9);
    }
    // A pair of escalators beside it.
    for t in [from + 0.2, from + 2.2] {
        for (key, x, y, h, color) in [(Mat::STEEL, 1.5, -0.55, 0.6, 0x55595b), (Mat::GLASS, 0.08, 0.05, 0.85, 0x9fb7b4)] {
            for side in if x > 1. { &[0.][..] } else { &[-0.72, 0.72] } {
                let m = t + 0.75 + side;
                let p = |t: f64, w: f64, y: f64| [t, w, y];
                let (l, r) = (m - x / 2., m + x / 2.);
                for lift in [y, y + h] {
                    s.sheet(key, [p(l, foot, g + lift), p(r, foot, g + lift), p(r, BACK - 0.6, g + rise + lift), p(l, BACK - 0.6, g + rise + lift)], color);
                }
                for e in [l, r] {
                    s.sheet(key, [p(e, foot, g + y), p(e, BACK - 0.6, g + rise + y), p(e, BACK - 0.6, g + rise + y + h), p(e, foot, g + y + h)], color);
                }
            }
        }
    }
    // Shops on two floors between dark piers, without names.
    let shops = |t: [f64; 2], w: f64| {
        let n = js::round((t[1] - t[0]) / 4.4);
        for i in js::range(0., n) {
            let p = t[0] + (t[1] - t[0]) * i / n;
            let q = [p + 0.5, p + (t[1] - t[0]) / n - 0.5];
            s.block(Mat::PAINT, q, [w - 0.06, w], [g + 0.3, g + 3.1], 0x4d5654);
            s.block(Mat::LAMP, [q[0] + 0.2, q[1] - 0.2], [w - 0.09, w - 0.06], [g + 2.75, g + 2.9], 0xffedc9);
            s.block(Mat::PAINT, q, [w - 0.16, w], [g + 3.25, g + 3.95], [0x7c3b34, 0x34546a, 0x6c5a3c, 0x46524a][i as usize % 4]);
            s.block(Mat::PAINT, q, [w - 0.06, w], [g + 5., g + 7.1], 0x56625f);
            for k in js::range(1., 3.) {
                let m = q[0] + (q[1] - q[0]) * k / 3.;
                s.block(Mat::STEEL, [m - 0.04, m + 0.04], [w - 0.1, w], [g + 5., g + 7.1], 0x2f3133);
            }
        }
    };
    shops([a + 1., from - 0.8], BACK - 0.4);
    shops([to + 0.6, z - 0.8], BACK - 0.4);
    // South of the porch the shops carry a wall of green glass.
    let (south, wall) = ([-42., a], -34.5);
    s.block(Mat::GRANITE, south, [wall, BACK], [g - 1., g + 7.9], DARK);
    shops([south[0] + 0.4, south[1] - 0.2], wall);
    s.block(Mat::BASE, south, [wall + 0.3, BACK], [g + 7.9, g + 15.], 0x35584f);
    s.curtain(false, wall + 0.2, south, [g + 7.9, g + 15.], GREEN, [1.6, 1.5]);
    s.curtain(true, south[0] + 0.1, [wall + 0.3, BACK], [g + 7.9, g + 15.], GREEN, [1.6, 1.5]);
    s.block(Mat::CEMENT, [south[0] - 0.3, south[1]], [wall - 0.5, BACK], [g + 15., g + 15.5], PALE);
}

/// The footbridge over the drop-off and its tower: two piers, a glass lift
/// and a stair winding round landings with tan parapets.
fn bridge(s: &Plan, g: f64, square: f64) {
    let top = g + 15.;
    let (p, q) = ([ENDS[0] + 2., FRONT + 2.], [-31., -74.]);
    let long = js::hypot(&[q[0] - p[0], q[1] - p[1]]);
    let (ut, uw) = ((q[0] - p[0]) / long, (q[1] - p[1]) / long);
    // `u` runs out along the bridge, `v` across it.
    let at = |u: f64, v: f64, y: f64| -> Spot { [p[0] + ut * u - uw * v, p[1] + uw * u + ut * v, y] };
    let half = 1.7;
    let beam = |u: [f64; 2], y: [f64; 2], color: u32| {
        for v in [-half, half] {
            s.sheet(Mat::BASE, [at(u[0], v, y[0]), at(u[1], v, y[0]), at(u[1], v, y[1]), at(u[0], v, y[1])], color);
        }
        for h in y {
            s.sheet(Mat::BASE, [at(u[0], -half, h), at(u[1], -half, h), at(u[1], half, h), at(u[0], half, h)], color);
        }
        for e in u {
            s.sheet(Mat::BASE, [at(e, -half, y[0]), at(e, half, y[0]), at(e, half, y[1]), at(e, -half, y[1])], color);
        }
    };
    beam([0., long + 1.6], [top - 1.5, top], TAN);
    // It grows out of the porch and out of its piers in short curves.
    for i in js::range(0., 5.) {
        let k = i / 5.;
        let drop = 2.6 * (1. - k) * (1. - k);
        beam([2.4 + 3.2 * k, 2.4 + 3.2 * (k + 0.2)], [top - 1.5 - drop, top - 1.45], TAN);
        beam([long - 2.2 - 2.4 * (k + 0.2), long - 2.2 - 2.4 * k], [top - 1.5 - drop * 0.8, top - 1.45], TAN);
    }
    for v in [-half + 0.12, half - 0.12] {
        rail(s, at(2.2, v, top), at(long - 0.4, v, top));
    }
    for v in [-1.15, 1.15] {
        let [t, w, _] = at(long - 1.2, v, 0.);
        s.block(Mat::GRANITE, [t - 0.6, t + 0.6], [w - 0.9, w + 0.9], [square - 1., top - 1.4], 0x7a675a);
    }
    // Lift shaft.
    let [t, w] = [q[0], q[1] - 1.9];
    s.block(Mat::PAINT, [t - 1.2, t + 1.2], [w - 1.2, w + 1.2], [square, top + 3.6], 0x3a6156);
    for e in [-1.25, 1.25] {
        s.curtain(true, t + e, [w - 1.25, w + 1.25], [square, top + 3.6], GREEN, [1.2, 1.7]);
        s.curtain(false, w + e, [t - 1.25, t + 1.25], [square, top + 3.6], GREEN, [1.2, 1.7]);
    }
    s.block(Mat::BASE, [t - 1.45, t + 1.45], [w - 1.45, w + 1.45], [top + 3.6, top + 3.85], 0x8b9793);
    // Two flights to a storey, one either side of a middle wall, west of the shaft.
    let edge = w - 1.5;
    let storeys = js::round((top - square) / 3.);
    let storey = (top - square) / storeys;
    let (near, far) = (t + 2.8, t - 2.8);
    for i in js::range(0., storeys) {
        let y = square + storey * i;
        for (x, a, z, lo) in [(edge - 0.8, near, far, y), (edge - 2.3, far, near, y + storey / 2.)] {
            let hi = lo + storey / 2.;
            let side = |t: f64, w: f64, y: f64| [t, w, y];
            for v in [x - 0.7, x + 0.7] {
                s.sheet(Mat::BASE, [side(a, v, lo - 0.25), side(z, v, hi - 0.25), side(z, v, hi + 0.95), side(a, v, lo + 0.95)], TAN);
            }
            s.sheet(Mat::CEMENT, [side(a, x - 0.7, lo - 0.2), side(z, x - 0.7, hi - 0.2), side(z, x + 0.7, hi - 0.2), side(a, x + 0.7, lo - 0.2)], 0x8c857b);
            for k in js::range(0., 9.) {
                let (m, n) = (a + (z - a) * k / 9., a + (z - a) * (k + 1.) / 9.);
                let h = lo + (hi - lo) * (k + 1.) / 9.;
                s.block(Mat::CEMENT, [js::min(m, n), js::max(m, n)], [x - 0.68, x + 0.68], [h - 0.17, h], 0xa39c91);
            }
            let out = z + js::sign(z - t) * 1.4;
            s.block(Mat::CEMENT, [js::min(z, out), js::max(z, out)], [edge - 3., edge - 0.1], [hi - 0.2, hi], 0xa39c91);
            s.block(Mat::BASE, [out - 0.08, out + 0.08], [edge - 3., edge - 0.1], [hi - 0.2, hi + 0.95], TAN);
        }
    }
    // Posts of the stair, and the way from the last landing to the bridge.
    for t in [near, far] {
        for w in [edge - 3., edge - 0.1] {
            s.rod([t, w, square - 0.5], [t, w, top + 1.], 0.1, 0x6f6a62);
        }
    }
    s.block(Mat::CEMENT, [near, near + 1.4], [edge - 3., q[1] + 0.4], [top - 0.2, top], 0xa39c91);
    s.block(Mat::CEMENT, [t + 1.2, near + 1.4], [q[1] - 0.6, q[1] + 1.6], [top - 0.2, top], 0xa39c91);
    s.block(Mat::BASE, [near + 1.32, near + 1.48], [edge - 0.1, q[1] + 1.6], [top - 0.2, top + 1.], TAN);
}
