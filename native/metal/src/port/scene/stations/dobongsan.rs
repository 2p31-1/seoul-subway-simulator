//! src/scene/stations/dobongsan.ts
use crate::scene::open_concrete;
use super::dobongsan_board::way_board;
use super::dobongsan_transfer::{dobongsan_transfer, iris_garden_centre};
use crate::course::Platform;
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::board_sizes::hang_board;
use crate::scene::geometry::*;
use crate::scene::open_station::{Apron, lay_deck};
use crate::scene::platform_details::platform_details;
use crate::scene::signs::Signs;
use crate::scene::station_survey::station_survey;

const PALE: u32 = 0xe9ebe6;
const STEEL: u32 = 0xb9bab1;
const FRAME: u32 = 0xa7a298;
const IVORY: u32 = 0xe3dfd2;
const NAVY: u32 = 0x2f5796;
const GREEN: u32 = 0x4c6b2f;
// OSM 201236014. One folded steel shed over two side platforms. The bay
// count and the colour order of the ridge lanterns come from two aerial
// views taken from opposite sides (docs/seoul-elevated-platforms.md).
// Heights are estimated from the platform photographs.
const BAYS: f64 = 22.;
// North to south: yellow, green, blue, red, white.
const LANTERNS: [u32; 5] = [0xe6b72c, 0x3fa287, 0x2f69ad, 0xc93f3d, 0xe2e4de];
// u is the distance in from the outer wall, y the height over the rail.
const SILL: f64 = 3.35;
const APEX: f64 = 6.85;
const FOLD: (f64, f64) = (2.3, 6.95);
const RIDGE: f64 = 10.02;
const SLOT: f64 = 0.78;
/// Underside of the main roof between the fold and the ridge.
fn roof_at(u: f64, half: f64) -> f64 {
    if u < FOLD.0 {
        return SILL + (FOLD.1 - SILL) * js::max(0., u) / FOLD.0;
    }
    FOLD.1 + (RIDGE - FOLD.1) * (u - FOLD.0) / (half - FOLD.0)
}

/// Lower chord of the raking frames. The catenary beams stop against it.
fn chord_at(u: f64, half: f64) -> f64 {
    SILL - 0.12 + (RIDGE - 1.12 - SILL) * u / (half - 0.62)
}

