//! Jeongok (100-2) from the road in the west, photographs 18959, 28676 and
//! 28677, and its covered stairs, 26036, 28290, 28713 and 28755.
//!
//! A folded body of beige plates on white columns over a ground floor of dark
//! brick: low on the left, rising to a point that leans out on the right, with
//! a pane of blue glass and a darker triangle that carries the name. A glass
//! tower and a covered stair follow on the right. The places of the body, the
//! tower and the feet of the three stairs are those of the outline OSM
//! 975363766. The corners of the folds are read from one photograph and scaled
//! by the columns; the back and the two stairs in the north are a guess.
use super::street_face::{StreetFace, chord, cut_letters, entrance_board};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const LIGHT: u32 = 0xd6cfc2;
const BEIGE: u32 = 0xc7bfb0;
const DARK: u32 = 0xa69c8c;
const BRICK: u32 = 0x55514e;
const PANE: u32 = 0x35638f;
const GREEN_PANE: u32 = 0x5b8284;
const SHEET: u32 = 0xdfe2e2;
const SEAM: u32 = 0xb0b5b6;
const DEEP: f64 = -15.;

fn west(t: f64) -> Frame {
    chord([8232.5, -50914.], [8246., -50884.1], t)
}
fn first(t: f64) -> Frame {
    chord([8267.8, -50860.3], [8273.4, -50862.8], t)
}
fn second(t: f64) -> Frame {
    chord([8302.2, -50932.], [8297.5, -50929.8], t)
}
fn third(t: f64) -> Frame {
    chord([8322.9, -50873.5], [8327.7, -50875.6], t)
}
/// `floor` is the level of the hall over the tracks.
pub fn jeongok_front(b: &Batch, floor: f64) {
    b.on_axis(west, || {
        if let Some(f) = StreetFace::on_map(b) {
            body(&f);
            below(&f);
            tower(&f, floor - f.level);
        }
    });
    // Foot, half width, length to the hall and the part of it in the open.
    for (axis, half, run, open, exit) in [(first as fn(f64) -> Frame, 3.05, 27., 27., "1"), (second, 2.6, 18.5, 7.5, "2"), (third, 2.6, 30., 28., "3")] {
        b.on_axis(axis, || {
            if let Some(f) = StreetFace::on_map(b) {
                stair(&f, half, [run, open], floor - f.level, exit);
            }
        });
    }
}
type Corner = [f64; 3];
/// Folded body. Corners are `[along, out, up]`.
fn body(f: &StreetFace) {
    let (a0, a1): (Corner, Corner) = ([-16.4, 0., 5.8], [-16.4, 0., 11.2]);
    let (b0, b1): (Corner, Corner) = ([-7., 0.35, 5.6], [-7.2, 0., 11.6]);
    let (c, d, e): (Corner, Corner, Corner) = ([-4.5, 0.7, 14.3], [6.5, 1.1, 16.4], [17.4, 1.7, 16.6]);
    let (g, h): (Corner, Corner) = ([13.4, 0.5, 9.6], [14.2, 0.2, 5.3]);
    // Corners of the glass and of the dark triangle.
    let (p, q, r, s): (Corner, Corner, Corner, Corner) = ([-4.4, 0.9, 13.], [2.7, 1.2, 13.9], [-1.4, 1.4, 7.3], [-5.3, 0.9, 8.]);
    let (x, y, z): (Corner, Corner, Corner) = ([4., 1.15, 13.6], [13.3, 1.2, 13.4], [7.3, 0.8, 6.9]);
    let faces: [([Corner; 4], u32); 13] = [
        ([a0, b0, b1, a1], BEIGE),
        ([b1, s, p, c], LIGHT),
        ([b0, s, b1, b1], DARK),
        ([b0, r, s, s], DARK),
        ([c, p, q, d], LIGHT),
        ([d, q, x, x], LIGHT),
        ([d, x, y, e], LIGHT),
        ([e, y, g, g], BEIGE),
        ([g, y, z, h], LIGHT),
        ([q, r, z, x], BEIGE),
        ([r, b0, h, z], LIGHT),
        ([x, z, y, y], DARK),
        ([p, s, r, q], PANE),
    ];
    for (corners, color) in faces {
        f.quad(if color == PANE { f.glass() } else { PANEL }, corners, color, 2.4);
    }
    // Horizontal seams of the plates, level across each fold.
    for (corners, color) in faces.into_iter().filter(|(_, color)| *color != PANE) {
        let low = js::min_of(corners.iter().map(|p| p[2]));
        let high = js::max_of(corners.iter().map(|p| p[2]));
        for level in js::upto(js::ceil(low / 0.6) * 0.6 + 0.01, high, 0.6) {
            let mut cut: Vec<Corner> = vec![];
            for i in 0..4 {
                let (p, q) = (corners[i], corners[(i + 1) % 4]);
                if (p[2] - level) * (q[2] - level) < 0. {
                    let t = (level - p[2]) / (q[2] - p[2]);
                    cut.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t + 0.012, level]);
                }
            }
            if let [p, q] = cut[..] {
                f.rod(p, q, 0.012, if color == DARK { 0x8b8274 } else { 0xb3ab9c });
            }
        }
    }
    // Bars of the glass.
    let mix = |p: Corner, q: Corner, t: f64| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t + 0.03, p[2] + (q[2] - p[2]) * t];
    for i in js::range_to(0., 6.) {
        let t = i / 6.;
        f.rod(mix(p, q, t), mix(s, r, t), 0.035, 0xc3ccd0);
        f.rod(mix(p, s, t), mix(q, r, t), 0.035, 0xc3ccd0);
    }
    // Roof, ends and underside back to the hall.
    let back = |p: Corner| [p[0], DEEP, p[2]];
    for (p, q) in [(a1, b1), (b1, c), (c, d), (d, e)] {
        f.quad(PANEL, [p, q, back(q), back(p)], 0xc9ccca, 2.4);
        f.quad(PANEL, [back(p), back(q), [q[0], DEEP, 5.4], [p[0], DEEP, 5.4]], BEIGE, 2.4);
    }
    f.quad(PANEL, [a0, a1, back(a1), back(a0)], BEIGE, 2.4);
    f.quad(PANEL, [e, g, back(g), back(e)], LIGHT, 2.4);
    f.quad(PANEL, [g, h, back(h), back(g)], BEIGE, 2.4);
    f.quad(PANEL, [a0, b0, back(b0), back(a0)], 0xb9b6ae, 2.4);
    f.quad(PANEL, [b0, h, back(h), back(b0)], 0xb9b6ae, 2.4);
    for (p, q) in [(-15., -12.6), (-10.9, -9.1)] {
        f.glazing([p, q], 0.3, [8.2, 9.4], [0.8, 1.2], PANE, 0xd9dcdc);
    }
    let name = cut_letters(
        f.b, "jeongok-letters", [1024., 448.], &[("전곡역", 0.34, 0.6, 0.12, 0x1f4a8c), ("Jeongok Station 全谷驛", 0.82, 0.19, 0., 0x1f4a8c)],
    );
    f.letters(name, 8.6, 1.5, 12.3, 6.6, 2.888, 0.18);
}
/// Dark brick behind white columns.
fn below(f: &StreetFace) {
    let v = -2.6;
    let (a, z) = (-15.4, 13.6);
    f.slab(PANEL, [a, z], [v - 0.3, v], [-1.2, 5.9], BRICK);
    for y in js::upto(0., 5.6, 0.3) {
        f.slab(Mat::BASE, [a, z], [v, v + 0.012], [y - 0.012, y + 0.012], 0x3f3c3a);
    }
    for x in [a, z] {
        f.slab(PANEL, [x - 0.15, x + 0.15], [DEEP, v], [-1.2, 5.9], BRICK);
    }
    f.slab(PANEL, [a, z], [DEEP, DEEP + 0.3], [-1.2, 5.9], BRICK);
    f.glazing([-10.2, -4.2], v + 0.05, [0.1, 5.4], [1.2, 1.35], PANE, 0x8f9aa0);
    f.slab(PANEL, [8., 10.6], [v, v + 0.05], [0., 2.9], 0xa9a7a0);
    f.slab(PANEL, [-0.6, 0.7], [v, v + 0.05], [0., 2.2], 0x8f9292);
    for x in [-12.8, -6.6, 2., 12.4] {
        f.pole(PANEL, x, -0.5, [-0.8, 5.9], 0.5, 0xe6e6e2);
    }
    let worn = f.worn();
    f.pave(worn, [-18., 24.], [v, 3.4], 0xaaa69d, 2.4, 0.01);
}
/// Stairwell of glass between the body and the covered stair.
fn tower(f: &StreetFace, floor: f64) {
    let (a, z, u, v, top) = (15.2, 21., -15.4, -8.8, floor + 4.4);
    for y in js::range_to(0., 5.) {
        let y = -0.3 + (top + 0.3) * y / 5.;
        f.slab(Mat::PAINT, [a, z], [v, v + 0.07], [y - 0.06, y + 0.06], 0xd5d9d9);
        for x in [a, z] {
            f.slab(Mat::PAINT, [x - 0.05, x + 0.05], [u, v], [y - 0.06, y + 0.06], 0xd5d9d9);
        }
    }
    f.glazing([a, z], v, [-0.3, top], [1.45, 2.4], GREEN_PANE, 0xd5d9d9);
    for x in [a, z] {
        f.slab(f.glass(), [x - 0.03, x + 0.03], [u, v], [-0.3, top], GREEN_PANE);
    }
    f.slab(PANEL, [a - 0.3, z + 0.3], [u, v + 0.4], [top, top + 0.5], SHEET);
    f.slab(PANEL, [a, z], [u, v - 0.1], [floor - 0.4, floor], 0xb7b9b6);
}
/// Covered stair rising from a white portal towards the hall.
fn stair(f: &StreetFace, half: f64, [run, open]: [f64; 2], floor: f64, exit: &str) {
    let b = f.b;
    let gate = 2.4;
    let y = |v: f64| js::max(0., -v - gate) / (run - gate) * floor;
    let n = js::max(1., js::ceil((open - gate) / 3.));
    let at = |i: f64| -gate - (open - gate) * i / n;
    for i in js::range(0., n) {
        let (u, v) = (at(i), at(i + 1.));
        let quad = |x: f64, low: [f64; 2], high: [f64; 2], key: Mat, color: u32| {
            f.quad(key, [[x, u, low[0]], [x, v, low[1]], [x, v, high[1]], [x, u, high[0]]], color, 2.4);
        };
        for x in [-half, half] {
            // Walls stand on the ground until people fit below them.
            let foot = |v: f64| if y(v) < 2.6 { js::min(f.ground(x, v), 0.) - 0.6 } else { y(v) - 0.9 };
            let step = |v: f64, o: f64| y(v) + o;
            let feet = if y(v) < 2.6 { [foot(u), foot(v)] } else { [step(u, -0.9), step(v, -0.9)] };
            quad(x, feet, [step(u, 1.), step(v, 1.)], PANEL, SHEET);
            quad(x, [step(u, 1.), step(v, 1.)], [step(u, 2.3), step(v, 2.3)], f.glass(), GREEN_PANE);
            quad(x, [step(u, 2.3), step(v, 2.3)], [step(u, 3.3), step(v, 3.3)], PANEL, SHEET);
            for o in [0., 0.5] {
                let w = u + (v - u) * o;
                f.rod([x, w, step(w, 1.)], [x, w, step(w, 2.3)], 0.05, SHEET);
                f.rod([x * 1.004, w, step(w, -0.8)], [x * 1.004, w, step(w, 1.)], 0.014, SEAM);
            }
        }
        for (o, color) in [(-0.9, 0xb9bcba), (3.3, 0xc3c7c8)] {
            f.quad(PANEL, [[-half, u, y(u) + o], [half, u, y(u) + o], [half, v, y(v) + o], [-half, v, y(v) + o]], color, 2.4);
        }
        f.quad(PANEL, [[-half, u, y(u) + 3.1], [half, u, y(u) + 3.1], [half, v, y(v) + 3.1], [-half, v, y(v) + 3.1]], 0xd9dad6, 2.4);
    }
    // Steps on one side and a moving stair on the other.
    let count = js::floor(y(-open) / 0.17);
    for i in js::range(0., count) {
        let v = -gate - (i + 0.5) * 0.17 / floor * (run - gate);
        f.box_(Mat::BASE, -half / 2., v, y(v) - 0.02, half - 0.5, 0.17, 0.4, 0xb4b1a9);
        f.box_(Mat::BASE, half / 2., v, y(v) - 0.02, half - 0.9, 0.17, 0.4, 0x4a4d4f);
    }
    for x in [0.25, half - 0.3] {
        f.quad(Mat::STEEL, [[x, -gate, 0.], [x, -open, y(-open)], [x, -open, y(-open) + 0.95], [x, -gate, 0.95]], 0x59605f, 2.4);
        f.rod([x, -gate, 1.], [x, -open, y(-open) + 1.], 0.045, 0x232526);
    }
    for x in [-half + 0.25, -0.2] {
        f.rod([x, -gate, 0.95], [x, -open, y(-open) + 0.95], 0.03, 0xc6cac9);
    }
    for i in js::range(0., 3.) {
        f.pole(Mat::STEEL, 0.45 + i * 0.75, 0.2, [0., 1.], 0.06, 0xc3c8c8);
    }
    // White portal with the board.
    let edge = half + 0.35;
    for s in [-1., 1.] {
        let [p, q] = [s * edge, s * (edge - 0.85)];
        f.slab(PANEL, [js::min(p, q), js::max(p, q)], [-gate, 0.1], [-0.6, 3.3], SHEET);
        for y in [1.1, 2.2] {
            f.slab(Mat::BASE, [js::min(p, q), js::max(p, q)], [0.1, 0.112], [y - 0.01, y + 0.01], SEAM);
        }
    }
    f.slab(PANEL, [-edge, edge], [-gate, 0.1], [3.25, 4.35], SHEET);
    f.slab(PANEL, [-edge - 0.15, edge + 0.15], [-gate - 0.6, 0.45], [4.35, 4.6], SHEET);
    f.slab(Mat::LAMP, [-0.9, 0.9], [-1.4, -1.1], [3.22, 3.25], 0xf4efdf);
    let w = 2. * edge - 0.3;
    let sign = entrance_board(b, &format!("jeongok-way-in-{exit}"), &[("100", "#2a62b8")], ["전곡", "Jeongok", "全谷"], exit);
    f.box_(Mat::PAINT, 0., 0.14, 3.75, w, 0.72, 0.1, 0x1b2f6e);
    f.sign(sign, 0., 0.2, 3.75, w - 0.2, js::min(0.68, (w - 0.2) * 176. / 1536.));
    let worn = f.worn();
    f.pave(worn, [-edge, edge], [-gate, 4.], 0xaaa69d, 2.4, 0.01);
}
