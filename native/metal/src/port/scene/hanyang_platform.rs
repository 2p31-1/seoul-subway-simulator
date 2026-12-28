//! src/scene/hanyang-platform.ts
use super::geometry::*;
use super::hanyang_yard::{hanyang_outer, hanyang_side, hanyang_yard};
use super::open_station::{Apron, well_centre};
use super::stations::landing::{FLOOR, Landing, walls};
use super::rail_ground::{rail_bank, rail_foot};
use super::stations::line_sheds::latticed;
use super::stations::station_yard::exit_board;
use crate::course::Platform;
use crate::geom::Vector3;
use crate::js::{self, PI};
use crate::material::Mat;

// Hanyang Univ. at Ansan. OSM 504324535 (brick hall), 842930002
// (platform link), 498614226 (plaza stairs) and 700446438 (road crossing).
// Heights, stairs and cladding are estimated from exterior photographs.
/// Half the length of the passage over the tracks, along the line.
pub const PASSAGE: f64 = 7.9;
/// Depth of the house over the foot of the stairs.
const HOUSE: f64 = 6.;
/// Height of the eaves of the house at Hanyang University at Ansan.
const HOUSE_EAVES: f64 = 5.2;
/// Exit 2 (46475). Granite pillars with dark feet carry an arched roof with a glazed
/// gable over the foot of the stairs. `u` runs along the front to the left of someone
/// who walks in, `v` inwards from the middle. Sizes are read from the people in the picture.
fn house(b: &Batch, w: f64, l: f64, point: &dyn Fn(f64, f64, f64) -> Vector3, block: &dyn Fn(Mat, f64, f64, f64, f64, f64, f64, u32)) {
    const PANEL: u32 = 0xcfcdc8;
    const TRIM: u32 = 0xb9bab7;
    let (front, back) = (-l / 2., l / 2.);
    let half = w / 2. + 0.55;
    let eaves = HOUSE_EAVES;
    // Pillar left of the middle, as seen from the street.
    let inner = [(half - 0.4, 0.8), (0.75, 0.9), (0.4 - half, 0.8)];
    for (u, w) in inner {
        block(Mat::BASE, u, 0.9, front + 0.4, w + 0.03, 1.8, 0.83, 0x77706c);
        block(Mat::BASE, u, (1.8 + eaves) / 2., front + 0.4, w, eaves - 1.8, 0.8, PANEL);
        for h in [2.9, 4.] {
            block(Mat::RUBBER, u, h, front - 0.002, w, 0.02, 0.01, 0x8b8a86);
        }
    }
    for (u0, u1) in [(half - 0.8, 1.2), (0.3, 0.8 - half)] {
        // Louvres over each opening.
        let (u, w) = ((u0 + u1) / 2., js::abs(u0 - u1));
        block(Mat::BASE, u, eaves - 0.45, front + 0.5, w, 0.9, 0.1, 0x6f7471);
        for i in js::range(0., 7.) {
            block(Mat::STEEL, u, eaves - 0.84 + i * 0.13, front + 0.42, w, 0.05, 0.09, 0xaeb2b0);
        }
        block(Mat::LAMP, u, eaves - 1., (front + back) / 2. + 0.4, 0.12, 0.05, l * 0.6, 0xf3f4e6);
    }
    // Side walls: granite below, framed glass above.
    for k in [-1., 1.] {
        let u = k * (half - 0.08);
        block(Mat::BASE, u, 0.55, 0., 0.16, 1.1, l, 0x8b8681);
        let n = 5.;
        let bay = (l - 0.8) / n;
        for i in js::range(0., n) {
            let v = front + 0.8 + (i + 0.5) * bay;
            block(Mat::GLASS, u, (1.1 + eaves) / 2., v, 0.04, eaves - 1.1, bay, 0x7fa3a0);
            block(Mat::STEEL, u, (1.1 + eaves) / 2., v + bay / 2., 0.1, eaves - 1.1, 0.08, 0x9aa09f);
        }
        for h in [1.1, 3.1] {
            block(Mat::STEEL, u, h, 0.4, 0.1, 0.08, l - 0.8, 0x9aa09f);
        }
        block(Mat::PAINT, k * half, eaves + 0.15, 0., 0.5, 0.3, l + 0.7, PANEL);
    }
    block(Mat::PAINT, 0., eaves + 0.15, front, half * 2. + 0.5, 0.3, 0.5, PANEL);
    // The gable is a flat arc. A pale rim frames the green panes.
    let (n, rise) = (12., 1.75);
    let reach = half + 0.25;
    let radius = (reach * reach + rise * rise) / (2. * rise);
    let arc = |i: f64, v: f64, r: f64| {
        let u = -reach + i / n * reach * 2.;
        let h = js::sqrt(js::max(0., radius * radius - u * u)) - (radius - rise);
        point(u * r, eaves + 0.3 + h * r, v)
    };
    for i in js::range(0., n) {
        let (v0, v1) = (front - 0.3, back + 0.3);
        b.quad(Mat::PAINT, arc(i, v0, 1.), arc(i, v1, 1.), arc(i + 1., v1, 1.), arc(i + 1., v0, 1.), 0xa7adab, 1.);
        b.quad(Mat::PAINT, arc(i + 1., v0, 0.95), arc(i + 1., v1, 0.95), arc(i, v1, 0.95), arc(i, v0, 0.95), PANEL, 1.);
        for v in [v0, v1] {
            // Both windings, since the ends are seen from inside as well.
            for turn in [false, true] {
                let [p, q] = if turn { [i + 1., i] } else { [i, i + 1.] };
                b.quad(Mat::PAINT, arc(p, v, 1.), arc(q, v, 1.), arc(q, v, 0.86), arc(p, v, 0.86), TRIM, 1.);
                let foot = |i: f64| point((-reach + i / n * reach * 2.) * 0.86, eaves + 0.3, v);
                b.quad(Mat::GLASS, arc(p, v, 0.86), arc(q, v, 0.86), foot(q), foot(p), 0x3f7f7c, 1.);
            }
        }
    }
    for k in js::range_to(-3., 3.) {
        let i = n / 2. + k * 1.6;
        let u = (-reach + i / n * reach * 2.) * 0.86;
        b.rod(Mat::STEEL, point(u, eaves + 0.3, front - 0.33), arc(i, front - 0.33, 0.86), 0.05, 0xc9cccb, 0.);
    }
}
pub fn hanyang_platform(b: &Batch, st: &Platform, a: f64, z: f64, lo: f64, hi: f64, aprons: &[Apron]) {
    let c = &*b.course;
    let dir = c.dir;
    let mid = (lo + hi) / 2.;
    let at = |t: f64| st.d + dir * t;
    let x = |u: f64| mid + dir * u;
    let grade = |t: f64, u: f64| rail_foot(c, at(t), x(u), c.surface_level(at(t)) - b.frame(at(t)).y - 0.8, 0., 0.);
    let cream = 0xd9d8c8;
    let red = 0x944d38;
    let teal = 0x437d82;
    let steel = 0x8c9b99;
    let post = |t: f64, u: f64, top: f64, w: f64, l: f64, color: u32| {
        let floor = js::min(js::min(grade(t, u), grade(t - l / 2., u)), grade(t + l / 2., u));
        b.box_(Mat::CEMENT, at(t), x(u), (floor + top) / 2., w, top - floor, l, color);
    };
    // Continue the approach banks under the two outer sidings as well.
    hanyang_yard(b, st);
    let side_road = mid - hanyang_outer(c, st.d) + hanyang_side(c, st.d, 1.);
    rail_bank(b, a, z, &|_| mid - side_road, &|_| mid + side_road);
    // The station's simulated running road differs between the two routes.
    // Keep the landings on the plaza and the far sidewalk in both directions.
    let p = b.coord(st.d, mid, 0.);
    let offset = (p.x + 10994.8) * 0.787 - (p.z - 28443.85) * 0.617;
    let edge_post = side_road + 2.55;
    let hall = js::max(edge_post + 0.55, 17.9 - offset);
    let outer = js::max(hall + 4.4, 29.5 - offset);
    let plaza = -62.6 - offset;
    let street = 71.6 - offset;
    let west = js::min(-edge_post - 0.55, -23.8 - offset);
    let center = (hall + west) / 2.;
    let width = hall - west;
    // Covered cross-passage and supports clear the through roads and both sidings.
    // The stairs of the platforms come up into it. The gates are in the brick hall.
    let room = Landing {
        d: [st.d - 7.7, st.d + 7.7],
        x: [x(center) - width / 2. + 0.2, x(center) + width / 2. - 0.2],
        under: 6.65, floor: FLOOR,
        stairs: aprons.iter().map(|p| well_centre(c, st, p.left, p.right)).collect(),
        open: [st.d - 1.25, st.d + 6.62],
    };
    room.build(b, 0x96968e, [0.3, 0.2]);
    // White walls with a band of windows inside (photographs 18488 and 25180).
    let band = [[x(center) - width / 2. + 0.6, x(center) + width / 2. - 0.6], [8.59, 10.88]];
    walls(b, Mat::BASE, st.d, x(center), 9.38, width, 3.6, 15.8, [0xdcdbd2, 0x688583], &[band]);
    b.box_(Mat::BASE, st.d, x(center), 11.08, width, 0.2, 15.8, 0x688583);
    b.box_(Mat::PAINT, st.d, x(center), 11.4, width + 0.36, 0.46, 16.32, teal);
    for j in js::range_to(-3., 3.) {
        b.box_(Mat::STEEL, at(j * 2.41), x(center), 11.69, width, 0.13, 0.28, steel);
    }
    for s in [-1., 1.] {
        let face = at(s * 7.96);
        b.box_(Mat::BASE, face, x(center), 8.05, width, 0.95, 0.26, cream);
        b.box_(Mat::GLASS, face, x(center), 9.71, width, 2.36, 0.12, 0x39737b);
        // Projecting sill, high transom and lintel frame the passage glazing.
        b.box_(Mat::STEEL, face, x(center), 8.53, width, 0.12, 0.39, steel);
        b.box_(Mat::PAINT, face, x(center), 10.32, width, 0.085, 0.24, teal);
        b.box_(Mat::BASE, face, x(center), 11.03, width, 0.3, 0.26, cream);
        // Project sunshades over the central glazing only, clear of the wings.
        for y in [10.32, 10.68] {
            b.box_(Mat::PAINT, at(s * 8.37), mid, y, 16.4, 0.075, 0.62, teal);
        }
        for j in js::range_to(-4., 4.) {
            b.box_(Mat::STEEL, at(s * 8.32), mid + j * 2., 10.51, 0.085, 0.44, 0.68, steel);
        }
        for u in js::upto(west + 0.35, hall, 1.85) {
            b.box_(Mat::PAINT, face, x(u), 9.7, 0.09, 2.41, 0.29, teal);
        }
        for t in [-6., 6.] {
            post(t, s * edge_post, 6.7, 0.85, 0.89, 0xadae9f);
        }
    }
    for &Apron { left, right, .. } in aprons {
        let q = (left + right) / 2.;
        let w = right - left;
        for k in [-1., 1.] {
            for t in [-6.2, 6.2] {
                let u = q + k * 2.08;
                b.box_(Mat::PAINT, at(t), u, 3.45, 0.55, 6.54, 0.62, teal);
                b.box_(Mat::CEMENT, at(t), u, 1.11, 0.66, 1.86, 0.73, cream);
                b.box_(Mat::STEEL, at(t), u, 2.08, 0.69, 0.09, 0.76, steel);
                b.box_(Mat::CEMENT, at(t), u, 6.39, 1.48, 0.55, 1.46, 0xaeb1a8);
            }
        }
        // Red roof panels flank the higher stair enclosure. The lattice roof of
        // line 4 is drawn whole, and nothing hangs below it.
        let panels: &[f64] = if latticed(c, st) { &[] } else { &[-1., 1.] };
        for &k in panels {
            b.box_(Mat::PAINT, at(k * 19.), q, 5.14, w * 0.77, 0.23, 21.8, 0x8e5650);
            for j in js::range(0., 5.) {
                b.box_(Mat::STEEL, at(k * (9.5 + j * 4.7)), q, 5.28, w * 0.78, 0.074, 0.13, 0xb89d96);
            }
        }
        for t in js::upto(-st.half + 5., st.half - 4., 5.) {
            if js::abs(t) < 30. {
                continue;
            }
            b.box_(Mat::BASE, at(t), q, 5.11, w * 0.86, 0.071, 0.11, 0x6e7b7d);
        }
    }
    // L-shaped brick station on the Chungjang-ro side. The longer wing
    // straddles the outside road on a high deck, with no posts on the tracks.
    let q = (hall + outer) / 2.;
    let w = outer - hall;
    post(-1.1, q, 11.51, w, 42.6, red);
    b.box_(Mat::BASE, at(-1.1), x(q), 11.61, w + 0.6, 0.62, 43.2, cream);
    for t in js::through(-20., 18., 4.6) {
        b.box_(Mat::STEEL, at(t), x(outer), 4.1, 0.19, 11.42, 1.87, 0x394f56);
        for y in [1.2, 6.6] {
            b.box_(Mat::BASE, at(t), x(outer + 0.07), y, 0.16, 1.74, 1.89, cream);
        }
    }
    let door = grade(8., outer) + 0.8;
    b.box_(Mat::STEEL, at(8.), x(outer + 0.12), door + 2.1, 0.24, 4.28, 6.8, 0x284350);
    b.box_(Mat::BASE, at(8.), x(outer + 0.89), door + 4.29, 1.85, 0.37, 7.41, cream);
    for k in [-1., 0., 1.] {
        b.box_(Mat::BASE, at(8. + k * 2.34), x(outer + 0.27), door + 1.93, 0.16, 3.94, 0.13, steel);
    }
    let extension = hall - 9.5;
    b.box_(Mat::CEMENT, at(-6.4), x(hall - extension / 2.), 7.15, extension, 0.98, 32.2, 0x999a95);
    b.box_(Mat::BASE, at(-6.4), x(hall - extension / 2.), 9.51, extension, 3.81, 32.2, red);
    b.box_(Mat::BASE, at(-6.4), x(hall - extension / 2.), 11.61, extension + 0.13, 0.62, 32.7, cream);
    for t in [-15., -6., 3.] {
        b.box_(Mat::STEEL, at(t), x(hall - 4.), 12.38, 4.4, 1.03, 3.7, 0x788587);
        for j in js::range_to(-2., 2.) {
            b.box_(Mat::BASE, at(t + j * 0.6), x(hall - 4.), 12.91, 4.18, 0.074, 0.32, 0x444d4d);
        }
    }
    // Entrance 2 descends to the plaza under a blue barrel vault.
    let run = west - plaza;
    let base = grade(6.1, plaza) + 0.84;
    let rise = 7.62 - base;
    let n = js::ceil(rise / 0.17);
    let pitch = run / n;
    for i in js::range(0., n) {
        let y = base + rise * (i + 1.) / n;
        b.box_(Mat::CEMENT, at(6.1), x(plaza + pitch * (i + 0.5)), y - 0.32, pitch + 0.006, 0.64, 6.3, 0x969b96);
    }
    let slope = dir * js::atan2(rise, run);
    let length = js::hypot(&[rise, run]);
    let stair = x((west + plaza) / 2.);
    let y = (7.62 + base) / 2.;
    // The vault starts behind the house at the foot.
    let from = HOUSE - 0.4;
    let (above, covered) = (x((west + plaza + from) / 2.), length * (run - from) / run);
    let over = y + rise * from / run / 2.;
    for k in [-1., 1.] {
        b.box_r(Mat::BASE, at(6.1 + k * 3.15), stair, y + 0.2, length, 0.93, 0.21, cream, 0., 0., slope);
        b.box_r(Mat::STEEL, at(6.1 + k * 3.15), above, over + 1.53, covered, 1.76, 0.16, 0x417b81, 0., 0., slope);
    }
    for j in js::range_to(-6., 6.) {
        let h = 3.78 - 1.31 * js::pow(j / 6., 2.);
        b.box_r(Mat::PAINT, at(6.1 + j * 0.5), above, over + h, covered, 0.45, 0.54, 0x487b97, 0., 0., slope);
    }
    for i in js::range_to(1., 5.) {
        let u = plaza + i * run / 5.;
        let foot = base + rise * i / 5.;
        for k in [-1., 1.] {
            let t = 6.1 + k * 2.85;
            post(t, u, foot, 0.51, 0.55, steel);
            b.box_(Mat::STEEL, at(t), x(u), foot + 1.4, 0.13, 2.87, 0.11, 0xb9c2bc);
        }
        b.box_(Mat::CEMENT, at(6.1), x(u), foot - 0.58, 0.72, 0.48, 6.42, steel);
    }
    post(6.1, plaza - 1.15, base, 2.45, 7.6, 0xa5a59f);
    // Follow the plaza terrain independently of the elevated running road.
    let tile = |d: f64, u: f64, _: f64| rail_foot(c, d, u, base - 0.84, 0., 0.) + 0.88;
    let edge = js::min(x(plaza - 2.), x(plaza - 42.));
    let paving: [_; 21] = std::array::from_fn(|i| P(edge + 2. * i as f64, 0.));
    b.sweep_with(
        Mat::GRANITE,
        at(6.1) - 17.,
        at(6.1) + 17.,
        &paving,
        0xe6e1cf,
        3.6,
        2.,
        Sweep { height: Some(&tile), ..Default::default() },
    );
    let middle = plaza + HOUSE / 2.;
    house(
        b,
        6.,
        HOUSE,
        &|u, h, v| b.coord(at(6.1 + u), x(middle + v), base + h),
        &|key, u, h, v, along, tall, deep, color| b.box_(key, at(6.1 + u), x(middle + v), base + h, deep, tall, along, color),
    );
    let out = js::sign(x(plaza - 1.) - x(plaza));
    let plate = exit_board(b, &c.line.code, &st.stop, "2");
    b.box_(Mat::PAINT, at(6.4), x(plaza - 0.1), base + HOUSE_EAVES - 1.15, 0.12, 0.62, 4.6, 0x1f4fa8);
    b.face(plate, at(6.4), x(plaza - 0.17), base + HOUSE_EAVES - 1.15, 4.5, 4.5 / 8., out * PI / 2., WHITE, 0.);
    let lift = west - 1.95;
    let foot = grade(1., lift);
    post(1., lift, 11.11, 4., 3.62, 0x446469);
    for k in [-1., 1.] {
        b.box_(Mat::STEEL, at(1. + k * 1.74), x(lift - 2.), (11.1 + foot) / 2., 0.14, 11.1 - foot, 0.15, steel);
    }
    for y in std::iter::successors(Some(9.9), |y| Some(y - 2.44)).take_while(|y| *y > foot) {
        b.box_(Mat::BASE, at(1.), x(lift - 2.), y, 0.13, 0.13, 3.58, steel);
    }
    // The white canopy crosses the road uninterrupted to the far lift.
    let span = street - outer;
    let axis = x((outer + street) / 2.);
    b.box_(Mat::CEMENT, at(4.5), axis, 0.15, span, 0.72, 4.54, 0xadafa8);
    for k in [-1., 1.] {
        let t = at(4.5 + k * 2.16);
        for h in [1., 1.59] {
            b.box_(Mat::STEEL, t, axis, h, span, 0.091, 0.083, steel);
        }
        for j in js::upto(1., span, 2.) {
            b.box_(Mat::STEEL, t, x(outer + j), 1.08, 0.069, 1.13, 0.071, steel);
        }
        for j in js::range_to(0., 5.) {
            b.box_(Mat::STEEL, t, x(outer + span * j / 5.), 1.98, 0.13, 3.12, 0.12, steel);
        }
    }
    for j in js::range(0., 5.) {
        let u = outer + (j + 0.5) * span / 5.;
        for k in [-1., 1.] {
            b.box_r(Mat::BASE, at(4.5), x(u + k * span / 20.), 3.69, span / 10., 0.16, 4.8, 0xe3e2d3, 0., 0., -k * dir * 0.094);
        }
    }
    post(4.5, street, 3.63, 4.63, 4.88, 0xb0b3ad);
    b.box_(Mat::PAINT, at(4.5), x(street), 3.74, 5., 0.25, 5.21, cream);
    for k in [-1., 1.] {
        b.box_(Mat::STEEL, at(4.5 + k * 2.47), x(street), 0.48, 3.43, 5.84, 0.09, 0x46696f);
        for j in [-1., 0., 1.] {
            b.box_(Mat::BASE, at(4.5 + k * 2.53), x(street), 0.43 + j * 1.89, 3.5, 0.12, 0.12, steel);
        }
    }
}
