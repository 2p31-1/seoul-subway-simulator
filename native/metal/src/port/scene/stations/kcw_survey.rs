//! Gyeongui Line from Munsan to Tanhyeon: parts found by comparing the stations
//! with their photographs. Numbers are photographs in the ledger. Places and
//! sizes that no photograph fixes are marked as estimates.
use super::canopies::vendors;
use super::house_parts::{Site, Spot};
use super::houses_plaza::drum;
use super::metro_kit::extinguisher;
use super::platform_furniture::{litter_basket, post_phone};
use crate::course::Platform;
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::acoustic_wall::{Kind::{Cast, Clear, Louver}, Look, Reach, acoustic_wall};
use crate::scene::geometry::Batch;
use crate::scene::way::{far_siding_at, siding_at};
use std::borrow::Cow;

pub(super) fn here(line: &str) -> bool {
    !WEB_LOOK && line.starts_with("Kc")
}
/// Exit boards are amber from Goksan to Munsan (4473, 19292, 19381, 20626,
/// 23133, 28784, 29491, 30624, 31323, 33317, 34298, 36817), at Korea Aerospace
/// University (27187, 29247), Digital Media City (28971), Uncheon (19318) and
/// Imjingang (31415), and at Eungbong (19673). Those of Daegok
/// (4236) and Neunggok (29530) are lemon yellow.
pub fn amber_exit(line: &str, code: &str) -> bool {
    here(line) && (("K323"..="K337").contains(&code) || matches!(code, "K115" | "K316" | "K318")) || super::kce_east::amber_exit(line, code) || super::kf_survey::amber_exit(line, code) || super::kf_chuncheon::amber_exit(line, code)
}
/// No red pilot lamp under the name on the door heads of Munsan (4930, 4932,
/// 7503), Geumchon (5273), Geumneung (5274), Unjeong (5275), Tanhyeon (5276)
/// and Baengma (7404, 7405).
pub fn plain_lintel(line: &str, code: &str) -> bool {
    here(line) && matches!(code, "K324" | "K327" | "K329" | "K330" | "K331" | "K335")
}

/// The drink machines of a canopy. A cream stock cabinet stands beside them,
/// with two litter baskets (Geumneung 40409, 40417, Tanhyeon 40425, 1053, Yadang
/// 40801, Geumchon 40401, Munsan 36942).
#[allow(clippy::too_many_arguments)]
pub fn machines(b: &Batch, code: &str, d: f64, x: f64, f: f64, s: f64, paint: &[u32]) {
    let &[first, second] = paint else { return vendors(b, d, x, f, s, paint, false) };
    if !here(&b.course.line.code) || !matches!(code, "K327" | "K328" | "K330" | "K331" | "K335") {
        return vendors(b, d, x, f, s, paint, false);
    }
    vendors(b, d, x, f, s, &[0xe3dfcd, first, second], true);
    // Between the last machine and the next column.
    for (o, clear) in [(2.15, true), (2.72, false)] {
        litter_basket(b, d + o, x, f, clear);
    }
}
/// Extinguishers at the feet of the columns (Yadang 18935, 19367, Munsan 4473)
/// and emergency telephones on them (Wollong 32937, 40392, Yadang 19367, Munsan
/// 4478). Which columns carry them is an estimate. `x` is the axis of column
/// `i`, `s` the side of the platform away from the middle tracks.
#[allow(clippy::too_many_arguments)]
pub fn post_things(b: &Batch, code: &str, d: f64, x: f64, s: f64, f: f64, i: f64, clad: bool) {
    if !here(&b.course.line.code) {
        return;
    }
    if matches!(code, "K328" | "K335") && i % 5. == 2. {
        extinguisher(b, d + if clad { 0.56 } else { 0.4 }, x, f);
    }
    if matches!(code, "K328" | "K333" | "K335") && i % 9. == 4. {
        // The casing is 0.37 m in radius, the bare shaft about half as much.
        post_phone(b, d, x - s * if clad { 0.16 } else { 0. }, -s, f);
    }
}

/// Paju: the canopy is a round disc about the drum, and rust-red slots stand in
/// the drum above it (25041, 46371). False leaves the straight canopy.
pub fn paju_canopy(s: &Site) -> bool {
    if WEB_LOOK {
        return false;
    }
    let (cu, cv, inner, outer) = (0., 2., 5.4, 8.8);
    let reach = 1.05;
    let ring = |color: u32, r: f64, lo: f64, w: f64, hi: f64| drum(s, cu, cv, r, -reach, reach, lo, hi, 18., &|_| color, w);
    ring(0xc08a35, outer, 3.79, outer, 4.21);
    ring(0xb58233, outer, 4.21, inner, 4.21);
    ring(0xd9d4c6, inner, 3.79, outer, 3.79);
    for o in [-1., 1.] {
        drum(s, cu, cv, 5.52, o * 0.88 - 0.1, o * 0.88 + 0.1, 4.21, 7.6, 1., &|_| 0xa4552c, 5.38);
    }
    true
}

