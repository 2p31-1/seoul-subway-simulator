//! Cheongnyangni: cardboard boxes and plastic baskets of the market, some
//! under a blue sheet. Sizes are estimates. Nothing is printed on them.
use super::*;
use crate::scene::props::form::{GLOSSY, MATTE};

pub(super) const RULE: Rule = Rule { station: "청량리", host: Host::Pole, share: 0.45, beside: 1.45, half: [0.95, 0.45], draw };

fn boxes(f: &mut Form, _: bool) {
    for (x, y, z, w, h, d, tint) in [
        (-0.6, 0.16, 0., 0.52, 0.32, 0.4, 0xb08a5c),
        (-0.58, 0.47, 0.02, 0.5, 0.3, 0.38, 0xbd9a6b),
        (-0.62, 0.75, -0.01, 0.46, 0.26, 0.36, 0xa98253),
        (-0.04, 0.14, -0.02, 0.5, 0.28, 0.42, 0xd9d7cd),
        (-0.02, 0.41, 0., 0.5, 0.26, 0.42, 0xb7925f),
    ] {
        f.block(MATTE, tint, [x, y, z], [w, h, d], 0.006);
        // Tape along the lid.
        f.block(GLOSSY, 0xc9b48c, [x, y + h / 2. + 0.0005, z], [w * 0.98, 0.002, 0.05], 0.);
    }
}
fn baskets(f: &mut Form, near: bool) {
    for i in 0..if near { 4 } else { 1 } {
        let y = if near { 0.09 * f64::from(i) } else { 0. };
        let h = if near { 0.2 } else { 0.47 };
        f.tapered(GLOSSY, if i % 2 == 0 { 0xc23a34 } else { 0x2f6fb0 }, [0.55, y + h / 2., 0.], [0.42, h, 0.3], [0.48, 0.36], 0.02);
    }
}
fn sheet(f: &mut Form, _: bool) {
    f.tapered(GLOSSY, 0x2f67a8, [-0.33, 0.47, 0.], [1.2, 0.94, 0.64], [1.0, 0.44], 0.05);
}
fn draw(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) {
    if chance(seed, 11, 0.35) {
        mesh_of("market sheet", lod, sheet).put(b, p, yaw);
    } else {
        mesh_of("market boxes", lod, boxes).put(b, p, yaw + sway(seed, 45, 0.08));
    }
    // The baskets are not always out.
    if chance(seed, 46, 0.75) {
        mesh_of("market baskets", lod, baskets).put(b, p, yaw + sway(seed, 47, 0.08));
    }
}
