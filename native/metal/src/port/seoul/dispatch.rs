//! src/seoul/dispatch.ts
use super::calendar::{ServiceClock, service_clock};
use super::drive_state::DriveState;
use super::service::{Call, Run, Runs};
use crate::lines::{Dir, Line, clamp};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Neighbour {
    /// Its number and direction.
    pub run: Arc<Run>,
    pub position: f64,
    pub stopped: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct DisplayCall {
    pub name: String,
    pub arrival: f64,
    pub departure: f64,
}
#[derive(Clone, Debug)]
pub struct CabDisplay {
    pub stations: Vec<String>,
    pub position: f64,
    pub dir: Dir,
    pub others: Vec<Neighbour>,
    /// Empty without a timetable.
    pub calls: Vec<DisplayCall>,
    pub number: String,
    pub now: f64,
    pub ato: bool,
    /// Into `itinerary`, and into `calls` when booked.
    pub call_index: Option<usize>,
    pub itinerary: Vec<String>,
    pub marker_dir: Dir,
    pub stopped: bool,
    pub delay_seconds: Option<f64>,
}

/// The first time that is set. Zero means there is none.
fn either(a: f64, b: f64) -> f64 {
    if a != 0. { a } else { b }
}

/// Use the timetable's original indices. Line 2 in the physics engine is
/// rotated to the player's starting point. It has a duplicate terminal.
/// `circle` is the number of stations around the loop, or 0.
fn locate(run: &Run, time: f64, circle: f64) -> Option<(f64, bool)> {
    let rows: &[Call] = &run.calls;
    let (first, last) = (rows.first()?, rows.last()?);
    if time < either(first.arr, first.dep) || time > either(last.dep, last.arr) {
        return None;
    }
    let mut prev = first;
    for (j, row) in rows.iter().enumerate() {
        let at = either(row.arr, row.dep);
        if time < at {
            let fraction = (time - prev.dep) / (at - prev.dep);
            let mut span = row.station - prev.station;
            if circle != 0. && span * run.dir < 0. {
                span += run.dir * circle;
            }
            let position = prev.station + span * fraction;
            return Some((if circle != 0. { (position + circle) % circle } else { position }, false));
        }
        // Express passes have a time but no arrival. The first row is a
        // departure from the origin, even when its arrival is also absent.
        if time <= either(row.dep, row.arr) {
            return Some((row.station, row.arr != 0. || j == 0));
        }
        prev = row;
    }
    None
}
pub fn estimate(run: &Run, time: f64, circle: f64) -> Option<f64> {
    locate(run, time, circle).map(|at| at.0)
}

pub struct Dispatch {
    data: CabDisplay,
    /// Weekday and holiday, or only the booked day.
    runs: [Option<Runs>; 2],
    circle: f64,
    indices: Vec<f64>,
    stamp: Option<f64>,
    /// Which journey the calls are of.
    plan: usize,
}
impl Dispatch {
    /// `network` is the line of the same code in the network, whose stations
    /// are in the order of the timetable.
    pub fn new(sim: &DriveState, network: &Line) -> Self {
        let plan = sim.plan;
        let line = &plan.line;
        let mut stations: Vec<String> = network.stops.iter().map(|s| s.name.clone()).collect();
        let round = line.code == "K2";
        if round {
            stations.pop();
        }
        let back = line.code == "K6" && plan.dir < 0.;
        let indices = line
            .stops
            .iter()
            .enumerate()
            .map(|(i, s)| match i {
                _ if round => stations.iter().position(|n| *n == s.name).map_or(-1., |i| i as f64),
                0..=6 if back => 6. - i as f64,
                _ => i as f64,
            })
            .collect();
        let (calls, itinerary) = Self::calls(sim);
        Self {
            circle: if round { stations.len() as f64 } else { 0. },
            data: CabDisplay {
                stations,
                position: 0.,
                dir: plan.dir,
                others: vec![],
                calls,
                number: plan.train.as_ref().map_or(&line.train.number, |t| &t.number).clone(),
                now: 0.,
                ato: false,
                call_index: None,
                itinerary,
                marker_dir: plan.dir,
                stopped: false,
                delay_seconds: None,
            },
            // Bookings retain their selected day. Their runs are limited to
            // the corridor when they are read.
            runs: [sim.service().and_then(|s| s.runs.clone()), None],
            indices,
            stamp: None,
            plan: std::ptr::from_ref(plan) as usize,
        }
    }
    fn calls(sim: &DriveState) -> (Vec<DisplayCall>, Vec<String>) {
        let name = |at: &usize| sim.platform(*at).stop.name.clone();
        let calls = sim.service().map_or(vec![], |service| {
            let call = |at: &usize| {
                let row = &service.times[&sim.platform(*at).i];
                DisplayCall { name: name(at), arrival: row.arr, departure: row.dep }
            };
            sim.calls.iter().map(call).collect()
        });
        (calls, sim.calls.iter().map(name).collect())
    }
    /// Free driving can cross 03:00 or jump to another day via the
    /// environment clock while paused, so it needs the timetables of both
    /// days: `read_runs` of `runs_file(code, 0)` and `(code, 1)`.
    pub fn load(&mut self, runs: [Option<Runs>; 2]) {
        self.runs = runs;
        self.stamp = None;
    }
    pub fn needs_runs(sim: &DriveState) -> bool {
        sim.service().is_none_or(|s| s.runs.is_none())
    }
    pub fn update(&mut self, sim: &DriveState) -> &CabDisplay {
        // Around Line 2 the train goes on with another run and number.
        let plan = std::ptr::from_ref(sim.plan) as usize;
        if std::mem::replace(&mut self.plan, plan) != plan {
            (self.data.calls, self.data.itinerary) = Self::calls(sim);
            if let Some(train) = &sim.plan.train {
                self.data.number.clone_from(&train.number);
            }
            self.stamp = None;
        }
        let d = &mut self.data;
        let a = sim.course.before(sim.position);
        let b = &sim.course.stations[a.index + 1];
        let t = clamp((sim.position - a.berth) / (b.berth - a.berth), 0., 1.);
        let p = self.indices[a.i];
        // On Line 6 an inbound train first reaches Eungam (6) via Saejeol
        // and then goes round the loop in the same direction as outbound trains.
        let inbound = d.dir < 0. && sim.plan.line.code == "K6";
        let q = if inbound && a.i == 7 { 6. } else { self.indices[b.i] };
        d.position = if self.circle != 0. { (p + d.dir * t + self.circle) % self.circle } else { p + (q - p) * t };
        d.marker_dir = if inbound && a.i <= 6 { 1. } else { d.dir };
        let at = if sim.stopped { sim.current } else { sim.target };
        d.call_index = sim.calls.iter().position(|c| *c == at);
        d.ato = sim.ato;
        let booked = sim.plan.service.is_some();
        let stamp = if booked { sim.service_time() } else { sim.environment_start / 1000. + sim.elapsed }.floor();
        if self.stamp != Some(stamp) {
            self.stamp = Some(stamp);
            let clock = if booked { ServiceClock { day: 0, now: stamp } } else { service_clock(stamp) };
            d.now = clock.now;
            d.others.clear();
            let own = sim.plan.train.as_ref().map(|t| t.number.as_str());
            for run in self.runs[clock.day].iter().flat_map(|r| r.iter()) {
                if Some(run.number.as_str()) == own {
                    continue;
                }
                if let Some((position, stopped)) = locate(run, d.now, self.circle) {
                    d.others.push(Neighbour { run: run.clone(), position, stopped });
                }
            }
        }
        d.stopped = sim.stopped;
        let call = d.call_index.and_then(|i| d.calls.get(i));
        let due = call.map_or(0., |c| if d.stopped { c.departure } else { c.arrival });
        d.delay_seconds = (due != 0.).then(|| (d.now - due).max(0.));
        d
    }
}
