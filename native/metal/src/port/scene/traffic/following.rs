//! Same-direction trains when the player has no booked slot.
use super::*;
use crate::seoul::intercity_schedule::IntercityMotion;
use crate::seoul::service::{Counterpart, Runs, actual, motion::Limits};
use std::collections::HashSet;

#[derive(Default)]
pub struct FreeDay {
    pub(super) against: Vec<SignalTrain>,
    pub(super) branches: continuation::Branches,
    same_branches: continuation::Branches,
    same: Vec<SignalTrain>,
    second: Vec<bool>,
}

/// Look up the original run, not the label of the corridor onto which it was projected.
/// A cropped first call with an arrival is not an originating service.
pub(super) fn second_road(c: &Course, runs: &Runs, trains: &[SignalTrain]) -> Vec<bool> {
    if c.dir < 0. || !c.line.shared || !matches!(c.line.code.as_str(), "K1" | "K1S" | "K1D") {
        return vec![];
    }
    let Some(index) = c.line.stops.iter().position(|s| s.code == "119") else { return vec![] };
    let second: HashSet<&str> = runs
        .iter()
        .filter(|r| r.dir > 0. && (r.key == "K1D" || r.key == "K1S" && r.calls.first().is_some_and(|a| a.arr == 0. && a.station == index as f64)))
        .map(|r| r.number.as_str())
        .collect();
    trains.iter().map(|t| second.contains(t.number.as_str())).collect()
}

/// The last frame, kept in course metres and m/s for the paused map. No new clock read.
pub(super) struct Observed {
    pub(super) id: usize,
    pub(super) reverse: bool,
    pub(super) retained: bool,
    at: f64,
    speed: f64,
}
impl Observed {
    pub(super) fn new(id: usize, reverse: bool, t: Counterpart) -> Self {
        Self { id, reverse, at: t.at, speed: t.v, retained: false }
    }
    pub(super) fn retained(id: usize, reverse: bool, t: Counterpart) -> Self {
        Self { retained: true, ..Self::new(id, reverse, t) }
    }
}

/// The free driver is absent from the timetable. A follower already on
/// screen must brake *before* reaching the occupied interval. Keep one
/// driver-facing rear slot and its own delayed timetable, never a second
/// copy of the unimpeded train on the map.
#[derive(Clone, Copy)]
pub(super) struct Rear {
    id: usize,
    delay: f64,
    approach: Option<Approach>,
}

#[derive(Clone, Copy)]
struct Approach {
    at: f64,
    motion: IntercityMotion,
    pace: f64,
    berth: f64,
    arrival: f64,
    clock: f64,
}

impl Approach {
    fn start(c: &Course, calls: &[Call], t: Counterpart, clock: f64, boundary: f64) -> Option<Self> {
        let room = boundary - t.at;
        if t.v <= 0. || room < 0. || room > SEEN + 600. {
            return None;
        }
        let limits = Limits::line(&c.line);
        // Allow for the train still being under power when the occupied
        // block first comes within braking distance.
        let powered = IntercityMotion { v: t.v, a: limits.accel };
        if room > powered.stopping(limits) + t.v + 1. {
            return None;
        }
        let (i, stop) = calls.iter().enumerate().find(|(i, q)| q.arr > 0. && actual(calls, *i).0 > clock)?;
        let berth = c.on_the_way(stop.station, false);
        if berth <= boundary {
            return None; // the timetable stops short of the obstruction
        }
        let arrival = actual(calls, i).0;
        let motion = IntercityMotion::initial(t.v, room, limits);
        Some(Self { at: t.at, motion, pace: t.v, berth, arrival, clock })
    }

    fn position(self) -> Counterpart {
        // A signal stop is never a passenger stop.
        Counterpart { at: self.at, v: self.motion.v, dwell: 0., since: 0. }
    }
}

impl Rear {
    fn step(&mut self, c: &Course, time: f64, boundary: f64, dt: f64) {
        let Some(a) = self.approach.as_mut() else { return };
        let limits = Limits::line(&c.line);
        let limit = c.limit(a.at) / 3.6;
        let wanted = if limit > 0. { limit.min(a.pace) } else { a.pace };
        let room = (boundary.min(a.berth) - a.at).max(0.);
        let (dx, state) = a.motion.advance(wanted, room, None, limits, dt);
        a.at += dx;
        a.motion = state;
        if a.berth - a.at < 1e-6 && state.v < 1e-7 && time - self.delay >= a.arrival {
            // Rejoin at the measured stop, with the entire remaining dwell
            // and the same delay at every subsequent call.
            self.delay = time - a.arrival;
            self.approach = None;
        }
    }
}

