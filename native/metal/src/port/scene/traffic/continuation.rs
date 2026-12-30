//! Timetable projection limits how long a train participates in a block.
//! A passing train can remain visible on its own rails beyond that point.
use super::*;
use crate::seoul::service::{Counterpart, Runs};
use std::sync::{Arc, OnceLock};

#[derive(Default)]
pub(super) struct Branches(Vec<Branch>);

struct Branch {
    index: usize,
    pass: f64,
    calls: Vec<Call>,
    path: Path,
}

/// Distances increase in the opposite direction on the guest course.
#[derive(Clone)]
pub(super) struct Path {
    guest: Arc<Course>,
    sum: f64,
}

impl Path {
    pub(super) fn position(&self, d: f64) -> [f64; 3] {
        let p = self.guest.frame(self.sum - d);
        [p.x, p.y, p.z]
    }

    pub(super) fn car(&self, at: f64, car: usize) -> CarPose {
        // Evaluate each car and both bogies on the actual road. The nose
        // can already be inside the turnout while the tail is still on Kc.
        let c = &self.guest;
        let centre = c.car(self.sum - at, car as f64);
        let p = c.frame(centre);
        let front = c.frame(c.shift(centre, 6.));
        let rear = c.frame(c.shift(centre, -6.));
        CarPose {
            car,
            wire: at_shoe(c, centre, true),
            position: [p.x, p.y, p.z],
            rotation: [p.pitch, js::atan2(rear.x - front.x, rear.z - front.z), p.roll],
        }
    }
}

#[derive(Default)]
struct Originals([OnceLock<Option<Runs>>; 2]);

impl Branches {
    pub(super) fn new(c: &Course, runs: &Runs, trains: &[SignalTrain], day: f64) -> Self {
        let mut paths = Self::default();
        if c.line.code != "Kc" || c.dir >= 0. || !c.line.shared {
            return paths;
        }
        let Some(lane) = &c.track.lane else { return paths };
        let Some(st) = c.stations.iter().find(|s| s.stop.code == "K321") else { return paths };
        for (i, row) in trains.iter().filter(|t| t.reverse).enumerate() {
            let Some(last) = row.calls.last() else { continue };
            if last.arr != 0. || last.dep <= 0. || last.station != st.d || !row.express {
                continue;
            }
            let Some(run) = runs.iter().find(|r| r.number == row.number && r.key == "KcS" && r.dir > 0. && r.type_ == "급행") else { continue };
            let Some(j) = run.calls.iter().position(|p| p.station == st.i as f64 && p.arr == 0. && p.dep == last.dep) else { continue };
            if j == 0 || j + 1 >= run.calls.len() || row.calls.len() != j + 1 {
                continue;
            }
            // The same road model is already used for the island platforms
            // of Haengsin and Gangmae. Do not extend the outer main by hand.
            let Some(guest) = lane.course.track.guests.iter()
                .filter(|g| g.from == "문산" && g.to == "강매")
                .flat_map(|g| g.courses.courses())
                .find(|o| o.line.code == "KcS" && o.dir > 0.)
            else { continue };
            let Some(there) = guest.stations.get(st.i).filter(|s| s.stop.code == st.stop.code) else { continue };
            let sum = st.meets + there.d;
            // common_runs may have cropped the shared table a second time
            // at an overlapping departure. Use the original day's row only
            // when its entire projected prefix matches the trip we boarded.
            let original = c.memo.peek(Originals::default).0[usize::from(day != 0.)].get_or_init(|| {
                let data = crate::seoul::city::read(&format!("data/{}", runs_file("KcS", day))).ok()?;
                read_runs(&data, "KcS").ok()
            });
            let full = original.as_ref().and_then(|list| list.iter().find(|r| {
                r.key == run.key && r.number == run.number && r.dir == run.dir && r.calls.starts_with(&run.calls)
            })).unwrap_or(run);
            let mut calls = vec![row.calls[j - 1].clone(), Call::new(st.meets, 0., last.dep)];
            for point in &full.calls[j + 1..] {
                let Some(stop) = guest.stations.get(point.station as usize) else { break };
                let d = sum - if point.arr > 0. { stop.berth } else { stop.d };
                let prev = calls.last().unwrap();
                if d >= prev.station || point.arr.max(point.dep) <= prev.dep { break; }
                calls.push(Call::new(d, point.arr, point.dep));
            }
            if calls.len() > 2 {
                paths.0.push(Branch { index: i, pass: last.dep, calls, path: Path { guest: guest.clone(), sum } });
            }
        }
        paths
    }

    pub(super) fn opposing(&self, c: &Course, i: usize, calls: &[Call], time: f64) -> Option<(Counterpart, Option<Path>)> {
        if let Some(b) = self.0.iter().find(|b| b.index == i && time >= b.pass) {
            let pos = counterpart(&b.calls, time, true)?;
            // Beyond Gajwa the lines part completely. Do not let an
            // unrelated off-corridor train occupy the nearest slot.
            let [x, y, z] = b.path.position(pos.at);
            let here = c.frame(pos.at);
            if (x - here.x).hypot(y - here.y).hypot(z - here.z) > 480. + c.half_train {
                return None;
            }
            return Some((pos, Some(b.path.clone())));
        }
        let mut pos = booked_counterpart(&c.line.code, calls, time, true)?;
        pos.at = c.on_the_way(pos.at, true);
        Some((pos, None))
    }
}
