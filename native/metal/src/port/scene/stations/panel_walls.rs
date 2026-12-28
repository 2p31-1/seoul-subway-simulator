use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, P, Sweep};
use crate::scene::platform_finish::Wall;

/// Hoeryong on the U Line has no windows beside its platforms. Pale panels,
/// 1.2 by 0.6 m, run from the floor to the eaves (20227, 33260), and the
/// outside is clad in amber (41808, 41813).
pub fn panelled(id: &str) -> bool {
    id == "U111"
}
pub fn panel_wall(b: &Batch, st: &Platform, x: f64, s: f64, [a, z]: [f64; 2], f: f64, roof: f64) {
    let (out, face) = (x + s * 0.045, x - s * 0.064);
    let pitch = Wall::Panel.pitch();
    let piece = |from: f64, to: f64, outer: f64, inner: f64| {
        b.sweep(Mat::BASE, from, to, &[P(out, outer), P(out, roof), P(face, roof)], AMBER, 2., 6.);
        let laid = Sweep { uv_origin: js::round(st.d / pitch) * pitch, ..Sweep::default() };
        b.sweep_with(Wall::Panel.material(), from, to, &[P(face, roof), P(face, inner)], 0xcdced5, pitch, 3.2, laid);
    };
    if !gated(&b.course, st, s) {
        piece(a, z, -1.42, f);
        return;
    }
    let d = gate_way(&b.course, st);
    let [u, v] = [d - GATES / 2., d + GATES / 2.];
    piece(a, u, -1.42, f);
    piece(v, z, -1.42, f);
    piece(u, v, f + HEAD, f + HEAD);
    b.sweep(Mat::BASE, u, v, &[P(out, -1.42), P(out, f - 0.02)], AMBER, 2., 6.);
    gate_room(b, d, x, s, f);
}

const AMBER: u32 = 0xd9992b;
/// Width and height of the opening to the gates and the depth of the room behind it. Estimates.
const GATES: f64 = 6.4;
const HEAD: f64 = 2.7;
const DEEP: f64 = 3.2;
/// Where the gates of Hoeryong are along the platform. They are in the wall behind it
/// (41796, 28731), nearer to Balgok than the glass end (29369, 41804), and past the louvre
/// and the name on the outside (41808). The distance is an estimate.
pub fn gate_way(c: &Course, st: &Platform) -> f64 {
    st.d - c.dir * (st.half - 13.8)
}
/// Only the platform towards the street and Line 1 has a room behind its wall. By the
/// stream the wall is flat (41813).
pub fn gated(c: &Course, st: &Platform, s: f64) -> bool {
    !WEB_LOOK && panelled(&st.stop.code) && s * c.layout_sign(st.d) * c.dir < 0.
}
/// Steel gates with blue tops in one row and a railing beside them, under a low white
/// ceiling (31179, 41796). The hall beyond, which leads on to Line 1, is not built: the
/// room ends at a glass wall. Sizes are estimates.
fn gate_room(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let at = |key: Mat, along: f64, off: f64, y: f64, [w, h, l]: [f64; 3], color: u32| {
        b.box_(key, d + along, x + s * off, f + y, w, h, l, color);
    };
    let mid = DEEP / 2.;
    at(Mat::BASE, 0., mid, -0.15, [DEEP, 0.3, GATES], 0xb7b4ad);
    at(Mat::BASE, 0., mid, HEAD + 0.1, [DEEP, 0.2, GATES], 0xe6e7e4);
    at(Mat::BASE, 0., mid, HEAD + 0.24, [DEEP + 0.1, 0.08, GATES + 0.4], AMBER);
    at(Mat::BASE, 0., mid, -0.36, [DEEP + 0.1, 0.12, GATES + 0.4], AMBER);
    for e in [-1., 1.] {
        at(Mat::BASE, e * (GATES / 2. + 0.05), mid, HEAD / 2., [DEEP, HEAD, 0.1], 0xcdced5);
        at(Mat::BASE, e * (GATES / 2. + 0.15), mid, HEAD / 2. - 0.1, [DEEP + 0.1, HEAD + 0.6, 0.1], AMBER);
        at(Mat::LAMP, e * 1.5, mid, HEAD - 0.02, [0.6, 0.03, 1.2], 0xfff8ea);
    }
    at(Mat::GLASS, 0., DEEP, HEAD / 2., [0.06, HEAD, GATES], 0x9dbccb);
    for i in js::range_to(0., 4.) {
        at(Mat::STEEL, GATES * (i / 4. - 0.5), DEEP, HEAD / 2., [0.09, HEAD, 0.07], 0xb9bfc2);
    }
    // The way of platform_access.rs goes through the lane in the middle, which is the wide one.
    for along in [-1.35, -0.6, 0.6, 1.35, 2.1] {
        at(Mat::STEEL, along, 1.1, 0.5, [1.3, 1., 0.22], 0xb4b8b9);
        at(Mat::PAINT, along, 1.1, 1.015, [1.3, 0.03, 0.23], 0x2b55a8);
    }
    let rail = [-GATES / 2., -1.46];
    for y in [0.15, 0.95] {
        at(Mat::STEEL, (rail[0] + rail[1]) / 2., 1.1, y, [0.05, 0.06, rail[1] - rail[0]], 0xb9bdbe);
    }
    for i in js::range_to(0., 6.) {
        at(Mat::STEEL, rail[0] + (rail[1] - rail[0]) * i / 6., 1.1, 0.5, [0.04, 0.95, 0.04], 0xb9bdbe);
    }
}

/// Namchuncheon: pale battens lie across the panels above the window band and
/// below it (2015, 26759, 31618, 33468). Their spacing is an estimate.
pub fn battens(b: &Batch, x: f64, s: f64, [a, z]: [f64; 2], [f, sill, head, roof]: [f64; 4]) {
    let face = x - s * 0.064;
    for [from, to] in [[f + 0.12, sill], [head, roof]] {
        for y in js::upto(from + 0.1, to - 0.06, 0.4) {
            let proud = face - s * 0.045;
            let bar = [P(proud, y - 0.03), P(proud, y + 0.03), P(face, y + 0.03)];
            b.sweep(Mat::PAINT, a, z, &bar, 0xc3c6c6, 1., 3.2);
        }
    }
}