pub fn dobongsan_chord(x: f64, lo: f64, hi: f64) -> f64 {
    chord_at(js::min(x - lo, hi - x), (hi - lo) / 2.)
}
pub fn dobongsan_inset(y: f64, lo: f64, hi: f64) -> f64 {
    (y - SILL + 0.12) * ((hi - lo) / 2. - 0.62) / (RIDGE - 1.12 - SILL)
}
pub fn dobongsan_station(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, steps: &dyn Fn(f64)) {
    let c = &b.course;
    let a = st.d - st.half;
    let z = st.d + st.half;
    let lo = js::min_of(aprons.iter().map(|p| p.left));
    let hi = js::max_of(aprons.iter().map(|p| p.right));
    let mid = (lo + hi) / 2.;
    let half = (hi - lo) / 2.;
    let pitch = (z - a) / BAYS;
    let at = |i: f64| a + i * pitch;
    let west = if c.dir > 0. { -1. } else { 1. };
    let door = js::floor((st.d + c.dir * 17. - a) / pitch);
    // Pale sheeting, purlins and the glazed ridge.
    for k in [-1., 1.] {
        let x = |u: f64| if k < 0. { lo + u } else { hi - u };
        let sheet = [P(x(FOLD.0), FOLD.1), P(x(half - SLOT), roof_at(half - SLOT, half))];
        b.sweep(open_concrete::sheet(b, &sheet), a - 0.3, z + 0.3, &sheet, PALE, 1., 3.2);
        b.sweep(Mat::GLASS, a, z, &[P(x(half - SLOT), roof_at(half - SLOT, half)), P(mid, RIDGE)], 0xdcecef, 1., 3.2);
        for u in [FOLD.0, 4.1, 5.9, 7.5, half - SLOT] {
            let y = roof_at(u, half);
            b.sweep(
                Mat::BASE,
                a,
                z,
                &[P(x(u) - 0.05, y - 0.03), P(x(u) - 0.05, y - 0.2), P(x(u) + 0.05, y - 0.2), P(x(u) + 0.05, y - 0.03)],
                STEEL,
                1.,
                3.2,
            );
        }
        b.sweep(
            Mat::STEEL,
            a,
            z,
            &[P(x(FOLD.0 - 0.09), FOLD.1 - 0.04), P(x(FOLD.0 - 0.09), FOLD.1 + 0.13), P(x(FOLD.0 + 0.06), FOLD.1 + 0.13)],
            0xc9ccc8,
            1.,
            3.2,
        );
        for d in [a - 0.3, z + 0.3] {
            for (u, v) in [(0., FOLD.0), (FOLD.0, half)] {
                b.rod(Mat::BASE, b.coord(d, x(u), roof_at(u, half) - 0.1), b.coord(d, x(v), roof_at(v, half) - 0.1), 0.17, PALE, 0.16);
            }
        }
    }
    b.sweep(
        Mat::BASE,
        a,
        z,
        &[P(mid - 0.07, RIDGE - 0.02), P(mid - 0.07, RIDGE + 0.09), P(mid + 0.07, RIDGE + 0.09), P(mid + 0.07, RIDGE - 0.02)],
        PALE,
        1.,
        3.2,
    );
    for i in js::range_to(0., BAYS * 8.) {
        let d = at(i / 8.);
        for k in [-1., 1.] {
            b.rod(
                Mat::BASE,
                b.coord(d, mid, RIDGE - 0.05),
                b.coord(d, mid + k * SLOT, roof_at(half - SLOT, half) - 0.05),
                0.035,
                STEEL,
                0.,
            );
        }
    }
    for i in js::range_to(0., BAYS) {
        raking(b, at(i), lo, hi, mid, half);
    }
    bracing(b, &at, lo, hi, half);
    for i in js::range(0., BAYS) {
        let d = at(i + 0.5);
        let color = LANTERNS[((if c.dir > 0. { i } else { BAYS - 1. - i }) % LANTERNS.len() as f64) as usize];
        lantern(b, d, mid, color);
        for k in [-1., 1.] {
            gable(b, at(i), at(i + 1.), if k < 0. { lo } else { hi }, k);
        }
    }
    for &Apron { left, right, fence } in aprons {
        let k = js::or(fence, if left > 0. { 1. } else { -1. });
        let wall = if k < 0. { left } else { right };
        let detail = platform_details(&c.line.code, &st.stop.code, if k == 1. { c.dir } else { -c.dir });
        side(b, st, a, pitch, wall, k, f, if k == west { door } else { -1. }, labels, detail.bench.unwrap_or(0xa8703f));
        ends(b, a, z, left, right, f);
        steps((left + right) / 2.);
    }
    lay_deck(b, st, aprons, a, z, lo, hi, 0x767771);
    iris_garden_centre(b, c.surface_level(st.d));
    passage(b, st, at(door + 0.5), if west < 0. { lo } else { hi }, west, f, pitch, labels);
}

