//! Sosa (147): the hall south of the tracks with way in 1, photographs 28794,
//! 31184 and 34266.
//!
//! A low hall of tinted glass under a grey fascia, a flat-roofed porch of glass
//! before it with the blue board on its fascia, and a wall of grey plates with
//! air conditioners on the roof to the left. The square lies little lower than
//! the rails, so the roofs of the platforms look over the hall. The plan stands
//! on the south side of OSM 311595606 and the porch at way in 1 (node
//! 3406758794). The sizes are scaled by the people and the doors; how far the
//! hall and the grey wing reach is a guess. Way in 2 on the other side
//! (photograph 7817) is not on the map and not built.
use super::street_face::{StreetFace, chord, entrance_board, panels};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::platform_finish::ROOF_DECK;

const PANEL: Mat = mat("front-panel");
const FASCIA: u32 = 0xa9acad;
const SEAM: u32 = 0x808587;
const PLATE: u32 = 0xb4b5b2;
const PANE: u32 = 0x47625e;
const FRAME: u32 = 0xb5bbbc;
/// Glass of the hall and of the porch, metres in front of the outline.
const HALL: f64 = 9.4;
const PORCH: f64 = 13.7;
const DOOR: f64 = 16.8;

fn axis(t: f64) -> Frame {
    chord([-16152.4, 9256.9], [-16092.6, 9253.7], t)
}
pub fn sosa_front(b: &Batch) {
    b.on_axis(axis, || {
        if let Some(mut f) = StreetFace::on_map(b) {
            f.level += f.ground(DOOR, PORCH + 1.);
            hall(&f);
            porch(&f);
            wing(&f);
            square(&f);
        }
    });
}
/// Fascia with seams around a flat roof, open at the back.
fn roof(f: &StreetFace, [a, z]: [f64; 2], [u, v]: [f64; 2], [low, high]: [f64; 2]) {
    panels(f, [a, z], v, [low, high], [1.5, 9.], FASCIA, SEAM);
    for x in [a, z] {
        f.slab(PANEL, [x - 0.02, x + 0.02], [u, v], [low, high], FASCIA);
    }
    f.quad(ROOF_DECK, [[a, u, high - 0.08], [z, u, high - 0.08], [z, v, high - 0.08], [a, v, high - 0.08]], 0x9ba0a1, 2.4);
    f.slab(PANEL, [a, z], [u, v - 0.4], [low, low + 0.06], 0x77706b);
}
fn hall(f: &StreetFace) {
    let (a, z) = (4., 25.4);
    f.glazing([a, z], HALL, [0.3, 3.9], [1.6, 1.3], PANE, FRAME);
    f.slab(PANEL, [a, z], [HALL - 0.2, HALL + 0.1], [-1.2, 0.3], PLATE);
    // The end wall towards the east, and the back to the tracks.
    panels(f, [a, z], 1.7, [-1.2, 3.9], [1.5, 1.2], PLATE, SEAM);
    f.slab(PANEL, [z - 0.3, z], [1.5, HALL], [-1.2, 3.9], PLATE);
    f.slab(PANEL, [a, z], [1.35, 1.4], [-1.2, 5.2], PLATE);
    roof(f, [a, z + 0.5], [1.4, HALL + 0.9], [3.9, 5.2]);
    // Downpipe with its bend under the fascia.
    f.rod([z - 1.4, HALL + 0.75, 3.95], [z - 1.4, HALL + 0.2, 3.4], 0.07, 0xc7cbcc);
    f.rod([z - 1.4, HALL + 0.2, 3.4], [z - 1.4, HALL + 0.2, 0.1], 0.07, 0xc7cbcc);
}
fn porch(f: &StreetFace) {
    let b = f.b;
    let (a, z) = (7.6, 21.4);
    let head = 2.9;
    // Two ways in side by side; the right one is way in 1 of the map.
    let doors = [[9.4, 12.6], [DOOR - 1.8, DOOR + 1.8]];
    let mut from = a;
    for [p, q] in doors {
        f.glazing([from, p], PORCH, [0., head], [1.5, 1.45], PANE, FRAME);
        f.doorway([p, q], PORCH, 2.4, 0xc9cdcd);
        f.glazing([p, q], PORCH, [2.45, head], [1.8, 0.45], PANE, FRAME);
        from = q;
    }
    f.glazing([from, z], PORCH, [0., head], [1.5, 1.45], PANE, FRAME);
    for x in [a, z] {
        f.slab(f.glass(), [x - 0.03, x + 0.03], [HALL, PORCH], [0., head], PANE);
        for v in js::through(HALL + 0.1, PORCH, (PORCH - HALL - 0.1) / 3.) {
            f.box_(Mat::PAINT, x, v, head / 2., 0.1, head, 0.08, FRAME);
        }
    }
    f.slab(PANEL, [a, z], [HALL, PORCH + 0.05], [-1.2, 0.02], 0x9a9a96);
    roof(f, [a - 0.6, z + 0.6], [HALL, PORCH + 1.3], [head, 4.3]);
    for x in js::through(a + 1.5, z - 1.5, 2.7) {
        f.box_(Mat::DIM, x, PORCH + 0.65, head - 0.01, 0.24, 0.02, 0.24, 0xf6f1e2);
    }
    let sign = entrance_board(b, "sosa-way-in", &[("147", "#2a62b8"), ("S16", "#7fae3e")], ["소사", "Sosa", "素砂"], "1");
    f.box_(Mat::PAINT, 13.2, PORCH + 1.36, 3.6, 6.2, 0.74, 0.12, 0x1d4f9e);
    f.sign(sign, 13.2, PORCH + 1.43, 3.6, 6., 0.6875);
    // Blue cash machine against the glass of the hall.
    f.box_(Mat::PAINT, z + 1.6, HALL + 0.6, 1.1, 1.5, 2.2, 0.8, 0x23489a);
    f.box_(Mat::STEEL, z + 1.6, HALL + 1.01, 1.25, 0.8, 0.7, 0.04, 0x2b3339);
}
/// Wing of grey plates left of the porch, nearly without windows.
fn wing(f: &StreetFace) {
    let (a, z, out, top) = (-9., 4., 23., 4.6);
    panels(f, [a, z], out, [-1.5, top], [1.8, 0.9], PLATE, SEAM);
    for (x, o) in [(a, -1.), (z, 1.)] {
        f.slab(PANEL, [x - 0.15, x + 0.15], [1.5, out], [-1.5, top], PLATE);
        for y in js::upto(-0.6, top, 0.9) {
            f.slab(Mat::BASE, [x + o * 0.155 - 0.008, x + o * 0.155 + 0.008], [1.5, out], [y - 0.015, y + 0.015], SEAM);
        }
        for v in js::upto(3., out, 1.8) {
            f.slab(Mat::BASE, [x + o * 0.155 - 0.008, x + o * 0.155 + 0.008], [v - 0.012, v + 0.012], [-1.5, top], SEAM);
        }
        f.box_(Mat::PAINT, x + o * 0.16, 18.6, 2., 0.06, 1.1, 1.3, 0xe2e4e3);
        f.box_(f.glass(), x + o * 0.2, 18.6, 2., 0.03, 0.96, 1.16, 0x465a5c);
    }
    f.slab(PANEL, [a, z], [1.4, 1.5], [-1.5, top], PLATE);
    f.quad(ROOF_DECK, [[a, 1.5, top - 0.3], [z, 1.5, top - 0.3], [z, out, top - 0.3], [a, out, top - 0.3]], 0x9ba0a1, 2.4);
    for (i, v) in [7., 9., 11.2, 13.2, 16.5].into_iter().enumerate() {
        f.box_(Mat::PAINT, 2.2, v, top + 0.45, 0.9, 1.5, 1.1 + 0.2 * (i % 2) as f64, 0xd6d6cf);
        f.box_(Mat::DIM, 2.66, v, top + 0.55, 0.02, 0.9, 0.8, 0x6d7373);
    }
}
/// Pale slabs before the doors with the yellow guide for the blind.
fn square(f: &StreetFace) {
    f.pave(f.worn(), [4.2, 25.4], [PORCH, PORCH + 11.], 0xb5b2aa, 3., 0.02);
    // Joints between the slabs.
    for a in js::upto(6., 25.4, 1.8) {
        f.pave(Mat::BASE, [a, a + 0.025], [PORCH + 0.2, PORCH + 11.], 0x8e8c86, 1., 0.028);
    }
    for v in js::upto(PORCH + 1.8, PORCH + 11., 1.8) {
        f.pave(Mat::BASE, [4.2, 25.4], [v, v + 0.025], 0x8e8c86, 1., 0.028);
    }
    f.pave(Mat::BASE, [DOOR - 0.3, DOOR + 0.3], [PORCH + 0.4, PORCH + 6.], 0xd9a92c, 0.6, 0.035);
    f.pave(Mat::BASE, [DOOR - 0.3, 25.4], [PORCH + 6., PORCH + 6.6], 0xd9a92c, 0.6, 0.035);
}
