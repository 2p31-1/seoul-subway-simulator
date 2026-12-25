//! src/scene/board.ts
use super::platform_screens::{BoardDisplay, Calendar, Edge, Following, OtherTrain, PlatformScreen};
use crate::canvas::Pen;
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::Stop;
use crate::seoul::service::{format_time, Call, Service};
use std::sync::Arc;

/// What the board reads from the running game, by station index.
#[derive(Clone, Debug)]
pub struct BoardInput<'a> {
    pub elapsed: f64,
    pub position: f64,
    pub stopped: bool,
    pub phase: BoardPhase,
    pub current: usize,
    pub target: usize,
    pub last: usize,
    /// The stations served, in travel order.
    pub calls: &'a [usize],
    pub service: Option<&'a Service>,
    /// Seconds since midnight of the service day.
    pub service_time: f64,
    /// Milliseconds since the epoch, or 0.
    pub environment_start: f64,
    /// Number and type of the train in the timetable.
    pub train: Option<(&'a str, &'a str)>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardPhase {
    Open,
    Closing,
    Closed,
    Stopped,
    Opening,
    /// Running, or any other state.
    Other,
}

fn clock(seconds: f64) -> String {
    let mut text = format_time(seconds);
    text.truncate(5);
    text
}
// Hanam Pungsan prints late departures as 24:xx. Samsan Gymnasium
// shows 00:xx on the same page. Both live clocks still roll over.
fn departure_time(code: &str, seconds: f64) -> String {
    let value = clock(seconds);
    if code.starts_with("K5") && seconds >= 86400. {
        js::string(js::floor(seconds / 3600.)) + &value[2..]
    } else {
        value
    }
}
#[derive(Clone, Debug, PartialEq)]
struct Arrival {
    at: f64,
    ko: String,
    en: String,
    /// The last calls up to this platform, on the loop.
    history: Vec<Call>,
}
#[derive(Clone, Debug, Default)]
struct Timetable {
    rows: Vec<Arrival>,
    circle: bool,
    first: Option<Arrival>,
    last: Option<Arrival>,
}

// A train routed over the express tracks can still stop at every station.
fn rapid(kind: &str) -> bool {
    !kind.starts_with("일반") && (kind.contains("급행") || kind.contains("특급"))
}
fn at<T>(list: &[T], index: f64) -> Option<&T> {
    if index >= 0. && index.fract() == 0. {
        list.get(index as usize)
    } else {
        None
    }
}

// Use the raw timetable index at this platform. The playable Line 2 course
// starts at the selected station and repeats it at the other end of the lap.
fn timetable(course: &Course, st: &Platform, sim: &BoardInput) -> Timetable {
    let mut table = Timetable::default();
    let Some(service) = sim.service else { return table };
    let (Some(own), Some(runs)) = (service.times.get(&st.i), &service.runs) else {
        return table;
    };
    let lap = if course.line.code == "K2" {
        course.stations.len() as f64 - 1.
    } else {
        0.
    };
    let index = st.index as f64;
    for run in runs.iter() {
        if run.dir != course.dir {
            continue;
        }
        let &Call {
            station: end,
            dep: departure,
            ..
        } = run.calls.last().unwrap();
        let full_lap = lap != 0. && end == run.calls[0].station;
        let player = sim.train.is_some_and(|t| t.0 == run.number);
        if player {
            table.circle = full_lap;
        }
        for (
            j,
            &Call {
                station: i,
                arr: arrival,
                dep: leave,
                ..
            },
        ) in run.calls.iter().enumerate()
        {
            if i != own.station || arrival == 0. && j != 0 {
                continue;
            }
            // The other Line 5 branch is clipped at Gangdong. Only the
            // direction beyond the junction is known, not the terminal.
            let (ko, en) = if run.key != course.line.code && departure != 0. && end == 38. && run.key.starts_with("K5") {
                if run.key == "K5M" {
                    ("둔촌동 방면".to_string(), "Toward Dunchon-dong".to_string())
                } else {
                    ("길동 방면".to_string(), "Toward Gil-dong".to_string())
                }
            } else {
                let continuing = full_lap && i != end;
                let to = if continuing {
                    at(&course.stations, (index + 1.) % lap).map(|s| &s.stop)
                } else if lap != 0. {
                    at(&course.stations, (index + run.dir * (end - i) + lap) % lap).map(|s| &s.stop)
                } else {
                    at(&course.line.stops, end)
                };
                let Some(to) = to else { continue };
                let fast = rapid(&run.type_);
                (
                    format!(
                        "{}{}{}",
                        if fast { "급행 " } else { "" },
                        to.name,
                        if continuing { " 방면" } else { "행" }
                    ),
                    format!(
                        "{}{}{}",
                        if fast { "Exp. " } else { "" },
                        if continuing { "Toward " } else { "For " },
                        to.en
                    ),
                )
            };
            // A pass and a train finishing here are not first/last departures.
            if leave != 0. {
                let row = || Arrival {
                    at: leave,
                    ko: ko.clone(),
                    en: en.clone(),
                    history: vec![],
                };
                if table.first.as_ref().is_none_or(|v| leave < v.at) {
                    table.first = Some(row());
                }
                if table.last.as_ref().is_none_or(|v| leave > v.at) {
                    table.last = Some(row());
                }
            }
            if !player && arrival > js::or(own.dep, own.arr) {
                let history = if lap != 0. {
                    run.calls[j.saturating_sub(3)..=j].to_vec()
                } else {
                    vec![]
                };
                table.rows.push(Arrival {
                    at: arrival,
                    ko,
                    en,
                    history,
                });
            }
        }
    }
    table.rows.sort_by(|a, b| a.at.total_cmp(&b.at));
    table
}

