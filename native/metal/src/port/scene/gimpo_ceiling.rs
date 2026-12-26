//! The ceilings of the ways at Gimpo Airport: large metal panels with dark
//! joints, louvred outlets and detectors between the lamps, as at 18777, 28662,
//! 29520 and 24835. The size of the panels is read off 18777 against the
//! columns. Where the outlets are is an estimate.
use super::gimpo_banks::Place;
use crate::js;
use crate::material::Mat;

const ALONG: f64 = 2.4;
const ACROSS: f64 = 1.2;
pub const JOINT: u32 = 0x7d807d;

/// Joints under a level ceiling between two distances, `u` across and `y` over B3.
pub fn joints(p: &Place, run: [f64; 2], [from, to]: [f64; 2], y: f64) {
    let under = p.floor + y - 0.004;
    for u in js::upto(js::ceil(from / ACROSS) * ACROSS, to - 0.05, ACROSS).filter(|u| u - from > 0.05) {
        p.strip(Mat::BASE, run, u - 0.007, u + 0.007, under, JOINT, 1.);
    }
    for east in js::upto(js::ceil(run[0] / ALONG) * ALONG, run[1] - 0.05, ALONG).filter(|e| e - run[0] > 0.05) {
        p.strip(Mat::BASE, [east - 0.007, east + 0.007], from, to, under, JOINT, 1.);
    }
}

/// Square outlets every third panel along each of `rows`, and a detector beside every other.
pub fn outlets(p: &Place, run: [f64; 2], rows: &[f64], y: f64) {
    for &u in rows {
        let at = u - p.mid;
        for (i, east) in js::upto(run[0] + 1.6, run[1] - 0.6, 3. * ALONG).enumerate() {
            let side = |h: f64| [east - h, east + h];
            p.block(Mat::STEEL, side(0.3), at, 0.6, [y - 0.012, y], 0xb9bcb9);
            p.block(Mat::RUBBER, side(0.26), at, 0.52, [y - 0.014, y - 0.01], 0x2f3233);
            for k in [-0.19, -0.095, 0., 0.095, 0.19] {
                p.block(Mat::STEEL, side(0.26), at + k, 0.035, [y - 0.022, y - 0.013], 0xa9acaa);
            }
            if i % 2 == 0 && east + 2.4 < run[1] {
                let (d, x) = (p.at(east + 2.1), (p.x)(u));
                p.b.pole(Mat::BASE, d, x, p.floor + y - 0.014, 0.055, 0.028, 0xe2e1dc);
                p.b.pole(Mat::BASE, d, x, p.floor + y - 0.038, 0.032, 0.022, 0xcfcec9);
            }
        }
    }
}
