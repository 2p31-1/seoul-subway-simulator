//! Myongji University (19058). From across the stream the stair tower
//! sits on the right. Photo 47033 shows the other face with the access.
use super::{Batch, Frame, Lod, Mat, Vector3, ribbon};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let panel = 0xa39d93;
    let edge = 0xbbb5aa;
    let recess = 0x4b4b49;
    // The high windows span the right half. A thin line of smaller
    // individually framed sashes divides the tall and short panes.
    f.block(-10.4, 4.21, -0.12, 20., 4.98, 0.24, panel);
    f.block(20., 4.21, -0.12, 0.8, 4.98, 0.24, panel);
    f.block(9.6, 1.885, -0.12, 20., 0.33, 0.24, panel);
    f.block(9.6, 5.425, -0.12, 20., 2.55, 0.24, panel);
    f.panel(Mat::GLASS, 9.6, 3.1, -0.117, 20., 2.1, 0x719198);
    for i in 0..15 {
        let x = -0.37 + 1.424 * f64::from(i);
        f.block(x, 3.1, -0.084, 0.055, 2.1, 0.126, 0x666965);
    }
    for y in [2.651, 3.026] {
        f.block(9.6, y, -0.02, 20.07, 0.064, 0.189, 0x383d3d);
    }
    for i in 0..28 {
        let x = -0.028 + 0.712 * f64::from(i);
        f.face(x + 0.334, 2.837, -0.009, 0.067, 0.35, recess);
        if near {
            f.face(x, 2.89, 0.011, 0.569, 0.054, 0xa0b1b3);
            f.face(x - 0.031, 2.839, 0.014, 0.056, 0.34, 0x3f4543);
        }
    }

    // Service grilles return below the hall at the ends. The short
    // outer bay beside the lift is much narrower than the central bays.
    f.block(0., 0.86, -0.171, 40.8, 1.72, 0.14, 0x4e4944);
    for x in [-20.32, -16.17, -11.51, -6.85, -2.19, 2.47, 7.13, 11.79, 16.45, 18.96, 20.32] {
        f.block(x, 0.86, 0.018, 0.158, 1.706, 0.24, edge);
    }
    for i in 0..14 {
        let y = 0.071 + f64::from(i) * 0.121;
        f.block(0., y, -0.018, 40.77, 0.075, 0.18, 0x91887f);
        if near {
            f.face(0., y + 0.017, 0.076, 40.77, 0.023, edge);
        }
    }
    for x in [-19.56, -4.94, 18.19] {
        for y in [0.23, 6.23] {
            f.block(x, y, 0.116, 0.164, 0.047, 0.246, edge);
        }
        f.block(x, 3.228, 0.155, 0.109, 6.456, 0.117, 0x837f77);
        ribbon(&f, [x, 6.456], [x + 0.453, 6.7], 0.156, 0.109, 0.117, 0x837f77);
    }
    f.face(-14.51, 4.916, 0.024, 0.672, 0.664, recess);
    if near {
        for y in [2.201, 3.301, 4.411, 5.521] {
            f.face(-10.4, y, 0.005, 20., 0.016, 0x82796f);
        }
        for i in 1..10 {
            f.face(-20.4 + 2. * f64::from(i), 4.21, 0.009, 0.015, 4.98, 0x82796f);
        }
        for x in [-19.56, -4.94, 18.19] {
            for y in [1.91, 4.29] {
                f.block(x, y, 0.116, 0.164, 0.047, 0.246, edge);
            }
        }
        for i in 0..8 {
            f.face(-14.51, 4.642 + 0.077 * f64::from(i), 0.029, 0.62, 0.025, 0x766f69);
        }
    }
}
