//! Osan College (P159) from its square in the east, photographs 24082
//! (undated), 18868 (2017) and 31592 (night).
//!
//! A portal of pale panels in a grid frame, a wing of glass over blank tiles
//! on its right and a footbridge under hooped sheets on its left. Plan: OSM
//! 624401435 (only 24 m of the hall reach the square) and 521771193 (bridge).
//! Heights are scaled by the door and are estimates.
use super::street_face::{StreetFace, entrance_board, panels};
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

/// 정차점에서 신창 쪽으로 잰 정면의 가운데.
pub const MIDDLE: f64 = -9.;
const PANEL: Mat = mat("front-panel");
const STONE: u32 = 0xc5c1b8;
const FRAME: u32 = 0xd6d3cb;
const GLASS: u32 = 0x4f7674;
const WHITE_TILE: u32 = 0xdadbd7;

/// `v` = 0 is the wall of the hall, `floor` the hall above the square. The
/// block before it is 23 m wide and `deep` deep.
pub fn osandae_front(f: &StreetFace, deep: f64, floor: f64) {
    let b = f.b;
    let (low, door) = (-1.2, 0.75);
    let (portal, wing) = ([-11.5, 0.5], [0.5, 11.5]);
    let top = 13.2;
    let eave = 10.6;
    // Bodies.
    f.slab(PANEL, portal, [-0.5, deep - 1.4], [low, top - 0.6], STONE);
    f.slab(PANEL, wing, [-0.5, deep - 1.7], [low, eave - 0.6], WHITE_TILE);
    // Portal: outer frame of two uprights and a deep head, divided in fields.
    let face = deep;
    for [a, z] in [[portal[0], portal[0] + 2.], [portal[1] - 2.3, portal[1]]] {
        f.slab(PANEL, [a, z], [deep - 1.5, face], [low, top], STONE);
        for y in js::through(door, top, 2.05) {
            f.slab(PANEL, [a - 0.05, z + 0.05], [face, face + 0.2], [y - 0.13, y + 0.13], FRAME);
        }
        for x in [a + 0.1, z - 0.1] {
            f.slab(PANEL, [x - 0.14, x + 0.14], [face, face + 0.24], [low, top], FRAME);
        }
    }
    let inner = [portal[0] + 2., portal[1] - 2.3];
    f.slab(PANEL, inner, [deep - 1.5, face], [10.6, top], STONE);
    for i in js::range_to(0., 5.) {
        let a = portal[0] + (portal[1] - portal[0]) * i / 5.;
        f.slab(PANEL, [a - 0.12, a + 0.12], [face, face + 0.24], [10.9, top + 0.1], FRAME);
    }
    f.slab(PANEL, [portal[0] - 0.1, portal[1] + 0.1], [face, face + 0.26], [top - 0.25, top + 0.1], FRAME);
    f.slab(PANEL, inner, [face, face + 0.2], [10.5, 10.8], FRAME);
    f.slab(Mat::CEMENT, portal, [-0.5, face], [top - 0.1, top], 0x9c9c98);
    // Glass between the uprights with ledges and a pair of thin mullions.
    let back = face - 0.9;
    f.slab(Mat::STEEL, inner, [back - 0.1, back], [4.6, 10.6], GLASS);
    for y in js::through(5.6, 10.6, 1.22) {
        f.slab(PANEL, inner, [back, back + 0.42], [y - 0.09, y + 0.09], FRAME);
    }
    let mid = (inner[0] + inner[1]) / 2.;
    for a in [mid - 1.05, mid + 0.05] {
        f.slab(PANEL, [a - 0.17, a + 0.17], [back, back + 0.6], [4.6, 10.6], FRAME);
    }
    for a in [inner[0] + 1.9, inner[1] - 1.7] {
        f.slab(Mat::STEEL, [a - 0.04, a + 0.04], [back, back + 0.08], [4.6, 10.6], 0x8d9896);
    }
    // Canopy with the blue board and round lamps below.
    f.slab(PANEL, [inner[0] - 0.4, inner[1] + 0.3], [back - 0.2, face + 1.5], [3.95, 5.], 0xe2e4e3);
    let board = entrance_board(b, "osandae-way-in", &[("P159", "#2a62b8")], ["오산대", "Osan College", "烏山大"], "1");
    f.sign(board, mid, face + 1.52, 4.5, 7.4, 0.85);
    for i in js::range(0., 5.) {
        f.pole(Mat::LAMP, inner[0] + 0.5 + i * 1.7, face + 0.7, [3.9, 3.95], 0.16, 0xfff3da);
    }
    // Open way in with the lit stairwell, glass on its right.
    f.slab(Mat::STEEL, inner, [back - 5., back - 4.9], [low, 4.], 0xb9bdba);
    f.slab(Mat::GRANITE, inner, [back - 5., face], [door - 0.3, door], 0xa6a49d);
    f.slab(PANEL, [inner[0], inner[0] + 0.12], [back - 5., back], [door, 4.], 0xe5e6e2);
    f.slab(Mat::DIM, [inner[0] + 0.4, inner[1] - 0.4], [back - 4., back - 3.8], [3.8, 3.86], 0xf6f0de);
    f.pole(PANEL, mid + 0.6, back - 0.1, [door, 4.], 0.3, 0xdcdeda);
    f.glazing([mid + 0.9, inner[1]], back, [door, 3.95], [2.4, 0.8], GLASS, 0xb3bab8);
    let n = 14.;
    for i in js::range(0., n) {
        f.slab(Mat::GRANITE, [inner[0] + 0.3, mid + 0.2], [back - 5. + i * 0.3, back - 4.7 + i * 0.3], [door, door + (n - i) * 0.17], 0xaeaca5);
    }
    // Five wide steps with rails.
    for i in js::range(0., 5.) {
        let y = door - 0.15 * i;
        f.slab(Mat::GRANITE, [portal[0] - 0.6 - 0.3 * i, portal[1] + 0.6 + 0.3 * i], [face - 0.2, face + 1.7 + 0.34 * i], [low, y], if i % 2. == 0. { 0xaaa8a1 } else { 0xa19f98 });
    }
    for a in [portal[0] - 1.2, portal[0] - 0.2] {
        for h in [0.5, 0.95] {
            f.rod([a, face + 0.2, door + h], [a, face + 1.7, door + h], 0.03, 0xc3c8c8);
            f.rod([a, face + 1.7, door + h], [a, face + 3.6, h], 0.03, 0xc3c8c8);
        }
        for (v, y) in [(face + 0.2, door), (face + 1.7, door), (face + 3.6, 0.)] {
            f.pole(Mat::STEEL, a, v, [y, y + 0.95], 0.03, 0xc3c8c8);
        }
    }
    // Wing: white base in large tiles, a grey band, glass with four ledges.
    let front = deep - 0.3;
    panels(f, wing, front, [low, 2.5], [1.55, 1.2], WHITE_TILE, 0xa7a9a5);
    f.slab(PANEL, wing, [front - 0.5, front - 0.12], [2.5, 4.3], 0xaaa49b);
    f.slab(Mat::STEEL, wing, [front - 0.5, front - 0.2], [4.3, 9.3], GLASS);
    for y in [4.4, 5.7, 7., 8.3] {
        f.slab(PANEL, [wing[0], wing[1] + 0.35], [front - 0.3, front + 0.3], [y - 0.11, y + 0.11], 0xdfe0dc);
    }
    for i in js::range_to(1., 5.) {
        let a = wing[0] + (wing[1] - wing[0]) * i / 6.;
        f.slab(Mat::STEEL, [a - 0.035, a + 0.035], [front - 0.2, front - 0.1], [4.3, 9.3], 0x8d9896);
    }
    f.slab(PANEL, [wing[0], wing[1] + 0.5], [front - 1., front + 0.45], [9.3, eave], 0xdfe1df);
    f.slab(Mat::CEMENT, wing, [-0.5, front], [eave - 0.15, eave], 0x9c9c98);
    // The glass turns the corner.
    let [side, end] = [wing[1], 5.];
    f.slab(Mat::STEEL, [side - 0.1, side + 0.02], [front - end, front - 0.2], [4.3, 9.3], GLASS);
    for y in [4.4, 5.7, 7., 8.3] {
        f.slab(PANEL, [side, side + 0.35], [front - end, front + 0.3], [y - 0.11, y + 0.11], 0xdfe0dc);
    }
    f.slab(PANEL, [side, side + 0.5], [-0.5, front + 0.45], [9.3, eave], 0xdfe1df);
    // Name on the roof of the portal.
    let name = super::street_face::poster(b, "osandae-roof", [1024., 512.], "#5d86c4", "#ffffff", &[("오산대역", 0.38, 0.4), ("Osan College Station 烏山大驛", 0.78, 0.15)]);
    f.box_(Mat::PAINT, mid + 0.6, face - 0.5, top + 1.5, 5.2, 2.6, 0.7, 0x3a63a8);
    f.sign(name, mid + 0.6, face - 0.14, top + 1.5, 5., 2.45);
    square(f, deep);
    footbridge(f, floor);
}

