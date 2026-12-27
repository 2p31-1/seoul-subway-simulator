//! Paving round the exits of the newer extensions: the forecourt runs on to the
//! pavement of the street, and yellow studs lead from the foot of the steps to
//! the walk (44419, 44420, 29288, 18675).
use super::exit_form::Site;
use super::lot::{WALK_BLOCK, paved};
use crate::js;
use crate::material::{Mat, WEB_LOOK};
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
/// Most exits of the Seohae Line stand on broad walks along the streets (4449, 4445,
/// 29460, 29455, 23835), those of Seonbu on a paved square among lawns (19343,
/// 27269, 27270, 27271). The streets of the map are narrower than the real ones and
/// leave them on bare ground, 5 to 20 m away. Station, exit, the side of the local
/// u that the street is on, and how far the kerb is from the middle of the exit.
/// No street of the map is near Seonbu, Dalmi and exit 5 of Choji: there the size is an
/// estimate. At Dalmi the walk ends at the red bricks before the bicycles (34278).
const WALKS: [(&str, &str, f64, f64); 32] = [
    ("소새울", "1", -1., 13.),
    ("소새울", "2", 1., 4.),
    ("소새울", "3", -1., 14.),
    ("소새울", "4", 1., 9.),
    ("시흥대야", "3", 1., 9.),
    ("신천", "1", -1., 17.),
    ("신천", "2", 1., 4.),
    ("신천", "3", 1., 20.),
    ("신천", "4", 1., 12.),
    ("신천", "5", 1., 6.),
    ("신천", "6", 1., 11.),
    ("시흥시청", "1", 1., 6.),
    ("시흥시청", "2", -1., 6.),
    ("시흥능곡", "1", 1., 11.),
    ("시흥능곡", "2", 1., 13.),
    ("시흥능곡", "3", 1., 17.),
    ("시흥능곡", "4", -1., 10.),
    ("달미", "1", -1., 8.5),
    ("선부", "1", 1., 14.),
    ("선부", "2", 1., 12.),
    ("선부", "3", 1., 12.),
    ("선부", "4", 1., 12.),
    ("선부", "5", 1., 12.),
    ("초지", "2", 1., 9.),
    ("초지", "3", 1., 14.),
    ("초지", "4", -1., 13.),
    ("초지", "5", 1., 7.),
    ("시우", "3", -1., 9.),
    ("시우", "4", 1., 8.),
    // On the walk of Yeouidaebang-ro 20-gil (23839, 23840, 24797, 24799).
    ("보라매공원", "1", -1., 5.3),
    ("보라매공원", "2", 1., 12.4),
    ("녹천", "1", -1., 2.7),
];
/// How far such a walk goes on past the forecourt, along the street, est.
const ALONG: f64 = 4.;
/// The side of the street and the way to it. See `WALKS`.
pub fn walk(e: &Entrance) -> Option<[f64; 2]> {
    let of = |w: &&(&str, &str, f64, f64)| (w.0, w.1) == (e.station, e.exit);
    WALKS.iter().find(of).filter(|_| !WEB_LOOK).map(|w| [w.2, w.3])
}
/// Top of a forecourt above the terrain.
pub const COURT: f64 = 0.05;

/// Whether a plant of this width would stand on such a forecourt.
pub fn court_ground(x: f64, z: f64, width: f64) -> bool {
    let margin = js::min(width * 0.35, 3.);
    entrances_near(x, z).any(|e| {
        let (dx, dz) = (x - e.x, z - e.z);
        if js::hypot(&[dx, dz]) > e.length / 2. + e.width / 2. + 26. {
            return false;
        }
        let (s, c) = js::sin_cos(e.yaw);
        let (u, v) = (dx * c - dz * s, dx * s + dz * c);
        let walk = walk(e);
        // On the side of the street the walk goes on up to the pavement.
        let out = walk.filter(|w| w[0] * u > 0.).map_or(BESIDE, |w| js::max(BESIDE, w[1] - e.width / 2.));
        let more = if walk.is_some() { ALONG } else { 0. };
        js::abs(u) < e.width / 2. + out + margin
            && v > -e.length / 2. - AHEAD - more - margin
            && v < e.length / 2. + 2.4 + more + margin
            && (walk.is_some() || matches!(exit_shape(e).shape, Shape::Lean(_)))
    })
}

/// Cuts from `a` to `b`, no longer than about 1.25 m.
fn cuts(a: f64, b: f64) -> Vec<f64> {
    let n = js::max(1., js::ceil((b - a) / 1.25));
    js::range_to(0., n).map(|i| a + (b - a) * i / n).collect()
}
/// `paving` is the top of the street pavement against the floor of the exit,
/// -∞ away from it. `foot` is the edge of the lowest step, `side` the hand of
/// the road along the local u. `under` is how high the floor may lie beside the
/// steps, above the ground given to it.
pub fn exit_court(b: &Batch, e: &Entrance, s: &Site, paving: &dyn Fn(f64, f64) -> f64, under: &dyn Fn(f64, f64, f64) -> f64, foot: f64, stepped: bool, side: f64) {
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
        let y = js::min(rise(u, v), under(u, v, (s.ground)(u, v) + COURT));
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
    let own = walk(e);
    let side = own.map_or(side, |w| w[0]);
    let (near, most) = own.map_or((BESIDE, STREET), |w| (0.6, js::max(BESIDE, w[1] - half) + 1.));
    let steps = js::ceil((most - near) / 0.22);
    let meets = js::range_to(0., steps).map(|i| near + (most - near) * i / steps).find(|d| {
        [front - 3., front, 0.].iter().any(|&v| paving(side * (half + d), v).is_finite())
    });
    // Without a pavement it ends short of the kerb.
    let street = meets.map_or(own.map_or(BESIDE, |w| js::max(BESIDE, w[1] - half - 0.3)), |d| d + 0.6);
    let [left, right] = if side > 0. { [BESIDE, street] } else { [street, BESIDE] };
    let more = if own.is_some() { ALONG } else { 0. };
    let us = join([cuts(-half - left, -half), cuts(-half, half), cuts(half, half + right)]);
    let vs = join([cuts(front - AHEAD - more, front), cuts(front, back), cuts(back, back + 2.4 + more)]);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::subway_entrances::entrances;

    /// Every row names one exit, and nothing is planted on its way to the street.
    #[test]
    fn the_walks_belong_to_exits() {
        if WEB_LOOK {
            return;
        }
        for (station, exit, side, kerb) in WALKS {
            let found: Vec<_> = entrances().filter(|e| (e.station, e.exit) == (station, exit)).collect();
            assert_eq!(found.len(), 1, "{station} {exit}");
            let e = found[0];
            assert!(kerb > e.width / 2. + 1., "{station} {exit}");
            let (s, c) = js::sin_cos(e.yaw);
            let u = side * (kerb - 0.5);
            assert!(court_ground(e.x + c * u, e.z - s * u, 0.), "{station} {exit}");
        }
    }
}