// A Line 2 run has one call per station, but its raw index can wrap at
// City Hall or be unrelated to the starting index of a playable lap.
fn follow(course: &Course, st: &Platform, history: &[Call], now: f64) -> Option<Following> {
    let n = course.stations.len() as f64 - 1.;
    for (i, pair) in history.windows(2).enumerate() {
        let &Call {
            station: id,
            arr: a,
            dep: b,
            ..
        } = &pair[0];
        let &Call { station: next, arr, .. } = &pair[1];
        if now < js::or(a, b) || now >= arr || b == 0. || arr <= b || (id + course.dir - next) % n != 0. {
            continue;
        }
        let place = st.index as f64 - (history.len() - 1 - i) as f64;
        if let Some(s) = at(&course.stations, (place + n) % n) {
            let marker = place + js::round(8. * js::max(0., now - b) / (arr - b)) / 8.;
            return Some(Following {
                stop: s.stop.clone(),
                dwell: now <= b,
                marker,
            });
        }
    }
    None
}

#[derive(Clone, Debug)]
struct Nearby {
    at: f64,
    leave: f64,
    stop: Stop,
    express: bool,
}
// The game retains chainages, rather than the full timetable, on AREX and
// Lines 1 and 9. Use only genuine calls in the requested direction here.
fn services(course: &Course, st: &Platform, service: &Service) -> Vec<Nearby> {
    let mut rows: Vec<Nearby> = vec![];
    let airport = course.line.code == "Ke";
    let after = service.times.get(&st.i).map_or(0., |own| js::or(own.dep, own.arr));
    let mut add = |calls: &[Call], express: bool| {
        let Some(here) = calls.iter().find(|c| c.station == st.d && c.arr > 0.) else {
            return;
        };
        if !airport && (after == 0. || here.arr <= after) {
            return;
        }
        let last = calls.last().unwrap();
        // K9X clips a local train's final leg to Gaehwa. A call with a
        // departure is not its destination, even if it ends this slice.
        if last.dep != 0. {
            return;
        }
        if let Some(s) = course.stations.iter().find(|s| s.d == last.station) {
            rows.push(Nearby {
                at: here.arr,
                leave: js::or(here.dep, here.arr),
                stop: s.stop.clone(),
                express,
            });
        }
    };
    if airport {
        for calls in &service.opposing {
            add(calls, false);
        }
    } else {
        for run in service.signal_trains.iter().flatten().filter(|r| !r.reverse) {
            // Signal routing tracks the rail pair. A Gyeongwon express on
            // local tracks still skips stops, unlike a local on express tracks.
            let skips = run.calls.iter().skip(1).any(|c| c.arr == 0.);
            add(&run.calls, if course.line.code.starts_with("K1") { skips } else { run.express });
        }
    }
    rows.sort_by(|a, b| a.at.total_cmp(&b.at));
    rows
}

