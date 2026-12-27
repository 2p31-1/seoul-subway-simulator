//! When the train has to be where, for the driver. docs/driving-timing.md
use crate::course::Course;
use crate::js;
use crate::seoul::dynamics::Ratings;
use crate::simulation::{FAST, Phase, Simulation};

/// Seconds from the button until the train can start: the doors, the buzzer
/// and a breath.
pub const CLOSING: f64 = 4.5;
/// Stop in seconds on a trip without a timetable.
const DWELL: f64 = 30.;
/// Usual starting and braking in m/s².
const PULL: f64 = 0.75;

/// Times are seconds of the day, beyond 86400 after midnight.
#[derive(Clone, Debug, PartialEq)]
pub struct Timing {
    /// The station where it stands or which comes next, by place on the course.
    pub at: usize,
    pub station: String,
    pub stops: bool,
    /// Also when it passes.
    pub arrive: Option<f64>,
    /// When the doors have to begin to close.
    pub close: Option<f64>,
    pub depart: Option<f64>,
    pub dwell: Option<f64>,
    /// Seconds behind the timetable, negative before it.
    pub late: Option<f64>,
    /// Made from usual running times, not from a timetable.
    pub estimated: bool,
}

/// Seconds at the usual speeds from the start of the course, every 10 m, and
/// the train if it is long in getting up to speed.
struct Pace(Vec<f64>, Option<Ratings>);
impl Pace {
    fn new(c: &Course) -> Self {
        let mut out = vec![0.];
        for i in 1..=(c.length / 10.).ceil() as usize {
            out.push(out[i - 1] + 10. / (c.suggested(i as f64 * 10.) / 3.6).max(4.));
        }
        Self(out, Some(c.line.drive).filter(|_| c.line.max > FAST))
    }
    fn at(&self, d: f64) -> f64 {
        let t = (d / 10.).clamp(0., (self.0.len() - 1) as f64);
        let i = (t as usize).min(self.0.len().saturating_sub(2));
        self.0[i] + (self.0.get(i + 1).unwrap_or(&self.0[i]) - self.0[i]) * (t - i as f64)
    }
    /// Seconds from a stop to `d` on the way to the next stop.
    fn ride(&self, from: f64, to: f64, d: f64) -> f64 {
        let whole = self.at(to) - self.at(from);
        let v = ((to - from) / whole).min((PULL * (to - from)).sqrt());
        // In a mean over the way up to that speed.
        let pull = self.1.map_or(PULL, |train| js::min(PULL, v / (2. * train.climb(0., v))));
        let lost = v / (2. * pull);
        let (gone, left) = ((d - from).max(0.), (to - d).max(0.));
        let near = v * v / (2. * PULL);
        if left < near {
            whole + lost + v / (2. * PULL) - (2. * left / PULL).sqrt()
        } else if gone < v * v / (2. * pull) {
            (2. * gone / pull).sqrt()
        } else {
            self.at(d) - self.at(from) + lost
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Time {
    arr: Option<f64>,
    dep: Option<f64>,
}

impl Simulation {
    /// Time of the day in seconds: that of the timetable, or the clock.
    pub fn day_time(&self) -> f64 {
        if self.plan.service.is_some() {
            self.service_time()
        } else {
            // Seconds since 1970 in UTC, nine hours behind Seoul.
            (self.environment_start / 1000. + 32400.).rem_euclid(86400.) + self.elapsed
        }
    }
    fn time_at(&self, pace: &Pace, k: usize) -> Time {
        let set = |t: f64| (t != 0. && t.is_finite()).then_some(t);
        if let Some(service) = &self.plan.service {
            let i = self.course.stations[k].i;
            return match service.times.get(&i) {
                Some(call) => Time { arr: set(call.arr), dep: set(call.dep) },
                None => Time { arr: service.pass_times.as_ref().and_then(|p| set(*p.get(&i)?)), dep: None },
            };
        }
        // From the beginning of the trip on, with every stop.
        let start = self.course.travel_index(self.plan.start);
        let d = |k: usize| self.course.stations[k].berth;
        let mut dep = self.day_time() - self.elapsed + self.begun + DWELL;
        let mut arr = None;
        for s in start..k {
            arr = Some(dep + pace.ride(d(s), d(s + 1), d(s + 1)));
            dep = arr.unwrap() + DWELL;
        }
        Time { arr, dep: Some(dep) }
    }
    /// Seconds from now until a trip without a timetable leaves the station at
    /// `k` on the course, less than nothing for one that lies behind.
    pub fn until(&self, k: usize) -> f64 {
        let pace = self.course.memo.get(|| Pace::new(&self.course));
        let d = |k: usize| self.course.stations[k].berth;
        let leg = |s: usize| pace.ride(d(s), d(s + 1), d(s + 1)) + DWELL;
        // The seconds from the first station to a place on the course.
        let at = self.position.clamp(d(0), d(self.course.stations.len() - 1));
        let before = (1..self.course.stations.len()).take_while(|s| d(*s) <= at).count();
        let part = if before + 1 < self.course.stations.len() { (at - d(before)) / (d(before + 1) - d(before)) * leg(before) } else { 0. };
        (0..k).map(leg).sum::<f64>() - (0..before).map(leg).sum::<f64>() - part
    }
    /// The timetable at the next station, or at this one while standing.
    pub fn timing(&self) -> Option<Timing> {
        if matches!(self.phase, Phase::End | Phase::Derailed) {
            return None;
        }
        let pace = self.course.memo.get(|| Pace::new(&self.course));
        let standing = self.stopped();
        let stations = &self.course.stations;
        let at = if standing {
            self.current
        } else {
            (self.current + 1..self.target).find(|k| stations[*k].berth > self.position).unwrap_or(self.target)
        };
        let stops = standing || at == self.target;
        let now = self.day_time();
        let mut time = self.time_at(&pace, at);
        let depart = time.dep.filter(|_| stops && (at != self.last || self.goes_round()));
        let mut estimated = self.plan.service.is_none();
        let late = if standing {
            // Before its time nobody can tell yet.
            depart.map(|t| (now - t).max(0.))
        } else {
            // When it would be at a place between the two stops.
            let (from, to) = (stations[self.current].berth, stations[self.target].berth);
            let (left, due) = (self.time_at(&pace, self.current).dep, self.time_at(&pace, self.target).arr);
            let ends = left.zip(due).filter(|(a, b)| b > a && to > from);
            let when = |d: f64| ends.map(|(a, b)| a + (b - a) * js::max(0., js::min(1., pace.ride(from, to, d) / pace.ride(from, to, to))));
            if !stops && time.arr.is_none() {
                time.arr = when(stations[at].berth);
                estimated = true;
            }
            when(self.position).map(|t| now - t)
        };
        Some(Timing {
            at,
            station: stations[at].stop.name.to_string(),
            stops,
            arrive: time.arr,
            close: depart.map(|t| t - CLOSING),
            depart,
            dwell: depart.zip(time.arr).map(|(d, a)| d - a).filter(|t| *t > 0.),
            late: late.filter(|t| t.is_finite()),
            estimated,
        })
    }
}
