//! Eoryong, exit 2 side (#25066, #23904, #31149). Origin on the lower
//! edge of the long cladding. The stair bridge meets the right return.
//! Dimensions use the upper glazing and the landing rail as references.
use super::{Batch, Frame, Lod, Vector3, glazing, ribbon, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    // Stepped equipment end with a small recessed grille and rail above it.
    f.block(-12.55, 3.69, -0.235, 5.5, 7.38, 0.47, 0xb4bec1);
    f.block(-12.14, 7.68, -0.28, 4.68, 0.6, 0.45, 0xbec9ca);
    f.block(-12.14, 7.97, -0.24, 4.78, 0.085, 0.58, 0x92a1a3);
    f.block(-12.55, 2.02, 0.046, 5.51, 0.16, 0.14, 0x869299);
    f.block(-11.03, 6.04, 0.033, 0.91, 1.04, 0.109, 0x77878a);
    f.block(-12.03, 8.29, -0.27, 4.48, 0.062, 0.065, 0x828f91);
    for x in [-14.21, -12.03, -9.85] {
        f.block(x, 8.14, -0.27, 0.047, 0.32, 0.052, 0x7f8c8e);
    }

    // Lower window at the landing has a separate waist rail. Deep ochre
    // reveals project on all four sides of the long, partly blank field.
    f.block(2.75, 4.03, -0.235, 25.1, 8.06, 0.47, 0xc6cdce);
    for (y, color) in [(1.54, 0xd59b32), (5.97, 0xe0ad48)] {
        f.block(2.7, y, 0.207, 24.06, 0.51, 0.44, color);
    }
    for x in [-9.175, 14.475] {
        f.block(x, 3.755, 0.207, 0.51, 3.92, 0.44, 0xd8a139);
    }
    glazing(&f, [6.68, 3.87, 0.019], [15.06, 2.6], [12, 1], [0x284d5f, 0xa8b7bf], lod);
    f.face(6.68, 3.15, 0.056, 15.06, 0.073, 0xb5bfc4);
    f.block(6.68, 2.53, 0.085, 15.06, 0.083, 0.204, 0xb9c5c8);
    f.block(6.68, 5.42, 0.066, 15.06, 0.47, 0.163, 0x4d5657);

    // A long glazed cage with a narrow light service bay near the stairs.
    f.block(2.75, 9.55, -0.29, 25.1, 2.98, 0.38, 0x284052);
    glazing(&f, [2.75, 9.55, -0.086], [25.1, 2.98], [20, 1], [0x31566e, 0xb2c5ca], lod);
    f.block(2.75, 8.12, -0.015, 25.1, 0.12, 0.21, 0xc8d5d3);
    f.face(2.75, 8.77, -0.051, 25.1, 0.077, 0xb3c6cd);
    f.block(11.47, 9.24, -0.062, 1.85, 2.2, 0.14, 0x819ba3);
    f.block(-9.8, 9.72, -0.042, 0.29, 3.4, 0.58, 0x6daabd);
    f.block(2.67, 11.47, 0.12, 26.27, 0.72, 1.3, 0x78adb8);
    // Deep splayed soffit beyond the thin edge and a continuous top flashing.
    sheet(&f, [[-10.46, 10.95, -0.51], [15.8, 10.95, -0.51], [15.8, 11.11, 0.77], [-10.46, 11.11, 0.77]], 0x536f7a);
    f.block(2.67, 11.83, 0.125, 26.35, 0.083, 1.34, 0xabbdc0);
    ribbon(&f, [-4.46, 6.24], [-7.8, 11.05], 0.316, 0.224, 0.19, 0x318ab1);
    ribbon(&f, [-4.46, 6.24], [-1.19, 11.05], 0.329, 0.224, 0.19, 0x439cbd);
    if lod == Lod::Near {
        for i in 1..=7 {
            f.face(-11.03, 5.55 + i as f64 * 0.121, 0.097, 0.82, 0.046, 0xabbabc);
            f.face(6.68, 5.18 + i as f64 * 0.061, 0.158, 15.06, 0.021, 0x8d999b);
        }
        for i in 1..=6 {
            f.face(-4.885, 1.81 + i as f64 * 0.55, 0.012, 8.07, 0.025, 0x8e9899);
        }
        for i in 0..14 {
            let x = -9.12 + i as f64 * 1.81;
            f.face(x, 7.14, 0.011, 0.024, 1.81, 0x858f90);
            f.face(x, 1.54, 0.44, 0.028, 0.51, 0xc08528);
            f.face(x, 5.97, 0.44, 0.028, 0.51, 0xbe8224);
            f.face(x, 11.47, 0.782, 0.032, 0.68, 0x548a97);
        }
        f.face(2.75, 7.14, 0.024, 25.1, 0.03, 0x8f9696);
    }
}
