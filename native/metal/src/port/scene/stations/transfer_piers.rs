//! `src/scene/stations/transfer-piers.ts`.
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use std::sync::{Arc, LazyLock};

// Bulgwang: a row of broad panelled piers with round corners stands before the
// wall at the end towards Yeonsinnae, where passengers change to Line 6. A dark
// glazed strip runs over their heads. Read from the photographs linked in
// docs/seoul-line34-platforms.md. Sizes and places are estimates.
pub struct PierRow {
    /// End of the platforms: 1 towards the last stop of the line, -1 the first.
    pub toward: f64,
    /// Middle of the outermost pier from the platform end.
    inset: f64,
    pitch: f64,
    count: f64,
    color: u32,
}
impl PierRow {
    /// Metres from the middle of the platform to the piers.
    pub fn middles(&self, half: f64) -> Vec<f64> {
        js::range(0., self.count).map(|i| half - self.inset - i * self.pitch).collect()
    }
}
pub fn pier_row(station: (&str, &str)) -> Option<PierRow> {
    (station == ("K3", "322")).then_some(PierRow { toward: -1., inset: 9.5, pitch: 4.3, count: 4., color: 0xd4dcb6 })
}
const LENGTH: f64 = 1.35;
const DEPTH: f64 = 0.86;
const GAP: f64 = 0.42;

/// Upright prism of 1 m around the origin with round corners.
static SHAPE: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let (r, x, z) = (0.2, DEPTH / 2., LENGTH / 2.);
    let mut s = Shape::new();
    s.move_to(-x + r, -z);
    for [u, v, t] in [[x - r, -z + r, -0.5], [x - r, z - r, 0.], [-x + r, z - r, 0.5], [-x + r, -z + r, 1.]] {
        for i in 0..=3 {
            let a = PI * (t + i as f64 / 6.);
            s.line_to(u + r * js::cos(a), v + r * js::sin(a));
        }
    }
    let options = Extrude { depth: 1., bevel_enabled: false, steps: 1, curve_segments: 1, ..Extrude::default() };
    Arc::new(ExtrudeGeometry(&s, options).rotate_x(-PI / 2.).translate(0., -0.5, 0.).bound())
});

/// `s` points from the wall to the tracks and `end` is the platform end.
#[allow(clippy::too_many_arguments)]
pub fn transfer_piers(b: &Batch, row: &PierRow, end: f64, sense: f64, wall: f64, s: f64, f: f64, top: f64) {
    let x = wall + s * (GAP + DEPTH / 2.);
    let front = wall + s * (GAP + DEPTH);
    let at = |i: f64| end - sense * (row.inset + i * row.pitch);
    for i in js::range(0., row.count) {
        let d = at(i);
        let tall = top - f;
        b.place(&SHAPE, Mat::PAINT, d, x, (f + top) / 2., 1., tall, 1., row.color);
        b.place(&SHAPE, Mat::PAINT, d, x, f + 0.06, 1.012, 0.12, 1.012, 0x1f2220);
        // Joints between the panels.
        for h in [1.02, 1.94] {
            b.place(&SHAPE, Mat::PAINT, d, x, f + h, 1.004, 0.014, 1.004, 0x6d7362);
        }
        for o in [-0.22, 0.22] {
            b.box_(Mat::PAINT, d + o, front + s * 0.002, f + tall / 2., 0.004, tall, 0.012, 0x8a917c);
        }
    }
    let (p, q) = (at(-0.45), at(row.count - 0.55));
    let (u, v) = (js::min(p, q), js::max(p, q));
    let (out, back) = (front + s * 0.03, front - s * 0.05);
    b.sweep(Mat::PAINT, u, v, &[P(out, top - 0.52), P(out, top - 0.45), P(back, top - 0.45), P(back, top - 0.52)], 0x2c2f2e, 1., 3.2);
    b.sweep(Mat::GLASS, u, v, &[P(front, top - 0.45), P(front, top)], 0x4b5450, 1., 3.2);
    for d in js::through(u, v, 1.4) {
        b.box_(Mat::PAINT, d, front, top - 0.23, 0.07, 0.46, 0.06, 0x2c2f2e);
    }
}