/// One frame: wall post, raking lower chord, rafter and the web between them.
fn raking(b: &Batch, d: f64, lo: f64, hi: f64, mid: f64, half: f64) {
    let color = station_survey(&b.course.line.code, "710").beam.unwrap_or(STEEL);
    for k in [-1., 1.] {
        let x = |u: f64| if k < 0. { lo + u } else { hi - u };
        let p = |u: f64, y: f64| b.coord(d, x(u), y);
        let roof = |u: f64| p(u, roof_at(u, half) - 0.13);
        let chord = |u: f64| p(u, chord_at(u, half));
        b.box_(Mat::BASE, d, x(0.2), (SILL + 1.12) / 2., 0.3, SILL - 1.12, 0.32, color);
        b.box_(Mat::BASE, d, x(0.34), SILL - 0.16, 0.5, 0.46, 0.09, color);
        b.rod(Mat::BASE, chord(0.1), chord(half - 0.62), 0.15, color, 0.24);
        b.rod(Mat::BASE, roof(0.08), roof(FOLD.0), 0.1, color, 0.17);
        b.rod(Mat::BASE, roof(FOLD.0), roof(half), 0.1, color, 0.17);
        for (u, v) in [(FOLD.0, 1.5), (FOLD.0, 3.5), (4.9, 3.5), (4.9, 6.1), (7.3, 6.1), (7.3, half - 0.7)] {
            b.rod(Mat::BASE, roof(u), chord(v), 0.052, color, 0.1);
        }
    }
    b.rod(Mat::BASE, b.coord(d, mid, RIDGE - 0.1), b.coord(d, mid, RIDGE - 1.2), 0.06, color, 0.12);
    b.box_(Mat::BASE, d, mid, RIDGE - 1.14, 1.5, 0.2, 0.2, color);
}

/// Members between the frames. Photographs show the roof plane crossed by
/// diagonals from every post, a lighter rafter halfway and webs lengthwise.
fn bracing(b: &Batch, at: &dyn Fn(f64) -> f64, lo: f64, hi: f64, half: f64) {
    let color = station_survey(&b.course.line.code, "710").beam.unwrap_or(STEEL);
    for k in [-1., 1.] {
        let p = |i: f64, u: f64, y: f64| b.coord(at(i), if k < 0. { lo + u } else { hi - u }, y);
        let roof = |i: f64, u: f64| p(i, u, roof_at(u, half) - 0.3);
        let chord = |i: f64, u: f64| p(i, u, chord_at(u, half) + 0.08);
        for i in js::range(0., BAYS) {
            for j in [i, i + 1.] {
                b.rod(Mat::BASE, roof(j, FOLD.0), roof(i + 0.5, half - SLOT - 0.1), 0.085, color, 0.17);
                b.rod(Mat::BASE, chord(j, 4.9), roof(i + 0.5, 4.9), 0.05, color, 0.1);
            }
            b.rod(Mat::BASE, roof(i + 0.5, FOLD.0), roof(i + 0.5, half), 0.07, color, 0.15);
            b.rod(Mat::BASE, chord(i, 4.9), chord(i + 1., 4.9), 0.06, color, 0.12);
            b.rod(Mat::BASE, chord(i, 7.3), chord(i + 1., 7.3), 0.06, color, 0.12);
        }
    }
}

/// Coloured pyramid astride the ridge. The faces also show from below.
fn lantern(b: &Batch, d: f64, mid: f64, color: u32) {
    let r = 1.24;
    let low = RIDGE - 0.52;
    let top = b.coord(d, mid, RIDGE + 1.18);
    let corner = |t: f64, q: f64| b.coord(d + t * r, mid + q * r, low);
    let ring = [corner(-1., -1.), corner(1., -1.), corner(1., 1.), corner(-1., 1.)];
    for i in 0..4 {
        b.quad(Mat::PAINT, ring[i], ring[(i + 1) % 4], top, top, color, 1.);
    }
    for p in ring {
        b.rod(Mat::BASE, p, top, 0.035, 0xd8dad4, 0.);
    }
}

/// Folded dormer over one bay, with the diamond glazing below its hood.
fn gable(b: &Batch, start: f64, end: f64, wall: f64, k: f64) {
    let d = (start + end) / 2.;
    let out = wall + k * 0.34;
    let inner = wall - k * FOLD.0;
    let tip = b.coord(d, out, APEX + 0.1);
    let back = b.coord(d, inner, FOLD.1);
    for (e, s) in [(start, 1.), (end, -1.)] {
        let foot = b.coord(e, out, SILL + 0.06);
        let crease = b.coord(e, inner, FOLD.1);
        b.quad(Mat::BASE, foot, tip, back, back, PALE, 1.);
        b.quad(Mat::BASE, foot, back, crease, crease, PALE, 1.);
        b.rod(Mat::BASE, b.coord(e + s * 0.06, out, SILL + 0.02), tip, 0.1, PALE, 0.3);
    }
    let reach = (end - start) / 2. - 0.36;
    let base = SILL + 0.12;
    let h = APEX - base - 0.24;
    let p = |t: f64, v: f64| b.coord(d + t * reach, wall, base + v * h);
    b.quad(Mat::GLASS, p(-1., 0.), p(1., 0.), p(0., 1.), p(0., 1.), 0x7fa9cf, 1.);
    b.rod(Mat::BASE, p(-1., 0.), p(1., 0.), 0.06, FRAME, 0.13);
    let cells = 5.;
    for s in [-1., 1.] {
        for j in js::range(0., cells) {
            let t = -1. + 2. * j / cells;
            b.rod(Mat::BASE, p(s * t, 0.), p(s * (t + 1.) / 2., (1. - t) / 2.), 0.055, FRAME, 0.17);
        }
    }
}

