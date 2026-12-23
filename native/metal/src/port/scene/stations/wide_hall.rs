//! `src/scene/stations/wide-hall.ts`.
use super::platform_form::Form;
use super::transfer_stairs::{Look, Pit, opening_at, transfer_stairs};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::{Batch, tint};

/// A stretch of a side platform where the wall lies much further back, with
/// heavy square posts and stairs down to a line that crosses underneath. At
/// Cheonho Line 5 crosses 58 m from the middle of the platform, at the end
/// towards Amsa. Sizes are estimates, see docs/seoul-platform-form.md.
#[derive(Clone, Copy, Debug)]
pub struct WideHall {
    pub sign: f64,
    pub from: f64,
    pub to: f64,
    /// Lateral offsets of the platform edge, the usual wall and the rear wall.
    pub edge: f64,
    pub wall: f64,
    pub rear: f64,
    /// Sense along the course in which the end of the platform lies.
    pub toward: f64,
}
/// The hall behind the wall at x, if this wall has one.
pub fn hall_at(form: Option<&Form>, d: f64, x: f64, sign: f64, dir: Option<f64>) -> Option<WideHall> {
    let form = form?;
    let ([platform, end, near, far, depth], width, dir) = (form.hall?, form.width?, dir?);
    if (if platform == dir { 1. } else { -1. }) != sign {
        return None;
    }
    let toward = dir * end;
    let edge = x + sign * width;
    let u = d + toward * near;
    let v = d + toward * far;
    Some(WideHall { sign, from: js::min(u, v), to: js::max(u, v), edge, wall: x, rear: edge - sign * depth, toward })
}
const POST: f64 = 1.9;
const SPAN: f64 = 2.7;
/// Centres [distance, side] of the square posts, a pair of rows with three in each.
pub fn hall_posts(h: &WideHall) -> impl Iterator<Item = [f64; 2]> + use<> {
    let &WideHall { from, to, edge, sign, .. } = h;
    let mid = (from + to) / 2.;
    [-9.5, 0., 9.5].into_iter().flat_map(move |o| [4., 10.6].map(|t| [mid + o, edge - sign * t]))
}
/// Half the width of these posts.
pub const POST_RADIUS: f64 = POST / 2.;
/// Opening of the stairs, along the rear wall towards the end.
pub fn hall_opening(h: &WideHall) -> Pit {
    let top = (h.from + h.to) / 2. - h.toward * 3.2;
    opening_at(top, h.toward, SPAN, h.rear + h.sign * (SPAN / 2. + 0.35))
}
/// Paving around the opening, laid by the caller to match the platform.
pub fn hall_floor(h: &WideHall, lay: impl Fn(f64, f64, f64, f64)) {
    let o = hall_opening(h);
    let strip = |a: f64, z: f64, u: f64, v: f64| lay(a, z, js::min(u, v), js::max(u, v));
    let front = o.x + h.sign * o.half;
    strip(h.from, h.to, h.wall, front);
    strip(h.from, o.from, front, h.rear);
    strip(o.to, h.to, front, h.rear);
    strip(o.from, o.to, o.x - h.sign * o.half, h.rear);
}
pub struct HallFinish<'a> {
    pub f: f64,
    pub y: f64,
    pub top: f64,
    pub wall: Mat,
    pub tile: f64,
    pub color: u32,
    /// Height, size and colour of each strip.
    pub bands: &'a [(f64, f64, u32)],
    pub post_color: u32,
    pub base: u32,
    pub board: Mat,
}
pub fn wide_hall(b: &Batch, h: &WideHall, o: &HallFinish) {
    let &HallFinish { f, top, .. } = o;
    let &WideHall { rear, wall, .. } = h;
    // Short walls close both ends of the hall and carry the band on.
    for (d, s) in [(h.from, 1.), (h.to, -1.)] {
        let [u, v] = if (rear < wall) == (s < 0.) { [rear, wall] } else { [wall, rear] };
        let quad = |key: Mat, at: f64, lo: f64, hi: f64, color: u32, k: f64, tile: f64| {
            let p = |x: f64, h: f64| b.coord(at, x, h);
            b.quad(key, p(u, hi), p(u, lo), p(v, lo), p(v, hi), tint(color, k), tile);
        };
        for (lo, hi, k) in [(f - 0.1, 1.9, 0.7), (1.9, top, 0.95)] {
            quad(o.wall, d, lo, hi, o.color, k, o.tile);
        }
        for &(height, size, color) in o.bands {
            if height < top {
                let k = if height > f + 0.2 { 0.647 } else { 0.4 };
                quad(Mat::STRIP, d + s * 0.022, height - size / 2., height + size / 2., color, k, 1.);
            }
        }
    }
    // Enamelled panels on heavy square posts.
    for [d, x] in hall_posts(h) {
        let w = POST_RADIUS * 2.;
        let tall = o.y - f;
        b.box_(Mat::BASE, d, x, f + tall / 2., w, tall, w, o.post_color);
        b.box_(Mat::STEEL, d, x, f + 0.07, w + 0.02, 0.14, w + 0.02, o.base);
        for k in [0.3, 0.55, 0.8] {
            b.box_(Mat::STEEL, d, x, f + tall * k, w + 0.006, 0.012, w + 0.006, 0x77767a);
        }
    }
    let look = Look { wall: o.wall, tile: o.tile, color: o.color, glass: Some(0x7fb79c), bare: 0. };
    transfer_stairs(b, &hall_opening(h), f, o.y, Some(o.board), look);
}