/// Pale paving with a grid of grey bands, twin-globe lamps and trees.
fn square(f: &StreetFace, deep: f64) {
    let worn = f.worn();
    let (a, z, u, v) = (-34., 30., deep + 0.2, deep + 46.);
    f.pave(worn, [a, z], [u, v], 0xd4d1c9, 3., 0.);
    for x in js::through(a + 4., z - 2., 7.) {
        f.pave(Mat::PAINT, [x, x + 0.6], [u + 3., v], 0xa39f97, 2., 0.012);
    }
    for y in js::through(u + 7., v - 2., 7.) {
        f.pave(Mat::PAINT, [a, z], [y, y + 0.6], 0xa39f97, 2., 0.014);
    }
    for (x, y) in [(6., deep + 9.), (-14., deep + 16.), (16., deep + 24.), (-20., deep + 34.)] {
        if !f.free(x, y, 1.) {
            continue;
        }
        let g = f.ground(x, y);
        f.pole(Mat::PAINT, x, y, [g, g + 0.7], 0.13, 0x6f7472);
        f.pole(Mat::PAINT, x, y, [g + 0.7, g + 3.7], 0.06, 0x7d8280);
        for s in [-1., 1.] {
            f.rod([x, y, g + 3.6], [x + s * 0.5, y, g + 3.75], 0.03, 0x7d8280);
            f.pole(Mat::DIM, x + s * 0.5, y, [g + 3.78, g + 4.08], 0.19, 0xeceadf);
            f.pole(Mat::PAINT, x + s * 0.5, y, [g + 4.08, g + 4.14], 0.21, 0x6f7472);
        }
    }
}

