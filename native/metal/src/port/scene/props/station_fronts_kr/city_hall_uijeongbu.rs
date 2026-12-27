//! Uijeongbu City Hall, side with the exit at left (25063). Origin at
//! the bottom of the suspended ochre surround, not on the street.
//! Keep the high V, lettering and lift separate from this replacement.
use super::{Batch, Frame, Lod, Vector3, glazing};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let alloy = 0xd4d9d6;
    let ochre = 0xe8ae35;
    // Deep upper and end returns cast a narrow shadow on the inset field.
    f.block(0., 3.24, 0.015, 22., 0.52, 0.39, 0xefb741);
    f.block(0., 0.235, -0.016, 22., 0.47, 0.328, 0xd2952d);
    for x in [-10.68, 10.68] {
        f.block(x, 1.725, 0.06, 0.64, 2.51, 0.48, ochre);
    }
    f.block(0., 1.725, -0.10, 20.72, 2.51, 0.20, ochre);
    f.block(0., 2.92, 0.017, 20.72, 0.12, 0.034, 0x9f6d23);
    f.block(-10.30, 1.665, 0.017, 0.12, 2.39, 0.034, 0xc88e2e);
    // Five tall lights with a washed-out row of vents above. This window
    // group runs directly into the return rather than floating in the wall.
    f.block(-5.53, 1.42, 0.033, 9.42, 1.9, 0.066, 0x475963);
    glazing(&f, [-5.53, 1.24, 0.073], [9.28, 1.45], [5, 1], [0x1f5171, alloy], lod);
    for i in 0..5 {
        let x = -5.53 + (f64::from(i) - 2.) * 1.856;
        f.face(x, 2.161, 0.076, 1.81, 0.337, 0x879697);
        f.block(x, 2.336, 0.079, 1.85, 0.05, 0.04, alloy);
        if near {
            for j in 0..4 {
                f.face(x, 2.048 + f64::from(j) * 0.079, 0.087, 1.78, 0.03, 0xc8c9bd);
            }
        }
    }
    // Unequal small lights between the large panes and the V.
    for (x, w) in [(-0.10, 0.53), (1.80, 0.88), (3.27, 0.40)] {
        f.block(x, 2.14, 0.027, w, 0.40, 0.054, 0x595b54);
        f.face(x, 2.14, 0.061, w - 0.095, 0.30, 0xc7d6d7);
        if near {
            f.block(x, 1.957, 0.086, w + 0.03, 0.048, 0.066, 0xb88835);
        }
    }
    if near {
        for i in 1..15 {
            let x = (f64::from(i) - 7.5) * 1.40;
            f.face(x, 1.665, 0.011, 0.016, 2.39, 0xc68d2f);
            f.face(x, 3.24, 0.216, 0.017, 0.51, 0xce9939);
        }
        for y in [0.84, 1.27, 1.70, 2.13, 2.56] {
            f.face(0., y, 0.016, 20.68, 0.015, 0xc28d2e);
        }
        for x in [-10.68, 10.68] {
            for y in [0.92, 1.46, 2., 2.54] {
                f.face(x, y, 0.306, 0.63, 0.014, 0xc38f37);
            }
        }
    }
}
