//! Leaning rail of brushed tubes along the walls of Amsa (#28454), in place of
//! a bench. Height and length are estimates from the photograph.
use crate::js::PI;
use crate::material::Mat;
use crate::scene::geometry::*;

pub fn lean_rail_at(line: &str, code: &str) -> bool {
    (line, code) == ("K8", "810")
}
/// `s` points from the back of the bench to the wall.
pub fn lean_rail(b: &Batch, d: f64, x: f64, s: f64, f: f64) {
    let (long, bright, dull) = (2.3, 0xc6c9c9, 0xa9adad);
    // Two tubes to lean on, the one at the wall higher, and one below them.
    for (off, y, wide) in [(-0.1, 0.72, 0.07), (0.1, 0.78, 0.07), (0.1, 0.32, 0.045)] {
        b.box_(Mat::STEEL, d, x + s * off, f + y, wide, 0.05, long, bright);
    }
    for k in 0..4 {
        let at = d + (f64::from(k) / 3. - 0.5) * (long - 0.1);
        for (off, top) in [(-0.1, 0.7), (0.1, 0.76)] {
            b.box_(Mat::STEEL, at, x + s * off, f + top / 2., 0.045, top, 0.045, dull);
        }
        b.box_(Mat::STEEL, at, x, f + 0.32, 0.2, 0.04, 0.04, dull);
        b.box_(Mat::STEEL, at, x, f + 0.72, 0.2, 0.04, 0.04, dull);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 0.9, 3., 0., WHITE, -PI / 2.);
}
