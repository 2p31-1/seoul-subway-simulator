//! Pyeongtaek Jije (P164) from the street in the east, photographs 24647
//! (March 2024) and 29004 (undated).
//!
//! A deep white hood runs up the left end and over the top. Behind it stands a
//! pink stone wall with a raked window, above a low white base; the way in is
//! under the name at the right. The wall is 37 m long on the map (OSM
//! 395264021). Heights are scaled by the doors and are estimates.
use super::street_face::{StreetFace, cut_letters, entrance_board, panels, poster};
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::pine::pine;

const PANEL: Mat = mat("front-panel");
const WHITE_PLATE: u32 = 0xdfe3e2;
const JOINT: u32 = 0xa9afaf;
const STONE: u32 = 0xcdb9a4;
const GLASS: u32 = 0x6f8c9b;

/// `half` is half the length of the hall and `top` its roof above the paving.
pub fn jije_front(f: &StreetFace, half: f64, top: f64) {
    let b = f.b;
    let low = -1.2;
    let (left, right) = (-half, -half + 37.5);
    let hood = 3.4;
    let sill = 4.7;
    let head = top - 0.9;
    // Hood: the upright at the left and the slab on top, lined with plates.
    panels(f, [left, left + 2.6], hood, [low, top], [1.3, 1.25], WHITE_PLATE, JOINT);
    f.slab(PANEL, [left, left + 2.6], [-0.2, hood - 0.4], [low, top], WHITE_PLATE);
    f.slab(PANEL, [left, right], [-0.2, hood], [head, top], WHITE_PLATE);
    for a in js::upto(left + 1.5, right, 1.5) {
        f.slab(Mat::BASE, [a - 0.015, a + 0.015], [hood, hood + 0.012], [head, top], JOINT);
        f.slab(Mat::BASE, [a - 0.015, a + 0.015], [0.2, hood], [head - 0.012, head], JOINT);
    }
    // Stone wall in courses.
    let wall = [left + 2.6, right];
    f.slab(PANEL, wall, [-0.3, 0.1], [sill, head], STONE);
    for y in js::upto(sill + 1.1, head, 1.1) {
        f.slab(Mat::BASE, wall, [0.1, 0.112], [y - 0.015, y + 0.015], 0xa8967f);
    }
    // Window: raked at both ends, the lower edge the longer one on the left.
    let (y0, y1) = (sill + 0.35, head - 2.1);
    let (p0, p1) = (wall[0] + 4.2, wall[0] + 6.2);
    let (q0, q1) = (wall[0] + 24.2, wall[0] + 26.);
    let edge = |y: f64| {
        let t = (y - y0) / (y1 - y0);
        [p0 + (p1 - p0) * t, q0 + (q1 - q0) * t]
    };
    f.quad(f.glass(), [[p0, 0.13, y0], [q0, 0.13, y0], [q1, 0.13, y1], [p1, 0.13, y1]], GLASS, 4.);
    for i in js::range_to(0., 6.) {
        let y = y0 + (y1 - y0) * i / 6.;
        let [a, z] = edge(y);
        f.rod([a, 0.17, y], [z, 0.17, y], 0.035, 0xc9d1d2);
    }
    for i in js::range_to(0., 16.) {
        let a = p0 + (q1 - p0) * i / 16.;
        // Mullions stand upright and stop at the raked ends.
        let from = if a > q0 { y0 + (y1 - y0) * (a - q0) / (q1 - q0) } else { y0 };
        let to = if a < p1 { y0 + (y1 - y0) * (a - p0) / (p1 - p0) } else { y1 };
        if to - from > 0.3 {
            f.rod([a, 0.17, from], [a, 0.17, to], if i % 4. == 0. { 0.07 } else { 0.03 }, 0xc9d1d2);
        }
    }
    for (p, q) in [(p0, p1), (q0, q1)] {
        f.rod([p, 0.17, y0], [q, 0.17, y1], 0.06, 0xc9d1d2);
    }
    // Name on the stone, right of the window.
    let name = cut_letters(b, "jije-front-name", [1024., 320.], &[("평택지제역", 0.36, 0.52, 0.04, 0x24407c), ("Pyeongtaekjije Station", 0.84, 0.2, 0., 0x24407c)]);
    f.letters(name, (q1 + right) / 2. + 0.2, 0.3, sill + 2.5, 6., 1.875, 0.14);
    // Base: sloping ledge, plates, a square way to the car park.
    let gate = [right - 7.6, right - 0.5];
    let side = [left + 6.6, left + 9.6];
    let base = 1.3;
    for [a, z] in [[left + 2.6, side[0]], [side[1], gate[0]]] {
        panels(f, [a, z], base, [low, sill - 0.5], [1.9, 1.05], 0xd9dbd8, JOINT);
        f.slab(PANEL, [a, z], [-0.2, base - 0.4], [low, sill - 0.5], 0xd9dbd8);
    }
    panels(f, side, base, [2.9, sill - 0.5], [1.9, 1.05], 0xd9dbd8, JOINT);
    f.slab(Mat::STEEL, side, [-0.1, 0.], [low, 2.9], 0x2a2f32);
    for a in [side[0] - 0.12, side[1] + 0.12] {
        f.slab(PANEL, [a - 0.12, a + 0.12], [0., base + 0.12], [low, 3.05], 0xf0f1ef);
    }
    f.slab(PANEL, [side[0] - 0.24, side[1] + 0.24], [0., base + 0.12], [2.85, 3.1], 0xf0f1ef);
    let (u, v) = (base + 0.35, 0.1);
    f.quad(PANEL, [[left + 2.6, u, sill - 0.5], [gate[0], u, sill - 0.5], [gate[0], v, sill], [left + 2.6, v, sill]], 0xe6e8e6, 2.4);
    f.slab(PANEL, [left + 2.6, gate[0]], [0., u], [sill - 0.62, sill - 0.5], 0xe6e8e6);
    // Way in: white frame, glass in a grid over the doors, blue board.
    for a in [gate[0], gate[1]] {
        f.slab(PANEL, [a - 0.45, a + 0.45], [-0.2, base + 0.5], [low, sill], 0xe9ebe9);
    }
    f.slab(PANEL, [gate[0] - 0.45, gate[1] + 0.45], [-0.2, base + 0.5], [sill - 0.35, sill], 0xe9ebe9);
    let inner = [gate[0] + 0.45, gate[1] - 0.45];
    f.glazing(inner, 0.3, [2.6, sill - 0.35], [1.2, 0.8], GLASS, 0xb9c1c2);
    let mid = (inner[0] + inner[1]) / 2.;
    f.doorway([mid - 0.4, inner[1]], 0.3, 2.6, 0xb9c1c2);
    f.glazing([inner[0], mid - 0.4], 0.3, [0., 2.6], [1.2, 1.3], GLASS, 0xb9c1c2);
    let board = entrance_board(b, "jije-way-in", &[("1", "#2a62b8")], ["평택지제", "Pyeongtaekjije", "平澤芝制"], "1");
    f.box_(Mat::PAINT, mid, base + 0.42, sill - 0.75, 5.7, 0.7, 0.14, 0x1d4f9e);
    f.sign(board, mid, base + 0.5, sill - 0.75, 5.6, 0.64);
    // Board on legs over the roof.
    let roof = poster(b, "jije-roof", [1024., 512.], "#34538f", "#ffffff", &[("평택지제역", 0.36, 0.36), ("Pyeongtaekjije Station", 0.76, 0.15)]);
    let at = left + 21.5;
    for a in [at - 1.7, at + 1.7] {
        f.pole(Mat::STEEL, a, 1.6, [top, top + 1.2], 0.09, 0x8b9295);
    }
    f.box_(Mat::PAINT, at, 1.6, top + 2.6, 5.9, 3., 0.5, 0xc4c9cb);
    f.sign(roof, at, 1.87, top + 2.8, 5.4, 2.5);
    forecourt(f, [left, right]);
}

