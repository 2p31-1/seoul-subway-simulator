//! Uijeongbu Jungang. West end, centred on the elevated landing at exit 2
//! (#44699, #44700, #19051). Outside edge of the landing slab at y = 0.
//! Stairs meet the opening at the left. The guideway passes on the right.
use super::{Batch, Frame, Lod, Vector3, glazing, sheet};

pub fn front(b: &Batch, p: Vector3, yaw: f64, lod: Lod) {
    let f = Frame::new(b, p, yaw);
    // Projecting landing and the deeper, jointed fascia below the hall.
    f.block(-3.53, 1.14, -1.2, 5.54, 0.56, 2.4, 0xaab1b6);
    f.block(2.77, 0.71, -1.26, 7.06, 1.42, 2.52, 0xb1b6ba);
    f.block(0., 1.46, -1.16, 12.69, 0.12, 2.47, 0x7e8589);
    f.block(1.21, 2.86, -2.3, 10.16, 2.68, 0.22, 0x4b5961);
    glazing(&f, [1.21, 2.86, -2.176], [10.16, 2.68], [7, 2], [0x496c80, 0xb6c4c7], lod);
    // Leftmost bay is left entirely open to the stair. Five horizontal
    // tubes, a dark kick plate and posts continue under the track.
    f.block(1.59, 1.62, -0.03, 9.42, 0.2, 0.12, 0x626b72);
    for y in [1.79, 1.99, 2.19, 2.39, 2.6] {
        f.block(1.59, y, 0.037, 9.42, 0.042, 0.053, 0xd0d5d6);
    }
    for i in 0..=6 {
        f.block(-3.12 + i as f64 * 1.57, 2.06, -0.012, 0.056, 1.11, 0.072, 0xc3cace);
    }
    // Shallow blue canopy slopes back to a high wall. The exposed half
    // has close transverse seams. Only the right half carries a tall pier.
    sheet(&f, [[-6.43, 4.17, 0.33], [4.43, 4.17, 0.33], [4.43, 4.39, -2.43], [-6.43, 4.39, -2.43]], 0x699eba);
    f.block(-1., 4.15, 0.28, 10.94, 0.16, 0.18, 0x8397a3);
    for x in [-6.24, -3.12, 0., 3.12, 4.32] {
        f.block(x, 2.81, -0.076, 0.094, 2.62, 0.108, 0xd4dce0);
        f.block(x, 4.05, -0.99, 0.096, 0.13, 2.68, 0x919ea4);
    }
    for z in [-1.88, -1.03, -0.18] {
        f.block(-1., 4.08 - 0.08 * z, z, 10.81, 0.14, 0.076, 0x849aa5);
    }
    // The stepped corner above the landing is visible beside the viaduct.
    f.block(1.75, 6.54, -2.27, 4.7, 4.75, 0.31, 0xc6c9c9);
    f.block(3.92, 6.7, -2.045, 0.38, 4.91, 0.48, 0x6998a9);
    f.block(1.69, 9.01, -2.12, 5.33, 0.58, 1.16, 0x82abb7);
    if lod == Lod::Near {
        for i in 1..=4 {
            f.face(1.64, 4.27 + 0.88 * i as f64, -2.1, 4.48, 0.026, 0x8e9597);
        }
        f.face(0.79, 6.62, -2.09, 0.023, 4.16, 0x939c9f);
        for i in 1..=5 {
            f.face(-0.76 + 1.32 * i as f64, 0.69, 0.011, 0.025, 1.38, 0x838d94);
        }
        for i in 0..9 {
            let x = -5.72 + i as f64 * 1.18;
            sheet(&f, [[x, 4.18, 0.33], [x + 0.044, 4.18, 0.33], [x + 0.044, 4.4, -2.43], [x, 4.4, -2.43]], 0xb4c7cb);
        }
    }
}
