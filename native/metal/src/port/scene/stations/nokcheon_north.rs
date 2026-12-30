//! Northern building of Nokcheon (117), photographs 2527 and 2528: on each side
//! a wide barrel of clear sheets on pale blue hoops that opens sideways to the
//! street between brick walls (way in 1 in the west, 2 in the east). Behind its
//! glazed back wall the stairs turn south and climb to the hall.
//!
//! The plan is OSM 624700673, straightened. The hall itself is on no
//! photograph: its walls repeat those of the southern building, and its height
//! is that of the hall of the app. The stairs down to the platforms are left out.
use super::nokcheon_south::{Barrel, span};
use super::street_face::{StreetFace, board, chord, write};
use crate::canvas::css;
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const CREAM: u32 = 0xd3cab4;
const PALE: u32 = 0xc6c9c6;
const BRICK: u32 = 0x9d4f3a;
const HOOP: u32 = 0x86b9c8;
const SHEET: u32 = 0x9cc6d4;
const DARK: u32 = 0x39555e;
const PANE: u32 = 0x4b625f;
/// Width of the covered stairs and of the landing at their foot.
const WIDE: f64 = 5.4;
const FOOT: f64 = 21.2;
const END: f64 = 26.7;
/// How far the landing comes out in front of the stairs.
const OUT: f64 = 1.8;
/// Southern wall of the hall, and its size across the tracks.
const SOUTH: f64 = 17.3;
const ACROSS: f64 = 25.2;

/// Outer walls of the stairs. 0 is the north wall of the hall.
fn west(t: f64) -> Frame {
    chord([6428.53, -8871.56], [6446.4, -8818.48], t)
}
fn east(t: f64) -> Frame {
    chord([6466.49, -8825.24], [6448.62, -8878.32], t)
}
/// `floor` is the level of the hall over the tracks.
pub fn nokcheon_north(b: &Batch, floor: f64) {
    b.on_axis(west, || {
        if let Some(f) = StreetFace::on_map(b) {
            let high = floor - f.level;
            way_in(&f, -1., high, "1");
            hall(&f, high);
        }
    });
    b.on_axis(east, || {
        if let Some(f) = StreetFace::on_map(b) {
            way_in(&f, 1., floor - f.level, "2");
        }
    });
}
const GUIDE_HALF: f64 = 0.15;
const GUIDE: u32 = 0xd8a63a;

/// In photo 2527 the west strip turns right towards the flight. The amount
/// of the turn is estimated from the existing landing, short of the riser.
fn west_turn(exit: &str, centre: f64) -> Option<([f64; 2], [f64; 2])> {
    if exit != "1" {
        return None;
    }
    let inside = -WIDE / 2.;
    Some(([centre + GUIDE_HALF, -FOOT - GUIDE_HALF], [inside, inside + 2. * GUIDE_HALF]))
}