/// Tiled wall, blue wayfinding strip and the row of sliding windows.
#[allow(clippy::too_many_arguments)]
fn side(b: &Batch, st: &Platform, a: f64, pitch: f64, wall: f64, k: f64, f: f64, door: f64, labels: &Signs, seat: u32) {
    let c = &b.course;
    let at = |i: f64| a + i * pitch;
    let face = wall - k * 0.15;
    let low = |d: f64| c.surface_level(d) - c.frame(d).y - 0.4;
    let strip = |key: Mat, u: f64, v: f64, points: &[ProfilePoint], color: u32| b.sweep(key, u, v, points, color, 1., 3.2);
    let parts = if door < 0. { vec![(0., BAYS)] } else { vec![(0., door), (door + 1., BAYS)] };
    for (u, v) in parts {
        if v <= u {
            continue;
        }
        strip(Mat::BASE, at(u), at(v), &[P(face, f + 0.1), P(face, f + 1.02)], 0xece9df);
        for j in (1..4).map(f64::from) {
            strip(
                Mat::BASE,
                at(u),
                at(v),
                &[P(face - k * 0.004, f + 0.1 + j * 0.23 - 0.006), P(face - k * 0.004, f + 0.1 + j * 0.23 + 0.006)],
                0x77736b,
            );
        }
        // Quarter-metre square tiles. Flat joints cost two triangles each.
        for d in js::upto(at(u) + 0.25, at(v) - 0.1, 0.25) {
            let p = |t: f64, y: f64| b.coord(d + t, face - k * 0.004, y);
            b.quad(Mat::BASE, p(-0.006, f + 0.1), p(0.006, f + 0.1), p(0.006, f + 1.02), p(-0.006, f + 1.02), 0x77736b, 1.);
        }
        strip(Mat::RUBBER, at(u), at(v), &[P(face - k * 0.02, f), P(face - k * 0.02, f + 0.11)], 0x35363a);
        strip(Mat::PAINT, at(u), at(v), &[P(face - k * 0.03, f + 1.02), P(face - k * 0.03, f + 1.24)], NAVY);
        strip(
            Mat::BASE,
            at(u),
            at(v),
            &[P(face - k * 0.07, f + 1.24), P(face - k * 0.07, f + 1.32), P(wall + k * 0.05, f + 1.32)],
            0xc8c3b4,
        );
        strip(Mat::BASE, at(u), at(v), &[P(wall + k * 0.05, f + 1.32), P(wall + k * 0.05, -1.4)], IVORY);
        strip(Mat::GLASS, at(u), at(v), &[P(wall, f + 1.32), P(wall, SILL - 0.22)], 0xb6cbd0);
        for i in js::range(u, v) {
            for j in (0..6).map(f64::from) {
                let d = at(i) + pitch * (j + 0.5) / 6.;
                b.box_(
                    Mat::BASE,
                    d - pitch / 12.,
                    wall,
                    (f + 1.32 + SILL - 0.22) / 2.,
                    0.12,
                    SILL - f - 1.54,
                    if j % 2. != 0. { 0.07 } else { 0.15 },
                    0xcfcabb,
                );
            }
        }
    }
    strip(
        Mat::BASE,
        a,
        at(BAYS),
        &[
            P(wall - k * 0.09, SILL - 0.24),
            P(wall - k * 0.09, SILL + 0.12),
            P(wall + k * 0.09, SILL + 0.12),
            P(wall + k * 0.09, SILL - 0.24),
        ],
        0xd6d2c5,
    );
    // Continuous pale outer wall below the platform, down to the ground.
    b.sweep_with(
        Mat::BASE,
        a,
        at(BAYS),
        &[P(wall + k * 0.05, -1.4), P(wall + k * 0.05, 0.)],
        0xd9cdbb,
        1.,
        3.2,
        Sweep { height: Some(&|d, _, h| if h != 0. { low(d) } else { h - 1.4 }), ..Default::default() },
    );
    for i in js::range_to(0., BAYS) {
        let d = at(i);
        let g = low(d);
        b.box_(Mat::BASE, d, wall + k * 0.12, (SILL + g) / 2., 0.17, SILL - g, 0.13, 0xb3aa9c);
    }
    for i in js::range(0., BAYS) {
        let d = at(i + 0.5);
        let inside = face - k * 0.04;
        b.pole(Mat::STEEL, d, wall - k * 2.25, f + 4.42, 0.016, 1.9, 0x6d716e);
        // Bell lamps, about half a metre across (photographs 41190, 6839).
        b.pole(Mat::BASE, d, wall - k * 2.25, f + 3.66, 0.1, 0.24, 0x5f6361);
        for (h, r) in [(3.52, 0.15), (3.46, 0.21), (3.4, 0.26)] {
            b.pole(Mat::BASE, d, wall - k * 2.25, f + h, r, 0.065, 0xc9cbc5);
        }
        b.pole(Mat::LAMP, d, wall - k * 2.25, f + 3.355, 0.235, 0.03, 0xfff3dc);
        if i == door || js::abs(d - st.d) < 8.4 {
            continue;
        }
        let slot = i % 4.;
        if slot == 1. {
            b.face(labels.name_for(-k == st.side), d, wall - k * 0.2, f + 2.64, 1.34, 1.12, -k * HALF, WHITE, 0.);
        } else if slot == 2. {
            b.box_(Mat::BASE, d, face - k * 0.3, f + 0.44, 0.44, 0.07, 2.7, seat);
            b.box_(Mat::BASE, d, face - k * 0.07, f + 0.78, 0.05, 0.2, 2.7, seat);
            for t in [-1.05, 0., 1.05] {
                b.box_(Mat::STEEL, d + t, face - k * 0.28, f + 0.21, 0.34, 0.42, 0.06, 0x4e5355);
            }
        } else if slot == 3. {
            b.box_(Mat::STEEL, d, inside, f + 0.57, 0.09, 0.82, 1.16, 0x7b7672);
            b.pole(Mat::PAINT, d - 0.3, inside - k * 0.05, f + 0.74, 0.09, 0.09, 0xb52a26);
            b.pole(Mat::PAINT, d + 1.05, face - k * 0.17, f + 0.27, 0.075, 0.5, 0xb92d27);
        } else {
            b.box_(Mat::PAINT, d, inside, f + 1.72, 0.13, 0.42, 0.32, 0xd9a726);
            b.box_(Mat::PAINT, d + 0.62, inside, f + 2.02, 0.1, 0.36, 0.36, 0xbe3431);
        }
    }
    for i in js::upto(3., BAYS, 5.) {
        let d = at(i) + 0.45;
        let x = wall - k * 2.9;
        if js::abs(d - st.d) < 8.4 {
            continue;
        }
        b.box_(Mat::STEEL, d, x, f + 4.22, 3.6, 0.09, 0.09, 0xa6a69e);
        if i % 2. != 0. {
            way_board(b, d, x, f + 2.78, f + 3.5);
            continue;
        }
        // The departure screens show the trains of the simulated platform, or of
        // both where the directions share the station.
        if k < 0. || labels.both() {
            hang_board(b, st, labels.led_at(k < 0.), d, x, f, f + 4.2, 0.);
        }
    }
}

