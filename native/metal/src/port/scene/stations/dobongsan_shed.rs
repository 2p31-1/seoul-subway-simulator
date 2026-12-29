//! The folded shed of Line 7 at Dobongsan, as Line 1 sees it.
//!
//! `dobongsan.rs` builds the station along the course of Line 7, inside and
//! out. Somebody on Line 1 looks at the outside only: tiled wall, sliding
//! windows, the zigzag of dormers with diamond panes and the coloured lanterns
//! on the ridge (#5453, #27840, #19486). The axis follows the footprint of OSM
//! 201236014; the sizes are those of `dobongsan.rs`.
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::verge::verge_land;

/// Middle and half the width of the footprint, north to south. The west wall of the northern
/// places stands 0.6 m in from the outline: the eaves of the dormers reach 0.34 m past it, and
/// the outer road of Line 1 runs 2 m from the outline there (OSM 704261082).
const PLAN: [([f64; 2], f64); 6] = [
    ([6039.5, -13787.5], 9.),
    ([6042.9, -13747.6], 8.5),
    ([6051.4, -13706.], 8.6),
    ([6059.6, -13676.6], 8.8),
    ([6066.6, -13655.5], 9.3),
    ([6080.4, -13628.4], 9.),
];
const BAYS: f64 = 22.;
const LANTERNS: [u32; 5] = [0xe6b72c, 0x3fa287, 0x2f69ad, 0xc93f3d, 0xe2e4de];
const PALE: u32 = 0xe9ebe6;
const FRAME: u32 = 0xa7a298;
const SILL: f64 = 3.35;
const APEX: f64 = 6.85;
const FOLD: (f64, f64) = (2.3, 6.95);
const RIDGE: f64 = 10.02;
/// 두 끝에서 바깥벽이 안으로 꺾여 드는 길이. 바깥벽에서 4.7 m 안에 있는 북쪽 끝의 7호선 선로에서 열차 옆으로 0.2 m를 남긴다(추정).
const END: f64 = 2.9;

