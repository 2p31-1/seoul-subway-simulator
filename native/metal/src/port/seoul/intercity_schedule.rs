//! The timetable of src/scene/intercity.ts: which intercity trains share the
//! player's line and how far along it they are. The roads and cars are in
//! scene/intercity.rs.
use super::drive_state::DriveState;
use crate::course::Course;
use crate::js;
use serde::{Deserialize, Deserializer};
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IntercityKind {
    Ktx,
    Sancheon,
    Eum,
    Cheongryong,
    Mugunghwa,
    Itx,
    Srt,
    Cheongchun,
    Maeum,
}
impl IntercityKind {
    fn named(type_: &str) -> Option<Self> {
        Some(match type_ {
            "KTX" => Self::Ktx,
            "KTX-산천" => Self::Sancheon,
            "KTX-이음" => Self::Eum,
            "KTX-청룡" => Self::Cheongryong,
            "무궁화호" => Self::Mugunghwa,
            "ITX-새마을" => Self::Itx,
            "ITX-청춘" => Self::Cheongchun,
            "ITX-마음" => Self::Maeum,
            _ => return None,
        })
    }
    /// `intercityLengths`: car lengths from the leading end.
    pub fn lengths(self) -> &'static [f64] {
        const MIDDLE: f64 = 146.6 / 6.;
        match self {
            Self::Ktx => &[
                22.7, 21.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 21.7, 22.7,
            ],
            Self::Sancheon | Self::Srt => &[22.7, 21.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 21.7, 22.7],
            Self::Eum => &[26.25, 24.5, 24.5, 24.5, 24.5, 26.25],
            Self::Cheongryong => &[26.25, MIDDLE, MIDDLE, MIDDLE, MIDDLE, MIDDLE, MIDDLE, 26.25],
            Self::Mugunghwa => &[19.58, 23.5, 23.5, 23.5, 23.5, 23.5, 23.5],
            Self::Itx => &[24.5, 23.5, 23.5, 23.5, 23.5, 24.5],
            Self::Cheongchun => &[21., 20., 20., 20., 20., 20., 20., 21.],
            Self::Maeum => &[24.6, 23.75, 23.75, 24.6],
        }
    }
}
/// Days of the week, with Monday as 1 at bit 1 and Sunday as 7.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Days(pub u8);
impl Days {
    fn runs_on(self, day: i64) -> bool {
        self.0 >> weekday(day) & 1 == 1
    }
}
impl<'de> Deserialize<'de> for Days {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let digits = <&str>::deserialize(d)?;
        Ok(Self(digits.bytes().fold(0, |days, b| days | 1 << (b - b'0'))))
    }
}
/// One train of the published timetable.
#[derive(Clone, Debug, Deserialize)]
pub struct Row {
    pub number: &'static str,
    #[serde(rename = "type")]
    pub type_: &'static str,
    pub line: &'static str,
    pub days: Days,
    pub stops: Vec<(&'static str, f64)>,
}
/// KORAIL's published timetable of 2026-11-03, followed by the ITX-Cheongchun,
/// which it leaves out. Those times were read station by station for the week
/// from 2026-12-24 (docs/express-trains.md): 36 trains from Monday to Thursday
/// and 52 from Friday to Sunday.
pub static ROWS: LazyLock<Vec<Row>> = LazyLock::new(|| {
    let read = |text: &'static str| -> Vec<Row> { serde_json::from_str(text).expect("intercity timetable") };
    [read(include_str!("../data/intercity-data.json")), read(include_str!("../data/cheongchun-data.json"))].concat()
});

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Call {
    pub at: f64,
    pub time: f64,
    /// Runs through without stopping.
    pub pass: bool,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Path {
    pub number: &'static str,
    pub kind: IntercityKind,
    pub days: Days,
    pub calls: Vec<Call>,
    /// 1 along the player's direction of travel, otherwise -1.
    pub forward: f64,
    pub via_gm: bool,
    pub stop_gm: bool,
}

const DAY_SECONDS: f64 = 86400.;
/// 1 is Monday, 7 is Sunday.
fn weekday(day: i64) -> i64 {
    (day - 1).rem_euclid(7) + 1
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IntercityClock {
    pub day: i64,
    pub time: f64,
}
/// The subway timetable offers weekday / holiday only. Use Monday and
/// Sunday respectively. Free runs use the calendar date of the KST clock.
pub fn intercity_clock(sim: &DriveState) -> IntercityClock {
    let service = sim.service();
    let time = if service.is_some() { sim.service_time() } else { sim.environment_start / 1000. + 32400. + sim.elapsed };
    clock_of(service.map(|s| s.day), time)
}
/// `service` is the day of the timetable, if there is one.
pub fn clock_of(service: Option<Option<f64>>, time: f64) -> IntercityClock {
    let day = (time / DAY_SECONDS).floor();
    let first = service.map_or(4, |day| if day == Some(1.) { 7 } else { 1 });
    IntercityClock { day: weekday(day as i64 + first), time: time - day * DAY_SECONDS }
}

// Relative distances in the game, measured on K1S from Yongsan. A shorter
// branch may need an off-route time anchor to locate a train BEFORE the fork.
// Such anchors never grant permission to render on the diverging branch.
const YEONGDEUNGPO: f64 = 5939.;
const OFFSETS: [(&str, f64); 9] = [
    ("서울역", -3149.),
    ("용산", 0.),
    ("영등포", YEONGDEUNGPO),
    ("안양", 20809.),
    ("수원", 38495.),
    ("오산", 53550.),
    ("평택", 71794.),
    ("천안", 93283.),
    ("광명", 18933.),
];
pub fn supported(key: &str) -> bool {
    key.starts_with("K1") || matches!(key, "Kc" | "Kf" | "KfG" | "Kh" | "KoS")
}
fn in_corridor(one: bool, key: &str, line: &str) -> bool {
    if one {
        matches!(line, "경부선" | "호남선" | "전라선" | "장항선" | "경전선" | "동해선")
    } else if key == "Kh" {
        line == "중부내륙선"
    } else if key == "KfG" {
        line == "경춘선"
    } else {
        matches!(line, "중앙선" | "강릉선") || key == "Kf" && line == "경춘선"
    }
}

/// Distances of the timetable's stations on this course.
struct Positions<'a> {
    stations: Vec<(&'a str, f64)>,
}
impl<'a> Positions<'a> {
    fn get(&self, name: &str) -> Option<f64> {
        self.stations.iter().find(|s| s.0 == name).map(|s| s.1)
    }
    fn set(&mut self, name: &'a str, d: f64) {
        match self.stations.iter_mut().find(|s| s.0 == name) {
            Some(s) => s.1 = d,
            None => self.stations.push((name, d)),
        }
    }
    fn new(c: &'a Course, gwangmyeong: Option<f64>) -> Self {
        let key = c.line.code.as_str();
        let mut at = Self { stations: Vec::with_capacity(c.stations.len() + OFFSETS.len()) };
        for s in &c.stations {
            at.set(&s.stop.name, s.d);
        }
        // The Kf platform lies on a different branch. Retain Kc's timing
        // reference for Sangbong, about 816 m east of Jungnang in both directions.
        // This anchor does not permit rendering beyond the Gyeongchun fork.
        if key == "Kf" {
            let jungnang = at.get("중랑").unwrap_or(f64::NAN);
            at.set("상봉", jungnang + 815.6 * c.dir);
        }
        // From Kwangwoon University the locals come to Sangbong on another road,
        // 4038 m beyond Cheongnyangni on that of the ITX-Cheongchun.
        if key == "KfG" && let Some(sangbong) = at.get("상봉") {
            at.set("청량리", sangbong - 4038. * c.dir);
        }
        if key.starts_with("K1") {
            let origin = at.get("용산").unwrap_or_else(|| at.get("영등포").unwrap_or(f64::NAN) - YEONGDEUNGPO * c.dir);
            for (station, offset) in OFFSETS {
                if at.get(station).is_none() {
                    at.set(station, origin + offset * c.dir);
                }
            }
            if let Some(center) = gwangmyeong {
                at.set("광명", center);
            }
        }
        at
    }
}

/// When a train runs through the stations it does not call at, on the lines
/// where it shares the road with the locals. The published times have none of
/// these. They come from trains that do call there, and were set so that trains
/// pass where the timetable of the subway has a local stand for five minutes
/// (docs/driving-signals.md).
fn add_passes(key: &str, row: &Row, positions: &Positions, calls: &mut Vec<Call>) {
    let time = |name: &str| row.stops.iter().find(|s| s.0 == name).map(|s| s.1);
    let Some(city) = time("청량리") else { return };
    let down = matches!(row.stops[0].0, "행신" | "서울역" | "용산" | "청량리");
    let way = if down { 1. } else { -1. };
    let mut add = |name: &str, t: f64| {
        if let Some(at) = positions.get(name).filter(|_| time(name).is_none()) {
            calls.push(Call { at, time: t, pass: true });
        }
    };
    if row.line == "경춘선" {
        add("퇴계원", city + way * 930.);
    } else {
        add("상봉", city + if down { 330. } else { -430. });
        // Beyond Jipyeong they call at one of these, so many seconds from Seowonju.
        let far = [("서원주", 0.), ("만종", 150.), ("원주", 130.), ("횡성", 530.)];
        let far = far.into_iter().find_map(|(name, more)| Some(time(name)? - way * more));
        let share = if down { 0.58 } else { 0.6 };
        let passed = far.map(|t| city + (t - city) * share);
        if let Some(t) = passed {
            add("양평", t);
        }
        let jipyeong = time("용문").map(|t| t + way * 160.).or(time("양평").map(|t| t + way * 455.)).or(passed.map(|t| t + way * 412.));
        if let Some(t) = jipyeong.filter(|_| key == "Kc") {
            add("지평", t);
        }
    }
    calls.sort_by(|a, b| a.time.total_cmp(&b.time));
}

/// `gwangmyeong` is the centre of the KTX platforms there, on the K1G only.
pub fn intercity_paths(c: &Course, rows: &[Row], gwangmyeong: Option<f64>) -> Vec<Path> {
    paths(c, rows, gwangmyeong, true)
}
/// `through` adds the times at which trains pass stations on a shared road.
fn paths(c: &Course, rows: &[Row], gwangmyeong: Option<f64>, through: bool) -> Vec<Path> {
    let key = c.line.code.as_str();
    let one = key.starts_with("K1");
    let mut paths: Vec<Path> = vec![];
    let through = through && matches!(key, "Kc" | "Kf" | "KfG");
    if !supported(key) {
        return paths;
    }
    let positions = Positions::new(c, gwangmyeong);
    for row in rows {
        let Some(kind) = IntercityKind::named(row.type_) else { continue };
        let stops = &row.stops;
        let has = |name: &str| stops.iter().any(|s| s.0 == name);
        if if key == "KoS" { !has("수서") } else { !in_corridor(one, key, row.line) } {
            continue;
        }
        // Two months after the merger the former SRT sets still make up most
        // of the Sancheon trains to Suseo. The share, three in four, is a guess.
        let own = |n: &str| n.parse::<u32>().is_ok_and(|n| n / 2 % 4 != 0);
        let kind = if kind == IntercityKind::Sancheon && has("수서") && own(row.number) { IntercityKind::Srt } else { kind };
        if one && (has("수서") || has("동탄")) {
            continue;
        }
        let stop_gm = has("광명");
        let via_gm = stop_gm
            || one
                && row.type_.starts_with("KTX")
                && !has("수원")
                && ["천안아산", "오송", "대전", "익산", "공주", "서대전"].into_iter().any(has);
        let mut calls = Vec::with_capacity(stops.len() + 1);
        for &(name, time) in stops {
            // Seoul–Cheongnyangni and the Gyeongchun fork are outside the
            // mapped Jungang corridor. Gyeonggang trains leave it at Bubal.
            if !one && key != "Kh" && matches!(name, "용산" | "행신" | "서울역") {
                continue;
            }
            if let Some(at) = positions.get(name) {
                calls.push(Call { at, time, pass: false });
            }
        }
        // Seoul's high speed trains share the tunnel with the GTX-A. One that
        // does not call at Dongtan passes it after 15.7 minutes: 1.5 fewer than
        // the published times of those that stop.
        if key == "KoS" && let [suseo] = calls[..] && let Some(at) = positions.get("동탄") {
            const RUN: f64 = 942.;
            if stops[0].0 == "수서" {
                calls.push(Call { at, time: suseo.time + RUN, pass: true });
            } else {
                calls.insert(0, Call { at, time: suseo.time - RUN, pass: true });
            }
        }
        if via_gm && !stop_gm && !calls.is_empty() {
            // A through KTX has no call here. Estimate its pass from the nearest
            // Seoul-area call and the modelled distance at 90 km/h.
            let anchor = calls.iter().copied().reduce(|a, b| if (a.at - b.at) * c.dir > 0. { a } else { b }).unwrap();
            let gm = positions.get("광명").unwrap();
            let down = stops[0].1 == calls[0].time || stops[0].0 == "행신";
            let time = anchor.time + (gm - anchor.at) * c.dir * if down { 1. } else { -1. } / 25.;
            let pass = Call { at: gm, time, pass: true };
            if down {
                calls.push(pass);
            } else {
                calls.insert(0, pass);
            }
        }
        if through {
            add_passes(key, row, &positions, &mut calls);
        }
        if calls.len() < 2 {
            continue;
        }
        let forward = js::sign(calls[1].at - calls[0].at);
        if forward.abs() != 1. || calls.windows(2).any(|q| (q[1].at - q[0].at) * forward <= 0. || q[1].time <= q[0].time) {
            continue;
        }
        let mut days = row.days;
        if through {
            // Two trains coupled as far as Seowonju have a number each.
            let same = |p: &&Path| p.forward == forward && p.calls.iter().any(|a| !a.pass && calls.contains(a));
            paths.iter().filter(same).for_each(|p| days.0 &= !p.days.0);
            if days.0 == 0 {
                continue;
            }
        }
        paths.push(Path { number: row.number, kind, days, calls, forward, via_gm, stop_gm });
    }
    paths
}

/// The published calls give one timestamp per stop. Approximate a short
/// dwell around it and join stops with constant acceleration / cruise / brake.
/// Extend just beyond each end so the tail can clear the platform.
pub fn intercity_position(calls: &[Call], forward: f64, time: f64) -> Option<f64> {
    let (first, last) = (calls.first()?, calls.last()?);
    if time < first.time - 80. || time > last.time + 80. {
        return None;
    }
    if time <= first.time || time >= last.time {
        let end = if time <= first.time { first } else { last };
        let dt = time - end.time;
        let moving = (dt.abs() - 15.).max(0.);
        return Some(end.at + forward * if end.pass { 25. * dt } else { js::sign(dt) * 0.32 * moving * moving });
    }
    let i = calls.partition_point(|call| call.time < time);
    let (a, b) = (calls[i - 1], calls[i]);
    let dwell = ((b.time - a.time) / 6.).min(15.);
    let start = a.time + if a.pass { 0. } else { dwell };
    let end = b.time - if b.pass { 0. } else { dwell };
    if time <= start {
        return Some(a.at);
    }
    if time >= end {
        return Some(b.at);
    }
    let ramp = ((end - start) * 0.4).min(40.);
    let (rise, fall) = (if a.pass { 0. } else { ramp }, if b.pass { 0. } else { ramp });
    let duration = end - start - (rise + fall) / 2.;
    let (t, u) = (time - start, end - time);
    let progress = if t < rise {
        t * t / (2. * rise)
    } else if u < fall {
        duration - u * u / (2. * fall)
    } else {
        t - rise / 2.
    };
    Some(a.at + (b.at - a.at) * progress / duration)
}

/// Seconds since the train came to rest at a call and until it leaves, by the
/// same estimate as `intercity_position`.
pub fn standing(calls: &[Call], days: Days, clock: IntercityClock) -> Option<[f64; 2]> {
    let previous_day = clock.time < calls.first()?.time - 80.;
    if !days.runs_on(clock.day - previous_day as i64) {
        return None;
    }
    let time = clock.time + if previous_day { DAY_SECONDS } else { 0. };
    let dwell = |a: &Call, b: &Call| ((b.time - a.time) / 6.).min(15.);
    calls.iter().enumerate().filter(|(_, call)| !call.pass).find_map(|(i, call)| {
        let before = if i == 0 { 15. } else { dwell(&calls[i - 1], call) };
        let after = calls.get(i + 1).map_or(15., |next| dwell(call, next));
        let since = time - (call.time - before);
        (since >= 0. && since <= before + after).then_some([since, before + after - since])
    })
}

pub fn position_on_day(calls: &[Call], forward: f64, days: Days, clock: IntercityClock) -> Option<f64> {
    let previous_day = clock.time < calls[0].time - 80.;
    if !days.runs_on(clock.day - previous_day as i64) {
        return None;
    }
    intercity_position(calls, forward, clock.time + if previous_day { DAY_SECONDS } else { 0. })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::lines::Journey;
    use crate::oracle::{Value, check, course};
    use crate::seoul::service::Service;
    use std::sync::Arc;

    #[test]
    fn a_train_stands_while_its_doors_may_be_open() {
        let call = |at, time, pass| Call { at, time, pass };
        let calls = [call(0., 1000., false), call(900., 1040., true), call(9000., 1600., false)];
        for t in 900..1720 {
            let clock = IntercityClock { day: 1, time: t as f64 };
            let Some([since, left]) = standing(&calls, Days(1 << 1), clock) else { continue };
            let at = |t| intercity_position(&calls, 1., t).unwrap();
            assert!((at(clock.time - since) - at(clock.time + left)).abs() < 1e-9, "{t}");
        }
        assert!(standing(&calls, Days(1 << 1), IntercityClock { day: 1, time: 1040. }).is_none());
        assert!(standing(&calls, Days(1 << 2), IntercityClock { day: 1, time: 1600. }).is_none());
    }

    pub fn kind_name(kind: IntercityKind) -> &'static str {
        match kind {
            IntercityKind::Ktx => "ktx",
            IntercityKind::Sancheon => "sancheon",
            IntercityKind::Eum => "eum",
            IntercityKind::Cheongryong => "cheongryong",
            IntercityKind::Mugunghwa => "mugunghwa",
            IntercityKind::Itx => "itx",
            IntercityKind::Srt => "srt",
            IntercityKind::Cheongchun => "cheongchun",
            IntercityKind::Maeum => "maeum",
        }
    }
    /// The player under way, with nothing but a place and a time.
    pub fn state<'a>(course: &'a Course, plan: &'a Journey, elapsed: f64, position: f64) -> DriveState<'a> {
        DriveState {
            course,
            plan,
            calls: &[],
            current: 0,
            target: 1,
            last: course.stations.len() - 1,
            position,
            speed: 0.,
            elapsed,
            environment_start: 0.,
            stopped: false,
            driving: true,
            ato: false,
            derail_risk: 0.,
            terminal_signal: None,
        }
    }
    pub fn plan(course: &Course, service: Option<Arc<Service>>) -> Journey {
        Journey { service, line: course.line.clone(), start: 0, dir: course.dir, stop_indices: None, train: None }
    }
    fn path(p: &Path) -> Value {
        let days: String = (1..=7).filter(|d| p.days.0 >> d & 1 == 1).map(|d| d.to_string()).collect();
        let calls = p.calls.iter().map(|q| Value::List(vec![q.at.into(), q.time.into(), q.pass.into()])).collect();
        Value::List(vec![
            p.number.into(),
            kind_name(p.kind).into(),
            days.into(),
            p.forward.into(),
            p.via_gm.into(),
            p.stop_gm.into(),
            Value::List(calls),
        ])
    }

    #[test]
    fn same_as_web() {
        // The clock does not look at the course.
        let anywhere = std::cell::OnceCell::new();
        check("seoul/intercity-schedule", |case, input| {
            if case == "clocks" {
                let trip = anywhere.get_or_init(|| course(&crate::oracle::web("seoul/intercity-schedule")["K3 1"]["input"]));
                let clock = |row: &Value| {
                    let service = row[0].some().map(|day| Arc::new(Service { day: Some(day.num()), ..Default::default() }));
                    let plan = plan(trip, service);
                    let environment_start = input["environmentStart"].num();
                    let c = intercity_clock(&DriveState { environment_start, ..state(trip, &plan, row[1].num(), 0.) });
                    Value::from([c.day as f64, c.time])
                };
                return Value::List(input["starts"].list().iter().map(clock).collect());
            }
            // The record knows nothing of the ITX-Cheongchun or the trains from Suseo.
            let rows: Vec<Row> = ROWS.iter().filter(|r| r.line != "경춘선").cloned().collect();
            let paths = paths(&course(input), &rows, input["gm"].some().map(Value::num), false);
            let at = |(p, times): (&Path, &Value)| {
                let at = |t| intercity_position(&p.calls, p.forward, t).unwrap_or(-1e9);
                Value::F64(times.nums().into_iter().map(at).collect())
            };
            Value::object([
                ("paths", Value::List(paths.iter().map(path).collect())),
                ("positions", Value::List(paths.iter().zip(input["times"].list()).map(at).collect())),
            ])
        });
    }
}
