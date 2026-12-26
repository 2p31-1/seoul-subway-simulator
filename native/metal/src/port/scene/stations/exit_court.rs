//! Paving round the exits of the newer extensions: the forecourt runs on to the
//! pavement of the street, and yellow studs lead from the foot of the steps to
//! the walk (44419, 44420, 29288, 18675).
use super::exit_form::Site;
use super::lot::{WALK_BLOCK, paved};
use crate::js;
use crate::material::Mat;
use crate::scene::geometry::Batch;
use crate::scene::street_finish::street_materials;
use crate::scene::exit_shape::{Shape, exit_shape};
use crate::scene::subway_entrances::{Entrance, entrances_near};
use std::cell::RefCell;
use std::collections::HashMap;

/// Distance over which the forecourt rises to the pavement of the street.
const RAMP: f64 = 1.6;
/// How far the forecourt runs beside the exit, and at most towards the street.
const BESIDE: f64 = 3.6;
const STREET: f64 = 8.;
const AHEAD: f64 = 6.2;
/// Top of a forecourt above the terrain.
pub const COURT: f64 = 0.05;

/// Whether a plant of this width would stand on such a forecourt.
pub fn court_ground(x: f64, z: f64, width: f64) -> bool {
    let margin = js::min(width * 0.35, 3.);
    entrances_near(x, z).any(|e| {
        let (dx, dz) = (x - e.x, z - e.z);
        if js::hypot(&[dx, dz]) > e.length / 2. + e.width / 2. + 14. {
            return false;
        }
        let (s, c) = js::sin_cos(e.yaw);
        let (u, v) = (dx * c - dz * s, dx * s + dz * c);
        js::abs(u) < e.width / 2. + BESIDE + margin
            && v > -e.length / 2. - AHEAD - margin
            && v < e.length / 2. + 2.4 + margin
            && matches!(exit_shape(e).shape, Shape::Lean(_))
    })
}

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
    let rise = |u: f64, v: f64| {
        if !stepped && js::abs(u) < half + 0.01 && v > front - 0.01 && v < back + 0.01 {
            return 0.;
        }
        let ground = (s.ground)(u, v) + COURT;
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
    let known = RefCell::new(HashMap::<(i32, i32), f64>::new());
    let level = |u: f64, v: f64| {
        let key = (js::round(u * 100.) as i32, js::round(v * 100.) as i32);
        if let Some(&y) = known.borrow().get(&key) {
            return y;
        }
        let y = rise(u, v);
        known.borrow_mut().insert(key, y);
        y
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
    // On the side of the road it runs on until it meets the pavement.
    let meets = js::range_to(0., 20.).map(|i| BESIDE + (STREET - BESIDE) * i / 20.).find(|d| {
        [front - 3., front, 0.].iter().any(|&v| paving(side * (half + d), v).is_finite())
    });
    let street = meets.map_or(BESIDE, |d| d + 0.6);
    let [left, right] = if side > 0. { [BESIDE, street] } else { [street, BESIDE] };
    let us = join([cuts(-half - left, -half), cuts(-half, half), cuts(half, half + right)]);
    let vs = join([cuts(front - AHEAD, front), cuts(front, back), cuts(back, back + 2.4)]);
    for u in us.windows(2) {
        for v in vs.windows(2) {
            let (cu, cv) = ((u[0] + u[1]) / 2., (v[0] + v[1]) / 2.);
            if js::abs(cu) < half && cv > front && cv < back {
                continue;
            }
            let slab = |u: [f64; 2], v: [f64; 2]| {
                let [a, c, d, f] = [(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])].map(|(u, v)| (s.point)(u, level(u, v), v));
                paved(b, WALK_BLOCK.0, [a, c, d], WALK_BLOCK.1);
                paved(b, WALK_BLOCK.0, [a, d, f], WALK_BLOCK.1);
            };
            let open = |u: [f64; 2], v: [f64; 2]| {
                let corners = [(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])];
                corners.iter().filter(|&&(u, v)| free(u, v)).count()
            };
            let (u, v) = ([u[0], u[1]], [v[0], v[1]]);
            match open(u, v) {
                0 => {}
                4 => slab(u, v),
                // Small pieces tuck under the edge of the pavement.
                _ => {
                    let part = |r: [f64; 2], i: f64| [r[0] + (r[1] - r[0]) * i / 4., r[0] + (r[1] - r[0]) * (i + 1.) / 4.];
                    for i in js::range(0., 4.) {
                        for j in js::range(0., 4.) {
                            if open(part(u, i), part(v, j)) > 0 {
                                slab(part(u, i), part(v, j));
                            }
                        }
                    }
                }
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
            // Seen from above.
            b.quad(Mat::BUMPS, at(a0, c1), at(a1, c1), at(a1, c0), at(a0, c0), 0xffeccf, 0.3);
        }
    };
    let line = foot - 0.45;
    studs([-half + 0.3, half - 0.3], [line - 0.3, line]);
    studs([-0.15, 0.15], [line - 1.8, line - 0.3]);
    let turn = [line - 2.1, line - 1.8];
    studs(if side > 0. { [-0.15, half + street - 0.2] } else { [-half - street + 0.2, 0.15] }, turn);
}
