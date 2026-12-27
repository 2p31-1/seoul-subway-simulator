//! Where people wait for a train along a station: beside the doors of the
//! trains that stop at the platform drawn there.
use super::rig::V3;
use crate::course::{Course, Platform};
use crate::scene::lane_station::{calls, expresses, guests, on_map};
use crate::scene::platform_access::PlatformExit;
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
/// The least room between them and the edge, and between them and the opening of a stair.
const TIGHT: f64 = 0.45;
const RAIL: f64 = 0.3;
/// From the last tread to the end of the opening, with a metre to spare.
const LANDING: f64 = 3.6;

pub struct Kerb {
    train: Arc<Course>,
    stop: usize,
    course: Arc<Course>,
    st: Platform,
    /// The train goes past.
    past: bool,
    /// The doors are those of a train that stops here, on the course of which they stand.
    local: bool,
}
impl Kerb {
    /// Nothing where the station has no platform to wait on. An express can go past
    /// platforms of the local trains where its own road has none.
    pub fn new(train: &Arc<Course>, st: &Platform) -> Option<Self> {
        // The same choice as that of the doors and signs in `Station`.
        let stand = on_map(train, st);
        let local = stand.as_ref().filter(|s| s.guest).and_then(|s| s.local());
        let past = stand.is_some_and(|s| s.passes(train, st)) || !calls(train, st) || st.absent;
        let own = |past| Self { train: train.clone(), stop: st.index, course: train.clone(), st: st.clone(), past, local: false };
        if !past {
            return Some(own(false));
        }
        // The expresses to Dongincheon have faces of their own, often nearer to
        // the train that goes past than those of the local trains.
        let mut more = vec![];
        if local.is_some() && train.line.code.starts_with("K1") {
            more = expresses(train, st);
            more.extend(guests(train, st));
            more.retain(|(c, there)| c.line.code.starts_with("K1") && calls(c, there) && there.siding.as_deref() != Some("bypass"));
        }
        let from = train.frame(st.d);
        let off = |(c, there): &(Arc<Course>, Platform)| {
            let p = c.place(there.d, c.door_side(there) * there.edge, 0.);
            // Across the road of the train: the stops need not lie side by side.
            ((p.x - from.x) * from.dz - (p.z - from.z) * from.dx).abs()
        };
        let there = local.into_iter().chain(more).filter(|(_, there)| !there.absent);
        match there.min_by(|a, b| off(a).total_cmp(&off(b))) {
            Some((course, there)) => Some(Self { course, st: there, local: true, ..own(true) }),
            None => Some(own(true)).filter(|_| !st.absent),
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
    /// face. `door` is the chainage of that door on the course of the train, and
    /// `exits` are those of the platform there.
    pub fn spot(&self, coach: usize, k: usize, door: f64, lane: f64, exits: &[PlatformExit]) -> Option<(V3, f64)> {
        let (c, st) = (&*self.course, &self.st);
        let t = &c.line.train;
        let door = if self.local {
            // Shorter trains stop here than the one that goes past.
            if coach >= t.count as usize || k >= t.doors.len() {
                return None;
            }
            c.shift(c.car(st.berth, coach as f64), -door_of(&t.doors, is_turned(coach, t.count as usize), k))
        } else {
            door
        };
        let (at, sign) = (door + lane * ASIDE, c.door_side(st));
        // An express that goes past can have the road of the local between itself
        // and them. A train that calls has the platform at its own doors, whatever
        // other road lies behind that.
        let road = if self.past && !self.local { platform_road(c, st, at) * c.layout_sign(at) } else { 0. };
        // Beside the opening of a stair there is less room.
        let mut back = BACK;
        for e in exits.iter().filter(|e| !self.local && e.steps > 0. && e.x * sign > 0.) {
            // The opening goes on over the foot of the stairs.
            let on = if e.end_d < e.d { -LANDING } else { LANDING };
            let (a, z) = ((e.d - 1.).min(e.end_d + on), (e.d + 1.).max(e.end_d + on));
            let near = e.x.abs() - e.width / 2. - st.edge;
            if (a..z).contains(&at) && near < BACK + RAIL && near + e.width > BACK - RAIL {
                back = back.min(near - RAIL);
            }
        }
        if back < TIGHT {
            return None;
        }
        let p = c.place(at, sign * (st.edge + back) + road, t.floor - 0.026);
        Some(([p.x, p.y, p.z], p.yaw - sign * (PI / 2. + lane * 0.64)))
    }
}