/// Stair and landing on the side `s`, seen from the street.
fn way_in(f: &StreetFace, s: f64, high: f64, exit: &str) {
    let x = |p: f64, q: f64| span(s * p, s * q);
    let a = s * (FOOT + END) / 2.;
    let low = f.ground(a, OUT + 1.);
    Barrel { s, wide: WIDE, crown: 2., head: 0.4, foot: FOOT, end: FOOT + 0.3, low, high, sheet: SHEET, hoop: HOOP, wall: PALE }.draw(f);
    // Landing with its barrel across, from the back wall to the street.
    let half = (END - FOOT) / 2.;
    let arc = |j: f64| {
        let k = PI * j / 12.;
        [a + half * js::cos(k), low + 2.2 + 2.1 * js::sin(k)]
    };
    let n = 6.;
    let at = |i: f64| -WIDE + (WIDE + OUT) * i / n;
    for i in js::range_to(0., n) {
        let v = at(i);
        let r = if i == n { 0.1 } else { 0.06 };
        for j in js::range(0., 12.) {
            let ([p, g], [q, h]) = (arc(j), arc(j + 1.));
            f.rod([p, v, g], [q, v, h], r, HOOP);
            if i < n {
                let w = at(i + 1.);
                f.quad(f.glass(), [[p, v, g], [q, v, h], [q, w, h], [p, w, g]], SHEET, 2.4);
                f.rod([p, v, g], [p, w, g], 0.03, HOOP);
            }
        }
        // The side towards the stairs is open up to their outer wall.
        for (t, posts) in [(END, true), (FOOT, v > -0.1)] {
            if posts {
                f.rod([s * t, v, low], [s * t, v, low + 2.2], r, HOOP);
            }
        }
    }
    f.slab(PANEL, x(FOOT, END), [-WIDE, OUT], [low - 0.7, low + 0.02], 0x8f8f8b);
    let side = |t: f64, [u, v]: [f64; 2]| {
        f.slab(PANEL, x(t - 0.12, t + 0.12), [u, v], [low - 0.6, low + 1.05], PALE);
        f.slab(f.glass(), x(t - 0.03, t + 0.03), [u, v], [low + 1.05, low + 2.2], 0xa9c4cb);
        for y in [1.08, 1.45, 2.2] {
            f.rod([s * t, u, low + y], [s * t, v, low + y], 0.045, DARK);
        }
    };
    side(END, [-WIDE, OUT]);
    side(FOOT, [0., OUT]);
    // Back wall: panels, a row of small windows and tall panes to the arch.
    f.slab(PANEL, x(FOOT, END), [-WIDE - 0.12, -WIDE + 0.12], [low - 0.6, low + 1.05], PALE);
    f.slab(f.glass(), x(FOOT, END), [-WIDE - 0.03, -WIDE + 0.03], [low + 1.05, low + 2.2], 0xa9c4cb);
    for j in js::range(0., 12.) {
        let ([p, g], [q, h]) = (arc(j), arc(j + 1.));
        f.quad(f.glass(), [[p, -WIDE, low + 2.2], [q, -WIDE, low + 2.2], [q, -WIDE, h], [p, -WIDE, g]], SHEET, 2.4);
    }
    for y in [1.08, 1.45, 2.2, 3.2] {
        let r = half * if y > 3. { 0.87 } else { 1. };
        f.rod([a - r, -WIDE + 0.06, low + y], [a + r, -WIDE + 0.06, low + y], 0.045, DARK);
    }
    // Six bays in the west return, each with two small lights just above
    // the sill (2527). Reuse the existing glass, rails and lower panels.
    let bays = if exit == "1" { 6. } else { 5. };
    for i in js::range(1., bays) {
        let o = half * (2. * i / bays - 1.);
        let up = 2.2 + 2.1 * js::sqrt(js::max(0., 1. - (o / half) * (o / half)));
        f.rod([a + o, -WIDE + 0.06, low + 1.05], [a + o, -WIDE + 0.06, low + up], 0.045, DARK);
    }
    if exit == "1" {
        for i in js::range(0., bays) {
            let left = a - half + 2. * half * i / bays;
            let mid = left + half / bays;
            f.rod([mid, -WIDE + 0.06, low + 1.08], [mid, -WIDE + 0.06, low + 1.45], 0.022, DARK);
            if i > 0. {
                let v = -WIDE + 0.124;
                let (l, r) = (left - 0.009, left + 0.009);
                let (foot, sill) = (low + 0.03, low + 1.04);
                f.quad(Mat::PAINT, [[l, v, foot], [r, v, foot], [r, v, sill], [l, v, sill]], DARK, 1.);
            }
        }
    }
    // Tubes of light below the hoops.
    for v in [-3.6, -0.6] {
        f.box_(Mat::LAMP, a, v, low + 3.5, 1.3, 0.05, 0.12, 0xeef2f4);
    }
    // Brown board with yellow letters across the arch.
    let key = board(f.b, &format!("nokcheon-north-{exit}"), [1536., 176.], 0.6, |p, w, h| {
        p.set_fill_style(css("#2f2622"));
        p.fill_rect(0., 0., w, h);
        p.set_fill_style(css("#fff"));
        p.begin_path();
        p.arc(230., h / 2., 62., 0., 2. * PI);
        p.fill();
        write(p, "1호선", [180., h * 0.53], h * 0.26, "#d2556e", 100.);
        write(p, "녹천", [320., h * 0.53], h * 0.68, "#f0b83c", 260.);
        write(p, "(북부)", [600., h * 0.58], h * 0.42, "#f0b83c", 200.);
        write(p, "Nokcheon", [850., h * 0.34], h * 0.32, "#f0b83c", 270.);
        write(p, "鹿川", [850., h * 0.74], h * 0.26, "#f0b83c", 270.);
        write(p, &format!("{exit}번출입구"), [1170., h * 0.55], h * 0.42, "#f0b83c", 330.);
    });
    let long = 2. * half - 0.5;
    f.box_(Mat::PAINT, a, OUT - 0.06, low + 2.55, long, long * 176. / 1536. + 0.06, 0.12, 0x2f2622);
    f.sign(key, a, OUT + 0.01, low + 2.55, long, long * 176. / 1536.);
    // Brick walls to both sides, on a pale foot. They end before a road.
    for (p, q) in [(FOOT - 5., FOOT - 0.15), (END + 0.15, END + 5.)] {
        let t = s * (p + q) / 2.;
        if !f.free(t, OUT - 0.3, 1.) {
            continue;
        }
        let y = f.ground(t, OUT - 0.3);
        f.slab(PANEL, x(p, q), [OUT - 0.45, OUT - 0.15], [y - 0.6, y + 0.45], 0xc9c5bc);
        f.slab(Mat::BASE, x(p, q), [OUT - 0.42, OUT - 0.18], [y + 0.45, y + 2.1], BRICK);
        for o in js::upto(0.6, 2.05, 0.15) {
            f.slab(Mat::BASE, x(p, q), [OUT - 0.424, OUT - 0.176], [y + o - 0.008, y + o + 0.008], 0xb98a78);
        }
        f.slab(PANEL, x(p, q), [OUT - 0.47, OUT - 0.13], [y + 2.1, y + 2.18], 0xa8a49b);
    }
    let strip = [a - GUIDE_HALF, a + GUIDE_HALF];
    let apron = [OUT, OUT + 5.];
    f.slab(Mat::PAINT, strip, [-WIDE / 2., OUT], [low + 0.02, low + 0.03], GUIDE);
    f.pave(f.worn(), x(FOOT - 1., END + 1.), apron, 0xa5a39d, 1.6, 0.01);
    if let Some(([l, r], [u, v])) = west_turn(exit, a) {
        // Two painted extensions sharing only an edge with the old strip.
        // The outer one follows the same terrain and street limit as the apron.
        f.pave(Mat::PAINT, strip, apron, GUIDE, 1., 0.03);
        let y = low + 0.03;
        f.quad(Mat::PAINT, [[l, u, y], [r, u, y], [r, v, y], [l, v, y]], GUIDE, 1.);
    }
}
/// Deck, walls and roof over the tracks, on rooms beside them.
fn hall(f: &StreetFace, high: f64) {
    let far = -ACROSS;
    let top = high + 3.9;
    f.slab(PANEL, [0., SOUTH], [far, 0.], [high - 1., high], 0xa9a497);
    f.slab(PANEL, [0., SOUTH], [far, 0.], [top - 0.15, top], 0xb9b5a8);
    for a in [0.1, SOUTH - 0.1] {
        let plane = [a - 0.1, a + 0.1];
        // The heads of the stairs stay open in the north.
        let [u, v] = if a > 5. { [far, 0.] } else { [-15.5, -WIDE] };
        f.slab(PANEL, plane, [u, v], [high - 1., high + 0.9], CREAM);
        f.slab(PANEL, plane, [far, 0.], [high + 2.7, top + 0.35], CREAM);
        f.slab(f.glass(), [a - 0.03, a + 0.03], [u, v], [high + 0.9, high + 2.7], PANE);
        for w in js::through(u, v, 1.5) {
            f.box_(PANEL, a, w, high + 1.8, 0.14, 1.8, 0.1, 0x8d9793);
        }
    }
    // The hall reaches farther out than the eastern stairs.
    f.slab(PANEL, [0., 0.2], [far, -21.2], [high - 1., high + 2.7], CREAM);
    for (v, o) in [(0., 1.), (far, -1.)] {
        let [p, q] = span(v, v - o * 0.3);
        let foot = js::min(f.ground(0., v), f.ground(SOUTH, v)) - 0.6;
        f.slab(PANEL, [0., SOUTH], [p, q], [foot, high + 0.9], CREAM);
        f.slab(PANEL, [0., SOUTH], [p, q], [high + 2.7, top + 0.35], CREAM);
        f.slab(f.glass(), [0., SOUTH], span(v - o * 0.12, v - o * 0.18), [high + 0.9, high + 2.7], PANE);
        for a in js::through(0., SOUTH, 1.5) {
            f.box_(PANEL, a, v - o * 0.1, high + 1.8, 0.1, 1.8, 0.14, 0x8d9793);
        }
        // Inner wall and ends of the rooms below, clear of the trains.
        let inner = v - o * 4.8;
        f.slab(PANEL, [0., SOUTH], span(inner, inner + o * 0.2), [foot, high - 1.], 0xb9b2a0);
        for a in [0.15, SOUTH - 0.15] {
            f.slab(PANEL, [a - 0.15, a + 0.15], span(inner, v), [foot, high - 1.], CREAM);
        }
    }
}

#[cfg(test)]
#[test]
fn nokcheon_north_guide_turns_only_at_the_west_landing() {
    let a = -(FOOT + END) / 2.;
    assert!(west_turn("2", -a).is_none());
    let ([l, r], [u, v]) = west_turn("1", a).unwrap();
    assert_eq!((l, u), (a + GUIDE_HALF, -WIDE / 2.));
    assert!(l < r && r < -FOOT);
    assert!(u > -WIDE && v < 0.);
    assert!((v - u - 0.30).abs() < 1e-9);
}
