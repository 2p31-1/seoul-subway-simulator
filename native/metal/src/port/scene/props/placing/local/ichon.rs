//! Ichon: orange posts that keep cars off, as at the gates of the apartments
//! (three in a row). Height 0.75 m, est.
use super::*;
use crate::scene::props::form::{GLOSSY, MATTE};

pub(super) const RULE: Rule = Rule { station: "이촌", host: Host::Pole, share: 0.3, beside: 1.7, half: [1.3, 0.2], draw };

pub(super) fn post(f: &mut Form, near: bool) {
    let n = if near { 14 } else { 6 };
    f.turned(MATTE, 0x2b2c2d, [0.; 3], &[(0.1, 0.), (0.1, 0.02), (0.05, 0.05)], n);
    f.turned(GLOSSY, 0xe8641f, [0.; 3], &[(0.04, 0.03), (0.038, 0.73), (0.02, 0.75), (0., 0.752)], n);
    for y in [0.42, 0.58] {
        f.turned(GLOSSY, 0xf0efe9, [0., y, 0.], &[(0.0405, 0.), (0.0405, 0.07)], n);
    }
}
fn draw(b: &Batch, p: Vector3, yaw: f64, _: u32, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    for x in [-1.1, 0., 1.1] {
        mesh_of("orange post", lod, post).put(b, f.at(x, 0., 0.), yaw);
    }
}
