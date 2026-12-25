//! Streets beside a ramp, kept off its retaining walls. Those of no width go. See scripts/seoul/cut-roads.mjs.
use super::road_network::{Edit, Road, RoadNetwork};
use crate::course::Course;
use std::collections::HashMap;
use std::sync::LazyLock;

/// Line -> both ends on the map, both ends in the model, width.
static NARROWED: LazyLock<HashMap<String, Vec<[f64; 9]>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/cut-roads.json")).expect("cut roads"));

/// Streets the map draws into the bed of a side track, the same for every line. See scripts/seoul/yard-roads.py.
static BESIDE_YARDS: LazyLock<Vec<[f64; 10]>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/yard-roads.json")).expect("yard roads"));

pub fn cut_roads(c: &Course, roads: &mut RoadNetwork) {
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
