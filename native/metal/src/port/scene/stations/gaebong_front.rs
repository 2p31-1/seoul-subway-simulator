//! Gaebong (143) from both streets, photographs 18970, 26604, 27059 and 30904.
//!
//! Grey green tiles with green stripes. On either side a shopping block, a
//! lower part set back beside it, and a tan block whose corner stands open on a
//! round green column under an orange canopy, with the stair to the hall
//! between white walls with blue stripes. The parts are those of the outline OSM
//! 249675076 and the ways in lie at its notches. The hall behind is one box, so
//! the steps of the outline are shallower here. The photographs show three
//! storeys; they are stretched to the hall, which stands about 3 m higher over
//! the street than real ones do. The names of the shops are left out.
use super::street_face::{StreetFace, chord, cut_letters, entrance_board, panels};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const TILE: u32 = 0xa3a79c;
const JOINT: u32 = 0x82867c;
const TAN: u32 = 0xb9b3a4;
const GREEN: u32 = 0x2c6a55;
const ORANGE: u32 = 0xd0512f;
const PANE: u32 = 0x3b4f55;
const FRAME: u32 = 0x6f7a78;
const WHITE_WALL: u32 = 0xe4e5e1;
const BLUE: u32 = 0x2a53a0;
/// Room in front of the walls below the hall.
pub const ROOM: f64 = 4.4;

