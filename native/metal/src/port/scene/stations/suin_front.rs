//! src/scene/stations/suin-front.ts
use super::forecourt::{BRICK, SLAB, gate_board, letters, pave, street};
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::rail_ground::{rail_foot, rail_pier_site};
use crate::scene::signs::Signs;

// Street fronts of three stations below the Suin viaduct. Arrangement and
// colours follow photographs of each front. Sources are in
// docs/seoul-suin-platforms.md. Sizes are estimated from doors and people.
/// Soraepogu. The middle bows out over the street: glazing between teal
/// columns, a teal canopy, a white band with the name and a tall teal window.
#[allow(clippy::too_many_arguments)]
pub fn sorae_front(b: &Batch, st: &Platform, labels: &Signs, x: f64, s: f64, half: f64, eave: f64) {
    let g = street(b, st.d, x + s * 4.);
    let low = g + 4.4;
    let high = g + 5.45;
    let band = js::max(high + 0.9, -0.3);
    let head = 2.55;
    let foot = rail_foot(&b.course, st.d, x + s * 2., -8., 4., 2. * half);
    let d = |u: f64| st.d + u;
    let bow = |u: f64| 1.05 + 3.4 * (1. - js::pow(u / half, 2.));
    let n = 18.;
    let cut = |i: f64| -half + 2. * half * i / n;
    let teal = 0x6da7a3;
    let tile = 0xe2dfd6;
    let joint = 0xa9a69d;
    let metal = 0xcdd6d4;
    let p = |u: f64, y: f64, o: f64| b.coord(d(u), x + s * (bow(u) + o), y);
    for i in js::range(0., n) {
        let u = cut(i);
        let v = cut(i + 1.);
        let m = (u + v) / 2.;
        let door = js::abs(m) < 17.5;
        let wall = |key: Mat, y: f64, h: f64, o: f64, color: u32| b.quad(key, p(u, y, o), p(v, y, o), p(v, h, o), p(u, h, o), color, 1.6);
        if door {
            wall(Mat::BASE, foot, band, -1.9, 0x2f3a39);
            wall(Mat::GLASS, g, low, -1.3, 0x6d9490);
            wall(Mat::GLASS, high, band, -1.3, 0x5d8f8a);
            for k in js::range(0., 3.) {
                let q = u + (v - u) * k / 3.;
                b.box_(Mat::STEEL, d(q), x + s * (bow(q) - 1.24), (g + band) / 2., 0.1, band - g, 0.07, metal);
            }
            for y in [g + 2.5, g + 3.4] {
                b.rod(Mat::STEEL, p(u, y, -1.24), p(v, y, -1.24), 0.04, metal, 0.);
            }
            b.quad(Mat::BASE, p(u, band, -1.9), p(v, band, -1.9), p(v, band, 0.), p(u, band, 0.), 0xc9c6bd, 1.6);
        } else {
            wall(Mat::BASE, foot, g + 2.6, 0., 0xc6a680);
            wall(Mat::BASE, g + 2.6, band, 0., tile);
        }
        wall(Mat::BASE, band, head, 0.02, tile);
        for y in js::upto(band + 0.9, head - 0.2, 0.9) {
            b.rod(Mat::STEEL, p(u, y, 0.025), p(v, y, 0.025), 0.012, joint, 0.);
        }
        for k in [0., 0.5] {
            b.box_(
                Mat::STEEL,
                d(u + (v - u) * k),
                x + s * (bow(u + (v - u) * k) + 0.02),
                (band + head) / 2.,
                0.014,
                head - band,
                0.025,
                joint,
            );
        }
        // Teal canopy, a little longer than the glazing.
        if js::abs(m) < 22. {
            wall(Mat::PAINT, low, high, 2., teal);
            b.quad(Mat::PAINT, p(u, high, 0.), p(v, high, 0.), p(v, high, 2.), p(u, high, 2.), teal, 1.);
            b.quad(Mat::BASE, p(u, low, -1.3), p(v, low, -1.3), p(v, low, 2.), p(u, low, 2.), 0x7fa5a1, 1.6);
        }
        // Tall windows above the name, up to the edge of the roof.
        wall(Mat::BASE, head, head + 0.6, -0.02, 0x7fb7ae);
        wall(Mat::GLASS, head + 0.6, eave, -0.04, 0x7fb3b2);
        for y in [head + 0.6, (head + eave) / 2. + 0.3, eave - 0.05] {
            b.rod(Mat::PAINT, p(u, y, 0.), p(v, y, 0.), 0.045, metal, 0.);
        }
        for k in [0., 0.5] {
            b.box_(Mat::PAINT, d(u + (v - u) * k), x + s * bow(u + (v - u) * k), (head + eave) / 2., 0.12, eave - head, 0.08, metal);
        }
        let r = |q: f64, o: f64, y: f64| b.coord(d(q), x + s * o, y);
        b.quad(
            Mat::BASE,
            r(u, 0.4, eave + 0.36),
            r(v, 0.4, eave + 0.36),
            r(v, bow(v) + 0.9, eave + 0.2),
            r(u, bow(u) + 0.9, eave + 0.2),
            0x8f9294,
            1.6,
        );
        b.quad(
            Mat::BASE,
            r(u, 0.4, eave),
            r(v, 0.4, eave),
            r(v, bow(v) + 0.9, eave - 0.04),
            r(u, bow(u) + 0.9, eave - 0.04),
            0x9b8f86,
            1.6,
        );
        b.quad(Mat::PAINT, p(u, eave - 0.04, 0.9), p(v, eave - 0.04, 0.9), p(v, eave + 0.2, 0.9), p(u, eave + 0.2, 0.9), 0x6c6f70, 1.);
    }
    for o in [-1., 1.] {
        b.box_(Mat::BASE, d(o * half), x + s * bow(half) / 2., (foot + eave) / 2., bow(half), eave - foot, 0.2, tile);
    }
    for u in [-12.9, -4.3, 4.3, 12.9] {
        b.pole(Mat::BASE, d(u), x + s * (bow(u) - 0.6), (foot + band) / 2., 0.62, band - foot, teal);
    }
    gate_board(b, labels.entrance, st.d, x + s * (bow(0.) + 2.1), (low + high) / 2., 7.6, s);
    letters(b, labels.exterior, st.d, x + s * (bow(0.) + 0.18), (band + head) / 2., 1.75, s);
    let [from, to, u, v] = sorae_yard(st, x, s, half);
    pave(b, from, to, u, v, &BRICK);
}
/// Half the length of the front at Soraepogu, where the platforms allow it.
pub const SORAE_HALF: f64 = 30.;
/// The brick before the wall at `x`: from and to along the line, then across it.
pub fn sorae_yard(st: &Platform, x: f64, s: f64, half: f64) -> [f64; 4] {
    [st.d - half, st.d + half, x + s * 0.6, x + s * 22.]
}
/// Wolgot. Pale blue square piers stand in front of dark glazing, one below
/// each mast, with a blue canopy over the doors.
#[allow(clippy::too_many_arguments)]
pub fn wolgot_front(b: &Batch, st: &Platform, labels: &Signs, x: f64, s: f64, a: f64, z: f64, pitch: f64, top: f64) {
    let n = js::round((z - a) / pitch);
    let blue = 0x9dbfc9;
    let rail = 0xb9bfae;
    let foot = rail_foot(&b.course, (a + z) / 2., x, -6., 2., z - a);
    let g = street(b, st.d, x + s * 2.);
    b.box_(Mat::BASE, (a + z) / 2., x - s * 2.3, (foot + top) / 2., 0.1, top - foot, z - a, 0x2b3334);
    b.box_(Mat::GLASS, (a + z) / 2., x - s * 1.9, (g + top - 1.3) / 2., 0.06, top - 1.3 - g, z - a, 0x4c7a7c);
    for k in js::range(0., 5.) {
        b.box_(Mat::STEEL, (a + z) / 2., x - s * 1.8, top - 1.15 + k * 0.24, 0.1, 0.07, z - a, rail);
    }
    for i in js::range_to(0., n) {
        let d = a + (z - a) * i / n;
        b.box_(Mat::BASE, d, x - s * 0.7, (foot + top) / 2., 1.5, top - foot, 1.6, blue);
        for y in js::upto(g + 1.1, top - 0.2, 1.1) {
            b.box_(Mat::STEEL, d, x - s * 0.7, y, 1.51, 0.025, 1.61, 0x7f9ea8);
        }
        if i < n {
            for k in [0.28, 0.5, 0.72] {
                b.box_(Mat::STEEL, d + (z - a) / n * k, x - s * 1.84, (g + top - 1.3) / 2., 0.1, top - 1.3 - g, 0.08, 0xcfd2d0);
            }
        }
    }
    b.box_(Mat::BASE, (a + z) / 2., x - s * 1.1, top + 0.02, 2.3, 0.06, z - a, 0xb8b9b2);
    let long = 4. * pitch + 1.6;
    b.box_(Mat::PAINT, st.d, x + s * 0.5, top + 0.42, 1.1, 0.95, long, 0x4a69ae);
    for y in [top + 0.2, top + 0.64] {
        b.box_(Mat::PAINT, st.d, x + s * 1.055, y, 0.012, 0.03, long, 0x34508c);
    }
    gate_board(b, labels.entrance, st.d, x + s * 1.13, top + 0.42, 6.8, s);
    letters(b, labels.exterior, st.d, x + s * 0.55, 2.55, 1.5, s);
    pave(b, a, z, x - s * 1.8, x + s * 20., &SLAB);
}
/// Incheon Nonhyeon. The hall hangs between the tracks and the street on
/// piers. A white landing block outside it has a covered flight on each side.
#[allow(clippy::too_many_arguments)]
pub fn nonhyeon_front(b: &Batch, st: &Platform, labels: &Signs, x: f64, s: f64, hall: f64) {
    let white = 0xe3e2de;
    let joint = 0xaeada7;
    let green = 0x5d7f72;
    let frame = 0x6c7472;
    let pane = 0x6f8f8d;
    let mid = x + s * 3.1;
    let out = mid + s * 2.2;
    let inn = mid - s * 1.95;
    let half = 4.4;
    let floor = hall + 0.75;
    let roof = js::min(floor + 4.4, 0.6);
    let g = street(b, st.d, mid);
    if floor - g < 1.5 {
        return;
    }
    // Landing block with a strip of windows under its flat roof.
    b.box_(Mat::BASE, st.d, (x + out) / 2., hall + 0.3, js::abs(out - x), 0.6, 2. * half, 0xb9b7af);
    b.box_(Mat::BASE, st.d, out, (hall + floor + 2.) / 2., 0.24, floor + 2. - hall, 2. * half, white);
    b.box_(Mat::GLASS, st.d, out, floor + 2.6, 0.1, 1.2, 2. * half, pane);
    b.box_(Mat::BASE, st.d, out, (floor + 3.2 + roof) / 2., 0.24, roof - floor - 3.2, 2. * half, white);
    b.box_(Mat::BASE, st.d, (x + out) / 2. + s * 0.15, roof + 0.14, js::abs(out - x) + 0.5, 0.28, 2. * half + 0.5, 0xd0d0cb);
    for i in js::range_to(0., 6.) {
        b.box_(Mat::PAINT, st.d - half + 2. * half * i / 6., out + s * 0.06, floor + 2.6, 0.08, 1.2, 0.08, frame);
    }
    for y in [hall + 1., floor + 1.1, roof - 0.6] {
        b.box_(Mat::STEEL, st.d, out + s * 0.124, y, 0.01, 0.025, 2. * half, joint);
    }
    for o in [-1., 1.] {
        b.box_(Mat::BASE, st.d + o * half, (x + inn) / 2., (hall + roof) / 2., js::abs(inn - x), roof - hall, 0.24, white);
        b.box_(Mat::BASE, st.d + o * half, mid, (floor + 2.7 + roof) / 2., 3.9, roof - floor - 2.7, 0.24, white);
        b.box_(
            Mat::COLUMN,
            st.d + o * (half - 1.),
            out - s * 0.7,
            (rail_foot(&b.course, st.d, out, -6., 2., 8.) + hall) / 2.,
            0.9,
            hall - rail_foot(&b.course, st.d, out, -6., 2., 8.),
            0.9,
            0xb7b3a8,
        );
        let e = st.d + o * half;
        let rise = 0.17;
        let run = 0.3;
        let foot = street(b, e + o * (floor - g) / rise * run, mid);
        let n = js::ceil((floor - foot) / rise);
        let h = (floor - foot) / n;
        let end = e + o * n * run;
        let at = |t: f64, q: f64, y: f64| b.coord(e + o * t * n * run, q, floor - (floor - foot) * t + y);
        // Fixed steps beside a moving stair.
        for i in js::range(0., n) {
            for (q, w, c) in [(0.85, 1.9, 0xa3a19a), (-1.05, 1.2, 0x35393b)] {
                b.box_(Mat::GRANITE, e + o * (i + 0.5) * run, mid + s * q, floor - (i + 1.) * h + h / 2. - 0.12, w, h + 0.24, run, c);
            }
        }
        for q in [-1.72, -0.4, -0.12, 1.78] {
            b.rod(
                Mat::STEEL,
                at(0., mid + s * q, 0.95),
                at(1., mid + s * q, 0.95),
                0.035,
                if q < -0.1 && q > -1.8 { 0x24282a } else { 0xb9bdbd },
                0.,
            );
        }
        for q in [inn, out] {
            let slab =
                |key: Mat, u: f64, v: f64, color: u32| b.quad(key, at(0., q, u), at(1., q, u), at(1., q, v), at(0., q, v), color, 1.6);
            slab(Mat::BASE, -0.7, 1.05, white);
            slab(Mat::GLASS, 1.05, 2.65, pane);
            slab(Mat::BASE, 2.65, 3.5, white);
            for y in [0.2, 3.05] {
                b.rod(Mat::STEEL, at(0., q + s * 0.01, y), at(1., q + s * 0.01, y), 0.013, joint, 0.);
            }
            let m = js::round(n * run / 1.6);
            for i in js::range_to(0., m) {
                let t = i / m;
                let y = floor - (floor - foot) * t;
                b.box_(Mat::PAINT, e + o * t * n * run, q, y + 1.85, 0.12, 1.7, 0.1, frame);
                b.box_(Mat::STEEL, e + o * t * n * run, q + (if q == out { s } else { -s }) * 0.006, y + 0.2, 0.01, 1.7, 0.025, joint);
            }
        }
        b.quad(Mat::BASE, at(0., inn, 3.5), at(1., inn, 3.5), at(1., out, 3.5), at(0., out, 3.5), 0xc9cac6, 1.6);
        b.quad(Mat::BASE, at(0., inn, 2.65), at(1., inn, 2.65), at(1., out, 2.65), at(0., out, 2.65), 0xd4d3cd, 1.6);
        b.quad(Mat::BASE, at(0., inn, -0.7), at(1., inn, -0.7), at(1., out, -0.7), at(0., out, -0.7), 0xaaa89f, 1.6);
        // Flat porch on green piers at the street.
        for q in [inn, out] {
            b.box_(Mat::BASE, end + o * 2.1, q, foot + 1.3, 0.6, 2.9, 0.8, green);
        }
        b.box_(Mat::BASE, end + o * 1.1, mid, foot + 3.3, js::abs(out - inn) + 0.9, 1.25, 3., white);
        b.box_(Mat::STEEL, end + o * 2.606, mid, foot + 3.3, js::abs(out - inn) + 0.9, 0.025, 0.01, joint);
        b.box_(Mat::PAINT, end + o * 2.63, mid, foot + 3.35, 3.8, 0.56, 0.06, 0x1d57a8);
        b.face(labels.entrance, end + o * 2.67, mid, foot + 3.35, 3.68, 0.46, if o > 0. { PI } else { 0. }, WHITE, 0.);
        b.box_(Mat::GRANITE, end + o * 1.6, mid, foot - 0.12, 4.3, 0.28, 3.4, 0xaaa8a1);
    }
}
/// Piers beneath a hall between u and v, moved clear of the carriageways.
#[allow(clippy::too_many_arguments)]
pub fn hall_piers(b: &Batch, u: f64, v: f64, l: f64, r: f64, soffit: f64) {
    let n = js::max(2., js::round((v - u) / 11.));
    let rows = js::max(2., js::round((r - l) / 10.));
    b.sweep(Mat::CEMENT, u, v, &[P(l, soffit), P(r, soffit)], 0x9d9a92, 2.4, 5.);
    for i in js::range(0., n) {
        for j in js::range(0., rows) {
            let q = l + 1.4 + (r - l - 2.8) * j / (rows - 1.);
            let Some(site) = rail_pier_site(&b.course, u + (v - u) * (i + 0.5) / n, &|_| q, &[0.]) else {
                continue;
            };
            if site.d < u + 1. || site.d > v - 1. {
                continue;
            }
            let x = q + site.posts[0];
            if x < l + 0.9 || x > r - 0.9 {
                continue;
            }
            let foot = rail_foot(&b.course, site.d, x, -16., 1.5, 1.5);
            b.box_(Mat::COLUMN, site.d, x, (foot + soffit) / 2., 1.3, soffit - foot, 1.3, 0xb3ab9a);
        }
    }
}
/// One fabric funnel of the Wolgot roof with its mast and wall bracket.
#[allow(clippy::too_many_arguments)]
pub fn funnel(b: &Batch, d: f64, wall: f64, s: f64, edge: f64, eave: f64, pitch: f64, sill: f64) {
    let tip = sill + 1.6;
    let rows = 4.;
    let cols = 8.;
    let fabric = 0xf1efe9;
    let p = |i: f64, j: f64| {
        let t = i / rows;
        let u = 2. * j / cols - 1.;
        let w = js::pow(t, 1.35);
        // The cloth is stretched to an arched edge between neighbouring masts.
        b.coord(
            d + u * pitch / 2. * (0.03 + 0.97 * w),
            wall + s * (0.42 + (edge + 0.9) * w * js::cos(u * HALF)),
            tip + (eave + 0.9 - tip) * t,
        )
    };
    for i in js::range(0., rows) {
        for j in js::range(0., cols) {
            b.quad(Mat::BASE, p(i, j), p(i, j + 1.), p(i + 1., j + 1.), p(i + 1., j), fabric, 1.);
            b.quad(Mat::BASE, p(i + 1., j), p(i + 1., j + 1.), p(i, j + 1.), p(i, j), 0xe4e2da, 1.);
        }
    }
    let x = wall + s * 0.42;
    b.pole(Mat::PAINT, d, x, (sill - 0.2 + eave + 4.3) / 2., 0.085, eave + 4.5 - sill, 0xe6e6e2);
    for o in [-1., 1.] {
        b.rod(Mat::PAINT, b.coord(d, x, eave + 4.2), b.coord(d + o * pitch * 0.42, wall - s * 0.3, eave + 0.5), 0.022, 0xc9cbca, 0.);
    }
    b.rod(Mat::PAINT, b.coord(d, x, eave + 4.2), b.coord(d, wall - s * 3.4, eave + 1.9), 0.022, 0xc9cbca, 0.);
    // Pointed grey bracket on the parapet.
    let q = |u: f64, o: f64, y: f64| b.coord(d + u, wall + s * o, y);
    let c = 0x9d9d98;
    let m = q(0., 0.75, sill - 0.35);
    let n = q(0., 0.08, sill - 1.75);
    b.quad(Mat::BASE, q(-0.85, 0.08, sill - 0.1), m, n, n, c, 1.);
    b.quad(Mat::BASE, m, q(0.85, 0.08, sill - 0.1), n, n, c, 1.);
    b.quad(Mat::BASE, n, n, m, q(-0.85, 0.08, sill - 0.1), c, 1.);
    b.quad(Mat::BASE, n, n, q(0.85, 0.08, sill - 0.1), m, c, 1.);
    b.quad(Mat::BASE, q(-0.85, 0.08, sill - 0.1), q(0., 0.08, sill + 0.15), q(0.85, 0.08, sill - 0.1), m, 0xb1b1ac, 1.);
    b.quad(Mat::BASE, m, q(0.85, 0.08, sill - 0.1), q(0., 0.08, sill + 0.15), q(-0.85, 0.08, sill - 0.1), 0xb1b1ac, 1.);
}
