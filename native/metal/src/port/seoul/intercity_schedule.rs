//! The timetable of src/scene/intercity.ts: which intercity trains share the
//! player's line and how far along it they are. The roads and cars are in
//! scene/intercity.rs.
use super::drive_state::DriveState;
use crate::course::Course;
use crate::js;
use crate::lines::Dir;
use serde::{Deserialize, Deserializer};
use std::collections::HashMap;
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
    /// Distances between successive coupling planes, from the leading end.
    /// The timetable, detailed rigs and distant models use the same car centres.
    pub const fn lengths(self) -> &'static [f64] {
        // KORAIL train guides 1505 and 2731 give the overall lengths. Keep the
        // existing 26.25 m end-car pitch. The intermediate pitches include
        // the connections beyond each 23.50 m shell. Individual gaps are estimates.
        const fn emu<const N: usize>(length: f64) -> [f64; N] {
            const END: f64 = 26.25;
            let mut cars = [(length - 2. * END) / (N - 2) as f64; N];
            cars[0] = END;
            cars[N - 1] = END;
            cars
        }
        const EUM: [f64; 6] = emu(150.5);
        const CHEONGRYONG: [f64; 8] = emu(199.1);
        match self {
            Self::Ktx => &[
                22.7, 21.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 21.7, 22.7,
            ],
            Self::Sancheon | Self::Srt => &[22.7, 21.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 21.7, 22.7],
            Self::Eum => &EUM,
            Self::Cheongryong => &CHEONGRYONG,
            Self::Mugunghwa => &[19.58, 23.5, 23.5, 23.5, 23.5, 23.5, 23.5],
            Self::Itx => &[24.5, 23.5, 23.5, 23.5, 23.5, 24.5],
            Self::Cheongchun => &[21., 20., 20., 20., 20., 20., 20., 21.],
            Self::Maeum => &[24.6, 23.75, 23.75, 24.6],
        }
    }

    /// Sum in placement order, including the end cars.
    #[cfg(test)]
    pub(crate) fn formation_length(self) -> f64 {
        self.lengths().iter().sum()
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
/// 수도권에서 떠나는 열차의 종착역. `intercity-data.json`은 수도권 둘레의 역만 담아 끝을 모른다. 2026년 8월의 시각표
/// (고속열차 08-03, 일반열차 08-06)에서 번호와 차종, 수도권의 시각이 같은 열차의 것을 옮겼다(scripts/seoul/intercity-ends.py).
/// 11월에도 같은 역까지 간다는 것은 추정이다. 161, 1173, 4045는 맞는 열차가 없다.
static ENDS: LazyLock<HashMap<u32, &'static str>> = LazyLock::new(|| {
    let read: HashMap<&'static str, Vec<u32>> = serde_json::from_str(include_str!("../data/intercity-ends.json")).expect("intercity termini");
    read.into_iter().flat_map(|(name, numbers)| numbers.into_iter().map(move |n| (n, name))).collect()
});
impl Row {
    /// 이 열차가 끝나는 역.
    pub fn terminus(&self) -> Option<&'static str> {
        // 서울로 오는 열차와 ITX-청춘은 마지막 역까지 자료에 있다.
        const LAST: [&str; 7] = ["서울역", "용산", "행신", "청량리", "수서", "판교", "춘천"];
        let last = self.stops.last()?.0;
        if LAST.contains(&last) { Some(last) } else { ENDS.get(&self.number.parse().ok()?).copied() }
    }
}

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
    /// Calls at platform 3 or 6 of Cheongnyangni, beside the mains (cheongnyangni_yard.rs). The Jungang
    /// trains from Seoul Station are coupled to one for Gangneung.
    pub beside: bool,
    /// 용산에서 서는 저상 승강장의 선로 번호(`berths`). 1호선에서만 있다.
    pub berth: Option<u8>,
}
impl Path {
    /// 시각표에서 이 열차의 줄.
    pub fn row(&self) -> Option<&'static Row> {
        let called = |r: &&Row| self.calls.iter().any(|c| !c.pass && r.stops.iter().any(|s| s.1 == c.time));
        ROWS.iter().filter(|r| r.number == self.number && r.days.0 & self.days.0 != 0).find(called)
    }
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
/// 안양에서 일반열차는 전철 승강장이 아니라 그 북쪽의 낮은 섬 둘(2번과 3번, OSM 624436706, 624436707)에 선다.
/// 전철 승강장의 안쪽 면은 울타리로 막혀 있었고(27950), 호차 번호판과 안내판은 낮은 섬에 있다(29740, 31694, 31695).
/// 앱의 정차점(전철 승강장의 가운데)에서 두 섬의 가운데까지는 217 m와 219 m다. 지도의 정차 마디에서 재면 110 m가 더 나온다.
/// 섬의 가운데에 선다는 것은 추정이다.
const ANYANG_LOW: f64 = 218.;
/// 수원에서 KTX(388 m)는 전철의 정차점이 아니라 그 남쪽에 선다. 지도의 낮은 섬(OSM 624413020, 624413022)은 정차점의 북쪽
/// 137 m에서 남쪽 286 m와 260 m까지라, 편성이 두 섬 안에 다 드는 가운데는 57~66 m뿐이다. 그 사이의 어디인지는 추정이다.
/// 짧은 열차는 정차점에 서도 섬 안이고, 실제로 어디에 서는지 몰라 그대로 둔다.
const SUWON_KTX: f64 = 62.;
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
        matches!(line, "중앙선" | "강릉선" | "경춘선")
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
        // The trains from Seoul Station come to the riverside road over the flyover at Yongsan. The
        // place is that of yongsan_traffic.rs. Those to Chuncheon leave this road beyond Jungnang, and
        // Toegyewon is as far from Cheongnyangni as on the Gyeongchun Line. Neither anchor permits
        // rendering there.
        if key == "Kc" {
            let place = |name: &str| at.get(name).unwrap_or(f64::NAN);
            let (seoul, toegyewon) = (place("용산") - 3150. * c.dir, place("청량리") + 12270. * c.dir);
            at.set("서울역", seoul);
            at.set("퇴계원", toegyewon);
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
            if let Some(metro) = at.get("안양") {
                at.set("안양", metro - ANYANG_LOW * c.dir);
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
    // Seobinggo has the only loops between Yongsan and Cheongnyangni. The shares of the way from the
    // city were set in the same manner (timetables of 2026-11-03 and 2026-12-24).
    let river = time("용산").or(time("서울역")).filter(|_| key == "Kc").map(|start| {
        let share = match (row.line == "경춘선", down) {
            (true, true) => 0.25,
            (true, false) => 0.24,
            (false, true) => 0.39,
            (false, false) => 0.45,
        };
        start + (city - start) * share
    });
    let mut add = |name: &str, t: f64| {
        if let Some(at) = positions.get(name).filter(|_| time(name).is_none()) {
            calls.push(Call { at, time: t, pass: true });
        }
    };
    if let Some(t) = river {
        add("서빙고", t);
    }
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

/// 수원에 서는 KTX는 대전까지 경부 본선을 달려 천안을 지난다. 시각표에는 그 시각이 없어, 수원 남쪽에서도 보이도록
/// 어림해 넣는다. 수원, 천안, 대전에 모두 서는 ITX-새마을 1021과 1102는 수원과 대전 사이
/// 시간의 41.0%와 41.4%를 수원과 천안 사이에 쓴다. KTX도 그 비율로 달린다는 것은 추정이다.
fn pass_cheonan(row: &Row, positions: &Positions, calls: &mut Vec<Call>) {
    const SHARE: f64 = 0.41;
    let time = |name: &str| row.stops.iter().find(|s| s.0 == name).map(|s| s.1);
    let (Some(suwon), Some(daejeon), None) = (time("수원"), time("대전"), time("천안")) else { return };
    let Some(at) = positions.get("천안") else { return };
    let pass = Call { at, time: suwon + (daejeon - suwon) * SHARE, pass: true };
    if daejeon > suwon { calls.push(pass) } else { calls.insert(0, pass) }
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
            // Only the Jungang Line itself goes on from Cheongnyangni to Yongsan. Trains to Haengsin
            // take the other way there, by Seoul Station. Gyeonggang trains leave it at Bubal.
            if !one && key != "Kh" && (name == "행신" || key != "Kc" && matches!(name, "용산" | "서울역")) {
                continue;
            }
            if let Some(at) = positions.get(name) {
                let long = one && name == "수원" && kind == IntercityKind::Ktx;
                let at = if long { at + SUWON_KTX * c.dir } else { at };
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
        if one && !via_gm && row.type_.starts_with("KTX") {
            pass_cheonan(row, &positions, &mut calls);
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
        let end = match key {
            "Kh" => Some("판교"),
            _ if kind == IntercityKind::Cheongchun => Some("춘천"),
            "Kc" | "Kf" => Some("청량리"),
            _ => None,
        };
        if let Some(end) = end.filter(|name| positions.get(name).is_some()) {
            rest(&mut calls, stops, end);
        }
        let beside = kind == IntercityKind::Eum && (row.line == "강릉선" || has("서울역"));
        paths.push(Path { number: row.number, kind, days, calls, forward, via_gm, stop_gm, beside, berth: None });
    }
    if one && let Some(yongsan) = positions.get("용산") {
        berths(&mut paths, yongsan, c.dir);
    }
    paths
}
/// 용산에 서는 열차의 선로를 정한다. 선로의 번호와 자리는 지도의 것이지만, 어느 열차가 어디에 서는지는 추정이다. 9·10번 섬에만
/// 온 편성이 드는 하행 KTX는 9번, 나머지 하행은 시각 차례로 8·7번, 상행은 12·13번이다. 시각이 같은 두 번호는 이어 달리는
/// 열차이므로 같은 선로에 선다.
fn berths(paths: &mut [Path], yongsan: f64, dir: Dir) {
    let time = |p: &Path| p.calls.iter().find(|q| !q.pass && q.at == yongsan).map(|q| q.time);
    let down = |p: &Path| p.forward * dir > 0.;
    let long = |p: &Path| down(p) && p.kind == IntercityKind::Ktx;
    for (way, roads) in [(true, [8, 7]), (false, [12, 13])] {
        let turns = |p: &Path| down(p) == way && !long(p);
        let mut times: Vec<f64> = paths.iter().filter(|p| turns(p)).filter_map(time).collect();
        times.sort_by(f64::total_cmp);
        times.dedup();
        for p in paths.iter_mut().filter(|p| turns(p)) {
            p.berth = time(p).and_then(|t| times.iter().position(|q| *q == t)).map(|i| roads[i % 2]);
        }
    }
    for p in paths.iter_mut().filter(|p| long(p)) {
        p.berth = time(p).map(|_| 9);
    }
}

/// Trains that begin or end at Cheongnyangni, Chuncheon or Pangyo stand at the platform for a
/// while. How long is an estimate. Two trains of one direction come at least eight minutes apart,
/// and no local leaves Pangyo in the twelve minutes before one of these or the four after it.
fn rest(calls: &mut Vec<Call>, stops: &[(&str, f64)], end: &str) {
    const BEFORE: f64 = 240.;
    const AFTER: f64 = 180.;
    let ends = |stop: Option<&(&str, f64)>| stop.is_some_and(|s| s.0 == end);
    if ends(stops.first()) {
        let call = calls[0];
        calls.insert(0, Call { time: call.time - BEFORE, ..call });
    } else if ends(stops.last()) {
        let call = calls[calls.len() - 1];
        calls.push(Call { time: call.time + AFTER, ..call });
    }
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

/// Where a train comes to rest, when it does and when it leaves, by the same estimate as
/// `intercity_position`.
fn stands(calls: &[Call]) -> impl Iterator<Item = (f64, [f64; 2])> + '_ {
    let dwell = |a: &Call, b: &Call| ((b.time - a.time) / 6.).min(15.);
    // Two calls at one place are the ends of a long stand (`rest`).
    let first = |(i, call): &(usize, &Call)| !call.pass && (*i == 0 || calls[i - 1].at != call.at);
    calls.iter().enumerate().filter(first).map(move |(i, call)| {
        let last = if calls.get(i + 1).is_some_and(|next| next.at == call.at) { i + 1 } else { i };
        let before = if i == 0 { 15. } else { dwell(&calls[i - 1], call) };
        let after = calls.get(last + 1).map_or(15., |next| dwell(&calls[last], next));
        (call.at, [call.time - before, calls[last].time + after])
    })
}
/// Seconds since the train came to rest at a call and until it leaves.
pub fn standing(calls: &[Call], days: Days, clock: IntercityClock) -> Option<[f64; 2]> {
    let previous_day = clock.time < calls.first()?.time - 80.;
    if !days.runs_on(clock.day - previous_day as i64) {
        return None;
    }
    let time = clock.time + if previous_day { DAY_SECONDS } else { 0. };
    stands(calls).find_map(|(_, [from, to])| (time >= from && time <= to).then_some([time - from, to - time]))
}
/// From when to when a train stands at `stop` on the days around `time`, which counts on over
/// midnight like that of `clock_of`.
pub fn stands_at(path: &Path, stop: f64, service: Option<Option<f64>>, time: f64) -> Vec<[f64; 2]> {
    let Some((_, [from, to])) = stands(&path.calls).find(|s| (s.0 - stop).abs() < 1.) else { return vec![] };
    let today = (time / DAY_SECONDS).floor();
    let days = [today - 1., today, today + 1.].into_iter().filter(|day| path.days.runs_on(clock_of(service, day * DAY_SECONDS).day));
    days.map(|day| [from, to].map(|t| t + day * DAY_SECONDS)).collect()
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
    use crate::seoul::service::Service;
    use std::sync::Arc;

    /// 문 옆 표시기에 적을 종착역. 모르는 것은 지어내지 않는다.
    #[test]
    fn every_train_knows_where_it_ends() {
        let unknown: Vec<&str> = ROWS.iter().filter(|r| r.terminus().is_none()).map(|r| r.number).collect();
        assert_eq!(unknown.len(), 3, "{unknown:?}");
        assert!(["161", "1173", "4045"].iter().all(|n| unknown.contains(n)), "{unknown:?}");
        let end = |number: &str| ROWS.iter().find(|r| r.number == number).unwrap().terminus();
        for (number, name) in [
            ("31", "부산"), ("79", "부산"), ("429", "광주송정"), ("869", "강릉"), ("703", "부전"), ("719", "안동"),
            ("810", "서울역"), ("158", "행신"), ("2001", "춘천"),
        ] {
            assert_eq!(end(number), Some(name), "{number}");
        }
        for row in ROWS.iter().filter(|r| r.number.ends_with(['0', '2', '4', '6', '8'])) {
            assert_eq!(row.terminus(), row.stops.last().map(|s| s.0), "{}", row.number);
        }
        // 표의 번호는 모두 지금 시각표에서 수도권을 떠나는 열차다.
        for number in ENDS.keys() {
            assert!(number % 2 == 1 && ROWS.iter().any(|r| r.number == number.to_string()), "{number}");
        }
    }

    /// 용산에 서는 열차는 어느 방향에서 보아도 같은 선로에 서고, 시각이 같은 두 번호는 한 선로에 선다.
    #[test]
    fn every_train_that_calls_at_yongsan_has_a_berth() {
        let data = crate::seoul::network::Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for key in ["K1", "K1S"] {
            for c in data.trunk(key) {
                let yongsan = c.stations.iter().find(|s| s.stop.name == "용산").unwrap().d;
                let paths = intercity_paths(&c, &ROWS, None);
                let mut seen: HashMap<(bool, bool, u64), u8> = HashMap::new();
                let mut count = HashMap::new();
                for p in &paths {
                    let call = p.calls.iter().find(|q| !q.pass && q.at == yongsan);
                    assert_eq!(call.is_some(), p.berth.is_some(), "{}", p.number);
                    let (Some(call), Some(berth)) = (call, p.berth) else { continue };
                    let down = p.forward * c.dir > 0.;
                    let long = down && p.kind == IntercityKind::Ktx;
                    assert!(if long { berth == 9 } else if down { [7, 8].contains(&berth) } else { [12, 13].contains(&berth) }, "{} {berth}", p.number);
                    assert_eq!(*seen.entry((down, long, call.time.to_bits())).or_insert(berth), berth, "{}", p.number);
                    *count.entry(berth).or_insert(0) += 1;
                }
                println!("{key} {:+} 용산: {count:?}", c.dir);
                assert_eq!(count.values().sum::<i32>(), 173);
                assert_eq!(paths.iter().find(|p| p.number == "429").unwrap().berth, Some(7));
            }
        }
    }

    #[test]
    fn itx_maeum_calls_and_passes_across_midnight() {
        use crate::seoul::network::{Database, departure};

        let data = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { data.route("K1S").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "K1S", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let at = |name: &str| c.stations.iter().find(|s| s.stop.name == name).unwrap().d;
            let paths = intercity_paths(&c, &ROWS, None);
            let maeum: Vec<_> = paths.iter().filter(|p| p.kind == IntercityKind::Maeum).collect();
            assert_eq!(maeum.len(), 3);
            for (number, way, count, suwon) in [("1007", 1., 5, 33720.), ("1014", -1., 6, 69780.), ("1506", -1., 5, 86430.)] {
                let p = maeum.iter().find(|p| p.number == number).unwrap();
                assert_eq!(p.forward, dir * way);
                assert_eq!(p.days, Days(0xfe));
                assert!(!p.via_gm && !p.stop_gm);
                // Jochiwon is a neighbouring time reference outside the playable line.
                assert_eq!(p.calls.len(), count);
                assert!(p.calls.iter().all(|q| !q.pass && q.at != at("병점")));
                assert!(p.calls.iter().any(|q| q.at == at("수원") && q.time == suwon));
                if number == "1506" {
                    assert!(p.calls.iter().any(|q| q.at == at("영등포") && q.time == 87750.));
                    assert!(p.calls.iter().any(|q| q.at == at("용산") && q.time == 88260.));
                }
                // Byeongjeom lies between two published stops. Its passage is interpolated.
                let side = |call: &Call| (call.at - at("병점")) * p.forward;
                let pair = p.calls.windows(2).find(|q| side(&q[0]) < 0. && side(&q[1]) > 0.).unwrap();
                for day in [0., 1.] {
                    let clock = |t| clock_of(Some(Some(day)), t);
                    let position = |t| position_on_day(&p.calls, p.forward, p.days, clock(t));
                    assert_eq!(position(suwon), Some(at("수원")));
                    assert_eq!(standing(&p.calls, p.days, clock(suwon)), Some([15., 15.]));
                    let mid = (pair[0].time + pair[1].time) / 2.;
                    assert!(standing(&p.calls, p.days, clock(mid)).is_none());
                    assert!((position(mid + 1.).unwrap() - position(mid - 1.).unwrap()) * p.forward > 0.);
                    assert!(position(p.calls.last().unwrap().time + 81.).is_none());
                }
            }
        }
    }

    #[test]
    fn a_train_that_begins_at_cheongnyangni_stands_there_first() {
        let call = |at, time| Call { at, time, pass: false };
        let mut calls = vec![call(500., 27240.), call(9000., 28170.)];
        rest(&mut calls, &[("청량리", 27240.), ("덕소", 28170.)], "청량리");
        let clock = |time| IntercityClock { day: 1, time };
        for t in 27000..=27240 {
            assert_eq!(intercity_position(&calls, 1., t as f64), Some(500.));
            assert!(standing(&calls, Days(1 << 1), clock(t as f64)).is_some());
        }
        assert_eq!(standing(&calls, Days(1 << 1), clock(27100.)), Some([115., 155.]));
        assert!(intercity_position(&calls, 1., 27270.).unwrap() > 500.);
        let mut calls = vec![call(9000., 1000.), call(500., 1900.)];
        rest(&mut calls, &[("덕소", 1000.), ("청량리", 1900.)], "청량리");
        assert_eq!(intercity_position(&calls, -1., 2080.), Some(500.));
    }

    #[test]
    fn emu_car_centres_keep_both_cab_origins() {
        // Independent offsets from the formation centre in the direction of travel.
        // Adding half of a presumed 0.80 m gap to each cab shifts both centres by 0.20 m.
        let (second, fourth) = (61.083_333_333, 12.216_666_667);
        let cases: [(IntercityKind, f64, &[f64]); 2] = [
            (IntercityKind::Eum, 150.5, &[62.125, 36.75, 12.25, -12.25, -36.75, -62.125]),
            (IntercityKind::Cheongryong, 199.1, &[86.425, second, 36.65, fourth, -fourth, -36.65, -second, -86.425]),
        ];
        for (kind, length, expected) in cases {
            let cars = kind.lengths();
            assert_eq!(cars.len(), expected.len());
            assert!((kind.formation_length() - length).abs() < 1e-8);
            let mut remaining = length / 2.;
            for (i, (&pitch, &centre)) in cars.iter().zip(expected).enumerate() {
                assert!((remaining - pitch / 2. - centre).abs() < 1e-8, "{kind:?} car {i}");
                remaining -= pitch;
            }
            assert!((remaining + length / 2.).abs() < 1e-8);
        }
    }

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

    /// 수원에 서는 KTX는 수원에서 사라지지 않고 천안까지 경부 본선을 달린다. 광명을 지나는 KTX는 그 남쪽에 없다.
    #[test]
    fn the_ktx_that_calls_at_suwon_goes_on_to_cheonan() {
        let data = crate::seoul::network::Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for c in data.trunk("K1S") {
            let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).unwrap().d;
            let (suwon, cheonan) = (at("P155"), at("P169"));
            let anyang = c.stations.iter().find(|s| s.stop.name == "안양").unwrap().d;
            let fast = |p: &&Path| matches!(p.kind, IntercityKind::Ktx | IntercityKind::Sancheon);
            let paths = intercity_paths(&c, &ROWS, None);
            let mut count = 0;
            for path in paths.iter().filter(fast).filter(|p| !p.via_gm) {
                // 수원에서는 긴 편성이 정차점의 남쪽에 선다.
                let own = |d: f64| path.calls.iter().find(|q| (q.at - d).abs() < SUWON_KTX + 1.).unwrap_or_else(|| panic!("{}", path.number));
                let (stop, pass) = (own(suwon), own(cheonan));
                assert!(!stop.pass && pass.pass);
                let down = path.forward * c.dir > 0.;
                assert_eq!(down, pass.time > stop.time);
                // 앞뒤로 줄곧 한쪽으로 달리고, 수원과 천안 사이의 평균은 재래선의 빠르기다.
                let speed = (cheonan - suwon).abs() / (pass.time - stop.time).abs() * 3.6;
                assert!((90. ..150.).contains(&speed), "{} {speed:.0} km/h", path.number);
                let (from, to) = (stop.time.min(pass.time), stop.time.max(pass.time));
                let places: Vec<_> = js::upto(from, to, 10.).map(|t| intercity_position(&path.calls, path.forward, t).unwrap()).collect();
                assert!(places.windows(2).all(|q| (q[1] - q[0]) * path.forward >= 0.), "{}", path.number);
                count += 1;
            }
            assert_eq!(count, 17);
            for path in paths.iter().filter(|p| p.via_gm) {
                assert!(path.calls.iter().all(|q| (q.at - anyang) * c.dir < 0.), "{}", path.number);
            }
        }
    }
}
