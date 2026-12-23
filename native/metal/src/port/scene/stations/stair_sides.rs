//! src/scene/stations/stair-sides.ts
//!
//! Tiled or stone cladding on the walls beside the platform stairs of lines 3
//! and 4, with the square pier at the foot of each wall. Finish and colour are
//! read from the photographs listed in docs/seoul-line34-platforms.md. The
//! size of the piers is an estimate from the door height.
use super::ansan_line::station_key;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P};
use crate::scene::platform_finish::Wall as Skin;

struct Side {
    skin: Skin,
    color: u32,
    base: u32,
    /// Upright strip along both edges of the pier.
    strip: Option<u32>,
}
fn side(route: &str, id: &str) -> Option<Side> {
    let (skin, color, base, strip) = match station_key(route, id) {
        ("K3", "320") => (Skin::Square, 0x9c5530, 0x2c2624, None),
        ("K3", "323") => (Skin::Upright, 0xe0d5b4, 0x3a3230, Some(0xcf8a52)),
        ("K3", "324") => (Skin::Upright, 0xd9cfb6, 0x231f20, None),
        ("K3", "327") => (Skin::Panel, 0x77756d, 0x3b3a38, None),
        ("K3", "328") => (Skin::Upright, 0xb08468, 0x4a4542, None),
        ("K4", "416") => (Skin::Square, 0xe2cba6, 0x55473a, None),
        _ => return None,
    };
    Some(Side { skin, color, base, strip })
}
const PIER: f64 = 0.38;

/// `d` is the front of the first step and `x` the middle of the flight.
#[allow(clippy::too_many_arguments)]
pub fn stair_sides(b: &Batch, route: &str, id: &str, d: f64, x: f64, f: f64, y: f64, top: f64, wide: bool) {
    let Some(Side { skin, color, base, strip }) = side(route, id) else { return };
    // The same flight as the stairs of the station: 0.157 m risers and
    // 0.292 m treads.
    let steps = js::ceil((y - f) / 0.157);
    let width = if wide { 2.14 } else { 1.64 };
    let (key, tile) = (skin.material(), skin.pitch());
    let (a, z) = (d - steps * 0.0065, d + steps * 0.2985);
    for o in [-1., 1.] {
        let cheek = x + o * (width / 2. + 0.057);
        // Outside, in front of the plain tiles of the stairs.
        for u in [cheek - o * 0.058, cheek + o * 0.071] {
            b.sweep(key, a, z, &[P(u, f), P(u, y)], color, tile, 3.2);
        }
        let inner = cheek - o * 0.07;
        let outer = inner + o * PIER;
        let front = d - 0.2 - PIER / 2.;
        let back = front + PIER;
        for u in [inner, outer] {
            b.sweep(key, front, back, &[P(u, f), P(u, top)], color, tile, 3.2);
        }
        for v in [front, back] {
            b.quad(key, b.coord(v, inner, f), b.coord(v, inner, top), b.coord(v, outer, top), b.coord(v, outer, f), color, tile);
        }
        b.box_(Mat::BASE, d - 0.2, (inner + outer) / 2., f + 0.06, PIER + 0.02, 0.12, PIER + 0.02, base);
        if let Some(strip) = strip {
            for u in [inner + o * 0.05, outer - o * 0.05] {
                b.box_(Mat::PAINT, front - 0.004, u, (f + 0.12 + top) / 2., 0.07, top - f - 0.12, 0.012, strip);
            }
        }
    }
}
