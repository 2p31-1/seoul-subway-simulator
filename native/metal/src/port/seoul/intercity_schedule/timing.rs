//! Keep the published calls intact for train numbers, signs and coupled sets.
//! The same fitted visits drive the map, signals, formation and platform doors.
use super::{Call, DAY_SECONDS, Days, IntercityClock, IntercityKind, Path, clock_of};
use crate::seoul::service::motion::{Limits, Plan, Ramp};
use std::borrow::Cow;
use std::ops::Deref;
use std::sync::Arc;

impl IntercityKind {
    /// KORAIL vehicle guides (keys 847, 1505, 2731, 1507, 1510 and 2732).
    /// Output over unladen mass is an upper bound. The two EMUs use the
    /// EMU-250 estimate, Maeum uses Saemaeul effort, SRT uses Sancheon.
    /// See docs/visible-train-motion.md for approximations and sources.
    pub(crate) fn limits(self) -> Limits {
        // SI acceleration and service braking, operating km/h, kW and tonnes.
        let (accel, brake, kmh, kw, tonnes) = match self {
            Self::Ktx => (0.45, 0.70, 305., 13560., 701.),
            Self::Sancheon => (0.45, 0.70, 305., 8800., 403.),
            Self::Srt => (0.45, 0.70, 300., 8800., 406.),
            Self::Eum => (0.55, 0.70, 260., 6080., 318.),
            Self::Cheongryong => (0.55, 0.70, 320., 9120., 425.),
            Self::Itx => (2.5 / 3.6, 3. / 3.6, 150., 3000., 267.),
            Self::Cheongchun => (0.55, 3. / 3.6, 180., 4000., 360.),
            Self::Maeum => (2.5 / 3.6, 3. / 3.6, 150., 2000., 205.),
            // KORAIL, 2008-04-29, 8 coaches (334 t) to 150 km/h in about
            // 90 s. Estimate the start with six coaches and the 88 t engine.
            Self::Mugunghwa => (0.50, 0.60, 150., 5200., 88. + 334. * 6. / 8.),
        };
        // With just nameplate power and mass the 0–300 km/h times
        // would be 270.10 and 241.46 s. Fit only those two published
        // runs (365 and 316 s, KORAIL key 847). For the two ramps of
        // Plan, V = 300 / 3.6, knee k = P / a and jerk J = 0.90:
        // T = k/a + a/J + (V-k)*V/(a*k) + a*k/(V*J).
        // The smaller root gives effective net kW/t above the knee.
        // Neither the knee nor intermediate times are measurements.
        let rated: f64 = kw / tonnes;
        let power_per_tonne = match self {
            Self::Ktx => rated.min(14.537_161_925),
            Self::Sancheon => rated.min(16.592_669_741),
            _ => rated,
        };
        Limits { accel, brake, vmax: kmh / 3.6, power_per_tonne }
    }
}

const EXTEND: f64 = 80.;
const DWELL: f64 = 15.;
/// Keep time to open, close and prove the doors even on a tight leg.
const MIN_HALF: f64 = 5.;

#[derive(Clone, Debug)]
struct Visit {
    at: f64,
    pass: bool,
    speed: f64,
    arrival: f64,
    departure: f64,
    next: Option<Plan>,
}

#[derive(Debug)]
struct Schedule {
    published: Vec<Call>,
    visits: Vec<Visit>,
    approach: Ramp,
    departure: Ramp,
    delay: f64,
}

/// An immutable list of original calls together with its fitted running times.
/// Copies of a path share the plan, including after a day or direction change.
#[derive(Clone, Debug)]
pub struct Calls(Arc<Schedule>);

impl Deref for Calls {
    type Target = [Call];
    fn deref(&self) -> &[Call] { &self.0.published }
}

impl<'a> IntoIterator for &'a Calls {
    type Item = &'a Call;
    type IntoIter = std::slice::Iter<'a, Call>;
    fn into_iter(self) -> Self::IntoIter { self.iter() }
}

impl PartialEq for Calls {
    fn eq(&self, other: &Self) -> bool { self.0.published == other.0.published }
}

