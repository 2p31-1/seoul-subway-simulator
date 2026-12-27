use crate::course::Platform;
use crate::js;
use crate::scene::geometry::*;
use crate::material::WEB_LOOK;
use crate::scene::seoul_facades::{FOLIAGE, tree};
use crate::scene::stations::ansan_line::station_key;
use crate::scene::avenue_trees::shrub;
use crate::scene::flora::Shrub;

// Singil Oncheon: a dense row of conifers follows the outer railings of the
// platforms a few metres away, with tops a little above the heads of the
// passengers (#6692, #6693, #6696, #46524). The station building takes the middle of one side.
// Spacing, height and girth are estimates.
const PITCH: f64 = 1.7;
/// From the outer edge of the deck to the trunks.
const GAP: f64 = 4.2;
/// Tops above the floor of the platform.
const RISE: f64 = 2.2;
/// Half the length of the building and its forecourt, and its side towards Oido.
const BUILDING: f64 = 27.;
/// The building itself and the stairs beside it, from the station towards Oido.
const FRONT: [f64; 2] = [-49., -1.];

/// `lo` and `hi` are the outer edges of the platforms, `f` is their floor.
pub fn platform_hedge(b: &Batch, st: &Platform, lo: f64, hi: f64, f: f64) {
    let c = &*b.course;
    if station_key(&c.line.code, &st.stop.code) != ("K4", "454") || !b.kit.has(FOLIAGE) {
        return;
    }
    // Counted from the station towards Oido, so both directions share the trees.
    let sense = c.dir;
    for side in [-1., 1.] {
        let s = side * sense * c.layout_sign(st.d);
        let rng = random(4540. + side);
        let n = js::floor(st.half / PITCH);
        for i in js::range_to(-n, n) {
            let at = i * PITCH;
            let (sway, tall, girth) = (rng.next(), rng.next(), rng.next());
            if side > 0. && js::abs(at) < BUILDING || at > FRONT[0] && at < FRONT[1] {
                continue;
            }
            let d = st.d + at * sense;
            let x = if s < 0. { lo - GAP - sway * 0.7 } else { hi + GAP + sway * 0.7 };
            let foot = c.surface_level(d) - c.frame(d).y;
            // A bank higher than the platform carries no hedge of its own.
            if foot > f - 0.5 {
                continue;
            }
            let height = f + RISE + tall * 1.1 - foot;
            let p = b.coord(d, x, foot);
            if WEB_LOOK {
                tree(b, p.x, p.y, p.z, height, &rng, 2.5 + girth * 0.9, false);
            } else {
                let wide = 1.8 + girth * 0.7;
                let (turn, light) = (rng.next() * js::PI * 2., 0.88 + 0.2 * rng.next());
                shrub(b, Shrub::Cypress, p, turn, [wide, height, wide], light);
            }
        }
    }
}
