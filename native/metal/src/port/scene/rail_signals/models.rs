//! Heads of the national railway's colour light signals and what carries them.
//!
//! Proportions come from photographs (docs/metal-parity/rail-signals.md); the
//! absolute size from one distance in a specification, est. The upright of a site is the
//! axis of its post, and `Site::x` its place across the track, also for heads that
//! hang. Bodies, hoods and caps are meshes shared by every signal, posts
//! and ladders are the shared unit shapes, as in `wayside.rs`.
use super::{Lens, Mount, Site};
use crate::geom::{Geometry, Shade, Vector3, v3};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, PI, UNITS};
use std::sync::Arc;

pub mod head;
pub mod layout;
pub mod mount;
pub mod plate;
#[cfg(test)]
mod tests;

pub use layout::{above, half, width};
pub use plate::letter;

/// The post of a site: +X to the right of the driver who reads the head, +Z
/// towards that driver, heights over the rails.
pub struct Stand<'a> {
    pub b: &'a Batch,
    pub yaw: f64,
    foot: Vector3,
}
impl<'a> Stand<'a> {
    pub fn new(b: &'a Batch, site: &Site) -> Self {
        Self { b, yaw: b.frame(site.d).yaw + turn(site), foot: b.coord(site.d, site.x, 0.) }
    }
    pub fn at(&self, [x, y, z]: [f64; 3]) -> Vector3 {
        let (s, c) = js::sin_cos(self.yaw);
        v3(self.foot.x + c * x + s * z, self.foot.y + y, self.foot.z - s * x + c * z)
    }
    pub fn shape<'c>(&self, shape: &Arc<Geometry>, key: Mat, at: [f64; 3], [w, h, l]: [f64; 3], tint: impl Into<Shade<'c>>) {
        let p = self.at(at);
        self.b.solid(shape, key, p.x, p.y, p.z, w, h, l, tint, self.yaw);
    }
    pub fn block(&self, key: Mat, at: [f64; 3], size: [f64; 3], tint: u32) {
        self.shape(&UNITS.unit_box, key, at, size, tint);
    }
}
/// Faces look back along the line at yaw 0.
fn turn(site: &Site) -> f64 {
    if site.dir < 0. { PI } else { 0. }
}
/// Distance, offset and height of a point near `d`. The body of a head is one
/// piece, so on a curve or a slope the place of its glass has to be worked out.
fn course_place(b: &Batch, near: f64, p: Vector3) -> [f64; 3] {
    let mut d = near;
    for _ in 0..3 {
        let f = b.frame(d);
        d += (p.x - f.x) * f.dx + (p.z - f.z) * f.dz;
    }
    let f = b.frame(d);
    [d, ((p.z - f.z) * f.dx - (p.x - f.x) * f.dz) * b.layout_sign(d), p.y - f.y]
}

/// Draws a head with its mount and its plate, everything but the glass. `lamp` gets
/// each lamp from the top down and from the left. `Lens::radius` is that of the
/// glass, half of the `radius * 1.55` across in `wayside.rs`; for `Bulb::Letter`
/// it is half the side of the square face.
pub fn draw(b: &Batch, site: &Site, lamp: &mut dyn FnMut(Lens)) {
    let s = Stand::new(b, site);
    let shape = layout::layout(site.kind, site.mount);
    mount::draw(&s, site, &shape);
    head::mesh(site.kind, site.mount).put(b, s.at([0., site.low, 0.]), s.yaw);
    if let Some(p) = &site.plate {
        plate::draw(&s, site, &shape, p);
    }
    let z = head::glass(shape.body);
    for l in &shape.lamps {
        let [d, x, y] = course_place(b, site.d, s.at([l.at[0], site.low + l.at[1], z]));
        let yaw = (s.yaw - b.frame(d).yaw) * b.layout_sign(d);
        lamp(Lens { d, x, y, yaw, radius: l.radius, bulb: l.bulb });
    }
}
/// The highest point of a site over the rails, for the loading gauge.
pub fn summit(site: &Site) -> f64 {
    let shape = layout::layout(site.kind, site.mount);
    let head = site.low + shape.body.edges()[2] + plate::over(site);
    let carried = if site.mount == Mount::Hung { js::max(head, site.top) } else { head };
    mount::summit(site, &shape).map_or(carried, |y| js::max(y, carried))
}
