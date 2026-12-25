//! Roof of Seongsu from above (#1434): both halves fall from a slot along the
//! middle to a grey gutter over the islands and rise again towards the
//! streets. Blue steel lies on either side of the gutter, weathered sheets that
//! let the daylight in along the slot and the eaves. The widths were measured
//! on the photograph against each other, the heights are estimates.
use super::line2_finish::{Tile, finish};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::platform_finish::ROOF_DECK;

/// Top of the clerestory wall and half the width of the slot.
const SPRING: f64 = 5.095;
const SLOT: f64 = 0.3;
const CREST: f64 = 7.95;
const PEAK: f64 = 9.23;
/// The green columns of the islands end just below the gutter.
const GUTTER: f64 = 7.7;
/// Green steel round the open ends, bleached outside.
pub const RIM: u32 = 0x7fae9f;
/// Dark green underside of the steel panels (#46830).
pub const UNDERSIDE: u32 = 0x43564d;

/// Distance from the middle and height, for a half width `r` and an island
/// whose middle lies `island` out. Pieces 1 and 4 let light in, 2 and 3 are
/// steel, the rest is the curved clerestory.
pub fn profile(r: f64, island: f64) -> Vec<(f64, f64)> {
    let brow = r - 1.88;
    let mut shape = vec![
        (SLOT, PEAK),
        (SLOT + (island - SLOT) * 0.5, (PEAK + GUTTER) / 2.),
        (island, GUTTER),
        (island + (brow - island) * 0.5, (GUTTER + CREST) / 2.),
        (brow, CREST),
    ];
    for i in js::through(1., 6., 1.) {
        let t = PI * 0.5 * i / 6.;
        shape.push((brow + 1.88 * js::sin(t), SPRING + (CREST - SPRING) * js::cos(t)));
    }
    shape
}

/// Sheets on top of the frame. `side` turns a distance from the middle into an
/// offset from the rail; `k` is the side of the middle.
pub fn covering(b: &Batch, a: f64, z: f64, shape: &[(f64, f64)], side: &dyn Fn(f64) -> f64, k: f64) {
    const SHEET: u32 = 0xc4b294;
    const BLUE: u32 = 0x6d9add;
    const SMOKE: u32 = 0x99917e;
    let clear = finish(&b.kit, Tile::Sheeting);
    let pitch = Tile::Sheeting.repeat();
    for (j, pair) in shape.windows(2).enumerate() {
        let [(u, y), (v, h)] = [pair[0], pair[1]];
        let at = |lift: f64| [P(side(u), y + lift), P(side(v), h + lift)];
        match j {
            0 | 3 => b.sweep(clear, a, z, &at(0.02), SHEET, pitch, 3.2),
            1 | 2 => b.sweep(ROOF_DECK, a, z, &at(0.05), BLUE, 0.8, 3.2),
            _ => b.sweep(clear, a, z, &at(0.), SMOKE, pitch, 3.2),
        }
    }
    let (island, low) = shape[2];
    b.sweep(Mat::BASE, a, z, &[P(side(island - 0.22), low + 0.12), P(side(island + 0.22), low + 0.085)], 0x74706f, 1., 3.2);
    // White kerb along the slot, and the dark bottom of it.
    let kerb = |u: f64, up: f64| P(side(u), PEAK + up);
    b.sweep(Mat::PAINT, a, z, &[kerb(SLOT + 0.1, -0.03), kerb(SLOT + 0.1, 0.13), kerb(SLOT, 0.13), kerb(SLOT, -0.2)], 0xd8d6cb, 1., 3.2);
    if k > 0. {
        b.sweep(Mat::BASE, a, z, &[P(side(-SLOT), PEAK - 0.2), P(side(SLOT), PEAK - 0.2)], 0x2c2e2d, 1., 3.2);
    }
}
