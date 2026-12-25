//! What the railings of the viaducts share: where their posts stand and how far off
//! their parts are drawn. A bar as thin as a finger is narrower than a pixel from
//! some 40 m on, so beyond that only the thick bars stay, and at last not even the posts.
use super::verge::ranged;
use super::*;
use crate::course::Course;
use crate::scene::geometry::{P, ProfilePoint};
use crate::scene::turnout::Axis;

/// Metres from the end of a piece to the camera, for bars of a few centimetres
/// and for posts and plates.
pub(super) const THIN: f64 = 60.;
pub(super) const POSTS: f64 = 200.;

/// Parts of the piece from `a` to `z` that are drawn within `reach` of it.
pub(super) fn within(b: &Batch, [a, z]: [f64; 2], line: Axis, reach: f64, build: impl FnOnce(&Batch)) {
    let mid = (a + z) / 2.;
    ranged(b, b.coord(mid, line(mid), 0.8), "Railing", [0., (z - a) / 2. + reach], build);
}
/// Every `step` metres from `a` to `z`, counted from Seoul, so that trains of
/// both directions pass the same posts.
pub(super) fn steps(c: &Course, a: f64, z: f64, step: f64) -> impl Iterator<Item = f64> {
    let from = if c.dir > 0. { 0. } else { c.length % step };
    js::range(js::ceil((a - from) / step), js::ceil((z - from) / step)).map(move |i| from + i * step)
}
/// The outline of a tube at `x` and `y`.
pub(super) fn tube(x: f64, y: f64, side: f64, r: f64) -> [ProfilePoint; 5] {
    [P(x, y - r), P(x - side * r, y), P(x, y + r), P(x + side * r, y), P(x, y - r)]
}
