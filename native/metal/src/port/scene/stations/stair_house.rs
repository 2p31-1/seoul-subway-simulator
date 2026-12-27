//! White panelled housing round the open stairs to the bridge.
//!
//! Jipyeong: photograph 23573 shows a panelled wall over the opening behind the
//! yellow board, 37909 the panels beside the first steps. Heights and the
//! glazing beside the flight are estimates.
use crate::course::Platform;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;

const PANEL: u32 = 0xe4e5e1;
const JOINT: u32 = 0x8d8f8c;
const FRAME: u32 = 0xc3c7c8;
/// Middle of each wall from the middle of the stairs, clear of the handrails.
const WALL: f64 = 1.2;
const THICK: f64 = 0.08;
/// Top of the panels, and top of the glass over them, above the platform.
const SILL: f64 = 1.08;
const HEAD: f64 = 2.72;
const BAY: f64 = 1.2;

pub fn has_stair_house(line: &str, id: &str) -> bool {
    // Seodongtan has escalators in it (803).
    line == "Kc" && id == "K138" || !crate::material::WEB_LOOK && line.starts_with("K1") && id == "P157-1"
}

/// `base` is the first step, `run` the signed length of the flight, `f` the
/// platform and `roof` the underside of the canopy.
pub fn stair_house(b: &Batch, st: &Platform, x: f64, f: f64, base: f64, run: f64, roof: f64) {
    if !has_stair_house(&b.course.line.code, &st.stop.code) {
        return;
    }
    let way = js::sign(run);
    let mouth = base - way * 0.5;
    let long = js::abs(run) + 0.5;
    let mid = mouth + way * long / 2.;
    let n = js::round(long / BAY);
    for s in [-1., 1.] {
        let q = x + s * WALL;
        b.box_(Mat::BASE, mid, q, f + SILL / 2., THICK, SILL, long, PANEL);
        b.box_(Mat::BASE, mid, q, (f + HEAD + roof) / 2., THICK, roof - f - HEAD, long, PANEL);
        b.box_(Mat::GLASS, mid, q, f + (SILL + HEAD) / 2., 0.02, HEAD - SILL, long, 0xa9bcc0);
        b.box_(Mat::BASE, mid, q, f + 0.05, THICK + 0.02, 0.1, long, 0x55585a);
        for i in js::range_to(0., n) {
            let d = mouth + way * long * i / n;
            b.box_(Mat::STEEL, d, q, f + (SILL + HEAD) / 2., THICK, HEAD - SILL, 0.05, FRAME);
            // Joints of the panels stand a hair proud of both faces.
            for [low, high] in [[f + 0.1, f + SILL], [f + HEAD, roof]] {
                b.box_(Mat::STEEL, d, q, (low + high) / 2., THICK + 0.004, high - low, 0.014, JOINT);
            }
        }
        // The end of the wall, clad like the panel over the opening.
        b.box_(Mat::BASE, mouth, x + s * 1.24, (f + roof) / 2., 0.16, roof - f, 0.3, PANEL);
    }
    b.box_(Mat::BASE, mouth, x, (f + HEAD + roof) / 2., 2.32, roof - f - HEAD, 0.16, PANEL);
    for o in [-0.58, 0.58] {
        b.box_(Mat::STEEL, mouth, x + o, (f + HEAD + roof) / 2., 0.014, roof - f - HEAD, 0.164, JOINT);
    }
}