/// Everything that makes the board repaint when it changes.
#[derive(Clone, Debug, PartialEq)]
struct State {
    page: f64,
    dest: String,
    status: String,
    marker: Option<f64>,
    type_: &'static str,
    now: String,
    second: String,
    due: String,
    minutes: f64,
    next_minutes: f64,
    other: Option<f64>,
    other_minutes: f64,
    following: Option<(f64, bool)>,
    previous: bool,
}

pub struct StationBoard {
    course: Arc<Course>,
    st: Platform,
    screen: Arc<PlatformScreen>,
    metro: bool,
    last: Option<State>,
    nearby: Option<Vec<Nearby>>,
    schedule: Option<Timetable>,
}
impl StationBoard {
    pub fn new(course: &Arc<Course>, st: &Platform, korail: bool) -> Self {
        let code = course.line.code.as_bytes();
        Self {
            course: course.clone(),
            st: st.clone(),
            screen: Arc::new(PlatformScreen::new(course, st, korail)),
            metro: !korail && code[0] == b'K' && code.get(1).is_some_and(|c| (b'1'..=b'8').contains(c)),
            last: None,
            nearby: None,
            schedule: None,
        }
    }
    pub fn paint(&self, p: &Pen) {
        let (dest, status) = ("열차 운행 안내".into(), "잠시만 기다려 주십시오".into());
        self.draw(
            p,
            &BoardDisplay {
                dest,
                status,
                ..BoardDisplay::default()
            },
        );
    }
    pub fn draw(&self, p: &Pen, d: &BoardDisplay) {
        self.screen.draw(p, d);
    }
    /// The screen alone, to draw on another thread.
    pub fn screen(&self) -> Arc<PlatformScreen> {
        self.screen.clone()
    }
    /// The new contents, or `None` while nothing shown has changed.
    pub fn update(&mut self, sim: &BoardInput) -> Option<BoardDisplay> {
        let page = js::floor(sim.elapsed / 6.) % 8.;
        let en = page % 2. == 1.;
        let course = self.course.clone();
        let (course, st) = (&*course, &self.st);
        let code = &*course.line.code;
        let index = st.index as f64;
        let (current, last) = (&course.stations[sim.current], &course.stations[sim.last]);
        let delta = st.d - sim.position;
        let here = sim.current == st.index && sim.stopped;
        let pass = !sim.calls.contains(&st.index);
        let entering = sim.target == st.index && !sim.stopped;
        let arriving = (delta > 0. || entering) && delta < course.half_train + 230.;
        let eta = sim.service.and_then(|s| s.times.get(&st.i)).map_or(0., |c| c.arr);
        let minutes = if eta != 0. { js::ceil((eta - sim.service_time) / 60.) } else { 0. };
        let departed = !here && !entering && delta <= if pass { -course.half_train } else { 0. };
        // An express that comes past while this train waits on the side road.
        let overtaken = sim.service.and_then(|s| s.times.get(&st.i)).filter(|_| here).and_then(|c| c.pass_at.zip(c.leave));
        let overtaken = overtaken.filter(|(at, leave)| *at > 0. && sim.service_time > at - 60. && sim.service_time < leave + 8.);
        let tr = |ko: &'static str, english: &'static str| if en { english } else { ko };
        let status = if here {
            if sim.current == sim.last {
                tr("종착 열차입니다", "Last stop")
            } else {
                match sim.phase {
                    BoardPhase::Closing => tr("출입문 닫힙니다", "Doors closing"),
                    BoardPhase::Closed => tr("출입문 닫힘", "Doors closed"),
                    BoardPhase::Stopped => tr("열차가 도착했습니다", "Train arrived"),
                    BoardPhase::Opening => tr("출입문 열립니다", "Doors opening"),
                    _ => match overtaken {
                        // It has the same time for both when it does not call here.
                        Some((at, leave)) if leave - at < 1. => tr("급행열차가 통과합니다", "Express passing"),
                        Some(_) => tr("급행열차 대피 중", "Waiting for express"),
                        None => tr("열차 정차 중", "Now boarding"),
                    },
                }
            }
            .to_string()
        } else if departed {
            if pass {
                tr("통과했습니다", "Train passed")
            } else {
                tr("열차가 출발했습니다", "Train departed")
            }
            .to_string()
        } else if pass {
            tr("통과 열차입니다", "Non-stop train").to_string()
        } else if arriving {
            tr("열차가 들어오고 있습니다", "Train approaching").to_string()
        } else if !self.metro && minutes > 0. {
            if en {
                format!("Arrives in {} min", js::string(minutes))
            } else {
                format!("{}분 후 도착 예정", js::string(minutes))
            }
        } else if sim.stopped {
            if en {
                format!("At {}", current.stop.en)
            } else {
                format!("{} 정차 중", current.stop.name)
            }
        } else if self.metro && sim.current + 1 == st.index {
            tr("전역 출발", "Left previous station").to_string()
        } else if en {
            format!("Left {}", current.stop.en)
        } else {
            format!("{} 출발", current.stop.name)
        };
        if self.metro && self.schedule.is_none() && sim.service.is_some_and(|s| s.runs.is_some()) {
            self.schedule = Some(timetable(course, st, sim));
        }
        let schedule = self.schedule.as_ref();
        let circle = code == "K2" && (schedule.is_some_and(|s| s.circle) || course.stations[sim.calls[0]].stop.name == last.stop.name);
        let dest = if circle && st.index < sim.last {
            let next = &course.stations[st.index + 1].stop;
            if en {
                format!("Toward {}", next.en)
            } else {
                format!("{} 방면", next.name)
            }
        } else if en {
            format!("For {}", last.stop.en)
        } else {
            format!("{}행", last.stop.name)
        };
        let from = course.before(sim.position);
        let fraction = course
            .stations
            .get(from.index + 1)
            .map_or(0., |to| (sim.position - from.d) / (to.d - from.d));
        let marker = if departed {
            None
        } else if here {
            Some(index)
        } else {
            Some(from.index as f64 + js::round(8. * fraction) / 8.)
        };
        let kind = sim.train.map_or("", |t| t.1);
        let express = rapid(kind) || code.ends_with('X');
        let type_ = if kind == "직통" {
            tr("직통", "Express")
        } else if kind.contains("특급") {
            tr("특급", "Rapid")
        } else if express {
            tr("급행", "Exp.")
        } else {
            tr("일반", "Local")
        };
        let local = js::or(sim.environment_start, 0.) / 1000. + 9. * 3600. + sim.elapsed;
        let now = clock(if sim.service.is_some() { sim.service_time } else { local });
        // The following service is scheduled, not observed. Never extrapolate
        // another train from the player's speed or a nominal headway.
        let next = schedule
            .and_then(|s| s.rows.iter().find(|r| r.at > sim.service_time))
            .filter(|_| !arriving && !pass);
        let second = next.map_or(String::new(), |r| if en { r.en.clone() } else { r.ko.clone() });
        let due = next.map_or(String::new(), |r| clock(r.at));
        let next_minutes = next.map_or(0., |r| js::ceil((r.at - sim.service_time) / 60.));
        let rem = if !here && !departed && !pass && !arriving && minutes > 0. {
            minutes
        } else {
            0.
        };
        let following = next.and_then(|r| follow(course, st, &r.history, sim.service_time));
        let airport = code == "Ke";
        if self.nearby.is_none()
            && let (true, Some(service)) = (airport || matches!(self.screen.style, "nine" | "cityHall"), sim.service)
        {
            self.nearby = Some(services(course, st, service));
        }
        let other = self.nearby.iter().flatten().filter(|_| !pass || airport).find(|row| {
            if airport {
                row.leave >= sim.service_time
            } else {
                row.at > sim.service_time
            }
        });
        let other_minutes = other.map_or(0., |o| js::max(0., js::ceil((o.at - sim.service_time) / 60.)));
        let previous = !pass && !arriving && !sim.stopped && sim.current + 1 == st.index && delta > 0.;
        let state = State {
            page,
            dest,
            status,
            marker,
            type_,
            now,
            second,
            due,
            minutes: rem,
            next_minutes,
            other: other.map(|o| o.at),
            other_minutes,
            following: following.as_ref().map(|f| (f.marker, f.dwell)),
            previous,
        };
        if self.last.as_ref() == Some(&state) {
            return None;
        }
        let (first, final_) = match schedule {
            Some(s) if !pass => (s.first.as_ref(), s.last.as_ref()),
            _ => (None, None),
        };
        let edge = |r: &Arrival| Edge {
            name: if en { r.en.clone() } else { r.ko.clone() },
            time: departure_time(code, r.at),
        };
        let next_call = if here { sim.calls.iter().find(|i| **i > st.index) } else { None };
        let shown = state.clone();
        let display = BoardDisplay {
            page,
            dest: shown.dest,
            status: shown.status,
            marker,
            type_: type_.into(),
            express,
            now: shown.now,
            second: shown.second,
            due: shown.due,
            minutes: rem,
            next_minutes,
            arriving: arriving && !here && !pass,
            here,
            next: next_call.map(|i| course.stations[*i].stop.clone()),
            other_train: other.map(|o| OtherTrain {
                where_: if en {
                    format!("For {}", o.stop.en)
                } else {
                    format!("{}행", o.stop.name)
                },
                due: other_minutes,
                express: o.express,
            }),
            following,
            previous,
            date: (sim.environment_start != 0.).then(|| Calendar::new(local * 1000.)),
            number: sim.train.map_or(String::new(), |t| t.0.into()),
            first: first.map(edge),
            last: final_.filter(|l| Some(l.at) != first.map(|f| f.at)).map(edge),
        };
        self.last = Some(state);
        Some(display)
    }
}

