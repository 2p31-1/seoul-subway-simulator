//! Seojeong-ri (P163) from Tanhyeon-ro in the east, photographs 26605 (older)
//! and 46926: a cream tower with a fanlight under a round ochre arch, a bowed
//! ochre balcony, the name on white louvres and way in 1 under a glass canopy.
//! The wing on its left has rows of teal windows, the one on its right two
//! tall slits under round arches. Way in 1 lies in the middle of the bay that
//! OSM 530229615 draws. Sizes are scaled by people in photograph 26605. The
//! ends of both wings are out of the picture and are estimates.
use super::street_face::{StreetFace, cut_letters, entrance_board, panels};
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const CREAM: u32 = 0xddd2ba;
const GREY: u32 = 0xc9c8ca;
const JOINT: u32 = 0x8e8a82;
const OCHRE: u32 = 0xb98d5e;
const TEAL: u32 = 0x3b6a68;
const DARK: u32 = 0x2b3c3f;
const LINE: u32 = 0x4c5b5b;
const HALF: f64 = 5.8;
/// Face of the tower before the wall of the hall.
const OUT: f64 = 1.3;

/// `v` = 0 is the wall of the hall and `top` its height. It reaches from
/// `-left` to `right`.
pub fn seojeongri_front(f: &StreetFace, [left, right]: [f64; 2], top: f64) {
    wings(f, [left, right], top);
    tower(f, top);
    balcony(f);
    way_in(f);
    let worn = f.worn();
    f.pave(worn, [-left, right], [0.4, 9.], 0xa9a6a0, 1.6, 0.01);
}
/// Glass with dark bars, `n` lights wide and `m` high.
fn window(f: &StreetFace, [a, z]: [f64; 2], v: f64, [low, high]: [f64; 2], [n, m]: [f64; 2], color: u32) {
    f.slab(f.glass(), [a, z], [v, v + 0.03], [low, high], color);
    for i in js::range_to(0., n) {
        let x = a + (z - a) * i / n;
        f.slab(Mat::PAINT, [x - 0.04, x + 0.04], [v, v + 0.07], [low, high], LINE);
    }
    for j in js::range_to(0., m) {
        let y = low + (high - low) * j / m;
        f.slab(Mat::PAINT, [a, z], [v, v + 0.06], [y - 0.04, y + 0.04], LINE);
    }
}
fn wings(f: &StreetFace, [left, right]: [f64; 2], top: f64) {
    let v = 0.3;
    for [a, z] in [[-left, -HALF], [HALF, right]] {
        let foot = js::min_of([a, (a + z) / 2., z].map(|a| f.ground(a, 0.5))) - 0.6;
        panels(f, [a, z], v, [foot, top], [1.75, 2.35], GREY, JOINT);
        f.slab(PANEL, [a, z], [-0.1, v + 0.06], [top - 0.05, top + 0.2], OCHRE);
        f.slab(PANEL, [a, z], [v, v + 0.04], [11.35, 11.65], OCHRE);
    }
    for i in js::range(0., js::floor((left - HALF - 1.) / 9.)) {
        let z = -HALF - 0.9 - i * 9.;
        window(f, [z - 6.4, z], v, [9., 11.3], [3., 1.], TEAL);
        window(f, [z - 6.4, z], v, [5.6, 8.], [3., 1.], TEAL);
        if i < 2. {
            window(f, [z - 5.6, z], v, [0.1, 2.9], [3., 1.], DARK);
        }
    }
    // Slits under round arches with an ochre rim.
    let (spring, r, n) = (11.65, 1.85, 12.);
    for a in [HALF + 2.5, HALF + 6.9] {
        window(f, [a - 0.5, a + 0.5], v, [1.2, spring], [1., 9.], DARK);
        let at = |i: f64, r: f64| [a - r * js::cos(PI * i / n), v + 0.05, spring + r * js::sin(PI * i / n)];
        for i in js::range(0., n) {
            f.quad(PANEL, [at(i, r), at(i + 1., r), at(i + 1., r - 0.3), at(i, r - 0.3)], OCHRE, 2.4);
            f.quad(f.glass(), [at(i, r - 0.3), at(i + 1., r - 0.3), [a, v + 0.03, spring], [a, v + 0.03, spring]], TEAL, 2.4);
        }
        for i in [2., 4., 6., 8., 10.] {
            f.rod([a, v + 0.07, spring], at(i, r - 0.3), 0.035, OCHRE);
        }
    }
    let z = HALF + 11.;
    for i in js::range(0., js::floor((right - z) / 9.)) {
        let a = z + i * 9.;
        window(f, [a, a + 6.4], v, [9., 11.3], [3., 1.], TEAL);
        window(f, [a, a + 6.4], v, [5.6, 8.], [3., 1.], TEAL);
    }
}
fn tower(f: &StreetFace, top: f64) {
    let (high, head) = (top + 4.4, 3.5);
    let foot = f.ground(0., OUT) - 0.6;
    for [a, z] in [[-HALF, -4.8], [4.8, HALF]] {
        f.slab(PANEL, [a, z], [-0.4, OUT], [foot, head], CREAM);
    }
    f.slab(PANEL, [-HALF, HALF], [-6., OUT - 0.4], [top - 0.4, high], CREAM);
    f.slab(PANEL, [-HALF, HALF], [-0.4, OUT - 0.4], [head, top], CREAM);
    panels(f, [-HALF, HALF], OUT, [head, high], [1.45, 2.35], CREAM, JOINT);
    // Glass in the middle up to the fanlight, and a slit on either side.
    window(f, [-2., 2.], OUT, [14.6, high], [4., 5.], TEAL);
    for a in [-3.9, 3.9] {
        window(f, [a - 0.5, a + 0.5], OUT, [11.5, high - 2.2], [1., 7.], TEAL);
    }
    window(f, [-2.5, 2.7], OUT, [5.9, 8.2], [5., 2.], DARK);
    for [a, z] in [[-3.5, -2.5], [2.7, 3.8]] {
        window(f, [a, z], OUT, [5.9, 6.9], [1., 1.], DARK);
    }
    let (r, inner, n) = (3.1, 2.05, 18.);
    let at = |i: f64, r: f64, v: f64| [-r * js::cos(PI * i / n), v, high + r * js::sin(PI * i / n)];
    let (front, back) = (OUT + 0.06, OUT - 1.4);
    for i in js::range(0., n) {
        let j = i + 1.;
        for v in [front, back] {
            f.quad(PANEL, [at(i, r, v), at(j, r, v), at(j, inner, v), at(i, inner, v)], OCHRE, 2.4);
        }
        f.quad(PANEL, [at(i, r, back), at(j, r, back), at(j, r, front), at(i, r, front)], OCHRE, 2.4);
        f.quad(PANEL, [at(i, inner, back), at(j, inner, back), at(j, inner, front), at(i, inner, front)], CREAM, 2.4);
        f.quad(f.glass(), [at(i, inner, OUT - 0.2), at(j, inner, OUT - 0.2), [0., OUT - 0.2, high], [0., OUT - 0.2, high]], 0x9fb8bb, 2.4);
        let k = 0.95;
        f.rod(at(i, k, OUT - 0.1), at(j, k, OUT - 0.1), 0.05, 0xe9e4d6);
    }
    for i in [3., 6., 9., 12., 15.] {
        f.rod(at(i, 0.95, OUT - 0.1), at(i, inner, OUT - 0.1), 0.05, 0xe9e4d6);
    }
    name(f);
}
/// White louvres before the glass with the name in blue.
fn name(f: &StreetFace) {
    let ([a, z], [low, high], v) = ([-4.4, 4.4], [10.95, 15.4], OUT + 0.5);
    for y in js::upto(low, high, 0.23) {
        f.slab(Mat::PAINT, [a, z], [v - 0.03, v], [y, y + 0.12], 0xeceeed);
    }
    for x in js::through(a, z, 2.2) {
        f.slab(Mat::PAINT, [x - 0.04, x + 0.04], [v - 0.12, v - 0.03], [low, high], 0xc3c7c7);
        f.rod([x, OUT, high - 0.6], [x, v - 0.08, high - 0.6], 0.03, 0xa9adac);
    }
    let key = cut_letters(f.b, "seojeongri-tower", [1536., 700.], &[("서정리역", 0.36, 0.42, 0.04, 0x2c4596), ("Seojeong-ri Station 西井里驛", 0.8, 0.15, 0.02, 0x2c4596)]);
    f.sign(key, 0., v + 0.04, (low + high) / 2., 8.4, 8.4 * 700. / 1536.);
}
/// Bowed ledge over the way in.
fn balcony(f: &StreetFace) {
    let (half, low, high, n) = (6.9, 8.5, 10.7, 16.);
    let at = |i: f64| {
        let u = 2. * i / n - 1.;
        [half * u, OUT + 0.25 + 2. * (1. - u * u)]
    };
    for i in js::range(0., n) {
        let ([a, u], [z, v]) = (at(i), at(i + 1.));
        f.quad(PANEL, [[a, u, low], [z, v, low], [z, v, high], [a, u, high]], OCHRE, 2.4);
        for (y, color) in [(low, 0x8e7a62), (high, 0xa9a59c)] {
            f.quad(PANEL, [[a, -0.1, y], [z, -0.1, y], [z, v, y], [a, u, y]], color, 2.4);
        }
        f.rod([a, u + 0.01, low], [a, u + 0.01, high], 0.015, 0x8a6a48);
        f.rod([a, u + 0.02, high], [z, v + 0.02, high], 0.05, 0xd2b48b);
    }
    for (a, o) in [(-half, -1.), (half, 1.)] {
        f.slab(PANEL, [js::min(a, a - o * 0.2), js::max(a, a - o * 0.2)], [0., OUT + 0.3], [low, high], OCHRE);
    }
}
fn way_in(f: &StreetFace) {
    let (door, head) = ([-4.7, 4.7], 3.5);
    // Dark room with a lit back wall.
    f.slab(Mat::STEEL, door, [-0.35, -0.3], [-0.2, head], 0x3b4648);
    f.slab(Mat::DIM, [-3.6, 3.6], [-0.3, -0.27], [2.7, 2.95], 0xf2efe2);
    for a in [-2.4, 0., 2.4] {
        f.slab(f.glass(), [a - 1.1, a + 1.1], [-0.28, -0.25], [0.1, 2.5], 0x6d8488);
        f.slab(Mat::STEEL, [a - 1.16, a - 1.08], [-0.28, -0.16], [0., 2.5], 0xb9bfc0);
        f.slab(Mat::STEEL, [a + 1.08, a + 1.16], [-0.28, -0.16], [0., 2.5], 0xb9bfc0);
    }
    let sign = entrance_board(f.b, "seojeongri-way-in-1", &[("P163", "#2a62b8")], ["서정리", "Seojeong-ri", "西井里"], "1");
    let w = 6.2;
    let h = w * 176. / 1536.;
    f.slab(Mat::PAINT, [-5., 5.], [OUT, OUT + 0.12], [head, head + h + 0.06], 0x1d4f9e);
    f.sign(sign, 0., OUT + 0.14, head + h / 2. + 0.03, w, h);
    // Glass canopy on grey posts, longer towards the left wing.
    let ends = [-12., 6.6];
    let deep = OUT + 3.6;
    let y = |v: f64| 4.55 + 0.16 * (v - OUT);
    f.quad(Mat::GLASS, [[ends[0], 0.35, y(0.35)], [ends[1], 0.35, y(0.35)], [ends[1], deep, y(deep)], [ends[0], deep, y(deep)]], 0x9db0b2, 1.);
    for a in js::through(ends[0], ends[1], 1.55) {
        f.rod([a, 0.35, y(0.35) - 0.05], [a, deep, y(deep) - 0.05], 0.05, 0x6f7678);
    }
    for v in [OUT + 0.4, deep] {
        f.rod([ends[0], v, y(v) - 0.08], [ends[1], v, y(v) - 0.08], 0.08, 0x6f7678);
    }
    for a in [-11.6, -5.4, 5.4] {
        let v = deep - 0.5;
        f.pole(PANEL, a, v, [f.ground(a, v) - 0.2, y(v) - 0.1], 0.2, 0x8b8078);
    }
}
