//! src/scene/stations/stair-sides.ts
//!
//! Tiled or stone cladding on the walls beside the platform stairs of lines 3
//! and 4, with the square pier at the foot of each wall. Finish and colour are
//! read from the photographs listed in docs/seoul-line34-platforms.md. The
//! size of the piers is an estimate from the door height.
use super::ansan_line::station_key;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, P};
use crate::scene::platform_finish::Wall as Skin;

struct Side {
    skin: Skin,
    color: u32,
    base: u32,
    /// Upright strip along both edges of the pier.
    strip: Option<u32>,
    figure: Figure,
    /// Only the inside is known, and there is no pier.
    inside: bool,
}
#[derive(Clone, Copy, PartialEq)]
enum Figure {
    Plain,
    /// Two level courses of another colour, all round.
    Courses(u32),
    /// A band that climbs beside the treads, inside.
    Climb(u32),
}
const COURSES: [[f64; 2]; 2] = [[0.95, 1.25], [1.75, 2.05]];
fn side(route: &str, id: &str) -> Option<Side> {
    let (skin, color, base, strip) = match station_key(route, id) {
        ("K3", "320") => (Skin::Upright, 0x8c6748, 0x2c2624, None),
        ("K3", "323") => (Skin::Upright, 0xe0d5b4, 0x3a3230, Some(0xcf8a52)),
        ("K3", "324") => (Skin::Upright, 0xd9cfb6, 0x231f20, None),
        ("K3", "327") => (Skin::Panel, 0x77756d, 0x3b3a38, None),
        ("K3", "328") => (Skin::Upright, 0xb08468, 0x4a4542, None),
        ("K4", "416") => (Skin::Square, 0xe2cba6, 0x55473a, None),
        // Seen from the top of the flight (#24331).
        ("K3", "321") => (Skin::Mosaic, 0xcfbb99, 0x2c2624, None),
        ("K3", "326") => (Skin::Square, 0xdcdad2, 0x26282a, None),
        ("K3", "330") => (Skin::Square, 0xdedbd3, 0x3a3634, None),
        ("K3", "332") => (Skin::Brick, 0x7d4a3f, 0x26282a, None),
        ("K4", "419") => (Skin::Square, 0xd9d4c4, 0x26282a, None),
        // 41446, 41447.
        ("K5" | "K5M", "547") if !WEB_LOOK => (Skin::Course, 0xdcd0b4, 0x26282a, None),
        _ => return None,
    };
    let figure = match (route, id) {
        ("K3", "321") => Figure::Climb(0xc8702e),
        ("K3", "330") => Figure::Climb(0xc9713f),
        ("K5" | "K5M", "547") => Figure::Climb(0x5b3a8e),
        ("K4", "419") => Figure::Courses(0xc7a27c),
        _ => Figure::Plain,
    };
    Some(Side { skin, color, base, strip, figure, inside: (route, id) == ("K3", "321") })
}
const PIER: f64 = 0.38;

/// `d` is the front of the first step and `x` the middle of the flight. `turn` is the
/// side of the doors.
#[allow(clippy::too_many_arguments)]
pub fn stair_sides(b: &Batch, route: &str, id: &str, d: f64, x: f64, f: f64, y: f64, top: f64, width: f64, turn: f64) {
    let Some(Side { skin, color, base, strip, figure, inside }) = side(route, id) else { return };
    // The same flight as the stairs of the station: 0.157 m risers and
    // 0.292 m treads.
    let steps = js::ceil((y - f) / 0.157);
    let (key, tile) = (skin.material(), skin.pitch());
    let (a, z) = (d - steps * 0.0065, d + steps * 0.2985);
    for o in [-1., 1.] {
        let cheek = x + o * (width / 2. + 0.057);
        // Outside, in front of the plain tiles of the stairs.
        for (u, out) in [(cheek - o * 0.058, -o), (cheek + o * 0.071, o)] {
            if inside && out == o {
                continue;
            }
            b.sweep(key, a, z, &[P(u, f), P(u, y)], color, tile, 3.2);
            if let Figure::Courses(color) = figure {
                for [low, high] in COURSES {
                    b.sweep(Mat::PAINT, a, z, &[P(u + out * 0.003, f + low), P(u + out * 0.003, f + high)], color, 1., 3.2);
                }
            }
        }
        if let Figure::Climb(color) = figure {
            let u = cheek - o * 0.061;
            let at = |k: f64, up: f64| b.coord(d + k * 0.292, u, js::min(y, f + k * 0.157 + up));
            // At Cheonho high above the rail, violet towards the doors and pink towards the
            // wall (41446, 41447).
            let cheonho = id == "547";
            let (low, high) = if cheonho { (1.87, 2.09) } else { (0.78, 1.12) };
            let end = if cheonho { js::max(0., (y - f - high) / 0.157) } else { steps };
            let color = if cheonho && o != turn { 0xe0457f } else { color };
            b.quad(Mat::PAINT, at(0., low), at(0., high), at(end, high), at(end, low), color, 1.);
        }
        if inside {
            continue;
        }
        let inner = cheek - o * 0.07;
        let outer = inner + o * PIER;
        let front = d - 0.2 - PIER / 2.;
        let back = front + PIER;
        for u in [inner, outer] {
            b.sweep(key, front, back, &[P(u, f), P(u, top)], color, tile, 3.2);
            if let Figure::Courses(color) = figure {
                let u = u + js::sign(u - (inner + outer) / 2.) * 0.003;
                for [low, high] in COURSES {
                    b.sweep(Mat::PAINT, front, back, &[P(u, f + low), P(u, f + high)], color, 1., 3.2);
                }
            }
        }
        for v in [front, back] {
            b.quad(key, b.coord(v, inner, f), b.coord(v, inner, top), b.coord(v, outer, top), b.coord(v, outer, f), color, tile);
            if let Figure::Courses(color) = figure {
                let v = v + js::sign(v - (front + back) / 2.) * 0.003;
                for [low, high] in COURSES {
                    let at = |x: f64, h: f64| b.coord(v, x, f + h);
                    b.quad(Mat::PAINT, at(inner, low), at(inner, high), at(outer, high), at(outer, low), color, 1.);
                }
            }
        }
        b.box_(Mat::BASE, d - 0.2, (inner + outer) / 2., f + 0.06, PIER + 0.02, 0.12, PIER + 0.02, base);
        if let Some(strip) = strip {
            for u in [inner + o * 0.05, outer - o * 0.05] {
                b.box_(Mat::PAINT, front - 0.004, u, (f + 0.12 + top) / 2., 0.07, top - f - 0.12, 0.012, strip);
            }
        }
    }
}
