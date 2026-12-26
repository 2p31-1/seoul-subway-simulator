//! The pavement round the exits of underground stations.
//!
//! An exit stands on a walk that runs from the kerb of the street to a hedge or
//! a wall (20767 of Namtaeryeong, 23705 of Yangcheon Hyanggyo, 1127 of Gaerong,
//! 18999 of Beotigogae). The records place many exits some metres off the
//! street, where only a small patch was paved and the rest was lawn. Here the
//! ground between the two is paved in straight lines. How far the walk runs on
//! past the exit, and which ones have a hedge, are estimates.
use super::design_plaza::design_ground;
use super::exit_form::{exit_form, guide_blocks, steps_reach};
use super::line34_squares::square_ground;
use super::line78_town::landmark_ground;
use super::lot::{lot_ground, paved};
use super::plaza;
use crate::geom::v3;
use crate::js;
use crate::material::Mat;
use crate::scene::avenue_trees::bush;
use crate::scene::exit_shape::{Shape, exit_shape};
use crate::scene::geometry::{Batch, OnStreet, random};
use crate::scene::land::Land;
use crate::scene::street_finish::{SIDEWALK, street_materials};
use crate::scene::subway_entrances::{Entry, entrances_near, opens};

type Tile = (i32, i32);

/// The walk is paved this far at most to meet the pavement of the street. Some exits
/// that stand at the kerb lie up to 21 m from the narrower street of the map, as those
/// of Boramae Park.
const STREET: f64 = 22.;
/// How far it runs where there is no street: beside, before and behind the exit.
const BESIDE: f64 = 3.8;
const BEFORE: f64 = 7.5;
const BEHIND: f64 = 4.8;
/// Length over which it rises to the pavement of the street.
const RAMP: f64 = 1.6;
/// Over the ground: above the yards of the town, below its lanes.
const LIFT: f64 = 0.065;

/// Exits with such a walk: none for those in a wall or over the ground.
fn walks(e: &Entry) -> bool {
    !e.above && e.roof != "wall"
}
/// Leaning roofs bring `exit_court`, which ends 8 m from the exit. The walk
/// lies just under it and runs on from there.
fn courted(e: &Entry) -> bool {
    matches!(exit_shape(e).shape, Shape::Lean(_))
}

/// Whether a plant of this width would stand on the walk of an exit.
pub fn walk_ground(x: f64, z: f64, width: f64) -> bool {
    let margin = js::min(width * 0.35, 3.);
    entrances_near(x, z).any(|e| {
        let [u, v] = local(e, x, z);
        js::abs(u) < e.width / 2. + BESIDE + margin && v > -e.length / 2. - BEFORE - margin && v < e.length / 2. + BEHIND + margin && walks(e)
    })
}
fn local(e: &Entry, x: f64, z: f64) -> [f64; 2] {
    let (s, c) = js::sin_cos(e.yaw);
    let (dx, dz) = (x - e.x, z - e.z);
    [dx * c - dz * s, dx * s + dz * c]
}

/// The way from one point of an exit out to the street: how far it is paved,
/// and the top of the pavement met there.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Reach {
    far: f64,
    top: Option<f64>,
}
/// Every way of a side, each to its own end. Where most of them meet the
/// street the others run as far as those do. A street that runs off at an
/// angle is followed from one way to the next, or a strip of bare ground
/// would be left along it.
fn side(ways: &[Reach], short: f64) -> Vec<Reach> {
    /// How much farther the next way may be, about 1.3 m on: 45 degrees and the step of `way`.
    const NEXT: f64 = 1.6;
    let mut met: Vec<f64> = ways.iter().filter(|w| w.top.is_some()).map(|w| w.far).collect();
    met.sort_by(f64::total_cmp);
    let wide = if met.len() * 2 >= ways.len().max(1) { met[met.len() / 2] } else { short };
    let mut kept: Vec<bool> = ways.iter().map(|w| w.far <= js::max(wide + 2., short)).collect();
    let mut follow = |from: usize, to: usize| {
        let (a, b) = (ways[from], ways[to]);
        if kept[from] && a.top.is_some() && b.top.is_some() && js::abs(a.far - b.far) <= NEXT {
            kept[to] = true;
        }
    };
    (1..ways.len()).for_each(|i| follow(i - 1, i));
    (1..ways.len()).rev().for_each(|i| follow(i, i - 1));
    ways.iter().zip(kept).map(|(w, kept)| if kept { *w } else { Reach { far: wide, top: None } }).collect()
}
/// Cuts from `a` to `b`, no longer than about 1.3 m.
fn cuts(a: f64, b: f64) -> Vec<f64> {
    let n = js::max(1., js::ceil((b - a) / 1.3));
    js::range_to(0., n).map(|i| a + (b - a) * i / n).collect()
}
fn join(parts: [Vec<f64>; 3]) -> Vec<f64> {
    let mut all = parts.concat();
    all.dedup_by(|a, b| js::abs(*a - *b) < 1e-6);
    all
}

