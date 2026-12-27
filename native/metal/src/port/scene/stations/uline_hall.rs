//! src/scene/stations/uline-hall.ts
//!
//! The small ticket hall below the platforms of the U Line: doors at the foot
//! of both stairs, a short paid area, one row of gates and a white ceiling with
//! a flush ring of light over the open floor (photographs 31117, 31130, 44756,
//! 43868, 33230 and 33248). It keeps within the storey drawn in uline.ts. Which
//! end the gates face and all lengths are estimates.
use crate::course::{Course, Platform};
use crate::js::{self, PI};
use crate::material::Mat;
use crate::scene::concourse::{Flight, Hall, keep_hall};
use crate::scene::geometry::{Batch, P};
use crate::scene::open_station::{Apron, well_centre};
use crate::scene::platform_access::{UNDERPASS_DROP, below_concourse};
use crate::scene::platform_finish::GLOSS_PAVING;
use crate::scene::stations::hall_crown::{Oval, in_oval};
use crate::scene::stations::uline::u_line_hall;
use crate::scene::stations::uline_ways;
use std::sync::Arc;

const FROM: f64 = 7.14;
const PAID: f64 = 3.7;
const WIDE: f64 = 2.3;
/// Left between the hall and the end of the storey, for the exits.
const TAIL: f64 = 1.75;
pub fn plan_uline_hall(c: &Course, st: &Platform, aprons: &[Apron], f: f64) -> Option<Arc<Hall>> {
    if !u_line_hall(&c.line.code, &st.stop.code) || !below_concourse(st) || aprons.is_empty() {
        return None;
    }
    let left = js::min_of(aprons.iter().map(|p| p.left)) + 0.3;
    let right = js::max_of(aprons.iter().map(|p| p.right)) - 0.3;
    // Below stairs that go down the other way the hall is turned with them.
    let way = uline_ways::foot(c, st);
    let foot = st.d + way * 7.;
    let turn = (way < 0.).then_some(foot);
    let a = if way > 0. { st.d + FROM } else { foot + FROM - 7. };
    let gate = a + PAID;
    let z = if way > 0. { st.d + st.half - TAIL } else { foot - 7. + st.half - TAIL };
    let off = js::min(4.1, (right - left) * 0.24);
    let mid = (left + right) / 2.;
    if z < gate + 5. || right - left < 9.5 {
        return None;
    }
    let head = if way > 0. { st.d - 7. } else { foot - 14. };
    let across = |x: f64| if way > 0. { x } else { left + right - x };
    let wide = uline_ways::belt_well(st).map_or(WIDE, |half| 2. * half + 0.14);
    let flight = |p: &Apron| Flight { d: head, x: across(well_centre(c, st, p.left, p.right)), width: wide, low: 0., count: 0. };
    let hall = Hall {
        y: f - UNDERPASS_DROP,
        a,
        gate,
        z,
        left,
        right,
        flights: aprons.iter().map(flight).collect(),
        well: [a, a],
        doors: true,
        under: true,
        mouths: [mid - off, mid + off],
        turn,
        ..Hall::default()
    };
    Some(keep_hall(c, st, hall))
}
/// Brown stone bands both ways between the grey slabs, with a small black
/// stone where they meet (53879, 36426, 36436, 36454 and 36459).
pub fn u_line_floor(b: &Batch, &Hall { y, a, z, left, right, .. }: &Hall, brown: u32) {
    const W: f64 = 0.13;
    let h = y + 0.004;
    let cols = js::round((right - left - 1.6) / 2.6);
    let rows = js::round((z - a - 1.4) / 2.6);
    let xs: Vec<f64> = js::range_to(0., cols).map(|i| left + 0.8 + (right - left - 1.6) * i / cols).collect();
    let ds: Vec<f64> = js::range_to(0., rows).map(|i| a + 0.7 + (z - a - 1.4) * i / rows).collect();
    for &x in &xs {
        b.sweep(GLOSS_PAVING, a, z, &[P(x - W, h), P(x + W, h)], brown, 2.4, 3.2);
    }
    for &d in &ds {
        b.sweep(GLOSS_PAVING, d - W, d + W, &[P(left, h + 0.001), P(right, h + 0.001)], brown, 2.4, 3.2);
    }
    for &d in &ds {
        for &x in &xs {
            b.sweep(GLOSS_PAVING, d - W, d + W, &[P(x - W, h + 0.003), P(x + W, h + 0.003)], 0x2b2a2a, 2.4, 3.2);
        }
    }
}
/// Ceiling ring over the way from the stairs to the gates.
pub fn u_line_oval(&Hall { a, gate, left, right, .. }: &Hall) -> Oval {
    Oval { d: (a + gate) / 2., x: (left + right) / 2., rd: PAID / 2. - 0.25, rx: js::min((right - left) / 2. - 3., 3.4) }
}
pub fn in_uline_oval(o: &Oval, d: f64, x: f64) -> bool {
    in_oval(o, d, x, 0.5)
}
/// A cream collar that stands down from the panels, brighter inside.
pub fn u_line_ring(b: &Batch, o: &Oval, top: f64) {
    let n = 32.;
    let cream = 0xe9dfc6;
    let at = |i: f64, k: f64, h: f64| {
        let t = PI * 2. * i / n;
        b.coord(o.d - js::cos(t) * (o.rd - k), o.x + js::sin(t) * (o.rx - k), top - h)
    };
    let ring = |key: Mat, k: f64, h: f64, q: f64, u: f64, color: u32| {
        for i in js::range(0., n) {
            b.quad(key, at(i, k, h), at(i + 1., k, h), at(i + 1., q, u), at(i, q, u), color, 1.);
        }
    };
    ring(Mat::BASE, 0., 0., 0., 0.2, cream);
    ring(Mat::BASE, 0., 0.2, 0.3, 0.2, cream);
    ring(Mat::BASE, 0.3, 0.2, 0.42, 0.01, 0xf6efdc);
    ring(Mat::LAMP, 0.42, 0.012, 0.5, 0.012, 0xfff4dc);
}
/// Staff room behind the paid area, between the two doors: a long window with
/// three screens above it, and the brown board with the maps beside it.
pub fn u_line_office(b: &Batch, hall: &Hall) {
    let (a, y) = (hall.a, hall.y);
    let xs = || hall.flights.iter().map(|f| f.x);
    if hall.flights.len() < 2 {
        return;
    }
    let (l, r) = (js::min_of(xs()), js::max_of(xs()));
    if r - l < 8. {
        return;
    }
    let mid = (l + r) / 2.;
    let block =
        |key: Mat, x: f64, h: f64, w: f64, tall: f64, deep: f64, color: u32| b.box_(key, a + deep / 2., x, y + h, w, tall, deep, color);
    let x = mid - 1.1;
    let w = 4.4;
    block(Mat::PAINT, x, 1.46, w + 0.12, 1.12, 0.05, 0xd9dcdc);
    for k in [-1., 0., 1.] {
        block(Mat::RUBBER, x + k * w / 3., 1.46, w / 3. - 0.07, 1., 0.06, 0x262d31);
    }
    for k in [-1., 0., 1.] {
        block(Mat::RUBBER, x + k * 1.42, 2.36, 1.38, 0.6, 0.12, 0x111417);
        block(Mat::PAINT, x + k * 1.42, 2.52, 1.32, 0.22, 0.124, if k != 0. { 0x1f5fae } else { 0x3a4650 });
        if k != 0. {
            for h in [2.33, 2.18] {
                block(Mat::LIGHT, x + k * 1.42, h, 0.9, 0.045, 0.124, if h > 2.3 { 0xf2f4f4 } else { 0xe6dc4a });
            }
        }
    }
    // Dark door of the staff room, then the board.
    block(Mat::STEEL, x + w / 2. + 0.62, 1.08, 1., 2.16, 0.05, 0xb9bdbe);
    block(Mat::RUBBER, x + w / 2. + 0.62, 1.05, 0.88, 2.04, 0.06, 0x23282c);
    let q = x + w / 2. + 2.45;
    if q + 1.05 < r - 1.25 {
        block(Mat::BASE, q, 1.5, 2.1, 1.5, 0.05, 0x4d443d);
        block(Mat::PAINT, q, 2.14, 2., 0.14, 0.056, 0xe08a22);
        for k in [-1., 0., 1.] {
            block(Mat::PAINT, q + k * 0.64, 1.36, 0.58, 1., 0.058, 0xe9ebe8);
        }
    }
}

