//! Small things in the ticket halls of the Suin-Bundang line: long dark strips
//! in the pale floor of Sungui and Incheon, and the round lamps between the
//! rows of tubes at Gaepo-dong. Kinds and order are read off the photographs
//! named at each piece. Sizes are estimates unless a piece says otherwise.
use crate::js::{self, PI};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::geometry::{Batch, P};

/// Between two strips, two slabs of 0.6 m (30944, 35976).
const ROW: f64 = 1.2;
/// Between two files of strips. An estimate.
const FILE: f64 = 4.8;
const WIDE: f64 = 0.15;

/// Strips `long` metres each across the hall, one behind the other, the first
/// file at the wall (38939, 38940, 6078, 34642). At Incheon a strip is as long
/// as three slabs (30944, 35976), and a slab as two plates of the tactile paving.
/// `field` runs along the hall, `sides` across it.
pub fn long_strips(b: &Batch, long: f64, field: [f64; 2], sides: [f64; 2], y: f64, color: u32) {
    let ([u, v], [l, r]) = (field, sides);
    for d in js::upto(u + 0.3, v - 0.1, ROW) {
        for x in js::upto(l, r - long, FILE) {
            b.face(Mat::BASE, d, x + long / 2., y + 0.005, long, WIDE, 0., color, -PI / 2.);
        }
    }
}

/// Two tubes end to end.
const RUN: f64 = 2.4;
/// From the end of the tubes to the round lamp.
const OFF: f64 = 0.22;
/// Between the two round lamps that stand between runs.
const APART: f64 = 0.7;

/// A row of tubes along the hall at `x` under the ceiling at `h`, with a round
/// lamp at both ends of every run (32732, 32733, 35358). Returns false where the
/// row is unbroken. `w` is half the width of the tray.
pub fn spotted_row(b: &Batch, id: &str, [u, v]: [f64; 2], x: f64, w: f64, h: f64) -> bool {
    if WEB_LOOK || b.course.line.code != "Kd" || id != "K219" {
        return false;
    }
    for d in js::upto(u + OFF + 0.1, v - RUN - OFF - 0.1, RUN + OFF * 2. + APART) {
        let e = d + RUN;
        b.sweep(Mat::STEEL, d, e, &[P(x - w, h), P(x - w, h - 0.045), P(x + w, h - 0.045), P(x + w, h)], 0xc6c9c8, 1., 3.2);
        b.sweep(Mat::LAMP, d + 0.05, e - 0.05, &[P(x - w + 0.05, h - 0.06), P(x + w - 0.05, h - 0.06)], 0xe8f0ff, 1., 3.2);
        for at in [d - OFF, e + OFF] {
            b.pole(Mat::STEEL, at, x, h - 0.02, 0.11, 0.04, 0xc6c9c8);
            b.pole(Mat::LAMP, at, x, h - 0.045, 0.085, 0.02, 0xe8f0ff);
        }
    }
    true
}
