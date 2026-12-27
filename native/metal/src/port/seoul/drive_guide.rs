//! src/seoul/drive-guide.ts
use super::drive_state::{DriveState, TerminalSignal, derail_limit_at};
use crate::course::Course;
use crate::js;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeKind {
    Line,
    Curve,
    Stop,
}
/// A place where the limit changes, in km/h.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Change {
    pub at: f64,
    pub limit: f64,
    pub kind: ChangeKind,
}
/// How the time of a pass is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    Target,
    Estimate,
    Expected,
}
impl Basis {
    pub fn label(self) -> &'static str {
        match self {
            Basis::Target => "목표",
            Basis::Estimate => "추정",
            Basis::Expected => "예상",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pass {
    /// In `course.stations`.
    pub station: usize,
    pub distance: f64,
    pub time: f64,
    pub basis: Basis,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NextChange {
    pub kind: ChangeKind,
    pub limit: f64,
    pub distance: f64,
    pub decelerate: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuideReading {
    pub limit: f64,
    pub risk: f64,
    pub signal: Option<TerminalSignal>,
    pub pass: Option<Pass>,
    pub next: Option<NextChange>,
}

/// Course uses nearest 2 m samples. Its values switch at odd metres, not
/// necessarily at the original floating-point zone boundary. A curve has
/// many small steps. Point to the first location of its lowest advisory.
fn changes(course: &Course, end: f64) -> Vec<Change> {
    let mut list: Vec<Change> = vec![];
    let mut curve: Option<usize> = None;
    let mut previous = course.limit(0.);
    let mut at = 1.;
    while at < end {
        let line = course.limit(at);
        if line != previous {
            list.push(Change { at, limit: line, kind: ChangeKind::Line });
            previous = line;
            curve = None;
        }
        let limit = derail_limit_at(course, at);
        if limit >= line {
            curve = None;
        } else if let Some(i) = curve {
            if limit < list[i].limit {
                list[i].at = at;
                list[i].limit = limit;
            }
        } else {
            curve = Some(list.len());
            list.push(Change { at, limit, kind: ChangeKind::Curve });
        }
        at += 2.;
    }
    list
}

fn next_pass(sim: &DriveState, now: f64) -> Option<Pass> {
    let (current, target) = (sim.platform(sim.current), sim.platform(sim.target));
    let station = sim.course.stations.get(sim.current + 1..sim.target)?.iter().find(|s| s.berth - sim.position > 0.)?;
    let distance = station.berth - sim.position;
    let pass = |time, basis| Some(Pass { station: station.index, distance, time, basis });
    let exact = sim.service().and_then(|s| s.pass_times.as_ref()?.get(&station.i));
    if let Some(time) = exact.filter(|t| **t != 0.) {
        return pass(*time, Basis::Target);
    }
    let (from, to) = (sim.departure_time().unwrap_or(0.), sim.arrival_time().unwrap_or(0.));
    if from != 0. && to != 0. && target.berth > current.berth {
        let fraction = (station.berth - current.berth) / (target.berth - current.berth);
        let span = if to < from { to + 86400. - from } else { to - from };
        if span > 0. {
            return pass(js::round(from + span * fraction), Basis::Estimate);
        }
    }
    // Free drive has no target time. Assume immediate departure with
    // moderate acceleration, then cruise at the suggested speed.
    let v = sim.speed;
    let cruise = v.max(sim.course.suggested(sim.position) / 3.6).max(1.);
    let a = 0.8;
    let t = (cruise.min((v * v + 2. * a * distance).sqrt()) - v) / a;
    let beyond = (distance - v * t - a * t * t / 2.).max(0.);
    pass(js::round(now + t + beyond / cruise), Basis::Expected)
}

pub struct DriveGuide {
    profile: Vec<Change>,
    index: usize,
}
impl DriveGuide {
    /// For the whole trip to the terminus `sim.last`.
    pub fn new(sim: &DriveState) -> Self {
        Self { profile: changes(sim.course, sim.platform(sim.last).berth), index: 0 }
    }
    /// In the order of the trip.
    pub fn changes(&self) -> &[Change] {
        &self.profile
    }
    pub fn read(&mut self, sim: &DriveState, now: f64) -> GuideReading {
        let signal = sim.terminal_signal;
        let risk_limit = if sim.derail_risk > 0. { derail_limit_at(sim.course, sim.position) } else { 0. };
        let risk = if sim.driving && sim.velocity() > risk_limit { sim.derail_risk } else { 0. };
        let limit = match signal {
            Some(s) => s.limit,
            None if risk > 0. => risk_limit,
            None => sim.course.limit(sim.position),
        };
        let position = sim.position;
        // Seek in either direction on a stop correction or a mode switch.
        while self.index > 0 && self.profile[self.index - 1].at > position {
            self.index -= 1;
        }
        while self.profile.get(self.index).is_some_and(|c| c.at <= position) {
            self.index += 1;
        }
        let change = match signal {
            Some(_) => Some(Change { at: sim.platform(sim.last).berth, limit: 0., kind: ChangeKind::Stop }),
            None => self.profile.get(self.index).copied(),
        };
        let next = change.map(|change| {
            let distance = (change.at - position).max(0.);
            let target = change.limit / 3.6;
            // Allow three seconds to react before moderate service braking.
            let decelerate = change.at <= sim.platform(sim.target).berth
                && sim.speed > target
                && distance <= (sim.speed * sim.speed - target * target) / 1.32 + sim.speed * 3.;
            NextChange { kind: change.kind, limit: change.limit, distance, decelerate }
        });
        GuideReading { limit, risk, signal, pass: next_pass(sim, now), next }
    }
}