/// Fare adjustment machine on the side wall before the gates: a white body
/// with blue flanks, a sloping head with a screen and a row of slots at hand
/// height (40501, 53879, 36431, 36454, 36459). Sizes are estimates.
pub fn u_line_adjuster(b: &Batch, hall: &Hall) {
    const WHITE: u32 = 0xe2e0d8;
    const BLUE: u32 = 0x2b50b4;
    let (d, wall, y) = (hall.gate - 1.15, hall.left, hall.y);
    let block = |key: Mat, o: f64, x: f64, h: f64, deep: f64, tall: f64, wide: f64, color: u32| b.box_(key, d + o, wall + x, y + h, deep, tall, wide, color);
    block(Mat::PAINT, 0., 0.3, 0.52, 0.56, 1.04, 0.66, WHITE);
    for o in [-0.335, 0.335] {
        block(Mat::PAINT, o, 0.27, 0.8, 0.5, 1.6, 0.02, BLUE);
    }
    block(Mat::PAINT, 0., 0.32, 1.02, 0.6, 0.06, 0.7, BLUE);
    block(Mat::PAINT, 0., 0.24, 1.34, 0.42, 0.62, 0.66, WHITE);
    block(Mat::RUBBER, -0.07, 0.455, 1.36, 0.02, 0.36, 0.42, 0x23282d);
    block(Mat::LIGHT, -0.07, 0.468, 1.37, 0.01, 0.27, 0.33, 0xb9cbd6);
    block(Mat::RUBBER, 0.23, 0.455, 1.38, 0.02, 0.24, 0.12, 0x2d3236);
    block(Mat::PAINT, 0., 0.26, 1.7, 0.38, 0.1, 0.62, 0x20305c);
    for o in [-0.16, 0.04, 0.2] {
        block(Mat::RUBBER, o, 0.585, 0.86, 0.02, 0.13, 0.14, 0x2a2e31);
    }
    block(Mat::RUBBER, -0.27, 0.585, 0.84, 0.02, 0.22, 0.05, 0x2a2e31);
}
