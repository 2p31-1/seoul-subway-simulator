//! Which stations a train on a lane (seoul/lanes.rs) shares with the trains on
//! its reference course.
use crate::course::{Course, Platform};
use crate::scene::turnout::lone_road;
use crate::seoul::eungam::approach;
use crate::seoul::lanes::Lane;
use crate::seoul::track_spacing::shared_route;
use std::sync::Arc;

/// Stations with models of their own that place the train by its direction.
/// They are still built once for each direction.
const APART: [&str; 9] = ["902", "A05", "P144-1", "161", "142", "901", "907", "139", "K138"];

/// The lane a train runs on at a station. Trains bound for the Eungam loop
/// follow one as far as Eungam.
pub fn lane_at<'a>(c: &'a Course, st: &Platform) -> Option<&'a Arc<Lane>> {
    c.track.lane.as_ref().or_else(|| approach(c, st.d)?.track.lane.as_ref())
}
/// The course of the trains on the opposite road and their platform here.
fn counterpart(c: &Course, st: &Platform) -> Option<(Arc<Course>, Platform)> {
    let other = lane_at(c, st).map(|lane| &lane.course).or(c.track.facing.as_ref().map(|f| &f.0))?;
    Some((other.clone(), other.stations[other.stations.len() - 1 - st.index].clone()))
}
/// Whether the model shows the station as the train on the lane sees it. `None`
/// where each direction has a model of its own.
fn on_lane(c: &Course, down: &Platform, up: &Platform, riding: bool) -> Option<bool> {
    let level = c.beside(if riding { up.d } else { down.d }) == 0.;
    if !level || down.absent || up.absent || APART.contains(&&*down.stop.code) {
        return None;
    }
    if [down, up].iter().any(|s| s.layout.as_deref() == Some("stacked")) {
        // One road at one platform, as at Jangam and Sinnae.
        return (shared_route(c, if riding { up.d } else { down.d }, 0.) && down.side == -up.side).then_some(false);
    }
    // The island beside a third road is modelled by the train that stops there.
    if lone_road(up) == Some(1) {
        return Some(true);
    }
    let alike = down.layout == up.layout && down.siding == up.siding && down.side == up.side && down.parallel == up.parallel;
    (alike || lone_road(down) == Some(1)).then_some(false)
}
fn shared(c: &Course, st: &Platform) -> Option<(bool, Arc<Course>, Platform)> {
    let (other, at) = counterpart(c, st)?;
    let up = lane_at(c, st).is_some();
    let on_lane = if up { on_lane(c, &at, st, true) } else { on_lane(c, st, &at, false) }?;
    Some((on_lane == up, other, at))
}
/// The course and its station that the model here is built on, where that is
/// not the train's own. It stops at the mirror image of the platform there.
pub fn on_map(c: &Course, st: &Platform) -> Option<(Arc<Course>, Platform)> {
    shared(c, st).filter(|s| !s.0).map(|(_, other, at)| (other, at))
}
/// The trains on the opposite road and their platform, where both directions
/// share the station. Their stop signs stand there for either train.
pub fn facing(c: &Course, st: &Platform) -> Option<(Arc<Course>, Platform)> {
    shared(c, st).map(|(_, other, at)| (other, at))
}
