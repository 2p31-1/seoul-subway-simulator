//! Jiseok, ramp side (19053, 25460). Replace the lower wall and bridge
//! roof, keeping the walkway, its supports and the glazed end tower.
use super::{Batch, Frame, Lod, Mat, Vector3, ribbon, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let stone = 0x948a81;
    let trim = 0xb5aea3;
    // Entrance at +6 and recessed stair glass to its right. Leave the
    // opening clear from inside, down to the sill.
    f.block(-7.975, 3.35, -0.12, 24.85, 6.7, 0.24, stone);
    f.block(6., 0.35, -0.12, 3.1, 0.7, 0.24, 0x887e74);
    f.block(6., 5., -0.12, 3.1, 3.4, 0.24, stone);
    f.panel(Mat::GLASS, 6., 2., -0.11, 3.1, 2.6, 0x537579);
    f.block(7.775, 3.35, -0.12, 0.45, 6.7, 0.24, stone);
    f.block(13., 0.8, -0.12, 10., 1.6, 0.24, 0x8e847a);
    f.block(13., 5.45, -0.12, 10., 2.5, 0.24, stone);
    f.block(19.2, 3.35, -0.12, 2.4, 6.7, 0.24, stone);
    f.panel(Mat::GLASS, 13., 2.9, -0.13, 10., 2.6, 0x517273);
    for x in [4.48, 5.19, 6., 6.81, 7.52] {
        f.block(x, 2., -0.07, 0.058, 2.6, 0.16, trim);
    }
    for i in 0..9 {
        f.block(8.03 + 1.2425 * f64::from(i), 2.9, -0.1, 0.056, 2.6, 0.11, 0x474e50);
    }
    for y in [2.26, 2.8, 3.51] {
        f.block(13., y, -0.028, 10.1, 0.063, 0.24, 0x47494b);
        if near {
            f.face(13., y + 0.019, 0.098, 10.1, 0.016, trim);
        }
    }
    for x in [-18., -14.] {
        f.face(x, 3.3, 0.012, 0.62, 0.34, 0x3a4042);
    }

    // Rolled edges return under the shallow bridge roof. The fascia is
    // longer on this side because the ramp comes in from across the water.
    f.block(6., 3.61, 2.925, 3.68, 0.135, 5.85, 0x817c76);
    for s in [-1., 1.] {
        let edge = 6. + s * 1.84;
        sheet(&f, [[6., 3.91, 0.], [6., 3.91, 5.85], [edge, 3.68, 5.85], [edge, 3.68, 0.]], 0xa39f96);
        f.block(edge, 3.575, 2.939, 0.19, 0.24, 5.896, trim);
        f.block(6. + s * 1.55, 2.125, 0.09, 0.095, 2.83, 0.18, 0x77746c);
    }
    for s in [-1., 1.] {
        ribbon(&f, [6., 3.858], [6. + s * 1.84, 3.628], 5.8, 0.1, 0.1, trim);
    }
    // Stainless return at the corner alongside the end stair glazing.
    f.block(19.68, 3.335, 0.105, 0.124, 6.67, 0.124, trim);
    ribbon(&f, [19.68, 6.67], [19.94, 6.97], 0.105, 0.125, 0.124, trim);
    f.block(20.17, 6.97, 0.105, 0.46, 0.125, 0.124, trim);
    for y in [0.36, 1.85, 3.29, 4.85, 6.18] {
        f.block(19.68, y, 0.09, 0.18, 0.05, 0.194, 0x696460);
    }
    if near {
        for y in [0.55, 1.48, 2.58, 3.7, 4.8, 5.92] {
            f.face(-7.975, y, 0.006, 24.85, 0.016, 0x796f67);
            f.face(19.2, y, 0.006, 2.4, 0.016, 0x796f67);
        }
        for i in 1..13 {
            f.face(-20.4 + 1.91 * f64::from(i), 3.35, 0.009, 0.015, 6.7, 0x756b61);
        }
        for i in 1..6 {
            let z = f64::from(i) * 0.97;
            for s in [-1., 1.] {
                ribbon(&f, [6., 3.921], [6. + s * 1.84, 3.691], z, 0.04, 0.044, 0x847e72);
            }
        }
        for x in [5.38, 6.62] {
            f.block(x, 1.8, -0.044, 0.036, 0.72, 0.155, trim);
        }
    }
}