impl Path {
    /// Worst time lost after reducing the estimated dwell, in seconds.
    pub fn delay(&self) -> f64 { self.calls.0.delay }
}

/// Both adjoining legs must be able to use this speed. Include enough room
/// to start from or brake to rest even if the other end is itself a pass.
fn pass_speed(a: Call, b: Call, entering: bool, limits: Limits) -> f64 {
    let distance = (a.at - b.at).abs();
    let mut high = (distance / (b.time - a.time)).min(limits.vmax);
    let fits = |v| {
        let (u, w) = if entering { (0., v) } else { (v, 0.) };
        Plan::transition_distance(u, w, limits) <= distance
    };
    if fits(high) {
        return high;
    }
    let mut low = 0.;
    for _ in 0..40 {
        let mid = (low + high) * 0.5;
        if fits(mid) { low = mid } else { high = mid }
    }
    low
}

impl Calls {
    pub fn new(published: Vec<Call>, kind: IntercityKind) -> Self {
        let limits = kind.limits();
        let mut visits: Vec<Visit> = Vec::with_capacity(published.len());
        let mut delay = 0f64;
        let mut i = 0;
        while i < published.len() {
            let first = published[i];
            // rest() adds a second timestamp at the same platform.
            while i + 1 < published.len() && published[i + 1].at == first.at {
                i += 1;
            }
            let last = published[i];
            let mut speed = 0.;
            if first.pass {
                speed = limits.vmax;
                if i > 0 {
                    speed = speed.min(pass_speed(published[i - 1], first, true, limits));
                }
                if let Some(&next) = published.get(i + 1) {
                    speed = speed.min(pass_speed(last, next, false, limits));
                }
            }
            visits.push(Visit {
                at: first.at, pass: first.pass, speed,
                arrival: first.time, departure: last.time, next: None,
            });
            i += 1;
        }
        if let Some(first) = visits.first_mut().filter(|v| !v.pass) {
            first.arrival -= DWELL;
        }
        for i in 1..visits.len() {
            let (done, todo) = visits.split_at_mut(i);
            let (a, b) = (&mut done[i - 1], &mut todo[0]);
            let half = ((b.arrival - a.departure) / 6.).clamp(MIN_HALF, DWELL);
            let (after, before) = (if a.pass { 0. } else { half }, if b.pass { 0. } else { half });
            let min_dwell = if a.pass { 0. } else { 2. * MIN_HALF };
            let mut start = (a.departure + after).max(a.arrival + min_dwell);
            let requested = b.arrival - before - start;
            let plan = Plan::new((b.at - a.at).abs(), requested.max(0.), a.speed, b.speed, limits);
            debug_assert_eq!((plan.entry, plan.exit), (a.speed, b.speed));
            // Draw from the two dwell margins together. Never move a pass
            // independently of the arrival on its incoming leg.
            let early = (start - (a.departure + after.min(MIN_HALF)).max(a.arrival + min_dwell)).max(0.);
            let late = (before - MIN_HALF).max(0.);
            let excess = (plan.duration - requested).max(0.);
            if early + late > 0. {
                start -= early * (excess / (early + late)).min(1.);
            }
            a.departure = start;
            a.next = Some(plan);
            delay = delay.max(excess - early - late);
            b.arrival = start + plan.duration;
        }
        if let Some(last) = visits.last_mut() {
            last.departure = if last.pass { last.arrival } else { (last.departure + DWELL).max(last.arrival + 2. * MIN_HALF) };
        }
        // There is no next time anchor outside the data. Run up to at most
        // 90 km/h, staying in the constant-effort range even for the last car.
        let approach = Ramp::new(limits.vmax.min(25.), limits.brake);
        let departure = Ramp::new(limits.vmax.min(25.).min(limits.power_per_tonne / limits.accel), limits.accel);
        Self(Arc::new(Schedule { published, visits, approach, departure, delay }))
    }

    fn service_time(&self, days: Days, clock: IntercityClock) -> Option<f64> {
        let previous = clock.time < self.first()?.time - EXTEND;
        days.runs_on(clock.day - previous as i64).then_some(clock.time + if previous { DAY_SECONDS } else { 0. })
    }