fn north(t: f64) -> Frame {
    chord([-10492.7, 7964.7], [-10587.1, 7941.4], t)
}
fn south(t: f64) -> Frame {
    chord([-10604.3, 7881.4], [-10499.1, 7907.4], t)
}
/// `top` is the level of the roof of the hall.
pub fn gaebong_front(b: &Batch, top: f64) {
    b.on_axis(north, || {
        if let Some(f) = StreetFace::on_map(b) {
            let top = top - f.level;
            plaza(&f, [-48.6, 5.6], top);
            back(&f, [5.6, 13.9], top);
            tan(&f, [19.2, 48.6], top, 1.);
            corner(&f, 19.2, 13.9, 1., top, "1");
            for i in js::range(0., 5.) {
                leaf(&f, 31. + i * 3.4, top - 5.);
            }
            rest(&f, [[-61.6, -48.6], [48.6, 84.6]], top);
        }
    });
    b.on_axis(south, || {
        if let Some(f) = StreetFace::on_map(b) {
            let top = top - f.level;
            tan(&f, [-54.2, 15.5], top, -1.);
            corner(&f, 15.5, 19.6, -1., top, "2");
            plaza(&f, [19.6, 54.2], top);
            rest(&f, [[-59., -54.2], [54.2, 87.2]], top);
            square(&f);
        }
    });
}
fn rest(f: &StreetFace, spans: [[f64; 2]; 2], top: f64) {
    for [a, z] in spans {
        panels(f, [a, z], 0., [-1.2, top], [2.4, 1.2], TILE, JOINT);
        stripes(f, [a, z], 0., top);
    }
}
fn stripes(f: &StreetFace, [a, z]: [f64; 2], v: f64, top: f64) {
    for y in [top - 0.35, top - 2.35, top - 6.3] {
        f.slab(PANEL, [a, z], [v, v + 0.03], [y, y + 0.22], GREEN);
    }
}
/// Shops: glass below, a band of windows and one of boards, windows in pairs.
fn plaza(f: &StreetFace, [a, z]: [f64; 2], top: f64) {
    let v = 1.4;
    let (shop, glass, boards) = (4.1, 7.7, 9.6);
    panels(f, [a, z], v, [glass, top], [1.5, 0.75], TILE, JOINT);
    stripes(f, [a, z], v, top);
    f.slab(PANEL, [a, z], [v - 0.4, v - 0.1], [-1.2, 0.4], 0x8a8d86);
    f.glazing([a, z], v - 0.1, [0.4, shop - 0.5], [1.8, 1.7], PANE, FRAME);
    f.glazing([a, z], v - 0.1, [shop + 0.6, glass], [1.8, 1.6], 0x46656a, FRAME);
    f.slab(PANEL, [a, z], [v - 0.4, v + 0.25], [shop - 0.5, shop + 0.6], 0x33479a);
    // Plain boards without names.
    let colors = [0x35508f, 0x2f8f86, 0xe3e4df, 0x5a6f8c, 0xb9473c];
    let n = js::max(2., js::round((z - a) / 6.8));
    for i in js::range(0., n) {
        let (p, q) = (a + (z - a) * i / n, a + (z - a) * (i + 1.) / n);
        f.slab(PANEL, [p + 0.15, q - 0.15], [v, v + 0.2], [glass + 0.15, boards], colors[(i as usize * 3 + 1) % 5]);
    }
    let n = js::round((z - a) / 5.4);
    for i in js::range(0., n) {
        let mid = a + (z - a) * (i + 0.5) / n;
        f.glazing([mid - 1.6, mid + 1.6], v + 0.05, [boards + 0.7, js::min(boards + 3., top - 2.6)], [1.6, 2.3], 0x566a70, 0xc9ccc8);
        f.slab(PANEL, [mid - 0.3, mid + 0.3], [v, v + 0.05], [top - 2., top - 1.4], ORANGE);
    }
    for x in js::through(a + 0.5, z - 0.5, (z - a - 1.) / js::round((z - a) / 9.)) {
        f.box_(PANEL, x, v - 0.05, (glass - 1.) / 2., 0.55, glass + 1., 0.35, TILE);
    }
    for x in [a, z] {
        f.slab(PANEL, [x - 0.04, x + 0.04], [-0.4, v], [-1.2, top], TILE);
    }
    f.slab(PANEL, [a - 0.1, z + 0.1], [-0.3, v + 0.12], [top, top + 0.25], 0x8f938a);
    let name = cut_letters(f.b, "gaebong-letters", [768., 256.], &[("개봉역", 0.5, 0.8, 0.12, 0xb9443a)]);
    f.letters(name, a + (z - a) / 2., v + 0.2, top - 1.3, 6.6, 2.2, 0.16);
}
/// The part set back in the north with the board on its roof.
fn back(f: &StreetFace, [a, z]: [f64; 2], top: f64) {
    let v = 0.05;
    let low = top - 1.2;
    panels(f, [a, z], v, [6.8, low], [1.5, 0.75], TILE, JOINT);
    panels(f, [a, z], v, [-1.2, 5.4], [1.5, 0.75], 0x6f736d, 0x595d57);
    f.slab(PANEL, [a, z], [v, v + 0.7], [5.6, 6.8], 0xe2e2dc);
    f.slab(PANEL, [a, z], [v, v + 0.03], [low - 0.4, low - 0.15], GREEN);
    for i in js::range(0., 4.) {
        let mid = a + (z - a) * (i + 0.5) / 4.;
        f.glazing([mid - 0.6, mid + 0.6], v + 0.04, [8.2, 10.3], [1.2, 2.1], 0x6b5a4a, 0x4a4f50);
        f.slab(PANEL, [mid - 0.22, mid + 0.22], [v, v + 0.04], [10.9, 11.35], ORANGE);
    }
    // Awning over the stalls.
    f.quad(PANEL, [[a, v + 0.1, 3.4], [z, v + 0.1, 3.4], [z, v + 2.6, 2.7], [a, v + 2.6, 2.7]], 0xa8322c, 2.4);
    f.slab(PANEL, [a, z], [v + 2.56, v + 2.6], [2.35, 2.72], 0xa8322c);
    f.slab(PANEL, [a + 0.3, z - 0.3], [v, v + 0.05], [0., 2.7], 0x2f2a28);
    let mid = (a + z) / 2.;
    let y = top + 2.1;
    f.slab(PANEL, [mid - 3.4, mid + 3.4], [-0.75, -0.3], [y - 1.55, y + 1.55], 0x2f62ae);
    for x in [mid - 2.6, mid, mid + 2.6] {
        f.box_(Mat::STEEL, x, -0.55, top, 0.12, 2.6, 0.12, 0x7d8486);
    }
    let name = cut_letters(f.b, "gaebong-roof", [1024., 448.], &[("개봉역", 0.36, 0.5, 0.1, 0xf4f7fa), ("Gaebong Station 開峰驛", 0.8, 0.17, 0., 0xf4f7fa)]);
    f.letters(name, mid, -0.22, y, 6.2, 2.7125, 0.07);
}
/// Tan block. `o` points from its open corner to the closed side.
fn tan(f: &StreetFace, [a, z]: [f64; 2], top: f64, o: f64) {
    let v = 0.6;
    let open = 9.;
    let (shut, over) = if o > 0. { ([a + open, z], [a, a + open]) } else { ([a, z - open], [z - open, z]) };
    panels(f, shut, v, [-1.2, top - 1.6], [1.5, 0.75], TAN, 0x979182);
    panels(f, over, v, [8.4, top - 1.6], [1.5, 0.75], TAN, 0x979182);
    // Upper edge leaning back.
    f.quad(PANEL, [[a, v, top - 1.6], [z, v, top - 1.6], [z, -0.9, top + 0.5], [a, -0.9, top + 0.5]], 0xc9c5b8, 2.4);
    f.slab(PANEL, [a, z], [v, v + 0.03], [top - 3.4, top - 3.2], 0xb07a66);
    for x in [a, z] {
        f.slab(PANEL, [x - 0.04, x + 0.04], [-0.4, v], [8.4, top - 1.6], TAN);
    }
    let end = if o > 0. { z } else { a };
    f.slab(PANEL, [end - 0.04, end + 0.04], [-0.4, v], [-1.2, 8.4], TAN);
}
/// Way in: the open corner at `at`, the notch between it and `side`, the stair.
fn corner(f: &StreetFace, at: f64, side: f64, o: f64, top: f64, exit: &str) {
    let b = f.b;
    let far = at + o * 9.;
    let span = |p: f64, q: f64| [js::min(p, q), js::max(p, q)];
    let whole = span(side, far);
    let (deep, head) = (-ROOM + 0.3, 8.4);
    let striped = |[p, q]: [f64; 2], [u, v]: [f64; 2], out: [f64; 2]| {
        f.slab(PANEL, [p, q], [u, v], [-0.6, head], WHITE_WALL);
        for y in [2.5, 4.7, 6.9] {
            f.slab(PANEL, [p - out[0], q + out[0]], [u - out[1], v + out[1]], [y, y + 0.32], BLUE);
        }
    };
    striped(whole, [deep - 0.1, deep], [0., 0.015]);
    for x in [side, far] {
        striped([x - 0.06, x + 0.06], [deep, 0.], [0.015, 0.]);
    }
    f.slab(PANEL, whole, [deep, 0.55], [head, head + 0.1], WHITE_WALL);
    f.slab(PANEL, whole, [deep, 0.6], [-0.3, 0.03], 0xa9a59b);
    for i in js::range(0., 3.) {
        f.slab(Mat::LAMP, span(side + o * (2.5 + i * 4.), side + o * (4. + i * 4.)), [-2.2, -1.9], [head - 0.04, head], 0xf4efdf);
    }
    // Wall of the notch over the way in.
    panels(f, span(side, at), 0.05, [head, top - 1.2], [1.5, 0.75], TILE, JOINT);
    // Steps up behind the closed side.
    let (foot, n) = (at + o * 0.6, 26.);
    for i in js::range(0., n) {
        let (p, q) = (foot + o * i * 0.32, far);
        if (q - p) * o > 0.05 {
            f.slab(Mat::BASE, span(p, q), [deep, -1.7], [i * 0.17, (i + 1.) * 0.17], 0xb3b0a8);
        }
    }
    let rise = |x: f64| js::max(0., (x - foot) * o) / 0.32 * 0.17;
    for v in [-1.65, deep + 0.15] {
        f.rod([foot, v, 0.95], [far, v, rise(far) + 0.95], 0.04, 0xc6cac9);
    }
    // Column and canopy.
    let x = at + o * 0.55;
    f.pole(PANEL, x, 0.1, [-0.6, top - 1.6], 0.48, GREEN);
    let c = span(at - o * 0.6, at + o * 6.);
    f.slab(PANEL, c, [0.6, 3.1], [7.2, 8.5], ORANGE);
    f.slab(PANEL, c, [0.65, 3.05], [7.17, 7.2], 0xe4e1d8);
    let mid = (side + far) / 2.;
    let sign = entrance_board(b, &format!("gaebong-way-in-{exit}"), &[("143", "#2a62b8")], ["개봉", "Gaebong", "開峰"], exit);
    f.box_(Mat::PAINT, mid, 0.62, 4.1, 7., 0.82, 0.14, 0x1d4f9e);
    f.sign(sign, mid, 0.7, 4.1, 6.8, 0.779);
    for s in [-1., 1.] {
        f.rod([mid + s * 3., 0.62, 4.5], [mid + s * 3., 0.5, head], 0.035, 0x8b9092);
    }
}
/// Green twig in relief on the tan wall in the north.
fn leaf(f: &StreetFace, a: f64, high: f64) {
    f.slab(PANEL, [a - 1.1, a + 1.1], [0.6, 0.63], [1.8, high + 0.3], 0x8c9384);
    f.rod([a, 0.68, 2.], [a, 0.68, high], 0.05, GREEN);
    for y in js::upto(2.6, high - 0.5, 0.75) {
        for s in [-1., 1.] {
            f.quad(PANEL, [[a, 0.67, y], [a + s * 0.45, 0.67, y + 0.2], [a + s * 0.8, 0.67, y + 0.8], [a + s * 0.25, 0.67, y + 0.55]], GREEN, 2.4);
        }
    }
}
/// Pale flags with grey bands and stone bollards on the square in the south.
fn square(f: &StreetFace) {
    let worn = f.worn();
    f.pave(worn, [-10., 20.], [1.8, 26.], 0xb7b2a8, 2.4, 0.01);
    for v in js::upto(4., 26., 4.5) {
        f.pave(worn, [-10., 20.], [v, v + 0.6], 0x8f8d88, 2.4, 0.022);
    }
    for i in js::range(0., 8.) {
        let (a, v) = (-8. + i * 3.8, 24.);
        if f.free(a, v, 0.5) {
            let y = f.ground(a, v);
            f.pole(PANEL, a, v, [y - 0.1, y + 0.6], 0.25, 0x9a9994);
        }
    }
}
