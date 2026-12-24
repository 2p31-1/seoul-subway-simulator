//! Which stations a train on a lane (seoul/lanes.rs) shares with the trains on
//! its reference course.
use crate::course::{Course, Platform};
use std::sync::Arc;

/// Stations with models of their own that place the train by its direction.
/// They are still built once for each direction.
const APART: [&str; 13] = ["902", "A05", "P144-1", "161", "142", "709", "G101", "G100", "648", "901", "907", "139", "K138"];

/// The reference course and its station, where the train on the lane stops at
/// the mirror image of the platform there.
pub fn on_map(c: &Course, st: &Platform) -> Option<(Arc<Course>, Platform)> {
    let lane = c.track.lane.as_ref()?;
    let map = &lane.course;
    let at = &map.stations[map.stations.len() - 1 - st.index];
    let alike = at.layout == st.layout && at.siding == st.siding && at.side == st.side && at.absent == st.absent && at.parallel == st.parallel;
    let level = c.beside(st.d) == 0. && !matches!(st.layout.as_deref(), Some("stacked"));
    (alike && level && !st.absent && !APART.contains(&&*st.stop.code)).then(|| (map.clone(), at.clone()))
}
/// The trains on the opposite road and their platform, where both directions
/// share the station. Their stop signs stand there for either train.
pub fn facing(c: &Course, st: &Platform) -> Option<(Arc<Course>, Platform)> {
    if c.track.lane.is_some() {
        return on_map(c, st);
    }
    let other = &c.track.facing.as_ref()?.0;
    let at = &other.stations[other.stations.len() - 1 - st.index];
    on_map(other, at).map(|_| (other.clone(), at.clone()))
}
