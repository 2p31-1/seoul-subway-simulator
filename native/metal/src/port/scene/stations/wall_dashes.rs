//! Short green strips scattered over the bend between wall and ceiling at
//! Nakseongdae (#24596). They all run up the wall and over with the bend. The
//! photograph shows their size and density; where each one sits is made up.
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;

/// Middle along the wall, foot above the start of the bend, length.
const STRIPS: [[f64; 3]; 22] = [
    [0.2, 0.52, 0.24],
    [0.55, -0.34, 0.3],
    [0.8, 0.94, 0.16],
    [1.2, 0.18, 0.3],
    [1.5, 0.7, 0.22],
    [1.75, -0.1, 0.24],
    [2.15, 1.08, 0.2],
    [2.4, 0.4, 0.26],
    [2.8, -0.52, 0.28],
    [3.0, 0.82, 0.18],
    [3.35, 0.06, 0.32],
    [3.7, 0.56, 0.2],
    [3.95, 1.12, 0.16],
    [4.3, -0.22, 0.26],
    [4.55, 0.3, 0.24],
    [4.9, 0.9, 0.24],
    [5.25, 0.5, 0.16],
    [5.5, -0.42, 0.3],
    [5.85, 0.12, 0.22],
    [6.1, 0.74, 0.28],
    [6.5, 1.02, 0.18],
    [6.85, 0.26, 0.3],
];

pub struct Bend<'a> {
    pub a: f64,
    pub z: f64,
    pub centre: f64,
    pub dir: f64,
    pub face: f64,
    pub sign: f64,
    pub top: f64,
    pub light: &'a dyn Fn(f64) -> f64,
    pub shade: &'a dyn Fn(f64) -> f64,
}

pub fn dashes(b: &Batch, w: &Bend, radius: f64, every: f64, width: f64, color: u32) {
    let &Bend { a, z, centre, dir, face, sign, top, light, shade } = w;
    let foot = top - radius;
    let r = radius - 0.004;
    // A point of the profile, `t` metres up from the start of the bend.
    let at = |t: f64| {
        let u = js::min(js::max(t, 0.) / radius, HALF);
        let h = foot + js::min(t, 0.) + r * js::sin(u);
        P3(face + sign * (radius - r * js::cos(u)), h, shade(h))
    };
    let lum = |d: f64, _: f64, _: f64| light(d);
    let n = js::ceil((z - a) / every) + 1.;
    for i in js::through(-n, n, 1.) {
        for [o, from, long] in STRIPS {
            let d = centre + (i * every + o * every / 7.2) * dir;
            if d - width < a || d + width > z {
                continue;
            }
            let points: Vec<_> = (0..=4).map(|k| at(from + long * k as f64 / 4.)).collect();
            let sweep = Sweep { lum: Some(&lum), uv_origin: 0., ..Default::default() };
            b.sweep_with(Mat::PAINT, d - width / 2., d + width / 2., &points, color, 1., 3.2, sweep);
        }
    }
}
