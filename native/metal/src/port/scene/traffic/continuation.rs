//! Timetable projection limits how long a train participates in a block.
//! A passing train can remain visible on its own rails beyond that point.
use super::*;
use crate::seoul::service::{Counterpart, Runs};
use std::sync::{Arc, OnceLock};

/// The last arrival is a stop, not a scheduled departure or a licence to
/// drive into the next branch. Retain only a train the scene already had,
/// on the same berth. A fresh journey or a clock seek never conjures an
/// earlier terminator into the scene. TURN is an estimated turnback time,
/// not an instruction to hide a train in front of a stationary driver.
pub(super) fn at_berth(c: &Course, calls: &[Call], now: f64, reverse: bool, player: f64, seen: bool) -> Option<Counterpart> {
    if !seen {
        return None;
    }
    let end = calls.last()?;
    let since = now - end.arr;
    if end.arr <= 0. || end.dep != 0. || since < 0. {
        return None;
    }
    let at = c.on_the_way(end.station, reverse);
    let delta = (at - player).abs();
    let distance = if c.closed_circuit() { delta.min((c.length - delta).abs()) } else { delta };
    // A stationary cab and the end cars on both sides of it can remain
    // close well past the timetable arrival. Release the model at range.
    let margin = if since < TURN { SIGHT[0] } else { 120. };
    if distance > 2. * c.half_train + margin {
        return None;
    }
    // No onward passenger departure or door event was provided.
    Some(Counterpart { at, v: 0., dwell: 0., since })
}

/// Compare the actual coaches on their platform roads. Trains on separate
/// faces can legitimately stand side by side, even at identical chainage.
pub(super) fn overlaps(c: &Course, a: &Shown, b: &Shown) -> bool {
    a.cars.iter().any(|car| {
        let (s, k) = car.rotation[1].sin_cos();
        b.cars.iter().any(|other| {
            let dx = other.position[0] - car.position[0];
            let dz = other.position[2] - car.position[2];
            (other.position[1] - car.position[1]).abs() < 3. && (dx * k - dz * s).abs() < c.line.train.width && (dx * s + dz * k).abs() < c.length_of_car
        })
    })
}

#[derive(Default)]
pub(super) struct Branches(Vec<Option<Branch>>);

struct Branch {
    // Only the rendered body takes the guest road. Signals and journeys
    // keep the projected calls, even when the row ends at a pass.
    start: f64,
    depart: f64,
    home: f64,
    there: f64,
    calls: Vec<Call>,
    guest: Arc<Course>,
}

#[derive(Clone)]
pub(super) struct Path {
    guest: Arc<Course>,
    home: f64,
    there: f64,
    sign: f64,
}

impl Path {
    pub(super) fn position(&self, d: f64) -> [f64; 3] {
        let p = self.guest.frame(self.there + (d - self.home) * self.sign);
        [p.x, p.y, p.z]
    }

    pub(super) fn car(&self, at: f64, car: usize) -> CarPose {
        // Evaluate both bogies of each car on the guest's own rails. The
        // last car can still be on the trunk while the nose is on the fork.
        let c = &self.guest;
        let centre = c.car(self.there + (at - self.home) * self.sign, car as f64);
        let p = c.coach(centre);
        CarPose {
            car,
            wire: at_shoe(c, centre, true),
            position: [p.x, p.y, p.z],
            rotation: [p.pitch, p.yaw, p.roll],
        }
    }
}

#[derive(Default)]
struct Originals([OnceLock<Vec<crate::seoul::service::Run>>; 2]);

/// Recover the original calls *before* corridor truncation, once per
/// service day. Only the intersecting family is in this data file.
fn source(c: &Course, day: f64) -> &[crate::seoul::service::Run] {
    c.memo.peek(Originals::default).0[usize::from(day != 0.)].get_or_init(|| {
        let file = format!("data/{}", runs_file(&c.line.code, day));
        let Ok(data) = crate::seoul::city::unzip(&file) else { return vec![] };
        let mut runs: Vec<crate::seoul::service::Run> = serde_json::from_slice(&data).unwrap_or_default();
        runs.retain(|r| r.key != c.line.code);
        runs
    })
}

/// Use the railway's own shared alignments. A timetable station index on
/// its own is not evidence of a connecting road.
fn guest(c: &Course, key: &str, dir: f64) -> Option<Arc<Course>> {
    let home = c.track.lane.as_ref().map_or(c, |l| &*l.course);
    let track = &home.track;
    let extra = |lines: &Arc<crate::scene::other_lines::Others>| lines.courses().iter().find(|o| o.line.code == key).cloned();
    let pair = |from: &str, to: &str| track.guests.iter().find(|g| g.from == from && g.to == to).and_then(|g| extra(&g.courses));
    let trunk = track.trunks.iter().find(|t| t.course.line.code == key).map(|t| t.course.clone());
    let first = trunk.or_else(|| match (home.line.code.as_str(), key) {
        ("Kc", "KcS") => pair("문산", "강매"),
        ("K5", "K5M") | ("K1", "K1S") => extra(track.fork.as_ref()?),
        ("K1", "K1D") => {
            let main = track.fork.as_ref()?.courses().iter().find(|o| o.line.code == "K1S")?;
            extra(main.track.others.as_ref()?)
        }
        ("K1D", "K1") => {
            let main = track.trunks.iter().find(|t| t.course.line.code == "K1S")?;
            main.course.track.trunks.iter().find(|t| t.course.line.code == key).map(|t| t.course.clone())
        }
        _ => extra(track.others.as_ref()?),
    })?;
    let trip = if dir > 0. { first } else { first.track.facing.as_ref()?.0.clone() };
    (trip.line.shared && trip.dir == dir && trip.line.code == key).then_some(trip)
}

