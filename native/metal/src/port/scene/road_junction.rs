//! `src/scene/road-junction.ts`.
use super::road_grade::{Roads, Row, Rows, corrected};
use crate::js::{self, Num};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug)]
struct Arm {
    dx: f64,
    dz: f64,
    width: f64,
}
/// The roads that meet at each point of one tile. Never iterated.
#[derive(Debug, Default)]
pub struct Nodes(HashMap<(Num, Num), Vec<Arm>>);
fn nodes(source: &Rows) -> &Nodes {
    source.nodes.get_or_init(|| {
        let mut map = Nodes::default();
        for row in corrected(source).iter() {
            let [x, z, u, v, width, bridge, f, b, freeway] = row.head();
            let length = js::hypot(&[u - x, v - z]);
            if length < 1. || js::truthy(bridge) || js::truthy(freeway) || !js::truthy(f) && !js::truthy(b) {
                continue;
            }
            for sign in [1., -1.] {
                let key = if sign == 1. { (Num(x), Num(z)) } else { (Num(u), Num(v)) };
                map.0.entry(key).or_default().push(Arm { dx: sign * (u - x) / length, dz: sign * (v - z) / length, width });
            }
        }
        map
    })
}

/// Project the outside of each angled branch onto the incoming curb.
/// Check neighbouring cells before trimming any paint or sidewalk, so
/// the intersection is identical whichever tile streams first.
fn setback(roads: &Roads, x: f64, z: f64, dx: f64, dz: f64, w: f64) -> f64 {
    let (mut count, mut cut) = (0, 0.);
    let key = (Num(x), Num(z));
    let reach = w * 0.5 + if w >= 10. { 2.66 } else { 1.74 };
    for i in js::floor((x - 42.) / 250.) as i32..=js::floor((x + 42.) / 250.) as i32 {
        for j in js::floor((z - 42.) / 250.) as i32..=js::floor((z + 42.) / 250.) as i32 {
            let Some(tile) = roads.get(i, j) else { continue };
            let Some(arms) = nodes(tile).0.get(&key) else { continue };
            count += arms.len();
            for arm in arms {
                let sin = js::abs(dx * arm.dz - dz * arm.dx);
                if sin < 0.4 {
                    continue;
                }
                let cos = js::max(0., dx * arm.dx + dz * arm.dz);
                cut = js::max(cut, (arm.width * 0.5 + reach * cos) / sin);
            }
        }
    }
    if count >= 3 { cut } else { 0. }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    pub from: f64,
    pub to: f64,
}
pub fn marking_range(roads: &Roads, row: &Row) -> Range {
    let [x, z, u, v, width, bridge, _, _, freeway] = row.head();
    let length = js::hypot(&[u - x, v - z]);
    let (mut from, mut to) = (row.or(16, 0.) * 0.1, length - row.or(17, 0.) * 0.1);
    if !js::truthy(bridge) && !js::truthy(freeway) && length > 0. {
        let (dx, dz) = ((u - x) / length, (v - z) / length);
        from = js::max(from, setback(roads, x, z, dx, dz, width));
        to = js::min(to, length - setback(roads, u, v, -dx, -dz, width));
    }
    Range { from, to }
}
