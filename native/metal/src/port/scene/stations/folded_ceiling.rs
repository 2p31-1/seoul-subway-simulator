//! Ceiling of folded plates at Dandaeogeori (5682, 20175): in every bay the
//! panels start with an upright triangle across the aisle and slope back up to
//! the flat soffit. Pitch and depth are read off the photographs by eye.
use crate::geom::*;
use crate::material::Mat;
use crate::scene::geometry::*;

const PITCH: f64 = 4.2;
const JOINT: u32 = 0x6f6c66;

/// `near` and `far` are the lines beside the doors and the wall, `h` the flat
/// soffit. Whoever follows the train of this platform (`s`) sees the triangles.
pub fn folded_ceiling(b: &Batch, [a, z]: [f64; 2], [near, far]: [f64; 2], h: f64, drop: f64, s: f64, panel: Color) {
    let count = ((z - a) / PITCH).floor();
    if count < 1. {
        return;
    }
    let pitch = (z - a) / count;
    let apex = near + (far - near) * 0.38;
    let mut face = panel;
    face.multiply_scalar(1.06);
    for i in 0..count as i32 {
        let first = if s > 0. { a + pitch * f64::from(i) } else { z - pitch * f64::from(i) };
        let last = first + s * (pitch - 0.02);
        let top = h - 0.004;
        let [p, q] = [near, far].map(|x| b.coord(first, x, top));
        let [u, v] = [near, far].map(|x| b.coord(last, x, top));
        let tip = b.coord(first, apex, h - drop);
        let piece = |l: Vector3, m: Vector3, n: Vector3, tone: Color| b.quad(Mat::BASE, l, m, n, n, tone, 1.);
        piece(p, tip, q, face);
        piece(p, u, tip, panel);
        piece(u, v, tip, panel);
        piece(v, q, tip, panel);
        for (from, to) in [(p, tip), (tip, q), (u, tip), (v, tip)] {
            b.rod(Mat::BASE, from, to, 0.008, JOINT, 0.);
        }
    }
}
