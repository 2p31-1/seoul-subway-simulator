//! src/scene/openStation.ts
use super::geometry::Batch;
use super::signs::Signs;
use crate::course::{Course, Platform};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Apron {
    pub left: f64,
    pub right: f64,
    /// -1 or 1 for a railing on that side, else 0.
    pub fence: f64,
}
/// `bench(d, x, s)`
pub type Bench<'a> = &'a dyn Fn(f64, f64, f64);

/// `line` is a hex colour; `leaves` are the moving halves of the doors.
#[allow(unused_variables)]
pub fn station_doors(
    b: &Batch, labels: &Signs, positions: &[f64], edge: f64, s: f64, f: f64, width: f64, line: f64, a: f64, z: f64,
    leaves: Option<[&Batch; 2]>,
) {
    todo!()
}
#[allow(unused_variables)]
pub fn open_station(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, gap: f64, bench: Bench) {
    todo!()
}
pub fn below_concourse(_st: &Platform) -> bool {
    todo!()
}
pub fn noryangjin_aprons(_c: &Course, _st: &Platform) -> Vec<Apron> {
    todo!()
}