fn ends(b: &Batch, a: f64, z: f64, left: f64, right: f64, f: f64) {
    let x = (left + right) / 2.;
    let w = right - left;
    for d in [a, z] {
        b.box_(Mat::CEMENT, d, x, (f - 0.51) / 2., w, f + 0.51, 0.16, 0x777875);
        b.box_(Mat::GRANITE, d, x, f - 0.085, w, 0.161, 0.18, 0xc9ccc8);
        for y in [0.22, 0.68, 1.14] {
            b.box_(Mat::STEEL, d, x, f + y, w, 0.045, 0.045, 0xa9adab);
        }
        for j in (0..=5).map(f64::from) {
            b.box_(Mat::STEEL, d, left + 0.05 + j * (w - 0.1) / 5., f + 0.58, 0.05, 1.16, 0.06, 0xa9adab);
        }
    }
}

// Level transfer passage to the Line 1 platforms on the Dobong hill side.
// The width is one bay; the length to Line 1 follows the earlier model.
#[allow(clippy::too_many_arguments)]
fn passage(b: &Batch, st: &Platform, d: f64, wall: f64, k: f64, f: f64, pitch: f64, labels: &Signs) {
    let c = &b.course;
    let start = b.coord(d, wall, f);
    let end = dobongsan_transfer(b, c.surface_level(st.d), start, start.y);
    let reach = js::hypot(&[end.x - start.x, end.z - start.z]);
    let x = wall + k * reach / 2.;
    let w = pitch - 0.5;
    let top = f + 2.72;
    let ground = c.surface_level(d) - c.frame(d).y;
    b.box_(Mat::CEMENT, d, x, (f + ground) / 2. - 0.1, reach, f - ground, w, 0xcfc6b6);
    b.box_(Mat::GRANITE, d, x, f - 0.04, reach, 0.1, w, 0xb9b5ad);
    b.box_(Mat::BUMPS, d, wall - k * 0.1, f + 0.0105, 0.34, 0.024, w - 1.4, WHITE);
    b.box_(Mat::BASE, d, x, top + 0.13, reach, 0.26, w + 0.5, 0xe0e2dd);
    for s in [-1., 1.] {
        let q = d + s * w / 2.;
        // The passage meets the Line 1 landing at an angle. Each wall ends at its edge.
        let long = reach - if WEB_LOOK { 0. } else if s == c.dir { 1.6 } else { 3.4 };
        let x = wall + k * long / 2.;
        b.box_(Mat::BASE, q, x, f + 0.5, long, 1., 0.16, 0xd8d5cb);
        b.box_(Mat::GLASS, q, x, (f + 1. + top) / 2., long, top - f - 1., 0.05, 0x9fbfcb);
        for j in (0..=6).map(f64::from) {
            b.box_(Mat::BASE, q, wall + k * (0.1 + j * (long - 0.2) / 6.), (f + 1. + top) / 2., 0.12, top - f - 1., 0.13, 0xe3e4df);
        }
        b.box_(Mat::STRIP, d + s * 1.3, wall + k * reach / 2., top - 0.03, reach - 1., 0.04, 0.1, 0xf6f7ee);
    }
    b.box_(Mat::PAINT, d, wall - k * 0.12, top - 0.3, 0.13, 0.44, 3.5, NAVY);
    b.face(labels.exit, d, wall - k * 0.2, top - 0.3, 3.2, 0.4, -k * HALF, WHITE, 0.);
    b.box_(Mat::BASE, d, wall, top + 0.06, 0.24, 0.24, pitch, 0xd6d2c5);
    // The green band outside passes the door at the height of a head, so it stops on both sides.
    let ends = [st.d - st.half, st.d + st.half];
    let runs = if WEB_LOOK { vec![ends] } else { vec![[ends[0], d - pitch / 2.], [d + pitch / 2., ends[1]]] };
    for [u, v] in runs {
        b.box_(Mat::PAINT, (u + v) / 2., wall + k * 0.3, SILL - 0.42, 0.05, 0.1, v - u, GREEN);
    }
}
