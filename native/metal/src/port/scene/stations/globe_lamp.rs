//! Round lamps on brackets at Incheon City Hall and Munhak Stadium (#29097,
//! #29110). Their size, about 28 cm, is an estimate from the posts beside them.
use crate::geom::{Geometry, SphereGeometry};
use crate::material::Mat;
use crate::scene::geometry::Batch;
use std::sync::{Arc, LazyLock};

pub static BALL: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(SphereGeometry(&[0.5, 12., 8.]).bound()));
pub fn globe(b: &Batch, d: f64, x: f64, y: f64, r: f64) {
    b.place(&BALL, Mat::LAMP, d, x, y, r * 2., r * 2., r * 2., 0xfff6e6);
}
