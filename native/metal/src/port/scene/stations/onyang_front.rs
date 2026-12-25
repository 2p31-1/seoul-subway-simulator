//! Onyangoncheon (P176) from its squares, photographs 19101, 26672, 27007 and
//! 28274.
//!
//! A white rounded parapet, a band of windows and an open lattice of tubes
//! under the white eave run along the whole station. Below them the square has
//! two open bays with a road, then the glazed first floor over dark stone, a
//! green lift tower, and way in 1 in a recess under a slanting glass canopy
//! that ends at a dark wall. The plan is OSM 474745255, the paving of the
//! square 475997344 and way in 1 node 3406658057. The lengths are counted in
//! ribs of 8 m; the bays to the right of the dark wall and the whole side in the
//! south, of which there is no photograph, are a guess.
use super::street_face::{StreetFace, chord, cut_letters, entrance_board, panels};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::platform_finish::ROOF_DECK;

const PANEL: Mat = mat("front-panel");
const WHITE_SHEET: u32 = 0xdfe2e2;
const SEAM: u32 = 0xa9aeb0;
const TUBE_GREY: u32 = 0xb4bdb8;
const STONE: u32 = 0x3b4044;
const CONCRETE: u32 = 0xb9b3a4;
const GREEN_GLASS: u32 = 0x2f6f62;
const PANE: u32 = 0x3f5d66;
const HALF: f64 = 108.;
/// Way in 1 of the map, and the edge of the building at the road.
const DOOR: f64 = -8.2;
const EDGE: f64 = -34.;

