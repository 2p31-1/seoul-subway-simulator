//! Hoegi: stacked bottle crates and white water cans by the restaurants of
//! the pancake lane. Crate 0.42 × 0.3 × 0.3 m, can 0.4 m high, est. No brand
//! is printed on them.
use super::*;
use crate::scene::props::form::{GLOSSY, MATTE};

pub(super) const RULE: Rule = Rule { station: "회기", host: Host::Pole, share: 0.5, beside: 1.45, half: [0.95, 0.35], draw };

fn crates(f: &mut Form, tint: u32, near: bool) {
    for row in 0..4 {
        let y = 0.3 * f64::from(row);
        f.block(GLOSSY, tint, [0., y + 0.145, 0.], [0.42, 0.285, 0.3], 0.012);
        if near {
            // Hand holes at the ends and the open slot of the long sides.
            for z in [-0.1505, 0.1505] {
                f.block(MATTE, 0x26282a, [0., y + 0.19, z], [0.3, 0.05, 0.002], 0.);
            }
            for x in [-0.2105, 0.2105] {
                f.block(MATTE, 0x26282a, [x, y + 0.23, 0.], [0.002, 0.035, 0.1], 0.);
            }
        }
    }
}
fn cans(f: &mut Form, near: bool) {
    for (x, z) in [(0.08, -0.13), (0.42, -0.12), (0.76, -0.13), (0.25, 0.17), (0.6, 0.16)] {
        f.tapered(GLOSSY, 0xe7e8e4, [x, 0.17, z], [0.26, 0.34, 0.24], [0.24, 0.22], 0.04);
        f.turned(GLOSSY, 0x3b63a8, [x, 0.34, z], &[(0.035, 0.), (0.035, 0.035), (0., 0.036)], if near { 12 } else { 5 });
    }
}
fn draw(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let (name, tint) = if chance(seed, 11, 0.5) { ("yellow crates", 0xd9a51f) } else { ("blue crates", 0x2c5da3) };
    mesh_of(name, lod, |f, near| crates(f, tint, near)).put(b, f.at(-0.65, 0., 0.), yaw + sway(seed, 45, 0.12));
    mesh_of("water cans", lod, cans).put(b, p, yaw + sway(seed, 46, 0.05));
}
