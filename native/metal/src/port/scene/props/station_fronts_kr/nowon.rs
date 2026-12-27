//! 411. Grey street corner with a projecting glazed bay (1383) and the
//! little opening windows below its curved cap (24609, 25540). Dimensions
//! are estimates. Keep the square piers and the transfer corridor itself.
use super::{Batch, Frame, Lod, Mat, Vector3, glazing, ribbon, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    let tile = 0x9b9795;
    let frame = 0x345d66;
    // Undercut corner above the road and its narrow ribbon window.
    f.block(-2.13, 1.13, -0.145, 9.74, 2.26, 0.29, tile);
    f.block(-2.13, 3.83, -0.18, 9.74, 0.74, 0.36, 0x847f7e);
    f.panel(Mat::GLASS, -2.13, 2.86, -0.09, 9.74, 1.2, 0x475e63);
    for i in 0..=10 {
        f.block(-6.955 + i as f64 * 0.965, 2.86, -0.053, 0.075, 1.2, 0.155, 0x34383a);
    }
    for y in [2.28, 2.78, 3.44] {
        f.block(-2.13, y, -0.035, 9.74, 0.055, 0.163, 0x363a3b);
    }
    f.block(-2.13, 3.72, 0.114, 9.74, 0.43, 0.25, 0x285e99);
    f.block(-6.85, 2.1, -1.25, 0.30, 4.2, 1.92, tile);
    // The concrete beam visible under the grey plates has sloped shoulders.
    f.block(-2.13, 0.22, -0.64, 9.74, 0.42, 0.61, 0x8a837b);
    for s in [-1., 1.] {
        ribbon(&f, [-2.13 + s * 4.6, 0.21], [-2.13 + s * 3.95, 0.79], -0.72, 0.33, 0.44, 0x978f81);
    }
    // Narrow high bay set ahead of that band. The roof wraps back into
    // the flat roof on the shop side.
    f.block(4.87, 1.02, 0.71, 4.26, 2.04, 1.94, 0xb8adac);
    f.block(4.87, 3.095, 0.018, 4.26, 2.11, 0.55, 0x717272);
    glazing(&f, [4.87, 2.56, 1.69], [4.24, 1.04], [5, 2], [0x5c787f, 0x323e41], lod);
    for x in [2.81, 6.93] {
        f.block(x, 2.57, 0.97, 0.14, 1.06, 1.48, frame);
    }
    let n = if lod == Lod::Near { 8 } else { 5 };
    let arc = |i: i32| {
        let t = std::f64::consts::FRAC_PI_2 * i as f64 / n as f64;
        (3.08 + t.sin() * 1.06, 0.705 + t.cos() * 1.06)
    };
    for i in 0..n {
        let (y, z) = arc(i);
        let (v, w) = arc(i + 1);
        sheet(&f, [[2.74, y, z], [7., y, z], [7., v, w], [2.74, v, w]], 0x819292);
        for x in [2.74, 7.] {
            let cheek = if x < 4. { x - 0.012 } else { x + 0.012 };
            sheet(&f, [[x, y, z], [x, v, w], [cheek, v, 0.26], [cheek, y, 0.26]], 0x687977);
        }
        if lod == Lod::Near {
            for x in [2.82, 3.85, 4.87, 5.89, 6.92] {
                sheet(
                    &f,
                    [
                        [x - 0.03, y + 0.009, z + 0.018],
                        [x + 0.03, y + 0.009, z + 0.018],
                        [x + 0.03, v + 0.009, w + 0.018],
                        [x - 0.03, v + 0.009, w + 0.018],
                    ],
                    0xaaa9a0,
                );
            }
        }
    }
    f.block(4.87, 4.103, 0.498, 4.26, 0.074, 0.414, 0x969c9a);
    if lod == Lod::Near {
        for y in [0.56, 1.12, 1.68, 2.23] {
            f.face(-2.13, y, 0.014, 9.74, 0.018, 0x65605f);
        }
        for i in 1..9 {
            f.face(-7. + 1.08 * i as f64, 1.13, 0.009, 0.019, 2.26, 0x736e6c);
        }
        for i in 1..4 {
            f.face(2.74 + i as f64 * 1.065, 1.02, 1.691, 0.024, 2.04, 0x776e6b);
        }
        f.face(4.87, 1.015, 1.7, 4.26, 0.023, 0x8d8680);
    }
}
