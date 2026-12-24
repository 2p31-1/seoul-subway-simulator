//! src/scene/stations/well-screen.ts
//!
//! Glazed screen around the stairs down from the Banwol platforms. The dado is
//! cream with aqua sheets let in, panes in mint frames stand on it (photographs
//! 19358, 24351 and 35080). Heights are estimates against the 2.1 m doors.
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;

pub fn screened(line: &str, id: &str) -> bool {
    line == "K4" && id == "447"
}
pub fn well_screen(b: &Batch, d: f64, x: f64, f: f64) {
    let cream = 0xe2dcc4;
    let aqua = 0x7fc9c0;
    let mint = 0x7bb3a3;
    let bays = 5.;
    let pitch = 14. / bays;
    let sill = f + 1.02;
    let mid = f + 1.98;
    let head = f + 2.72;
    let pane = |at: f64, q: f64, along: bool, l: f64| {
        let w = |t: f64| if along { t } else { l };
        let run = |t: f64| if along { l } else { t };
        b.box_(Mat::GLASS, at, q, (sill + mid) / 2., w(0.02), mid - sill - 0.06, run(0.02), 0xb9cfcf);
        // The upper row is frosted.
        b.box_(Mat::BASE, at, q, (mid + head) / 2., w(0.024), head - mid - 0.06, run(0.024), 0xcfdcdb);
    };
    for s in [-1., 1.] {
        let q = x + s * 1.09;
        b.box_(Mat::BASE, d, q, (f + sill) / 2., 0.14, sill - f, 14.1, cream);
        b.box_(Mat::GRANITE, d, q, f + 0.05, 0.17, 0.1, 14.1, 0x8f8d86);
        for h in [sill + 0.025, mid, head] {
            b.box_(Mat::PAINT, d, q, h, 0.09, 0.055, 14.1, mint);
        }
        for i in js::range_to(0., bays) {
            b.box_(Mat::PAINT, d - 7. + i * pitch, q, (sill + head) / 2., 0.1, head - sill, 0.1, mint);
        }
        for i in js::range(0., bays) {
            let at = d - 7. + (i + 0.5) * pitch;
            b.box_(Mat::PAINT, at, q, f + 0.56, 0.156, 0.66, pitch - 0.5, aqua);
            pane(at, q, true, pitch - 0.1);
        }
        b.pipe(Mat::STEEL, d - 6.9, d + 6.9, q - s * 0.13, f + 0.9, 0.034, 0xd9dfe1);
    }
    // The same screen closes the end above the foot of the flight.
    b.box_(Mat::BASE, d + 7., x, (f + sill) / 2., 2.24, sill - f, 0.14, cream);
    for h in [sill + 0.025, mid, head] {
        b.box_(Mat::PAINT, d + 7., x, h, 2.24, 0.055, 0.09, mint);
    }
    pane(d + 7., x, false, 2.06);
}
