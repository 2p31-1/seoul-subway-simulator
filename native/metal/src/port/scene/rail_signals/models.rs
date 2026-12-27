//! Heads of the national railway's colour light signals and what carries them.
//!
//! Proportions come from photographs (docs/metal-parity/rail-signals.md); the
//! absolute size from one distance in a specification, est. The upright of a site is the
//! axis of its post, and `Site::x` its place across the track, also for heads that
//! hang. Bodies, hoods and caps are meshes shared by every signal, posts
//! and ladders are the shared unit shapes, as in `wayside.rs`. Beyond `NEAR` the
//! `plain` shapes of each part take over, with the same outline and colours.
use super::{Lens, Mount, Plate, Site};
use crate::course::Course;
use crate::geom::{Geometry, Shade, Vector3, v3};
use crate::js;
use crate::material::Mat;
use crate::model::Range;
use crate::scene::geometry::{Batch, PI, UNITS};
use std::cell::Cell;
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
    [d, f.flat((p.z - f.z) * f.dx - (p.x - f.x) * f.dz) * b.layout_sign(d), p.y - f.y]
}

/// No head is plain to an eye nearer than this. The plain shapes are drawn beyond any
/// section of the track that is loaded.
pub const NEAR: f64 = 25.;
const FAR: f64 = 20_000.;

/// The heads of one section of the track in two shapes. Each shape is one batch with
/// one range about the middle of the section, so heads share their draws and only one
/// of the two is seen.
pub struct Stages<'a> {
    b: &'a Batch,
    /// The full shapes and the plain ones.
    parts: [Batch; 2],
    middle: Vector3,
    /// From there to the farthest head.
    reach: Cell<f64>,
}
impl<'a> Stages<'a> {
    pub fn new(b: &'a Batch, a: f64, z: f64) -> Self {
        let part = || Batch::new(&b.course, &b.kit, "Rail signals");
        Self { b, parts: [part(), part()], middle: b.coord((a + z) / 2., 0., 0.), reach: Cell::default() }
    }
    pub fn course(&self) -> &Course {
        &self.b.course
    }
    /// Where to draw what belongs to a site: the full shape, then the plain one.
    pub fn stands(&self, site: &Site) -> [Stand<'_>; 2] {
        let s = Stand::new(self.b, site);
        let far = self.middle.distance_to(s.at([0., site.low, 0.]));
        self.reach.set(js::max(self.reach.get(), far));
        self.parts.each_ref().map(|b| Stand { b, yaw: s.yaw, foot: s.foot })
    }
    /// Draws a head with its mount and its plate, everything but the glass. `lamp` gets
    /// each lamp from the top down and from the left. `Lens::radius` is that of the
    /// glass, half of the `radius * 1.55` across in `wayside.rs`; for `Bulb::Letter`
    /// it is half the side of the square face. The glass has one shape and stays with
    /// the caller, who writes the colours of the lamps.
    pub fn draw(&self, site: &Site, lamp: &mut dyn FnMut(Lens)) {
        let [near, far] = self.stands(site);
        let shape = layout::layout(site.kind, site.mount);
        let middle = near.at([0., site.low, 0.]);
        mount::draw(&near, site, &shape);
        head::mesh(site.kind, site.mount).put(near.b, middle, near.yaw);
        mount::plain(&far, site, &shape);
        head::plain(site.kind, site.mount, mount::cap(site, &shape)).put(far.b, middle, far.yaw);
        if let Some(p) = &site.plate {
            plate::draw(&near, site, &shape, p);
            plate::plain(&far, site, &shape, p);
        }
        let (b, z) = (self.b, head::glass(shape.body));
        for l in &shape.lamps {
            let [d, x, y] = course_place(b, site.d, near.at([l.at[0], site.low + l.at[1], z]));
            let yaw = (near.yaw - b.frame(d).yaw) * b.layout_sign(d);
            lamp(Lens { d, x, y, yaw, radius: l.radius, bulb: l.bulb });
        }
    }
    /// The plate of a post below its lowest head, `last`.
    pub fn name(&self, last: &Site, plate: &Plate) {
        let (shape, [near, far]) = (layout::layout(last.kind, last.mount), self.stands(last));
        plate::draw(&near, last, &shape, plate);
        plate::plain(&far, last, &shape, plate);
    }
    /// Adds both shapes to the section.
    pub fn finish(self) {
        let border = NEAR + self.reach.get();
        for (part, [near, far]) in self.parts.into_iter().zip([[0., border], [border, FAR]]) {
            let mut model = part.finish();
            for draw in &mut model.draws {
                // Any hysteresis would leave a gap between the two.
                draw.range = Some(Range { center: self.middle, near, far, hysteresis: 0. });
            }
            self.b.append(model);
        }
    }
}
/// `Stages::draw` for a head alone.
pub fn draw(b: &Batch, site: &Site, lamp: &mut dyn FnMut(Lens)) {
    let stages = Stages::new(b, site.d, site.d);
    stages.draw(site, lamp);
    stages.finish();
}
/// The highest point of a site over the rails, for the loading gauge.
pub fn summit(site: &Site) -> f64 {
    let shape = layout::layout(site.kind, site.mount);
    let head = site.low + shape.body.edges()[2] + plate::over(site);
    let carried = if site.mount == Mount::Hung { js::max(head, site.top) } else { head };
    mount::summit(site, &shape).map_or(carried, |y| js::max(y, carried))
}
