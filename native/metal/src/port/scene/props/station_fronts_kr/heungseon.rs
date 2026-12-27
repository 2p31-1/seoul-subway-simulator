//! Heungseon, City Hall end (#25062). The opposite end has glass
//! (#8962). Origin on the track centreline about 1.3 m below rail.
use super::{Batch, Frame, Lod, Vector3, ribbon, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    // Closed returns with flared blue posts and slightly projecting shoulders.
    for s in [-1., 1.] {
        f.block(6.55 * s, 2.89, -0.18, 4.7, 5.78, 0.36, 0xb6bec2);
        let (a, c, ha, hc) = if s < 0. { (-8.9, -4.2, 6.1, 7.46) } else { (4.2, 8.9, 7.46, 6.1) };
        sheet(&f, [[a, 5.78, 0.], [c, 5.78, 0.], [c, hc, 0.], [a, ha, 0.]], 0xb6bec2);
        ribbon(&f, [4.75 * s, 0.04], [4.36 * s, 8.01], 0.12, 0.59, 0.61, 0x75bdd0);
        for i in 1..=4 {
            f.face(6.55 * s, i as f64 * 1.31, 0.012, 4.7, 0.031, 0x768286);
        }
        if lod == Lod::Near {
            for x in [5.83, 7.46] {
                f.face(x * s, 3., 0.022, 0.024, 6., 0x879095);
            }
            for i in 1..=6 {
                f.face((4.75 - i as f64 * 0.061) * s, i as f64 * 1.23, 0.434, 0.585, 0.024, 0x568e9d);
            }
        }
    }
    // Three independently folded bands. The middle is set back between
    // the fins. The broad outer skirts wrap around the two sides.
    for i in -8..8 {
        let a = i as f64 * 1.2;
        let c = a + 1.2;
        let (y, v) = (8.37 - 0.021 * a * a, 8.37 - 0.021 * c * c);
        let z = if (-4..4).contains(&i) { 0.34 } else { 0.59 };
        let tint = if i % 2 == 0 { 0x82c0d5 } else { 0x89c7d7 };
        sheet(&f, [[a, y - 0.98, z], [c, v - 0.98, z], [c, v, z], [a, y, z]], tint);
        sheet(&f, [[a, y, z], [c, v, z], [c, v, -0.45], [a, y, -0.45]], 0xa1b9c5);
        sheet(&f, [[a, y - 0.98, -0.45], [c, v - 0.98, -0.45], [c, v - 0.98, z], [a, y - 0.98, z]], 0x577f8b);
        if lod == Lod::Near {
            f.face(a + 0.02, y - 0.49, z + 0.009, 0.028, 0.95, 0x548892);
        }
    }
    for s in [-1., 1.] {
        f.block(s * 4.74, 7.42, 0.43, 0.18, 1.13, 0.39, 0x85bdd0);
        f.block(s * 9.6, 5.94, 0.06, 0.085, 1.01, 1.1, 0x79aec0);
        ribbon(&f, [0., 8.57], [1.33 * s, 8.34], -0.02 + s * 0.005, 0.51, 0.69, 0x619bb4);
    }
    f.block(0., 9.88, -0.08, 0.053, 2.2, 0.052, 0x656b6f);
    // The ladder on the left returns over the roof. Keep the track side free.
    for x in [-4.24, -3.73] {
        f.block(x, 4.44, 0.66, 0.048, 8.88, 0.055, 0x939b9c);
        f.block(x, 8.87, 0.242, 0.055, 0.055, 0.89, 0x939b9c);
        f.block(x, 8.43, -0.18, 0.055, 0.9, 0.057, 0x939b9c);
    }
    for y in [1.06, 4.48, 7.9] {
        f.block(-4.18, y, 0.523, 0.98, 0.06, 0.29, 0x737b7b);
    }
    if lod == Lod::Near {
        for i in 1..=23 {
            f.block(-3.985, i as f64 * 0.35, 0.665, 0.52, 0.038, 0.04, 0xc1c4c2);
        }
    }
}