/// Yadang: the corner beside the slanting stairs is a round tower of green
/// glass under a dark overhanging roof (25601, 25602, 40788). False leaves the
/// square block.
pub fn yadang_corner(s: &Site) -> bool {
    if WEB_LOOK {
        return false;
    }
    // The block behind it, flush with the long storey.
    s.box_(Mat::BASE, -19.5, 0., 8.2, 7., 12., 5.4, 0xdde2e3);
    let (cu, cv, r) = (-19., 4.2, 4.6);
    let (from, to, n) = (-0.78 * PI, 0.62 * PI, 14.);
    let (lo, hi) = (5.6, 11.8);
    drum(s, cu, cv, r, from, to, lo, hi, n, &|k| if k % 2. != 0. { 0x4b9f94 } else { 0x3c8d83 }, r);
    let at = |k: f64, q: f64, y: f64| -> Spot {
        let t = from + (to - from) * k / n;
        [cu + q * js::sin(t), cv + q * js::cos(t), y]
    };
    for k in js::range_to(0., n) {
        s.rod(at(k, r + 0.03, lo), at(k, r + 0.03, hi), 0.05, 0xc9d3d1);
    }
    for y in [lo, 7.7, 9.8] {
        for k in js::range(0., n) {
            s.rod(at(k, r + 0.04, y), at(k + 1., r + 0.04, y), 0.05, 0xc9d3d1);
        }
    }
    let whole = |color: u32, r: f64, lo: f64, w: f64, hi: f64| drum(s, cu, cv, r, -PI, PI, lo, hi, 20., &|_| color, w);
    whole(0x6e7778, 0., hi, 5.5, hi);
    whole(0x4b5355, 5.5, hi, 5.5, hi + 0.34);
    whole(0x5a6264, 5.5, hi + 0.34, 0., hi + 0.42);
    true
}

