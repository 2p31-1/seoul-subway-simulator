//! 431. Protruding turquoise corner above the outside stair landing (1413,
//! 1412). Use the existing columns, footbridge and stairs. The pitch and
//! return depth are estimates from window courses.
use super::{Batch, Frame, Lod, Mat, Vector3, glazing, ribbon, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let white = 0xdddeda;
    let rim = 0x66878b;
    // A recessed service wing meets the high glass corner. Leave the
    // original wall openings under the white overhang visible.
    f.block(-5.15, 1.03, -0.145, 5.7, 2.06, 0.29, white);
    f.block(-5.15, 5.81, -0.255, 5.7, 3.98, 0.51, 0xd9dad8);
    f.block(-7.87, 2.94, -0.09, 0.26, 1.76, 0.18, white);
    f.block(-2.43, 2.94, -0.09, 0.26, 1.76, 0.18, white);
    f.panel(Mat::GLASS, -5.15, 2.94, -0.07, 5.18, 1.76, 0x4b8588);
    for i in 0..5 {
        f.block(-7.67 + 1.26 * i as f64, 2.94, -0.011, 0.062, 1.76, 0.11, 0xd7dad8);
    }
    f.block(-5.15, 3.02, 0.04, 5.2, 0.07, 0.11, white);
    f.block(-5.15, 4.05, 0.32, 5.7, 0.46, 0.64, 0xbfc4c1);
    glazing(&f, [-5.15, 6.5, 0.018], [2.18, 1.44], [2, 2], [0x508a97, 0x879eaa], lod);
    // Projecting glazed bay. The top and bottom project by different
    // amounts. Down the return the glazed leaves alternate with white ribs.
    f.block(2.85, 0.16, 0.92, 10.3, 0.32, 2.56, 0xb8b8b0);
    f.block(-1.61, 3.93, 1.97, 1.38, 7.22, 0.46, white);
    f.block(3.54, 7.36, 1.97, 8.92, 0.36, 0.46, 0xdbdeda);
    f.panel(Mat::GLASS, 3.54, 3.75, 2.09, 8.92, 6.86, 0x35879b);
    for i in 0..=6 {
        f.block(-0.92 + i as f64 * 8.92 / 6., 3.75, 2.111, 0.069, 6.86, 0.114, 0x3c626e);
    }
    for j in 0..=6 {
        let y = 0.32 + j as f64 * 6.86 / 6.;
        f.block(3.54, y, 2.126, 8.92, 0.062, 0.128, 0x335867);
        if lod == Lod::Near && (j == 1 || j == 4) {
            for i in 0..6 {
                let x = -0.92 + (i as f64 + 0.5) * 8.92 / 6.;
                f.face(x, y + 0.14, 2.15, 1.39, 0.24, 0x275b6a);
                f.face(x, y + 0.15, 2.163, 1.32, 0.17, 0x3c8395);
            }
        }
    }
    for x in [-2.18, 7.9] {
        f.block(x, 3.92, -0.14, 0.20, 7.2, 0.44, white);
        f.block(x, 3.92, 2.12, 0.20, 7.2, 0.19, white);
        let a = |y, z| f.at(x, y, z);
        let (u, v) = if x > 0. { (2.08, 0.) } else { (0., 2.08) };
        b.quad(Mat::GLASS, a(0.32, u), a(0.32, v), a(7.52, v), a(7.52, u), 0x6197a2, 1.8);
        for i in 1..=5 {
            f.block(x, 0.32 + i as f64 * 6.86 / 6., 1.04, 0.102, 0.057, 2.08, rim);
        }
        f.block(x, 3.92, 1.04, 0.106, 7.2, 0.076, rim);
    }
    // The raking fascia turns at the outer corner.
    sheet(&f, [[-2.3, 7.52, -0.36], [8., 7.52, -0.36], [8., 8.02, 2.52], [-2.3, 8.02, 2.52]], 0xcfd3d1);
    sheet(&f, [[-2.3, 7.52, 2.18], [8., 7.52, 2.18], [8., 8.02, 2.52], [-2.3, 8.02, 2.52]], white);
    f.block(2.85, 8.02, 2.52, 10.36, 0.12, 0.13, 0xc3c9c7);
    if lod == Lod::Near {
        for x in [-7.48, -2.89] {
            f.block(x, 5.98, 0.125, 0.13, 3.68, 0.25, white);
            ribbon(&f, [x, 4.48], [x - 0.35, 3.12], 0.18, 0.061, 0.064, 0x83837c);
            f.block(x - 0.35, 1.56, 0.18, 0.068, 3.12, 0.074, 0x999997);
        }
        for i in 1..=10 {
            let y = 0.65 * i as f64;
            f.face(-1.61, y, 2.211, 1.38, 0.021, 0xadb5b4);
            if y < 2.06 || y > 4.28 {
                f.face(-5.15, y, 0.011, 5.7, 0.018, 0xb7bbb9);
            }
        }
    }
}