impl Branch {
    fn new(c: &Course, runs: &Runs, row: &SignalTrain, day: f64) -> Option<Self> {
        let last = row.calls.last()?;
        if !c.line.shared || last.dep <= 0. || row.onward || c.closed_circuit() {
            return None;
        }
        let dir = if row.reverse { -c.dir } else { c.dir };
        let run = runs.iter().find(|r| r.number == row.number && r.dir == dir && r.key != c.line.code)?;
        let st = c.nearest(last.station);
        let pass = last.arr == 0.;
        // The service deliberately cuts the three through expresses here.
        // A stop on another line or an unknown pass does not grant a path.
        if pass && !(c.line.code == "Kc" && row.reverse && row.express && run.key == "KcS" && st.stop.code == "K321") {
            return None;
        }
        let full = source(c, day)
            .iter()
            .find(|r| r.key == run.key && r.number == row.number && r.dir == dir && r.type_ == run.type_)
            .unwrap_or(run);
        let j = full.calls.iter().position(|p| p.arr == last.arr && p.dep == last.dep)?;
        if j + 1 >= full.calls.len() || j + 1 < row.calls.len() {
            return None;
        }
        let first = j + 1 - row.calls.len();
        if !full.calls[first..=j].iter().zip(&row.calls).all(|(p, q)| (p.arr, p.dep) == (q.arr, q.dep)) {
            return None;
        }
        let guest = guest(c, &run.key, dir)?;
        let idx = full.calls[j].station as usize;
        if idx >= guest.stations.len() {
            return None;
        }
        let there = guest.stations.get(guest.travel_index(idx))?;
        if there.stop.name != st.stop.name {
            return None;
        }
        let home = c.on_the_way(last.station, row.reverse);
        let there = if pass { there.d } else { there.berth };
        let mut calls: Vec<Call> = vec![];
        for p in &full.calls[first..] {
            let index = p.station as usize;
            if index >= guest.stations.len() {
                break;
            }
            let stop = &guest.stations[guest.travel_index(index)];
            let here = if p.arr > 0. { stop.berth } else { stop.d };
            if calls.last().is_some_and(|prev| here <= prev.station || p.arr.max(p.dep) <= prev.dep) {
                break;
            }
            calls.push(Call::new(here, p.arr, p.dep));
        }
        if calls.len() <= row.calls.len() {
            return None;
        }
        // Start on the shared approach, before the turnout. On the
        // Gyeongui corridor the inner roads start just after Neunggok.
        let approach = row.calls.len().saturating_sub(2);
        let start = if pass {
            last.dep
        } else if matches!(c.line.code.as_str(), "Kc" | "KcS") {
            row.calls
                .iter()
                .take(approach + 1)
                .find(|p| c.nearest(p.station).stop.name == "능곡")
                .map_or(calls[approach].dep, |p| p.dep)
        } else {
            calls[approach].dep
        };
        Some(Self {
            start,
            depart: last.dep,
            home,
            there,
            calls,
            guest,
        })
    }

    fn sample(&self, c: &Course, calls: &[Call], time: f64, reverse: bool) -> Option<(Counterpart, Path)> {
        let mut pos = counterpart(&self.calls, time, false)?;
        let there = pos.at;
        let sign = if reverse { -1. } else { 1. };
        if time <= self.depart {
            // The map, signals and separation checks remain in course metres.
            pos.at = c.on_the_way(counterpart(calls, time, reverse)?.at, reverse);
        } else {
            pos.at = self.home + sign * (there - self.there);
        }
        let path = Path {
            guest: self.guest.clone(),
            home: pos.at,
            there,
            sign,
        };
        // Do not reserve the opposing slot once the two alignments part.
        let [x, y, z] = path.position(pos.at);
        let here = c.frame(pos.at);
        if (x - here.x).hypot(y - here.y).hypot(z - here.z) > 480. + c.half_train {
            return None;
        }
        Some((pos, path))
    }
}

impl Branches {
    pub(super) fn new(c: &Course, runs: &Runs, trains: &[SignalTrain], day: f64, reverse: bool) -> Self {
        if !matches!(c.line.code.as_str(), "K1" | "K1D" | "K1S" | "Kc" | "KcS" | "K5" | "K5M" | "Kf" | "KfG" | "K9X") {
            return Self::default();
        }
        Self(trains.iter().filter(|t| t.reverse == reverse).map(|t| Branch::new(c, runs, t, day)).collect())
    }

    pub(super) fn sample(&self, c: &Course, i: usize, calls: &[Call], time: f64, reverse: bool) -> Option<(Counterpart, Option<Path>)> {
        if let Some(b) = self.0.get(i).and_then(Option::as_ref).filter(|b| time >= b.start) {
            return b.sample(c, calls, time, reverse).map(|(t, path)| (t, Some(path)));
        }
        let mut pos = booked_counterpart(&c.line.code, calls, time, reverse)?;
        pos.at = c.on_the_way(pos.at, reverse);
        if reverse {
            pos.at = super::jumps::along_rails(c, pos.at);
        }
        Some((pos, None))
    }
}