fn north(t: f64) -> Frame {
    chord([2343., 87180.2], [2131.3, 87136.8], t)
}
fn south(t: f64) -> Frame {
    chord([2122.8, 87179.], [2334.4, 87222.4], t)
}
/// `rail` is the level of the rails at the platforms.
pub fn onyang_front(b: &Batch, rail: f64) {
    // The platform in the south is narrower here than on the map.
    for (axis, back) in [(north as fn(f64) -> Frame, 0.), (south, -2.2)] {
        b.on_axis(axis, || {
            let Some(f) = StreetFace::on_map(b) else { return };
            let deck = rail - f.level;
            if deck < 5. {
                return;
            }
            if let Some(mut upper) = StreetFace::on_map(b) {
                upper.level = rail;
                storey(&upper, back);
                if back == 0. {
                    name(&upper);
                }
            }
            if back == 0. {
                square(&f);
                building(&f, deck - 1.3);
                wing(&f, deck - 1.3);
            } else {
                rear(&f, deck - 1.3, back);
            }
        });
    }
}
/// Everything from the deck up, counted from the rails.
fn storey(f: &StreetFace, o: f64) {
    let strip = |key: Mat, points: &[[f64; 2]], color: u32| {
        for p in points.windows(2) {
            let ([u, y], [v, z]) = (p[0], p[1]);
            f.quad(key, [[-HALF, o + u, y], [HALF, o + u, y], [HALF, o + v, z], [-HALF, o + v, z]], color, 2.4);
        }
    };
    f.slab(PANEL, [-HALF, HALF], [o - 2.4, o - 0.35], [-2.35, -1.25], CONCRETE);
    // Rounded parapet of sheet with joints.
    let bow = [[-0.3, -1.3], [0.35, -1.15], [0.72, -0.6], [0.8, 0.1], [0.62, 0.7], [0.2, 1.1], [-0.4, 1.2]];
    strip(PANEL, &bow, WHITE_SHEET);
    for a in js::through(-HALF, HALF, 2.) {
        for p in bow.windows(2) {
            f.rod([a, o + p[0][0], p[0][1]], [a, o + p[1][0], p[1][1]], 0.018, SEAM);
        }
    }
    // Band of windows.
    f.glazing([-HALF, HALF], o - 0.2, [1.15, 3.3], [2., 1.1], PANE, 0xc3cac9);
    // White eave, going back to the roof over the platforms.
    strip(ROOF_DECK, &[[2.15, 8.95], [-13., 9.4]], WHITE_SHEET);
    let under: [[f64; 2]; 2] = [[-6., 8.45], [2.1, 8.3]];
    strip(PANEL, &under, 0x6d7473);
    f.slab(PANEL, [-HALF, HALF], [o + 2.05, o + 2.2], [8.25, 8.97], WHITE_SHEET);
    // Lattice: a bowed tube and two that spread upwards at every rib.
    let n = 27.;
    for i in js::range_to(0., n) {
        let a = -HALF + 0.3 + (2. * HALF - 0.6) * i / n;
        let rod = |p: [f64; 3], q: [f64; 3], r: f64| f.rod([a + p[0], o + p[1], p[2]], [a + q[0], o + q[1], q[2]], r, TUBE_GREY);
        let bow = [[0.25, 1.15], [1.15, 2.9], [1.75, 4.9], [2., 6.8], [1.9, 8.3]];
        for p in bow.windows(2) {
            rod([0., p[0][0], p[0][1]], [0., p[1][0], p[1][1]], 0.11);
        }
        for s in [-1., 1.] {
            if a + s * 1.7 > HALF || a + s * 1.7 < -HALF {
                continue;
            }
            rod([0., 0.1, 1.15], [s * 1.7, 0.7, 8.3], 0.09);
            for (y, u) in [(3.6, 1.35), (5.4, 1.85), (7.2, 1.97)] {
                let t = (y - 1.15) / 7.15;
                rod([s * 1.7 * t, 0.1 + 0.6 * t, y], [0., u, y + 0.5], 0.04);
            }
        }
    }
    for (y, u) in [(3.6, 1.32), (4.7, 1.66), (5.8, 1.86), (6.9, 1.98)] {
        for i in js::range(0., n) {
            let at = |i: f64| -HALF + 2. * HALF * i / n;
            f.rod([at(i), o + u - 0.1, y], [at(i + 1.), o + u - 0.1, y], 0.06, TUBE_GREY);
        }
    }
}
fn name(f: &StreetFace) {
    let mid = EDGE - 3.5;
    for i in js::range_to(0., 40.) {
        f.box_(Mat::PAINT, mid - 5.7 + 11.4 * i / 40., 2.35, 7.35, 0.09, 3.1, 0.06, 0xe8eaea);
    }
    let letters = cut_letters(
        f.b, "onyang-letters", [1408., 384.], &[("온양온천역", 0.37, 0.62, 0.12, 0x2f4fa0), ("Onyangoncheon Station 溫陽溫泉驛", 0.86, 0.18, 0.01, 0x2f4fa0)],
    );
    f.letters(letters, mid, 2.62, 7.35, 11.4, 3.109, 0.2);
    for a in [mid - 5.2, mid, mid + 5.2] {
        f.rod([a, 1.9, 6.4], [a, 2.4, 6.4], 0.05, TUBE_GREY);
        f.rod([a, 2., 8.2], [a, 2.4, 8.2], 0.05, TUBE_GREY);
    }
    // Arms of the canopy under the parapet, with panes over the building.
    for a in js::through(EDGE - 36., -20.2, 1.8) {
        f.rod([a, 0.3, -1.2], [a, 2.1, -0.75], 0.045, 0x9aa5a2);
    }
    f.quad(f.glass(), [[EDGE - 3., 0.5, -1.1], [EDGE - 3., 2.1, -0.7], [-20., 2.1, -0.7], [-20., 0.5, -1.1]], GREEN_GLASS, 2.4);
    f.quad(f.glass(), [[-20., 0.5, -1.1], [-20., 2.1, -0.7], [EDGE - 3., 2.1, -0.7], [EDGE - 3., 0.5, -1.1]], GREEN_GLASS, 2.4);
}
/// From the road to the dark wall. `top` is the underside of the parapet.
fn building(f: &StreetFace, top: f64) {
    let b = f.b;
    let floor = 3.;
    // Side towards the road: pale above, dark stone at the foot.
    for ([low, high], color) in [([-1., 2.6], STONE), ([2.6, top], WHITE_SHEET)] {
        f.slab(PANEL, [EDGE - 0.3, EDGE], [-40., 0.5], [low, high], color);
        f.slab(PANEL, [EDGE, EDGE + 2.6], [-0.4, 0.5], [low, high], color);
    }
    // Stone, a shutter and shop doors on the ground.
    let (a, z) = (EDGE + 2.6, -19.6);
    f.slab(PANEL, [a, z], [-0.4, 0.], [-1., floor], STONE);
    for x in js::upto(a + 1.2, z, 1.2) {
        f.slab(Mat::BASE, [x - 0.01, x + 0.01], [0., 0.012], [0., floor], 0x23272a);
    }
    f.slab(PANEL, [a + 0.8, a + 4.2], [0., 0.04], [0., 2.5], 0xc9c6bb);
    for y in js::upto(0.2, 2.5, 0.2) {
        f.slab(Mat::BASE, [a + 0.8, a + 4.2], [0.04, 0.05], [y - 0.01, y + 0.01], 0x9f9c92);
    }
    f.glazing([a + 5.4, z - 0.8], 0.04, [0.1, 2.5], [1.4, 2.4], PANE, 0x9aa1a3);
    // First floor behind a balcony of green glass.
    f.glazing([a, z], -1.2, [floor, top - 0.9], [1.6, 1.4], PANE, 0xb9c0c0);
    f.slab(PANEL, [a, z], [-1.6, 0.1], [top - 0.9, top], WHITE_SHEET);
    f.slab(PANEL, [a - 0.1, z], [-1.3, 0.9], [floor - 0.25, floor], STONE);
    f.slab(f.glass(), [a, z], [0.8, 0.83], [floor, floor + 1.], GREEN_GLASS);
    f.slab(Mat::STEEL, [a, z], [0.78, 0.86], [floor + 1., floor + 1.05], 0xc5cbca);
    // Lift tower, up to the lattice.
    let (p, q, out, high) = (-19.4, -15., 5.6, top + 6.9);
    for x in [p, q] {
        f.slab(f.glass(), [x - 0.03, x + 0.03], [0.9, out], [0., high], GREEN_GLASS);
        for v in [1., out] {
            f.box_(Mat::PAINT, x, v, high / 2., 0.16, high, 0.16, 0x2e6f62);
        }
    }
    f.slab(f.glass(), [p, q], [out - 0.03, out + 0.03], [0., high], GREEN_GLASS);
    f.slab(PANEL, [p + 0.4, q - 0.4], [1.2, out - 0.5], [0., high - 0.4], 0x2c5a50);
    f.slab(PANEL, [p - 0.1, q + 0.1], [0.9, out + 0.1], [high, high + 0.12], 0x7f9c94);
    for y in js::through(1.5, high, 1.5) {
        f.slab(Mat::PAINT, [p, q], [out + 0.02, out + 0.07], [y - 0.03, y + 0.03], 0x2e6f62);
        for x in [p, q] {
            f.slab(Mat::PAINT, [x - 0.05, x + 0.05], [0.9, out], [y - 0.03, y + 0.03], 0x2e6f62);
        }
    }
    recess(f, top);
    let sign = entrance_board(b, "onyang-way-in", &[("P176", "#2a62b8")], ["온양온천", "Onyangoncheon", "溫陽溫泉"], "1");
    f.box_(Mat::PAINT, DOOR, 0.4, 3.35, 6.6, 0.78, 0.14, 0x1d4f9e);
    f.sign(sign, DOOR, 0.48, 3.35, 6.4, 0.733);
}
/// Doors between the tower and the dark wall, and the canopy over them.
fn recess(f: &StreetFace, top: f64) {
    let (p, q, wall) = (-15., 0., 9.);
    f.glazing([p, DOOR - 3.4], 0., [0., 2.9], [1.4, 1.45], PANE, 0x9aa1a3);
    f.glazing([DOOR + 3.4, q], 0., [0., 2.9], [1.4, 1.45], PANE, 0x9aa1a3);
    f.glazing([DOOR - 3.4, DOOR + 3.4], 0., [2.45, 2.9], [1.7, 0.5], PANE, 0x9aa1a3);
    for x in [DOOR - 1.7, DOOR + 1.7] {
        f.doorway([x - 1.6, x + 1.6], 0., 2.4, 0xc3c8c8);
    }
    f.slab(PANEL, [p, q], [-0.4, 0.05], [2.9, 3.9], STONE);
    f.glazing([p, q], -0.6, [3.9, top], [1.5, 1.2], PANE, 0x9aa1a3);
    // The wall rises towards the square.
    let (low, high) = (top - 0.2, top + 1.1);
    for (x, turn) in [(q, true), (q + 0.7, false)] {
        let side = [[x, -0.5, -1.], [x, wall, -1.], [x, wall, high], [x, -0.5, low]];
        f.quad(PANEL, if turn { side } else { [side[3], side[2], side[1], side[0]] }, STONE, 2.4);
        f.quad(PANEL, if turn { [side[3], side[2], side[1], side[0]] } else { side }, STONE, 2.4);
    }
    f.slab(PANEL, [q, q + 0.7], [wall - 0.05, wall], [-1., high], STONE);
    f.quad(PANEL, [[q, -0.5, low], [q + 0.7, -0.5, low], [q + 0.7, wall, high], [q, wall, high]], STONE, 2.4);
    // Glass falling from the wall to the tower.
    let y = |a: f64| 4.6 + (a - p) / (q - p) * (top - 5.);
    let sheet = [[p, 1., y(p)], [q, 1., y(q)], [q, wall - 0.8, y(q)], [p, wall - 0.8, y(p)]];
    f.quad(f.glass(), sheet, 0x7fae9f, 2.4);
    f.quad(f.glass(), [sheet[3], sheet[2], sheet[1], sheet[0]], 0x7fae9f, 2.4);
    for v in js::through(1., wall - 0.8, 1.8) {
        f.rod([p, v, y(p) - 0.12], [q, v, y(q) - 0.12], 0.07, 0x55605e);
    }
    for a in js::through(p, q, 2.5) {
        f.rod([a, 1., y(a) - 0.04], [a, wall - 0.8, y(a) - 0.04], 0.04, 0xa7b1ae);
    }
}
/// Low pale wall with windows on a dark foot, right of the way in.
fn wing(f: &StreetFace, top: f64) {
    let (a, z) = (0.7, 100.);
    f.slab(PANEL, [a, z], [-0.4, 0.06], [-1.2, 1.], STONE);
    panels(f, [a, z], 0., [1., top], [2.4, 1.2], 0xd5d8d7, SEAM);
    for x in js::upto(a + 5., z - 5., 9.) {
        f.glazing([x - 2.4, x + 2.4], 0.05, [2., top - 1.1], [1.6, 1.2], PANE, 0xaab1b2);
    }
    f.slab(PANEL, [z - 0.3, z], [-3., 0.], [-1.2, top], 0xd5d8d7);
}
/// The side away from the square: a plain wall with way in 2.
fn rear(f: &StreetFace, top: f64, back: f64) {
    let b = f.b;
    let (a, z, door) = (-60., -EDGE, 10.8);
    for span in [[a, door - 4.], [door + 4., z]] {
        f.slab(PANEL, span, [-0.4, 0.06], [-1.2, 1.], STONE);
        panels(f, span, 0., [1., top], [2.4, 1.2], 0xd5d8d7, SEAM);
    }
    panels(f, [door - 4., door + 4.], 0., [2.9, top], [2.4, 1.2], 0xd5d8d7, SEAM);
    f.slab(PANEL, [a, z], [back - 0.5, 0.05], [top - 0.05, top], SEAM);
    for x in [door - 1.9, door + 1.9] {
        f.doorway([x - 1.8, x + 1.8], -0.05, 2.45, 0xc3c8c8);
    }
    f.slab(PANEL, [door - 4., door + 4.], [-0.4, -0.05], [2.45, 2.95], STONE);
    f.slab(PANEL, [door - 4.6, door + 4.6], [0., 2.4], [4.1, 4.3], WHITE_SHEET);
    let sign = entrance_board(b, "onyang-way-in-2", &[("P176", "#2a62b8")], ["온양온천", "Onyangoncheon", "溫陽溫泉"], "2");
    f.box_(Mat::PAINT, door, 0.12, 3.45, 6.4, 0.74, 0.14, 0x1d4f9e);
    f.sign(sign, door, 0.2, 3.45, 6.2, 0.71);
}
/// Terracotta paving with broad slanting stripes of pale green.
fn square(f: &StreetFace) {
    let worn = f.worn();
    f.pave(worn, [-86., -23.], [20., 66.], 0xb7806a, 3., 0.);
    f.pave(worn, [-50., 41.], [1., 20.], 0xa9867a, 3., 0.);
    for v in [27., 40., 53.] {
        f.pave(worn, [-86., -23.], [v, v + 4.4], 0x86b8ac, 3., 0.012);
    }
}
