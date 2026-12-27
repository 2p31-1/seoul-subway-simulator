//! Beomgol from LRT Uijeongbu (8974, BxtZRlTuhHQ 1236 s). The pale
//! grilles flank the throat. Heights measured from the bottom of the
//! platform cladding, estimated 1.3 m below rail. Side panel courses, 32992.
use super::{Batch, Frame, Lod, Vector3, glazing, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    for s in [-1., 1.] {
        let x = 6.52 * s;
        // Recess the glass behind the broad corner pier and projecting lintel.
        f.block(x, 1.28, -0.16, 4.84, 2.56, 0.32, 0xb2bec6);
        f.block(8.61 * s, 4.18, -0.215, 0.66, 3.24, 0.46, 0xccd3d8);
        f.block(6.19 * s, 4.04, -0.39, 4.18, 2.96, 0.18, 0x324b59);
        glazing(&f, [6.19 * s, 4.04, -0.286], [4.18, 2.96], [3, 1], [0x457186, 0xb8ccd3], lod);
        f.block(6.19 * s, 2.59, -0.097, 4.18, 0.13, 0.55, 0xb8c5c8);
        f.block(6.19 * s, 5.58, -0.13, 4.18, 0.13, 0.66, 0x768993);
        // Tall, divided screen beside the opening, set above the platform doors.
        f.block(4.38 * s, 5.91, -0.15, 1.34, 3.26, 0.48, 0x596269);
        for y in [4.34, 5.34, 6.34, 7.34] {
            f.block(4.38 * s, y, 0.13, 1.34, 0.082, 0.14, 0xadb5b5);
        }
        for u in [3.75, 4.38, 5.01] {
            f.block(u * s, 5.84, 0.16, 0.065, 3.08, 0.128, 0xbfc8cc);
        }
        let (a, c, ha, hc) = if s < 0. { (-8.94, -5.05, 5.98, 7.16) } else { (5.05, 8.94, 7.16, 5.98) };
        sheet(&f, [[a, 5.6, 0.], [c, 5.6, 0.], [c, hc, 0.], [a, ha, 0.]], 0xb7c1c6);
        if lod == Lod::Near {
            for i in 0..3 {
                for j in 1..7 {
                    f.face(4.38 * s, 4.34 + i as f64 + j as f64 / 7., 0.103, 1.29, 0.044, 0x889398);
                }
            }
            for y in [0.65, 1.3, 1.95] {
                f.face(x, y, 0.01, 4.84, 0.027, 0x808b94);
            }
            for e in [-1.21, 0., 1.21] {
                f.face(x + e, 1.27, 0.018, 0.027, 2.54, 0x89939b);
            }
        }
    }
    // Sloping metal strips return into a deep, darker soffit.
    let arch = |x: f64| 8.35 - 0.022 * x * x;
    for i in -6..6 {
        let x = i as f64 * 1.6;
        let u = x + 1.6;
        let (y, v) = (arch(x), arch(u));
        let color = if i % 2 == 0 { 0x7fb3ce } else { 0x85b9d1 };
        sheet(&f, [[x, y - 0.94, 0.65], [u, v - 0.94, 0.65], [u, v, 0.65], [x, y, 0.65]], color);
        sheet(&f, [[x, y, 0.65], [u, v, 0.65], [u, v, -0.55], [x, y, -0.55]], 0x9fafbb);
        sheet(&f, [[x, y - 0.94, -0.55], [u, v - 0.94, -0.55], [u, v - 0.94, 0.65], [x, y - 0.94, 0.65]], 0x526b7b);
    }
    f.block(0., 7.9, 0.73, 2.08, 1.04, 0.32, 0x719bb0);
    f.block(0., 7.37, 0.32, 2.05, 0.105, 1.08, 0x476479);
    for s in [-1., 1.] {
        f.block(9.6 * s, 5.86, 0.05, 0.07, 0.97, 1.23, 0x759bad);
    }
}
