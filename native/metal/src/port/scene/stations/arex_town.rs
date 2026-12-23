//! `src/scene/stations/arex-town.ts`.
use super::town_parts::{Block, Pen, Spot, round, sides, turn};
use crate::js;

// Railway offices south of Geomam (A07), OSM way 95171270. A green curtain
// wall faces the tracks between white panels, with a navy parapet and a
// glazed drum at the east end (photos 42449 and 42455). Height and storeys
// are counted from the photographs. The sign on the roof is left out.
const PLAN: [Spot; 8] = [
    [-27164.5, -295.9],
    [-27163.3, -267.7],
    [-27146.2, -268.4],
    [-27146.4, -273.9],
    [-27098.9, -275.9],
    [-27095., -281.2],
    [-27096.3, -292.6],
    [-27095., -298.9],
];
const TEAL: u32 = 0x54807f;
const INK: u32 = 0x27343a;
const BAR: u32 = 0x2c4244;

pub fn arex_block(x: f64, z: f64) -> Option<Block> {
    (x == -27129. && z == -283.).then_some(Block { height: 33., plan: Some(&PLAN), draw: Some(offices), ..Block::default() })
}
fn offices(d: &Pen, plan: &[Spot]) {
    d.prism(plan, -3., 33., 0xd5d9d9, 0x8d908f);
    let (west, east, storey) = ([-27164.5, -295.9], [-27095., -298.9], 3.9);
    // The pane runs from east to west, so that it faces north.
    let on = |u: f64| [east[0] + (west[0] - east[0]) * u, east[1] + (west[1] - east[1]) * u];
    let face = |from: f64, to: f64, low: f64, high: f64, color: u32, seed: f64| d.pane([east, west], [from, to], [low, high], color, seed);
    for f in js::range(0., 8.) {
        let y = 1.2 + f * storey;
        // Narrow lights in thin dark bars, three to a storey, the lowest opaque.
        d.wall(on(0.158), on(0.68), y, y + storey, BAR, 0.06);
        for i in js::range(0., 20.) {
            for (low, high, color) in [(0.06, 0.95, 0x466d6d), (1.03, 2.4, TEAL), (2.48, 3.84, TEAL)] {
                face(0.16 + i * 0.026, 0.16 + (i + 1.) * 0.026 - 0.0024, y + low, y + high, color, i * 9. + f);
            }
        }
        if f > 0. {
            for i in js::range(0., 3.) {
                face(0.74 + i * 0.085, 0.74 + i * 0.085 + 0.06, y + 1.3, y + 2.7, INK, i * 7. + f);
            }
        }
        face(0.02, 0.1, y + 0.5, y + storey - 0.5, 0x4c5a5f, f);
        // Smaller openings on the car park side and both ends.
        for i in js::range(0., 8.) {
            d.pane([PLAN[3], PLAN[4]], [(i + 0.2) / 8., (i + 0.8) / 8.], [y + 1.1, y + 2.7], INK, i * 5. + f);
        }
        d.pane([west, PLAN[1]], [0.2, 0.8], [y + 1.1, y + 2.7], INK, f + 50.);
    }
    d.wall(east, west, 33., 35.4, 0x2b3a63, 0.2);
    d.prism(&turn(vec![west, [-27164.3, -292.9], [-27095.2, -295.9], east]), 32., 35.4, 0x2b3a63, 0x8b9094);
    // Stairs in an open white frame, beside the drum.
    let drum = turn(round(-27101., -279., 7.5, 16));
    for (i, p, q) in sides(&drum) {
        for f in js::range(0., 8.) {
            d.pane_out([p, q], [0., 1.], [1.5 + f * storey, 4.9 + f * storey], TEAL, i + f * 17., 0.);
        }
    }
    d.prism(&drum, 33., 35., 0xb9c0c2, 0x8d908f);
    d.prism(&turn(round(-27101., -279., 8.6, 16)), 35.8, 37., 0xc6cccd, 0x8d908f);
}
