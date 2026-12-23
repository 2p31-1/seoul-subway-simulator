//! `src/scene/stations/line2-rails.ts`.
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, P3};

// Upright bars under a flat handrail, the pattern on both Line 2 river
// bridges. The river shows between the bars, as in the window views
// linked in docs/seoul-line2-trackside.md. Pitch and height are estimates
// against the sleepers. Bars are single quads: at speed only their rhythm
// is visible.
#[derive(Clone, Copy)]
pub struct Pickets {
    pub from: f64,
    pub to: f64,
    pub pitch: f64,
    pub width: f64,
    pub color: u32,
    pub post: f64,
}
pub const DANGSAN_RAIL: Pickets = Pickets { from: 0.06, to: 0.98, pitch: 0.2, width: 0.055, color: 0xb7aa93, post: 2.4 };
pub const JAMSIL_RAIL: Pickets = Pickets { from: -0.3, to: 0.78, pitch: 0.24, width: 0.07, color: 0xe4e6e3, post: 2.4 };
pub const JAMSIL_OUTER: Pickets = Pickets { from: 0.74, to: 1.72, pitch: 0.24, width: 0.07, color: 0xe4e6e3, post: 3. };

pub fn pickets(b: &Batch, a: f64, z: f64, x: f64, rail: &Pickets) {
    let Pickets { from, to, pitch, width, color, post } = *rail;
    let each = |pitch: f64, draw: &dyn Fn(f64)| {
        let mut i = js::ceil(a / pitch);
        while i * pitch < z {
            draw(i * pitch);
            i += 1.;
        }
    };
    for [y, h, w] in [[to, 0.07, 0.13], [from + 0.04, 0.05, 0.06]] {
        let bar = [
            P3(x - w / 2., y - h / 2., 0.6),
            P3(x - w / 2., y + h / 2., 0.9),
            P3(x + w / 2., y + h / 2., 1.05),
            P3(x + w / 2., y - h / 2., 0.6),
            P3(x - w / 2., y - h / 2., 0.5),
        ];
        b.sweep(Mat::PAINT, a, z, &bar, color, 1., 3.);
    }
    each(pitch, &|d| {
        let e = d + width;
        b.quad(Mat::PAINT, b.coord(d, x, from), b.coord(e, x, from), b.coord(e, x, to), b.coord(d, x, to), color, 1.);
    });
    each(post, &|d| b.box_(Mat::PAINT, d, x, (from + to) / 2., 0.07, to - from, 0.07, color));
}
