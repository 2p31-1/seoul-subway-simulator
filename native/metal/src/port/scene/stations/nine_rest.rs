//! Lamps of the platforms at VHS Medical Center. One lit slot runs along the
//! walkway about two metres from the screen doors, beside the square panels
//! over the doorways: 496 on the way there, 2955, 3344 and 26549 on the way
//! back. Around the escalators of the island tubes lie across the walkway
//! instead (28740 and 30174).
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P};

/// Distance of the slot from the platform edge, read against the height of the
/// ceiling in 496 and 3344.
pub const SLOT: f64 = 2.3;
/// Half length of the stretch with tubes across, as far as the openings over
/// the flights go. An estimate: no photograph shows where it ends.
const MIDDLE: f64 = 20.5;

/// Lamps over the walkways at `rows`, on a platform from `a` to `z`.
pub fn slot_lamps(b: &Batch, mid: f64, [a, z]: [f64; 2], roof: f64, rows: [Option<f64>; 2], island: bool) {
    let runs = if island { [[a, mid - MIDDLE], [mid + MIDDLE, z]] } else { [[a, mid], [mid, z]] };
    for x in rows.into_iter().flatten() {
        for [u, v] in runs {
            if v - u < 0.1 {
                continue;
            }
            // Unlit material, as a lit housing drops a dark patch on the floor.
            let rim = [P(x - 0.17, roof), P(x - 0.17, roof - 0.045), P(x + 0.17, roof - 0.045), P(x + 0.17, roof)];
            b.sweep(Mat::LIGHT, u, v, &rim, 0x9a9b9d, 1., 3.2);
            b.sweep(Mat::STRIP, u, v, &[P(x - 0.08, roof - 0.052), P(x + 0.08, roof - 0.052)], 0xfafaff, 1., 3.2);
        }
        if island {
            for d in js::upto(mid - MIDDLE + 1., mid + MIDDLE, 3.) {
                b.box_(Mat::LIGHT, d, x, roof - 0.018, 1.34, 0.04, 0.236, 0x77787b);
                b.box_(Mat::STRIP, d, x, roof - 0.04, 1.28, 0.016, 0.17, 0xf3fbff);
            }
        }
    }
}