/// Parts of the square in front of a station, and the wall behind the house at
/// Wollong. `front` is the front of the house, `land` the ground at u, v.
pub fn square(s: &Site, st: &Platform, front: f64, land: &dyn Fn(f64, f64) -> f64) {
    if !here(&s.b.course.line.code) {
        return;
    }
    match &*st.stop.code {
        "K334" => flagpoles(s, front, land),
        "K333" => {
            circle(s, -3., 12., land);
            statue(s, 9., 11.5, land);
            fence(s, st);
        }
        "K329" => terraces(s),
        _ => {}
    }
}
/// Whether u, v lies in a street of the map.
fn street(s: &Site, u: f64, v: f64, gap: f64) -> bool {
    let p = s.at([u, v, 0.]);
    s.b.on_street(p.x, p.z, gap)
}
/// Three poles left of the entrance of Paju, seen from the square (25041, 46371).
fn flagpoles(s: &Site, front: f64, land: &dyn Fn(f64, f64) -> f64) {
    let ([tx, tz], [ox, oz]) = (s.along, s.out);
    let left = if tx * oz - tz * ox > 0. { -1. } else { 1. };
    let v = front + 1.8;
    for (i, cloth) in [0xe9ebe8, 0xdfe5e2, 0x4f8f6a].into_iter().enumerate() {
        let u = left * (11. + 1.3 * i as f64);
        if street(s, u, v, 0.5) {
            continue;
        }
        let base = land(u, v);
        s.rod([u, v, base], [u, v, base + 8.6], 0.045, 0xc3c8ca);
        // Hanging folds of a flag without wind.
        for (o, w) in [(0.05, 0.2), (0.2, 0.32)] {
            s.quad(cloth, &[[u + o, v, base + 7.1], [u + w, v + 0.12, base + 7.2], [u + w, v + 0.12, base + 8.4], [u + o, v, base + 8.45]]);
        }
    }
}
/// Rings of red and pale brick before the entrance of Wollong (25243). The place
/// and the size are estimates.
fn circle(s: &Site, u: f64, v: f64, land: &dyn Fn(f64, f64) -> f64) {
    if [(-3.6, 0.), (3.6, 0.), (0., 3.6)].iter().any(|&(o, p)| street(s, u + o, v + p, 0.3)) {
        return;
    }
    let n = 32.;
    let at = |k: f64, q: f64| -> Spot {
        let t = 2. * PI * k / n;
        let (u, v) = (u + q * js::sin(t), v + q * js::cos(t));
        [u, v, land(u, v) + 0.03]
    };
    for (inner, outer, color) in [(0.7, 1.4, 0xb9b0a0), (1.4, 1.7, 0xa9a294), (1.7, 2.6, 0xc2b9a8), (2.6, 2.9, 0xa9a294), (2.9, 3.6, 0xa2604e)] {
        for k in js::range(0., n) {
            s.quad(color, &[at(k, outer), at(k + 1., outer), at(k + 1., inner), at(k, inner)]);
        }
    }
    let corner = |o: f64, p: f64| -> Spot { [u + o, v + p, land(u + o, v + p) + 0.035] };
    s.quad(0xa2604e, &[corner(-0.7, 0.7), corner(0.7, 0.7), corner(0.7, -0.7), corner(-0.7, -0.7)]);
}
/// Dark green stone, swelling and drawn to a point, on a round plinth at Wollong
/// (34509). Its place on the square is an estimate.
fn statue(s: &Site, u: f64, v: f64, land: &dyn Fn(f64, f64) -> f64) {
    if street(s, u, v, 1.4) {
        return;
    }
    let base = land(u, v);
    let turn = |color: u32, line: &[(f64, f64)]| {
        for w in line.windows(2) {
            drum(s, u, v, w[0].0, -PI, PI, base + w[0].1, base + w[1].1, 14., &|_| color, w[1].0);
        }
    };
    turn(0xa9a7a0, &[(1.05, -0.2), (0.98, 0.42), (0.36, 0.46)]);
    turn(0x34443e, &[(0.36, 0.44), (0.47, 1.), (0.5, 1.6), (0.43, 2.3), (0.29, 2.9), (0.17, 3.25), (0.12, 3.45), (0., 3.55)]);
}
/// Steel wall between the track and the house of Wollong: clear panes over mint
/// and yellow-green sheets (25042). Its length is an estimate.
static WOLLONG: Look = Look {
    foot: -0.9,
    bands: Cow::Borrowed(&[(0.35, 0x8f8c85, Cast), (1.5, 0xa9d0bd, Louver), (2.35, 0xb3bfc4, Clear)]),
    post: 0x8d9698,
    bay: 4.,
    lean: None,
    accent: Some(0xc3d9a8),
    dusty: false,
};
fn fence(s: &Site, st: &Platform) {
    let c = &*s.b.course;
    let axis = |d: f64| s.s * 3.7 + if s.s < 0. { siding_at(c, d) } else { far_siding_at(c, d) };
    // The rear wall of the house is 13.2 m behind the middle of its plan.
    if (s.q - axis(s.d)) * s.s - 13.2 < 0.5 {
        return;
    }
    let (a, z) = (st.d - 70., st.d + 70.);
    acoustic_wall(s.b, &WOLLONG, Reach { first: a, last: z, step: [true; 2] }, [a, z + 1.], s.s, &axis, &|_| 0.);
}
/// Broad stone tiers beside the steps of Unjeong, with lamps (25244).
fn terraces(s: &Site) {
    let (from, to, floor, foot) = (-19.8, -11.85, 6.6, 24.9);
    let (mid, wide) = ((from + to) / 2., to - from);
    let n = 6.;
    let deep = (foot - 12.4) / n;
    for i in js::range(0., n) {
        let high = floor * (n - i) / n;
        let v = 12.4 + deep * (i + 0.5);
        s.box_(Mat::BASE, mid, v, high / 2. - 0.3, wide, deep, high + 0.6, if i % 2. != 0. { 0xa39e90 } else { 0xada899 });
        // Joints between two courses, and the shaded edge of the seat.
        s.box_(Mat::BASE, mid, v + deep / 2. + 0.005, high - 0.55, wide, 0.02, 0.03, 0x7d796d);
        s.box_(Mat::BASE, mid, v + deep / 2. + 0.02, high - 0.05, wide, 0.06, 0.1, 0xc4bfb0);
    }
    // The deck behind the top tier runs on to the arch.
    s.box_(Mat::BASE, (from - 15.) / 2., 9.6, floor / 2. - 0.3, -15. - from, 5.6, floor + 0.6, 0xb0a78f);
    for (u, i) in [(from + 0.5, 1.), (to - 0.5, 3.), (from + 0.5, 5.)] {
        let y = floor * (n - i) / n;
        let v = 12.4 + deep * (i + 0.5);
        s.rod([u, v, y], [u, v, y + 2.6], 0.05, 0x3a3d3f);
        s.box_(Mat::LIGHT, u, v, y + 2.76, 0.26, 0.26, 0.34, 0xf1ead6);
        s.box_(Mat::BASE, u, v, y + 2.98, 0.36, 0.36, 0.08, 0x3a3d3f);
    }
}
