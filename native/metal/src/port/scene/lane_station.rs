//! Which stations a train on a lane (seoul/lanes.rs) shares with the trains on
//! its reference course.
use crate::course::{Course, Platform};
use crate::seoul::trunk::Home;
use std::sync::Arc;

/// Stations with models of their own that place the train by its direction.
/// They are still built once for each direction.
const APART: [&str; 13] = ["902", "A05", "P144-1", "161", "142", "709", "G101", "G100", "648", "901", "907", "139", "K138"];

/// Where a station is built, and the platform there of the train on that course.
/// A lane has the mirror image of the platform on its reference course. A line
/// that runs over the rails of another has the same one as that line.
#[derive(Clone, Debug)]
pub struct Stand {
    pub home: Home,
    pub st: Platform,
}
pub fn on_map(c: &Arc<Course>, st: &Platform) -> Option<Stand> {
    let mut here = Stand { home: Home::own(c), st: st.clone() };
    while let Some(next) = step(&here, st.d) {
        here = next;
    }
    (!Arc::ptr_eq(&here.home.course, c)).then_some(here)
}
fn step(from: &Stand, d: f64) -> Option<Stand> {
    let Stand { home, st } = from;
    let (c, lane) = (&home.course, home.course.track.lane.is_some());
    let next = if lane { home.to_reference() } else { home.to_trunk(d) }?;
    let there = next.reference(d);
    let at = next.course.stations.iter().find(|s| (s.d - there).abs() < 0.5)?;
    let alike = at.layout == st.layout && at.siding == st.siding && at.side == st.side && at.absent == st.absent && at.parallel == st.parallel;
    let level = !lane || c.beside(st.d) == 0. && !matches!(st.layout.as_deref(), Some("stacked"));
    let st = at.clone();
    (alike && level && !st.absent && !APART.contains(&&*st.stop.code)).then_some(Stand { home: next, st })
}
/// The trains on the opposite road and their platform, where both directions
/// share the station. Their stop signs stand there for either train.
pub fn facing(c: &Arc<Course>, st: &Platform) -> Option<(Arc<Course>, Platform)> {
    let shared = on_map(c, st);
    if let Some(stand) = shared.as_ref().filter(|s| s.home.mirrored()) {
        return Some((stand.home.course.clone(), stand.st.clone()));
    }
    let (c, st) = shared.as_ref().map_or((c, st), |s| (&s.home.course, &s.st));
    // A trunk that others run over against its own direction is itself a lane.
    let other = match &c.track.lane {
        Some(lane) => &lane.course,
        None => &c.track.facing.as_ref()?.0,
    };
    let at = &other.stations[other.stations.len() - 1 - st.index];
    if c.track.lane.is_none() {
        on_map(other, at)?;
    }
    Some((other.clone(), at.clone()))
}
