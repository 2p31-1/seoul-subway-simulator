//! Bopyeong road frontage (19060, 47011). The footbridge across the
//! river belongs to the opposite wall (46592). Keep the lift and flight.
use super::{Batch, Frame, Lod, Mat, Vector3, ribbon, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let wall = 0xb5aa9b;
    let edge = 0xc9bfae;
    let shadow = 0x6a645a;
    // Dressed opening at the head of the stairs. The roof rolls over
    // this bay only, butting against the lift at its right-hand end.
    f.block(-18.95, 3.35, -0.12, 2.9, 6.7, 0.24, wall);
    f.block(-12.8, 0.825, -0.12, 9.4, 1.65, 0.24, wall);
    f.block(-12.8, 5.525, -0.12, 9.4, 2.35, 0.24, wall);
    f.block(-7.825, 3.35, -0.12, 0.55, 6.7, 0.24, wall);
    f.block(-6., 0.35, -0.12, 3.1, 0.7, 0.24, shadow);
    f.block(-6., 5., -0.12, 3.1, 3.4, 0.24, wall);
    f.block(7.975, 3.35, -0.12, 24.85, 6.7, 0.24, wall);
    f.panel(Mat::GLASS, -6., 2., -0.134, 3.1, 2.6, 0x405960);
    f.panel(Mat::GLASS, -12.8, 3., -0.126, 9.4, 2.7, 0x62888f);
    for i in 0..7 {
        f.block(-17.48 + 1.56 * f64::from(i), 3., -0.077, 0.05, 2.7, 0.139, 0x646768);
    }
    for x in [-7.5, -6., -4.5] {
        f.block(x, 2., -0.075, 0.095, 2.6, 0.184, shadow);
    }
    for y in [2.02, 3.91] {
        f.block(-12.8, y, -0.043, 9.4, 0.077, 0.189, 0x505451);
    }
    // Ribbed underside and heavy rim over the landing.
    for i in 0..8 {
        let u = 0.25 * f64::from(i) - 1.;
        let v = u + 0.25;
        let x = -6. + 1.91 * u;
        let r = -6. + 1.91 * v;
        let y = 3.961 - 0.386 * u * u;
        let h = 3.961 - 0.386 * v * v;
        sheet(&f, [[x, y, 0.], [x, y, 4.8], [r, h, 4.8], [r, h, 0.]], 0x938673);
        ribbon(&f, [x, y - 0.098], [r, h - 0.098], 4.756, 0.214, 0.143, edge);
        if near {
            for z in [0.15, 1.63, 3.22] {
                ribbon(&f, [x, y - 0.051], [r, h - 0.051], z, 0.115, 0.053, shadow);
            }
        }
    }
    for x in [-7.854, -4.146] {
        f.block(x, 3.503, 2.38, 0.108, 0.179, 4.76, edge);
    }

    // Head grille and the small suspended glass rain shield above the
    // street door. Both stand on the retained 2.32 m lift shaft.
    for x in [-4.18, -1.86] {
        f.block(x, 2.198, 4.38, 0.168, 4.396, 0.139, 0x908673);
    }
    f.block(-3.02, 4.19, 4.365, 2.191, 0.201, 0.117, shadow);
    f.block(-4.17, 3.57, 4.465, 0.199, 0.15, 0.415, 0x827665);
    f.block(-3.02, 4.445, 3.2, 2.64, 0.143, 2.64, edge);
    f.block(-3.02, 0.355, 4.458, 2.45, 0.098, 0.21, edge);
    sheet(&f, [[-4.235, 0.39, 4.52], [-4.235, 0.26, 5.822], [-1.805, 0.26, 5.822], [-1.805, 0.39, 4.52]], 0x79999a);
    f.block(-3.02, 0.24, 5.818, 2.49, 0.065, 0.066, edge);
    for x in [-3.963, -2.077] {
        sheet(&f, [[x, 0.788, 4.365], [x, 0.833, 4.365], [x, 0.305, 5.806], [x, 0.256, 5.806]], edge);
    }
    for x in [0.8, 2.4, 8.] {
        f.face(x, 3.5, 0.011, 0.43, 0.374, edge);
        f.face(x, 3.5, 0.017, 0.339, 0.279, 0x615f58);
    }
    if near {
        for y in [4.14, 4.193, 4.246] {
            f.face(-3.02, y, 4.431, 2.08, 0.022, 0x878173);
        }
        for y in [0.55, 1.62, 2.72, 3.97, 5.03, 6.12] {
            f.face(7.975, y, 0.006, 24.85, 0.019, 0x90867b);
        }
        for i in 1..12 {
            f.face(-4.45 + 2.07 * f64::from(i), 3.35, 0.008, 0.015, 6.7, 0x938779);
        }
        for x in [-7.627, -4.373] {
            f.block(x, 2.142, 4.69, 0.065, 2.883, 0.076, edge);
        }
        for y in [0.965, 1.25, 1.56] {
            f.block(-6., y, 4.69, 3.246, 0.026, 0.028, edge);
        }
    }
}
