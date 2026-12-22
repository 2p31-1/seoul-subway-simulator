//! `src/scene/stations/ribbed-wall.ts`.
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;

// White wall that leans over the platform between painted steel ribs, as on
// the Line 5 platforms of Yeouido. Heights are read off a photograph against
// the name plaque. See docs/seoul-platform-form.md.
const SPRING: f64 = 2.12;
const REACH: f64 = 0.85;
const PITCH: f64 = 1.2;
const STEPS: f64 = 5.;
#[allow(clippy::too_many_arguments)]
pub fn ribbed_wall(b: &Batch, a: f64, z: f64, x: f64, s: f64, f: f64, height: f64, rib: u32) {
    let top = f + height - 0.01;
    let low = f + SPRING;
    let arch = |lift: f64| {
        js::range_to(0., STEPS).map(move |i| {
            let t = HALF * i / STEPS;
            let rise = js::sin(t);
            P3(x + s * (lift + REACH * (1. - js::cos(t))), low + (top - low) * rise - lift * rise, 1.02 - 0.24 * rise)
        })
    };
    b.sweep(Mat::PAINT, a, z, &arch(0.03).collect::<Vec<_>>(), 0xe9e8e4, 1., 3.2);
    // The rib widens where it leaves the wall.
    let post = [P3(x + s * 0.036, f + 0.12, 0.6), P3(x + s * 0.036, f + 1.2, 0.9), P3(x + s * 0.036, low, 1.02)];
    let bow: Vec<_> = arch(0.036).collect();
    for d in js::upto(a + 0.6, z, PITCH) {
        b.sweep(Mat::PAINT, d - 0.045, d + 0.045, &post, rib, 1., 3.2);
        b.sweep(Mat::PAINT, d - 0.085, d + 0.085, &bow, rib, 1., 3.2);
    }
}
