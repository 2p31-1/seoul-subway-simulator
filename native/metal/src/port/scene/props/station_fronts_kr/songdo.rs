//! Songdo, square side of exit 1 (19396; wider view 25839, 2024-07-13).
//! Replace the street wall above the open ground floor. Keep the lift,
//! pilotis, name and entrance board. Datum is the underside of the fascia.
use super::{Batch, Frame, Lod, Vector3, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let near = lod == Lod::Near;
    let pearl = 0xdcdbe0;
    let joint = 0xb4b0b1;
    let pitch = 1.65;
    let x = |i: i32| f64::from(i) * pitch;
    // The pink edge belongs to the whole arcade, not just the door.
    f.block(0., 0.30, -0.104, 66., 0.60, 0.288, 0x9f7486);
    f.block(0., 2.13, -0.15, 66., 3.06, 0.30, pearl);
    f.block(0., 7.41, -0.15, 66., 4.90, 0.30, pearl);
    f.block(0., 9.81, 0.027, 66., 0.10, 0.054, 0xb9b8bc);
    // The long green strip breaks off near the middle. Short high lights
    // beyond it have no lower vent, leaving room for the two vertical slots.
    for (l, r) in [(-20, -19), (-18, -16), (-4, -3), (0, 17), (18, 20)] {
        f.block(0.5 * (x(l) + x(r)), 4.31, -0.15, x(r) - x(l), 1.30, 0.30, pearl);
    }
    for i in -19..18 {
        let u = x(i) + pitch * 0.5;
        let tall = (-16..-4).contains(&i);
        let short = (-3..0).contains(&i) || i == -19 || i == 17;
        if !(tall || short) {
            continue;
        }
        f.block(u, 4.31, -0.17, pitch, 1.30, 0.20, 0xb6b9b8);
        if tall {
            let glass = if i < -14 {
                0x24434e
            } else if i % 3 == 0 {
                0x42838b
            } else {
                0x34737b
            };
            f.face(u, 4.484, -0.057, 1.56, 0.87, glass);
            for side in [-1., 1.] {
                f.face(u + side * 0.39, 3.865, -0.058, 0.733, 0.246, 0x3b464b);
            }
            f.face(u, 4.021, -0.028, 1.64, 0.052, 0xd8dbd5);
        } else {
            f.block(u + 0.025, 3.945, -0.035, pitch - 0.05, 0.57, 0.07, pearl);
            f.face(u, 4.593, -0.056, 1.42, 0.526, 0x3b535b);
        }
        f.block(x(i) + 0.025, 4.31, -0.03, 0.05, 1.30, 0.08, 0xcccaca);
    }
    for u in [x(1), x(4)] {
        f.face(u, 4.05, 0.014, 0.54, 1.84, 0xb9b5b7);
        f.face(u, 4.016, 0.022, 0.43, 1.73, 0xd5d2d4);
        f.face(u, 4.814, 0.027, 0.42, 0.125, 0x8e898b);
    }
    // Asymmetric half-chevron cuts, one panel high.
    for (i, y, s, c) in [
        (-17, 6.01, 1., 0xc6b6c1),
        (-5, 8.11, 1., 0xbf9fab),
        (-3, 1.56, 1., 0xc193aa),
        (2, 3.66, -1., 0xb4a8b0),
        (14, 2.61, -1., 0xbf9cad),
        (17, 7.06, 1., 0xcbaebe),
    ] {
        let a = x(i) + pitch * 0.5;
        let l = if s < 0. { 0.51 } else { 0. };
        let r = if s > 0. { 0.51 } else { 0. };
        sheet(
            &f,
            [[a - 0.81, y, 0.013], [a + 0.81, y, 0.013], [a + 0.81 - r, y + 1.04, 0.013], [a - 0.81 + l, y + 1.04, 0.013]],
            c,
        );
    }
    if near {
        for i in -19..20 {
            let u = x(i);
            f.face(u, 2.13, 0.007, 0.016, 3.06, joint);
            f.face(u, 7.36, 0.007, 0.016, 4.80, joint);
            f.face(u, 0.30, 0.047, 0.017, 0.59, 0x835d71);
        }
        for y in [1.56, 2.61, 3.66, 4.96, 6.01, 7.06, 8.11, 9.16] {
            f.face(0., y, 0.009, 66., 0.017, joint);
        }
    }
}
