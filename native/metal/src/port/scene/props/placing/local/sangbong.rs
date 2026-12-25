//! Sangbong: red plastic chairs and cones that keep a parking space free at
//! the corners of the brick lanes. Chair 0.42 m wide, cone 0.7 m high, est.
use super::*;
use crate::scene::props::form::{GLOSSY, MATTE};

pub(super) const RULE: Rule = Rule { station: "상봉", host: Host::Pole, share: 0.35, beside: 1.6, half: [1., 0.3], draw };

pub(super) fn cone(f: &mut Form, near: bool) {
    let n = if near { 20 } else { 8 };
    f.block(MATTE, 0x2b2b2b, [0., 0.015, 0.], [0.36, 0.03, 0.36], 0.01);
    f.turned(GLOSSY, 0xd8442a, [0.; 3], &[(0.14, 0.03), (0.125, 0.06), (0.035, 0.69), (0.02, 0.7), (0., 0.7)], n);
    f.turned(GLOSSY, 0xf1efe8, [0.; 3], &[(0.0945, 0.28), (0.0725, 0.434)], n);
}
fn chair(f: &mut Form, near: bool) {
    let red = 0xb92a2c;
    f.block(GLOSSY, red, [0., 0.42, 0.], [0.42, 0.03, 0.4], 0.012);
    for (x, z) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
        f.rod(GLOSSY, red, [x * 0.2, 0., z * 0.19], [x * 0.17, 0.41, z * 0.16], 0.02, if near { 8 } else { 4 });
    }
    f.block(GLOSSY, red, [0., 0.74, -0.2], [0.4, 0.2, 0.025], 0.01);
    for x in [-0.17, 0.17] {
        f.block(GLOSSY, red, [x, 0.54, -0.19], [0.05, 0.22, 0.025], 0.008);
    }
}
fn draw(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let chairs = chance(seed, 11, 0.5);
    for x in [-0.7, 0.7] {
        if chairs {
            let turn = f64::from(seed % 7) * 0.09 * js::sign(x);
            mesh_of("red chair", lod, chair).put(b, f.at(x, 0., 0.), yaw + turn);
        } else {
            mesh_of("parking cone", lod, cone).put(b, f.at(x, 0., 0.), yaw);
        }
    }
}
