//! Way in 5 of Seokgye (120) at the corner by the underpass, photographs 42050
//! and 42051: an arched roof falling low on both sides over a frame of light
//! blue steel and glass, the board of Lines 1 and 6 over an opening between
//! granite posts, and the green pillar with the number. The place is the roof
//! OSM 1417439446. The length behind the front and the back wall are a guess.
use super::street_face::{StreetFace, banner, chord, entrance_board, poster};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const SKY: u32 = 0x6d9bc8;
const DARK: u32 = 0x3d4a57;
const PANE: u32 = 0x5c7a7a;
const GRANITE_GREY: u32 = 0xb5b3ac;

fn axis(t: f64) -> Frame {
    chord([7759.8, -5306.8], [7761.3, -5300.], t)
}
pub fn seokgye_exit(b: &Batch) {
    b.on_axis(axis, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        let (half, deep) = (3.45, -21.);
        // Height of the roof over `x`, from the middle.
        let roof = |x: f64| 6.5 - 0.085 * x * x - if js::abs(x) > half { (js::abs(x) - half) * 1.5 } else { 0. };
        let eave = half + 0.95;
        let n = 12.;
        for i in js::range(0., n) {
            let (p, q) = (-eave + 2. * eave * i / n, -eave + 2. * eave * (i + 1.) / n);
            for (o, color) in [(0., 0x3f6d62), (0.16, DARK)] {
                f.quad(PANEL, [[p, 0.9, roof(p) + o], [q, 0.9, roof(q) + o], [q, deep - 0.3, roof(q) + o], [p, deep - 0.3, roof(p) + o]], color, 2.4);
            }
            for v in [0.9, deep - 0.3] {
                f.quad(PANEL, [[p, v, roof(p) - 0.06], [q, v, roof(q) - 0.06], [q, v, roof(q) + 0.2], [p, v, roof(p) + 0.2]], SKY, 2.4);
            }
        }
        // Frame of blue steel with braces, glass between.
        for v in js::through(deep, 0.1, -deep / 5.) {
            for x in [-half, half] {
                f.box_(PANEL, x, v, roof(half) / 2. - 0.3, 0.24, roof(half) + 0.6, 0.24, SKY);
            }
            f.rod([-half, v, roof(half) - 0.1], [half, v, roof(half) - 0.1], 0.07, SKY);
        }
        for x in [-half, half] {
            f.slab(PANEL, [x - 0.15, x + 0.15], [deep, 0.], [-0.8, 1.], GRANITE_GREY);
            f.slab(f.glass(), [x - 0.03, x + 0.03], [deep, 0.], [1., roof(half)], PANE);
            for y in [1., 2.4, 3.8] {
                f.slab(Mat::PAINT, [x - 0.06, x + 0.06], [deep, 0.], [y - 0.04, y + 0.04], SKY);
            }
            for v in js::through(deep, -1., 1.4) {
                f.slab(Mat::PAINT, [x - 0.05, x + 0.05], [v - 0.03, v + 0.03], [1., roof(half)], SKY);
            }
        }
        // Front: glass over the board, granite beside the opening.
        let gate = 2.35;
        f.glazing([-half, half], 0., [3.35, roof(half)], [1.7, 1.1], PANE, SKY);
        for i in js::range(0., 8.) {
            let (p, q) = (-half + 2. * half * i / 8., -half + 2. * half * (i + 1.) / 8.);
            f.quad(f.glass(), [[p, 0., roof(half)], [q, 0., roof(half)], [q, 0., roof(q)], [p, 0., roof(p)]], PANE, 2.4);
        }
        for [p, q] in [[-half, -gate], [gate, half]] {
            f.slab(PANEL, [p, q], [-0.5, 0.05], [-0.6, 2.75], GRANITE_GREY);
        }
        f.slab(PANEL, [-half, half], [-0.4, 0.05], [2.7, 3.35], 0xb9bdbd);
        f.doorway([-gate, gate], -0.05, 2.7, 0xb9bdbd);
        for s in [-1., 1.] {
            f.box_(PANEL, s * 2.9, 0.9, 0.55, 0.5, 1.7, 0.5, 0xc9c7c0);
        }
        f.slab(PANEL, [-2.6, 2.6], [0., 1.5], [-0.4, 0.12], 0xa9a69e);
        let sign = entrance_board(b, "seokgye-way-in-5", &[("120", "#2a62b8"), ("644", "#a5602f")], ["석계", "Seokgye", "石溪"], "5");
        f.box_(Mat::PAINT, 0., 0.12, 3.03, 5.9, 0.7, 0.12, 0x1d4f9e);
        f.sign(sign, 0., 0.19, 3.03, 5.7, 0.653);
        f.box_(Mat::PAINT, 0., 0.14, 2.72, 5.9, 0.1, 0.12, 0xa5602f);
        // Pillar on the pavement.
        let (x, v) = (5.4, 3.2);
        if f.free(x, v, 0.6) {
            let y = f.ground(x, v);
            f.box_(Mat::STEEL, x, v, y + 2.4, 0.14, 4.9, 0.14, 0x70777a);
            banner(&f, "seokgye-pillar", [x, v + 0.1], [y + 2.6, y + 5.], 0.62, "#1f6a63", "#f4f7fa", "석계");
            let five = poster(b, "seokgye-pillar-5", [192., 192.], "#f0c419", "#1b1b1b", &[("5", 0.5, 0.7)]);
            f.sign(five, x, v + 0.17, y + 2.25, 0.62, 0.62);
        }
        let worn = f.worn();
        f.pave(worn, [-half - 1., half + 3.], [0.1, 6.], 0xa8705c, 2.4, 0.01);
    });
}
