//! Sinchang (P177) from its square, photographs of the opening in 2008 and of
//! a later visit (undated, after "Soonchunhyang Univ." joined the name).
//!
//! Blue walls and a blue beam over open sky frame a front of green glass, with
//! white halls on both sides. The building lies beside the tracks at its place
//! on the map, OSM 478440597. Heights are scaled by the doors and people. Which
//! part of the 64 m front carries the doors is not on the map: an estimate.
use super::street_face::{StreetFace, chord, cut_letters, entrance_board, panels};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::platform_finish::ROOF_DECK;

const PANEL: Mat = mat("front-panel");
const BLUE: u32 = 0x2450a0;
const WHITE_PLATE: u32 = 0xd3d8da;
const PANE: u32 = 0x5f8f8a;
const FRAME: u32 = 0x39474c;
const CANOPY: u32 = 0x9a9da0;

fn axis(t: f64) -> Frame {
    chord([-2448.8, 88385.8], [-2507.4, 88411.2], t)
}
pub fn sinchang_front(b: &Batch) {
    b.on_axis(axis, || {
        if let Some(f) = StreetFace::on_map(b) {
            front(&f);
        }
    });
}
/// Flat-roofed white hall.
fn hall(f: &StreetFace, [p, q]: [f64; 2], [u, v]: [f64; 2], top: f64) {
    let low = -1.2;
    f.slab(PANEL, [p, q], [u, u + 0.3], [low, top], WHITE_PLATE);
    f.slab(PANEL, [p, q], [v - 0.3, v], [low, top], WHITE_PLATE);
    for a in [p, q - 0.3] {
        f.slab(PANEL, [a, a + 0.3], [u, v], [low, top], WHITE_PLATE);
    }
    f.quad(ROOF_DECK, [[p, u, top - 0.25], [q, u, top - 0.25], [q, v, top - 0.25], [p, v, top - 0.25]], 0x8f9595, 2.4);
}
fn front(f: &StreetFace) {
    let b = f.b;
    let (half, low, top) = (31.9, -1.2, 7.4);
    // The part along the tracks and the one towards the square.
    hall(f, [-83.2, 7.], [-23.6, -13.2], top - 0.4);
    hall(f, [-half, half], [-13.2, -0.5], top);
    // Windows towards the trains.
    for a in js::upto(-79., 4., 9.) {
        f.slab(f.glass(), [a, a + 6.], [-23.66, -23.6], [3.6, 6.], 0x4f7fa6);
        for i in js::range_to(0., 4.) {
            f.box_(Mat::PAINT, a + 1.5 * i, -23.69, 4.8, 0.07, 2.4, 0.08, 0xd9dcdb);
        }
    }
    for [p, q] in [[-half, -13.], [10., half]] {
        panels(f, [p, q], -0.45, [low, top], [2.4, 1.2], WHITE_PLATE, 0xa5abad);
        for a in js::upto(p + 2.4, q - 3., 5.6) {
            for y in [1., 4.6] {
                f.glazing([a, a + 2.8], -0.38, [y, y + 1.4], [1.4, 1.4], 0x55707c, 0x7d878b);
            }
        }
    }
    // Blue walls in plates, and the beam on posts with the sky behind it.
    for [p, q] in [[-13., -7.7], [7.8, 10.]] {
        f.slab(PANEL, [p, q], [-1.6, 0.], [low, 8.35], BLUE);
        for y in js::upto(1.2, 8.3, 1.2) {
            f.slab(Mat::BASE, [p, q], [0., 0.012], [y - 0.012, y + 0.012], 0x1b3c7a);
        }
    }
    f.slab(PANEL, [-20., 10.], [-1.6, 0.12], [8.35, 9.05], BLUE);
    f.slab(PANEL, [-20., -13.], [-0.3, 0.], [top - 0.9, top + 0.1], BLUE);
    for a in [-19.7, -16.4, -5., 0., 5.] {
        f.box_(PANEL, a, -0.7, 7.9, 0.45, 1.1, 0.45, BLUE);
    }
    // Glass between them, with close dark slats at both sides.
    f.glazing([-7.7, 7.8], -0.4, [4.1, top], [1.05, 0.8], PANE, FRAME);
    for [p, q] in [[-7.7, -5.2], [5.3, 7.8]] {
        for y in js::upto(0.6, top, 0.42) {
            f.slab(Mat::PAINT, [p, q], [-0.22, -0.12], [y - 0.03, y + 0.03], FRAME);
        }
    }
    // Name on white louvres.
    for y in js::upto(5.5, 7.5, 0.2) {
        f.slab(Mat::PAINT, [-5.6, 5.4], [0., 0.07], [y, y + 0.1], 0xe6e8e7);
    }
    for a in [-5.5, -1.9, 1.7, 5.3] {
        f.slab(Mat::STEEL, [a - 0.04, a + 0.04], [-0.35, 0.], [5.5, 7.5], 0x9aa1a3);
    }
    let ink = 0x33549f;
    let lines = [("신창(순천향대)역", 0.34, 0.52, 0.04, ink), ("Sinchang Station (Soonchunhyang Univ.) 新昌驛", 0.84, 0.2, 0., ink)];
    let name = cut_letters(b, "sinchang-letters", [1536., 288.], &lines);
    f.letters(name, -0.1, 0.18, 6.55, 9.6, 1.8, 0.1);
    // Deep grey canopy on round steel posts.
    let reach = 3.2;
    f.slab(PANEL, [-7.2, 7.], [-0.4, reach], [3.25, 4.1], CANOPY);
    f.slab(Mat::BASE, [-7.2, 7.], [reach, reach + 0.012], [3.62, 3.65], 0x6d7073);
    let board = entrance_board(b, "sinchang-way-in", &[("P177", "#2a62b8")], ["신창", "Sinchang", "新昌"], "1");
    f.box_(Mat::PAINT, 0., reach + 0.07, 3.68, 5.1, 0.66, 0.14, 0x1d4f9e);
    f.sign(board, 0., reach + 0.15, 3.68, 5., 0.573);
    for a in [-4.2, 4.2] {
        f.pole(Mat::STEEL, a, reach - 0.5, [low, 3.25], 0.2, 0xb4b8ba);
    }
    f.glazing([-3.9, 3.9], 0., [2.5, 3.2], [1.3, 0.7], PANE, 0xc3c8c8);
    f.glazing([-3.9, -2.], 0., [0., 2.5], [0.95, 2.5], PANE, 0xc3c8c8);
    f.glazing([2., 3.9], 0., [0., 2.5], [0.95, 2.5], PANE, 0xc3c8c8);
    f.doorway([-2., 2.], 0., 2.5, 0xc3c8c8);
    for [p, q] in [[-7.7, -3.9], [3.9, 7.8]] {
        f.glazing([p, q], -0.4, [0.35, 3.25], [1.05, 0.75], 0x4a6b68, FRAME);
        f.slab(PANEL, [p, q], [-0.5, -0.3], [low, 0.35], BLUE);
    }
    // Pale slabs of the square, and round timber seats about its trees.
    f.pave(Mat::TILE, [-half, half], [-0.4, 16.], 0xc4beb2, 1.6, 0.);
    for (a, v) in [(-22., 9.), (-15., 11.), (13., 9.5), (20., 11.)] {
        if !f.free(a, v, 2.4) {
            continue;
        }
        let y = f.ground(a, v);
        f.pole(Mat::BASE, a, v, [y + 0.36, y + 0.44], 1.35, 0x7a5a42);
        f.pole(Mat::BASE, a, v, [y, y + 0.46], 0.75, 0x5a4a3c);
        for i in js::range(0., 6.) {
            let t = i * PI / 3.;
            f.pole(Mat::PAINT, a + 1.2 * js::cos(t), v + 1.2 * js::sin(t), [y, y + 0.36], 0.035, 0x3f4345);
        }
        let p = f.at(a, v, y);
        crate::scene::seoul_facades::tree(b, p.x, p.y, p.z, 5.4, &random(177. + a), 3.6, false);
    }
}