impl FreeDay {
    #[cfg(test)]
    pub(super) fn new(c: &Course, runs: &Runs, index: usize) -> Self {
        Self::on_day(c, runs, index, 0.)
    }

    pub(super) fn on_day(c: &Course, runs: &Runs, index: usize, day: f64) -> Self {
        let trains = |reverse| free_trains(runs, &c.line, c.dir, index, &c.track, reverse);
        let same = trains(false);
        let against = trains(true);
        let branches = continuation::Branches::new(c, runs, &against, day, true);
        let same_branches = continuation::Branches::new(c, runs, &same, day, false);
        Self { branches, same_branches, against, second: second_road(c, runs, &same), same }
    }

    pub(super) fn following(
        &self, c: &Course, day: usize, d: f64, time: f64, observed: &mut Vec<Observed>, visible: &[(usize, Shown)], paths: &mut Vec<(usize, continuation::Path)>,
        dt: f64, rear: &mut Option<Rear>,
    ) -> Vec<signals::Shown> {
        let mut near = vec![];
        let mut parked = vec![];
        let clearance = 2. * c.half_train + 20.;
        // Keep a millimetre inside the allowed side of the block. The
        // ordinary hard exclusion below still applies (including reversal).
        let boundary = d - clearance - 0.001;
        let previous = rear.take().filter(|q| q.id % 2 == day && visible.iter().any(|(id, _)| *id == q.id));
        let priority = previous.map(|q| q.id / 2);
        let mut closest = f64::NEG_INFINITY;
        for i in priority.into_iter().chain((0..self.same.len()).filter(|i| Some(*i) != priority)) {
            let train = &self.same[i];
            // A lap that hands over to the next one ends at its departure.
            let id = i * 2 + day;
            let mut slot = previous.filter(|q| q.id == id).unwrap_or(Rear { id, delay: 0., approach: None });
            slot.step(c, time, boundary, dt);
            let time = slot.approach.map_or(time - slot.delay, |a| a.clock);
            let Some(last) = train.calls.last() else { continue };
            let (arrive, leave) = actual(&train.calls, train.calls.len() - 1);
            if train.onward && time >= leave { continue; }
            if last.dep == 0. && time >= arrive {
                let seen = visible.iter().any(|(old, s)| *old == id && !s.cars.is_empty());
                if seen && let Some((t, route)) = self.same_branches.retain(c, i, &train.calls, time, false, d) {
                    parked.push((id, train.express, t, route));
                }
                continue;
            }
            let Some((mut t, route)) = self.same_branches.sample(c, i, &train.calls, time, false) else { continue };
            if route.as_ref().is_some_and(|p| p.separate(c, d)) { continue; }
            if let Some(a) = slot.approach {
                t = a.position();
            }
            // A free driver can occupy any slot. Never put a second consist through
            // the player or let two projections occupy the same stretch of track.
            let centre = t.at;
            let distance = |at: f64| {
                let delta = (centre - at).abs();
                if c.closed_circuit() { delta.min(c.length - delta) } else { delta }
            };
            if distance(d) < clearance {
                continue;
            }
            // At a merge two rows can project onto the same short stretch.
            // A row refused the drawn slot must not take its braking history:
            // otherwise the retained train jumps back to its unimpeded
            // schedule on alternate ticks, while still showing the same ID.
            let admitted = distance(d) < SEEN + 600.
                && !near.iter().any(|q: &signals::Shown| distance(q.at) < clearance);
            if admitted && t.at > closest && t.at <= boundary {
                if slot.approach.is_none() {
                    slot.approach = Approach::start(c, &train.calls, t, time, boundary);
                }
                if let Some(a) = slot.approach {
                    t = a.position();
                }
                closest = t.at;
                *rear = (slot.approach.is_some() || slot.delay > 0.).then_some(slot);
            }
            observed.push(Observed::new(id, false, t));
            if !admitted {
                continue;
            }
            if let Some(path) = route { paths.push((id, path)); }
            near.push(signals::Shown {
                id,
                express: train.express,
                at: t.at,
                v: t.v,
                station: c.nearest(t.at).index,
                standing: (t.dwell > 0.).then_some([t.since, t.dwell]),
                aside: false,
            });
        }
        // A scheduled arrival or departure always takes precedence over a
        // turnback estimate, independently of timetable iteration order.
        for (id, express, t, route) in parked {
            let close = |other: f64| {
                let delta = (other - t.at).abs();
                delta < clearance || c.closed_circuit() && (c.length - delta).abs() < clearance
            };
            if close(d) || near.iter().any(|q| close(q.at)) {
                continue;
            }
            observed.push(Observed::retained(id, false, t));
            if let Some(path) = route { paths.push((id, path)); }
            near.push(signals::Shown {
                id, express, at: t.at, v: 0., station: c.nearest(t.at).index,
                standing: Some([t.since, 0.]), aside: false,
            });
        }
        near
    }
}

