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

/// White camera under a visor, on a pole that turns up beneath it: Gayang (731)
/// and Seonjeongneung (7). The other stations get the same as an estimate.
/// `h` is the ceiling, `way` where it looks along the platform and `s` the side
/// of the track.
pub fn bracket_camera(b: &Batch, [d, x]: [f64; 2], h: f64, way: f64, s: f64) {
    let at = |u: f64, v: f64, y: f64| b.coord(d + way * u, x + s * v, h - y);
    let pole = 0xc9cac8;
    b.pole(Mat::PAINT, d, x - s * 0.17, h - 0.015, 0.05, 0.03, pole);
    b.pole(Mat::PAINT, d, x - s * 0.17, h - 0.26, 0.017, 0.5, pole);
    // The turn at its foot.
    let turn = [(-0.17, 0.5), (-0.15, 0.565), (-0.085, 0.6), (-0.02, 0.565), (0., 0.48)];
    for pair in turn.windows(2) {
        b.rod(Mat::PAINT, at(0., pair[0].0, pair[0].1), at(0., pair[1].0, pair[1].1), 0.017, pole, 0.);
    }
    // It looks a little down.
    let axis = |u: f64, up: f64| at(u, 0., 0.42 - up + u * 0.22);
    b.rod(Mat::PAINT, axis(-0.17, 0.), axis(0.17, 0.), 0.115, 0xe4e4e0, 0.125);
    b.rod(Mat::PAINT, axis(-0.19, 0.068), axis(0.23, 0.068), 0.012, 0xeeeeea, 0.15);
    b.rod(Mat::RUBBER, axis(0.17, 0.), axis(0.176, 0.), 0.095, 0x17191b, 0.105);
    b.rod(Mat::BASE, axis(0.176, 0.), axis(0.182, 0.), 0.03, 0x4a5560, 0.);
}
