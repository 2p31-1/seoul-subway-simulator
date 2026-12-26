//! Line 6 from Digital Media City to Daeheung: the name plaques on both faces
//! of the middle wall of Gwangheungchang, the two tones of tiles in the ticket
//! hall of Mangwon, the stone house over its exit 1, the broad open exits of
//! World Cup Stadium and the high steps of exit 4 of Mapo-gu Office. Kinds of
//! things and colours are read off the photographs named at each piece. Sizes
//! and places are estimates in metres.
use super::exit_form::{PANE, Site, exit_form, steps_reach};
use super::k6_survey::both;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::concourse::Hall;
use crate::scene::geometry::*;
use crate::scene::platform_finish::Wall;
use crate::scene::subway_entrances::Entrance;

/// Both faces of the wall between the tracks name the next stop on their right:
/// 3228 shows Daeheung there, 319 and 3903 the other face with Sangsu.
pub fn bored(route: &str, code: &str) -> bool {
    !WEB_LOOK && (route, code) == ("K6", "624")
}

/// Mangwon: white tiles over yellow ones on the side walls of the ticket hall
/// (11687, 51457). The walls along the stairs are yellow all the way up (11680,
/// 51468). `runs` holds the free lengths of the left and of the right wall.
pub fn walls(b: &Batch, id: &str, hall: &Hall, top: f64, facing: Wall, runs: &[Vec<[f64; 2]>; 2]) {
    if WEB_LOOK || !b.course.line.code.starts_with("K6") || id != "621" {
        return;
    }
    let &Hall { y, left, right, .. } = hall;
    for (list, x) in runs.iter().zip([left + 0.006, right - 0.006]) {
        for &[a, z] in list.iter().filter(|[a, z]| z - a > 0.1) {
            b.sweep(facing.material(), a, z, &[P(x, y + 1.45), P3(x, top, 0.92)], 0xe0dccf, facing.pitch(), 3.2);
        }
    }
}

// ---- Mangwon, exit 1 ----