impl Traffic {
    /// Centre and earliest stopping point of the actual service held
    /// behind an unbooked driver. A timetable position would put that
    /// service on the far side of the driver's train.
    pub(crate) fn braking_rear(&self, c: &Course) -> Option<(f64, f64)> {
        let rear = self.rear?;
        let a = rear.approach?;
        self.same.iter().find(|(id, shown)| *id == rear.id && !shown.cars.is_empty())?;
        Some((a.at, a.at + a.motion.stopping(Limits::line(&c.line))))
    }

    pub fn free_train(&self, id: usize) -> Option<&SignalTrain> {
        self.timetable.as_ref()?[id % 2].same.get(id / 2)
    }

    pub(super) fn gwangun(&self, station: &Platform, id: usize) -> Option<bool> {
        if station.stop.code != "119" {
            return None;
        }
        match &self.timetable {
            Some(days) => days[id % 2].second.get(id / 2),
            None => self.second.get(id),
        }.copied()
    }

    /// Number, reverse, centre along the course, speed, estimated from headways.
    /// Booked trains on the player's road are already available through Signals.
    pub fn scene_runs(&self) -> impl Iterator<Item = (Option<&str>, bool, f64, f64, bool)> + '_ {
        let scheduled = self.observed.iter().map(move |t| {
            let number = match &self.timetable {
                Some(days) => {
                    let day = &days[t.id % 2];
                    let rows = if t.reverse { &day.against } else { &day.same };
                    rows.get(t.id / 2).map(|r| r.number.as_str())
                }
                None => self.opposing_numbers.get(t.id).map(String::as_str),
            };
            (number, t.reverse, t.at, t.speed, false)
        });
        let intervals = self.interval_runs().map(|(_, at, speed)| (None, true, at, speed, true));
        scheduled.chain(intervals)
    }

    /// Headway estimates kept by the live scene, without reassigning IDs at pause.
    pub fn interval_runs(&self) -> impl Iterator<Item = (usize, f64, f64)> + '_ {
        self.trains.iter().filter(|t| t.dwell <= TURN).map(|t| (t.id, t.at, t.v))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::{Database, departure};
    use crate::seoul::service::Booking;
    use std::sync::Arc;

    #[test]
    fn free_rear_keeps_the_same_run_brakes_waits_and_restarts() {
        let db = Database::read(include_bytes!("../../../../../assets/data/seoul.json")).unwrap();
        let (plan, tracks) = departure(&db, "K9", 0, 1., None, None);
        let c = Course::new(&plan.line, 1., &tracks);
        let file = crate::seoul::city::read(&format!("data/{}", runs_file("K9", 0.))).unwrap();
        let runs = read_runs(&file, "K9").unwrap();
        let tables = [FreeDay::new(&c, &runs, 0), FreeDay::default()];
        let clearance = 2. * c.half_train + 20.;
        // The original Magongnaru switch, looking behind the free driver.
        let start = 5914.05 + 2. * c.half_train + 32.;
        let mut traffic = Traffic::new(&c, start, 0., Some(tables));
        let mut prev: Option<(f64, f64)> = None;
        let mut old_a: Option<f64> = None;
        let mut stopped = false;
        let mut restarted = false;
        for tick in 0..=140 {
            let dt = 0.1;
            let elapsed = tick as f64 * dt;
            let d = start + (elapsed - 10.).max(0.) * 4.;
            traffic.update(&c, None, d, elapsed, Some(1_798_383_600. + 28750.64 + elapsed), None);
            let mut rows = traffic.scene_runs().filter(|r| r.0 == Some("E9540") && !r.1);
            let (_, _, at, v, _) = rows.next().expect("following train lost at the block");
            assert!(rows.next().is_none() && d - at >= clearance);
            let (_, shown) = traffic.same.iter().find(|(id, _)| traffic.free_train(*id).unwrap().number == "E9540").unwrap();
            assert_eq!(shown.cars.len(), c.line.train.count as usize);
            assert_eq!(shown.open(), 0.);
            assert!((shown.motion.speed / 3.6 - v).abs() < 1e-7);
            if let Some((before, speed)) = prev {
                let a = (v - speed) / dt;
                assert!((-3.5 / 3.6 - 1e-6..=3. / 3.6 + 1e-6).contains(&a));
                assert!(old_a.is_none_or(|p| (a - p).abs() <= dt + 1e-6));
                assert!((at - before - 0.5 * (v + speed) * dt).abs() <= dt.powi(3) / 12. + 1e-6);
                old_a = Some(a);
            } else {
                assert!(v > 0.);
            }
            if elapsed >= 8. && elapsed <= 10. {
                assert!(v <= 1e-6 && d - at < clearance + 0.01);
                stopped = true;
            }
            restarted |= elapsed > 10. && stopped && v > 0.5;
            prev = Some((at, v));
        }
        assert!(stopped && restarted);
    }

    fn board(db: &Arc<Database>, key: &str, number: &str) -> Course {
        let file = crate::seoul::city::read(&format!("data/{}", runs_file(key, 0.))).unwrap();
        let runs = read_runs(&file, key).unwrap();
        let run = runs.iter().find(|r| r.key == key && r.number == number).unwrap().clone();
        let first = run.calls[0].station as usize;
        let booked = Booking { run, day: 0., at: 0, runs };
        let (plan, tracks) = departure(db, key, first, 1., Some(&booked), None);
        Course::new(&plan.line, 1., &tracks)
    }

    fn gwangun(c: &Course) -> &Platform {
        c.stations.iter().find(|s| s.stop.code == "119").unwrap()
    }

    fn check_stop(shown: &Shown, own: &Course) {
        let there = gwangun(own);
        let mid = own.frame(there.berth);
        let near = |p: &[f64; 3]| (p[0] - mid.x).hypot(p[2] - mid.z);
        let car = shown.cars.iter().min_by(|a, b| near(&a.position).total_cmp(&near(&b.position))).unwrap();
        let [x, _, z] = car.position;
        let off = ((z - mid.z) * mid.dx - (x - mid.x) * mid.dz).abs();
        assert!(near(&car.position) < 15. && off < 0.3, "{} 옆으로 {off:.3}m", own.line.code);
        assert_eq!(shown.motion.right - shown.motion.left, own.door_side(there));
        let edge = shown.edge.unwrap();
        assert!((near(&edge) - own.line.train.width * 0.5).abs() < 0.3);
    }

    #[test]
    fn following_at_gwangun_uses_the_other_trains_own_road_and_doors() {
        let db = Database::read(include_bytes!("../../../../../assets/data/seoul.json")).unwrap();
        let local = board(&db, "K1", "K45");
        let second = board(&db, "K1D", "K425");
        let start = board(&db, "K1S", "K627");
        assert_eq!(local.door_side(gwangun(&local)), 1.);
        assert_eq!(second.door_side(gwangun(&second)), -1.);
        for (c, number, own, aside) in [
            (&second, "K45", &local, false),
            (&local, "K425", &second, false),
            (&local, "K627", &start, true),
            (&second, "K627", &start, true),
        ] {
            let service = c.track.service.as_deref().unwrap();
            let id = service.signal_trains.as_ref().unwrap().iter().position(|t| !t.reverse && t.number == number).unwrap();
            let st = gwangun(c);
            let t = signals::Shown { id, express: false, at: st.berth, v: 0., station: st.index, standing: Some([30., 30.]), aside };
            let mut traffic = Traffic::new(c, st.berth, 0., None);
            for position in [st.berth - 650., st.berth + 650.] {
                traffic.follow(c, vec![t], position, false);
                assert_eq!(traffic.same.len(), 1);
                check_stop(&traffic.same[0].1, own);
            }
        }
    }

    #[test]
    fn free_day_keeps_the_observed_train_and_its_number_on_the_paused_map() {
        let db = Database::read(include_bytes!("../../../../../assets/data/seoul.json")).unwrap();
        let (plan, tracks) = departure(&db, "K1", 0, 1., None, None);
        let c = Course::new(&plan.line, 1., &tracks);
        let tables = [0., 1.].map(|day| {
            let file = crate::seoul::city::read(&format!("data/{}", runs_file("K1", day))).unwrap();
            FreeDay::new(&c, &read_runs(&file, "K1").unwrap(), 0)
        });
        let at = gwangun(&c).berth;
        let mut traffic = Traffic::new(&c, at, 0., Some(tables));
        let monday = 1_798_383_600.; // 2026-12-28 00:00 KST.
        for (day, time) in [(0, 27_180.), (1, 30_330.)] {
            let clock = monday - day as f64 * 86400. + time;
            for d in [at - 650., at + 650.] {
                traffic.update(&c, None, d, 0., Some(clock), None);
                let (id, shown) = traffic.same.iter().find(|(id, _)| traffic.free_train(*id).unwrap().number == "K45").unwrap();
                assert_eq!(*id % 2, day);
                assert!(shown.motion.standing && shown.open() == 1. && !shown.cars.is_empty());
                let map = traffic.scene_runs().find(|r| r.0 == Some("K45") && !r.1).unwrap();
                assert_eq!((map.2, map.3, map.4), (at, 0., false));
            }
            traffic.update(&c, None, at, 0., Some(clock), None);
            assert!(traffic.same.iter().all(|(id, _)| traffic.free_train(*id).unwrap().number != "K45"));
        }
    }

    #[test]
    fn free_seongsu_handover_uses_one_number_at_a_time_on_either_side_of_the_lap() {
        let db = Database::read(include_bytes!("../../../../../assets/data/seoul.json")).unwrap();
        let file = crate::seoul::city::read(&format!("data/{}", runs_file("K2", 0.))).unwrap();
        let runs = read_runs(&file, "K2").unwrap();
        for index in [0, 10] {
            let (plan, tracks) = departure(&db, "K2", index, 1., None, None);
            let c = Course::new(&plan.line, 1., &tracks);
            let tables = [FreeDay::new(&c, &runs, index), FreeDay::default()];
            let mut traffic = Traffic::new(&c, 0., 0., Some(tables));
            let d = c.stations[3].d;
            for (reverse, before, after, dep) in [(false, "S2046", "S2100", 28710.), (true, "S2041", "S2105", 28740.)] {
                for (offset, expected) in [(-0.25, before), (0., after), (0.25, after)] {
                    let clock = 1_798_383_600. + dep + offset;
                    traffic.update(&c, None, d, 0., Some(clock), None);
                    let numbers: Vec<_> = traffic.scene_runs()
                        .filter(|r| r.1 == reverse && (r.0 == Some(before) || r.0 == Some(after)))
                        .filter_map(|r| r.0)
                        .collect();
                    assert_eq!(numbers, [expected], "index={index} time={clock}");
                }
            }
        }
    }

    #[test]
    fn through_trains_do_not_stop_for_one_frame_at_a_pass() {
        for reverse in [false, true] {
            let d = if reverse { -500. } else { 500. };
            let calls = [Call::new(600. - d, 0., 10.), Call::new(600., 0., 60.), Call::new(600. + d, 110., 0.)];
            let t = counterpart(&calls, 60., reverse).unwrap();
            assert_eq!((t.at, t.v, t.dwell), (600., 10., 0.));
            for dt in [-0.125, 0.125] {
                let near = counterpart(&calls, 60. + dt, reverse).unwrap();
                assert!((near.v - t.v).abs() <= dt * dt / 2.);
                assert!((near.at - t.at - dt * d.signum() * t.v).abs() <= dt.abs().powi(3) / 6.);
            }
        }
    }
}
