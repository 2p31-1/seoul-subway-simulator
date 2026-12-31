//! Distance and speed along one timetable leg, in SI units. Acceleration is
//! continuous at every join, including pass points and repeated station calls.
//! See docs/visible-train-motion.md for the assumptions and the limits of the model.
use crate::seoul::dynamics::Ratings;

const JERK: f64 = 0.90;
const COAST: f64 = 0.025;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Limits {
    pub accel: f64,
    pub brake: f64,
    pub vmax: f64,
    /// kW/t = W/kg. A conservative bound on net accelerating power.
    pub power_per_tonne: f64,
}

impl Limits {
    pub(crate) fn route(code: &str, max_kmh: f64, drive: Ratings) -> Self {
        let mut limits = match code {
            // GTX-A has a different motor rating and a 180 km/h service
            // ceiling. Never use the design speed as a running limit.
            "Ko" | "KoS" => Self {
                accel: drive.accel / 3.6,
                brake: drive.service(),
                vmax: 180. / 3.6,
                power_per_tonne: drive.base * drive.accel / 3.6,
            },
            _ => Self::metro(),
        };
        if max_kmh > 0. {
            limits.vmax = limits.vmax.min(max_kmh / 3.6);
        }
        limits
    }

    pub(crate) fn line(line: &crate::lines::Line) -> Self {
        Self::route(&line.code, line.max, line.drive)
    }

    pub fn metro() -> Self {
        Self { accel: 3. / 3.6, brake: 3.5 / 3.6, vmax: 120. / 3.6, power_per_tonne: 9.17 }
    }
}

/// One speed change from rest. Short changes have a triangular rather than
/// trapezoidal acceleration trace. The time reverse is the stopping curve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ramp {
    speed: f64,
    pub duration: f64,
    rise: f64,
}

impl Ramp {
    pub fn new(speed: f64, accel: f64) -> Self {
        if speed <= 0. {
            return Self { speed: 0., duration: 0., rise: 0. };
        }
        let a = accel.min((speed * JERK).sqrt());
        let rise = a / JERK;
        Self { speed, duration: speed / a + rise, rise }
    }