/// The house over exit 1 of Mangwon.
pub fn faced(e: &Entrance) -> bool {
    !WEB_LOOK && (e.station, e.exit) == ("망원", "1")
}
/// Its ends across the mouth: a glass wing on the right, black stone on the left.
const HOUSE: [f64; 2] = [-9.2, 3.1];
/// Where the stone meets the wing.
const JOINT: f64 = -5.9;
/// Half the width of the doorway and its height.
const DOOR: [f64; 2] = [1.8, 3.35];
/// Depth of the house behind its front.
const DEEP: f64 = 12.;
/// Whether a tree or a post would stand in that house.
pub fn in_house(e: &Entrance, u: f64, v: f64, radius: f64) -> bool {
    let front = -e.length / 2.;
    faced(e) && u > HOUSE[0] - radius && u < HOUSE[1] + radius && v > front - 0.9 - radius && v < front + DEEP + radius
}
/// Black stone with pale courses round a wide doorway, a white grid beside it,
/// louvres above (20253, 25002). The thin metal roof falls away over the
/// stairs as on its twin over exit 2 (28393). False for any other exit.
pub fn stone_front(b: &Batch, e: &Entrance, s: &Site) -> bool {
    if !faced(e) {
        return false;
    }
    let (point, block) = (s.point, s.block);
    let (black, course, pale, grey) = (0x2b292c, 0x958d84, 0xc4beb4, 0xb3aea6);
    let front = -e.length / 2.;
    let [door, head] = DOOR;
    let [right, left] = HOUSE;
    let (foot, high, thick) = (-0.9, 5., 2.5);
    let wall = |[from, to]: [f64; 2], [low, top]: [f64; 2], color: u32| {
        block(Mat::BASE, (from + to) / 2., (low + top) / 2., front + thick / 2., to - from, top - low, thick, color);
    };
    wall([door, left], [foot, high], black);
    wall([JOINT, -door], [foot, high], black);
    wall([-door, door], [head, high], black);
    // The hall behind the doorway is dark.
    block(Mat::BASE, 0., head / 2., front + thick - 0.1, door * 2., head, 0.1, 0x26282b);
    for i in js::range(1., 8.) {
        let h = i * 0.62;
        let ends = if h < head { [[door, left], [-door - 0.7, -door]] } else { [[door, left], [-door - 0.7, door]] };
        for [from, to] in ends {
            block(Mat::BASE, (from + to) / 2., h, front - 0.01, to - from, 0.08, 0.03, course);
        }
    }
    block(Mat::BASE, 0., (head + high) / 2. + 0.05, front - 0.02, 0.8, high - head - 0.2, 0.05, pale);
    // The grid, five uprights and seven bars.
    let [near, far] = [-door - 0.95, JOINT + 0.35];
    for i in js::range(0., 5.) {
        block(Mat::BASE, near + (far - near) * i / 4., 2.55, front - 0.015, 0.09, 3.5, 0.04, pale);
    }
    for i in js::range(0., 7.) {
        block(Mat::BASE, (near + far) / 2., 0.84 + i * 0.57, front - 0.012, near - far + 0.09, 0.07, 0.03, pale);
    }
    // The roof juts out in front and comes down towards the back.
    let height = |v: f64| {
        let t = js::max(0., (v - front) / DEEP);
        6.45 - 3.7 * js::pow(t, 1.4)
    };
    const PARTS: f64 = 8.;
    let along = |i: f64| front - 0.8 + (DEEP + 0.8) * i / PARTS;
    let (from, to) = (right - 0.3, left + 0.5);
    for i in js::range(0., PARTS) {
        let (v, w) = (along(i), along(i + 1.));
        for (lift, color) in [(0.3, 0xa7a9a8), (0., 0x8f8d88)] {
            let at = |u: f64, v: f64| point(u, height(v) + lift, v);
            both(b, Mat::BASE, [at(from, v), at(to, v), at(to, w), at(from, w)], color);
        }
        for u in [from, to] {
            let at = |v: f64, lift: f64| point(u, height(v) + lift, v);
            both(b, Mat::STEEL, [at(v, 0.), at(w, 0.), at(w, 0.3), at(v, 0.3)], 0xb9b7b0);
        }
    }
    let lip = along(0.);
    block(Mat::STEEL, (from + to) / 2., height(lip) + 0.15, lip, to - from, 0.32, 0.06, 0xb9b7b0);
    // Louvres between the stone and the roof.
    let set = front + 0.35;
    let gap = height(set) - high;
    block(Mat::BASE, (JOINT + left) / 2., high + gap / 2., set + 0.1, left - JOINT, gap, 0.1, 0x4d463f);
    for i in js::range(0., 7.) {
        block(Mat::STEEL, (JOINT + left) / 2., high + 0.1 + (gap - 0.15) * i / 7., set, left - JOINT, 0.05, 0.12, 0x776d62);
    }
    for i in js::range_to(0., 7.) {
        block(Mat::STEEL, JOINT + (left - JOINT) * i / 7., high + gap / 2., set - 0.05, 0.08, gap, 0.1, 0x9b958c);
    }
    for u in [JOINT, left] {
        block(Mat::BASE, u, high + (gap - 0.45) / 2., front + 1.45, 0.1, gap - 0.45, 2.1, 0x4d463f);
    }
    // The wing: glass between slim posts on a wall of grey stone.
    let sill = 1.15;
    let back = front + DEEP - 0.2;
    block(Mat::BASE, (right + JOINT) / 2., (foot + sill) / 2., set, JOINT - right, sill - foot, 0.25, grey);
    block(Mat::BASE, right, (foot + sill) / 2., (set + back) / 2., 0.25, sill - foot, back - set, grey);
    block(Mat::BASE, (right + left) / 2., (foot + height(back)) / 2., back, left - right, height(back) - foot, 0.25, grey);
    let post = |u: f64, v: f64| {
        let top = height(v);
        block(Mat::STEEL, u, (sill + top) / 2., v, 0.07, top - sill, 0.07, 0x8b8f8d);
    };
    let top = height(set);
    both(b, Mat::GLASS, [point(right, sill, set), point(JOINT, sill, set), point(JOINT, top, set), point(right, top, set)], PANE);
    for i in js::range(0., 5.) {
        post(right + (JOINT - right) * i / 5., set);
    }
    for i in js::range(0., PARTS) {
        let [v, w] = [i, i + 1.].map(|k| set + (back - set) * k / PARTS);
        both(b, Mat::GLASS, [point(right, sill, v), point(right, sill, w), point(right, height(w), w), point(right, height(v), v)], PANE);
        post(right, w);
    }
    true
}

// ---- Signs and rails at the exits ----

