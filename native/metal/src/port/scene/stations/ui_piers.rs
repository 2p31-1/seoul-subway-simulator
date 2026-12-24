//! src/scene/stations/ui-piers.ts
//!
//! Solbat Park on the Ui line: square piers clad in the panels of the wall
//! step forward from it, with a strip of brick-red stone round each foot. The
//! spacing of about five metres, the size and the exact places are estimates
//! from two photographs.
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::concourse::Dress;
use crate::scene::geometry::{Batch, P};
use crate::scene::platform_finish::{PAVING, PAVING_PITCH};

const WIDE: f64 = 0.76;
const DEEP: f64 = 0.7;
const STRIP: f64 = 0.3;
/// Offsets from the middle, clear of the benches and the boards of the wall.
/// `taken` holds the stretches of fare gates, stairs and the fire cabinet.
const PLACES: [f64; 8] = [-16.9, -11.9, -7.2, -2.2, 2.2, 7.2, 11.9, 16.9];
#[allow(clippy::too_many_arguments)]
pub fn ui_piers(b: &Batch, st: &Platform, dress: &Dress, taken: &[[f64; 2]], wall: f64, s: f64, f: f64, y: f64) {
    if b.course.line.code != "Kl" || st.stop.code != "S111" {
        return;
    }
    let key = dress.finish.wall.material();
    let pitch = dress.finish.wall.pitch();
    let front = wall + s * DEEP;
    let top = y + 0.043;
    for v in PLACES {
        let d = st.d + v;
        let p = d - WIDE / 2.;
        let q = d + WIDE / 2.;
        if js::abs(v) + WIDE > st.half || taken.iter().any(|&[m, n]| q > m && p < n) {
            continue;
        }
        let side = |d0: f64, x0: f64, d1: f64, x1: f64| {
            b.quad(key, b.coord(d0, x0, f), b.coord(d0, x0, top), b.coord(d1, x1, top), b.coord(d1, x1, f), dress.wall, pitch)
        };
        side(p, front, q, front);
        side(p, wall, p, front);
        side(q, front, q, wall);
        let mid = wall + s * DEEP / 2.;
        // Dark joints between the panels and a skirting like that of the wall.
        let mut h = 0.9;
        while f + h < top - 0.2 {
            b.box_(Mat::BASE, d, mid, f + h, DEEP + 0.008, 0.012, WIDE + 0.008, 0x7d8082);
            h += 0.9;
        }
        b.box_(Mat::BASE, d, mid, f + 0.03, DEEP + 0.012, 0.06, WIDE + 0.012, 0x5c5e61);
        let edge = front + s * STRIP;
        let (l, r) = (js::min(wall, edge), js::max(wall, edge));
        b.sweep(PAVING, p - STRIP, q + STRIP, &[P(l, f + 0.006), P(r, f + 0.006)], 0x9a5a48, PAVING_PITCH, 3.2);
    }
}
