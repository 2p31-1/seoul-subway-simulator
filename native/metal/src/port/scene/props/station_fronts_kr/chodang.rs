//! Chodang plaza (25461, 46904). The arched entrance meets the broad
//! steps. Keep the steps, replace their flat glass and single skin hood.
use super::{Batch, Frame, Lod, Mat, Vector3, ribbon, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let tan = 0xa7967c;
    let trim = 0xc5baaa;
    let dark = 0x4c5050;
    // A continuous recess links the door head to the low stair window.
    f.block(-8.8, 3.35, -0.12, 23.2, 6.7, 0.24, tan);
    f.block(6., 0.35, -0.12, 6.4, 0.7, 0.24, 0xabaaa0);
    f.block(6., 5.1, -0.12, 6.4, 3.2, 0.24, tan);
    f.block(9.35, 3.35, -0.12, 0.3, 6.7, 0.24, tan);
    f.block(13.8, 0.95, -0.12, 8.6, 1.9, 0.24, tan);
    f.block(13.8, 5.3, -0.12, 8.6, 2.8, 0.24, tan);
    f.block(19.25, 3.35, -0.12, 2.3, 6.7, 0.24, tan);
    f.panel(Mat::GLASS, 6., 2.1, -0.122, 6.4, 2.8, 0x496269);
    f.panel(Mat::GLASS, 13.8, 2.9, -0.12, 8.6, 2., 0x617d80);
    for i in 0..8 {
        f.block(9.83 + f64::from(i) * 1.16, 2.9, -0.074, 0.06, 2., 0.13, dark);
    }
    f.block(13.8, 2.75, 0., 8.76, 0.077, 0.17, 0x70736b);
    f.block(13.8, 1.86, 0.049, 8.81, 0.091, 0.24, trim);
    for x in [2.84, 4.4, 6., 7.6, 9.16] {
        f.block(x, 2.1, -0.069, 0.095, 2.8, 0.2, 0xa39e92);
    }
    f.block(6., 3.05, -0.01, 6.4, 0.088, 0.147, trim);

    // A curved brow with a dark return, transverse ribs and end channels.
    // The outermost posts bear on the landing, 0.70 m above the wall foot.
    for i in 0..10 {
        let u = f64::from(i) * 0.2 - 1.;
        let v = u + 0.2;
        let x = 6. + u * 3.93;
        let y = 4.446 - 0.697 * u * u;
        let r = 6. + v * 3.93;
        let h = 4.446 - 0.697 * v * v;
        sheet(&f, [[x, y, 0.], [x, y, 2.92], [r, h, 2.92], [r, h, 0.]], 0xa39f92);
        ribbon(&f, [x, y - 0.109], [r, h - 0.109], 2.875, 0.226, 0.119, trim);
        if near {
            ribbon(&f, [x, y - 0.081], [r, h - 0.081], 1.512, 0.17, 0.073, 0x746c60);
            f.block(x, y - 0.061, 1.434, 0.049, 0.131, 2.87, 0x716d63);
        }
    }
    for s in [-1., 1.] {
        let x = 6. + s * 3.61;
        f.block(x, 2.236, 2.505, 0.139, 3.072, 0.139, trim);
        f.block(x, 3.699, 1.413, 0.157, 0.144, 2.832, 0x938d80);
        f.block(6. + s * 3.914, 3.651, 1.4, 0.129, 0.21, 2.8, trim);
        if near {
            f.block(x, 0.811, 2.505, 0.238, 0.21, 0.238, 0x7b766e);
            ribbon(&f, [x, 3.25], [x - s * 0.61, 3.938], 2.505, 0.067, 0.071, trim);
        }
    }
    for x in [-13.4, -8.8, -8.18, -4.68, -4.06, -3.44, -2.82] {
        let y = if x < -5. { 4. } else { 3. };
        f.face(x, y, 0.014, 0.56, 0.32, 0x4c4940);
    }
    if near {
        for i in 1..11 {
            f.face(-20.4 + 2.11 * f64::from(i), 3.35, 0.007, 0.014, 6.7, 0x93836c);
        }
        for y in [0.58, 1.64, 2.72, 3.79, 4.91, 5.96] {
            f.face(-8.8, y, 0.004, 23.2, 0.016, 0x93836c);
        }
        for x in [3.53, 5.2, 6.8, 8.4] {
            f.block(x, 1.81, -0.04, 0.032, 0.68, 0.178, 0xb7b7ad);
        }
    }
}
