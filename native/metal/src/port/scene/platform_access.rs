//! src/scene/platform-access.ts (only the list of exits so far)
use crate::course::{Course, Platform};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Absolute chainage, `c.place` lateral coordinates, rail-relative floor
/// heights. A level connection (no steps) leads into a concourse or an exit
/// passage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlatformExit {
    pub d: f64,
    pub x: f64,
    pub y: f64,
    pub end_d: f64,
    pub end_x: f64,
    pub end_y: f64,
    pub width: f64,
    pub steps: f64,
}
/// By platform index.
#[derive(Default)]
struct Paths(RwLock<HashMap<usize, Arc<Vec<PlatformExit>>>>);
pub fn platform_exits(c: &Course, st: &Platform) -> Arc<Vec<PlatformExit>> {
    c.memo.get(Paths::default).0.read().unwrap().get(&st.index).cloned().unwrap_or_default()
}
pub fn set_platform_exits(c: &Course, st: &Platform, list: Vec<PlatformExit>) {
    c.memo.get(Paths::default).0.write().unwrap().insert(st.index, Arc::new(list));
}
