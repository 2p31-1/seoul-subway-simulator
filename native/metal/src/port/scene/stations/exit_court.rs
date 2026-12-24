//! Paving round the exits of the newer extensions: the forecourt runs on to the
//! pavement of the street, and yellow studs lead from the foot of the steps to
//! the walk (44419, 44420, 29288, 18675).
use super::exit_form::Site;
use super::lot::{WALK_BLOCK, paved};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::street_finish::street_materials;
use crate::scene::subway_entrances::Entrance;

/// Distance over which the forecourt rises to the pavement of the street.
const RAMP: f64 = 1.6;

/// Cuts from `a` to `b`, no longer than about 1.25 m.
fn cuts(a: f64, b: f64) -> Vec<f64> {
    let n = js::max(1., js::ceil((b - a) / 1.25));
    js::range_to(0., n).map(|i| a + (b - a) * i / n).collect()
}
/// `paving` is the top of the street pavement against the floor of the exit,
/// -∞ away from it. `foot` is the edge of the lowest step, `side` the hand of
/// the road along the local u.
pub fn exit_court(b: &Batch, e: &Entrance, s: &Site, paving: &dyn Fn(f64, f64) -> f64, foot: f64, stepped: bool, side: f64) {
    street_materials(&b.kit);
    let (half, front, back) = (e.width / 2., -e.length / 2., e.length / 2.);
    let level = |u: f64, v: f64| {
        if !stepped && js::abs(u) < half + 0.01 && v > front - 0.01 && v < back + 0.01 {
            return 0.;
        }
        let ground = (s.ground)(u, v) + 0.05;
        for d in [0., 0.4, 0.8, 1.2] {
            for i in 0..8 {
                let a = js::PI / 4. * f64::from(i);
                let top = paving(u + d * js::cos(a), v + d * js::sin(a));
                if top.is_finite() && js::abs(top - ground) < 1.5 {
                    return ground + (top - 0.03 - ground) * (1. - d / RAMP);
                }
            }
        }
        ground
    };
    // The forecourt ends where the pavement of the street begins.
    let free = |u: f64, v: f64| {
        let (p, q) = (js::max(-half, js::min(half, u)), js::max(front, js::min(back, v)));
        let n = js::ceil(js::hypot(&[u - p, v - q]) / 0.4);
        js::range(0., n).all(|i| !paving(p + (u - p) * i / n, q + (v - q) * i / n).is_finite())
    };
    let join = |parts: [Vec<f64>; 3]| {
        let mut all = parts.concat();
        all.dedup_by(|a, b| js::abs(*a - *b) < 1e-6);
        all
    };
    let us = join([cuts(-half - 3.6, -half), cuts(-half, half), cuts(half, half + 3.6)]);
    let vs = join([cuts(front - 6.2, front), cuts(front, back), cuts(back, back + 2.4)]);
    for u in us.windows(2) {
        for v in vs.windows(2) {
            let (cu, cv) = ((u[0] + u[1]) / 2., (v[0] + v[1]) / 2.);
            if js::abs(cu) < half && cv > front && cv < back {
                continue;
            }
            let corners = [(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])];
            if corners.iter().all(|&(u, v)| free(u, v)) {
                let [a, c, d, f] = corners.map(|(u, v)| (s.point)(u, level(u, v), v));
                paved(b, WALK_BLOCK.0, [a, c, d], WALK_BLOCK.1);
                paved(b, WALK_BLOCK.0, [a, d, f], WALK_BLOCK.1);
            }
        }
    }
    // Studs before the steps, and the way from there to the street.
    let studs = |[u0, u1]: [f64; 2], [v0, v1]: [f64; 2]| {
        let n = js::max(1., js::ceil(js::max(u1 - u0, v1 - v0) / 0.6));
        let along = u1 - u0 > v1 - v0;
        for i in js::range(0., n) {
            let (k, m) = (i / n, (i + 1.) / n);
            let ([a0, a1], [c0, c1]) = if along {
                ([u0 + (u1 - u0) * k, u0 + (u1 - u0) * m], [v0, v1])
            } else {
                ([u0, u1], [v0 + (v1 - v0) * k, v0 + (v1 - v0) * m])
            };
            if !free(a0, c0) || !free(a1, c1) {
                continue;
            }
            let at = |u: f64, v: f64| (s.point)(u, level(u, v) + 0.02, v);
            b.quad(Mat::BUMPS, at(a0, c0), at(a1, c0), at(a1, c1), at(a0, c1), 0xffffff, 0.3);
        }
    };
    let line = foot - 0.45;
    studs([-half + 0.3, half - 0.3], [line - 0.3, line]);
    studs([-0.15, 0.15], [line - 1.8, line - 0.3]);
    let turn = [line - 2.1, line - 1.8];
    studs(if side > 0. { [-0.15, half + 3.4] } else { [-half - 3.4, 0.15] }, turn);
}
