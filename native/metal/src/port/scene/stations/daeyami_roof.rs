//! Roof over the platforms of Daeyami. A girder lies on the one row of round columns, and
//! ribs bend up from it to both edges, steep at the columns and nearly level at the end
//! (18516). Another stretch hangs from thin tubes (895); how long it is, is not known, so
//! it is left out. Heights are estimates, read against the screen doors.
use super::cross_beam::cross_beam;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::*;
use crate::scene::{open_concrete, platform_finish};

/// From the girder to the edges.
const RISE: f64 = 0.75;
const PARTS: f64 = 5.;

pub fn daeyami(c: &Course, st: &Platform) -> bool {
    !WEB_LOOK && c.line.code == "K4" && st.stop.code == "446"
}
/// Height of the ceiling over the girder at the share `t` of the way to an edge.
fn lift(t: f64) -> f64 {
    RISE * (1. - (1. - t) * (1. - t))
}
/// `x` is the row of columns, `reach` the way from there to an edge.
#[allow(clippy::too_many_arguments)]
pub fn daeyami_roof(b: &Batch, a: f64, z: f64, x: f64, reach: f64, y: f64, sheet: u32, steel: u32, fascia: u32) {
    for s in [-1., 1.] {
        let line = |up: f64| -> Vec<ProfilePoint> {
            js::range_to(0., PARTS).map(|i| P(x + s * reach * (1. - i / PARTS), y + lift(1. - i / PARTS) + up)).collect()
        };
        let skin = line(0.2);
        b.sweep(open_concrete::sheet(b, &skin), a, z, &skin, 0x858c8c, 1., 3.2);
        b.sweep(platform_finish::ROOF_DECK, a, z, &line(0.), sheet, 0.8, 3.2);
        let (edge, top) = (x + s * reach, y + RISE);
        b.sweep(Mat::PAINT, a, z, &[P(edge, top - 0.1), P(edge, top + 0.24), P(edge - s * 0.07, top + 0.24)], fascia, 1., 3.2);
        for t in [0.3, 0.62, 0.94] {
            let (q, h) = (x + s * reach * t, y + lift(t));
            b.sweep(Mat::PAINT, a, z, &[P(q - 0.05, h), P(q - 0.05, h - 0.12), P(q + 0.05, h - 0.12), P(q + 0.05, h)], steel, 1., 3.2);
        }
    }
    let girder = [P(x - 0.16, y + 0.1), P(x - 0.16, y - 0.24), P(x + 0.16, y - 0.24), P(x + 0.16, y + 0.1)];
    b.sweep(Mat::PAINT, a, z, &girder, steel, 1., 3.2);
}
/// The pair of ribs at `d`.
pub fn daeyami_ribs(b: &Batch, d: f64, x: f64, reach: f64, y: f64, steel: u32) {
    for s in [-1., 1.] {
        for i in js::range(0., PARTS) {
            let (t, u) = (i / PARTS, (i + 1.) / PARTS);
            cross_beam(b, Mat::PAINT, d, x + s * reach * t, y + lift(t) - 0.16, x + s * reach * u, y + lift(u) - 0.16, 0.14, 0.24, steel);
        }
    }
}
