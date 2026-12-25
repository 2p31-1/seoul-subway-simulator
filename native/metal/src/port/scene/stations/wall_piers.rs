//! Pilasters that stand off a platform wall (Euljiro 4-ga, #757): upright
//! cream ribs, and on every other one a panel of brown fret tiles. The
//! number of ribs and all depths are estimates from the photograph.
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;

pub struct Ribs {
    pub depth: f64,
    pub count: f64,
    /// Lines of the fret tiles on every other pilaster.
    pub fret: Option<u32>,
}
pub struct Stand<'a> {
    pub a: f64,
    pub z: f64,
    pub x: f64,
    pub sign: f64,
    pub low: f64,
    pub high: f64,
    pub material: Mat,
    pub tile: f64,
    pub light: &'a dyn Fn(f64) -> f64,
    pub shade: &'a dyn Fn(f64) -> f64,
}

pub fn pilaster(b: &Batch, ribs: &Ribs, s: &Stand, d: f64, width: f64, color: u32, fret: bool) {
    let (from, to) = (d - width / 2., d + width / 2.);
    if from < s.a || to > s.z {
        return;
    }
    let paint = |hex: u32, h: f64, k: f64| *Color::of(hex).multiply_scalar((s.shade)(h) * (s.light)(d) * k);
    let lifts = [s.low, (s.low + s.high) / 2., s.high];
    // A face along the wall `out` metres in front of it, and one across it.
    let front = |key: Mat, p: f64, q: f64, out: f64, [low, high]: [f64; 2], hex: u32| {
        let x = s.x + s.sign * out;
        let c = paint(hex, (low + high) / 2., 1.);
        b.quad(key, b.coord(p, x, low), b.coord(q, x, low), b.coord(q, x, high), b.coord(p, x, high), c, s.tile);
    };
    let cheek = |at: f64, near: f64, far: f64| {
        let (p, q) = (s.x + s.sign * near, s.x + s.sign * far);
        for v in lifts.windows(2) {
            let c = paint(color, (v[0] + v[1]) / 2., 0.82);
            b.quad(Mat::BASE, b.coord(at, p, v[0]), b.coord(at, q, v[0]), b.coord(at, q, v[1]), b.coord(at, p, v[1]), c, 1.);
        }
    };
    let shelf = s.depth(ribs, fret);
    if fret {
        for v in lifts.windows(2) {
            front(s.material, from, to, shelf, [v[0], v[1]], color);
        }
        cheek(from, 0., shelf);
        cheek(to, 0., shelf);
        // Squares of nested lines, broken in turn at the top and the foot.
        let line = ribs.fret.unwrap_or(color);
        let n = js::max(1., js::round((s.high - s.low) / width));
        let tall = (s.high - s.low) / n;
        for i in js::range(0., n) {
            let y = s.low + (i + 0.5) * tall;
            for (j, k) in [0.44, 0.31, 0.18, 0.05].into_iter().enumerate() {
                let (u, v, t) = (width * k, tall * k, 0.022);
                let up = if (i as usize + j) % 2 == 0 { 1. } else { -1. };
                for side in [-1., 1.] {
                    front(Mat::PAINT, d + side * u - t, d + side * u + t, shelf + 0.004, [y - v, y + v], line);
                }
                front(Mat::PAINT, d - u, d + u, shelf + 0.004, [y + up * v - t, y + up * v + t], line);
                front(Mat::PAINT, d - u, d - u * 0.35, shelf + 0.004, [y - up * v - t, y - up * v + t], line);
            }
        }
        return;
    }
    let step = width / ribs.count;
    for i in js::range(0., ribs.count) {
        let out = if i % 2. == 0. { ribs.depth } else { ribs.depth * 0.4 };
        let p = from + i * step;
        for v in lifts.windows(2) {
            front(s.material, p, p + step, out, [v[0], v[1]], color);
        }
        let before = if i == 0. { 0. } else { ribs.depth * 0.4 };
        if i % 2. == 0. {
            cheek(p, before, out);
            cheek(p + step, if i + 1. == ribs.count { 0. } else { ribs.depth * 0.4 }, out);
        } else if i + 1. == ribs.count {
            cheek(p + step, 0., out);
        }
    }
}
impl Stand<'_> {
    fn depth(&self, ribs: &Ribs, fret: bool) -> f64 {
        if fret { ribs.depth * 0.75 } else { ribs.depth }
    }
}
