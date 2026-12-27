//! Way in 5 of Hoeryong (111), photograph 24369: a narrow front of blue steel
//! and glass three storeys high with the name in letters on top, a canopy with
//! the board, a lift on the left and the stair on the right. It is the arm of
//! OSM 944677391 in the east, 6 m wide. The photograph is taken at night, so the
//! colours are a guess; so is what stands behind the front.
use super::street_face::{StreetFace, chord, cut_letters, entrance_board};
use crate::course::Frame;
use crate::js;
use crate::material::{Mat, mat};
use crate::scene::geometry::*;

const PANEL: Mat = mat("front-panel");
const STEEL_BLUE: u32 = 0x3f6f9c;
const PANE: u32 = 0x4f7f9f;
const PALE: u32 = 0xc4cbcd;

fn axis(t: f64) -> Frame {
    chord([6133., -17406.1], [6134., -17412.1], t)
}
pub fn hoeryong_stair(b: &Batch) {
    b.on_axis(axis, || {
        let Some(f) = StreetFace::on_map(b) else { return };
        let (half, top, deep) = (3.05, 10.2, -8.);
        let floors = [3.5, 6.7, 9.6];
        for x in [-half, 0., half] {
            f.box_(PANEL, x, 0., top / 2. - 0.3, 0.26, top + 0.6, 0.26, STEEL_BLUE);
        }
        for y in floors {
            f.slab(PANEL, [-half, half], [-0.16, 0.16], [y - 0.16, y + 0.16], STEEL_BLUE);
        }
        f.glazing([-half, half], -0.05, [floors[0], floors[2]], [1.02, 1.6], PANE, 0x6d94b4);
        for x in [-half, half] {
            f.slab(f.glass(), [x - 0.03, x + 0.03], [deep, 0.], [floors[0] - 0.6, floors[2]], PANE);
            f.slab(PANEL, [x - 0.08, x + 0.08], [deep, 0.], [-0.8, 0.9], PALE);
            f.slab(f.glass(), [x - 0.03, x + 0.03], [deep, 0.], [0.9, floors[0] - 0.6], PANE);
            for v in js::through(deep, -0.1, 2.) {
                f.box_(Mat::PAINT, x, v, top / 2., 0.12, top, 0.12, STEEL_BLUE);
            }
        }
        f.slab(PANEL, [-half, half], [deep - 0.1, deep], [-0.8, top], PALE);
        f.slab(PANEL, [-half - 0.2, half + 0.2], [deep - 0.2, 0.35], [top - 0.35, top - 0.1], PALE);
        f.slab(PANEL, [-half, half], [deep, 0.], [floors[1] - 0.1, floors[1]], 0x9aa1a3);
        // Lift behind steel doors, its shaft of glass.
        let (p, q) = (-half + 0.2, -0.5);
        f.slab(PANEL, [p, q], [-2.6, -0.5], [0., floors[2] - 0.2], 0x8fa6b2);
        f.slab(Mat::STEEL, [p + 0.45, q - 0.45], [-0.5, -0.46], [0., 2.15], 0xb4babc);
        f.slab(Mat::BASE, [(p + q) / 2. - 0.01, (p + q) / 2. + 0.01], [-0.46, -0.45], [0., 2.15], 0x5f6668);
        // Stair on the right with its rails.
        let (a, z, n) = (-0.4, half - 0.15, 22.);
        for i in js::range(0., n) {
            let v = -0.5 - i * 0.31;
            f.slab(Mat::BASE, [a, z], [v - 0.31, v], [i * 0.16 - 0.3, (i + 1.) * 0.16], 0xb2aea6);
        }
        for x in [a + 0.12, (a + z) / 2., z - 0.12] {
            f.rod([x, -0.5, 0.95], [x, -0.5 - n * 0.31, 0.95 + n * 0.16], 0.03, 0xc6cac9);
        }
        // Canopy and board.
        f.quad(f.glass(), [[-half - 0.3, 0.1, 3.5], [half + 0.3, 0.1, 3.5], [half + 0.3, 2.3, 3.25], [-half - 0.3, 2.3, 3.25]], 0x7fa3ad, 2.4);
        for x in [-half, 0., half] {
            f.rod([x, 0.1, 3.42], [x, 2.3, 3.18], 0.05, STEEL_BLUE);
        }
        f.rod([-half - 0.3, 2.3, 3.2], [half + 0.3, 2.3, 3.2], 0.05, STEEL_BLUE);
        let sign = entrance_board(b, "hoeryong-way-in-5", &[("111", "#2a62b8")], ["회룡", "Hoeryong", "回龍"], "5");
        f.box_(Mat::PAINT, 0., 0.3, 2.85, 5.2, 0.62, 0.12, 0x1d4f9e);
        f.sign(sign, 0., 0.37, 2.85, 5., 0.573);
        let name = cut_letters(b, "hoeryong-letters", [768., 320.], &[("회룡역", 0.38, 0.6, 0.2, 0xf2f5f6), ("Hoeryong Station 回龍驛", 0.86, 0.17, 0., 0xf2f5f6)]);
        f.letters(name, 0., 0.2, top + 0.9, 4.4, 1.833, 0.12);
        for x in [-1.8, 0., 1.8] {
            f.rod([x, 0., top - 0.1], [x, 0., top + 1.5], 0.035, STEEL_BLUE);
        }
        let worn = f.worn();
        f.pave(worn, [-half - 0.4, half + 0.4], [0.1, 4.6], 0xa9a49a, 2.4, 0.01);
    });
}
