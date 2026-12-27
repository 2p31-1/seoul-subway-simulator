//! Namyeong (134): the green plate bridge over Hangang-daero 77-gil and way in
//! 1 under it, photographs 3664, 19188, 19239 and 26970.
//!
//! Tall green side plates with the name of the station, rows of columns whose
//! brackets curve up to the cross beams, a round-topped passage for people on
//! both sides of the road, and in the south the white front of the hall behind
//! a thick steel-clad column. The road is OSM 645881639, the ends of the
//! bridge follow the walls 837741616 and 837741617, and the front stands on
//! OSM 619341332. Heights are scaled by the headroom of 3.8 m on the signs.
use super::street_face::{StreetFace, board, chord, cut_letters, entrance_board, panels, spaced};
use crate::canvas::{Pen, css};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use std::f64::consts::PI;

const PANEL: Mat = mat("front-panel");
const GREEN: u32 = 0x3fae43;
const SEAM: u32 = 0x2f8a35;
const SHADE: u32 = 0x2c7c35;
const WHITE_PLATE: u32 = 0xe4e6e2;
/// The side plates, from the east and from the west.
const EAST: f64 = -582.;
const WEST: f64 = -617.2;
/// Rows of columns, metres north (+) and south of the middle of the road.
const ROWS: [f64; 2] = [8., -8.];

