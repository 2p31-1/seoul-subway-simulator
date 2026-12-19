//! src/scene/oksu-park.ts
use super::geometry::Batch;
use super::land::Land;
use super::road_network::Road;

// Offset each column within its cap so the path and gangway remain open.
// The deck and moving traffic still use the shared OSM road profile.
/// `a` and `c` are the levels of both ends. True when the support is drawn here.
pub fn oksu_pier(_b: &Batch, _road: &Road, _a: f64, _c: f64, _land: &dyn Land) -> bool {
    todo!("oksu_pier")
}
pub fn oksu_ramps(_b: &Batch, _land: &dyn Land, _i: f64, _j: f64) {
    todo!("oksu_ramps")
}
pub fn oksu_park(_b: &Batch, _land: &dyn Land, _i: f64, _j: f64) {
    todo!("oksu_park")
}
