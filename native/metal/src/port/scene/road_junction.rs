//! `src/scene/road-junction.ts`.
use super::road_network::{Road, RoadNetwork};
use crate::js;

/// Project the outside of each angled branch onto the incoming curb.
/// Check neighbouring cells before trimming any paint or sidewalk, so
/// the intersection is identical whichever tile streams first.
fn setback(roads: &RoadNetwork, x: f64, z: f64, dx: f64, dz: f64, w: f64) -> f64 {
    let (mut count, mut cut) = (0, 0.);
    let reach = w * 0.5 + if w >= 10. { 2.66 } else { 1.74 };
    let cell = |v: f64| (v / 250.).floor() as i32;
    for i in cell(x - 42.)..=cell(x + 42.) {
        for j in cell(z - 42.)..=cell(z + 42.) {
            for id in roads.corrected((i, j)) {
                let road = &roads[id];
                let starts = road.x == x && road.z == z;
                let ends = road.u == x && road.v == z;
                if !starts && !ends || road.bridge || road.freeway || road.forward == 0. && road.back == 0. {
                    continue;
                }
                let length = road.length();
                if length < 1. {
                    continue;
                }
                for (sign, meets) in [(1., starts), (-1., ends)] {
                    if !meets {
                        continue;
                    }
                    count += 1;
                    let (ax, az) = (sign * (road.u - road.x) / length, sign * (road.v - road.z) / length);
                    let sin = js::abs(dx * az - dz * ax);
                    if sin < 0.4 {
                        continue;
                    }
                    let cos = js::max(0., dx * ax + dz * az);
                    cut = js::max(cut, (road.width * 0.5 + reach * cos) / sin);
                }
            }
        }
    }
    if count >= 3 {
        cut
    } else {
        0.
    }
}

/// The part of a road, along its length, that is clear of the junctions at
/// both ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    pub from: f64,
    pub to: f64,
}
pub fn marking_range(roads: &RoadNetwork, road: &Road) -> Range {
    let &Road { x, z, u, v, width, .. } = road;
    let length = road.length();
    let (mut from, mut to) = (road.start * 0.1, length - road.stop * 0.1);
    if !road.bridge && !road.freeway && length > 0. {
        let (dx, dz) = ((u - x) / length, (v - z) / length);
        from = js::max(from, setback(roads, x, z, dx, dz, width));
        to = js::min(to, length - setback(roads, u, v, -dx, -dz, width));
    }
    Range { from, to }
}