    pub fn sample(&self, t: f64) -> (f64, f64) {
        let t = t.max(0.);
        let r = self.rise;
        if t >= self.duration {
            (self.speed * (t - 0.5 * self.duration), self.speed)
        } else if t < r {
            (JERK * t.powi(3) / 6., JERK * t * t / 2.)
        } else if t <= self.duration - r {
            let q = t - r;
            (JERK * r * (r * r / 6. + 0.5 * q * (r + q)), JERK * r * (q + 0.5 * r))
        } else {
            let u = self.duration - t;
            (self.speed * (t - 0.5 * self.duration) + JERK * u.powi(3) / 6., self.speed - JERK * u * u / 2.)
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Change {
    from: f64,
    to: f64,
    curve: Ramp,
}

impl Change {
    fn new(from: f64, to: f64, a: f64) -> Self {
        Self { from, to, curve: Ramp::new((to - from).abs(), a) }
    }

    fn length(&self) -> f64 {
        0.5 * (self.from + self.to) * self.curve.duration
    }

    fn sample(&self, t: f64) -> (f64, f64) {
        let (x, v) = self.curve.sample(t);
        let sign = if self.to < self.from { -1. } else { 1. };
        (self.from * t + sign * x, self.from + sign * v)
    }
}

/// The second traction range uses the power available at its highest speed.
/// Start at full effort rather than using the reduced high-speed effort at rest.
fn changes(entry: f64, peak: f64, drift: f64, exit: f64, l: Limits) -> [Change; 4] {
    let knee = (l.power_per_tonne / l.accel).max(entry).min(peak);
    let effort = l.accel.min(l.power_per_tonne / peak.max(1e-9));
    [
        Change::new(entry, knee, l.accel),
        Change::new(knee, peak, effort),
        Change::new(peak, drift, COAST),
        Change::new(drift, exit, l.brake),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Plan {
    pub duration: f64,
    pub entry: f64,
    pub exit: f64,
    distance: f64,
    peak: f64,
    drift: f64,
    cruise: f64,
    limits: Limits,
}

impl Plan {
    pub fn transition_distance(entry: f64, exit: f64, limits: Limits) -> f64 {
        let top = entry.max(exit);
        changes(entry, top, top, exit, limits).iter().map(Change::length).sum()
    }

    /// Find the profile that fits both end positions. Zero requested time means
    /// earliest possible arrival. Never increase acceleration to regain lost time.
    pub fn new(distance: f64, requested: f64, entry: f64, exit: f64, limits: Limits) -> Self {
        let distance = distance.max(0.);
        if distance == 0. {
            return Self { duration: requested.max(0.), entry: 0., exit: 0., distance, peak: 0., drift: 0., cruise: requested.max(0.), limits };
        }
        let mut entry = entry.clamp(0., limits.vmax);
        let mut exit = exit.clamp(0., limits.vmax);
        // For callers without a look-ahead. Timetabled runs choose joint speeds
        // before planning either leg and must not rely on this fallback.
        while Self::transition_distance(entry, exit, limits) > distance {
            entry *= 0.5;
            exit *= 0.5;
        }
        let make = |peak: f64, drop: f64| {
            let drift = (peak - drop).max(exit);
            let parts = changes(entry, peak, drift, exit, limits);
            let length: f64 = parts.iter().map(Change::length).sum();
            let moving: f64 = parts.iter().map(|p| p.curve.duration).sum();
            let cruise = (distance - length) / peak.max(1e-12);
            Self { entry, exit, peak, drift, cruise, duration: moving + cruise, distance, limits }
        };
        let floor = entry.max(exit);
        let solve = |drop: f64| {
            let mut lo = floor;
            let mut hi = limits.vmax;
            let mut best = make(hi, drop);
            if best.cruise >= 0. && best.duration >= requested {
                return best;
            }
            best = make(lo, drop);
            // A higher crest consumes more space; for a fixed distance it
            // shortens the run until the two ramps meet or the line cap binds.
            for _ in 0..44 {
                let mid = 0.5 * (lo + hi);
                let p = make(mid, drop);
                if p.cruise < 0. || p.duration < requested {
                    hi = mid;
                } else {
                    lo = mid;
                    best = p;
                }
            }
            best
        };
        let mut plan = solve(0.);
        if (plan.duration - requested).abs() < 1e-6 {
            // Spend some slack running without traction. Re-solve instead of
            // subtracting the lost speed from the last sample or from the dwell.
            let drop = (plan.cruise * COAST * 0.35).min(0.10 * (plan.peak - exit));
            if drop > 0.01 {
                let coasting = solve(drop);
                if coasting.cruise >= 0. && (coasting.duration - requested).abs() < 1e-6 {
                    plan = coasting;
                }
            }
            plan.duration = requested;
        }
        plan
    }

    pub fn sample(&self, t: f64) -> (f64, f64) {
        if t <= 0. {
            return (0., self.entry);
        }
        if t >= self.duration {
            return (self.distance, self.exit);
        }
        let mut x = 0.;
        let mut time = t;
        for (i, part) in changes(self.entry, self.peak, self.drift, self.exit, self.limits).iter().enumerate() {
            if i == 2 {
                if time <= self.cruise {
                    return (x + self.peak * time, self.peak);
                }
                time -= self.cruise;
                x += self.peak * self.cruise;
            }
            if time <= part.curve.duration {
                let (dx, v) = part.sample(time);
                return (x + dx, v);
            }
            time -= part.curve.duration;
            x += part.length();
        }
        (self.distance, self.exit)
    }
}

// Calls in the source file still contain station *indices*, not metres. Only
// calls projected onto a track get this derived timetable. The first call
// owns the slice so cloning a service for its signal table is cheap.
use super::{Call, Counterpart, Track};
use std::sync::Arc;

#[derive(Debug, Clone, Copy)]
struct Event {
    arrive: f64,
    leave: f64,
    next: Option<Plan>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Projection(Option<Arc<[Event]>>);

fn limit(track: &Track, a: f64, b: f64, vmax: f64, circle: bool) -> f64 {
    let (mut lo, mut hi) = (a.min(b), a.max(b));
    if circle && let Some(last) = track.stops.last().filter(|s| s.d > 0.) {
        // A lap can extend by one station on either side of the origin.
        let shift = (lo / last.d).floor() * last.d;
        lo -= shift;
        hi -= shift;
    }
    let begin = track.zones.partition_point(|z| z[0] <= lo).saturating_sub(1);
    let mut cap = vmax;
    for z in &track.zones[begin..] {
        if z[0] >= hi { break; }
        if z[2] > 0. { cap = cap.min(z[2] / 3.6); }
    }
    cap
}

fn scheduled(c: &Call) -> f64 {
    if c.arr > 0. { c.arr } else { c.dep }
}

fn events(calls: &[Call], base: Limits, cap: impl Fn(usize) -> f64, initial: Option<(f64, f64)>) -> Vec<Event> {
    if calls.is_empty() { return Vec::new(); }
    let n = calls.len();
    let mut speeds = vec![0.; n];
    let mut limits = Vec::with_capacity(n - 1);
    // Choose the *same* speed at each through call for both adjacent legs.
    // Bound it by the weaker of the two limits, and leave enough space to
    // reach it even if the neighbouring call is a stop.
    let mut before = base.vmax;
    for (i, pair) in calls.windows(2).enumerate() {
        let l = Limits { vmax: cap(i).min(base.vmax), ..base };
        limits.push(l);
        let d = (pair[1].station - pair[0].station).abs();
        let dt = scheduled(&pair[1]) - pair[0].dep;
        let mut pass = if dt > 0. { (d / dt).min(l.vmax) } else { l.vmax };
        while Plan::transition_distance(0., pass, l).max(Plan::transition_distance(pass, 0., l)) > d {
            pass *= 0.9;
        }
        if i > 0 && pair[0].arr == 0. {
            speeds[i] = before.min(pass);
        }
        before = pass;
    }
    if n > 1 && calls[n - 1].arr == 0. {
        speeds[n - 1] = before;
    }
    let mut arrive = scheduled(&calls[0]);
    if let Some((depart, speed)) = initial {
        arrive = depart;
        speeds[0] = speed;
    }
    let mut out = Vec::with_capacity(n);
    for (i, c) in calls.iter().enumerate() {
        let stand = if c.arr > 0. { (c.dep - c.arr).max(0.) } else { 0. };
        // Recover only spare dwell. Never depart before the published time,
        // and leave time for the door cycle when late.
        let leave = if i == 0 && initial.is_some() {
            arrive
        } else {
            (arrive + stand.min(10.)).max(c.dep)
        };
        let next = calls.get(i + 1).map(|b| {
            let d = (b.station - c.station).abs();
            Plan::new(d, scheduled(b) - leave, speeds[i], speeds[i + 1], limits[i])
        });
        out.push(Event { arrive, leave, next });
        if let Some(plan) = next {
            arrive = leave + plan.duration;
        }
    }
    out
}

pub(crate) fn project(calls: &mut [Call], track: &Track, base: Limits, circle: bool, initial: Option<(f64, f64)>) {
    if calls.len() < 2 { return; }
    let schedule = events(calls, base, |i| limit(track, calls[i].station, calls[i + 1].station, base.vmax, circle), initial);
    calls[0].projection = Projection(Some(schedule.into()));
}

/// Keep the same clock when the scene changes the train number at Seongsu.
pub(super) fn transfer(source: &[Call], at: usize, to: &mut [Call]) {
    if let Some(events) = source[0].projection.0.as_deref() {
        let mut slice = events[at..at + to.len()].to_vec();
        if to[0].arr == 0. { slice[0].arrive = slice[0].leave; }
        to[0].projection = Projection(Some(slice.into()));
    }
}

pub(crate) fn actual(calls: &[Call], i: usize) -> (f64, f64) {
    let row = match calls[0].projection.0.as_deref() {
        Some(s) => s[i],
        None => events(calls, Limits::metro(), |_| Limits::metro().vmax, None)[i],
    };
    (row.arrive, row.leave)
}

pub(super) fn sample(calls: &[Call], time: f64, reverse: bool, cut_pass: bool) -> Option<Counterpart> {
    let first = calls.first()?;
    let last = calls.last()?;
    if time < scheduled(first) { return None; }
    let raw;
    let clock = if let Some(s) = first.projection.0.as_deref() {
        s
    } else {
        // Small synthetic and off-network runs have no track projection.
        raw = events(calls, Limits::metro(), |_| Limits::metro().vmax, None);
        &raw
    };
    let end = clock[calls.len() - 1].leave;
    if time < clock[0].arrive || time > end || cut_pass && last.arr == 0. && time >= end {
        return None;
    }
    let i = clock[..calls.len()].partition_point(|e| e.arrive <= time).checked_sub(1)?;
    let event = &clock[i];
    let c = &calls[i];
    if time <= event.leave {
        let passing = c.arr == 0. && (i > 0 || event.next.is_some_and(|p| p.entry > 0.));
        let speed = if passing {
            event.next.map_or_else(|| clock[i-1].next.unwrap().exit, |p| p.entry)
        } else { 0. };
        return Some(Counterpart {
            at: c.station, v: speed, dwell: event.leave - time,
            since: if c.arr > 0. { time - event.arrive } else if passing { 0. } else { f64::INFINITY },
        });
    }
    let delta = calls.get(i + 1)?.station - c.station;
    if if reverse { delta > 0. } else { delta < 0. } {
        return None; // discontinuity at the circular line origin
    }
    let (x, v) = event.next?.sample(time - event.leave);
    Some(Counterpart { at: c.station + delta.signum() * x, v, dwell: 0., since: 0. })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_effort_and_power_taper_join_coasting_without_exceeding_jerk() {
        let l = Limits::metro();
        let p = Plan::new(1000., 100., 0., 0., l);
        assert_eq!(p.duration, 100.);
        assert!(p.peak > l.power_per_tonne / l.accel && p.drift < p.peak);
        let mut x = 0.;
        let mut v: f64 = 0.;
        let mut a: f64 = 0.;
        let h: f64 = 1. / 32.;
        let mut coast = 0;
        for j in 1..=3200 {
            let (next, speed) = p.sample(j as f64 * h);
            let accel = (speed - v) / h;
            assert!(next >= x && speed >= 0. && speed <= l.vmax);
            assert!(accel <= l.accel + 1e-8 && accel >= -l.brake - 1e-8);
            assert!(accel * speed <= l.power_per_tonne + 1e-8);
            assert!((accel - a).abs() <= h * JERK + 1e-8);
            assert!((next - x - 0.5 * h * (v + speed)).abs() <= h.powi(3) * JERK / 12. + 1e-8);
            if (accel + COAST).abs() < 1e-8 { coast += 1; }
            (x, v, a) = (next, speed, accel);
        }
        assert!(coast > 100);
        assert_eq!((x, v), (1000., 0.));
    }

    #[test]
    fn gtx_a_uses_its_own_drive_on_both_parts_of_the_line() {
        for code in ["Ko", "KoS"] {
            let l = Limits::route(code, 198., Ratings::of(code));
            assert_eq!((l.accel, l.brake, l.vmax), (2.5 / 3.6, 3. / 3.6, 50.));
            assert!((l.power_per_tonne - 13.4).abs() < 1e-9);
            let mut calls = [Call::new(0., 0., 600.), Call::new(10000., 0., 790.), Call::new(20000., 975., 0.)];
            let track = Track { zones: vec![[0., 1., 180.], [14000., 1., 144.]], ..Track::default() };
            project(&mut calls, &track, l, false, None);
            let pass = actual(&calls, 1).0;
            let end = actual(&calls, 2).0;
            let at = |t| super::sample(&calls, t, false, false).unwrap();
            assert_eq!((at(pass).at, at(pass).v), (10000., 40.));
            let mut fastest: f64 = 0.;
            let mut old = 0.;
            let mut previous = 0.;
            for tick in 0..=((end - 600.) * 8.).floor() as usize {
                let p = at(600. + tick as f64 / 8.);
                let a = (p.v - old) * 8.;
                assert!(a >= -l.brake - 1e-7 && a <= l.accel + 1e-7);
                assert!((a - previous).abs() * 8. <= 1.);
                assert!(p.v <= if p.at >= 10000. { 40. } else { 50. });
                fastest = fastest.max(p.v);
                (old, previous) = (p.v, a);
            }
            assert!(fastest > Limits::metro().vmax);
            assert_eq!((at(end).at, at(end).v), (20000., 0.));
            assert_eq!(Limits::route(code, 108., Ratings::of(code)).vmax, 30.);
        }
    }

    #[test]
    fn a_lower_limit_moves_the_pass_and_last_call_but_not_the_source_timetable() {
        let track = Track { zones: vec![[0., 0., 80.], [600., 0., 36.], [750., 0., 80.]], ..Track::default() };
        for reverse in [false, true] {
            let (a, b) = if reverse { (2000., 0.) } else { (0., 2000.) };
            let mut calls = [Call::new(a, 0., 120.), Call::new(1000., 0., 170.), Call::new(b, 220., 0.)];
            project(&mut calls, &track, Limits::route("K2", 70., Ratings::default()), false, None);
            let pass = actual(&calls, 1).1;
            let finish = actual(&calls, 2).0;
            assert_eq!((calls[1].dep, calls[2].arr), (170., 220.));
            assert!(finish > 220.);
            let pos = |t| super::sample(&calls, t, reverse, false).unwrap();
            let q = pos(pass);
            assert!(q.at == 1000. && q.v > 0. && q.v <= 10. && q.dwell == 0.);
            for j in 0..((finish - 120.) * 10.) as i32 {
                let t = pos(120. + j as f64 / 10.);
                assert!(t.v <= 70. / 3.6);
                if (600. ..750.).contains(&t.at) { assert!(t.v <= 10.); }
            }
            assert_eq!((pos(finish).at, pos(finish).v), (b, 0.));
        }
    }
}
