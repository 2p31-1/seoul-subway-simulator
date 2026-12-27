//! Gimnyangjang (19059, 46713). Short left window above the banks of
//! louvres and a row of staggered grilles up towards the far end.
//! Retain the barrel screen and the lift at the Giheung end.
use super::{Batch, Frame, Lod, Mat, Vector3, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let wall = 0xb0aba2;
    let trim = 0xc4bdb0;
    let shade = 0x504e48;
    f.block(-20.15, 4.15, -0.12, 0.5, 5.1, 0.24, wall);
    f.block(-14.4, 1.75, -0.12, 11., 0.3, 0.24, wall);
    f.block(-14.4, 5.3, -0.12, 11., 2.8, 0.24, wall);
    f.block(5.75, 4.15, -0.12, 29.3, 5.1, 0.24, wall);
    f.panel(Mat::GLASS, -14.4, 2.9, -0.096, 11., 2., 0x70898d);
    for i in 0..8 {
        let x = -19.86 + 1.56 * f64::from(i);
        f.block(x, 2.9, -0.066, 0.074, 2., 0.125, 0x74736e);
    }
    f.block(-14.4, 2.61, -0.02, 11., 0.072, 0.123, trim);
    f.block(-14.4, 1.857, 0.092, 11.12, 0.09, 0.185, 0x979086);

    // This apron has a metal drip edge that folds underneath the grilles.
    f.block(0., 0.8, -0.189, 40.8, 1.6, 0.105, shade);
    f.block(0., 0.067, 0.041, 40.767, 0.134, 0.34, 0x999384);
    f.block(0., 1.553, 0.013, 40.762, 0.095, 0.296, trim);
    for i in 0..10 {
        f.block(-20.25 + f64::from(i) * 4.5, 0.793, 0.011, 0.253, 1.326, 0.302, 0xb0a99c);
    }
    for i in 0..13 {
        let y = 0.242 + f64::from(i) * 0.102;
        sheet(&f, [[-20.39, y - 0.064, 0.118], [20.39, y - 0.064, 0.118], [20.39, y, -0.143], [-20.39, y, -0.143]], 0xada392);
        if near {
            f.face(0., y - 0.06, 0.121, 40.78, 0.025, trim);
        }
    }
    for x in [-19.25, -1.95, 18.78] {
        f.block(x, 3.376, 0.191, 0.127, 6.637, 0.134, 0x888579);
        f.block(x, 1.708, 0.111, 0.227, 0.127, 0.322, trim);
        f.block(x, 6.59, 0.111, 0.197, 0.082, 0.314, trim);
    }
    // The final two pairs are in one row per pair, at two different levels.
    for [x, y] in [[-8., 4.5], [-3.6, 4.5], [2.2, 5.1], [3.4, 4.6], [5.6, 4.6], [7.2, 5.4], [7.8, 5.4], [10.8, 5.5], [12., 5.5]] {
        f.face(x, y, 0.021, 0.527, 0.426, 0x89867e);
        f.face(x, y, 0.032, 0.461, 0.358, 0x3b3c39);
        if near {
            for i in 0..5 {
                f.face(x, y - 0.122 + 0.061 * f64::from(i), 0.039, 0.435, 0.023, 0x7c7b74);
            }
        }
    }
    if near {
        for y in [2.22, 3.41, 4.18, 4.9, 5.87] {
            f.face(5.75, y, 0.008, 29.3, 0.017, 0x938d82);
        }
        for i in 1..13 {
            f.face(-8.9 + 2.25 * f64::from(i), 4.15, 0.012, 0.015, 5.1, 0x928d85);
        }
        for x in [-19.25, -1.95, 18.78] {
            for y in [0.26, 3.96] {
                f.block(x, y, 0.144, 0.197, 0.059, 0.333, trim);
            }
        }
    }
}
