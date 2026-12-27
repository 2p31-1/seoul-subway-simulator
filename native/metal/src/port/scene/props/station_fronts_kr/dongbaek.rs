//! Dongbaek plaza (25479, 46481, 34698). The lift is in front of the
//! *middle* of a two-way landing. Retain both flights and the lift shaft.
use super::{Batch, Frame, Lod, Mat, Vector3};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let gold = 0xa39278;
    let sill = 0xbfbdb5;
    let jamb = 0x797672;
    f.block(-7.975, 3.35, -0.12, 24.85, 6.7, 0.24, gold);
    f.block(6., 0.35, -0.12, 3.1, 0.7, 0.24, sill);
    f.block(6., 5., -0.12, 3.1, 3.4, 0.24, gold);
    f.panel(Mat::GLASS, 6., 2., -0.084, 3.1, 2.6, 0x4e7174);
    for x in [4.49, 6., 7.51] {
        f.block(x, 2., -0.063, 0.072, 2.6, 0.16, jamb);
    }
    // Large six-light-high window behind the right-hand flight.
    f.block(7.775, 3.35, -0.12, 0.45, 6.7, 0.24, gold);
    f.block(13., 0.4, -0.12, 10., 0.8, 0.24, gold);
    f.block(13., 5.85, -0.12, 10., 1.7, 0.24, gold);
    f.block(19.2, 3.35, -0.12, 2.4, 6.7, 0.24, gold);
    f.panel(Mat::GLASS, 13., 2.9, -0.11, 10., 4.2, 0x577478);
    for i in 0..8 {
        f.block(8.03 + 1.42 * f64::from(i), 2.9, -0.08, 0.061, 4.2, 0.14, jamb);
    }
    for y in [1.5, 2.2, 2.9, 3.6, 4.3] {
        f.block(13., y, -0.03, 10., 0.058, 0.19, 0x595b58);
    }
    f.block(0., 0.255, 0.055, 40.8, 0.51, 0.11, sill);
    f.block(0., 0.54, 0.07, 40.78, 0.065, 0.17, 0x746e63);

    // The landing canopy folds around the tower. Model the head only,
    // from the top of the retained lift frame up to the stepped cap.
    f.block(6., 3.593, 2.46, 4.04, 0.17, 4.92, 0x8b8275);
    f.block(6., 3.728, 2.46, 1.45, 0.11, 4.906, 0xb3b4aa);
    for s in [-1., 1.] {
        f.block(6. + s * 1.97, 3.61, 2.47, 0.184, 0.315, 4.96, sill);
        f.block(6. + s * 1.43, 3.609, 4.869, 1.04, 0.28, 0.178, sill);
        f.block(6. + s * 1.162, 2.08, 7.51, 0.191, 4.16, 0.085, 0x9d9789);
        f.block(6. + s * 1.166, 4.205, 6.236, 0.22, 1.089, 2.613, 0xb2a991);
    }
    f.block(6., 4.642, 6.25, 2.613, 0.177, 2.57, 0xb5ad9f);
    f.block(6., 4.39, 6.25, 2.13, 0.34, 2.41, 0x504d49);
    f.block(6., 4.175, 7.463, 2.114, 0.105, 0.18, 0xc5bdb1);
    for x in [-14.6, -13.93, -13.26, -12.59, -8.8] {
        f.face(x, 4.2, 0.012, 0.59, 0.37, 0x3b3a34);
    }
    for x in [-6.8, -0.4] {
        f.face(x, 3.1, 0.012, 0.46, 0.41, 0x48443d);
    }
    if near {
        for y in [1.52, 2.38, 3.47, 4.68, 5.72] {
            f.face(-7.975, y, 0.004, 24.85, 0.019, 0x8e7a60);
        }
        for i in 1..12 {
            f.face(-20.4 + f64::from(i) * 2.07, 3.65, 0.008, 0.017, 6.1, 0x8e7a60);
        }
        for y in [4.26, 4.34, 4.42, 4.5] {
            f.block(6., y, 7.47, 2.12, 0.029, 0.087, jamb);
        }
        for s in [-1., 1.] {
            let x = 6. + s * 1.162;
            f.block(x, 0.57, 7.506, 0.17, 0.32, 0.23, 0x4c4840);
            f.face(x, 0.6, 7.628, 0.122, 0.183, 0xd3c4a2);
            f.block(x, 0.768, 7.52, 0.248, 0.09, 0.299, 0x413f38);
        }
    }
}
