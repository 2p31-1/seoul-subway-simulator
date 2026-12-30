//! Way in 3 of Wolgye (118) at the southern end of the platforms, photographs
//! 20242 and 27044: a house of pale blue plates that climbs with its escalator,
//! a stair under a tube of green glass beside the tracks, and the blue roofed
//! bridge they lead to.
//!
//! The plan is OSM 624711398, straightened. The stair is as high as the hall of
//! the app. The bridge is seen from the south only, so its other sides repeat
//! that one. The arm in the east (way in 4) is not built.
use super::street_face::{StreetFace, board, chord, entrance_board, spaced};
use crate::canvas::css;
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const PLATE: u32 = 0xa9b9c6;
const JOINT: u32 = 0x7d8c98;
const ROOF: u32 = 0x4f86c2;
const TRIM: u32 = 0xdfe6ea;
const PANE: u32 = 0x4c5347;
const TUBE: u32 = 0x5f9f90;
const RIB: u32 = 0x8b8478;
const HALF: f64 = 24.2;
/// Wall between the escalator and the stair, and the side of the tracks.
const SPLIT: f64 = -2.6;
const DEEP: f64 = -5.4;
/// Foot and head of the slope, and the front of the bridge.
const FOOT: f64 = 22.4;
const HEAD: f64 = 3.2;
const FACE: f64 = -10.2;
/// Far end of the bridge.
const EAST: f64 = -24.4;

// Keep the shoulder out of both lower flights (20242). Only reserve the
// first half-flight from the south portal, plus the common 3 m at each
// end. The upper half climbs over the bank. Include the 50 mm tile return.
pub(super) const PLOT: super::stair_plots::Plot = super::stair_plots::Plot {
    left: [7134.7, -7294. - (FOOT - HEAD) / 2.],
    right: [7134.7, -7294.],
    deep: 0.05 - DEEP,
};

#[cfg(test)]
#[test]
fn wolgye_three_keeps_both_lower_flights_free_of_the_bank() {
    use super::stair_plots::{at_stairs, slope_room};
    if crate::material::WEB_LOOK {
        assert!(!at_stairs(7139., -7294., 0.05));
        return;
    }
    let mut found = false;
    for e in crate::scene::subway_entrances::entrances_near(7138.7, -7293.6) {
        if e.node == "3404991214" {
            assert!(at_stairs(e.x, e.z, 0.01));
            found = true;
        } else {
            assert!(!at_stairs(e.x, e.z, 3. + 0.5 * e.width.hypot(e.length)));
        }
    }
    assert!(found);
    // Street, escalator, stair and the nearest rail. Sample the western
    // shoulder using the two adjacent survey points of the return track.
    for z in [-7306.5, -7303.6, -7295.8, -7294., -7291.1] {
        let rail = 7141.8 + 0.6 * (z + 7314.8) / 38.9;
        let top = rail - 1.72;
        assert!(!at_stairs(7134.5, z, 0.19));
        for x in [7134.71, 7136., 7137.45, 7140.05, 7140.14] {
            assert!(at_stairs(x, z, 0.001));
        }
        assert!(!at_stairs(rail, z, 1.72));
        let here = [top, z];
        let room = slope_room(here, [top - 1., z]);
        // Even the minimum stretch of the 4.18 m shoulder stops short.
        let edge = top - room.max(4.18 * 0.005);
        let rim = if z == -7294. { 7140.22 } else { 7140.15 };
        assert!(edge > rim);
        assert!(slope_room(here, [top + 1., z]) > 25.);
    }
    // Leave the upper bridge, the street and the freestanding sign clear.
    for [x, z] in [[7139., -7315.], [7131.5, -7294.], [7139.1, -7288.6], [7138., -7288.6]] {
        assert!(!at_stairs(x, z, 0.5));
    }
}