fn road(t: f64) -> Frame {
    chord([-581.2, 2688.2], [-616., 2698.4], t)
}
fn east(t: f64) -> Frame {
    chord([EAST, 2709.6], [EAST, 2671.4], t)
}
fn west(t: f64) -> Frame {
    chord([WEST, 2673.4], [WEST, 2709.8], t)
}
fn entrance(t: f64) -> Frame {
    chord([-584., 2703.2], [-597., 2703.2], t)
}
/// `rail` is the level of the rails at the platforms, which the bridge keeps.
pub fn namyeong_bridge(b: &Batch, rail: f64) {
    b.on_axis(road, || {
        if let Some(f) = StreetFace::on_map(b) {
            let top = rail - 1.6 - f.level;
            if top > 3.6 {
                frame(&f, top);
            }
        }
    });
    for (axis, half, sunny) in [(east as fn(f64) -> Frame, 19.1, true), (west, 18.2, false)] {
        b.on_axis(axis, || {
            if let Some(mut f) = StreetFace::on_map(b) {
                f.level = rail;
                plates(&f, half, sunny);
            }
        });
    }
    b.on_axis(entrance, || {
        if let Some(f) = StreetFace::on_map(b) {
            way_in(&f, js::min(rail - 1.65 - f.level, 5.2));
        }
    });
}
/// How far a line `v` beside the road runs between the two side plates.
fn reach(v: f64) -> [f64; 2] {
    let (o, f) = (road(0.), road(0.));
    let at = |x: f64| (x - o.x + v * f.dz) / f.dx;
    [at(EAST - 0.3), at(WEST + 0.3)]
}
fn frame(f: &StreetFace, top: f64) {
    // Plates over the road under the ballast, seen from below.
    let (n, s) = (reach(19.), reach(-13.));
    f.quad(PANEL, [[n[0], 19., top], [n[1], 19., top], [s[1], -13., top], [s[0], -13., top]], SHADE, 2.4);
    f.quad(PANEL, [[s[0], -13., top], [s[1], -13., top], [n[1], 19., top], [n[0], 19., top]], SHADE, 2.4);
    // 두 노반의 틈으로 판의 윗면이 비친다. 위에서는 자갈로 보이게 덮는다.
    let y = top + 0.04;
    f.quad(Mat::STONE, [[n[0], 19., y], [n[1], 19., y], [s[1], -13., y], [s[0], -13., y]], 0x867c72, 2.);
    f.quad(Mat::STONE, [[s[0], -13., y], [s[1], -13., y], [n[1], 19., y], [n[0], 19., y]], 0x867c72, 2.);
    for v in js::through(-6., 6., 3.) {
        let [a, z] = reach(v);
        f.slab(PANEL, [a, z], [v - 0.12, v + 0.12], [top - 0.3, top], SEAM);
    }
    let bays = 8.;
    for i in js::range_to(0., bays) {
        // The beams follow the slant of the bridge.
        let [p, q] = ROWS.map(|v| {
            let [a, z] = reach(v);
            a + 0.5 + (z - a - 1.) * i / bays
        });
        for o in [-0.17, 0.17] {
            for [k, l] in [[p, q], [q, p]] {
                let (u, v) = if k == p { (ROWS[0], ROWS[1]) } else { (ROWS[1], ROWS[0]) };
                f.quad(PANEL, [[k + o, u, top - 0.5], [l + o, v, top - 0.5], [l + o, v, top], [k + o, u, top]], GREEN, 2.4);
            }
        }
        f.quad(PANEL, [[p - 0.2, ROWS[0], top - 0.5], [p + 0.2, ROWS[0], top - 0.5], [q + 0.2, ROWS[1], top - 0.5], [q - 0.2, ROWS[1], top - 0.5]], SHADE, 2.4);
        f.quad(PANEL, [[q - 0.2, ROWS[1], top - 0.5], [q + 0.2, ROWS[1], top - 0.5], [p + 0.2, ROWS[0], top - 0.5], [p - 0.2, ROWS[0], top - 0.5]], SHADE, 2.4);
        for (a, v, o) in [(p, ROWS[0], -1.), (q, ROWS[1], 1.)] {
            column(f, a, v, o, top);
        }
    }
    for (v, o) in [(ROWS[0], 1.), (ROWS[1], -1.)] {
        let [a, z] = reach(v);
        f.slab(PANEL, [a, z], [v - 0.18, v + 0.18], [top - 0.62, top - 0.02], GREEN);
        f.slab(PANEL, [a, z], [v - 0.3, v + 0.3], [-0.6, 0.28], 0x9b9d99);
        // In the south the passage opens to the hall.
        let from = if o < 0. { a + 17. } else { a };
        passage(f, [from, z], v + o * 2.7);
    }
    // Striped bar that warns high vehicles.
    for (from, o) in [(reach(0.)[0], 1.), (reach(0.)[1], -1.)] {
        for i in js::range(0., 22.) {
            let v = -6.6 + 0.6 * (i + 0.5);
            let a = from + (reach(v)[0] - reach(0.)[0]) + o * 1.1;
            f.box_(Mat::PAINT, a, v, js::min(4., top - 0.62), 0.16, 0.16, 0.6, if i % 2. == 0. { 0xe3b22b } else { 0x26282a });
        }
    }
}
/// Riveted column with a bracket curving over the road towards `o`.
fn column(f: &StreetFace, a: f64, v: f64, o: f64, top: f64) {
    let r = js::min(2.2, top - 1.8);
    f.slab(PANEL, [a - 0.05, a + 0.05], [v - 0.28, v + 0.28], [0., top], GREEN);
    for u in [-0.28, 0.28] {
        f.slab(PANEL, [a - 0.24, a + 0.24], [v + u - 0.03, v + u + 0.03], [0., top], GREEN);
    }
    f.box_(PANEL, a, v, 0.14, 0.62, 0.28, 0.72, SEAM);
    let n = 7.;
    let arc = |t: f64| {
        let q = t * PI / 2.;
        [v + o * (0.28 + r * (1. - js::cos(q))), top - 0.45 - r * (1. - js::sin(q))]
    };
    for i in js::range(0., n) {
        let ([u, y], [w, z]) = (arc(i / n), arc((i + 1.) / n));
        // Flange, both sides, and the web up to the corner.
        for [p, q] in [[a - 0.22, a + 0.22], [a + 0.22, a - 0.22]] {
            f.quad(PANEL, [[p, u, y], [q, u, y], [q, w, z], [p, w, z]], GREEN, 2.4);
        }
        for e in [a - 0.04, a + 0.04] {
            for [p, q, s, t] in [[u, w, y, z], [w, u, z, y]] {
                f.quad(PANEL, [[e, p, s], [e, q, t], [e, q, top - 0.4], [e, p, top - 0.4]], GREEN, 2.4);
            }
        }
    }
    f.box_(Mat::DIM, a, v + o * 0.42, 3.1, 0.3, 0.14, 0.2, 0xffb14a);
}
/// Passage of bent sheet beside the road, with posts and a strip of windows.
fn passage(f: &StreetFace, [a, z]: [f64; 2], mid: f64) {
    let (r, rise) = (1.75, 1.5);
    let n = 10.;
    let point = |i: f64| {
        let q = PI * i / n;
        [mid - r * js::cos(q), rise + r * js::sin(q)]
    };
    let m = js::max(1., js::round((z - a) / 2.));
    let l = (z - a) / m;
    let ring = |a: f64, z: f64, grow: f64, color: u32| {
        let shell = |i: f64| {
            let [v, y] = point(i);
            [mid + (v - mid) * (1. + grow), rise + (y - rise) * (1. + grow)]
        };
        for i in js::range(0., n) {
            let ([u, y], [v, w]) = (shell(i), shell(i + 1.));
            f.quad(PANEL, [[a, u, y], [z, u, y], [z, v, w], [a, v, w]], color, 2.4);
            f.quad(PANEL, [[a, v, w], [z, v, w], [z, u, y], [a, u, y]], color, 2.4);
        }
        for o in [-1., 1.] {
            let v = mid + o * r * (1. + grow);
            f.slab(PANEL, [a, z], [v - 0.02, v + 0.02], [0., rise], color);
        }
    };
    ring(a, z, 0., 0x55b853);
    for i in js::range_to(0., m) {
        let at = js::min(z - 0.06, js::max(a + 0.06, a + i * l));
        ring(at - 0.06, at + 0.06, 0.03, SEAM);
    }
    for i in js::range(0., m) {
        f.box_(Mat::DIM, a + (i + 0.5) * l, mid, rise + r - 0.08, 0.9, 0.05, 0.14, 0xf4f6ee);
    }
    f.slab(Mat::BASE, [a, z], [mid - r, mid + r], [-0.3, 0.06], 0x9d9c97);
}
/// Side of the bridge. The levels count from the rails.
fn plates(f: &StreetFace, half: f64, east: bool) {
    let b = f.b;
    let (low, high) = (-2.2, 0.95);
    for [a, z] in js::range(0., 8.).map(|i| [-half + i * half / 4., -half + (i + 1.) * half / 4.]) {
        f.slab(PANEL, [a, z], [-0.1, 0.], [low, high], GREEN);
        f.slab(PANEL, [z - 0.02, z + 0.02], [0., 0.015], [low, high], SEAM);
    }
    f.slab(PANEL, [-half, half], [0., 0.02], [-0.75, -0.72], SEAM);
    f.slab(PANEL, [-half, half], [-0.22, 0.1], [low - 0.08, low], GREEN);
    f.slab(PANEL, [-half, half], [-0.16, 0.06], [high, high + 0.06], GREEN);
    // The board points to the hall in the south: left from the east, right from the west.
    let id = if east { "namyeong-bridge-east" } else { "namyeong-bridge-west" };
    let sign = board(b, id, [1024., 700.], 0.35, |p: &Pen, w, h| {
        p.set_fill_style(css("#6f6d6b"));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css("#4f93c4"));
        p.fill_rect(w * 0.05, 0., w * 0.9, h * 0.74);
        p.set_fill_style(css("#e6eef2"));
        spaced(p, "남영역", [w / 2., h * 0.31], h * 0.3, 0.22, w * 0.84);
        spaced(p, "Namyeong Station 南營驛", [w / 2., h * 0.59], h * 0.1, 0.01, w * 0.84);
        let (x, y, o) = if east { (w * 0.1, h * 0.87, 1.) } else { (w * 0.9, h * 0.87, -1.) };
        p.fill_rect(js::min(x, x + o * w * 0.13), y - h * 0.012, w * 0.13, h * 0.024);
        p.begin_path();
        p.move_to(x - o * w * 0.03, y);
        p.line_to(x + o * w * 0.02, y - h * 0.045);
        p.line_to(x + o * w * 0.02, y + h * 0.045);
        p.fill();
    });
    let at = if east { -5.6 } else { -7.2 };
    f.box_(Mat::PAINT, at, 0.16, -0.35, 4.8, 3.28, 0.22, 0x5b5a58);
    f.sign(sign, at, 0.28, -0.35, 4.7, 3.21);
    // Headroom.
    let ring = cut_letters(b, "namyeong-headroom", [256., 256.], &[("●", 0.5, 1.2, 0., 0xd2232a)]);
    let face = cut_letters(b, "namyeong-headroom-face", [256., 256.], &[("●", 0.5, 0.92, 0., 0xf5f5f2)]);
    let text = cut_letters(b, "namyeong-headroom-text", [256., 256.], &[("3.8m", 0.5, 0.3, 0., 0x1c1e20)]);
    for (o, size) in if east { [(3.4, 1.15), (6.9, 0.85)] } else { [(3.2, 0.95), (13., 0.95)] } {
        for (key, v) in [(ring, 0.05), (face, 0.06), (text, 0.07)] {
            f.sign(key, at + o, v, -1.35, size, size);
        }
    }
    if !east {
        let high = board(b, "namyeong-headroom-board", [768., 440.], 0.3, |p: &Pen, w, h| {
            p.set_fill_style(css("#e9e9e6"));
            p.fill_rect(0., 0., w, h);
            p.set_fill_style(css("#c8282d"));
            spaced(p, "통과높이", [w / 2., h * 0.29], h * 0.36, 0.05, w * 0.9);
            spaced(p, "3.8M", [w / 2., h * 0.71], h * 0.36, 0.08, w * 0.9);
        });
        f.box_(Mat::PAINT, at + 6.9, 0.05, -0.55, 4., 2.3, 0.08, 0xd9d9d5);
        f.sign(high, at + 6.9, 0.1, -0.55, 3.96, 2.27);
    }
}
/// White front of the hall under the bridge, somebody on the pavement before it.
fn way_in(f: &StreetFace, top: f64) {
    let b = f.b;
    let half = 6.5;
    let head = 2.5;
    // Two ways in with slanting corners at the top.
    let doors = [[-1.6, 1.2], [2.6, 5.2]];
    for [a, z] in [[-half, -1.6], [1.2, 2.6], [5.2, half]] {
        panels(f, [a, z], 0., [0., 3.], [1.4, 1.2], WHITE_PLATE, 0xb9bcb8);
    }
    f.slab(PANEL, [-half, half], [-0.4, 0.], [3., top], WHITE_PLATE);
    for [a, z] in doors {
        f.doorway([a, z], -0.1, head, 0xc6cbcc);
        f.slab(f.glass(), [a, z], [-0.12, -0.08], [head, 3.], 0x9db0b3);
        for (x, o) in [(a, 1.), (z, -1.)] {
            for [p, q] in [[x, x + o * 0.75], [x + o * 0.75, x]] {
                let y = |at: f64| if at == x { head - 0.1 } else { 3. };
                f.quad(PANEL, [[p, 0.01, y(p)], [q, 0.01, y(q)], [q, 0.01, 3.], [p, 0.01, 3.]], WHITE_PLATE, 2.4);
            }
            f.rod([x, 0.04, head - 0.1], [x + o * 0.75, 0.04, 3.], 0.04, 0xc6cbcc);
        }
    }
    f.slab(Mat::BASE, [-half, half], [0., 0.03], [0., 0.12], 0x2e3133);
    // Steel-clad column and the green beam with its row of windows and the board.
    f.pole(Mat::STEEL, 0.6, 2.4, [0., top], 0.62, 0xc9cdce);
    for y in [0.12, 2.9] {
        f.pole(Mat::STEEL, 0.6, 2.4, [y - 0.03, y + 0.03], 0.635, 0x9ea4a6);
    }
    let v = 2.4;
    for y in [3.05, 3.8] {
        f.slab(PANEL, [-half, half], [v - 0.09, v + 0.09], [y - 0.07, y + 0.07], 0x79bf3f);
    }
    f.slab(f.glass(), [-half, half], [v - 0.02, v + 0.02], [3.12, 3.73], 0xb9c6c4);
    for a in js::through(-half, half, 1.3) {
        f.box_(PANEL, a, v, 3.42, 0.1, 0.62, 0.14, 0x79bf3f);
    }
    f.slab(PANEL, [-half, half], [0., v], [3.12, 3.16], 0xd9dcd8);
    let sign = entrance_board(b, "namyeong-way-in", &[("134", "#2a62b8")], ["남영", "Namyeong", "南營"], "1");
    f.box_(Mat::PAINT, 2., v + 0.18, 3.45, 5.4, 0.68, 0.14, 0x1d4f9e);
    f.sign(sign, 2., v + 0.26, 3.45, 5.2, 0.596);
    for a in js::through(-4.5, 4.5, 3.) {
        f.box_(Mat::DIM, a, 1.2, 3.1, 1.2, 0.04, 0.2, 0xf6f7f0);
        f.box_(Mat::DIM, a, 4.2, js::min(top - 0.1, 4.2), 1.2, 0.06, 0.2, 0xf6f7f0);
    }
    // Paving, red along the doors.
    f.slab(Mat::BASE, [-half, half], [0., 1.5], [-0.3, 0.015], 0x7d4a44);
    f.slab(Mat::BASE, [-half, half], [1.5, 5.], [-0.3, 0.012], 0x7a7976);
    f.box_(Mat::PAINT, -3.4, 0.03, 1.55, 0.7, 0.5, 0.02, 0xefe9dc);
    f.box_(Mat::PAINT, -4.6, 0.12, 1.3, 0.34, 0.7, 0.2, 0x2c57a8);
}
