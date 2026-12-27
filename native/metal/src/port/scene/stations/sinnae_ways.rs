//! The way down from the platforms of Sinnae: stairs on the side of the tracks and two
//! escalators on the side of the wall, in one opening with a tiled wall to the waist round it
//! (#45536 from above, #45534 and #32848 from below). Widths are estimates.
use super::moving_stairs::{Climb, Side};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::platform_access::UNDERPASS_DROP;
use crate::scene::signs::Signs;

/// Half the width of the opening, and its middle from that of the platform towards the wall.
pub const HALF: f64 = 1.85;
pub const ASIDE: f64 = 0.65;
/// The columns of the platform pass the opening on the side of the tracks.
pub const COLUMN: f64 = HALF - ASIDE + 0.42;
/// Half the length of the opening.
const RUN: f64 = 7.;
/// Middles across the opening, towards the wall.
const STAIRS: f64 = -1.;
const BELTS: [f64; 2] = [0.32, 1.32];
/// Half the width of the stairs.
const FLIGHT: f64 = 0.8;
const TILE: u32 = 0xdfe5e2;
const RAIL: u32 = 0xcdd3d4;

/// `way` is the way down along the course and `out` the side of the wall.
#[allow(clippy::too_many_arguments)]
pub fn descend(b: &Batch, d: f64, x: f64, f: f64, roof: f64, labels: &Signs, way: f64, out: f64, hall: bool) {
    let low = f - UNDERPASS_DROP;
    let at = |t: f64| d + way * t;
    let across = |q: f64| x + out * q;
    // Granite steps with a landing half way.
    let count = 38.;
    let riser = UNDERPASS_DROP / count;
    for i in js::range(0., count) {
        let landing = if i == 18. { 1.14 } else { 0. };
        let t = -RUN + (i + 0.5) * 0.32 + (if i > 18. { 1.14 } else { 0. }) + landing / 2.;
        let top = f - (i + 1.) * riser;
        b.box_(Mat::GRANITE, at(t), across(STAIRS), top - 0.115, 2. * FLIGHT - 0.04, 0.23, 0.322 + landing, 0xb7b7b2);
        b.box_(Mat::STEEL, at(t - 0.137 - landing / 2.), across(STAIRS), top + 0.002, 2. * FLIGHT - 0.06, 0.008, 0.04, 0xd6d4d0);
    }
    // A handrail on the wall and a railing towards the escalators.
    let bends = [[-RUN, f], [-RUN + 5.76, f - 18. * riser], [-RUN + 7.22, f - 19. * riser], [RUN - 0.4, low]];
    for q in [STAIRS - FLIGHT + 0.08, STAIRS + FLIGHT] {
        for p in bends.windows(2) {
            b.rod(Mat::CHROME, b.coord(at(p[0][0]), across(q), p[0][1] + 0.9), b.coord(at(p[1][0]), across(q), p[1][1] + 0.9), 0.024, RAIL, 0.);
        }
    }
    let n = js::round(UNDERPASS_DROP / 0.2);
    let run = UNDERPASS_DROP / js::tan(PI / 6.);
    let head = -RUN + 1.05;
    let foot = head + run;
    let climb = Climb { b, d: at(foot), way: -way, f: low, steps: n, run: run / n, rise: UNDERPASS_DROP / n, drift: 0., crest: true };
    for q in BELTS {
        for i in js::range(0., n) {
            // Wide enough to be read as a way out (register_exits).
            let h = f - UNDERPASS_DROP * (i + 1.) / n;
            b.box_(Mat::RUBBER, at(head + run * (i + 0.5) / n), across(q), h - 0.13, 0.98, 0.2, run / n + 0.006, 0x1f2325);
        }
        climb.treads(across(q), 0.82);
        climb.plate(across(q), 0.86);
        for o in [-0.46, 0.46] {
            climb.side(across(q + o), Side::Glass(0xb9cbc8));
        }
    }
    let wide = 2. * HALF;
    b.box_(Mat::RUBBER, at((foot + RUN) / 2.), x, low - 0.066, wide, 0.132, RUN - foot + 0.3, 0x313339);
    b.box_(Mat::RUBBER, d, x, low - 0.24, wide, 0.039, 2. * RUN, 0x202423);
    // Pale tiles line the well and stand to the waist round it.
    let cap = f + 1.12;
    for k in [-1., 1.] {
        b.box_(Mat::BASE, d, x + k * HALF, (low + f) / 2., 0.052, f - low, 2. * RUN, TILE);
        b.box_(Mat::BASE, d, x + k * (HALF + 0.06), f + 0.55, 0.12, 1.1, 2. * RUN + 0.1, TILE);
        b.box_(Mat::BASE, d, x + k * (HALF + 0.06), cap, 0.16, 0.04, 2. * RUN + 0.14, 0xc9cfcd);
    }
    b.box_(Mat::BASE, at(RUN + 0.02), x, f + 0.55, wide + 0.24, 1.1, 0.12, TILE);
    b.box_(Mat::BASE, at(RUN + 0.02), x, cap, wide + 0.28, 0.04, 0.16, 0xc9cfcd);
    b.box_(Mat::CEMENT, at(RUN + 0.05), x, (f - 0.15 + low + 2.5) / 2., wide, f - 0.15 - low - 2.5, 0.1, TILE);
    if hall {
        // Somebody on foot goes on through a door into the hall (bridge_hall.rs).
        b.box_(Mat::GRANITE, at(RUN + 0.08), x, low - 0.066, wide, 0.132, 0.24, 0xb7b7b2);
    }
    b.box_(Mat::BUMPS, at(-RUN - 0.4), x, f + 0.013, wide, 0.025, 0.4, WHITE);
    for o in [-0.8, 0.8] {
        b.box_(Mat::STEEL, at(-7.15), x + o, (roof + f + 2.39) / 2., 0.047, roof - f - 2.39, 0.044, 0x777f89);
    }
    b.box_(Mat::RUBBER, at(-7.15), x, f + 2.39, 2.35, 0.57, 0.19, 0x141e26);
    b.face(labels.exit, at(-7.25), x, f + 2.39, 2.28, 0.535, if way > 0. { 0. } else { PI }, WHITE, 0.);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The flights lie side by side inside the opening, and the columns pass outside its wall.
    #[test]
    fn flights_share_the_opening() {
        let spans = [(STAIRS, FLIGHT), (BELTS[0], 0.49), (BELTS[1], 0.49)].map(|(q, half)| [q - half, q + half]);
        assert!(spans[0][0] >= -HALF && spans[2][1] <= HALF, "{spans:?}");
        for p in spans.windows(2) {
            assert!(p[0][1] < p[1][0], "{spans:?}");
        }
        assert!(COLUMN - 0.192 > HALF - ASIDE + 0.12);
    }
}
