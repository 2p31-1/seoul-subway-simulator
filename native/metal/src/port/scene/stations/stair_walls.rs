//! `src/scene/stations/stair-walls.ts`.
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, P, P3, ProfilePoint, Sweep, tint};

/// On Lines 7 and 8 the wall finish of the station also closes the room below
/// the stairs: along the flight, as at Seokchon, and at the back, where a door
/// leads inside, as at Taereung. Sources in docs/seoul-platform-form.md.
pub struct StairWalls<'a> {
    pub d: f64,
    /// Lateral limits of the stairs and escalators.
    pub lo: f64,
    pub hi: f64,
    /// Sides open to a platform, and the side with the door.
    pub sides: &'a [f64],
    /// Those of them where an escalator is the last lane.
    pub moving: &'a [f64],
    pub door: f64,
    pub count: f64,
    pub f: f64,
    pub y: f64,
    pub wall: Mat,
    pub tile: f64,
    pub color: u32,
    pub origin: f64,
}
const RISE: f64 = 0.157;
const RUN: f64 = 0.292;
/// Pieces of the wall for each step of an escalator.
const PARTS: f64 = 4.;
/// End of the opening in the ceiling, measured from the foot of the stairs.
pub const STAIR_ROOM: f64 = 9.36;
/// The light on the wall itself by height, from the skirting to the ceiling.
const LIGHT: [[f64; 2]; 5] = [[-0.36, 0.19], [0.86, 0.52], [1.36, 0.83], [2.7, 1.19], [5., 0.6]];
fn lum(h: f64) -> f64 {
    let i = (1..LIGHT.len()).find(|&i| h <= LIGHT[i][0]).unwrap_or(1);
    let ([p, k], [q, l]) = (LIGHT[i - 1], LIGHT[i]);
    k + (l - k) * js::min(1., (h - p) / (q - p))
}
pub fn stair_walls(b: &Batch, o: &StairWalls) {
    let &StairWalls { d, lo, hi, sides, moving, door, count, f, y, wall, tile, color, origin } = o;
    let end = d + js::max(STAIR_ROOM, (count - 0.5) * RUN);
    let clad = |u: f64, v: f64, x: f64, top: f64| {
        let mut line: Vec<ProfilePoint> = LIGHT.iter().filter(|[h, _]| *h < top - 0.01).map(|&[h, k]| P3(x, h, k)).collect();
        line.push(P3(x, top, lum(top)));
        b.sweep_with(wall, u, v, &line, color, tile, 3.2, Sweep { uv_origin: origin, ..Sweep::default() });
    };
    for &s in sides {
        let x = (if s < 0. { lo } else { hi }) + s * 0.012;
        if !WEB_LOOK && moving.contains(&s) {
            // Beside an escalator the wall runs up with the skirt, under a flat steel trim that
            // hides the ends of the short pieces.
            let up = |t: f64| f + t * RISE / RUN + 0.06;
            let (from, long) = (d + RUN / 2., (count - 1.) * RUN);
            for j in js::range(0., (count - 1.) * PARTS) {
                let (u, v) = (j * RUN / PARTS, (j + 1.) * RUN / PARTS);
                clad(from + u, from + v, x, up((u + v) / 2. + RUN));
            }
            let part = long / 4.;
            let slope = js::atan(RISE / RUN);
            for i in js::range(0., 4.) {
                let mid = (i + 0.5) * part;
                b.box_r(Mat::STEEL, from + mid, x - s * 0.012, up(mid + RUN), 0.05, 0.055, part / js::cos(slope) + 0.004, 0xb4b8b9, 0., slope, 0.);
            }
        } else {
            // Each piece ends level with the tread beside it.
            for j in js::range(1., count) {
                clad(d + (j - 0.5) * RUN, d + (j + 0.5) * RUN, x, f + (j + 1.) * RISE);
            }
        }
        clad(d + (count - 0.5) * RUN, end, x, y);
        b.sweep(Mat::BASE, d + RUN, end, &[P(x + s * 0.008, f), P(x + s * 0.008, f + 0.12)], 0x2a2829, 1., 3.2);
    }
    // The back wall, from side to side.
    for (i, &[u, _]) in LIGHT.iter().enumerate() {
        let v = js::min(y, LIGHT.get(i + 1).map_or(u, |l| l[0]));
        if v > f && v > u {
            let q = |x: f64, h: f64| b.coord(end, x, h);
            b.quad(wall, q(hi, v), q(hi, u), q(lo, u), q(lo, v), tint(color, lum((u + v) / 2.)), tile);
        }
    }
    b.box_(Mat::BASE, end + 0.006, (lo + hi) / 2., f + 0.06, hi - lo, 0.12, 0.012, 0x2a2829);
    // A steel door with its frame and handle.
    let x = if door < 0. {
        lo + 0.85
    } else if door > 0. {
        hi - 0.85
    } else {
        (lo + hi) / 2.
    };
    b.box_(Mat::STEEL, end + 0.02, x, f + 1.06, 1.02, 2.12, 0.04, 0x8f9592);
    b.box_(Mat::PAINT, end + 0.034, x, f + 1.04, 0.9, 2.04, 0.03, 0xa9b1aa);
    b.box_(Mat::STEEL, end + 0.07, x + if door < 0. { 0.34 } else { -0.34 }, f + 1., 0.12, 0.03, 0.05, 0x55595a);
}
