//! src/scene/cheongdam.ts
use super::geometry::Batch;
use super::road_network::Road;
use crate::course::Course;
use crate::lines::{mix, smoothstep};
use crate::model::Model;

// OSM 1042090896. The six lanes swing west by Jayang station and east
// before the subway enters the south portal. Keep the road centre lines
// from seoul-streets, including their actual curves and traffic.
pub fn cheongdam_road(c: &Course, road: &Road, x: f64, z: f64, ground: f64) -> Option<f64> {
    if c.line.code != "K7" || !road.bridge || !road.freeway || road.forward != 3. || road.width != 10. {
        return None;
    }
    if x < 7350. || x > 7910. || z < 3650. || z > 5220. {
        return None;
    }
    let water = c.track.water.as_ref()?.first()?;
    let north = if c.dir == 1. { water[0] } else { water[1] };
    let d = north + c.dir * (z - c.frame(north).z) / 0.94;
    // Use an estimated vertical separation above the actual rail profile.
    // Blend the approaches back into the DEM outside the shared structure.
    let level = c.frame(d).y + 8.85;
    let blend = if z < 3950. { smoothstep(7350., 7750., x) } else { 1. - smoothstep(4780., 5220., z) };
    Some(mix(ground, level, blend))
}

pub fn cheongdam_bridge(_b: Batch, _start: f64, _end: f64) -> Model {
    todo!("cheongdam_bridge")
}
