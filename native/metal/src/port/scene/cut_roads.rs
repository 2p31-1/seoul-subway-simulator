//! Streets beside a ramp, kept off its retaining walls. Those of no width go. See scripts/seoul/cut-roads.mjs.
use super::road_network::{Edit, Road, RoadNetwork};
use crate::course::Course;
use crate::js;
use std::collections::HashMap;
use std::sync::LazyLock;

/// Line -> both ends on the map, both ends in the model, width.
static NARROWED: LazyLock<HashMap<String, Vec<[f64; 9]>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/cut-roads.json")).expect("cut roads"));

/// Streets the map draws into the bed of a side track, the same for every line. See scripts/seoul/yard-roads.py.
static BESIDE_YARDS: LazyLock<Vec<[f64; 10]>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/yard-roads.json")).expect("yard roads"));

/// Tongil-ro over the railway north of Wollong: the ends on the map, the ends in the model, width, lanes,
/// whether it is a bridge, and the lift at both ends in dm. The map calls one carriageway a bridge
/// (OSM 233362812) and lets the other, 9 m beside it, cross at the level of the rails (524380685). Both go
/// over here, side by side; that, the widths and the lifts are estimates. No photograph shows the place.
const TONGIL: [([f64; 4], [f64; 4], f64, bool, [f64; 2]); 14] = [
    ([-16682., -24790., -16688., -24760.5], [-16682., -24790., -16688., -24760.5], 14., false, [0., 8.]),
    ([-16688., -24760.5, -16688., -24727.1], [-16688., -24760.5, -16688., -24727.1], 14., false, [8., 27.]),
    ([-16688., -24727.1, -16685., -24702.], [-16688., -24727.1, -16687., -24702.], 10., false, [27., 38.]),
    ([-16685., -24702., -16681., -24668.], [-16687., -24702., -16682.5, -24668.], 10., true, [38., 38.]),
    ([-16681., -24668., -16682.2, -24654.7], [-16682.5, -24668., -16682.2, -24654.7], 10., true, [38., 38.]),
    ([-16682.2, -24654.7, -16681.7, -24628.5], [-16682.2, -24654.7, -16681.7, -24628.5], 14., false, [38., 24.]),
    ([-16681.7, -24628.5, -16678.7, -24602.5], [-16681.7, -24628.5, -16678.7, -24602.5], 17., false, [24., 9.]),
    ([-16678.7, -24602.5, -16676.5, -24576.8], [-16678.7, -24602.5, -16676.5, -24576.8], 17., false, [9., 0.]),
    ([-16663.4, -24621.4, -16667.8, -24649.2], [-16663.4, -24621.4, -16667.8, -24649.2], 14., false, [16., 38.]),
    ([-16667.8, -24649.2, -16673., -24674.], [-16667.8, -24649.2, -16673., -24674.], 10., true, [38., 38.]),
    ([-16673., -24674., -16676., -24699.], [-16673., -24674., -16676., -24699.], 10., true, [38., 38.]),
    ([-16676., -24699., -16675., -24726.8], [-16676., -24699., -16675., -24726.8], 10., true, [38., 38.]),
    ([-16675., -24726.8, -16670., -24760.4], [-16675., -24726.8, -16670., -24760.4], 14., false, [38., 11.]),
    ([-16670., -24760.4, -16664., -24789.], [-16670., -24760.4, -16664., -24789.], 14., false, [11., 0.]),
];

pub fn cut_roads(c: &Course, roads: &mut RoadNetwork) {
    for (ends, [x, z, u, v], width, bridge, lift) in TONGIL {
        let forward = js::round(width / 3.4);
        change(roads, ends, |row| Edit::Replace(Box::new(Road { x, z, u, v, width, forward, bridge, lift, ..row.clone() })));
    }
    for &[x, z, u, v, x1, z1, u1, v1, width] in NARROWED.get(&*c.line.code).into_iter().flatten() {
        change(roads, [x, z, u, v], |row| {
            if width == 0. {
                return Edit::Drop;
            }
            Edit::Replace(Box::new(Road { x: x1, z: z1, u: u1, v: v1, width, ..row.clone() }))
        });
    }
    // What the ramps of the line moved no longer matches the map and stays.
    for &[x, z, u, v, x1, z1, u1, v1, width, chain] in &*BESIDE_YARDS {
        change(roads, [x, z, u, v], |row| {
            Edit::Replace(Box::new(Road { x: x1, z: z1, u: u1, v: v1, width, chain, ..row.clone() }))
        });
    }
}
/// The first road of the map between these ends.
fn change(roads: &mut RoadNetwork, [x, z, u, v]: [f64; 4], with: impl Fn(&Road) -> Edit) {
    let cell = (((x + u) / 500.).floor() as i32, ((z + v) / 500.).floor() as i32);
    let mut found = false;
    roads.edit(cell, |row| {
        if found || (row.x, row.z, row.u, row.v) != (x, z, u, v) {
            return Edit::Keep;
        }
        found = true;
        with(row)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each half of Tongil-ro runs on without a step or a gap, and the two do not lie on each other.
    #[test]
    fn both_halves_of_tongil_ro_go_over_the_railway() {
        let halves = [&TONGIL[..8], &TONGIL[8..]];
        for half in halves {
            for pair in half.windows(2) {
                assert_eq!(pair[0].1[2..], pair[1].1[..2]);
                assert_eq!(pair[0].4[1], pair[1].4[0]);
            }
            assert!(half.iter().any(|r| r.3));
        }
        for (_, a, wide, bridge, _) in &TONGIL[..8] {
            let z = (a[1] + a[3]) / 2.;
            let Some((_, b, other, ..)) = TONGIL[8..].iter().find(|(_, b, ..)| (js::min(b[1], b[3])..js::max(b[1], b[3])).contains(&z)) else { continue };
            let x = b[0] + (b[2] - b[0]) * (z - b[1]) / (b[3] - b[1]);
            let apart = js::abs(x - (a[0] + a[2]) / 2.);
            assert!(apart > (wide + other) / 2. - if *bridge { 0.2 } else { 2.1 }, "{a:?}: {apart}");
        }
    }
}