/// Pillars that stand clear of a wide front: left of the house at Mangwon
/// (20253), and beside the open exits, right of 1 and 2 and left of 3 (2563,
/// 2565, 3723). Someone who walks in has the local +u on the left.
pub fn pole_spot(e: &Entrance) -> Option<[f64; 2]> {
    if WEB_LOOK {
        return None;
    }
    let (front, out) = (-e.length / 2., e.width / 2. + 0.6);
    Some(match (e.station, e.exit) {
        ("망원", "1") => [HOUSE[1] + 0.9, front - 1.2],
        ("월드컵경기장", "1" | "2") => [-out, front + 0.6],
        ("월드컵경기장", "3") => [out, front + 0.6],
        _ => return None,
    })
}
const TUBE: u32 = 0xb7bcbe;
/// Two tubes from one point to another, `[v, height of the ground]` each, with
/// a post at either end and one between.
pub(super) fn fence(b: &Batch, s: &Site, u: f64, from: [f64; 2], to: [f64; 2]) {
    let at = |t: f64, h: f64| (s.point)(u, from[1] + (to[1] - from[1]) * t + h, from[0] + (to[0] - from[0]) * t);
    for h in [0.3, 0.95] {
        b.rod(Mat::STEEL, at(0., h), at(1., h), 0.028, TUBE, 0.);
    }
    for t in [0., 0.5, 1.] {
        b.rod(Mat::STEEL, at(t, 0.), at(t, 0.95), 0.024, TUBE, 0.);
    }
}
pub fn exit(b: &Batch, e: &Entrance, s: &Site) {
    if WEB_LOOK {
        return;
    }
    let front = -e.length / 2.;
    let foot = front - steps_reach(e, exit_form(e).steps) - 0.1;
    let ground = |u: f64, v: f64| Some((s.ground)(u, v) + 0.05).filter(|y| y.is_finite() && js::abs(*y) < 2.5);
    match (e.station, e.exit) {
        // Fences part the ways to four escalators and the stairs between them,
        // under a lamp at either corner (2563, 2565, 2567, 3720, 3722, 3723).
        ("월드컵경기장", _) => {
            let end = js::max(foot - 2.3, front - e.apron[2]);
            for u in [-2.08, -0.72, 0.72, 2.08] {
                if let (Some(near), Some(far)) = (ground(u, foot), ground(u, end)) {
                    fence(b, s, u, [foot, near], [end, far]);
                    fence(b, s, u, [front - 0.35, 0.], [foot, near]);
                }
            }
            for side in [-1., 1.] {
                let (u, v) = (side * (e.width / 2. - 0.13), front + 0.3);
                b.rod(Mat::STEEL, (s.point)(u, 0.9, v), (s.point)(u, 3.35, v), 0.05, 0xd5d8d8, 0.);
                (s.block)(Mat::PAINT, u - side * 0.22, 3.38, v, 0.62, 0.08, 0.26, 0xe3e5e4);
                (s.block)(Mat::LAMP, u - side * 0.26, 3.33, v, 0.42, 0.03, 0.18, 0xfff4dc);
            }
        }
        // Rails climb with the steps from a granite post on either side (435).
        ("마포구청", "4") => {
            for side in [-1., 1.] {
                let u = side * (e.width / 2. - 0.02);
                let Some(low) = ground(u, foot) else { continue };
                let at = |t: f64, h: f64| (s.point)(u, low * t + h, front - 0.2 + (foot - front + 0.2) * t);
                for h in [0.5, 0.95] {
                    b.rod(Mat::STEEL, at(0., h), at(1., h), 0.025, TUBE, 0.);
                }
                for t in [0., 0.33, 0.66] {
                    b.rod(Mat::STEEL, at(t, 0.), at(t, 0.95), 0.022, TUBE, 0.);
                }
                (s.block)(Mat::BASE, u, low + 0.45, foot - 0.12, 0.42, 1.1, 0.42, 0xb3b0a9);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::subway_entrances::entrances;

    #[test]
    fn the_exits_are_on_the_map() {
        if WEB_LOOK {
            return;
        }
        let spots = entrances().filter(|e| pole_spot(e).is_some()).count();
        assert_eq!(spots, 4);
        let house = entrances().find(|e| faced(e)).unwrap();
        assert!(in_house(house, 0., 5., 0.1) && !in_house(house, 8., 5., 0.1));
        assert!(bored("K6", "624") && !bored("K5", "624"));
    }
}
