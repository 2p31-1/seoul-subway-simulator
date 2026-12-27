//! Where people wait for a train along a station: beside the doors of the
//! trains that stop at the platform drawn there.
use super::rig::V3;
use crate::course::{Course, Platform};
use crate::scene::lane_station::{calls, on_map};
use crate::scene::way::platform_road;
use crate::train::fleet::{door_of, is_turned};
use std::f64::consts::PI;
use std::sync::Arc;

#[cfg(test)]
mod tests;

/// How far behind the edge they stand.
const BACK: f64 = 1.04;
/// How far beside the middle of the door.
const ASIDE: f64 = 1.03;

pub struct Kerb {
    train: Arc<Course>,
    stop: usize,
    course: Arc<Course>,
    st: Platform,
    /// The train goes past, and the doors are those of the local trains.
    past: bool,
}
impl Kerb {
    /// Nothing where the station has no platform to wait on.
    pub fn new(train: &Arc<Course>, st: &Platform) -> Option<Self> {
        if st.absent {
            return None;
        }
        // The same choice as that of the doors and signs in `Station`.
        let stand = on_map(train, st);
        let local = stand.as_ref().filter(|s| s.guest).and_then(|s| s.local());
        let past = stand.is_some_and(|s| s.passes(train, st)) || !calls(train, st);
        let own = |past| Self { train: train.clone(), stop: st.index, course: train.clone(), st: st.clone(), past };
        match local.filter(|_| past) {
            Some((_, there)) if there.absent => None,
            Some((course, there)) => Some(Self { course, st: there, ..own(true) }),
            None => Some(own(false)),
        }
    }
    /// Whether this is still the kerb of that station for that train.
    pub fn serves(&self, train: &Arc<Course>, st: &Platform) -> bool {
        Arc::ptr_eq(&self.train, train) && self.stop == st.index
    }
    /// Whether the train goes past on its way, so that nobody boards it here.
    pub fn past(&self) -> bool {
        self.past
    }
    /// Someone `lane` door halves from the middle of a door, and which way they
    /// face. `door` is the chainage of that door on the course of the train.
    pub fn spot(&self, coach: usize, k: usize, door: f64, lane: f64) -> Option<(V3, f64)> {
        let (c, st) = (&*self.course, &self.st);
        let t = &c.line.train;
        let door = if self.past {
            // Shorter trains stop here than the one that goes past.
            if coach >= t.count as usize || k >= t.doors.len() {
                return None;
            }
            c.shift(c.car(st.d, coach as f64), -door_of(&t.doors, is_turned(coach, t.count as usize), k))
        } else {
            door
        };
        let (at, sign) = (door + lane * ASIDE, c.door_side(st));
        // An express can have the road of the local between itself and them.
        let road = if self.past { 0. } else { platform_road(c, st, at) * c.layout_sign(at) };
        let p = c.place(at, sign * (st.edge + BACK) + road, t.floor - 0.026);
        Some(([p.x, p.y, p.z], p.yaw - sign * (PI / 2. + lane * 0.64)))
    }
}