    /// Speed is positive in the running direction.
    fn sample(&self, forward: f64, time: f64) -> Option<(f64, f64)> {
        let visits = &self.0.visits;
        let (first, last) = (visits.first()?, visits.last()?);
        if time < self.first()?.time - EXTEND || time > last.departure + EXTEND - if last.pass { 0. } else { DWELL } {
            return None;
        }
        if time < first.arrival || time > last.departure {
            let (end, sign, t, ramp) = if time < first.arrival {
                (first, -1., first.arrival - time, self.0.approach)
            } else {
                (last, 1., time - last.departure, self.0.departure)
            };
            let (x, v) = if end.pass { (end.speed * t, end.speed) } else { ramp.sample(t) };
            return Some((end.at + forward * sign * x, v));
        }
        let i = visits.partition_point(|v| v.arrival <= time).checked_sub(1)?;
        let visit = &visits[i];
        if time <= visit.departure {
            return Some((visit.at, visit.speed));
        }
        let (x, v) = visit.next?.sample(time - visit.departure);
        Some((visit.at + forward * x, v))
    }

    fn stands(&self) -> impl Iterator<Item = (f64, [f64; 2])> + '_ {
        self.0.visits.iter().filter(|v| !v.pass).map(|v| (v.at, [v.arrival, v.departure]))
    }

    /// Planned departure relative to the current service day, including
    /// an extended terminal stand and a delay carried through midnight.
    pub(crate) fn until_departure(&self, at: f64, days: Days, clock: IntercityClock) -> Option<f64> {
        let time = self.service_time(days, clock)?;
        self.stands().find(|s| s.0 == at).map(|s| s.1[1] - time)
    }

    pub(crate) fn pace(&self, days: Days, clock: IntercityClock) -> Option<f64> {
        self.sample(1., self.service_time(days, clock)?).map(|s| s.1)
    }
}

/// Older callers also supply individual calls without a train type. Keep
/// accepting them, using the KTX ceiling. Production paths carry their type.
pub trait Timetable {
    fn timed(&self) -> Cow<'_, Calls>;
}
impl Timetable for Calls {
    fn timed(&self) -> Cow<'_, Calls> { Cow::Borrowed(self) }
}
impl Timetable for [Call] {
    fn timed(&self) -> Cow<'_, Calls> { Cow::Owned(Calls::new(self.to_vec(), IntercityKind::Ktx)) }
}
impl Timetable for Vec<Call> {
    fn timed(&self) -> Cow<'_, Calls> { self.as_slice().timed() }
}
impl<const N: usize> Timetable for [Call; N] {
    fn timed(&self) -> Cow<'_, Calls> { self.as_slice().timed() }
}

pub fn intercity_position(calls: &(impl Timetable + ?Sized), forward: f64, time: f64) -> Option<f64> {
    calls.timed().sample(forward, time).map(|s| s.0)
}

pub fn position_on_day(calls: &(impl Timetable + ?Sized), forward: f64, days: Days, clock: IntercityClock) -> Option<f64> {
    let calls = calls.timed();
    calls.sample(forward, calls.service_time(days, clock)?).map(|s| s.0)
}

pub fn standing(calls: &(impl Timetable + ?Sized), days: Days, clock: IntercityClock) -> Option<[f64; 2]> {
    let calls = calls.timed();
    let time = calls.service_time(days, clock)?;
    calls.stands().find_map(|(_, [from, to])| (time >= from && time <= to).then_some([time - from, to - time]))
}