/// Indicator above the platform of the other track. It shows only trains
/// booked against the player's direction, never the player's own train.
pub struct FarBoard {
    course: Arc<Course>,
    st: Platform,
    screen: Arc<PlatformScreen>,
    last: Option<FarState>,
}
/// Page, destination, status, position, clock and next stop.
type FarState = (f64, String, String, Option<f64>, String, Option<String>);
impl FarBoard {
    pub fn new(course: &Arc<Course>, st: &Platform, korail: bool) -> Self {
        Self { course: course.clone(), st: st.clone(), screen: Arc::new(PlatformScreen::facing(course, st, korail)), last: None }
    }
    pub fn paint(&self, p: &Pen) {
        let dest = format!("{}행", self.course.stations[0].stop.name);
        self.screen.draw(p, &BoardDisplay { dest, status: "잠시만 기다려 주십시오".into(), ..BoardDisplay::default() });
    }
    /// The screen alone, to draw on another thread.
    pub fn screen(&self) -> Arc<PlatformScreen> {
        self.screen.clone()
    }
    /// The new contents, or `None` while nothing shown has changed.
    pub fn update(&mut self, sim: &BoardInput) -> Option<BoardDisplay> {
        let (stations, st, now) = (&self.course.stations, &self.st, sim.service_time);
        let page = js::floor(sim.elapsed / 6.) % 8.;
        let en = page % 2. == 1.;
        let tr = |ko: &'static str, english: &'static str| if en { english } else { ko };
        let bound = |stop: &Stop| if en { format!("For {}", stop.en) } else { format!("{}행", stop.name) };
        // Counted along the other direction, as the screen does.
        let find = |d: f64| stations.iter().rposition(|s| s.d == d).map(|i| ((stations.len() - 1 - i) as f64, &stations[i].stop));
        let own = |run: &[Call]| run.iter().position(|c| c.station == st.d && c.arr > 0.);
        // The first train to call here that has not left yet.
        let mut run: Option<(&[Call], usize)> = None;
        for calls in sim.service.iter().flat_map(|s| &s.opposing) {
            let Some(at) = own(calls) else { continue };
            if js::or(calls[at].dep, calls[at].arr + 30.) >= now && run.is_none_or(|(best, i)| calls[at].arr < best[i].arr) {
                run = Some((calls, at));
            }
        }
        let mut shown = BoardDisplay {
            page,
            dest: bound(&stations[0].stop),
            status: tr("잠시만 기다려 주십시오", "Please wait").into(),
            type_: tr("일반", "Local").into(),
            ..BoardDisplay::default()
        };
        if let Some((run, at)) = run {
            let call = &run[at];
            if let Some((_, stop)) = find(run[run.len() - 1].station) {
                shown.dest = bound(stop);
            }
            shown.here = now >= call.arr;
            shown.arriving = !shown.here && call.arr - now < 20.;
            if !shown.here && !shown.arriving {
                shown.minutes = js::ceil((call.arr - now) / 60.);
            }
            let after = run[at + 1..].iter().find(|c| c.arr > 0.);
            if let Some(after) = after.filter(|_| shown.here) {
                shown.next = find(after.station).map(|(_, stop)| stop.clone());
            }
            shown.status = if shown.here {
                if after.is_some() { tr("열차 정차 중", "Now boarding") } else { tr("종착 열차입니다", "Last stop") }.into()
            } else if shown.arriving {
                tr("열차가 들어오고 있습니다", "Train approaching").into()
            } else if en {
                format!("Arrives in {} min", js::string(shown.minutes))
            } else {
                format!("{}분 후 도착 예정", js::string(shown.minutes))
            };
            let calls: Vec<_> = run.iter().filter(|c| c.arr != 0. || c.dep != 0.).collect();
            let passed = calls.iter().rposition(|c| js::or(c.arr, c.dep) <= now);
            if let Some((i, (from, _))) = passed.and_then(|i| Some((i, find(calls[i].station)?))) {
                let leave = js::or(calls[i].dep, calls[i].arr);
                let to = calls.get(i + 1).and_then(|c| Some((find(c.station)?.0, c.arr)));
                shown.marker = Some(from + to.filter(|&(_, due)| due > leave).map_or(0., |(to, due)| {
                    js::round(8. * js::min(1., js::max(0., (now - leave) / (due - leave))) * (to - from)) / 8.
                }));
            }
        }
        let local = js::or(sim.environment_start, 0.) / 1000. + 9. * 3600. + sim.elapsed;
        shown.now = clock(if sim.service.is_some() { now } else { local });
        shown.date = (sim.environment_start != 0.).then(|| Calendar::new(local * 1000.));
        let next = shown.next.as_ref().map(|stop| stop.name.clone());
        let state = (page, shown.dest.clone(), shown.status.clone(), shown.marker, shown.now.clone(), next);
        if self.last.as_ref() == Some(&state) {
            return None;
        }
        self.last = Some(state);
        Some(shown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::oracle::{Value, course, web};
    use crate::seoul::service::{SignalTrain, read_runs};
    use seoul_canvas::trace::{NoPictures, compare};

    fn sheet(ops: &Value, draw: impl FnOnce(&Pen)) -> Result<(), String> {
        let pen = Pen::new(1280., 360.).traced();
        draw(&pen);
        compare(&pen, &serde_json::from_str(ops.text()).unwrap(), &NoPictures)
    }
    fn call(v: &[f64]) -> Call {
        Call { station: v[0], arr: v[1], dep: v[2], ..Call::default() }
    }
    fn calls(v: &Value) -> Vec<Call> {
        v.list().iter().map(|c| call(&c.nums())).collect()
    }
    fn service(input: &Value) -> Option<Service> {
        let v = input["service"].some()?;
        let file = || std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/").to_string() + input["file"].text()).unwrap();
        let train = |t: &Value| SignalTrain { number: String::new(), calls: calls(&t["calls"]), reverse: t["reverse"].bool(), express: t["express"].bool(), limited: false };
        Some(Service {
            start: v["start"].num(),
            times: v["times"].list().iter().map(|c| c.nums()).map(|c| (c[0] as usize, call(&c[1..]))).collect(),
            opposing: v["opposing"].list().iter().map(calls).collect(),
            signal_trains: Some(v["signalTrains"].list().iter().map(train).collect()),
            runs: v["runs"].bool().then(|| read_runs(&file(), input["key"].text()).unwrap()),
            ..Service::default()
        })
    }
    fn stop(v: &Value) -> Stop {
        Stop { name: v["name"].text().into(), en: v["en"].text().into(), ..Stop::default() }
    }
    fn display(v: &Value) -> BoardDisplay {
        let text = |k: &str| v[k].some().map_or(String::new(), |v| v.text().into());
        let edge = |k: &str| v[k].some().map(|e| Edge { name: e["name"].text().into(), time: e["time"].text().into() });
        BoardDisplay {
            page: v["page"].num(),
            dest: text("dest"),
            status: text("status"),
            marker: v["marker"].some().map(Value::num),
            now: text("now"),
            type_: text("type"),
            express: v["express"].bool(),
            second: text("second"),
            due: text("due"),
            minutes: v["minutes"].num(),
            next_minutes: v["nextMinutes"].num(),
            arriving: v["arriving"].bool(),
            here: v["here"].bool(),
            previous: v["previous"].bool(),
            next: v["next"].some().map(stop),
            number: text("number"),
            other_train: v["otherTrain"]
                .some()
                .map(|o| OtherTrain { where_: o["where"].text().into(), due: o["due"].num(), express: o["express"].bool() }),
            following: v["following"]
                .some()
                .map(|f| Following { stop: stop(&f["stop"]), dwell: f["dwell"].bool(), marker: f["marker"].num() }),
            date: v["date"].some().map(|d| Calendar::new(d.num())),
            first: edge("first"),
            last: edge("last"),
        }
    }

    #[test]
    fn same_as_web() {
        let (mut count, mut errors) = (0, vec![]);
        for (case, v) in web("scene/board").entries() {
            let (input, output) = (&v["input"], v["output"].some());
            let Some(output) = output.map(Value::list) else { continue };
            if case == "screens" {
                let courses: Vec<_> = input["courses"].entries().iter().map(|(k, v)| (k, course(v))).collect();
                for (v, ops) in input["list"].list().iter().zip(output) {
                    let c = &courses.iter().find(|e| e.0 == v["course"].text()).unwrap().1;
                    let screen = PlatformScreen::new(c, &c.stations[v["index"].num() as usize], v["korail"].bool());
                    let d = display(&v["display"]);
                    count += 1;
                    if let Err(e) = sheet(ops, |p| screen.draw(p, &d)) {
                        errors.push(format!("screen {} {} {}: {e}", v["course"].text(), v["index"].num(), d.page));
                    }
                }
                continue;
            }
            let (c, service) = (course(input), service(input));
            let served: Vec<usize> = input["calls"].nums().iter().map(|i| *i as usize).collect();
            for (b, output) in input["boards"].list().iter().zip(output) {
                let st = &c.stations[b["index"].num() as usize];
                let mut board = StationBoard::new(&c, st, b["korail"].bool());
                count += 1;
                if let Err(e) = sheet(&output["first"], |p| board.paint(p)) {
                    errors.push(format!("{case} {}: {e}", st.stop.name));
                }
                for (k, (s, ops)) in b["states"].list().iter().zip(output["drawn"].list()).enumerate() {
                    let sim = BoardInput {
                        elapsed: s["elapsed"].num(),
                        position: s["position"].num(),
                        stopped: s["stopped"].bool(),
                        phase: match s["phase"].text() {
                            "open" => BoardPhase::Open,
                            "closing" => BoardPhase::Closing,
                            "closed" => BoardPhase::Closed,
                            "stopped" => BoardPhase::Stopped,
                            "opening" => BoardPhase::Opening,
                            _ => BoardPhase::Other,
                        },
                        current: s["current"].num() as usize,
                        target: s["target"].num() as usize,
                        last: input["final"].num() as usize,
                        calls: &served,
                        service: service.as_ref(),
                        service_time: s["time"].num(),
                        environment_start: input["environment"].num(),
                        train: input["train"].some().map(|t| (t[0].text(), t[1].text())),
                    };
                    let error = match (board.update(&sim), ops.some()) {
                        (None, None) => continue,
                        (Some(d), Some(ops)) => sheet(ops, |p| board.draw(p, &d)).err(),
                        (ours, _) => Some(format!("redrawn here {}, not in the web", ours.is_some())),
                    };
                    count += 1;
                    errors.extend(error.map(|e| format!("{case} {} {k}: {e}", st.stop.name)));
                }
            }
        }
        println!("{count} boards, {} differ", errors.len());
        assert!(errors.is_empty(), "{} of {count} boards differ\n{}", errors.len(), errors[..errors.len().min(12)].join("\n"));
    }
}
