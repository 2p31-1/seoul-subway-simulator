//! Asan (P172): the hall under and beside the platforms, from both squares.
//!
//! Photographs 25144, 26637, 27005, 28176, 31545 and 37356: a plinth of white
//! plates, tall windows between slanting white fins, a flat cornice, the name
//! on a frame on the roof and a blue sail with a grid of windows at the west
//! end of the north side. The plan is OSM 826419232 in map coordinates. Heights
//! are scaled by the doors. Ways in 1 and 2 are nodes
//! 3406658016 and 3406658015; 25144 shows 1 as far left of the name as the map.
use super::gyeongin_halls::shed;
use super::street_face::{StreetFace, chord, cut_letters, entrance_board, panels};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::platform_finish::ROOF_DECK;

const PANEL: Mat = mat("front-panel");
const PLATE: u32 = 0xd8dbdb;
const JOINT: u32 = 0x9fa5a7;
const PANE: u32 = 0x6f9a93;
const BLUE: u32 = 0x3f6fa3;
/// Corners from the north-west on, the way of the clock seen from above.
const PLAN: [[f64; 2]; 4] = [[11096.3, 85887.6], [11192.4, 85869.7], [11202.5, 85916.2], [11105.6, 85935.7]];

fn north(t: f64) -> Frame {
    chord(PLAN[1], PLAN[0], t)
}
fn south(t: f64) -> Frame {
    chord(PLAN[3], PLAN[2], t)
}
fn west(t: f64) -> Frame {
    chord(PLAN[0], PLAN[3], t)
}
fn east(t: f64) -> Frame {
    chord(PLAN[2], PLAN[1], t)
}
/// `rail` is the level of the rails at the platforms.
pub fn asan_front(b: &Batch, rail: f64) {
    for (axis, half, square) in [(north as fn(f64) -> Frame, 48.8, true), (south, 49.4, false)] {
        b.on_axis(axis, || {
            if let Some(f) = StreetFace::on_map(b) {
                side(&f, half, rail - f.level, square);
            }
        });
    }
    // The ends stay below the roads.
    for axis in [west as fn(f64) -> Frame, east] {
        b.on_axis(axis, || {
            if let Some(f) = StreetFace::on_map(b) {
                let top = rail - f.level - 1.6;
                if top > 1. {
                    panels(&f, [-24., 24.], 0., [-1.5, top], [2.4, 1.2], PLATE, JOINT);
                }
            }
        });
    }
}
fn side(f: &StreetFace, half: f64, rail: f64, square: bool) {
    let b = f.b;
    let sill = js::max(5.4, rail + 0.6);
    let top = js::max(sill + 6.4, rail + shed::EAVE + 0.9);
    // The name stands towards the high-speed station in the east.
    let (name, door) = if square { (-20., -39.) } else { (19., 38.3) };
    let (p, q) = (door - 6., door + 6.);
    for span in [[-half, p], [q, half]] {
        panels(f, span, 0., [-1.5, sill], [2.4, 1.2], PLATE, JOINT);
        let n = js::round((span[1] - span[0]) / 9.);
        for i in js::range(0., n) {
            let a = span[0] + (span[1] - span[0]) * (i + 0.5) / n;
            f.glazing([a - 1.8, a + 1.8], 0.05, [1., 2.6], [1.8, 1.6], PANE, 0xb9c0c0);
        }
    }
    panels(f, [p, q], 0., [3.4, sill], [2.4, 1.2], PLATE, JOINT);
    // Windows of the upper storey, fins and cornice.
    f.glazing([-half, half], -0.5, [sill, top - 0.9], [1.5, 1.6], PANE, 0xc5cbca);
    f.slab(PANEL, [-half, half], [-0.55, 0.02], [sill - 0.1, sill + 0.05], PLATE);
    let n = js::round(2. * half / 4.5);
    for i in js::range_to(0., n) {
        let a = -half + 0.25 + (2. * half - 0.5) * i / n;
        let edge = [[0.95, top - 0.9], [0.8, sill + 1.8], [0.1, sill - 0.3]];
        for w in edge.windows(2) {
            let ([u, high], [v, low]) = (w[0], w[1]);
            for [s, t] in [[a - 0.22, a - 0.22], [a + 0.22, a + 0.22], [a - 0.22, a + 0.22]] {
                if s == t {
                    f.quad(PANEL, [[s, -0.5, low], [s, v, low], [s, u, high], [s, -0.5, high]], PLATE, 2.4);
                    f.quad(PANEL, [[s, v, low], [s, -0.5, low], [s, -0.5, high], [s, u, high]], PLATE, 2.4);
                } else {
                    f.quad(PANEL, [[s, v, low], [t, v, low], [t, u, high], [s, u, high]], PLATE, 2.4);
                }
            }
        }
    }
    f.slab(PANEL, [-half - 0.3, half + 0.3], [-1.4, 1.15], [top - 0.9, top], PLATE);
    f.slab(Mat::BASE, [-half - 0.3, half + 0.3], [1.15, 1.17], [top - 0.48, top - 0.45], JOINT);
    // Flat roof as far as the sheets over the platforms.
    f.quad(ROOF_DECK, [[-half, -4.2, top - 0.1], [half, -4.2, top - 0.1], [half, -1.3, top - 0.1], [-half, -1.3, top - 0.1]], 0x9aa2a4, 2.4);
    way_in(f, [p, q], if square { "1" } else { "2" });
    // Frame with the name.
    let letters = cut_letters(b, "asan-letters", [1024., 416.], &[("아산역", 0.36, 0.62, 0.16, 0x3a63ad), ("Asan Station 牙山驛", 0.87, 0.2, 0., 0x3a63ad)]);
    f.letters(letters, name, -0.6, top + 2.7, 10.4, 4.225, 0.16);
    for a in js::through(name - 5., name + 5., 2.5) {
        f.rod([a, -0.9, top], [a, -0.9, top + 4.7], 0.05, 0xc9cfd0);
        f.rod([a, -3.4, top], [a, -0.9, top + 3.8], 0.045, 0xc9cfd0);
    }
    for y in [0.7, 1.7, 3., 4.6] {
        f.rod([name - 5.2, -0.85, top + y], [name + 5.2, -0.85, top + y], 0.035, 0xc9cfd0);
    }
    if square {
        sail(f, half, top);
    }
}
/// Glass doors in a recess under a thin canopy with the blue board.
fn way_in(f: &StreetFace, [p, q]: [f64; 2], exit: &str) {
    let b = f.b;
    let mid = (p + q) / 2.;
    f.glazing([p, mid - 3.6], -0.4, [0., 3.4], [1.2, 1.7], PANE, 0xb9c0c0);
    f.glazing([mid + 3.6, q], -0.4, [0., 3.4], [1.2, 1.7], PANE, 0xb9c0c0);
    f.glazing([mid - 3.6, mid + 3.6], -0.4, [2.5, 3.4], [1.8, 0.9], PANE, 0xb9c0c0);
    for span in [[mid - 3.6, mid], [mid, mid + 3.6]] {
        f.doorway([span[0] + 0.1, span[1] - 0.1], -0.4, 2.45, 0xc3c8c8);
    }
    f.slab(PANEL, [p, q], [-0.7, 0.2], [-0.4, 0.], 0xa7a7a2);
    f.slab(PANEL, [p - 1.2, q + 1.2], [0., 2.8], [3.95, 4.35], 0xe1e3e2);
    f.slab(Mat::DIM, [p, q], [0.8, 1.1], [3.93, 3.95], 0xf3ead2);
    let id = if exit == "1" { "asan-way-in-1" } else { "asan-way-in-2" };
    let sign = entrance_board(b, id, &[("P172", "#2a62b8")], ["아산", "Asan", "牙山"], exit);
    f.box_(Mat::PAINT, mid, 0.12, 3.62, 6.2, 0.74, 0.14, 0x1d4f9e);
    f.sign(sign, mid, 0.2, 3.62, 6., 0.6875);
}
/// Curved blue wing standing before the windows, rising to the right.
fn sail(f: &StreetFace, half: f64, top: f64) {
    let (a, z, back, face) = (half - 33., half - 1., 1.2, 2.6);
    let peak = top + 1.6;
    let n = 16.;
    let upper = |t: f64| 1.2 + (peak - 1.2) * js::sin(t * js::PI / 2.);
    let at = |t: f64| a + (z - a) * t;
    for i in js::range(0., n) {
        let (s, t) = (i / n, (i + 1.) / n);
        for (v, turn) in [(face, false), (back, true)] {
            let (s, t) = if turn { (t, s) } else { (s, t) };
            f.quad(PANEL, [[at(s), v, -1.2], [at(t), v, -1.2], [at(t), v, upper(t)], [at(s), v, upper(s)]], BLUE, 2.4);
        }
        f.quad(PANEL, [[at(s), face, upper(s)], [at(t), face, upper(t)], [at(t), back, upper(t)], [at(s), back, upper(s)]], 0x4a7db3, 2.4);
    }
    f.slab(PANEL, [z - 0.05, z], [back, face], [-1.2, peak], BLUE);
    // Grid of windows under the curve.
    let rows = [2.4, 4.8, 7.2, 9.6];
    for i in js::range(4., 13.) {
        let (s, t) = (i / n, (i + 1.) / n);
        for y in rows {
            if y + 2. < upper(s) - 0.9 {
                f.slab(f.glass(), [at(s) + 0.15, at(t) - 0.15], [face, face + 0.03], [y, y + 2.], 0x38525e);
            }
        }
    }
}
