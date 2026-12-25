//! Bongmyeong (P170): the glass front on Chadol-ro, photographs 24954, 34322
//! and 37390.
//!
//! A tall curtain wall under a flat white roof that juts out, blue glass at
//! both ends, a recessed ground floor behind white cornices on the left, a dark
//! wedge where the glass comes down to the pavement, a green bicycle shed, and
//! a covered stair falling away to the right. The wall is the side of OSM
//! 472154930 that looks at the four-lane road; way in 1 lies at its right end.
//! Heights are scaled by the taxis and the doors.
use super::street_face::{StreetFace, banner, chord, cut_letters, entrance_board, panels};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;
use crate::scene::platform_finish::ROOF_DECK;

const PANEL: Mat = mat("front-panel");
const PALE: u32 = 0xe0e3e3;
const SEAM: u32 = 0xa7adaf;
const PANE: u32 = 0x5f7f8a;
const FRAME: u32 = 0xc3cacc;
const BLUE: u32 = 0x234f86;
const HALF: f64 = 23.4;

fn axis(t: f64) -> Frame {
    chord([13944.2, 84904.2], [13982.9, 84877.7], t)
}
pub fn bongmyeong_front(b: &Batch) {
    b.on_axis(axis, || {
        if let Some(f) = StreetFace::on_map(b) {
            front(&f);
            stair(&f);
            square(&f);
        }
    });
}
fn front(f: &StreetFace) {
    let b = f.b;
    let (left, right, wedge) = (-19.6, 20.4, 1.);
    let (belt, top) = (4.4, 11.2);
    // Curtain wall, on the right down to the pavement.
    f.glazing([left, wedge], 0.5, [belt, top], [1.7, 1.35], PANE, FRAME);
    f.glazing([wedge, right], 0.5, [0.15, top], [1.7, 1.38], PANE, FRAME);
    for a in [left, right] {
        f.slab(f.glass(), [a - 0.03, a + 0.03], [-3., 0.5], [belt, top], PANE);
        f.box_(Mat::PAINT, a, 0.5, (belt + top) / 2., 0.16, top - belt, 0.16, FRAME);
    }
    // Blue glass set back at both ends.
    for span in [[-HALF, left], [right, HALF]] {
        f.glazing(span, -1., [0.2, top - 0.3], [1.3, 1.35], BLUE, 0x3c639a);
    }
    for (a, o) in [(-HALF, 1.), (HALF, -1.)] {
        f.slab(PANEL, [js::min(a, a + o * 0.3), js::max(a, a + o * 0.3)], [-8., -1.], [-1.5, top], PALE);
    }
    // Three thin cornices over the recessed ground floor on its columns.
    for y in [3.55, 3.9, 4.25] {
        f.slab(PANEL, [left - 0.3, wedge], [-1.4, 0.95], [y, y + 0.17], PALE);
    }
    f.slab(PANEL, [left, wedge], [-1.4, 0.55], [3.5, belt], 0xc9cecf);
    panels(f, [left, wedge], -1.4, [-1.2, 3.5], [2.4, 1.2], 0xc9c0ae, 0x9d9585);
    for i in js::range(0., 4.) {
        let a = left + 2.6 + i * 4.8;
        f.glazing([a - 1.6, a + 1.6], -1.34, [1.5, 3.], [1.6, 1.5], 0x33464c, 0x8f9799);
    }
    for i in js::range_to(0., 3.) {
        f.box_(PANEL, left + 0.4 + i * 6., 0.3, 1.2, 0.55, 4.8, 0.55, PALE);
    }
    // Dark wedge leaning towards the glass.
    f.quad(PANEL, [[wedge + 0.2, 0.62, 0.], [wedge + 4.4, 0.62, 0.], [wedge + 1.3, 0.62, 3.6], [wedge + 0.2, 0.62, 3.6]], 0x34393c, 2.4);
    f.slab(PANEL, [wedge - 0.1, wedge + 0.2], [-1.4, 0.62], [-1., 3.6], 0x34393c);
    // Roof with its deep eave.
    f.slab(PANEL, [left - 2., right + 1.6], [-9., 2.5], [top + 0.25, top + 1.05], PALE);
    f.quad(ROOF_DECK, [[left - 2., -9., top + 1.07], [right + 1.6, -9., top + 1.07], [right + 1.6, 2.5, top + 1.07], [left - 2., 2.5, top + 1.07]], 0xb9bfc0, 2.4);
    for a in js::upto(left - 0.5, right + 1.6, 1.5) {
        f.slab(Mat::BASE, [a - 0.012, a + 0.012], [2.5, 2.515], [top + 0.25, top + 1.05], SEAM);
        f.slab(Mat::BASE, [a - 0.012, a + 0.012], [0.6, 2.5], [top + 0.235, top + 0.25], SEAM);
    }
    let name = cut_letters(b, "bongmyeong-letters", [1024., 384.], &[("봉명역", 0.34, 0.6, 0.12, 0x2458a4), ("Bongmyeong Station 鳳鳴驛", 0.85, 0.19, 0., 0x2458a4)]);
    f.letters(name, 14., 0.95, 9., 7.4, 2.775, 0.16);
    // Way in under a flat canopy at the right.
    let (a, z) = (right - 5.4, HALF);
    f.slab(PANEL, [a, z], [0.5, 3.6], [3.3, 3.9], PALE);
    f.slab(PANEL, [z - 0.5, z], [3., 3.5], [-0.5, 3.3], PALE);
    f.slab(Mat::DIM, [a + 0.6, z - 0.6], [1.8, 2.], [3.28, 3.3], 0xf4efdf);
    f.doorway([a + 0.7, a + 3.9], 0.55, 2.45, FRAME);
    let sign = entrance_board(b, "bongmyeong-way-in", &[("P170", "#2a62b8")], ["봉명", "Bongmyeong", "鳳鳴"], "1");
    f.box_(Mat::PAINT, (a + z) / 2., 3.66, 3.6, 5., 0.6, 0.12, 0x1d4f9e);
    f.sign(sign, (a + z) / 2., 3.73, 3.6, 4.7, 0.539);
}
/// Covered stair from the hall down to the right, seen from its side.
fn stair(f: &StreetFace) {
    let (a, z, u, v) = (HALF, HALF + 14.5, -5.6, -2.8);
    let floor = |x: f64| 6.6 - 5.4 * (x - a) / (z - a);
    let corners = |x: f64, y: f64, w: f64| [x, w, floor(x) + y];
    for w in [u, v] {
        for (low, high, key, color) in [(-0.9, 1., PANEL, PALE), (1., 2.5, f.glass(), PANE), (2.5, 3., PANEL, PALE)] {
            f.quad(key, [corners(a, low, w), corners(z, low, w), corners(z, high, w), corners(a, high, w)], color, 2.4);
        }
        for i in js::range_to(0., 8.) {
            let x = a + (z - a) * i / 8.;
            f.rod(corners(x, 1., w), corners(x, 2.5, w), 0.05, FRAME);
        }
    }
    for (y, color) in [(-0.9, 0x9a9f9f), (0., 0x8d8f8c), (3., 0xaeb4b5)] {
        f.quad(PANEL, [corners(a, y, u), corners(z, y, u), corners(z, y, v), corners(a, y, v)], color, 2.4);
    }
    for x in [a + 5., a + 10.] {
        let foot = f.ground(x, (u + v) / 2.) - 0.4;
        f.box_(PANEL, x, (u + v) / 2., (foot + floor(x) - 0.9) / 2., 0.5, floor(x) - 0.9 - foot, 1.4, 0xbfc2c0);
    }
}
/// Buff brick with red bands, the bicycle shed and the pillar with the name.
fn square(f: &StreetFace) {
    let worn = f.worn();
    f.pave(worn, [-HALF, HALF + 3.], [0.6, 9.], 0xc9a784, 2.4, 0.01);
    for v in [3.4, 7.] {
        f.pave(worn, [-HALF, HALF + 3.], [v, v + 0.5], 0xb0694c, 2.4, 0.022);
    }
    for a in js::upto(-20., HALF, 6.) {
        f.pave(worn, [a, a + 0.5], [0.6, 9.], 0xb0694c, 2.4, 0.024);
    }
    let (a, z, u, v) = (5.8, 14.2, 1.1, 3.1);
    for i in js::range_to(0., 3.) {
        let x = a + (z - a) * i / 3.;
        f.rod([x, u + 0.1, 0.], [x, u + 0.1, 2.1], 0.05, 0x5d6f62);
        f.rod([x, u + 0.1, 2.1], [x, v, 2.45], 0.04, 0x5d6f62);
    }
    f.quad(f.glass(), [[a, u, 2.12], [z, u, 2.12], [z, v, 2.48], [a, v, 2.48]], 0x4b9a78, 2.4);
    f.box_(Mat::STEEL, (a + z) / 2., (u + v) / 2., 0.4, z - a - 0.6, 0.05, 0.05, 0xb9bebf);
    let (x, w) = (HALF + 6., 6.5);
    if f.free(x, w, 0.6) {
        let y = f.ground(x, w);
        f.box_(Mat::PAINT, x, w, y + 2.7, 1.05, 5.4, 0.28, 0x2b5fa3);
        banner(f, "bongmyeong-pillar", [x, w + 0.16], [y + 1.9, y + 5.2], 0.9, "#2b66ad", "#f4f7fa", "봉명역");
    }
}
