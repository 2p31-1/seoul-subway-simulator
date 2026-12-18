//! src/train/light-rail-interior.ts (signatures only, nothing is drawn yet)
use super::{fleet::TrainSpec, geometry::CoachMesh, shell::CarSpace};

pub fn light_rail_door(_m: &CoachMesh, _f: &TrainSpec, _side: f64, _z: f64) {}
pub fn light_rail_ends(_m: &CoachMesh, _f: &TrainSpec, _g: &CarSpace, _reverse: bool) {}
