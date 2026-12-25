//! src/seoul/service.ts
use crate::course::Track;
use crate::js;
use crate::lines::{Journey, Vehicle};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

/// Seconds since midnight of the service day. Zero arrival means a pass
/// (except the first row). The optional fields record an inferred overtake.
#[derive(Clone, Debug, PartialEq, Default, Deserialize)]
#[serde(from = "Vec<Value>")]
pub struct Call {
    /// Station index, or distance along the track in `Service`.
    pub station: f64,
    pub arr: f64,
    pub dep: f64,
    pub pass_at: Option<f64>,
    pub other: Option<String>,
    pub leave: Option<f64>,
}
impl Call {
    pub fn new(station: f64, arr: f64, dep: f64) -> Self {
        Self {
            station,
            arr,
            dep,
            ..Self::default()
        }
    }
}
impl From<Vec<Value>> for Call {
    fn from(v: Vec<Value>) -> Self {
        let n = |i: usize| v.get(i).and_then(Value::as_f64);
        Self {
            station: n(0).unwrap_or(f64::NAN),
            arr: n(1).unwrap_or(0.),
            dep: n(2).unwrap_or(0.),
            pass_at: n(3),
            other: v.get(4).and_then(Value::as_str).map(String::from),
            leave: n(5),
        }
    }
}
/// Read from `[number, type, key, dir, calls]`.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Run {
    pub number: String,
    pub type_: String,
    pub key: String,
    pub dir: f64,
    pub calls: Vec<Call>,
}
pub type Runs = Arc<Vec<Arc<Run>>>;
#[derive(Clone, Debug)]
pub struct Booking {
    pub run: Arc<Run>,
    pub day: f64,
    pub at: usize,
    pub runs: Runs,
}
#[derive(Clone, Debug, PartialEq)]
pub struct SignalTrain {
    pub number: String,
    pub calls: Vec<Call>,
    pub reverse: bool,
    pub express: bool,
    /// 서울 급행. It has the main line to itself as far as Suwon.
    pub limited: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Service {
    pub start: f64,
    pub day: Option<f64>,
    /// By stop index, in ascending order like the keys of the web object.
    pub times: BTreeMap<usize, Call>,
    pub pass_times: Option<BTreeMap<usize, f64>>,
    pub opposing: Vec<Vec<Call>>,
    pub signal_trains: Option<Vec<SignalTrain>>,
    pub runs: Option<Runs>,
}
/// The clock face of a time in seconds.
pub fn format_time(seconds: f64) -> String {
    let s = ((seconds * 1000.).trunc() / 1000.).floor().rem_euclid(86400.) as u32;
    format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}
/// Whether a train has the express pair of roads where its line has two pairs.
/// The expresses to Cheonan out of the tunnel run on the road of the locals.
pub fn rapid(key: &str, type_: &str) -> bool {
    !matches!((key, type_), (_, "일반" | "경원 급행") | ("K1S", "급행"))
}
pub fn local(r: &Run) -> bool {
    r.type_.starts_with("일반")
}
pub fn corridor(key: &str) -> &str {
    if key == "K9X" { "K9" } else { key }
}
pub fn available(key: &str) -> bool {
    key.strip_prefix('K')
        .and_then(|k| k.bytes().next())
        .is_some_and(|b| matches!(b, b'1'..=b'9' | b'a'..=b'i'))
        && key != "KcD"
}

/// The stations that routes in one file have in common: the route that is
/// boarded, the other one, its first and last common station, and what makes
/// its indices those of the first.
/// The shuttle to Gwangmyeong is not among them: it has a road of its own to Guro.
const COMMON: [(&str, &str, i64, i64, i64); 10] = [
    ("K1", "K1S", 0, 44, 0),
    ("K1", "K1D", 0, 31, 13),
    ("K1S", "K1", 0, 44, 0),
    ("K1S", "K1D", 0, 47, 13),
    ("K1D", "K1", 13, 44, -13),
    ("K1D", "K1S", 13, 60, -13),
    ("Kc", "KcS", 0, 19, 0),
    ("KcS", "Kc", 0, 19, 0),
    ("Kf", "KfG", 1, 21, 2),
    ("KfG", "Kf", 3, 23, -2),
];
/// The part of the runs of other routes that is on the rails of this one, by
/// its station indices. A train that is listed under several routes counts once.
fn common_runs(data: &[Arc<Run>], own: &[Arc<Run>], key: &str) -> Vec<Arc<Run>> {
    let listed: HashSet<&str> = own.iter().map(|r| &*r.number).collect();
    // Two trains that leave a station within a minute are on roads of their own,
    // as some are at 가좌 where the line parts.
    let leaves = |c: &Call| js::or(c.dep, c.arr);
    let beside = |r: &Run| r.key.starts_with("K1") && rapid(&r.key, &r.type_);
    let mut taken: HashMap<(i64, bool, bool), Vec<f64>> = HashMap::new();
    for r in own {
        for c in &r.calls {
            taken.entry((c.station as i64, r.dir > 0., beside(r))).or_default().push(leaves(c));
        }
    }
    let mut best: BTreeMap<&str, Run> = BTreeMap::new();
    for &(_, other, from, to, shift) in COMMON.iter().filter(|c| c.0 == key) {
        for r in data.iter().filter(|r| r.key == other && !listed.contains(&*r.number)) {
            let on = |c: &&Call| (from..=to).contains(&(c.station as i64));
            let calls: Vec<Call> = r.calls.iter().filter(on).map(|c| Call { station: c.station + shift as f64, ..c.clone() }).collect();
            let free = |c: &Call| {
                let there = taken.get(&(c.station as i64, r.dir > 0., beside(r)));
                !there.is_some_and(|all| all.iter().any(|t| (t - leaves(c)).abs() < 60.))
            };
            let calls = calls.split(|c| !free(c)).max_by_key(|part| part.len()).unwrap_or_default().to_vec();
            if calls.len() > 1 && best.get(&*r.number).is_none_or(|b| b.calls.len() < calls.len()) {
                best.insert(&r.number, Run { calls, ..(**r).clone() });
            }
        }
    }
    best.into_values().map(Arc::new).collect()
}

/// The two Line 5 files share indices up to Gangdong and diverge after it.
/// Keep the other branch visible on the shared trunk, but never offer a
/// truncated run for boarding or interpolate it onto the wrong platform.
pub fn corridor_runs(data: Vec<Run>, key: &str) -> Runs {
    let data: Vec<Arc<Run>> = data.into_iter().map(Arc::new).collect();
    let mut base: Vec<Arc<Run>> = data.iter().filter(|r| r.key == corridor(key)).cloned().collect();
    if key != "K5" && key != "K5M" {
        let guests = common_runs(&data, &base, key);
        base.extend(guests);
        return Arc::new(base);
    }
    let numbers: HashSet<String> = base.iter().map(|r| r.number.clone()).collect();
    for r in &data {
        if r.key == key || numbers.contains(&r.number) || !r.key.starts_with("K5") {
            continue;
        }
        let shared: Vec<Call> = r.calls.iter().filter(|c| c.station <= 38.).cloned().collect();
        if shared.len() > 1 {
            base.push(Arc::new(Run {
                calls: shared,
                ..(**r).clone()
            }));
        }
    }
    Arc::new(base)
}
/// The file `readRuns` fetches, below the data folder.
pub fn runs_file(key: &str, day: f64) -> String {
    format!("service/{}-{}.bin", key.get(..2).unwrap_or(key), js::string(day))
}
/// `readRuns`, given the contents of that file.
pub fn read_runs(file: &[u8], key: &str) -> std::io::Result<Runs> {
    let data: Vec<Run> = serde_json::from_reader(flate2::read::GzDecoder::new(file))?;
    Ok(corridor_runs(data, key))
}
pub fn departures(runs: &Runs, key: &str, index: usize, dir: f64, day: f64) -> Vec<Booking> {
    let station = index as f64 + if key == "K9X" { 1. } else { 0. };
    let mut out: Vec<Booking> = runs
        .iter()
        .filter(|run| run.key == corridor(key) && run.dir == dir && !(key == "K9X" && local(run)))
        .filter_map(|run| {
            let mut calls = run.calls.iter().enumerate();
            let at = calls.position(|(j, c)| c.station == station && (js::truthy(c.arr) || j == 0) && js::truthy(c.dep))?;
            Some(Booking {
                run: run.clone(),
                at,
                day,
                runs: runs.clone(),
            })
        })
        .collect();
    out.sort_by(|a, b| a.run.calls[a.at].dep.total_cmp(&b.run.calls[b.at].dep));
    out
}

/// A run's calls as distances along the player's track. `index` is the
/// boarding station in the timetable's numbering.
fn place_calls(other: &Run, key: &str, dir: f64, index: usize, track: &Track) -> Vec<Call> {
    let shift = if key == "K9X" { 1 } else { 0 };
    let mut result: Vec<Call> = vec![];
    for c in &other.calls {
        let id = c.station as i64;
        let mut i = if key == "K2" { (id - index as i64 + 43) % 43 } else { id - shift };
        if key == "K6" && i < 6 || i < 0 {
            continue;
        }
        if key == "K2" && i == 0 && if result.is_empty() { other.dir < 0. } else { other.dir > 0. } {
            i = 43;
        }
        let at = if dir == 1. { i } else { track.stops.len() as i64 - 1 - i };
        if let Some(s) = usize::try_from(at).ok().and_then(|at| track.stops.get(at)) {
            result.push(Call::new(s.d, c.arr, c.dep));
        }
    }
    result
}
/// `opposingCalls`: every opposite-direction run of a service day, for a run
/// without a booking.
pub fn opposing_calls(runs: &[Arc<Run>], key: &str, dir: f64, index: usize, track: &Track) -> Vec<Vec<Call>> {
    runs.iter()
        .filter(|other| other.dir != dir)
        .map(|other| place_calls(other, key, dir, index, track))
        .filter(|calls| calls.len() > 1)
        .collect()
}

pub fn apply_booking(plan: &mut Journey, track: &mut Track, booking: &Booking, index: usize) {
    let Booking { run, at, runs, day } = booking;
    let Run {
        number, type_, calls: raw, ..
    } = &**run;
    let (start, dir) = (plan.start as i64, plan.dir);
    let key = plan.line.code.clone();
    let shift = if key == "K9X" { 1 } else { 0 };
    let mut times = BTreeMap::new();
    let mut pass_times = BTreeMap::new();
    let mut stop_indices: Vec<usize> = vec![];
    for (j, call) in raw.iter().enumerate().skip(*at) {
        let i = if key == "K2" {
            start + dir as i64 * (j - at) as i64
        } else {
            call.station as i64 - shift
        };
        if j != *at && !js::truthy(call.arr) {
            // A train that comes from Gaehwa passes it before stop 0 of the
            // express. The web files it under "-1", which nothing reads.
            if js::truthy(call.dep) && i >= 0 {
                pass_times.insert(i as usize, call.dep);
            }
            continue;
        }
        times.insert(i as usize, call.clone());
        stop_indices.push(i as usize);
    }
    let destination_index = *stop_indices.last().unwrap();
    let destination = plan.line.stops[destination_index].name.clone();
    let first = &times[&plan.start];
    let t = if first.pass_at.is_some_and(js::truthy) {
        first.arr
    } else {
        first.dep - 9.5
    };
    plan.train = Some(Vehicle {
        number: number.clone(),
        type_: type_.clone(),
        id: number.clone(),
        line: key.clone(),
        dir,
        from: plan.start,
        to: None,
        destination,
        destination_index,
        delay: None,
        updated_at: 0.,
        progress: 0.,
        segment_seconds: 0.,
        basis: "timetable".into(),
        stop_indices,
    });
    let mut opposing = vec![];
    let mut signal_trains = vec![];
    for other in runs.iter() {
        let calls = &other.calls;
        let reverse = other.dir != dir;
        if other.number == *number || calls.last().unwrap().arr < t || calls[0].dep > raw.last().unwrap().arr + 900. {
            continue;
        }
        let result = place_calls(other, &key, dir, index, track);
        if result.len() > 1 {
            if reverse {
                opposing.push(result.clone());
            }
            // A Gyeongwon rapid uses the outer local pair west of Guro.
            signal_trains.push(SignalTrain {
                number: other.number.clone(),
                calls: result,
                reverse,
                express: rapid(&other.key, &other.type_),
                limited: other.type_ == "서울 급행",
            });
        }
    }
    let keep = key
        .strip_prefix('K')
        .and_then(|k| k.bytes().next())
        .is_some_and(|b| matches!(b, b'2'..=b'8'));
    let service = Arc::new(Service {
        times,
        pass_times: Some(pass_times),
        start: t,
        day: Some(*day),
        opposing,
        signal_trains: Some(signal_trains),
        runs: keep.then(|| runs.clone()),
    });
    track.service = Some(service.clone());
    plan.service = Some(service);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Counterpart {
    pub at: f64,
    pub v: f64,
    pub dwell: f64,
}
/// Interpolate a train (opposing by default) at simulated service time.
/// Position in these rows is chainage in the player's direction of travel.
pub fn counterpart(calls: &[Call], time: f64, reverse: bool) -> Option<Counterpart> {
    let (first, last) = (calls.first()?, calls.last()?);
    if time < js::or(first.arr, first.dep) || time > js::or(last.dep, last.arr) {
        return None;
    }
    for (i, &Call { station: at, arr, dep, .. }) in calls.iter().enumerate() {
        if time < js::or(arr, dep) && i > 0 {
            let &Call {
                station: from, dep: start, ..
            } = &calls[i - 1];
            if if reverse { from < at } else { from > at } {
                return None; // discontinuity at the circular line origin
            }
            let dt = js::or(arr, dep) - start;
            let t = (time - start) / dt;
            return Some(Counterpart {
                at: from + (at - from) * t,
                v: (from - at).abs() / dt,
                dwell: 0.,
            });
        }
        if time <= js::or(dep, arr) {
            return Some(Counterpart {
                at,
                v: 0.,
                dwell: js::or(dep, arr) - time,
            });
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::TrackStop;
    use crate::lines::{Line, Stop};
    use crate::oracle::{Value, check};

    fn call(c: &Call) -> Value {
        let mut out = vec![c.station.into(), c.arr.into(), c.dep.into()];
        if c.pass_at.is_some() {
            out.extend([c.pass_at.into(), c.other.clone().into(), c.leave.into()]);
        }
        Value::List(out)
    }
    fn calls(list: &[Call]) -> Value {
        Value::List(list.iter().map(call).collect())
    }

    #[test]
    fn bookings_equal_the_web() {
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets/data");
        check("seoul/service", |_, input| {
            let (key, day) = (input["key"].text(), input["day"].num());
            assert_eq!(runs_file(key, day), input["file"].text());
            let runs = read_runs(&std::fs::read(data.join(input["file"].text())).unwrap(), key).unwrap();
            let book = |row: &Value| {
                let (dir, index) = (row["dir"].num(), row["index"].num() as usize);
                let list = departures(&runs, key, index, dir, day);
                let names: Vec<String> = list.iter().map(|b| format!("{}/{}", b.run.number, b.at)).collect();
                let Some(pick) = row["pick"].some() else {
                    return Value::object([("list", names.into())]);
                };
                let stop = |name: &Value| Stop {
                    name: name.text().into(),
                    ..Stop::default()
                };
                let stops = row["names"].list().iter().map(stop).collect();
                let line = Arc::new(Line {
                    code: row["code"].text().into(),
                    stops,
                    ..Line::default()
                });
                let start = row["start"].num() as usize;
                let mut plan = Journey {
                    service: None,
                    line,
                    start,
                    dir,
                    stop_indices: None,
                    train: None,
                };
                let stops = row["stops"]
                    .nums()
                    .into_iter()
                    .map(|d| TrackStop { d, ..TrackStop::default() })
                    .collect();
                let mut track = Track { stops, ..Track::default() };
                apply_booking(&mut plan, &mut track, &list[pick.num() as usize], index);
                let (s, t) = (plan.service.unwrap(), plan.train.unwrap());
                let signals = s.signal_trains.as_ref().unwrap();
                let timed = |(i, c): (&usize, &Call)| {
                    let Value::List(mut row) = call(c) else { unreachable!() };
                    row.insert(0, (*i).into());
                    Value::List(row)
                };
                let meet = |time: f64| {
                    let at = |t: &SignalTrain| {
                        counterpart(&t.calls, s.start + time, t.reverse)
                            .map(|m| [m.at, m.v, m.dwell])
                            .into()
                    };
                    Value::List(signals.iter().map(at).collect())
                };
                Value::object([
                    ("list", names.into()),
                    ("start", s.start.into()),
                    ("times", Value::List(s.times.iter().map(timed).collect())),
                    (
                        "passTimes",
                        s.pass_times
                            .as_ref()
                            .unwrap()
                            .iter()
                            .map(|(i, t)| [*i as f64, *t])
                            .collect::<Vec<_>>()
                            .into(),
                    ),
                    ("opposing", Value::List(s.opposing.iter().map(|c| calls(c)).collect())),
                    (
                        "signalTrains",
                        Value::List(
                            signals
                                .iter()
                                .map(|t| Value::List(vec![calls(&t.calls), t.reverse.into(), t.express.into()]))
                                .collect(),
                        ),
                    ),
                    ("runs", s.runs.is_some().into()),
                    (
                        "train",
                        Value::List(vec![
                            t.number.into(),
                            t.type_.into(),
                            t.destination.into(),
                            t.destination_index.into(),
                            t.stop_indices.into(),
                        ]),
                    ),
                    ("clock", format_time(s.start).into()),
                    ("meets", Value::List(input["times"].nums().into_iter().map(meet).collect())),
                ])
            };
            Value::object([
                ("size", runs.len().into()),
                ("trips", Value::List(input["trips"].list().iter().map(book).collect())),
            ])
        });
    }
}
