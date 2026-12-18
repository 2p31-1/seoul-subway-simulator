//! src/scene/konkuk.ts
use super::geometry::*;
use super::platform_access::UNDERPASS_DROP;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::Mat;

// Line 2's 3F side platforms descend to a 2F concourse. The station
// diagram shows two wider stair halls linked by a narrower passage.
// Longitudinal dimensions are estimates, relative to the platform centre.
pub fn konkuk(c: &Course, st: &Platform) -> bool {
    c.line.code == "K2" && st.stop.code == "212"
}
pub fn konkuk_access(st: &Platform) -> [f64; 2] {
    [st.d - 40., st.d + 40.]
}
pub const HALL_HALF: f64 = 74.;
pub const HALL_BASE: f64 = -5.12;
pub fn konkuk_hall(b: &Batch, st: &Platform, lo: f64, hi: f64, f: f64) {
    let mid = (lo + hi) / 2.;
    let floor = f - UNDERPASS_DROP;
    let top = -1.36;
    let section = |a: f64, z: f64, inset: f64| {
        let left = lo + inset;
        let right = hi - inset;
        b.sweep(Mat::CEMENT, a, z, &[P(left, top), P(left, HALL_BASE), P(right, HALL_BASE), P(right, top)], 0xbab9b3, 2., 3.2);
        b.sweep(Mat::GRANITE, a, z, &[P(left, floor), P(right, floor)], 0xccccca, 2., 3.2);
        for x in [left, right] {
            let side = if x < mid { -1. } else { 1. };
            b.sweep(Mat::STEEL, a, z, &[P(x + side * 0.03, -2.04), P(x + side * 0.03, -3.85)], 0x486068, 1., 3.2);
            for d in js::upto(a, z, 1.8) {
                b.box_(Mat::BASE, d, x + side * 0.06, -2.95, 0.09, 1.87, 0.09, 0xbac0bc);
            }
        }
    };
    let a = st.d - HALL_HALF;
    let z = st.d + HALL_HALF;
    let inset = 3.;
    section(a, st.d - 24., 0.);
    section(st.d - 24., st.d + 24., inset);
    section(st.d + 24., z, 0.);
    for side in [-1., 1.] {
        let y = (top + HALL_BASE) / 2.;
        let h = top - HALL_BASE;
        b.box_(Mat::BASE, st.d + side * HALL_HALF, mid, y, hi - lo, h, 0.15, 0xbab9b3);
        for x in [lo + inset / 2., hi - inset / 2.] {
            b.box_(Mat::BASE, st.d + side * 24., x, y, inset, h, 0.15, 0xbab9b3);
        }
    }
}
