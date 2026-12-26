//! Line 6 from Gongdeok to Yaksu: tile pictures of two ticket halls, the white
//! and blue tiles of Samgakji, ledges on the vault of Beotigogae and ramps in
//! front of four exits. Colours and kinds of things are read off the
//! photographs named at each piece, places and sizes are estimates.
use super::exit_form::{Site, exit_form, steps_reach};
use super::k3_survey::sheet;
use super::k6_west::fence;
use super::platform_form::Room;
use super::wall_patterns::{WallFace, paint_wall, wall_pattern};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
use crate::scene::platform_finish::Wall;
use crate::scene::subway_entrances::Entrance;

/// Rows of the walls of halls in `hall-patterns.json`.
const ROWS: &str = "K6 hall";
/// Tiles on the free lengths of both side walls. Hyochang Park has stepped pale
/// green courses at the height of the eyes and darker ones near the foot (30549,
/// 40224, 40227), Itaewon single beige tiles strewn over white (30320, 32519,
/// 39557). The order of the tiles is our own.
pub fn walls(b: &Batch, id: &str, hall: &Hall, top: f64, facing: Wall, runs: &[Vec<[f64; 2]>; 2]) {
    if WEB_LOOK || &*b.course.line.code != "K6" {
        return;
    }
    let Some(pattern) = wall_pattern(ROWS, id, 0.) else { return };
    let &Hall { y, gate, left, right, .. } = hall;
    let shade = [(y, 0.82), (y + 1.2, 1.), (top, 0.92)];
    for (i, (x, sign)) in [(left, 1.), (right, -1.)].into_iter().enumerate() {
        for &[a, z] in runs[i].iter().filter(|[a, z]| z - a > 0.3) {
            let half = js::max(js::abs(gate - a), js::abs(z - gate));
            let face = WallFace { a, z, x, sign, floor: y, foot: y, top, centre: gate, half, dir: 1., wall: facing, light: &|_| 1., shade: &shade };
            paint_wall(b, pattern, face);
        }
    }
}

/// Tiles of the walls that stand on the platform and the dado below them, where
/// they differ from the wall across the track. Samgakji has white tiles over
/// blue ones there and brown panels across the track (2925, 26204, 33173).
pub fn standing(route: &str, code: &str) -> Option<[u32; 2]> {
    match (route, code) {
        _ if WEB_LOOK => None,
        ("K6", "628") => Some([0xe0dad0, 0x86b2bd]),
        // White tiles down to the floor, panels across the track (25393, 25395,
        // 25569).
        ("K6", "637") => Some([0xddd6cd, 0xddd6cd]),
        _ => None,
    }
}
/// Height of the blue tiles, three courses in 26204.
pub const DADO: f64 = 0.9;

/// Pale ledges in two staggered rows on the vault of Beotigogae, above the band
/// of the name boards (866, 2686, 2731, 3124, 25191, 28562). `lean` tells how
/// far the wall stands into the room at a height.
pub fn ledges(b: &Batch, r: &Room, lean: &dyn Fn(f64) -> f64, in_well: &dyn Fn(f64, f64, f64) -> bool) {
    const EVERY: f64 = 4.2;
    if WEB_LOOK {
        return;
    }
    for (h, shift) in [(r.f + 2.85, 0.), (r.f + 4.05, EVERY / 2.)] {
        for (x, s) in [(r.wall, 1.), (r.far_wall, -1.)] {
            let x = x + s * (lean(h) + 0.06);
            for i in js::range_to(js::ceil((r.a + 1. - r.d - shift) / EVERY), js::floor((r.z - 1. - r.d - shift) / EVERY)) {
                let d = r.d + shift + i * EVERY;
                if !in_well(d, x, 0.7) {
                    b.box_(Mat::PAINT, d, x, h, 0.14, 0.07, 1.27, 0xd8d0c4);
                }
            }
        }
    }
}

const PAVED: u32 = 0xb4b2ab;
/// Ramps beside the steps in front of the mouth, with steel rails. Someone who
/// walks in has the local +u on the left.
pub fn exit(b: &Batch, e: &Entrance, s: &Site) {
    if WEB_LOOK {
        return;
    }
    let edge = e.width / 2. - 0.03;
    // Both sides of the ramp and the rails along it.
    let (sides, rails): ([f64; 2], [Option<f64>; 2]) = match (e.station, e.exit) {
        // On the right (28496, 30547; 20809).
        ("효창공원앞", "1" | "3") => ([-edge, 0.], [Some(-edge), None]),
        // On the left, wider than the steps (20862, 26385, 27143).
        ("녹사평", "4") => ([-0.3, edge], [Some(edge), None]),
        // The same, without a second rail (20744).
        ("월곡", "5") => ([-0.5, edge], [Some(edge), None]),
        // Without rails (20786, 25699).
        ("봉화산", "4") => ([0.05, edge], [None, None]),
        // In the middle, between two rails (18999, 27148, 28541).
        ("버티고개", "3") => ([-0.75, 1.6], [Some(-0.75), Some(1.6)]),
        _ => return,
    };
    let steps = exit_form(e).steps;
    let front = -e.length / 2.;
    // From the edge of the landing to beyond the lowest step.
    let from = front - js::min(steps_reach(e, 1.), steps_reach(e, steps)) + 0.02;
    let to = js::max(front - steps_reach(e, steps) - 1.6, front - e.apron[2] + 0.1);
    let mid = (sides[0] + sides[1]) / 2.;
    let low = (s.ground)(mid, to) + 0.05;
    if !low.is_finite() || low > -0.05 || low < -1.2 || from - to < 0.6 {
        return;
    }
    let [right, left] = sides;
    let at = |u: f64, h: f64, v: f64| (s.point)(u, h, v);
    sheet(b, Mat::BASE, [at(left, 0.015, from), at(right, 0.015, from), at(right, low, to), at(left, low, to)], PAVED, 1.);
    for u in sides {
        sheet(b, Mat::BASE, [at(u, 0.015, from), at(u, low, to), at(u, low - 0.3, to), at(u, low - 0.3, from)], 0x9f9d96, 1.);
    }
    for u in rails.into_iter().flatten() {
        fence(b, s, u, [from, 0.], [to, low]);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::subway_entrances::entrances;
    #[test]
    fn the_exits_are_on_the_map() {
        for (station, exit) in [("효창공원앞", "1"), ("효창공원앞", "3"), ("녹사평", "4"), ("버티고개", "3")] {
            assert!(entrances().any(|e| e.station == station && e.exit == exit), "{station} {exit}");
        }
    }
    #[test]
    fn two_halls_have_pictures() {
        for id in ["627", "630"] {
            assert!(wall_pattern(ROWS, id, 0.).is_some(), "{id}");
        }
    }
}
