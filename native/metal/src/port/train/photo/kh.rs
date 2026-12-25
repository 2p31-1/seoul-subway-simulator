//! src/train/photo/Kh.ts
#![allow(non_snake_case)]
use crate::js;
use crate::train::util::*;
// Gyeonggang sets 12 and 09. The silver body has full-height blue door
// panels, pressed horizontal beads and a solid blue panel below the mask.
// https://commons.wikimedia.org/wiki/File:Korail_emu371012_outside_(cropped).jpg
// https://commons.wikimedia.org/wiki/File:Korail_Class_371000_train_371x09.jpg
use crate::train::doorway::{strip_on_leaf, strip_on_side};
use crate::train::fleet::TrainSpec;
use crate::train::geometry::*;
use crate::train::photo::kf::rotem_face;
use crate::train::printing::PLACARD;
use crate::train::shell::CarSpace;

pub fn face(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, rear: bool) {
    rotem_face(m, f, g, rear, true);
}

const BLUE: f64 = rgb(0x224ca0);

pub fn stripe(m: &CoachMesh, f: &TrainSpec, x: f64, z0: f64, z1: f64, _cab: bool) {
    let d = js::sign(x);
    let b = f.floor;
    let S = side_at(x + d * 0.003);
    if js::abs(x) < f.width / 2. - 0.015 {
        strip_on_leaf(m, f, x, z0, z1, [BLUE, BLUE]);
        return;
    }
    if let Some(door) = f.doors.iter().copied().find(|z| js::abs(z - f.door_width / 2. - z1) < 0.001) {
        strip_on_side(m, f, x, door, [BLUE, BLUE], f.height - 0.251);
    }
    if js::abs(z0 + f.length / 2. - 0.48) < 0.001 {
        return;
    }
    let length = z1 - z0;
    let z = (z0 + z1) / 2.;
    if length < 0.18 {
        return;
    }
    for y in [-0.146, -0.079, 0.066, 0.145, 0.266, 0.366, 1.816, 2.154, 2.224] {
        let t = b + y;
        m.sheet(TRIM, rgb(0x8c9195), &S, z0, t, z1, t + 0.011, None);
        m.sheet(CHROME, rgb(0xe3e6e9), &S, z0, t + 0.011, z1, t + 0.026, None);
        if m.detailed {
            m.box_(ALLOY, rgb(0xbfc3c6), [x + d * 0.003, t + 0.017, z], [0.008, 0.008, length]);
        }
    }
    if length > 2.8 && js::abs(z) > 3. {
        m.sticker(DARK_GLYPH, PLACARD.operator, &side_at(x + d * 0.006), z, b + 0.594, -d * 1.253, 0.289);
    }
}
