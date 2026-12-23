//! src/scene/stations/cross-beam.ts
use crate::geom::Shade;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;

/// A straight member across the line from (u,y) to (v,h). `Batch::rod` turns its
/// section with the compass direction of the line, while this keeps the depth
/// upright and the thickness along the track on every heading.
#[allow(clippy::too_many_arguments)]
pub fn cross_beam<'a>(b: &Batch, key: Mat, d: f64, u: f64, y: f64, v: f64, h: f64, thick: f64, deep: f64, color: impl Into<Shade<'a>>) {
    let run = v - u;
    let rise = h - y;
    if js::abs(run) < 1e-6 && js::abs(rise) < 1e-6 {
        return;
    }
    // Keep the angle within a quarter turn so that the box is never upside down.
    let slope = if run < 0. { js::atan2(-rise, -run) } else { js::atan2(rise, run) };
    b.box_r(key, d, (u + v) / 2., (y + h) / 2., js::hypot(&[run, rise]), deep, thick, color, 0., 0., slope);
}
