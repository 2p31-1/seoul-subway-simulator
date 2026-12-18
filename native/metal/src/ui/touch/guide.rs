//! Speed changes and passed stations ahead: src/seoul/drive-guide.ts.
use super::trip::{Change, Journey, LimitKind, Phase, Trip};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Basis {
    Timetable,
    Estimate,
    Forecast,
}
pub struct Pass<'a> {
    pub name: &'a str,
    pub distance: f64,
    /// Seconds of the day.
    pub time: f64,
    pub basis: Basis,
}
pub struct Next {
    pub kind: LimitKind,
    pub limit: f64,
    pub distance: f64,
    pub decelerate: bool,
}
pub struct Guide<'a> {
    pub limit: f64,
    pub risk: f64,
    pub pass: Option<Pass<'a>>,
    pub next: Option<Next>,
}

/// Halves go up, as `Math.round` has it.
pub fn round(v: f64) -> f64 {
    let f = v.floor();
    if v - f >= 0.5 { f + 1. } else { f }
}

fn next_pass<'a>(j: &'a Journey, t: &Trip, now: f64) -> Option<Pass<'a>> {
    let (current, target) = (&j.stations[t.current], &j.stations[t.target]);
    let station = j.stations.get(t.current + 1..t.target)?.iter().find(|s| s.d > t.position)?;
    let distance = station.d - t.position;
    let pass = |time, basis| Some(Pass { name: &station.name, distance, time, basis });
    let exact = j.service.as_ref().and_then(|s| s.passes.get(&station.i)).filter(|&&t| t != 0.);
    if let Some(&time) = exact {
        return pass(time, Basis::Timetable);
    }
    if let (Some(from), Some(to)) = (t.departure(j), t.arrival(j))
        && target.d > current.d
    {
        let fraction = (station.d - current.d) / (target.d - current.d);
        let span = if to < from { to + 86400. - from } else { to - from };
        if span > 0. {
            return pass(round(from + span * fraction), Basis::Estimate);
        }
    }
    // Free drive has no target time. Assume immediate departure with
    // moderate acceleration, then cruise at the suggested speed.
    let v = t.speed;
    let cruise = v.max(t.suggested / 3.6).max(1.);
    const A: f64 = 0.8;
    let time = (cruise.min((v * v + 2. * A * distance).sqrt()) - v) / A;
    let beyond = (distance - v * time - A * time * time / 2.).max(0.);
    pass(round(now + time + beyond / cruise), Basis::Forecast)
}

/// `now` in seconds of the day.
pub fn read<'a>(j: &'a Journey, t: &Trip, now: f64) -> Guide<'a> {
    let risk_limit = if t.derail_risk > 0. { t.derail_limit } else { 0. };
    let risk = if t.phase == Phase::Driving && t.velocity() > risk_limit { t.derail_risk } else { 0. };
    let limit = match &t.terminal {
        Some(s) => s.limit,
        None if risk > 0. => risk_limit,
        None => t.line_speed,
    };
    let change = match t.terminal {
        Some(_) => Some(Change { at: j.stations[j.last()].d, limit: 0., kind: LimitKind::Stop }),
        None => j.changes.get(j.changes.partition_point(|c| c.at <= t.position)).copied(),
    };
    let next = change.map(|c| {
        let distance = (c.at - t.position).max(0.);
        let target = c.limit / 3.6;
        // Allow three seconds to react before moderate service braking.
        let decelerate = c.at <= j.stations[t.target].d
            && t.speed > target
            && distance <= (t.speed * t.speed - target * target) / 1.32 + t.speed * 3.;
        Next { kind: c.kind, limit: c.limit, distance, decelerate }
    });
    Guide { limit, risk, pass: next_pass(j, t, now), next }
}
