//! src/seoul/service.ts
use crate::course::Track;
use crate::js;
use crate::lines::{Journey, Vehicle};
use serde::Deserialize;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

mod branch_limits;
pub(crate) mod motion;
pub(crate) use motion::actual;

/// Seconds since midnight of the service day. Zero arrival means a pass
/// (except the first row). The optional fields record an inferred overtake.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(from = "Vec<Value>")]
pub struct Call {
    /// Station index, or distance along the track in `Service`.
    pub station: f64,
    pub arr: f64,
    pub dep: f64,
    pub pass_at: Option<f64>,
    pub other: Option<String>,
    pub leave: Option<f64>,
    pub(crate) projection: motion::Projection,
}
// The projected clock is a cache, not part of the timetable row's identity.
impl PartialEq for Call {
    fn eq(&self, other: &Self) -> bool {
        self.station == other.station && self.arr == other.arr && self.dep == other.dep
            && self.pass_at == other.pass_at && self.other == other.other && self.leave == other.leave
    }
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
            projection: motion::Projection::default(),
        }
    }
}
/// Read from `[number, type, key, dir, calls, next]`.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Run {
    pub number: String,
    pub type_: String,
    pub key: String,
    pub dir: f64,
    pub calls: Vec<Call>,
    /// The run which the same train takes over where this one ends, as those
    /// around Line 2 do at Seongsu. docs/line-2-circle.md
    #[serde(default)]
    pub next: Option<String>,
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
    /// It goes on beyond its last call here, around Line 2.
    pub onward: bool,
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
    /// The train this is for, from the station where the course begins.
    pub booking: Option<Booking>,
    /// The same train on its next lap of Line 2.
    pub next: Option<Booking>,
    /// The stop at which the train gets another number, and that number.
    pub renamed: Option<(usize, String)>,
}
impl Booking {
    /// Service time at which a trip with this train begins.
    pub fn start(&self) -> f64 {
        let first = &self.run.calls[self.at];
        if first.pass_at.is_some_and(js::truthy) { first.arr } else { first.dep - 9.5 }
    }
    /// The run that this train takes over at the end of its own.
    pub fn follower(&self) -> Option<Arc<Run>> {
        follower(&self.runs, &self.run)
    }
}
/// Stations around Line 2.
pub const CIRCLE: usize = 43;
fn follower(runs: &[Arc<Run>], run: &Run) -> Option<Arc<Run>> {
    let number = run.next.as_ref()?;
    runs.iter().find(|r| r.number == *number && r.key == run.key).cloned()
}
/// The calls of a run and of one that takes over from it, from station to station.
fn joined(mut calls: Vec<Call>, next: &[Call]) -> Vec<Call> {
    if let (Some(end), Some(begin)) = (calls.last_mut(), next.first()) {
        end.dep = begin.dep;
    }
    calls.extend_from_slice(&next[1..]);
    calls
}
/// What a train on Line 2 does within a lap from where it is boarded.
struct Lap {
    calls: Vec<Call>,
    next: Option<Booking>,
    /// The call from which on it has another number.
    renamed: Option<(usize, String)>,
}
fn lap(booking: &Booking) -> Lap {
    let mut calls = booking.run.calls[booking.at..].to_vec();
    let Some(run) = booking.follower() else { return Lap { calls, next: None, renamed: None } };
    let (join, left) = (calls.len() - 1, CIRCLE.saturating_sub(calls.len() - 1));
    calls = joined(calls, &run.calls);
    calls.truncate(CIRCLE + 1);
    let next = (calls.len() > CIRCLE && left + 1 < run.calls.len()).then(|| Booking { run: run.clone(), at: left, day: booking.day, runs: booking.runs.clone() });
    Lap { calls, next, renamed: Some((join, run.number.clone())) }
}
/// Where a run from Sinnae ends in the timetable, at Eungam, the train goes on
/// round the one-way loop. On the way there its stations are counted down.
pub const EUNGAM: usize = 6;
fn loop_run(booking: &Booking) -> Option<Lap> {
    let run = &booking.run;
    let ends = run.key == "K6" && run.dir < 0. && run.calls.last()?.station == EUNGAM as f64;
    let next = booking.follower().filter(|_| ends)?;
    let round: Vec<Call> = next.calls.iter().take(EUNGAM + 1).map(|c| Call { station: EUNGAM as f64 - c.station, ..c.clone() }).collect();
    let calls = run.calls[booking.at..].to_vec();
    let join = calls.len() - 1;
    Some(Lap { calls: joined(calls, &round), next: None, renamed: Some((join, next.number.clone())) })
}
/// A train on Line 2 with all the runs it takes over one after the other.
struct Round {
    dir: f64,
    calls: Vec<Call>,
    /// From which call on it has which number.
    numbers: Vec<(usize, String)>,
}
fn rounds(runs: &[Arc<Run>]) -> Vec<Round> {
    let by: HashMap<&str, &Arc<Run>> = runs.iter().filter(|r| r.key == "K2").map(|r| (&*r.number, r)).collect();
    let after = |r: &Run| r.next.as_ref().and_then(|n| by.get(&**n).copied());
    let taken: HashSet<&str> = by.values().filter_map(|r| after(r)).map(|r| &*r.number).collect();
    let mut out = vec![];
    for run in runs.iter().filter(|r| r.key == "K2" && !taken.contains(&*r.number)) {
        let mut round = Round { dir: run.dir, calls: run.calls.clone(), numbers: vec![(0, run.number.clone())] };
        let mut last = run;
        while let Some(next) = after(last) {
            round.numbers.push((round.calls.len() - 1, next.number.clone()));
            round.calls = joined(round.calls, &next.calls);
            last = next;
        }
        out.push(round);
    }
    out
}
impl Round {
    /// Its laps from the boarding station of the player's course, as calls at
    /// distances along it. A train that comes the other way has a call beyond
    /// each end, for it is seen while it runs across.
    fn laps(&self, dir: f64, index: usize, track: &Track, max_kmh: f64) -> Vec<(usize, Vec<Call>)> {
        let n = CIRCLE as i64;
        let length = track.stops[CIRCLE].d;
        let against = self.dir != dir;
        let place = |c: &Call| (dir as i64 * (c.station as i64 - index as i64)).rem_euclid(n);
        let step = if against { -1 } else { 1 };
        let first = place(&self.calls[0]);
        let at = |j: usize| first + step * j as i64;
        // Plan the entire physical run once. Overlapping projections on the
        // two sides of the lap seam must carry exactly the same delay.
        let mut whole: Vec<_> = self.calls.iter().enumerate().map(|(j, c)| {
            let i = at(j);
            let d = track.stops[i.rem_euclid(n) as usize].d + i.div_euclid(n) as f64 * length;
            Call::new(d, c.arr, c.dep)
        }).collect();
        motion::project(&mut whole, track, motion::Limits::route("K2", max_kmh, Default::default()), true, None);
        let ends = [at(0), at(self.calls.len() - 1)];
        let (low, high) = (ends[0].min(ends[1]).div_euclid(n), ends[0].max(ends[1]).div_euclid(n));
        let beyond = i64::from(against);
        let mut out = vec![];
        for lap in low - 1..=high + 1 {
            let mut from = 0;
            let mut part = vec![];
            for (j, c) in self.calls.iter().enumerate() {
                let i = at(j) - lap * n;
                if !(-beyond..=n + beyond).contains(&i) {
                    continue;
                }
                let d = track.stops[i.rem_euclid(n) as usize].d + if i < 0 { -length } else if i >= n { length } else { 0. };
                if part.is_empty() {
                    from = j;
                }
                // One that goes the same way begins its lap when it leaves.
                let arr = if part.is_empty() && j > 0 && !against { 0. } else { c.arr };
                part.push(Call::new(d, arr, c.dep));
            }
            if part.len() > 1 {
                motion::transfer(&whole, from, &mut part);
                out.push((from, part));
            }
        }
        out
    }
    fn number(&self, at: usize) -> &str {
        &self.numbers.iter().rfind(|n| n.0 <= at).unwrap_or(&self.numbers[0]).1
    }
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
        .is_some_and(|b| matches!(b, b'1'..=b'9' | b'a'..=b'i' | b'l' | b'n' | b'o'))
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

/// A run's calls as distances along the player's track. Not for Line 2.
fn place_calls(calls: &[Call], key: &str, dir: f64, track: &Track) -> Vec<Call> {
    place_limited(calls, key, dir, track, motion::Limits::route(key, 0., super::dynamics::Ratings::of(key)))
}
fn place_limited(calls: &[Call], key: &str, dir: f64, track: &Track, limits: motion::Limits) -> Vec<Call> {
    let shift = if key == "K9X" { 1 } else { 0 };
    let mut result: Vec<Call> = vec![];
    for c in calls {
        let id = c.station as i64;
        let i = id - shift;
        if key == "K6" && i < 6 || i < 0 {
            continue;
        }
        let at = if dir == 1. { i } else { track.stops.len() as i64 - 1 - i };
        if let Some(s) = usize::try_from(at).ok().and_then(|at| track.stops.get(at)) {
            result.push(Call::new(s.d, c.arr, c.dep));
        }
    }
    motion::project(&mut result, track, limits, false, None);
    result
}
/// `opposingCalls`: every opposite-direction run of a service day, for a run
/// without a booking. `index` is the boarding station in the timetable's numbering.
pub fn opposing_calls(runs: &[Arc<Run>], key: &str, dir: f64, index: usize, track: &Track) -> Vec<Vec<Call>> {
    if key == "K2" {
        let against = rounds(runs).into_iter().filter(|r| r.dir != dir);
        return against.flat_map(|r| r.laps(dir, index, track, 0.)).map(|part| part.1).collect();
    }
    runs.iter()
        .filter(|other| other.dir != dir)
        .map(|other| place_calls(&other.calls, key, dir, track))
        .filter(|calls| calls.len() > 1)
        .collect()
}

/// 자유 운행의 양방향 시각표. 예약과 같은 거리·순환 기준을 쓰고 지도와 차체 표시에 열번을 남긴다.
pub fn free_trains(runs: &[Arc<Run>], line: &crate::lines::Line, dir: f64, index: usize, track: &Track, reverse: bool) -> Vec<SignalTrain> {
    if line.code == "K2" {
        let mut out = vec![];
        let mut push = |number: &str, calls: Vec<Call>| {
            let onward = calls.last().is_some_and(|c| c.dep > 0.);
            out.push(SignalTrain { number: number.into(), calls, reverse, express: false, limited: false, onward });
        };
        for round in rounds(runs).into_iter().filter(|r| (r.dir != dir) == reverse) {
            for (mut from, mut calls) in round.laps(dir, index, track, line.max) {
                // The lap boundary follows the player. Its service number changes
                // at Seongsu even when that falls in the middle of this lap.
                for &(at, _) in &round.numbers {
                    if at <= from || at >= from + calls.len() - 1 {
                        continue;
                    }
                    let mut next = calls.split_off(at - from);
                    let split = next[0].clone();
                    next[0].arr = 0.;
                    motion::transfer(&calls, at - from, &mut next);
                    calls.push(split);
                    push(round.number(from), calls);
                    calls = next;
                    from = at;
                }
                push(round.number(from), calls);
            }
        }
        return out;
    }
    runs.iter()
        .filter(|run| (run.dir != dir) == reverse)
        .filter_map(|run| {
            let part = branch_limits::opposing(line, dir, run)?;
            let calls = place_limited(part, &line.code, dir, track, motion::Limits::line(line));
            (calls.len() > 1).then(|| SignalTrain {
                number: run.number.clone(),
                calls,
                reverse,
                express: rapid(&run.key, &run.type_),
                limited: run.type_ == "서울 급행",
                onward: false,
            })
        })
        .collect()
}

pub fn apply_booking(plan: &mut Journey, track: &mut Track, booking: &Booking, index: usize) {
    book(plan, track, booking, index);
    track.service = plan.service.clone();
}
/// `apply_booking` for a track that is in use.
pub fn book(plan: &mut Journey, track: &Track, booking: &Booking, index: usize) {
    let Booking { run, at, runs, day } = booking;
    let Run { number, type_, .. } = &**run;
    let (start, dir) = (plan.start as i64, plan.dir);
    let key = plan.line.code.clone();
    let shift = if key == "K9X" { 1 } else { 0 };
    let circle = key == "K2";
    let around = if circle { lap(booking) } else { loop_run(booking).unwrap_or_else(|| Lap { calls: run.calls[*at..].to_vec(), next: None, renamed: None }) };
    let raw = &around.calls;
    let mut times = BTreeMap::new();
    let mut pass_times = BTreeMap::new();
    let mut stop_indices: Vec<usize> = vec![];
    for (j, call) in raw.iter().enumerate() {
        let i = if circle { start + dir as i64 * j as i64 } else { call.station as i64 - shift };
        if j != 0 && !js::truthy(call.arr) {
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
    let t = booking.start();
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
    let until = raw.last().unwrap().arr + 900.;
    for other in if circle { rounds(runs) } else { vec![] } {
        if other.numbers.iter().any(|n| n.1 == *number) {
            continue;
        }
        let reverse = other.dir != dir;
        for (from, calls) in other.laps(dir, index, track, plan.line.max) {
            let end = calls.last().unwrap();
            if js::or(end.dep, end.arr) < t || js::or(calls[0].arr, calls[0].dep) > until {
                continue;
            }
            if reverse {
                opposing.push(calls.clone());
            }
            let onward = end.dep != 0.;
            signal_trains.push(SignalTrain { number: other.number(from).into(), calls, reverse, express: false, limited: false, onward });
        }
    }
    for other in runs.iter().filter(|_| !circle) {
        let calls = &other.calls;
        let reverse = other.dir != dir;
        let own = other.number == *number || around.renamed.as_ref().is_some_and(|r| r.1 == other.number);
        if own || calls.last().unwrap().arr < t || calls[0].dep > until {
            continue;
        }
        let result = place_limited(calls, &key, dir, track, motion::Limits::line(&plan.line));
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
                onward: false,
            });
        }
    }
    // 기존 열차의 순번은 신호와 지연 계산에도 쓰인다. 빠진 맞은편 편성만 두 목록 끝에 같은 순서로 보탠다.
    if key == "Kc" && dir < 0. && plan.line.shared {
        for other in runs.iter().filter(|r| r.key == "KcS" && r.dir > 0. && r.type_ == "급행") {
            // 공통 시간표를 자른 끝이 통과라서 도착 시각이 없는 편성. 문산부터 능곡을 지날 때까지만
            // 같은 선로다. 그 너머 서울역행은 안쪽 선로로 갈라진다(seoul/map/east.rs의 seoul_roads).
            if !other.calls.last().is_some_and(|c| c.arr == 0. && c.dep > 0.) {
                continue;
            }
            let Some(part) = branch_limits::opposing(&plan.line, dir, other) else { continue };
            if part[0].dep > until || part.last().unwrap().dep <= t
                || other.number == *number || signal_trains.iter().any(|s| s.number == other.number)
            {
                continue;
            }
            let calls = place_limited(part, &key, dir, track, motion::Limits::line(&plan.line));
            if calls.len() == part.len() {
                opposing.push(calls.clone());
                signal_trains.push(SignalTrain { number: other.number.clone(), calls, reverse: true, express: true, limited: false, onward: false });
            }
        }
    }
    let keep = key
        .strip_prefix('K')
        .and_then(|k| k.bytes().next())
        .is_some_and(|b| matches!(b, b'2'..=b'8'));
    let renamed = around.renamed.filter(|r| r.0 < raw.len()).map(|(j, number)| ((start + dir as i64 * j as i64) as usize, number));
    plan.service = Some(Arc::new(Service {
        times,
        pass_times: Some(pass_times),
        start: t,
        day: Some(*day),
        opposing,
        signal_trains: Some(signal_trains),
        runs: keep.then(|| runs.clone()),
        booking: Some(booking.clone()),
        next: around.next,
        renamed,
    }));
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Counterpart {
    pub at: f64,
    pub v: f64,
    /// Seconds until it leaves, and since it came.
    pub dwell: f64,
    pub since: f64,
}
/// 예약 운전의 신호와 열차가 같은 순간에 통과 편성을 놓는다. 능곡의 통과 시각 자체를
/// 마지막 정차처럼 속도 0으로 보이지 않게 한다. 자유 운전의 맞은편에도 같은 경계를 쓴다.
pub fn booked_counterpart(key: &str, calls: &[Call], time: f64, reverse: bool) -> Option<Counterpart> {
    motion::sample(calls, time, reverse, reverse && key == "Kc")
}
/// Authoritative clock for the scene, signals and map. Positions are metres
/// in the player's direction. The speed is unsigned for either direction.
pub fn counterpart(calls: &[Call], time: f64, reverse: bool) -> Option<Counterpart> {
    motion::sample(calls, time, reverse, false)
}
