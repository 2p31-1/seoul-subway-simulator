//! Streets beside a ramp, kept off its retaining walls. Those of no width go. See scripts/seoul/cut-roads.mjs.
use super::road_network::{Edit, Road, RoadNetwork};
use crate::course::Course;
use std::collections::HashMap;
use std::sync::LazyLock;

/// Line -> both ends on the map, both ends in the model, width.
static NARROWED: LazyLock<HashMap<String, Vec<[f64; 9]>>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../../../../src/seoul/cut-roads.json")).expect("cut roads"));

pub fn cut_roads(c: &Course, roads: &mut RoadNetwork) {
    for &[x, z, u, v, x1, z1, u1, v1, width] in NARROWED.get(&*c.line.code).into_iter().flatten() {
        let cell = (((x + u) / 500.).floor() as i32, ((z + v) / 500.).floor() as i32);
        let mut found = false;
        roads.edit(cell, |row| {
            if found || (row.x, row.z, row.u, row.v) != (x, z, u, v) {
                return Edit::Keep;
            }
            found = true;
            if width == 0. {
                return Edit::Drop;
            }
            Edit::Replace(Box::new(Road { x: x1, z: z1, u: u1, v: v1, width, ..row.clone() }))
        });
    }
}
