//! `src/scene/building-clearance.ts`: building footprints cut back from the
//! carriageways of the road network.
use super::hanyang_seoul::on_hanyang_hill;
use super::road_network::{Road, RoadNetwork};
use super::seoul_facades::SeoulBlock;
use crate::js;
<<<<<<< HEAD
<<<<<<< HEAD
use std::sync::Arc;
=======
>>>>>>> metal/p-city-misc
=======
>>>>>>> metal/p-world

// All polygons use the same local offsets as seoul-buildings. Keep the
// building key, floor count, shop records and apartment identity intact.
fn outline(row: &SeoulBlock) -> Vec<f64> {
    let SeoulBlock { w, l, yaw, .. } = *row;
    if let Some(ring) = &row.outline {
        return ring.clone();
    }
    let (c, s) = (js::cos(yaw * 0.001) / 2., js::sin(yaw * 0.001) / 2.);
    let (a, b, d, e) = (w * c, w * s, l * s, l * c);
    vec![-a + d, -b - e, a + d, b - e, a - d, b + e, -a - d, -b + e]
}

pub fn inside_building(row: &SeoulBlock, mut x: f64, mut z: f64) -> bool {
    let SeoulBlock { x: cx, z: cz, w, l, yaw, .. } = *row;
    x -= cx;
    z -= cz;
    if js::max(x.abs(), z.abs()) > (w + l) * 0.5 + 2. {
        return false;
    }
    let Some(ring) = &row.outline else {
        let (c, s) = (js::cos(yaw * 0.001), js::sin(yaw * 0.001));
        return (x * c + z * s).abs() <= w * 0.5 && (z * c - x * s).abs() <= l * 0.5;
    };
    let mut inside = false;
    let mut j = ring.len().wrapping_sub(2);
    for i in (0..ring.len()).step_by(2) {
        let (a, b) = (ring[i + 1], ring[j + 1]);
        if (a > z) != (b > z) && x < ring[i] + (ring[j] - ring[i]) * (z - a) / (b - a) {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn clip(p: &[f64], nx: f64, nz: f64, h: f64, single: bool) -> Vec<f64> {
    let mut out = vec![];
    let mut crossings = 0;
    let mut j = p.len().wrapping_sub(2);
    for i in (0..p.len()).step_by(2) {
        let a = nx * p[j] + nz * p[j + 1] - h;
        let b = nx * p[i] + nz * p[i + 1] - h;
        if a * b < 0. {
            // A half-plane can split a U-shaped footprint into separate wings.
            // Never join those pieces with a self-intersecting roof.
            if single {
                crossings += 1;
                if crossings > 2 {
                    return vec![];
                }
            }
            let t = a / (a - b);
            out.extend([p[j] + t * (p[i] - p[j]), p[j + 1] + t * (p[i + 1] - p[j + 1])]);
        }
        if b >= 0. {
            out.extend([p[i], p[i + 1]]);
        }
        j = i;
    }
    out
}

fn area(p: &[f64]) -> f64 {
    let mut sum = 0.;
    let mut j = p.len().wrapping_sub(2);
    for i in (0..p.len()).step_by(2) {
        sum += p[i] * p[j + 1] - p[j] * p[i + 1];
        j = i;
    }
    sum.abs() * 0.5
}

/// Test the finite carriageway first. Extending every tangent into the
/// neighbouring block would cut off houses on bends and at T-junctions.
<<<<<<< HEAD
<<<<<<< HEAD
/// A building clear of every road is returned as the same shared row.
pub fn fit_building(row: &Arc<SeoulBlock>, roads: &RoadNetwork) -> Arc<SeoulBlock> {
    let SeoulBlock { x, z, w, l, .. } = **row;
=======
/// Returns the new outline, or none for a building clear of every road.
pub fn fit_building(row: &SeoulBlock, roads: &RoadNetwork) -> Option<Vec<f64>> {
    let SeoulBlock { x, z, w, l, .. } = *row;
>>>>>>> metal/p-city-misc
=======
/// Returns the new outline, or none for a building clear of every road.
pub fn fit_building(row: &SeoulBlock, roads: &RoadNetwork) -> Option<Vec<f64>> {
    let SeoulBlock { x, z, w, l, .. } = *row;
>>>>>>> metal/p-world
    let campus = on_hanyang_hill(x, z);
    let radius = js::hypot(&[w, l]) * 0.5 + 1.;
    let reach = radius + 44.;
    let mut ring: Option<Vec<f64>> = None;
    for i in ((x - reach) / 250.).floor() as i32..=((x + reach) / 250.).floor() as i32 {
        for j in ((z - reach) / 250.).floor() as i32..=((z + reach) / 250.).floor() as i32 {
            for id in roads.corrected((i, j)) {
                let road = &roads[id];
                let &Road { x: a, z: b, u, v, width, .. } = road;
                let walk = road.forward == 0. && road.back == 0.;
                if road.bridge || walk && !(campus && road.is_campus()) {
                    continue;
                }
                // Projecting apartment stairwells reach 1.32 m beyond the facade.
                let projection = if row.kind == 1. && row.h > 18. { 1.6 } else { 0.65 };
                let edge = width * 0.5
                    + projection
                    + if campus && road.divided && !road.freeway { if width >= 10. { 2.66 } else { 1.74 } } else { 0. };
                if x + radius + edge < js::min(a, u)
                    || x - radius - edge > js::max(a, u)
                    || z + radius + edge < js::min(b, v)
                    || z - radius - edge > js::max(b, v)
                {
                    continue;
                }
                let length = js::hypot(&[u - a, v - b]);
                if length < 0.1 {
                    continue;
                }
                let (dx, dz) = ((u - a) / length, (v - b) / length);
                let from = (a - x) * dx + (b - z) * dz;
                let to = from + length;
                let lateral = (a - x) * dz - (b - z) * dx;
                let sign = if lateral < 0. { -1. } else { 1. };
                if from >= radius || to <= -radius || lateral.abs() >= radius + edge {
                    continue;
                }
                let p = ring.clone().unwrap_or_else(|| outline(row));
                let (nx, nz, h) = (-dz * sign, dx * sign, edge - lateral.abs());
                let span = clip(&clip(&p, dx, dz, from, false), -dx, -dz, -to, false);
                if span.is_empty() || area(&clip(&clip(&span, -nx, -nz, -h, false), nx, nz, h - 2. * edge, false)) < 0.01 {
                    continue;
                }
                let mut best = clip(&p, nx, nz, h, true);
                // The mapped campus steps can bisect a coarse building rectangle.
                // Keep the larger wing even if the centre lies on the other side.
                if walk {
                    let other = clip(&p, -nx, -nz, edge + lateral.abs(), true);
                    if area(&other) > area(&best) {
                        best = other;
                    }
                }
                // At a road end the short return can preserve more of the facade.
                // Adjacent pieces of the same aligned street should produce one
                // continuous wall, not a notch at every centreline sample.
                let yaw = row.yaw * 0.001;
                let along = (dx * js::cos(yaw) + dz * js::sin(yaw)).abs();
                if (from > 0. || to < 0.) && (along < 0.96 || area(&best) < area(&p) * 0.35) {
                    let end = if from > 0. {
                        clip(&p, -dx, -dz, -from + 0.1, true)
                    } else {
                        clip(&p, dx, dz, to + 0.1, true)
                    };
                    if area(&end) > area(&best) {
                        best = end;
                    }
                }
                // Avoid slivers on real covered passages and mapped podiums.
                if area(&best) >= js::max(12., w * l * 0.23) {
                    ring = Some(best);
                }
            }
        }
    }
<<<<<<< HEAD
<<<<<<< HEAD
    let Some(ring) = ring else { return row.clone() };
    Arc::new(SeoulBlock { outline: Some(ring), ..(**row).clone() })
=======
    ring
>>>>>>> metal/p-city-misc
=======
    ring
>>>>>>> metal/p-world
}
