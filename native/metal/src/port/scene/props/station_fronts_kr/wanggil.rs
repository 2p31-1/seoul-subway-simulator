//! I202, apartment side opposite the embankment (27316). The common curtain
//! already has the glazed centre. Replace only the opaque wing to its right,
//! from the lower seam up to the soffit. Photo proportions, scaled to 4.26 m.
use super::{Batch, Frame, Lod, Vector3, glazing, ribbon, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let pale = 0xd2d4d6;
    let fold = 0xadb1b8;
    // Lower edge steps in under the end of the shed. The folded return
    // meets the original 20 cm rake between the floor and the top seam.
    let edge = |x: f64, h: f64| [x, h, 0.20 * h / 4.26];
    sheet(&f, [edge(-7., 0.), edge(2.1, 0.), edge(4.9, 2.), edge(-7., 2.)], pale);
    sheet(&f, [edge(-7., 2.), edge(7., 2.), edge(7., 4.26), edge(-7., 4.26)], 0xd6d8d9);
    let a = edge(2.1, 0.);
    let c = edge(4.9, 2.);
    let d = edge(7., 2.);
    let inset = |[x, y, z]: [f64; 3]| [x, y, z - 0.35];
    sheet(&f, [a, c, inset(c), inset(a)], fold);
    sheet(&f, [c, d, inset(d), inset(c)], fold);
    sheet(&f, [inset(a), inset(edge(7., 0.)), inset(d), inset(c)], 0xb6b7be);
    ribbon(&f, [2.1, 0.03], [4.9, 2.03], 0.015, 0.085, 0.21, 0xc5c6cb);
    f.block(5.95, 2.06, 0.09, 2.1, 0.13, 0.14, 0xbfc1c6);
    f.block(0., 4.18, 0.18, 14., 0.16, 0.19, 0xe7e8e8);
    // Twin horizontal slots, then the much taller metal grille.
    for (x, w, tint) in [(-5.48, 1.02, 0x4d565b), (-2.45, 1.26, 0x739398)] {
        glazing(&f, [x, 1.61, 0.105], [w, 0.48], [2, 1], [tint, 0xacb4b8], lod);
    }
    f.block(0.12, 2.06, 0.105, 1.68, 2.18, 0.17, 0xe0e1e2);
    f.face(0.12, 2.06, 0.201, 1.49, 2.03, 0xa4a3a0);
    let blades = if lod == Lod::Near { 17 } else { 7 };
    for i in 0..blades {
        f.face(0.12, 1.05 + (i as f64 + 0.5) * 2. / blades as f64, 0.224, 1.46, 1.36 / blades as f64, 0xc3c1bd);
    }
    if lod == Lod::Near {
        for i in 0..5 {
            let h = 0.64 + i as f64 * 0.73;
            let end = 2.1 + 1.4 * h.min(2.);
            let right = if h > 2. { 7. } else { end };
            f.face((right - 7.) * 0.5, h, edge(0., h)[2] + 0.011, right + 7., 0.023, 0xa1a5aa);
        }
        for i in 0..10 {
            let x = -6.24 + i as f64 * 1.36;
            let h = ((x - 2.1) / 1.4).clamp(0., 2.);
            let seam = |x, y| [x, y, edge(x, y)[2] + 0.009];
            sheet(&f, [seam(x, h), seam(x + 0.018, h), seam(x + 0.018, 4.09), seam(x, 4.09)], 0xadb0b4);
        }
        for x in [-5.6, -3.92] {
            f.face(x, 3.31, 0.181, 0.61, 0.15, 0x777b83);
            f.face(x, 3.31, 0.194, 0.60, 0.031, 0xc4c7cc);
        }
    }
}