/// `roof` tells how high a house stands over a point, `road` whether cars drive
/// within a distance of one.
pub fn exit_walks(b: &Batch, land: &dyn Land, tile: Tile, roof: &dyn Fn(f64, f64) -> f64, road: &OnStreet) {
    let middle = |i: i32| (f64::from(i) + 0.5) * 176.;
    let here = |e: &&Entry| ((e.x / 176.).floor() as i32, (e.z / 176.).floor() as i32) == tile;
    for e in entrances_near(middle(tile.0), middle(tile.1)).filter(here) {
        let taken = lot_ground(&b.course.line.code, e.x, e.z) || square_ground(e.x, e.z, 0.) || design_ground(e.x, e.z, 0.) || landmark_ground(e.x, e.z, 0.);
        // One that stands on the pavement needs no more.
        if !walks(e) || taken || land.paving(e.x, e.z).is_finite() || !opens(land, &b.course.line.code, e) {
            continue;
        }
        walk(b, land, e, roof, road);
    }
}
fn walk(b: &Batch, land: &dyn Land, e: &Entry, roof: &dyn Fn(f64, f64) -> f64, road: &OnStreet) {
    let (s, c) = js::sin_cos(e.yaw);
    let at = |u: f64, v: f64| [e.x + c * u + s * v, e.z - s * u + c * v];
    let ground = |u: f64, v: f64| {
        let [x, z] = at(u, v);
        land.ground(x, z)
    };
    let (half, front, back) = (e.width / 2., -e.length / 2., e.length / 2.);
    let court = courted(e);
    let lift = if court { 0.04 } else { LIFT };
    // Out from a point until the pavement of a street, or the street itself.
    let way = |from: [f64; 2], out: [f64; 2]| {
        for d in js::upto(0., STREET, 0.5) {
            let [x, z] = at(from[0] + out[0] * d, from[1] + out[1] * d);
            let top = land.paving(x, z);
            if top.is_finite() {
                let low = land.ground(x, z);
                // A street on a wall or in a cutting is not walked to.
                return if (-0.4..1.).contains(&(top - low)) { Reach { far: d, top: Some(top) } } else { Reach { far: js::max(0., d - 1.5), top: None } };
            }
            if road(x, z, 0.3) {
                return Reach { far: js::max(0., d - 0.5), top: None };
            }
        }
        Reach { far: STREET, top: None }
    };
    // Straight ahead of the mouth the street counts if most of the front meets it.
    let ahead = side(&[-half, 0., half].map(|u| way([u, front], [0., -1.])), BEFORE);
    let deep = ahead.iter().map(|w| w.far).fold(BEFORE, js::max);
    let vs = join([cuts(front - deep, front), cuts(front, back), cuts(back, back + BEHIND)]);
    let beside = [-1., 1.].map(|o| side(&vs.iter().map(|v| way([o * half, *v], [o, 0.])).collect::<Vec<_>>(), BESIDE));
    let wide = |ways: &[Reach]| ways.iter().map(|w| w.far).fold(BESIDE, js::max);
    let [left, right] = [wide(&beside[0]), wide(&beside[1])];
    let us = join([cuts(-half - left, -half), cuts(-half, half), cuts(half, half + right)]);
    let before = side(&us.iter().map(|u| way([*u, front], [0., -1.])).collect::<Vec<_>>(), BEFORE);
    let behind = side(&us.iter().map(|u| way([*u, back], [0., 1.])).collect::<Vec<_>>(), BEHIND);
    // How far a corner lies inside the walk, by the nearest edge that it is
    // measured from, and the pavement it rises to.
    let spans = |i: usize, j: usize| {
        let (u, v) = (us[i], vs[j]);
        let across = if js::abs(u) > half { Some((beside[usize::from(u > 0.)][j], js::abs(u) - half)) } else { None };
        let along = if v < front { Some((before[i], front - v)) } else if v > back { Some((behind[i], v - back)) } else { None };
        [across, along]
    };
    let inside = |i: usize, j: usize| spans(i, j).into_iter().flatten().all(|(w, d)| d < w.far + 0.01);
    let height = |i: usize, j: usize| {
        let base = ground(us[i], vs[j]) + lift;
        let rise = |(w, d): (Reach, f64)| {
            let t = js::max(0., js::min(1., 1. - (w.far - d) / RAMP));
            w.top.map_or(base, |top| base + (top - 0.03 - base) * t)
        };
        spans(i, j).into_iter().flatten().map(rise).max_by(|a, b| js::abs(a - base).total_cmp(&js::abs(b - base))).unwrap_or(base)
    };
    let line = &b.course.line.code;
    let others: Vec<&Entry> = entrances_near(e.x, e.z).filter(|o| !std::ptr::eq(*o, e) && js::hypot(&[o.x - e.x, o.z - e.z]) < 40.).collect();
    // Somebody else's ground: a mouth, a street, a square, a railway.
    let shut = |u: f64, v: f64| {
        let [x, z] = at(u, v);
        road(x, z, 0.) || others.iter().any(|o| {
            let [p, q] = local(o, x, z);
            js::abs(p) < o.width / 2. + 0.02 && js::abs(q) < o.length / 2. + 0.02
        })
    };
    let closed = |u: f64, v: f64| {
        let [x, z] = at(u, v);
        land.water(x, z) || land.on_track(x, z, 1., 1., 0.) || plaza::paved(x, z, 0.) || square_ground(x, z, 0.) || lot_ground(line, x, z)
    };
    // The way to another exit stays open.
    let passed = |u: f64, v: f64| {
        let [x, z] = at(u, v);
        others.iter().any(|o| {
            let [p, q] = local(o, x, z);
            js::abs(p) < o.width / 2. + 2.4 && q > -o.length / 2. - 5. && q < o.length / 2. + 1.
        })
    };
    // The patch that `subway_entrances` lays at the mouth.
    let [a0, a1, a2, a3] = if court { [3.6, 3.6, 6.2, 2.4] } else { e.apron };
    let patch = |u: f64, v: f64| u > -half - a0 && u < half + a1 && v > front - a2 && v < back + a3;
    street_materials(&b.kit);
    // The blocks of the pavement that it runs on from.
    let [x, z] = at(0., front);
    let tone = crate::scene::props::placing::paving(v3(x, land.ground(x, z), z)).blocks;
    let mut laid = vec![false; us.len() * vs.len()];
    for i in 0..us.len() - 1 {
        for j in 0..vs.len() - 1 {
            let (cu, cv) = ((us[i] + us[i + 1]) / 2., (vs[j] + vs[j + 1]) / 2.);
            if js::abs(cu) < half && cv > front && cv < back {
                continue;
            }
            let corners = [[i, j], [i + 1, j], [i + 1, j + 1], [i, j + 1]];
            // The last row goes under the edge of the pavement.
            if !corners.iter().any(|&[i, j]| inside(i, j)) || closed(cu, cv) || corners.iter().any(|&[i, j]| shut(us[i], vs[j])) {
                continue;
            }
            let tops = corners.map(|[i, j]| height(i, j));
            if js::max_of(tops) - js::min_of(tops) > 0.6 {
                continue;
            }
            laid[i * vs.len() + j] = true;
            let bare = corners.iter().any(|&[i, j]| !patch(us[i], vs[j]));
            let open = corners.iter().any(|&[i, j]| {
                let [x, z] = at(us[i], vs[j]);
                roof(x, z) == f64::NEG_INFINITY
            });
            if !bare || !open {
                continue;
            }
            let [p, q, r, t] = [0, 1, 2, 3].map(|k| {
                let [x, z] = at(us[corners[k][0]], vs[corners[k][1]]);
                v3(x, tops[k], z)
            });
            paved(b, SIDEWALK, [p, q, r], tone);
            paved(b, SIDEWALK, [p, r, t], tone);
        }
    }
    // The slab under a point, on the two triangles of its cell.
    let slab = |u: f64, v: f64| {
        let cell = |list: &[f64], x: f64| list.windows(2).position(|w| x < w[1]).unwrap_or(list.len() - 2);
        let (i, j) = (cell(&us, u), cell(&vs, v));
        let part = |list: &[f64], i: usize, x: f64| js::max(0., js::min(1., (x - list[i]) / (list[i + 1] - list[i])));
        let (p, q) = (part(&us, i, u), part(&vs, j, v));
        let [a, b, c, d] = [height(i, j), height(i + 1, j), height(i + 1, j + 1), height(i, j + 1)];
        if p > q { a + (b - a) * p + (c - b) * q } else { a + (d - a) * q + (c - d) * p }
    };
    if !court {
        guide_way(b, land, e, &at, &way, &slab, road);
    }
    // Away from the street the walk ends at a kerb, with a hedge behind some.
    let rng = random(js::abs(e.x * 7. + e.z * 13.) + 5.);
    let green = rng.next() < 0.45;
    for (o, i) in [(-1., 0), (1., us.len() - 2)] {
        let ways = &beside[usize::from(o > 0.)];
        let edge = if o < 0. { us[0] } else { us[us.len() - 1] };
        for j in 0..vs.len() - 1 {
            let mid = (vs[j] + vs[j + 1]) / 2.;
            let [x, z] = at(edge + o * 0.5, mid);
            let end = ways[j].top.is_none() && ways[j + 1].top.is_none() && laid[i * vs.len() + j];
            if !end || land.paving(x, z).is_finite() || road(x, z, 0.6) || roof(x, z) > f64::NEG_INFINITY || closed(edge + o * 0.5, mid) || passed(edge + o * 0.5, mid) {
                continue;
            }
            let y = ground(edge, mid) + lift;
            let [p, q] = at(edge + o * 0.06, mid);
            b.block(Mat::GRANITE, p, y + 0.01, q, 0.12, 0.16, vs[j + 1] - vs[j], 0xb3b1aa, e.yaw);
            // None beside the way out itself, where a hedge would hide the sign.
            if green && mid > front - 1. {
                let n = js::max(1., js::round((vs[j + 1] - vs[j]) / 0.62));
                for k in js::range(0., n) {
                    let [p, q] = at(edge + o * 0.52, vs[j] + (vs[j + 1] - vs[j]) * (k + 0.5) / n);
                    bush(b, true, v3(p, land.ground(p, q), q), [0.86 + rng.next() * 0.14, 0.78 + rng.next() * 0.12], [rng.next(), rng.next()]);
                }
            }
        }
    }
}