/// `rail` is the level of Line 7.
pub fn line7_shed(b: &Batch, rail: f64) {
    let mut marks = vec![0.];
    for w in PLAN.windows(2) {
        let last = marks[marks.len() - 1];
        marks.push(last + js::hypot(&[w[1].0[0] - w[0].0[0], w[1].0[1] - w[0].0[1]]));
    }
    let length = marks[marks.len() - 1];
    // Point and half width at a distance from the north end, eased between marks.
    let plan = |t: f64| {
        let i = (1..marks.len() - 1).find(|&i| t < marks[i]).unwrap_or(marks.len() - 1);
        let k = (t - marks[i - 1]) / (marks[i] - marks[i - 1]);
        let pick = |j: usize| PLAN[j.min(PLAN.len() - 1)];
        let (p, q, r, s) = (pick(i.saturating_sub(2)), pick(i - 1), pick(i), pick(i + 1));
        let bend = |a: f64, b: f64, c: f64, d: f64| 0.5 * (2. * b + (c - a) * k + (2. * a - 5. * b + 4. * c - d) * k * k + (3. * b - a - 3. * c + d) * k * k * k);
        ([bend(p.0[0], q.0[0], r.0[0], s.0[0]), bend(p.0[1], q.0[1], r.0[1], s.0[1])], q.1 + (r.1 - q.1) * js::max(0., js::min(1., k)))
    };
    // `u` is the distance in from the outer wall on side `k`, +1 in the west.
    let at = |t: f64, k: f64, u: f64, y: f64| {
        let ([x, z], half) = plan(js::max(0., js::min(length, t)));
        let (e, f) = (plan(js::max(0., t - 1.)).0, plan(js::min(length, t + 1.)).0);
        let n = js::hypot(&[f[0] - e[0], f[1] - e[1]]);
        let (dx, dz) = ((f[0] - e[0]) / n, (f[1] - e[1]) / n);
        let q = k * js::max(0., half - u);
        v3(x - dz * q, rail + y, z + dx * q)
    };
    let foot = |t: f64, k: f64| {
        let p = at(t, k, 0., 0.);
        let ground = verge_land(&b.course).and_then(|land| land.ground.as_ref().map(|ground| ground(p.x, p.z)));
        js::min(-1.4, ground.map_or(-4., |y| y - rail - 0.6))
    };
    let half = |t: f64| plan(t).1;
    let bay = length / BAYS;
    for i in js::range(0., BAYS) {
        let (p, q) = (i * bay, (i + 1.) * bay);
        let m = (p + q) / 2.;
        for k in [-1., 1.] {
            let wall = |low: [f64; 2], high: f64, u: f64, key: Mat, color: u32, tile: f64| {
                b.quad(key, at(p, k, u, low[0]), at(q, k, u, low[1]), at(q, k, u, high), at(p, k, u, high), color, tile);
            };
            wall([foot(p, k), foot(q, k)], -0.2, -0.1, Mat::CEMENT, 0xb9ac9d, 2.4);
            wall([-0.2; 2], 2.45, 0., Mat::BASE, 0xe3dfd2, 1.);
            wall([1.45; 2], 1.7, -0.02, Mat::PAINT, 0x2f5796, 1.);
            wall([2.45; 2], SILL - 0.1, 0.04, Mat::STEEL, 0x8fa9b4, 1.);
            wall([SILL - 0.14; 2], SILL + 0.08, -0.08, Mat::BASE, PALE, 1.);
            for j in js::range(0., 6.) {
                let t = p + bay * j / 6.;
                b.rod(Mat::BASE, at(t, k, 0., 2.45), at(t, k, 0., SILL), 0.05, 0xcfcabb, 0.1);
            }
            // Dormer: hood, crease and the triangle of diamond panes.
            let (tip, back) = (at(m, k, -0.34, APEX + 0.1), at(m, k, FOLD.0, FOLD.1));
            for (e, s) in [(p, 1.), (q, -1.)] {
                let (low, crease) = (at(e, k, -0.34, SILL + 0.06), at(e, k, FOLD.0, FOLD.1));
                b.quad(Mat::BASE, low, tip, back, back, PALE, 1.);
                b.quad(Mat::BASE, low, back, crease, crease, PALE, 1.);
                b.rod(Mat::BASE, at(e + s * 0.06, k, -0.34, SILL + 0.02), tip, 0.1, PALE, 0.3);
            }
            let (reach, base) = (bay / 2. - 0.36, SILL + 0.12);
            let pane = |t: f64, v: f64| at(m + t * reach, k, 0., base + v * (APEX - base - 0.24));
            b.quad(Mat::STEEL, pane(-1., 0.), pane(1., 0.), pane(0., 1.), pane(0., 1.), 0x7fa9cf, 1.);
            for s in [-1., 1.] {
                for j in js::range(0., 5.) {
                    let t = -1. + 2. * j / 5.;
                    b.rod(Mat::BASE, pane(s * t, 0.), pane(s * (t + 1.) / 2., (1. - t) / 2.), 0.045, FRAME, 0.11);
                }
            }
            // Roof up to the glazed ridge.
            let slot = |t: f64| half(t) - 0.78;
            let high = |u: f64, t: f64| FOLD.1 + (RIDGE - FOLD.1) * (u - FOLD.0) / (half(t) - FOLD.0);
            let (u, v) = (slot(p), slot(q));
            b.quad(Mat::BASE, at(p, k, FOLD.0, FOLD.1), at(q, k, FOLD.0, FOLD.1), at(q, k, v, high(v, q)), at(p, k, u, high(u, p)), PALE, 2.4);
            b.quad(Mat::GLASS, at(p, k, u, high(u, p)), at(q, k, v, high(v, q)), at(q, k, half(q), RIDGE), at(p, k, half(p), RIDGE), 0xdcecef, 1.);
            for j in js::range(1., 4.) {
                let r = |t: f64| FOLD.0 + (slot(t) - FOLD.0) * j / 4.;
                b.rod(Mat::BASE, at(p, k, r(p), high(r(p), p) + 0.04), at(q, k, r(q), high(r(q), q) + 0.04), 0.03, 0xc9ccc6, 0.06);
            }
        }
        // Coloured pyramid on the ridge.
        let corner = |s: f64, k: f64| at(m + s * 1.24, k, half(m) - 1.24, RIDGE - 0.52);
        let ring = [corner(-1., -1.), corner(1., -1.), corner(1., 1.), corner(-1., 1.)];
        let top = at(m, 1., half(m), RIDGE + 1.18);
        for j in 0..4 {
            b.quad(Mat::PAINT, ring[j], ring[(j + 1) % 4], top, top, LANTERNS[i as usize % LANTERNS.len()], 1.);
            b.rod(Mat::BASE, ring[j], top, 0.035, 0xd8dad4, 0.);
        }
    }
    // Open ends with raking frames; the dark inside shows behind them.
    for t in [0., length] {
        for k in [-1., 1.] {
            let h = half(t);
            b.rod(Mat::BASE, at(t, k, 0., SILL), at(t, k, FOLD.0, FOLD.1 - 0.1), 0.17, PALE, 0.3);
            b.rod(Mat::BASE, at(t, k, FOLD.0, FOLD.1 - 0.1), at(t, k, h, RIDGE - 0.1), 0.17, PALE, 0.3);
            b.rod(Mat::BASE, at(t, k, 0.3, SILL - 0.1), at(t, k, h - 0.4, RIDGE - 1.1), 0.12, PALE, 0.24);
            b.quad(Mat::CEMENT, at(t, k, 0., -1.4), at(t, k, END, -1.4), at(t, k, END, 1.1), at(t, k, 0., 1.1), 0xb9b5ad, 2.4);
            b.quad(Mat::BASE, at(t, k, 0., 1.1), at(t, k, END, 1.1), at(t, k, END, SILL), at(t, k, 0., SILL), 0xe3dfd2, 1.);
        }
    }
}