/// Covered bridge that leaves the portal on the left and turns to the street.
fn footbridge(f: &StreetFace, floor: f64) {
    let line = [[-11.4, 8.5], [-30., 8.], [-37.5, 9.4], [-44., 14.], [-52., 28.], [-56.5, 41.], [-58., 60.], [-58.5, 84.]];
    let half = 1.7;
    // Unit normal at every corner of the line.
    let side = |i: usize| {
        let (p, q) = (line[i.saturating_sub(1)], line[(i + 1).min(line.len() - 1)]);
        let (u, w) = (q[0] - p[0], q[1] - p[1]);
        let l = js::hypot(&[u, w]);
        [-w / l, u / l]
    };
    let ring = |i: usize, k: f64, j: f64| {
        let ([p, q], [n, m]) = (
            [
                if i + 1 < line.len() { line[i][0] + (line[i + 1][0] - line[i][0]) * k } else { line[i][0] },
                if i + 1 < line.len() { line[i][1] + (line[i + 1][1] - line[i][1]) * k } else { line[i][1] },
            ],
            side(i),
        );
        let next = side((i + 1).min(line.len() - 1));
        let n = [n + (next[0] - n) * k, m + (next[1] - m) * k];
        // From the left rail over the crown to the right rail.
        let t = PI * j / 8.;
        let (o, h) = (-half * js::cos(t), 1.5 + 1.25 * js::sin(t));
        [p + n[0] * o, q + n[1] * o, floor + h]
    };
    let foot = |p: [f64; 3], y: f64| [p[0], p[1], floor + y];
    for i in 0..line.len() - 1 {
        let l = js::hypot(&[line[i + 1][0] - line[i][0], line[i + 1][1] - line[i][1]]);
        let n = js::max(1., js::round(l / 2.));
        for k in js::range(0., n) {
            let (s, e) = (k / n, (k + 1.) / n);
            let (a, z) = ([ring(i, s, 0.), ring(i, s, 8.)], [ring(i, e, 0.), ring(i, e, 8.)]);
            // Deck, its sides and the parapets.
            for (y, color) in [(0.02, 0x8d8f8c), (-0.75, 0x9fa3a1)] {
                f.quad(Mat::CEMENT, [foot(a[0], y), foot(a[1], y), foot(z[1], y), foot(z[0], y)], color, 2.);
            }
            for o in [0, 1] {
                f.quad(PANEL, [foot(a[o], -0.75), foot(z[o], -0.75), foot(z[o], 0.1), foot(a[o], 0.1)], 0xd0d3d1, 2.);
                for y in [0.35, 0.6, 0.85, 1.1, 1.5] {
                    f.rod(foot(a[o], y), foot(z[o], y), 0.025, 0xb9c0c0);
                }
                f.rod(foot(a[o], 0.), foot(a[o], 1.5), 0.045, 0xb9c0c0);
            }
            for j in js::range(0., 8.) {
                f.rod(ring(i, s, j), ring(i, s, j + 1.), 0.05, 0xc7cdcd);
                f.quad(Mat::GLASS, [ring(i, s, j), ring(i, e, j), ring(i, e, j + 1.), ring(i, s, j + 1.)], 0x9db0b6, 1.);
            }
        }
    }
    for i in [1, 3, 5, 6, 7] {
        let [a, v] = line[i];
        if f.free(a, v, 1.6) {
            f.pole(PANEL, a, v, [f.ground(a, v) - 0.5, floor - 1.2], 0.5, 0xc9cbc7);
            f.slab(PANEL, [a - 1.3, a + 1.3], [v - 0.6, v + 0.6], [floor - 1.2, floor - 0.75], 0xc9cbc7);
        }
    }
    // Stairs at the far end, away from the station.
    let [a, v] = line[line.len() - 1];
    let ground = f.ground(a - 14., v);
    let n = js::ceil((floor - ground) / 0.17);
    for i in js::range(0., n) {
        let x = a - 1.7 - 13. * i / n;
        let y = floor - (floor - ground) * (i + 1.) / n;
        f.slab(Mat::CEMENT, [x - 13. / n, x + 0.02], [v - 1.6, v + 1.2], [y - 0.35, y], 0xaaaaa4);
    }
    for o in [-1.6, 1.2] {
        for h in [-0.3, 0.6, 1.1] {
            f.rod([a - 1.7, v + o, floor + h], [a - 14.7, v + o, ground + h], if h < 0. { 0.14 } else { 0.03 }, 0xc7cdcd);
        }
    }
}