/// Guide blocks from the foot of the mouth to the pavement of the street, where
/// `subway_entrances` leaves them in the middle of the walk (1127, 1125).
fn guide_way(
    b: &Batch, land: &dyn Land, e: &Entry, at: &dyn Fn(f64, f64) -> [f64; 2], way: &dyn Fn([f64; 2], [f64; 2]) -> Reach,
    slab: &dyn Fn(f64, f64) -> f64, road: &OnStreet,
) {
    let (half, front) = (e.width / 2., -e.length / 2.);
    let steps = exit_form(e).steps;
    let foot = front - if steps > 0. { steps_reach(e, steps) + 0.45 } else { e.apron[2] };
    let ahead = way([0., front], [0., -1.]);
    let beside = |o: f64, v: f64| way([o * half, v], [o, 0.]);
    // A pavement this near has its own way already.
    let near = [-1., 1.].map(|o| beside(o, front - 0.9)).into_iter().any(|w| w.top.is_some() && w.far <= 5.);
    if near || ahead.top.is_some() && ahead.far <= e.apron[2] + 6. && steps == 0. {
        return;
    }
    let turn = js::min(foot - 0.6, front - e.apron[2] - 0.15);
    // Straight on, or round one corner to the nearer side.
    let mut points = vec![[0., foot]];
    if ahead.top.is_some() {
        points.push([0., front - ahead.far - 0.9]);
    } else {
        let near = [-1., 1.].map(|o| (o, beside(o, turn))).into_iter().filter(|w| w.1.top.is_some()).min_by(|a, b| a.1.far.total_cmp(&b.1.far));
        let Some((o, w)) = near else { return };
        points.extend([[0., turn], [o * (half + w.far + 0.9), turn]]);
    }
    // On the pavement of the street it lies on that, before it on the walk.
    let level = |u: f64, v: f64| {
        let [x, z] = at(u, v);
        let top = land.paving(x, z);
        if top.is_finite() { top + 0.028 } else { slab(u, v) + 0.02 }
    };
    let last = points[points.len() - 1];
    let [ex, ez] = at(last[0], last[1]);
    if !land.paving(ex, ez).is_finite() {
        return;
    }
    for (k, leg) in points.windows(2).enumerate() {
        let ([u0, v0], [u1, v1]) = (leg[0], leg[1]);
        let long = js::hypot(&[u1 - u0, v1 - v0]);
        if long < 0.3 {
            continue;
        }
        let (du, dv) = ((u1 - u0) / long, (v1 - v0) / long);
        // The corner is a square of studs.
        let (from, to) = (if k > 0 { 0.3 } else { 0. }, if k + 2 < points.len() { long - 0.3 } else { long });
        let piece = |key: Mat, t0: f64, t1: f64, wide: f64| {
            let p = |t: f64, o: f64| {
                let (u, v) = (u0 + du * t - dv * o, v0 + dv * t + du * o);
                let [x, z] = at(u, v);
                v3(x, level(u, v), z)
            };
            guide_blocks(b, key, [p(t1, -wide), p(t1, wide), p(t0, wide), p(t0, -wide)]);
        };
        let n = js::max(1., js::ceil((to - from) / 0.9));
        for i in js::range(0., n) {
            let (t0, t1) = (from + (to - from) * i / n, from + (to - from) * (i + 1.) / n);
            let [x, z] = at(u0 + du * t1, v0 + dv * t1);
            if !road(x, z, 0.1) {
                piece(Mat::RIBS, t0, t1, 0.15);
            }
        }
        if k + 2 < points.len() {
            piece(Mat::BUMPS, long - 0.3, long + 0.3, 0.3);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_walk_runs_on_to_the_street_beside_it() {
        let met = |far: f64| Reach { far, top: Some(1.) };
        let none = Reach { far: STREET, top: None };
        // Most ways meet the street, so the one that passes a gap ends with them.
        assert_eq!(side(&[met(6.), met(6.5), none], BESIDE), [met(6.), met(6.5), Reach { far: 6.5, top: None }]);
        // One corner alone does not draw the whole walk out to it.
        assert_eq!(side(&[met(9.), none, none], BESIDE), [Reach { far: BESIDE, top: None }; 3]);
        assert_eq!(side(&[met(2.), none, none], BESIDE)[0], met(2.));
        // A street at an angle is met all along, up to the first jump.
        let skew: Vec<_> = (0..12).map(|i| met(2. + f64::from(i))).collect();
        assert_eq!(side(&skew, BESIDE), skew);
        assert_eq!(side(&[met(4.), met(4.), met(4.), met(9.)], BESIDE)[3], Reach { far: 4., top: None });
    }

    #[test]
    fn cuts_keep_the_edges_of_the_exit() {
        let all = join([cuts(-5., -1.5), cuts(-1.5, 1.5), cuts(1.5, 9.)]);
        assert!(all.contains(&-1.5) && all.contains(&1.5) && all[0] == -5. && all[all.len() - 1] == 9.);
        assert!(all.windows(2).all(|w| w[1] > w[0] && w[1] - w[0] < 1.31));
    }
}