/// Pavement with cycles, the turning yard for buses and taxis behind its row
/// of orange posts, and pines at the right (24647). Distances are estimates.
fn forecourt(f: &StreetFace, [left, right]: [f64; 2]) {
    let b = f.b;
    let worn = f.worn();
    let (kerb, far) = (8.6, 33.);
    f.pave(worn, [left, right + 9.], [0.2, kerb], 0xb9b6ae, 3., 0.);
    f.pave(worn, [left - 4., right + 2.], [kerb, far], 0x66686a, 4., -0.06);
    // Kerb and the yellow line along it.
    for a in js::upto(left - 4., right + 2., 2.) {
        let y = f.ground(a + 1., kerb);
        if f.free(a + 1., kerb, 1.9) {
            f.box_(Mat::GRANITE, a + 1., kerb, y - 0.04, 2., 0.16, 0.2, 0xb4b2ab);
        }
    }
    f.pave(Mat::PAINT, [left - 4., right + 2.], [kerb + 0.5, kerb + 0.65], 0xd2a63c, 2., -0.045);
    // Lane round the yard.
    let (u, v, r) = ((left + right) / 2., (kerb + far) / 2., 7.);
    let n = 48.;
    for i in js::range(0., n) {
        let at = |i: f64, r: f64| {
            let t = 2. * PI * i / n;
            let (p, q) = (u + 1.7 * r * js::cos(t), v + r * js::sin(t));
            [p, q, f.ground(p, q) - 0.045]
        };
        let m = at(i + 0.5, r);
        if i % 3. < 2. && f.free(m[0], m[1], 1.9) {
            f.quad(Mat::PAINT, [at(i, r), at(i + 1., r), at(i + 1., r + 0.14), at(i, r + 0.14)], 0xe2e2dc, 2.);
        }
    }
    for a in js::upto(left + 1., right - 9., 2.6) {
        let y = f.ground(a, kerb + 0.9);
        if !f.free(a, kerb + 0.9, 0.6) {
            continue;
        }
        f.pole(Mat::PAINT, a, kerb + 0.9, [y, y + 0.75], 0.045, 0xd9582b);
        f.pole(Mat::PAINT, a, kerb + 0.9, [y + 0.5, y + 0.6], 0.05, 0xf0efe8);
        f.pole(Mat::BASE, a, kerb + 0.9, [y, y + 0.05], 0.12, 0x2b2c2d);
    }
    cycles(f, [left + 11., right - 9.5], 4.4);
    let rng = random(164.);
    for (a, v, h) in [(right + 5.5, 6., 7.5), (right + 8.5, 11., 9.), (right + 4.5, 15., 6.5), (right + 9., 18., 8.)] {
        if f.free(a, v, 1.6) {
            let p = f.at(a, v, f.ground(a, v));
            pine(b, p.x, p.y, p.z, h, &rng);
        }
    }
}
/// Cycles side by side at a rail.
fn cycles(f: &StreetFace, [a, z]: [f64; 2], v: f64) {
    let y = f.ground((a + z) / 2., v);
    f.rod([a, v, y + 0.55], [z, v, y + 0.55], 0.03, 0xb9bec0);
    let rng = random(1640.);
    for x in js::upto(a + 0.3, z, 0.62) {
        let gap = rng.next();
        if gap < 0.2 {
            continue;
        }
        let paint = [0x2e3a45, 0x8f2f2c, 0xc9cccc, 0x35586f, 0x3b3c3d][(rng.next() * 5.) as usize];
        let y = f.ground(x, v + 0.6);
        let (back, front) = (v + 1.25, v + 0.2);
        for w in [back, front] {
            for i in js::range(0., 10.) {
                let at = |i: f64| [x, w + 0.33 * js::cos(i * PI / 5.), y + 0.34 + 0.33 * js::sin(i * PI / 5.)];
                f.rod(at(i), at(i + 1.), 0.018, 0x26282a);
            }
        }
        f.rod([x, back, y + 0.34], [x, v + 0.8, y + 0.36], 0.018, paint);
        f.rod([x, v + 0.8, y + 0.36], [x, v + 0.92, y + 0.88], 0.018, paint);
        f.rod([x, v + 0.8, y + 0.36], [x, v + 0.36, y + 0.78], 0.02, paint);
        f.rod([x, v + 0.9, y + 0.76], [x, v + 0.34, y + 0.82], 0.018, paint);
        f.rod([x, front, y + 0.34], [x, v + 0.36, y + 1.], 0.018, paint);
        f.rod([x - 0.26, v + 0.4, y + 1.], [x + 0.26, v + 0.4, y + 1.], 0.015, 0x9ba0a2);
        f.box_(Mat::BASE, x, v + 0.93, y + 0.92, 0.14, 0.07, 0.26, 0x222324);
    }
}
