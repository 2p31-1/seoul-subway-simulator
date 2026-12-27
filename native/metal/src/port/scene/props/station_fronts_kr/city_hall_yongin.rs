//! City Hall · Yongin University, side with V braces (25108).
//! The window is under the rolled end. The longer ribbon window seen
//! in 19057 belongs to the other wall. Keep the existing upper structure.
use super::{Batch, Frame, Lod, Mat, Vector3, ribbon};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let wall = 0xaca99e;
    let metal = 0xbbb8ae;
    let pipe = 0x79786f;
    f.block(-20.3, 4.05, -0.12, 0.2, 5.3, 0.24, wall);
    f.block(-15.2, 1.55, -0.12, 10., 0.3, 0.24, wall);
    f.block(-15.2, 5.4, -0.12, 10., 2.6, 0.24, wall);
    f.block(5.1, 4.05, -0.12, 30.6, 5.3, 0.24, wall);
    f.panel(Mat::GLASS, -15.2, 2.9, -0.12, 10., 2.4, 0x668487);
    for i in 0..9 {
        f.block(-20.15 + 1.2375 * f64::from(i), 2.9, -0.071, 0.073, 2.4, 0.15, metal);
    }
    f.block(-15.2, 2.5, -0.019, 10., 0.085, 0.185, metal);
    // Ventilation plinth with a recessed bank between projecting stiles.
    f.block(0., 0.7, -0.16, 40.8, 1.4, 0.16, 0x605f58);
    for i in 0..9 {
        f.block(-20.32 + 5.08 * f64::from(i), 0.7, 0.021, 0.154, 1.39, 0.21, wall);
    }
    for i in 0..11 {
        let y = 0.1 + 0.119 * f64::from(i);
        f.block(0., y, -0.015, 40.76, 0.074, 0.155, 0x908b7d);
        if near {
            f.face(0., y + 0.024, 0.065, 40.76, 0.016, metal);
        }
    }
    // Two jogs below the eave. The right one runs farther, clearing the
    // lettering. The straight stack ends at a collar under the fascia.
    f.block(-4., 3.36, 0.117, 0.108, 6.68, 0.107, pipe);
    f.block(18.99, 2.595, 0.103, 0.104, 5.19, 0.112, pipe);
    ribbon(&f, [18.99, 5.19], [13.97, 5.42], 0.103, 0.105, 0.112, pipe);
    f.block(13.97, 6.11, 0.104, 0.102, 1.38, 0.112, pipe);
    ribbon(&f, [-14.99, 4.995], [-10.67, 5.37], 0.112, 0.097, 0.113, pipe);
    f.block(-10.67, 6.04, 0.112, 0.099, 1.34, 0.113, pipe);
    f.block(-15.02, 5.005, 0.063, 0.18, 0.171, 0.199, pipe);
    for [x, y] in [
        [-7.36, 4.5],
        [-3.76, 4.3],
        [-1.48, 4.3],
        [2.56, 4.3],
        [4.24, 4.2],
        [6.8, 4.1],
        [8.4, 4.3],
        [9.1, 4.3],
        [12.4, 4.3],
        [13.05, 4.3],
        [16.6, 4.2],
    ] {
        f.face(x, y, 0.027, 0.42, 0.34, 0x4e504d);
        if near {
            for h in [-0.1, -0.03, 0.04, 0.11] {
                f.face(x, y + h, 0.034, 0.386, 0.027, 0x888880);
            }
        }
    }
    for [x, y] in [
        [-4., 0.19],
        [-4., 2.16],
        [-4., 4.22],
        [-4., 6.32],
        [18.99, 0.23],
        [18.99, 2.24],
        [18.99, 4.73],
        [13.97, 6.04],
        [-10.67, 6.14],
        [-12.8, 5.185],
        [16.5, 5.304],
    ] {
        f.block(x, y, 0.09, 0.17, 0.056, 0.2, metal);
    }
    if near {
        for y in [1.68, 2.74, 3.8, 4.86, 5.92] {
            f.face(5.1, y, 0.004, 30.6, 0.015, 0x88857b);
        }
        for i in 1..15 {
            f.face(-10.2 + f64::from(i) * 2.04, 4.05, 0.008, 0.014, 5.3, 0x958e83);
        }
    }
}
