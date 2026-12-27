//! U125. The open concourse end facing Songsan (43846, 43852, 43853).
//! The upper edge of the waist wall meets a railed gallery, with blue
//! glazing along the projecting eave. The stairs and lift are separate.
use super::{Batch, Frame, Lod, Mat, Vector3, glazing, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let steel = 0x929da2;
    let white = 0xc0c4ca;
    // The entrance in the left half sits behind the lip of the landing.
    // The stairs run in front of this face to the left return.
    f.block(0., 0.785, -0.19, 14.5, 1.57, 0.38, white);
    f.block(0., 0.12, -1.07, 14.5, 0.24, 1.76, 0x9da5a9);
    f.block(0., 1.475, -1.07, 14.5, 0.19, 1.76, 0x9fa1a5);
    f.block(0., 1.604, -0.13, 14.56, 0.068, 0.36, 0xadb4bc);
    f.block(0., 4.13, -1.86, 14.5, 0.55, 0.18, white);
    f.block(3.66, 2.78, -1.86, 7.18, 2.15, 0.18, 0x546777);
    glazing(&f, [3.66, 2.78, -1.75], [7.16, 2.1], [6, 2], [0x476374, 0x9fa9ad], lod);
    f.panel(Mat::GLASS, -3.59, 2.73, -1.82, 7.23, 2.26, 0x61808d);
    for x in [-7.18, -5.35, -3.55, -1.75, 0.] {
        f.block(x, 2.74, -1.81, 0.092, 2.32, 0.14, steel);
    }
    // High plane at the rear, thinner transparent apron along its front.
    for i in 0..7 {
        let x = -7.35 + i as f64 * 2.1;
        let panel = |u, v| f.at(u, 3.85 - 0.18 * (v + 1.88) / 2.38, v);
        b.quad(Mat::GLASS, panel(x, -1.88), panel(x, 0.5), panel(x + 2.1, 0.5), panel(x + 2.1, -1.88), 0x3591be, 1.2);
        let x = x + 0.02;
        sheet(&f, [[x, 3.85, -1.88], [x, 3.67, 0.5], [x, 3.57, 0.5], [x, 3.75, -1.88]], steel);
    }
    f.block(0., 3.63, 0.49, 14.78, 0.14, 0.115, 0x5790aa);
    for x in [-7.27, -3.64, 0., 3.64, 7.27] {
        f.block(x, 2.57, 0.071, 0.108, 2., 0.11, steel);
        f.block(x, 3.564, -0.7, 0.11, 0.098, 2.45, steel);
    }
    for y in [1.81, 2.14, 2.48] {
        f.block(0., y, 0.075, 14.54, 0.046, 0.046, 0xc2c8c9);
    }
    if lod == Lod::Near {
        for i in 1..12 {
            if i % 3 == 0 {
                continue;
            }
            f.block(-7.27 + i as f64 * 14.54 / 12., 2.07, 0.078, 0.039, 0.86, 0.039, 0xb1bbc1);
        }
        for y in [1.97, 2.31] {
            f.block(0., y, 0.075, 14.54, 0.026, 0.026, 0xb8bdbe);
        }
        for i in 1..12 {
            f.face(-7.25 + i as f64 * 14.5 / 12., 0.785, 0.019, 0.018, 1.57, 0x7f898e);
        }
        f.face(0., 0.82, 0.009, 14.5, 0.022, 0x838c91);
        for x in [-6.35, -2.1, 1.91, 6.14] {
            f.block(x, 0.35, -1.02, 0.18, 0.22, 1.42, 0x737b83);
        }
    }
}
