//! Wangsimni: stainless hoops with a yellow and a red band, as around the
//! glass bus shelter by the square. 0.9 × 0.85 m, est.
use super::*;
use crate::scene::props::form::{GLOSSY, METAL};

pub(super) const RULE: Rule = Rule { station: "왕십리", host: Host::Kerb(40.), share: 0.3, beside: 3.6, half: [1.15, 0.1], draw };

fn hoop(f: &mut Form, near: bool) {
    let n = if near { 14 } else { 6 };
    let steps = if near { 6 } else { 2 };
    let mut path = vec![[-0.45, 0., 0.]];
    for i in 0..=steps {
        let (s, c) = js::sin_cos(f64::from(i) / f64::from(steps) * js::PI / 2.);
        path.push([-0.45 + 0.1 * (1. - c), 0.75 + 0.1 * s, 0.]);
    }
    let back: Vec<[f64; 3]> = path.iter().rev().map(|&[x, y, z]| [-x, y, z]).collect();
    path.extend(back);
    f.tube(METAL, 0xb9bec0, &path, [0.03; 2], n);
    for x in [-0.45, 0.45] {
        f.turned(METAL, 0x9da2a4, [x, 0., 0.], &[(0.06, 0.), (0.06, 0.012), (0.032, 0.014)], n);
        for (y, tint) in [(0.5, 0xe9b41c), (0.6, 0xc6302b)] {
            f.turned(GLOSSY, tint, [x, y, 0.], &[(0.0308, 0.), (0.0308, 0.07)], n);
        }
    }
}
fn draw(b: &Batch, p: Vector3, yaw: f64, _: u32, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    for x in [-0.65, 0.65] {
        mesh_of("steel hoop", lod, hoop).put(b, f.at(x, 0., 0.), yaw);
    }
}
