//! src/scene/stations/smoke-glass.ts
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;

/// Glass that holds smoke back, hung across the ceiling before the stairs: a
/// steel rail along the top and the foot, and uprights between them (photographs
/// 369, 564, 4551, 4629 and 20187). Depth and spacing are estimates.
pub fn smoke_glass(b: &Batch, d: f64, at: &dyn Fn(f64) -> f64, from: f64, to: f64, roof: f64) {
    const DEEP: f64 = 0.58;
    let span = to - from;
    let parts = js::max(2., js::round(span / 1.5));
    let x = at((from + to) / 2.);
    let steel = 0xb3b7b9;
    b.box_(Mat::GLASS, d, x, roof - DEEP / 2., span, DEEP - 0.04, 0.012, 0xc6d2d1);
    b.box_(Mat::STEEL, d, x, roof - 0.025, span, 0.05, 0.05, steel);
    b.box_(Mat::STEEL, d, x, roof - DEEP, span, 0.05, 0.05, steel);
    for i in js::range_to(0., parts) {
        b.box_(Mat::STEEL, d, at(from + 0.02 + (span - 0.04) * i / parts), roof - DEEP / 2., 0.04, DEEP - 0.05, 0.04, steel);
    }
}