/// 선로의 바닥판, 자갈, 풀이 아래쪽 계단과 그 입구 안으로 들어오지 않는다. 바닥판의 가장자리는 레일에서 2.72 m라 0.7 m 들어와 있었다.
#[cfg(test)]
#[test]
fn the_bed_stays_out_of_the_lower_flight_of_wolgye_three() {
    use crate::course::Course;
    use crate::material::{Surfaces, WEB_LOOK};
    use crate::scene::pieces::pieces;
    use crate::scene::way::track_section;
    use crate::scene::wayside::cross_section;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};
    use std::sync::Arc;
    if WEB_LOOK {
        return;
    }
    let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
    let kit = Surfaces::open();
    let mut wrong: Vec<String> = vec![];
    for line in ["K1", "K1S"] {
        for dir in [1.0_f64, -1.0_f64] {
            let start = if dir > 0.0_f64 { 0 } else { data.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(&data, line, start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let st = c.stations.iter().find(|s| s.stop.name == "월계").unwrap();
            let (at, _) = cross_section(&c, 7139.0_f64, -7297.0_f64, st.d);
            let rail: f64 = c.frame(at).y;
            let model = track_section(&c, &kit, at - 20.0_f64, at + 20.0_f64).model;
            let mut near: usize = 0;
            for p in pieces(&model) {
                near += usize::from(p.points.iter().any(|q| (7140.2_f64..7143.0_f64).contains(&q.x) && (-7303.0_f64..-7291.2_f64).contains(&q.z)));
                let inside = p.points.iter().find(|q| {
                    (7134.8_f64..7140.1_f64).contains(&q.x) && (-7303.0_f64..-7291.2_f64).contains(&q.z) && (rail - 1.4_f64..rail + 0.2_f64).contains(&q.y)
                });
                if let Some(q) = inside {
                    wrong.push(format!("{line} {dir:+}: {:.2} {:.2} {:.2}, 레일 {rail:.2}", q.x, q.y, q.z));
                }
            }
            assert!(near > 0_usize, "{line} {dir:+}: 계단 옆의 노반을 보지 못함");
        }
    }
    assert!(wrong.is_empty(), "{}곳 {:#?}", wrong.len(), &wrong[..wrong.len().min(12)]);
}

/// Wall on the street in the west, from north to south.
fn axis(t: f64) -> Frame {
    chord([7134.7, -7342.4], [7134.7, -7294.], t)
}
/// `floor` is the level of the hall over the tracks.
pub fn wolgye_exit(b: &Batch, floor: f64) {
    b.on_axis(axis, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        let high = floor - f.level;
        house(&f, high);
        stair(&f, high);
        bridge(&f, high);
        street(&f);
    });
}
fn slope(a: f64, high: f64) -> f64 {
    high * js::max(0., js::min(1., (FOOT - a) / (FOOT - HEAD)))
}
/// Joints between the plates, over a rectangle of the wall.
fn joints(f: &StreetFace, [a, z]: [f64; 2], v: f64, top: impl Fn(f64) -> f64, low: f64) {
    for x in js::upto(a + 1.2, z, 1.2) {
        f.rod([x, v, low], [x, v, top(x)], 0.012, JOINT);
    }
    for y in js::upto(low + 0.9, js::max(top(a), top(z)), 0.9) {
        // Only as far as the wall is higher than the joint.
        let mut from = None;
        for x in js::through(a, z, 0.6) {
            if top(x) > y {
                from = Some((from.map_or(x, |(p, _)| p), x));
            }
        }
        if let Some((p, q)) = from.filter(|(p, q)| q > p) {
            f.rod([p, v, y], [q, v, y], 0.012, JOINT);
        }
    }
}
fn house(f: &StreetFace, high: f64) {
    let top = |a: f64| slope(a, high) + 3.3;
    let (from, to, low) = (-1.2, 22.6, -0.6);
    let n = 12.;
    let at = |i: f64| HEAD + (to - HEAD) * i / n;
    // Wall under the slope, with windows that climb along it.
    for i in js::range(0., n) {
        let (p, q) = (at(i), at(i + 1.));
        for v in [0., SPLIT] {
            f.quad(PANEL, [[p, v, low], [q, v, low], [q, v, top(q)], [p, v, top(p)]], PLATE, 2.4);
        }
        f.quad(PANEL, [[p, 0.1, top(p)], [q, 0.1, top(q)], [q, SPLIT, top(q)], [p, SPLIT, top(p)]], ROOF, 1.2);
        if (1. ..11.).contains(&i) {
            let (g, h) = (slope(p, high), slope(q, high));
            f.quad(f.glass(), [[p, 0.02, g + 0.7], [q, 0.02, h + 0.7], [q, 0.02, h + 2.1], [p, 0.02, g + 2.1]], PANE, 2.4);
            for x in [p, (p + q) / 2.] {
                f.rod([x, 0.03, slope(x, high) + 0.7], [x, 0.03, slope(x, high) + 2.1], 0.035, 0x9ba39f);
            }
            for o in [0.7, 1.4, 2.1] {
                f.rod([p, 0.03, g + o], [q, 0.03, h + o], 0.03, 0x9ba39f);
            }
        }
    }
    joints(f, [HEAD, to], 0.004, top, 0.);
    for v in [0.1, SPLIT] {
        f.rod([HEAD, v, top(HEAD) + 0.05], [to, v, top(to) + 0.05], 0.13, TRIM);
    }
    // Seams of the sheet metal.
    for i in js::range(1., 6.) {
        let v = SPLIT * i / 6.;
        f.rod([HEAD, v, top(HEAD) + 0.03], [to, v, top(to) + 0.03], 0.03, 0x8db4de);
    }
    // Head of the house on pillars, open to the street below.
    f.slab(PANEL, [from, HEAD], [SPLIT, 0.], [high - 1.4, high + 3.3], PLATE);
    joints(f, [from, HEAD], 0.004, |_| high + 3.3, high - 1.4);
    f.slab(PANEL, [from - 0.1, HEAD + 0.1], [SPLIT - 0.1, 0.12], [high + 3.3, high + 3.55], TRIM);
    f.slab(PANEL, [HEAD, HEAD + 0.12], [SPLIT, 0.], [low, high], 0x5d666c);
    for x in [from + 0.35, from + 2.2] {
        for v in [-0.3, SPLIT + 0.3] {
            f.box_(PANEL, x, v, (high - 2.) / 2., 0.5, high - 0.8, 0.5, PLATE);
        }
    }
    // Block with the way in to the escalator.
    let (a, z, y) = (to, HALF + 0.2, 3.1);
    f.slab(PANEL, [a, z], [-0.55, 0.12], [low, y], PLATE);
    f.slab(PANEL, [a, z], [SPLIT, SPLIT + 0.45], [low, y], PLATE);
    f.slab(PANEL, [a - 0.1, z + 0.12], [SPLIT - 0.05, 0.25], [y, y + 0.95], 0xc3d0d9);
    f.slab(PANEL, [a - 0.16, z + 0.18], [SPLIT - 0.1, 0.3], [y + 0.95, y + 1.05], TRIM);
    f.slab(PANEL, [a - 1.2, a - 1.1], [SPLIT + 0.4, -0.5], [low, y], 0x2c3336);
    f.slab(Mat::BASE, [a - 1.2, z], [SPLIT + 0.4, -0.5], [-0.05, 0.02], 0x8c8f8e);
    for v in [-0.85, SPLIT + 0.75] {
        f.slab(Mat::RUBBER, [a - 1.1, z - 0.5], [v - 0.05, v + 0.05], [0.9, 1.], 0x202428);
        f.slab(f.glass(), [a - 1.1, z - 0.55], [v - 0.02, v + 0.02], [0.05, 0.9], 0x6f7d80);
    }
    f.quad(f.glass(), [[z, 0.25, y - 0.1], [z, SPLIT - 0.35, y - 0.1], [z + 1., SPLIT - 0.35, y - 0.3], [z + 1., 0.25, y - 0.3]], 0x6b5f55, 1.);
    f.rod([z + 1., 0.25, y - 0.3], [z + 1., SPLIT - 0.35, y - 0.3], 0.04, 0xc9ced0);
    // Downpipes and yellow tape on the wall.
    for x in [6.4, 19.5] {
        f.rod([x, 0.09, low], [x, 0.09, top(x) - 0.4], 0.05, 0xb7bcbe);
    }
}
fn stair(f: &StreetFace, high: f64) {
    let (inner, outer) = (SPLIT - 0.1, DEEP);
    let mid = (inner + outer) / 2.;
    let half = (inner - outer) / 2.;
    let arc = |j: f64| {
        let t = PI * j / 10.;
        [mid + half * js::cos(t), 2.2 + 1.35 * js::sin(t)]
    };
    let (a, z, n) = (HEAD - 2.5, HALF, 16.);
    let at = |i: f64| a + (z - a) * i / n;
    let y = |x: f64| slope(x, high);
    for i in js::range(0., n) {
        let (p, q) = (at(i), at(i + 1.));
        for j in js::range(0., 10.) {
            let ([u, g], [v, h]) = (arc(j), arc(j + 1.));
            f.quad(f.glass(), [[p, u, y(p) + g], [q, u, y(q) + g], [q, v, y(q) + h], [p, v, y(p) + h]], TUBE, 2.4);
            f.rod([p, u, y(p) + g], [p, v, y(p) + h], 0.05, RIB);
        }
        for j in [2., 5., 8.] {
            let [u, g] = arc(j);
            f.rod([p, u, y(p) + g], [q, u, y(q) + g], 0.03, RIB);
        }
        // Side of the tracks: plates below, panes above.
        f.quad(PANEL, [[p, outer, y(p) - 0.6], [q, outer, y(q) - 0.6], [q, outer, y(q) + 1.], [p, outer, y(p) + 1.]], 0x5a6664, 2.4);
        f.quad(f.glass(), [[p, outer, y(p) + 1.], [q, outer, y(q) + 1.], [q, outer, y(q) + 2.2], [p, outer, y(p) + 2.2]], 0x3f8a72, 2.4);
        for o in [1., 2.2] {
            f.rod([p, outer, y(p) + o], [q, outer, y(q) + o], 0.05, 0x3d4f48);
        }
        f.rod([p, outer, y(p) + 1.], [p, outer, y(p) + 2.2], 0.04, 0x3d4f48);
        f.quad(PANEL, [[p, inner, y(p) - 0.45], [q, inner, y(q) - 0.45], [q, outer, y(q) - 0.45], [p, outer, y(p) - 0.45]], 0x9a9c98, 2.4);
    }
    let count = js::max(1., js::round(high / 0.168));
    let go = (FOOT - HEAD) / count;
    for i in js::range(0., count) {
        let x = FOOT - (i + 0.5) * go;
        f.box_(Mat::BASE, x, mid, (i + 1.) * high / count - 0.15, go + 0.02, 0.3, half * 2. - 0.1, 0xb1ada4);
    }
    f.slab(PANEL, [a, HEAD], [outer, inner], [high - 0.45, high], 0xaaa69d);
    for v in [inner - 0.12, outer + 0.12] {
        f.rod([HEAD, v, high + 0.9], [FOOT, v, 0.9], 0.03, 0xc5cacb);
    }
    // Pillars under the upper half.
    for x in [5., 11.] {
        f.box_(PANEL, x, mid, (y(x) - 1.2) / 2., 0.5, js::max(0.3, y(x) + 0.2), 0.5, 0xa9aeb0);
    }
    // Mouth: a stouter hoop, tiles at the side of the tracks, the name.
    for j in js::range(0., 10.) {
        let ([u, g], [v, h]) = (arc(j), arc(j + 1.));
        f.rod([z, u, g], [z, v, h], 0.12, 0x9aa3a0);
    }
    for v in [inner, outer] {
        f.rod([z, v, -0.3], [z, v, 2.2], 0.12, 0x9aa3a0);
    }
    f.slab(PANEL, [z - 0.5, z + 0.1], [outer - 0.05, outer + 0.2], [-0.4, 2.3], 0xb9a58a);
    let sign = entrance_board(f.b, "wolgye-way-in-3", &[("118", "#2a62b8")], ["월계", "Wolgye", "月溪"], "3");
    f.box_(Mat::PAINT, z + 0.12, mid, 2.45, 0.1, 0.42, half * 2. + 0.1, 0x1d4f9e);
    f.side_sign(sign, z + 0.19, mid, 2.45, half * 2., half * 2. * 176. / 1536., 1.);
}
/// Gallery at the head of the stair and the bridge over the tracks.
fn bridge(f: &StreetFace, high: f64) {
    let (sill, head, eave) = (high + 1., high + 2.5, high + 3.1);
    let band = |a: [f64; 2], v: [f64; 2]| {
        f.slab(PANEL, a, v, [high - 1., sill], PLATE);
        f.slab(PANEL, a, v, [head, eave], PLATE);
    };
    // Glass between posts in a wall along `a` (`side`) or along `v`.
    let panes = |[p, q]: [f64; 2], at: f64, side: bool| {
        let n = js::max(1., js::round((q - p) / 1.6));
        if side {
            f.slab(f.glass(), [p, q], [at - 0.03, at + 0.03], [sill, head], PANE);
        } else {
            f.slab(f.glass(), [at - 0.03, at + 0.03], [p, q], [sill, head], PANE);
        }
        for i in js::range_to(0., n) {
            let x = p + (q - p) * i / n;
            let (a, v) = if side { (x, at) } else { (at, x) };
            f.box_(PANEL, a, v, (sill + head) / 2., 0.12, head - sill, 0.12, TRIM);
        }
    };
    let back = -HALF;
    let deck = high - 0.96;
    // Gallery along the street.
    f.slab(PANEL, [FACE, -1.2], [DEEP, 0.], [deck, high], 0xa6a8a6);
    for v in [-0.08, DEEP + 0.08] {
        band([FACE, -1.2], [v - 0.08, v + 0.08]);
        panes([FACE, -1.2], v, true);
    }
    // Bridge.
    f.slab(PANEL, [back, FACE], [EAST, 0.], [deck, high], 0xa6a8a6);
    for a in [back + 0.08, FACE - 0.08] {
        band([a - 0.08, a + 0.08], [EAST, 0.]);
        panes([EAST, 0.], a, false);
    }
    for v in [-0.08, EAST + 0.08] {
        band([back, FACE], [v - 0.08, v + 0.08]);
        panes([back, FACE], v, true);
    }
    // Low blue roofs, and a higher one with its gable to the south.
    let roof = |[a, z]: [f64; 2], [u, v]: [f64; 2], y: f64, rise: f64| {
        let m = (u + v) / 2.;
        for w in [u, v] {
            f.quad(PANEL, [[a, w, y], [z, w, y], [z, m, y + rise], [a, m, y + rise]], ROOF, 1.2);
            f.rod([a, w, y], [z, w, y], 0.1, TRIM);
            for x in [a, z] {
                f.rod([x, w, y], [x, m, y + rise], 0.1, TRIM);
            }
            for x in js::upto(a + 1., z, 1.) {
                f.rod([x, w, y + 0.02], [x, m, y + rise + 0.02], 0.025, 0x8db4de);
            }
        }
        for x in [a, z] {
            f.quad(PANEL, [[x, u, y], [x, v, y], [x, m, y + rise], [x, m, y + rise]], PLATE, 2.4);
        }
    };
    roof([FACE - 0.4, HEAD - 0.2], [SPLIT - 0.2, 0.3], eave + 0.02, 0.5);
    roof([FACE - 0.4, -1.], [DEEP - 0.3, SPLIT - 0.2], eave + 0.02, 0.5);
    let (u, v) = (-20., -8.5);
    f.slab(PANEL, [back, FACE], [EAST - 0.2, u], [eave, eave + 0.35], ROOF);
    f.slab(PANEL, [back, FACE], [v, 0.2], [eave, eave + 0.35], ROOF);
    f.slab(PANEL, [back, FACE], [u, v], [eave, eave + 0.9], PLATE);
    roof([back - 0.3, FACE + 0.3], [u - 0.4, v + 0.4], eave + 0.9, 2.1);
    for (p, q) in [(-18.6, -15.), (-13.5, -9.9)] {
        f.slab(f.glass(), [FACE + 0.31, FACE + 0.35], [p, q], [eave + 0.95, eave + 1.75], PANE);
        for w in js::through(p, q, 1.2) {
            f.box_(PANEL, FACE + 0.35, w, eave + 1.35, 0.06, 0.8, 0.07, TRIM);
        }
    }
    // Pillars, wherever no track is near.
    for a in [back + 1.5, (back + FACE) / 2., FACE - 1.5, -3.] {
        for v in [-0.7, EAST + 0.7] {
            let foot = f.ground(a, v);
            if f.free(a, v, 1.) && deck - foot > 2. && (v > -1. || a < FACE) {
                f.box_(PANEL, a, v, (foot - 0.6 + deck) / 2., 0.7, deck - foot + 0.6, 0.7, 0xb3b8ba);
            }
        }
    }
}
/// Paving, hoops against parked cars and the pillar with the name.
fn street(f: &StreetFace) {
    let worn = f.worn();
    f.pave(worn, [HALF - 1.5, HALF + 3.], [DEEP, 0.2], 0xaaa59a, 2.4, 0.01);
    for a in js::through(5., 23.5, 3.7) {
        let y = f.ground(a, 0.4);
        for x in [-0.4, 0.4] {
            f.pole(Mat::PAINT, a + x, 0.4, [y - 0.1, y + 0.55], 0.05, 0xe0b52c);
        }
        f.rod([a - 0.4, 0.4, y + 0.55], [a + 0.4, 0.4, y + 0.55], 0.05, 0x26282a);
    }
    // 뒤의 담(street_wall.rs, x 7138.7부터)에 닿지 않고 그 앞에 선다(20242).
    let (a, v) = (HALF + 5.4, -3.3);
    let y = f.ground(a, v);
    f.box_(PANEL, a, v, y + 1.2, 0.35, 2.6, 0.95, 0x33302f);
    f.box_(PANEL, a, v, y + 4.2, 0.35, 3.4, 0.95, 0x1d4f9e);
    let sign = board(f.b, "wolgye-pillar", [256., 916.], 0.5, |p, w, h| {
        p.set_fill_style(css("#1d4f9e"));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css("#fff"));
        for (i, text) in ["월", "계", "역"].into_iter().enumerate() {
            spaced(p, text, [w / 2., h * (0.2 + i as f64 * 0.17)], w * 0.6, 0., w * 0.9);
        }
        for (text, y, tall) in [("Wolgye", 0.7, 0.17), ("Station", 0.765, 0.17), ("月溪站", 0.835, 0.15), ("ウォルゲ駅", 0.9, 0.15)] {
            spaced(p, text, [w / 2., h * y], w * tall, 0., w * 0.9);
        }
    });
    for s in [-1., 1.] {
        f.side_sign(sign, a + s * 0.18, v, y + 4.2, 0.93, 3.33, s);
    }
}
