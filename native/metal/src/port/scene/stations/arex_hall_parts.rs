//! src/scene/stations/arex-hall-parts.ts
use super::arex_parts::{Shed, across, along, turn_of};
use crate::geom::Vector3;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::geom::Shade;
use crate::scene::rail_ground::rail_foot;

/// Station buildings are laid out with t along the airport-bound course and
/// q to its right, measured from the platform centre and its near rail.
/// The last number is the height.
pub type Spot = [f64; 3];
pub fn spot(s: &Shed, [t, q, y]: Spot) -> Vector3 {
    s.b.coord(along(s, t), across(s, q), y)
}
pub fn ground(s: &Shed, t: f64, q: f64) -> f64 {
    rail_foot(&s.b.course, along(s, t), across(s, q), -7.3, 0., 0.) + 0.8
}
#[allow(clippy::too_many_arguments)]
pub fn panel<'a>(s: &Shed, key: Mat, a: Spot, b: Spot, c: Spot, d: Spot, color: impl Into<Shade<'a>>) {
    tiled(s, key, [a, b, c, d], color, 1.);
}
pub fn tiled<'a>(s: &Shed, key: Mat, [a, b, c, d]: [Spot; 4], color: impl Into<Shade<'a>>, tile: f64) {
    s.b.quad(key, spot(s, a), spot(s, b), spot(s, c), spot(s, d), color, tile);
}
/// An upright box, w metres across the track and l metres along it.
#[allow(clippy::too_many_arguments)]
pub fn mass<'a>(s: &Shed, key: Mat, t: f64, q: f64, y: f64, w: f64, h: f64, l: f64, color: impl Into<Shade<'a>>) {
    s.b.box_(key, along(s, t), across(s, q), y, w, h, l, color);
}
pub fn bar(s: &Shed, a: Spot, b: Spot, r: f64, color: u32) {
    bar_in(s, Mat::PAINT, a, b, r, color);
}
pub fn bar_in(s: &Shed, key: Mat, a: Spot, b: Spot, r: f64, color: u32) {
    s.b.rod(key, spot(s, a), spot(s, b), r, color, if r < 0.13 { 2. * r } else { 0. });
}
#[allow(clippy::too_many_arguments)]
pub fn pillar(s: &Shed, key: Mat, t: f64, q: f64, low: f64, high: f64, r: f64, color: u32) {
    s.b.pole(key, along(s, t), across(s, q), (low + high) / 2., r, high - low, color);
}
/// A sheet over a grid of points, for roofs curved in both directions.
pub fn sheet(s: &Shed, key: Mat, rows: f64, columns: f64, at: impl Fn(f64, f64) -> Spot, color: u32) {
    for i in js::range(0., rows) {
        for j in js::range(0., columns) {
            panel(s, key, at(i, j), at(i, j + 1.), at(i + 1., j + 1.), at(i + 1., j), color);
        }
    }
}
/// Glazing parallel to the track with mullions and two transoms.
#[allow(clippy::too_many_arguments)]
pub fn front(s: &Shed, a: f64, z: f64, q: f64, low: f64, high: f64, pitch: f64, glass: u32, frame: u32) {
    let n = js::max(1., js::round((z - a) / pitch));
    let step = (z - a) / n;
    panel(s, Mat::GLASS, [a, q, low], [z, q, low], [z, q, high], [a, q, high], glass);
    for i in js::range_to(0., n) {
        mass(s, Mat::PAINT, a + i * step, q, (low + high) / 2., 0.1, high - low, 0.07, frame);
    }
    for y in [low + 0.05, low + (high - low) * 0.62, high - 0.05] {
        mass(s, Mat::PAINT, (a + z) / 2., q, y, 0.1, 0.08, z - a, frame);
    }
}
/// The station name on a wall that faces away from the tracks on side k.
pub fn title(s: &Shed, t: f64, q: f64, y: f64, w: f64, k: f64) {
    let side = k * turn_of(s);
    s.b.face(s.labels.exterior, along(s, t), across(s, q + k * 0.04), y, w, w * 0.2, side * HALF, WHITE, 0.);
}
