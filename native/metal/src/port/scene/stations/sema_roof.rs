//! Sema: the two ends of the roof over all four roads, and the windows in the walls behind the
//! platforms. The north end is on 52853, which has a deep band of grey panels under a low
//! gable, with a leg of the same panels at either side. The south end is taken to be the same.
//! The sizes are read against the width of the four roads, an estimate.
use super::gyeongin_halls::shed;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;

/// The folded sheets seen from below (37525).
pub const SHEET: u32 = 0x45474a;
const PANEL: u32 = 0xb4b7b6;
const SEAM: u32 = 0x8b908f;
/// Height of the band of panels and its depth along the track.
const BAND: f64 = 2.8;
const DEPTH: f64 = 0.5;
const LEG: f64 = 1.2;

pub fn ends(b: &Batch, a: f64, z: f64, left: f64, right: f64) {
    let [eave, ridge] = shed::levels("P158");
    let (x, half) = ((left + right) / 2., (right - left) / 2.);
    // The band hangs below the sheets as far as the frames of the roof do.
    let low = |u: f64| eave + (ridge - eave) * (1. - js::abs(u) / half) - 0.22;
    for (end, out) in [(a, -1.), (z, 1.)] {
        let faces = [end, end + out * DEPTH];
        let n = js::ceil(half / 1.35);
        for s in [-1., 1.] {
            let at = |d: f64, u: f64, h: f64| b.coord(d, x + s * u, low(u) + h);
            // Whole across, or the coping would show steps between the panels.
            for d in faces {
                b.quad(Mat::PAINT, at(d, 0., 0.), at(d, half, 0.), at(d, half, BAND), at(d, 0., BAND), PANEL, 2.);
            }
            for h in [0., BAND] {
                b.quad(Mat::PAINT, at(faces[0], 0., h), at(faces[0], half, h), at(faces[1], half, h), at(faces[1], 0., h), PANEL, 2.);
            }
            let front = faces[1] + out * 0.012;
            for i in js::range(0., n + 1.) {
                let u = i * half / n;
                b.box_(Mat::PAINT, front, x + s * u, low(u) + BAND / 2., 0.035, BAND, 0.02, SEAM);
            }
            for h in [BAND / 3., BAND * 2. / 3.] {
                b.rod(Mat::PAINT, at(front, 0., h), at(front, half, h), 0.016, SEAM, 0.);
            }
            // The leg stands outside of the wall behind the platform.
            let (top, foot) = (low(half) + BAND, -1.3);
            let axis = x + s * (half + LEG / 2.);
            b.box_(Mat::PAINT, (faces[0] + faces[1]) / 2., axis, (top + foot) / 2., LEG, top - foot, DEPTH, PANEL);
            for h in js::upto(foot + 0.93, top, 0.93) {
                b.box_(Mat::PAINT, front, axis, h, LEG, 0.035, 0.02, SEAM);
            }
        }
    }
}

/// Tall narrow windows between the pale panels, dark behind (37526). They sit in the middle
/// of every second panel. Their height is an estimate.
pub fn windows(b: &Batch, x: f64, s: f64, a: f64, z: f64, f: f64) {
    const PITCH: f64 = 4.24;
    let (wide, foot, head) = (0.95, f + 1.75, f + 4.45);
    for d in js::upto(a + 1.06, z - 0.6, PITCH) {
        for (q, out) in [(x - s * 0.13, -s), (x + s * 0.005, s)] {
            b.box_(Mat::STEEL, d, q, (foot + head) / 2., 0.05, head - foot + 0.1, wide + 0.1, 0xc9ccca);
            b.box_(Mat::DARK_GLASS, d, q + out * 0.012, (foot + head) / 2., 0.05, head - foot, wide, 0x2a3236);
        }
    }
}