pub fn stands_at(path: &Path, stop: f64, service: Option<Option<f64>>, time: f64) -> Vec<[f64; 2]> {
    let Some((_, [from, to])) = path.calls.stands().find(|s| (s.0 - stop).abs() < 1.) else { return vec![] };
    let today = (time / DAY_SECONDS).floor();
    let days = [today - 1., today, today + 1.].into_iter().filter(|day| path.days.runs_on(clock_of(service, day * DAY_SECONDS).day));
    days.map(|day| [from, to].map(|t| t + day * DAY_SECONDS)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use IntercityKind::*;

    fn call(at: f64, time: f64, pass: bool) -> Call { Call { at, time, pass } }

    #[test]
    fn acceleration_to_300_uses_only_the_two_korail_reference_runs() {
        for (kind, seconds) in [(Ktx, 365.), (Sancheon, 316.)] {
            let target = 300. / 3.6;
            let limits = Limits { vmax: target, ..kind.limits() };
            assert_eq!(limits.accel, 0.45);
            // Force a long cruise at exactly the reference speed. A run
            // peaking at 305 would have a different high-speed effort.
            let plan = Plan::new(100_000., 0., 0., 0., limits);
            assert!(plan.sample(seconds - 0.01).1 < target - 1e-6);
            assert!((plan.sample(seconds + 0.01).1 - target).abs() < 1e-9);
        }
        assert_eq!(Srt.limits().power_per_tonne, 8800. / 406.);
    }

    #[test]
    fn a_tight_leg_uses_dwell_then_runs_late_without_breaking_a_pass() {
        let fastest = Plan::new(20_000., 0., 0., 0., Ktx.limits()).duration;
        for (margin, delay) in [(20., 0.), (-15., 25.)] {
            let end = 100. + fastest + margin;
            let calls = Calls::new(vec![call(0., 100., false), call(20_000., end, false)], Ktx);
            let [a, b] = [&calls.0.visits[0], &calls.0.visits[1]];
            assert!((calls.0.delay - delay).abs() < 1e-6);
            assert!(a.departure >= 105. && a.departure < 115.);
            assert!(b.departure - b.arrival >= 10.);
            assert!((b.arrival - a.departure - fastest).abs() < 1e-6);
            assert_eq!(calls.sample(1., b.arrival), Some((20_000., 0.)));
        }
        let calls = Calls::new(vec![call(0., 100., false), call(500., 105., true), call(6000., 700., false)], Itx);
        let pass = &calls.0.visits[1];
        assert!(calls.0.delay > 0. && pass.speed > 0.);
        assert_eq!(pass.arrival, pass.departure);
        assert_eq!(pass.speed, calls.0.visits[0].next.unwrap().exit);
        assert_eq!(pass.speed, pass.next.unwrap().entry);
    }

    #[test]
    fn positions_respect_the_same_limits_at_the_ends_passes_and_doors() {
        const DT: f64 = 0.1;
        for kind in [Ktx, Sancheon, Eum, Cheongryong, Srt, Itx, Cheongchun, Maeum, Mugunghwa] {
            let limits = kind.limits();
            for sign in [1., -1.] {
                let calls = Calls::new(vec![
                    call(0., 86100., false), call(sign * 13_000., 86500., true),
                    call(sign * 20_000., 86700., false), call(sign * 25_000., 86900., true),
                ], kind);
                let mut previous = None;
                let mut last_accel: Option<f64> = None;
                let until = calls.0.visits.last().unwrap().departure + EXTEND;
                let mut seen = 0;
                for i in 0..=((until - 86020.) / DT).floor() as usize {
                    let t = 86020. + i as f64 * DT;
                    let clock = clock_of(Some(None), t);
                    let (x, v) = calls.sample(sign, t).unwrap();
                    assert_eq!(position_on_day(&calls, sign, Days(2), clock), Some(x));
                    if standing(&calls, Days(2), clock).is_some() {
                        seen += 1;
                        assert_eq!(v, 0.);
                    }
                    assert!((-1e-8..=limits.vmax + 1e-8).contains(&v));
                    if let Some(old) = previous {
                        let accel: f64 = (v - old) / DT;
                        assert!((-limits.brake - 1e-7..=limits.accel + 1e-7).contains(&accel), "{kind:?} {t} {accel}");
                        if let Some(a) = last_accel {
                            assert!((accel - a).abs() <= DT + 1e-6, "{kind:?} {t} {a} {accel}");
                        }
                        last_accel = Some(accel);
                    }
                    previous = Some(v);
                }
                assert!(seen >= 200);
            }
        }
    }
}
