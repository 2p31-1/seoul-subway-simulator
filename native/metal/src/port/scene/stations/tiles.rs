//! src/scene/stations/tiles.ts
use crate::geom::Vector3;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;

/// Quarter-metre tile joints over a flat wall, two triangles each.
pub fn tiles(b: &Batch, at: impl Fn(f64, f64) -> Vector3, u0: f64, u1: f64, y0: f64, y1: f64) {
    let size = 0.25;
    let joint = |a: f64, c: f64, d: f64, e: f64| b.quad(Mat::BASE, at(a, c), at(d, c), at(d, e), at(a, e), 0x8d716b, 1.);
    for i in js::range(1., (u1 - u0) / size) {
        joint(u0 + i * size - 0.005, y0, u0 + i * size + 0.005, y1);
    }
    for i in js::range(1., (y1 - y0) / size) {
        joint(u0, y0 + i * size - 0.005, u1, y0 + i * size + 0.005);
    }
}
