//! Timber benches back to back in the middle of the island platforms at
//! Chungjeongno (#25780) and City Hall (#2721, #35389): two plank seats on dark
//! steel frames that share one pair of back rails. Sizes are estimates from
//! the photographs.
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;

pub fn paired_bench(line: &str, stop: &str) -> bool {
    !WEB_LOOK && matches!((line, stop), ("K2", "201" | "243"))
}

/// `x` is the middle between both seats.
pub fn back_to_back(b: &Batch, d: f64, x: f64, f: f64, wood: u32) {
    const LONG: f64 = 1.86;
    const IRON: u32 = 0x2b2a2a;
    for s in [-1., 1.] {
        for o in [0.16, 0.285, 0.41] {
            b.box_(Mat::PAINT, d, x + s * o, f + 0.425, 0.112, 0.045, LONG, wood);
        }
        // The back rails lean away from each other towards the top.
        for (h, o) in [(0.62, 0.075), (0.77, 0.055)] {
            b.box_r(Mat::PAINT, d, x + s * o, f + h, 0.03, 0.115, LONG, wood, 0., 0., s * 0.14);
        }
        for o in [-0.68, 0.68] {
            b.box_(Mat::STEEL, d + o, x + s * 0.4, f + 0.2, 0.045, 0.4, 0.045, IRON);
            b.box_(Mat::STEEL, d + o, x + s * 0.22, f + 0.385, 0.42, 0.035, 0.045, IRON);
        }
    }
    for o in [-0.68, 0.68] {
        b.box_(Mat::STEEL, d + o, x, f + 0.42, 0.045, 0.84, 0.045, IRON);
        b.box_(Mat::STEEL, d + o, x, f + 0.03, 0.84, 0.035, 0.045, IRON);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 2., 3.1, 0., 0xffffff, -HALF);
}
