//! `src/scene/daebang-platforms.ts`.
use super::open_station::Apron;
use super::way::gap_at;
use crate::course::{Course, Frame, Platform};
use crate::js;
use crate::lines::{clamp, smoothstep};

// Daebang and Singil each have three platforms. Platform 1 stands beside the
// express road for Incheon, 2 and 3 share an island between the express road
// for Yongsan and the local one for Incheon, and 4 stands beside the local
// road for Seoul (#24753, #20101, #18741, #5428). A course only builds the pair
// it runs on. The other pair is mapped scenery, and OSM draws it as little as
// 9 m away at the platform ends and 2.7 m from rail to rail. Along the
// platforms it is moved to the spacing the island needs.
struct Plan {
    /// Local road to express road across the island.
    span: f64,
    /// Width of platform 1.
    first: f64,
    /// The mapped distance, every 50 m from −250 to 250 towards Incheon.
    mapped: [f64; 11],
}
const DAEBANG: Plan = Plan { span: 12.2, first: 5.5, mapped: [4.2, 5.5, 7.7, 9.9, 11.6, 12.3, 11.2, 9.5, 8., 6.4, 5.6] };
const SINGIL: Plan = Plan { span: 15., first: 3.6, mapped: [9.2, 9.3, 11.4, 14.1, 15.2, 15., 14.3, 13.2, 10.2, 7.6, 6.6] };
const PITCH: f64 = 4.3;
const HALF: f64 = 105.;

fn plan_of(c: &Course, st: &Platform) -> Option<&'static Plan> {
    if !c.line.code.starts_with("K1") || st.absent {
        return None;
    }
    match &*st.stop.code {
        "137" => Some(&DAEBANG),
        "138" => Some(&SINGIL),
        _ => None,
    }
}
/// Local road for Incheon to express road for Yongsan, across the island.
pub fn island_span(c: &Course, st: &Platform) -> Option<f64> {
    plan_of(c, st).map(|plan| plan.span)
}
fn express(c: &Course) -> bool {
    c.track.han.as_ref().is_some_and(|han| han.road == "express")
}
// The island is to the left of the local road for Incheon and of the express
// road for Yongsan. The other two courses have it beyond the opposite road.
fn beyond(c: &Course) -> bool {
    express(c) == (c.dir == 1.)
}

pub fn daebang_aprons(c: &Course, st: &Platform) -> Option<Vec<Apron>> {
    let plan = plan_of(c, st)?;
    let (e, gap, wide) = (st.edge, gap_at(c, st.d), 5.8);
    let (own, far) = if express(c) { (plan.first, wide) } else { (wide, plan.first) };
    let list = vec![
        Apron { left: -(plan.span + PITCH + e + far), right: -(plan.span + PITCH + e), fence: -1. },
        Apron { left: e - plan.span, right: -e, fence: 0. },
        Apron { left: gap + e, right: gap + e + own, fence: 1. },
    ];
    if !beyond(c) {
        return Some(list);
    }
    Some(list.iter().rev().map(|p| Apron { left: gap - p.right, right: gap - p.left, fence: 0. - p.fence }).collect())
}

struct Spot<'a> {
    st: &'a Platform,
    plan: &'static Plan,
    t: f64,
    p: Frame,
    v: f64,
}
/// Indices of the stations with a plan.
struct Near(Vec<usize>);
fn locate(c: &Course, x: f64, z: f64, reach: f64) -> Option<Spot<'_>> {
    let near = c.memo.get(|| Near(c.stations.iter().enumerate().filter(|(_, st)| plan_of(c, st).is_some()).map(|(i, _)| i).collect()));
    for st in near.0.iter().map(|&i| &c.stations[i]) {
        if js::pow(x - st.stop.x, 2.) + js::pow(z - st.stop.y, 2.) > js::pow(reach + 140., 2.) {
            continue;
        }
        let mut d = st.d;
        let mut p = c.frame(d);
        for _ in 0..3 {
            d += (x - p.x) * p.dx + (z - p.z) * p.dz;
            p = c.frame(d);
        }
        if js::abs(d - st.d) > reach {
            continue;
        }
        let v = p.flat((z - p.z) * p.dx - (x - p.x) * p.dz);
        return Some(Spot { st, plan: plan_of(c, st).unwrap(), t: (d - st.d) * c.dir, p, v });
    }
    None
}

/// A mapped side track, moved clear of the island along the platforms.
pub fn beside_island(c: &Course, row: [f64; 4]) -> [f64; 4] {
    let s = if beyond(c) { 1. } else { -1. };
    let end = |x: f64, z: f64| {
        let Some(Spot { st, plan, t, p, v }) = locate(c, x, z, 240.) else { return [x, z] };
        let u = clamp(t / 50. + 5., 0., 10.);
        let k = js::min(9., js::floor(u));
        let n = k as usize;
        let near = plan.mapped[n] + (plan.mapped[n + 1] - plan.mapped[n]) * (u - k);
        // Rail to rail on the map, for the player's pair and for the other one.
        let (mine, other) = if express(c) { (2.8, 3.7) } else { (3.6, 2.8) };
        let q = v * s - if s > 0. { mine } else { 0. };
        if q < near - 1.6 || q > near + other + 1.9 {
            return [x, z];
        }
        let second = q > near + other / 2.;
        let target = if s > 0. { gap_at(c, st.d) } else { 0. } + plan.span + if second { PITCH } else { 0. };
        let shift = (target - v * s) * s * (1. - smoothstep(HALF + 4., 235., js::abs(t)));
        [x - shift * p.dz, z + shift * p.dx]
    };
    let ([x, z], [u, v]) = (end(row[0], row[1]), end(row[2], row[3]));
    [x, z, u, v]
}

/// On any of the three platforms, with some room for a mast.
pub fn on_island(c: &Course, x: f64, z: f64) -> bool {
    const ROOM: f64 = 0.4;
    let Some(at) = locate(c, x, z, HALF + ROOM) else { return false };
    daebang_aprons(c, at.st).unwrap().iter().any(|p| at.v > p.left - ROOM && at.v < p.right + ROOM)
}
