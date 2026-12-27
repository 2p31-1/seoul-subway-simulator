//! Y123. Corner where the long beige wall turns around the end of the
//! building (25074, 47026, 47027). Retain the platform screen, entrance
//! bridge and stairwell. All dimensions below the rounded roof are estimates.
use super::{Batch, Frame, Lod, Vector3, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let clad = 0xb1a597;
    let angle = 0x857969;
    // The short left return is flush at its head and recessed at the grille.
    f.block(0., 4.04, -0.11, 13.8, 5.32, 0.22, clad);
    f.block(-6.79, 4.04, -1.81, 0.22, 5.32, 3.18, 0xa79d92);
    f.block(0., 0.69, -0.16, 13.8, 1.38, 0.19, 0x574f47);
    f.block(-6.76, 0.69, -1.82, 0.17, 1.38, 3.13, 0x635a50);
    for i in 0..=5 {
        let x = -6.84 + 2.73 * i as f64;
        f.block(x, 0.69, 0.026, 0.119, 1.38, 0.185, 0xc4bcad);
        if lod == Lod::Near {
            f.face(x, 4.06, 0.009, 0.021, 5.24, 0x897f71);
        }
    }
    let n = if lod == Lod::Near { 16 } else { 6 };
    for i in 0..n {
        let y = (i as f64 + 0.45) * 1.35 / n as f64;
        f.block(0., y, 0.002, 13.79, 0.79 / n as f64, 0.132, 0xc2b8ac);
        f.block(-6.904, y, -1.723, 0.132, 0.79 / n as f64, 3.31, 0xb2a89d);
    }
    // Rainwater from the upper screen bends under the soffit, before the
    // first exposed transverse rib. The ribs are visible from street level.
    f.block(-3.32, 3.39, 0.121, 0.12, 6.62, 0.127, 0xdfd8ce);
    f.block(-3.32, 0.069, -1.55, 0.12, 0.13, 3.38, 0x9a9081);
    for i in 0..4 {
        let x = -6.45 + 3.94 * i as f64;
        f.block(x, 0.31, -1.72, 0.24, 0.36, 3., 0x615a55);
    }
    sheet(&f, [[-6.69, 0.49, -0.25], [6.9, 0.49, -0.25], [6.9, 0.49, -3.3], [-6.69, 0.49, -3.3]], 0x4c4844);
    f.block(0., 1.415, 0.014, 13.8, 0.068, 0.118, 0xc9bdad);
    f.block(-6.94, 1.415, -1.697, 0.09, 0.068, 3.395, 0xb8ac9d);
    for (x, y, w, h) in [(-2.64, 5.43, 0.74, 0.37), (-0.44, 5.41, 0.32, 0.3), (0.11, 5.41, 0.32, 0.3), (3.34, 4.56, 0.52, 0.21)] {
        f.face(x, y, 0.021, w + 0.09, h + 0.09, 0xd9d2ca);
        f.face(x, y, 0.039, w, h, 0x484139);
        if lod == Lod::Near {
            for k in -2..=2 {
                f.face(x, y + k as f64 * h / 5., 0.052, w, h * 0.07, angle);
            }
        }
    }
    if lod == Lod::Near {
        for y in [2.21, 3.1, 3.99, 4.88, 5.77] {
            f.face(0., y, 0.014, 13.8, 0.019, angle);
            f.block(-6.91, y, -1.7, 0.021, 0.019, 3.38, angle);
        }
        for y in [1.72, 4.25, 6.41] {
            f.block(-3.32, y, 0.08, 0.18, 0.065, 0.26, angle);
        }
    }
}
