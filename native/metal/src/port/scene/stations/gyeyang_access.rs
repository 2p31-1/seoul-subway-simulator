//! `src/scene/stations/gyeyang-access.ts`.
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::concourse::station_hall;
use crate::scene::geometry::*;
use crate::scene::platform_access::{Stairwell, UNDERPASS_DROP, stairwell};
use crate::scene::signs::Signs;

const COUNT: f64 = 38.;
const LANDING: f64 = 18.;
const WIDE: f64 = 1.24;
const GREEN: u32 = 0x2f7d66;
const RAIL: u32 = 0xd3d6d5;

/// Commons Gyeyang platform view and Naver blog qkrtmdwns0x: green panels on
/// the escalator and on the guard, two stainless rails above them. The
/// dimensions, and which way the steps run, are estimates.
pub fn gyeyang_access(b: &Batch, st: &Platform, labels: &Signs, x: f64, s: f64, f: f64) {
    let d = st.d;
    let Stairwell { inner, outer } = stairwell(&b.course, st);
    let low = f - UNDERPASS_DROP;
    let u = |q: f64| x + s * q;
    let middle = (outer - inner) / 2.;
    let width = inner + outer;
    // Stone flight on the track side with a landing half way down.
    let flight = u(-inner + 0.06 + WIDE / 2.);
    let riser = UNDERPASS_DROP / COUNT;
    for i in js::range(0., COUNT) {
        let flat = if i == LANDING { 1.14 } else { 0. };
        let at = d - 7. + (i + 0.5) * 0.32 + (if i > LANDING { 1.14 } else { 0. }) + flat / 2.;
        let top = f - (i + 1.) * riser;
        b.box_(Mat::GRANITE, at, flight, top - 0.115, WIDE, 0.23, 0.322 + flat, 0xb7b7b2);
        b.box_(Mat::STEEL, at - 0.137 - flat / 2., flight, top + 0.002, WIDE - 0.02, 0.008, 0.04, 0xd6d4d0);
    }
    b.box_(Mat::RUBBER, d, u(middle), low - 0.24, width, 0.039, 14.02, 0x202423);
    b.box_(Mat::RUBBER, d + 6.65, u(middle), low - 0.066, width, 0.132, 0.7, 0x313339);
    for q in [-inner, outer] {
        b.box_(Mat::CEMENT, d, u(q), f - 3., 0.052, 6., 14., 0xa9adab);
    }
    // Both flights end at a door of the ticket hall.
    let door = if station_hall(&b.course, st).is_some_and(|hall| hall.doors) { 2.4 } else { -0.3 };
    b.box_(Mat::CEMENT, d + 7.02, u(middle), low + (door + 5.7) / 2., width, 5.7 - door, 0.05, 0xa9adab);
    if door > 0. {
        b.box_(Mat::GRANITE, d + 7.08, u(middle), low - 0.066, width, 0.132, 0.24, 0xb7b7b2);
    }

    // Standing escalator on the wall side, level at the head and at the foot.
    let near = -inner + WIDE + 0.16;
    let far = outer - 0.06;
    let mid = u((near + far) / 2.);
    let w = far - near;
    let (head, foot) = (-5.9, 4.6);
    let run = foot - head;
    let len = js::hypot(&[run, UNDERPASS_DROP]);
    let lean = -js::atan2(UNDERPASS_DROP, run);
    let t = d + (head + foot) / 2.;
    let h = f - UNDERPASS_DROP / 2.;
    b.box_r(Mat::RUBBER, t, mid, h - 0.05, w - 0.3, 0.1, len, 0x2b2d30, 0., lean, 0.);
    for i in js::range(0., 26.) {
        let k = (i + 0.5) / 26.;
        b.box_(Mat::STEEL, d + head + run * k, mid, f - UNDERPASS_DROP * k + 0.02, w - 0.34, 0.012, 0.05, 0x6c6f72);
    }
    b.box_(Mat::STEEL, d - 6.45, mid, f - 0.01, w, 0.024, 1.1, 0x9a9c9b);
    b.box_(Mat::STEEL, d + 5.8, mid, low + 0.01, w, 0.024, 2.4, 0x9a9c9b);
    for q in [near + 0.07, far - 0.07] {
        b.box_r(Mat::STEEL, t, u(q), h + 0.06, 0.14, 0.26, len, 0xaeb0b0, 0., lean, 0.);
        b.box_r(Mat::PAINT, t, u(q), h + 0.56, 0.03, 0.74, len, GREEN, 0., lean, 0.);
        b.box_r(Mat::RUBBER, t, u(q), h + 0.98, 0.08, 0.07, len, 0x1d2022, 0., lean, 0.);
        for [a, z, y] in [[-7.3, head, f], [foot, foot + 1.3, low]] {
            b.box_(Mat::PAINT, d + (a + z) / 2., u(q), y + 0.5, 0.03, 0.96, z - a, GREEN);
            b.box_(Mat::RUBBER, d + (a + z) / 2., u(q), y + 1.01, 0.08, 0.07, z - a + 0.12, 0x1d2022);
        }
    }
    // Panelling below the escalator closes the side seen from the stairs.
    let p = |v: f64, y: f64| b.coord(d + v, u(near - 0.02), y);
    b.quad(Mat::BASE, p(head, f - 1.7), p(foot, low - 0.2), p(foot, low + 0.1), p(head, f + 0.04), 0xc9cbc8, 1.);
    for q in [-inner + 0.1, near - 0.07] {
        for y in [0.62, 0.9] {
            b.rod(Mat::CHROME, b.coord(d - 6.9, u(q), f + y), b.coord(d + 6.4, u(q), low + y), 0.022, RAIL, 0.);
        }
    }

    // Guard round the opening: green panels on a kerb, open at the head.
    for q in [-inner - 0.05, outer + 0.05] {
        b.box_(Mat::GRANITE, d, u(q), f + 0.06, 0.16, 0.12, 14.1, 0xa9a9a5);
        b.box_(Mat::PAINT, d, u(q), f + 0.5, 0.03, 0.66, 14., GREEN);
        for y in [0.94, 1.1] {
            b.pipe(Mat::CHROME, d - 7., d + 7., u(q), f + y, 0.03, RAIL);
        }
        for i in js::range_to(0., 7.) {
            b.box_(Mat::STEEL, d - 7. + 2. * i, u(q), f + 0.58, 0.05, 1.04, 0.05, 0xb7babb);
        }
    }
    b.box_(Mat::PAINT, d + 7., u(middle), f + 0.5, width + 0.1, 0.66, 0.03, GREEN);
    for y in [0.94, 1.1] {
        b.box_(Mat::CHROME, d + 7., u(middle), f + y, width + 0.12, 0.05, 0.05, RAIL);
    }
    b.box_(Mat::BUMPS, d - 7.62, u(middle), f + 0.013, width, 0.025, 0.4, WHITE);

    let q = u(middle - 0.3);
    b.box_(Mat::RUBBER, d - 7.6, q, f + 2.62, 2.4, 0.52, 0.16, 0x24262a);
    for k in [-1., 1.] {
        b.face(labels.exit, d - 7.6 + k * 0.09, q, f + 2.62, 2.28, 0.48, if k > 0. { PI } else { 0. }, WHITE, 0.);
    }
    for j in [-0.8, 0.8] {
        b.box_(Mat::RUBBER, d - 7.6, q + j, f + 3.5, 0.04, 1.3, 0.04, 0x24262a);
    }
}
