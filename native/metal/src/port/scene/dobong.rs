//! src/scene/dobong.ts
use super::platform_details::platform_details;
use super::station_survey::station_survey;
use super::catenary::{support, supports_on};
use super::geometry::*;
use super::open_station::Apron;
use super::seoul_facades::tree;
use super::signs::Signs;
use super::stations::jangam_hall::{JANGAM_EXIT, JANGAM_HALL_SPAN, JANGAM_MOVED, jangam_hall};
use super::stations::jangam_yard::jangam_yard;
use super::station_plaques::JANGAM_STRIP;
use super::stations::tiles::tiles;
use crate::course::Platform;
use crate::js;
use crate::material::{Mat, mat};

const CREAM: u32 = 0xd8d7ce;
const STEEL: u32 = 0x828a8f;
const GLASS: u32 = 0x466066;
// Existing station and yard, before the October 2026 move to a temporary
// platform. OSM 382002933, 455955630, 1021365193 and 1021365196.
// Fixed building axes keep the long workshop straight even though the
// running line bends away. Heights and doors from 75HL-jZ6Hvk, 02:44–03:09.
fn workshops(b: &Batch, ground: f64) {
    let shed = |x: f64, z: f64, angle: f64, length: f64, width: f64, h: f64, bays: f64| {
        let dx = -js::sin(angle);
        let dz = -js::cos(angle);
        let part = |key: Mat, t: f64, u: f64, y: f64, l: f64, w: f64, height: f64, color: u32| {
            b.block(key, x + dx * t - dz * u, ground + y, z + dz * t + dx * u, w, height, l, color, angle)
        };
        part(Mat::CEMENT, 0., 0., h / 2. - 1., length, width, h + 2., CREAM);
        let pitch = width / bays;
        for i in js::range(0., bays) {
            let u = (i + 0.5) * pitch - width / 2.;
            part(Mat::BASE, 0., u, h + 0.13, length + 1.1, pitch, 0.36, 0x929990);
            part(Mat::PAINT, 0., u, h + 0.43, length * 0.77, pitch * 0.29, 0.23, 0xc4c8c1);
            for k in [-1., 1.] {
                let t = k * (length / 2. + 0.08);
                let w = js::min(5.5, pitch * 0.78);
                part(Mat::BASE, t, u, 2.91, 0.21, w, 5.82, 0x333c3c);
                for level in [1.3, 3., 4.7] {
                    part(Mat::STEEL, t + k * 0.13, u, level, 0.07, w - 0.16, 0.074, STEEL);
                }
                part(Mat::GLASS, t, u, h - 1.32, 0.29, pitch - 0.81, 1.32, 0x688683);
                part(Mat::PAINT, t, u, h - 0.43, 0.41, pitch, 0.42, 0x5b8984);
                part(Mat::BASE, t, u - pitch / 2., h / 2., 0.44, 0.28, h, 0xe6e6da);
            }
        }
        for k in [-1., 1.] {
            let u = k * (width / 2. + 0.1);
            part(Mat::PAINT, 0., u, h - 0.43, length, 0.34, 0.44, 0x5b8984);
            part(Mat::STEEL, 0., u, h - 1.94, length, 0.22, 1.87, GLASS);
            for t in js::upto(1. - length / 2., length / 2., 4.6) {
                part(Mat::BASE, t, u, h / 2., 0.21, 0.34, h, CREAM);
            }
        }
    };
    // OSM's existing service tracks are rendered by the adjacent-rail layer.
    // The main maintenance shop has a narrow extension at its northwest end.
    shed(6447.7, -14823.6, 2.783, 181., 109., 10.6, 12.);
    shed(6510.4, -14966.8, 2.783, 130., 18.6, 8.1, 3.);
    shed(6563., -14892., 2.804, 29., 18., 7.46, 3.);
    shed(6583., -15055., 2.789, 59., 26., 7.95, 4.);
}
pub fn jangam_station(b: &Batch, st: &Platform, apron: &Apron, labels: &Signs, f: f64) {
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let c = &*b.course;
    let s = c.dir;
    // The side of the running road the platform lies on.
    let w = if apron.left + apron.right > 0. { 1. } else { -1. };
    // Since October 2026 the platform lies towards the depot. The hall and the trees of the one
    // before stay where they were, across the road.
    let moved = w * s < 0.;
    let [along, aside] = if moved { JANGAM_MOVED } else { [0., 0.] };
    let old = if moved { st.edge + 3.2 } else { js::abs(if w > 0. { apron.right } else { apron.left }) };
    let a = st.d - st.half;
    let z = st.d + st.half;
    let at = |t: f64| st.d + t * s;
    let back = if w > 0. { apron.right } else { apron.left };
    let mid = (apron.left + apron.right) / 2.;
    let ground = c.surface_level(st.d) - c.frame(st.d).y;
    workshops(b, c.surface_level(st.d));
    // The single side platform faces the depot across the one running road.
    // Leave the back of the platform open at the entrance passage.
    let end = if w > 0. { back + 0.27 } else { 2.55 };
    let start = if w > 0. { -2.55 } else { back - 0.27 };
    b.sweep(Mat::CEMENT, a, z, &[P(start, ground - 0.17), P(start, -0.42), P(end, -0.42), P(end, ground - 0.17)], 0x94958e, 2., 3.2);
    let bay_width = if survey.tile.is_some() && !moved { 7.64 } else { 0. };
    let fences = if moved { vec![[-st.half, st.half]] } else { vec![[-st.half, JANGAM_HALL_SPAN[0]], [JANGAM_HALL_SPAN[1], st.half]] };
    for [l, r] in fences {
        let u = js::min(at(l), at(r));
        let v = js::max(at(l), at(r));
        // Low white wall under the fence, from the October 2026 visit.
        let low = [P(back - w * 0.07, f - 0.02), P(back - w * 0.07, f + 0.46), P(back + w * 0.07, f + 0.46), P(back + w * 0.07, f - 0.02)];
        b.sweep(Mat::BASE, u, v, &low, 0xd9dad5, 1., 3.2);
        for y in [0.7, 1.2] {
            b.sweep(Mat::STEEL, u, v, &[P(back, f + y), P(back, f + y + 0.05), P(back - w * 0.048, f + y + 0.05)], STEEL, 1., 3.2);
        }
        for t in js::through(l, r, 1.83) {
            b.box_(Mat::BASE, at(t), back, f + 0.61, 0.063, 1.22, 0.062, STEEL);
        }
    }
    for t in [-st.half, st.half] {
        b.box_(Mat::CEMENT, at(t), mid, (f - 0.4) / 2., apron.right - apron.left, f + 0.4, 0.16, 0xb4b2a8);
        for j in js::range_to(-2., 2.) {
            b.pole(Mat::STEEL, at(t), mid + j * 0.69, f + 0.61, 0.043, 1.22, STEEL);
        }
        for y in [0.24, 0.7, 1.2] {
            b.box_(Mat::STEEL, at(t), mid, f + y, 3.1, 0.055, 0.055, STEEL);
        }
    }
    // Broad trees shade the fence on both sides of the hall. Their positions and
    // sizes are estimates from the October 2026 photographs.
    if b.kit.has(mat("Seoul foliage")) {
        let rng = random(709.);
        for (l, r) in [(-70., JANGAM_HALL_SPAN[0] - 4.), (JANGAM_HALL_SPAN[1] + 4., 70.)] {
            let mut t = l;
            while t <= r {
                let p = b.coord(at(t + along), s * (aside + old + 3. + rng.next() * 0.7), ground);
                tree(b, p.x, p.y, p.z, 8.2 + rng.next() * 2.2, &rng, 4.4, false);
                t += 6.2 + rng.next() * 2.6;
            }
        }
    }
    let near = w * 1.06;
    let outer = back + w * 0.48;
    // Milky panels on white steel. The purlins and rafters were seen in the
    // October 2026 photographs; their spacing is estimated.
    // From above the sheets are a dull grey-brown and hide the platform (#44961).
    b.sweep(Mat::CEMENT, a, z, &[P(near, 4.94), P(outer, 4.69)], 0x8d877d, 2., 3.2);
    b.sweep(Mat::GLASS, a, z, &[P(outer, 4.65), P(near, 4.9)], 0xd3dad7, 1., 3.2);
    for i in js::range_to(0., 5.) {
        let x = near + (outer - near) * i / 5.;
        let y = 4.82 - 0.25 * i / 5.;
        let purlin = [P(x - 0.035, y - 0.05), P(x - 0.035, y + 0.05), P(x + 0.035, y + 0.05), P(x + 0.035, y - 0.05)];
        b.sweep(Mat::BASE, a, z, &purlin, 0xe2e2dc, 1., 3.2);
    }
    for t in js::upto(1. - st.half, st.half, 2.04) {
        b.rod(Mat::BASE, b.coord(at(t), near, 4.86), b.coord(at(t), outer, 4.61), 0.03, 0xe2e2dc, 0.05);
    }
    for x in [near, outer] {
        b.sweep(Mat::PAINT, a, z, &[P(x, 4.55), P(x, 4.91), P(x + 0.06, 4.91)], STEEL, 1., 3.2);
    }
    for j in js::range_to(-10., 10.) {
        let d = at(j * 8.17);
        let x = back + w * if j == -2. && bay_width > 0. { 0.09 } else { -0.21 };
        if j != -3. || moved {
            b.box_(Mat::BASE, d, x, (4.6 + f) / 2., 0.164, 4.6 - f, 0.17, CREAM);
            b.rod(Mat::STEEL, b.coord(d, x, 3.61), b.coord(d, mid, 4.51), 0.085, survey.beam.unwrap_or(STEEL), 0.09);
        }
        b.box_(Mat::BASE, d, mid, 4.53, 4.15, 0.174, 0.138, survey.beam.unwrap_or(STEEL));
        for k in [-1., 1.] {
            b.box_(Mat::LAMP, d + k * 1.95, mid, 4.42, 0.13, 0.062, 3.68, 0xe3f3ff);
        }
        if j % 4. == 0. {
            for k in [-1., 1.] {
                b.box_(Mat::STEEL, d, mid + k * 0.83, 4.26, 0.045, 0.44, 0.045, STEEL);
            }
            b.box_(Mat::RUBBER, d, mid, 3.78, 2.41, 0.57, 0.14, 0x1b2226);
            b.face(labels.platform, d - 0.075, mid, 3.78, 2.32, 0.51, 0., WHITE, 0.);
            b.face(labels.platform, d + 0.075, mid, 3.78, 2.32, 0.51, js::PI, WHITE, 0.);
        }
    }
    if bay_width > 0. {
        let seat = platform_details(&c.line.code, &st.stop.code, 1.).bench.unwrap_or(0xb4552a);
        let bay = at(JANGAM_EXIT[1] + bay_width / 2.);
        b.box_(Mat::BASE, bay, back + w * 0.09, f + 1.66, 0.18, 3.32, bay_width, 0xdcc9c6);
        tiles(b, |u, y| b.coord(bay + u * w, back - w * 0.004, y), -bay_width / 2., bay_width / 2., f, f + 3.32);
        for k in [-1., 1.] {
            let d = bay + k * 1.44;
            b.box_(Mat::PAINT, d, back - w * 0.25, f + 0.45, 0.476, 0.069, 2.74, seat);
            b.box_(Mat::PAINT, d, back - w * 0.039, f + 0.83, 0.078, 0.16, 2.74, seat);
            for end in [-1., 1.] {
                b.box_(Mat::STEEL, d + end * 1.07, back - w * 0.2, f + 0.218, 0.268, 0.436, 0.055, STEEL);
            }
        }
        b.box_(Mat::BASE, bay, back - w * 0.004, f + 2.16, 0.012, 0.338, bay_width, JANGAM_STRIP);
        b.face(labels.name_for(false), bay, back - w * 0.022, f + 2.05, 4.32, 2.07, -w * js::PI / 2., WHITE, 0.);
    }
    jangam_hall(b, st, old, f, ground, [along, aside]);
    jangam_yard(b, st);
    supports_on(&b.course, a, z, |d, _| support(b, d, &[0.], start, end));
}
