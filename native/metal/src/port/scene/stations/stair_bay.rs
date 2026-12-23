//! `src/scene/stations/stair-bay.ts`.
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;

// The broad bay in front of the stairs at Jangji: a shallow barrel with two
// rows of downlights between the wall and a beam that ends on the pier at the
// foot of the stairs. The rise, the ledges and the length are estimates from
// photographs 926, 7219 and 7223, see docs/seoul-platform-form.md.
const RISE: f64 = 0.62;
const LEDGE: f64 = 0.2;
const PARTS: usize = 10;
pub struct Bay {
    pub from: f64,
    /// The foot of the stairs.
    pub to: f64,
    pub lo: f64,
    pub hi: f64,
    /// Side of the platform edge, 1 towards larger x.
    pub s: f64,
    /// Level of the flat ceiling.
    pub h: f64,
    pub panel: Color,
}
fn arch(&Bay { lo, hi, h, .. }: &Bay) -> [ProfilePoint; PARTS + 1] {
    let l = lo + LEDGE;
    let w = hi - lo - 2. * LEDGE;
    std::array::from_fn(|i| {
        let u = i as f64 / PARTS as f64 * 2. - 1.;
        P3(l + w * (u + 1.) / 2., h + 0.05 + RISE * (1. - u * u), 0.74 + 0.24 * (1. - u * u))
    })
}
pub fn stair_bay(b: &Batch, bay: &Bay) {
    let &Bay { from, to, lo, hi, s, h, panel } = bay;
    let arch = arch(bay);
    let mut line = vec![P3(lo, h, 0.8), P3(lo + LEDGE, h, 0.8)];
    line.extend(arch);
    line.extend([P3(hi - LEDGE, h, 0.8), P3(hi, h, 0.8)]);
    b.sweep(Mat::BASE, from, to, &line, panel, 1., 3.2);
    // Both ends are closed above the level of the flat ceiling.
    for (d, k) in [(from, 1.), (to, -1.)] {
        for pair in arch.windows(2) {
            let ([x, y, ..], [u, v, ..]) = (pair[0], pair[1]);
            let p = |q: f64, w: f64| b.coord(d, q, w);
            if k > 0. {
                b.quad(Mat::BASE, p(u, v), p(u, h), p(x, h), p(x, y), panel, 1.);
            } else {
                b.quad(Mat::BASE, p(x, y), p(x, h), p(u, h), p(u, v), panel, 1.);
            }
        }
    }
    // The beam hangs a little below the panels, in line with the pier.
    let x = if s > 0. { hi } else { lo };
    let e = x + s * 0.34;
    let (l, r) = (js::min(x, e), js::max(x, e));
    b.sweep(Mat::BASE, from, to, &[P3(l, h, 0.6), P3(l, h - 0.1, 0.62), P3(r, h - 0.1, 0.62), P3(r, h, 0.6)], panel, 1., 4.2);
    let mid = (lo + hi) / 2.;
    let off = (hi - lo) * 0.2;
    let mut d = to - 1.;
    while d > from + 0.5 {
        for q in [-1., 1.] {
            let u = q * off / ((hi - lo) / 2. - LEDGE);
            let y = h + 0.05 + RISE * (1. - u * u);
            b.pole(Mat::STEEL, d, mid + q * off, y - 0.018, 0.12, 0.03, 0xb9b6ac);
            b.pole(Mat::LAMP, d, mid + q * off, y - 0.034, 0.09, 0.02, 0xffeccb);
        }
        d -= 1.7;
    }
}
