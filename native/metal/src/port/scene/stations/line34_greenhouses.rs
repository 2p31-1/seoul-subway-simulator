//! Plastic greenhouses in the fields around Seonbawi, Seoul Racecourse Park and
//! Daegok. The common data has them as plain blocks; OpenStreetMap (ODbL) says
//! which ones they are. Section, height and the 7 m width of one span are read
//! from the photographs of the same kind of house at Banwol (41535, 41536) and
//! are estimates.
use super::town_parts::{Block, Pen, Spot, hash, length, sides};
use crate::js::{self, PI};
use crate::material::Mat;
use std::collections::HashSet;
use std::sync::LazyLock;

/// Middles in the common data, in metres.
static HOUSES: LazyLock<HashSet<(i32, i32)>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../data/line34-greenhouses.json")).unwrap());

pub(super) fn is_greenhouse(x: f64, z: f64) -> bool {
    HOUSES.contains(&(x as i32, z as i32))
}
pub(super) fn greenhouse(x: f64, z: f64) -> Option<Block> {
    is_greenhouse(x, z).then_some(Block { height: 3.4, draw: Some(hoops), ..Block::default() })
}
/// Vaults side by side along the longest wall.
fn hoops(d: &Pen, plan: &[Spot]) {
    let Some((_, a, z)) = sides(plan).max_by(|p, q| length(p.1, p.2).total_cmp(&length(q.1, q.2))) else { return };
    let l = length(a, z);
    let (c, s) = ((z[0] - a[0]) / l, (z[1] - a[1]) / l);
    // Along the vaults and across them.
    let along = |p: &Spot| p[0] * c + p[1] * s;
    let across = |p: &Spot| p[1] * c - p[0] * s;
    let (u0, u1) = (js::min_of(plan.iter().map(along)), js::max_of(plan.iter().map(along)));
    let (v0, v1) = (js::min_of(plan.iter().map(across)), js::max_of(plan.iter().map(across)));
    let n = js::max(1., js::round((v1 - v0) / 7.));
    let wide = (v1 - v0) / n;
    const STEPS: f64 = 8.;
    for k in js::range(0., n) {
        let mid = v0 + (k + 0.5) * wide;
        // A narrow gutter stays between two vaults.
        let half = js::min(wide / 2. - 0.2, 4.5);
        let at = |u: f64, i: f64| {
            let t = PI * i / STEPS;
            let v = mid - js::cos(t) * half;
            d.at([u * c - v * s, u * s + v * c], 1.1 * js::min(1., js::sin(t) * 3.) + 2.2 * js::sin(t))
        };
        let film = [0xd7dcd9, 0xc9d1cf, 0xdfe2dd][(hash([k, u0, v0]) * 3.) as usize % 3];
        for i in js::range(0., STEPS) {
            d.b.quad(Mat::PAINT, at(u0, i), at(u0, i + 1.), at(u1, i + 1.), at(u1, i), film, 1.);
        }
        for (u, turned) in [(u0, false), (u1, true)] {
            // The gable under the vault, with a door in it.
            let point = |v: f64, y: f64| d.at([u * c - v * s, u * s + v * c], y);
            let foot = point(mid, 0.);
            for i in js::range(0., STEPS) {
                let (p, q) = if turned { (at(u, i + 1.), at(u, i)) } else { (at(u, i), at(u, i + 1.)) };
                d.b.quad(Mat::PAINT, foot, q, p, p, 0xc3cbc8, 1.);
            }
            let out = if turned { 0.04 } else { -0.04 };
            let door = |v: f64, y: f64| d.at([(u + out) * c - v * s, (u + out) * s + v * c], y);
            let (e, r) = if turned { (mid + 0.8, mid - 0.8) } else { (mid - 0.8, mid + 0.8) };
            d.b.quad(Mat::PAINT, door(e, 0.), door(r, 0.), door(r, 2.1), door(e, 2.1), 0x8f9a9a, 1.);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn houses_are_found_by_their_middle() {
        assert!(HOUSES.len() > 150);
        assert!(HOUSES.iter().all(|&(x, z)| greenhouse(x as f64, z as f64).is_some()));
        assert!(!is_greenhouse(0., 0.));
    }
}
