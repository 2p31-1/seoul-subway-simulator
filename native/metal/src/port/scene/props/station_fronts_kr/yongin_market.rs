//! Y120 (19079, earlier station name). Side opposite the pair of flights.
//! Replace the visible west part of the lower storey only. The vault and
//! bowed sun screen above this cut are already part of the station.
use super::{Batch, Frame, Lod, Mat, Vector3};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let wall = 0xaca69d;
    let edge = 0xa09a8f;
    f.block(-5., 4.06, -0.15, 14., 5.28, 0.3, wall);
    f.block(7., 5.53, -0.15, 10., 2.34, 0.3, 0xb2aca2);
    f.block(7., 1.49, -0.15, 10., 0.14, 0.3, 0x9c988f);
    // A narrow, opening sash across the bottom third of the taller lights.
    f.panel(Mat::GLASS, 7., 2.96, -0.076, 10., 2.8, 0x819b9e);
    let metal = 0x686866;
    for i in 0..=5 {
        f.block(2. + i as f64 * 2., 2.96, -0.056, 0.075, 2.8, 0.16, metal);
    }
    for y in [1.59, 2.17, 2.58, 4.33] {
        f.block(7., y, 0., 10., 0.066, 0.13, metal);
    }
    for i in 0..5 {
        for j in [0.5, 1., 1.5] {
            f.face(2. + 2. * i as f64 + j, 2.375, 0.018, 0.046, 0.4, metal);
        }
    }
    // Vertical divisions project in front of the continuous plant grille.
    f.block(0., 0.71, -0.105, 24., 1.42, 0.24, 0x534e49);
    for i in 0..=8 {
        let x = -11.94 + 2.985 * i as f64;
        f.block(x, 0.71, 0.082, 0.12, 1.42, 0.19, 0xb9b3a9);
        if lod == Lod::Near {
            let y = if x < 2. { 1.48 } else { 4.39 };
            f.face(x, (6.7 + y) * 0.5, 0.008, 0.02, 6.7 - y, edge);
        }
    }
    let n = if lod == Lod::Near { 18 } else { 7 };
    for i in 0..n {
        let y = (i as f64 + 0.5) * 1.42 / n as f64;
        f.block(0., y, 0.059, 23.98, 0.79 / n as f64, 0.116, 0xc3bdb0);
    }
    f.block(0., 0.03, 0.076, 24.08, 0.06, 0.15, 0x948d7e);
    f.block(0., 1.432, 0.076, 24.08, 0.064, 0.15, 0xc7c2b6);
    for (x, y, w, h) in [(-10.1, 3.44, 1.43, 0.42), (-6.04, 4.03, 0.36, 0.24), (-5.31, 4.03, 0.36, 0.24), (-2.39, 4.12, 0.36, 0.24)]
    {
        f.face(x, y, 0.023, w, h, 0x343131);
        if lod == Lod::Near {
            for k in -2..=2 {
                f.face(x, y + h * 0.19 * k as f64, 0.039, w, h * 0.05, 0x787472);
            }
        }
    }
    // Downpipe jogs under the bottom grille. No part of the staircase.
    for x in [-11.72, -0.93] {
        f.block(x, 3.38, 0.236, 0.113, 6.64, 0.118, 0xd8d3c8);
        f.block(x, 0.065, -0.21, 0.113, 0.112, 0.98, 0x908982);
        if lod == Lod::Near {
            for y in [0.8, 2.86, 5.77] {
                f.block(x, y, 0.145, 0.182, 0.069, 0.339, 0x817d76);
            }
        }
    }
    if lod == Lod::Near {
        for y in [2.83, 4.41, 5.81] {
            let right = if y < 4.36 { 2. } else { 12. };
            f.face((right - 12.) / 2., y, 0.012, right + 12., 0.023, 0x858079);
        }
    }
}
