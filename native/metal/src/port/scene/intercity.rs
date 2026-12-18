//! src/scene/intercity.ts
//!
//! Which intercity trains are near, and where their cars stand. The models
//! belong to the renderer, which keeps one per `Train::id`.
use super::gwangmyeong::{Layout, gwangmyeong_layout};
use super::han::han_layout;
use super::way::{gap_at, siding_at};
use super::yeongdeungpo::yeongdeungpo_axis;
use super::yongsan_traffic::{YongsanTraffic, yongsan_cars, yongsan_traffic};
use crate::course::{Course, Frame};
use crate::js;
use crate::lines::Dir;
use crate::seoul::drive_state::DriveState;
use crate::seoul::track_spacing::JUNGNANG_FORK;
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
            Self::Sancheon => &[22.7, 21.7, 18.7, 18.7, 18.7, 18.7, 18.7, 18.7, 21.7, 22.7],
            Self::Eum => &[26.25, 24.5, 24.5, 24.5, 24.5, 26.25],
            Self::Cheongryong => &[26.25, MIDDLE, MIDDLE, MIDDLE, MIDDLE, MIDDLE, MIDDLE, 26.25],
            Self::Mugunghwa => &[19.58, 23.5, 23.5, 23.5, 23.5, 23.5, 23.5],
            Self::Itx => &[24.5, 23.5, 23.5, 23.5, 23.5, 24.5],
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
pub static ROWS: LazyLock<Vec<Row>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../../../../src/seoul/intercity-data.json")).expect("intercity timetable"));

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
    let day = (time / DAY_SECONDS).floor();
    let first = service.map_or(4, |s| if s.day == Some(1.) { 7 } else { 1 });
    IntercityClock { day: weekday(day as i64 + first), time: time - day * DAY_SECONDS }
}

fn terminal(c: &Course) -> Option<Layout> {
    if c.line.code != "K1G" {
        return None;
    }
    c.stations.iter().find(|s| s.stop.name == "광명").map(|s| gwangmyeong_layout(s.d, c.dir))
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
fn supported(key: &str) -> bool {
    key.starts_with("K1") || matches!(key, "Kc" | "Kf" | "Kh")
}
fn in_corridor(one: bool, key: &str, line: &str) -> bool {
    if one {
        matches!(line, "경부선" | "호남선" | "전라선" | "장항선" | "경전선" | "동해선")
    } else if key == "Kh" {
        line == "중부내륙선"
    } else {
        matches!(line, "중앙선" | "강릉선")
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
    fn new(c: &'a Course) -> Self {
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
        if key.starts_with("K1") {
            let origin = at.get("용산").unwrap_or_else(|| at.get("영등포").unwrap_or(f64::NAN) - YEONGDEUNGPO * c.dir);
            for (station, offset) in OFFSETS {
                if at.get(station).is_none() {
                    at.set(station, origin + offset * c.dir);
                }
            }
            if let Some(gm) = terminal(c) {
                at.set("광명", gm.center);
            }
        }
        at
    }
}

pub fn intercity_paths(c: &Course, rows: &[Row]) -> Vec<Path> {
    let key = c.line.code.as_str();
    let one = key.starts_with("K1");
    let mut paths = vec![];
    if !supported(key) {
        return paths;
    }
    let positions = Positions::new(c);
    for row in rows {
        let Some(kind) = IntercityKind::named(row.type_) else { continue };
        if !in_corridor(one, key, row.line) {
            continue;
        }
        let stops = &row.stops;
        let has = |name: &str| stops.iter().any(|s| s.0 == name);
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
        if calls.len() < 2 {
            continue;
        }
        let forward = js::sign(calls[1].at - calls[0].at);
        if forward.abs() != 1. || calls.windows(2).any(|q| (q[1].at - q[0].at) * forward <= 0. || q[1].time <= q[0].time) {
            continue;
        }
        paths.push(Path { number: row.number, kind, days: row.days, calls, forward, via_gm, stop_gm });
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

fn position_on_day(calls: &[Call], forward: f64, days: Days, clock: IntercityClock) -> Option<f64> {
    let previous_day = clock.time < calls[0].time - 80.;
    if !days.runs_on(clock.day - previous_day as i64) {
        return None;
    }
    intercity_position(calls, forward, clock.time + if previous_day { DAY_SECONDS } else { 0. })
}

/// The Jungang and Gyeongchun routes overlap through Jungnang. Beyond the
/// Mangwoo-line crossover (OSM 404546101), a KTX cannot follow the Kf player
/// north to the Gyeongchun platforms. Distances increase towards Mangwoo.
#[derive(Clone, Copy, Debug)]
struct Corridor {
    west: f64,
    east: f64,
}
fn jungang(c: &Course) -> Option<Corridor> {
    let gyeongchun = c.line.code == "Kf";
    if !gyeongchun && c.line.code != "Kc" {
        return None;
    }
    let at = |code: &str| Some(c.stations.iter().find(|s| s.stop.code == code)?.d * c.dir);
    Some(Corridor { west: at("K118")?, east: if gyeongchun { at("K119")? + JUNGNANG_FORK } else { at("K121")? } })
}

/// The lateral positions of the roads intercity trains run on.
#[derive(Clone, Copy, Debug)]
pub struct Roads {
    jungang: Option<Corridor>,
}
impl Roads {
    pub fn new(c: &Course) -> Self {
        Self { jungang: jungang(c) }
    }
    /// `intercityAxis`: `None` where no separate road is modelled.
    pub fn axis(&self, c: &Course, path: &Path, d: f64) -> Option<f64> {
        let down = path.forward * c.dir > 0.;
        let one = c.line.code.starts_with("K1");
        let clear = |x: f64, distance: f64| (distance >= 3.6).then_some(x);
        if let Some(han) = han_layout(c, d) {
            // A Gyeongbu express player may already be on the main pair.
            if han.pair == 4 {
                return None;
            }
            let x = han.positions[if down { 4 } else { 5 }];
            return clear(x, x.abs().min((x - han.gap).abs()).min((han.positions[4] - han.positions[5]).abs()));
        }
        let station = c.nearest(d);
        let code = station.stop.code.as_str();
        if code == "139" && one && (d - station.d).abs() < 475. {
            let x = yeongdeungpo_axis(c, station, d, down);
            return clear(x, x.abs().min((x - gap_at(c, d)).abs()));
        }
        if c.line.code == "K1G" && station.stop.name == "광명" {
            if !path.via_gm {
                return None;
            }
            let gm = gwangmyeong_layout(station.d, c.dir);
            if d < gm.start || d > gm.end {
                return None;
            }
            let road = match (path.stop_gm, down) {
                (true, true) => 2,
                (true, false) => 5,
                (false, true) => 3,
                (false, false) => 4,
            };
            return Some(gm.tracks[road]);
        }
        if c.tunnel(d) {
            return None;
        }
        let siding = station.siding.as_deref();
        if let Some(road) = self.jungang {
            let at = d * c.dir;
            if at > road.east && c.line.code == "Kf" {
                return None;
            }
            if at >= road.west && at <= road.east {
                // The two through roads continue across the points. Running out
                // of siding is not the end of the physical route.
                let x = if matches!(siding, Some("through" | "outer")) { siding_at(c, d) } else { 0. };
                return Some(if path.forward > 0. { x } else { gap_at(c, d) - x });
            }
        }
        siding?;
        if one {
            // Never continue a southbound train onto the Incheon or Seodongtan spur.
            let number = code.strip_prefix('P').filter(|n| n.len() == 3).and_then(|n| n.parse::<u32>().ok());
            let number = number.filter(|n| (142..=179).contains(n))?;
            if path.via_gm && number > 144 {
                return None;
            }
            // The Gunpo outer road and Dangjeong inner road switch sides at the
            // midpoint. No continuous third track is modelled through this throat.
            let next = if d > station.d { Some(station.index + 1) } else { station.index.checked_sub(1) };
            if let Some(next) = next.and_then(|i| c.stations.get(i))
                && next.parallel
                && (siding == Some("flank") || next.siding.as_deref() == Some("flank"))
                && (d - (station.d + next.d) / 2.).abs() < 220.
            {
                return None;
            }
        }
        let (x, gap) = (siding_at(c, d), gap_at(c, d));
        if x.abs().min((gap - x).abs()).min((gap - 2. * x).abs()) < 3.6 {
            return None;
        }
        Some(if path.forward > 0. { x } else { gap - x })
    }

    /// Reserve the whole formation before adding any cars. Through trains can
    /// pass a local on its platform road but cannot occupy the same track after
    /// the merge. Test the visible opposing train too, including free-run traffic.
    fn clear_formation(&self, c: &Course, path: &Path, at: f64, half: f64, position: f64, opposing: &[[f64; 2]]) -> bool {
        let count = (2. * half / 4.).ceil() as usize;
        let mut previous: Option<f64> = None;
        for i in 0..=count {
            let d = at - half + 2. * half * i as f64 / count as f64;
            let Some(x) = self.axis(c, path, d) else { return false };
            if previous.is_some_and(|p| (x - p).abs() > 1.5) {
                return false;
            }
            previous = Some(x);
            if x.abs() < 3.6 && (d - position).abs() < c.half_train + 6. {
                return false;
            }
            if !opposing.is_empty() && (x - gap_at(c, d)).abs() < 3.6 {
                let p = c.place(d, x * c.layout_sign(d), 0.);
                let near = |car: &[f64; 2]| js::hypot(&[p.x - car[0], p.z - car[1]]) < c.length_of_car / 2. + 6.;
                if opposing.iter().any(near) {
                    return false;
                }
            }
        }
        true
    }
}

/// Identifies one timetabled train for as long as the traffic lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrainId {
    Road(usize),
    /// On the single-track flyover at Yongsan.
    Flyover(usize),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarPose {
    /// Place in the formation, from the leading end.
    pub car: usize,
    pub position: [f64; 3],
    /// Radians about x, y and z, applied in the order YXZ.
    pub rotation: [f64; 3],
}
#[derive(Clone, Debug)]
pub struct Train {
    pub id: TrainId,
    pub kind: IntercityKind,
    /// The visible cars only.
    pub cars: Vec<CarPose>,
}
fn pose(car: usize, p: &Frame, q: &Frame, forward: Dir) -> CarPose {
    CarPose {
        car,
        position: [(p.x + q.x) / 2., (p.y + q.y) / 2., (p.z + q.z) / 2.],
        rotation: [
            js::atan2(q.y - p.y, js::hypot(&[q.x - p.x, q.z - p.z])),
            js::atan2(p.x - q.x, p.z - q.z),
            forward * (p.roll + q.roll) / 2.,
        ],
    }
}
struct Occupied {
    center: f64,
    half: f64,
    forward: f64,
}

pub struct IntercityTraffic {
    paths: Vec<Path>,
    crossing: Option<YongsanTraffic>,
    roads: Roads,
    /// In the order they appeared.
    trains: Vec<Train>,
    active: Vec<TrainId>,
    occupied: Vec<Occupied>,
    poses: Vec<CarPose>,
}
impl IntercityTraffic {
    /// `None` on lines that share no corridor with intercity trains.
    pub fn new(c: &Course) -> Option<Self> {
        supported(&c.line.code).then(|| Self {
            paths: intercity_paths(c, &ROWS),
            crossing: yongsan_traffic(c, &ROWS),
            roads: Roads::new(c),
            trains: vec![],
            active: vec![],
            occupied: vec![],
            poses: vec![],
        })
    }
    pub fn trains(&self) -> &[Train] {
        &self.trains
    }
    pub fn paths(&self) -> &[Path] {
        &self.paths
    }
    /// Takes the poses gathered for a train.
    fn place(&mut self, id: TrainId, kind: IntercityKind) {
        self.active.push(id);
        let i = self.trains.iter().position(|t| t.id == id).unwrap_or_else(|| {
            self.trains.push(Train { id, kind, cars: Vec::with_capacity(kind.lengths().len()) });
            self.trains.len() - 1
        });
        std::mem::swap(&mut self.trains[i].cars, &mut self.poses);
    }
    /// `opposing` holds x and z of every visible car of the opposing subway train.
    pub fn update(&mut self, sim: &DriveState, opposing: &[[f64; 2]]) {
        let c = sim.course;
        let clock = intercity_clock(sim);
        let position = sim.position;
        self.active.clear();
        self.occupied.clear();
        for index in 0..self.paths.len() {
            let path = &self.paths[index];
            let Some(at) = position_on_day(&path.calls, path.forward, path.days, clock) else { continue };
            if at < position - 440. || at > position + 850. {
                continue;
            }
            let (kind, forward) = (path.kind, path.forward);
            let lengths = kind.lengths();
            let half = lengths.iter().fold(0., |a, b| a + b) / 2.;
            // Coupled services can appear under two numbers in the published
            // timetable. Also prevent interpolated trains on one road overlapping.
            if self.occupied.iter().any(|p| p.forward == forward && (p.center - at).abs() < p.half + half + 20.) {
                continue;
            }
            let whole = self.roads.jungang.is_some_and(|road| at * c.dir + half >= road.west && at * c.dir - half <= road.east);
            if whole
                && (at < position - c.half_train - 90.
                    || at > position + c.half_train + 600.
                    || !self.roads.clear_formation(c, path, at, half, position, opposing))
            {
                continue;
            }
            self.poses.clear();
            let mut remaining = half;
            for (i, length) in lengths.iter().enumerate() {
                let center = at + forward * (remaining - length / 2.);
                remaining -= length;
                if !whole {
                    let behind = if c.line.code == "K1G" { 300. } else { 90. };
                    let ahead = if c.tunnel(center) { 310. } else { 600. };
                    if center < position - c.half_train - behind || center > position + c.half_train + ahead {
                        continue;
                    }
                }
                let span = length * 0.35 * forward;
                let Some(a) = self.roads.axis(c, path, center - span) else { continue };
                let Some(b) = self.roads.axis(c, path, center + span) else { continue };
                if (a - b).abs() > 3.5 {
                    continue;
                }
                if forward > 0. {
                    // Leave the road free for an express overtaking the player here.
                    let pass = c.track.service.as_ref().and_then(|s| s.times.get(&c.nearest(center).i));
                    let overtake = pass.and_then(|p| p.pass_at.filter(|t| *t != 0.).zip(p.leave.filter(|t| *t != 0.)));
                    let now = sim.service_time();
                    if overtake.is_some_and(|(from, to)| now >= from - 26. && now <= to + 26.) {
                        continue;
                    }
                }
                let p = c.place(center - span, a * c.layout_sign(center - span), 0.);
                let q = c.place(center + span, b * c.layout_sign(center + span), 0.);
                self.poses.push(pose(i, &p, &q, forward));
            }
            if self.poses.is_empty() || whole && self.poses.len() != lengths.len() {
                continue;
            }
            self.place(TrainId::Road(index), kind);
            self.occupied.push(Occupied { center: at, half, forward });
        }
        if let Some(id) = self.flyover(sim, clock) {
            self.place(id, IntercityKind::Eum);
        }
        let active = &self.active;
        self.trains.retain(|t| active.contains(&t.id));
    }
    /// Gathers the poses of the train on the flyover, if any.
    fn flyover(&mut self, sim: &DriveState, clock: IntercityClock) -> Option<TrainId> {
        let YongsanTraffic { rail, paths } = self.crossing.as_ref()?;
        let (c, position) = (sim.course, sim.position);
        if position < rail.from || position > rail.to {
            return None;
        }
        let lengths = IntercityKind::Eum.lengths();
        let half = lengths.iter().fold(0., |a, b| a + b) / 2.;
        for (index, path) in paths.iter().enumerate() {
            let calls = path.calls.each_ref().map(|q| Call { at: q.at, time: q.time, pass: false });
            let Some(at) = position_on_day(&calls, path.forward, path.days, clock) else { continue };
            if at < rail.track.start || at > rail.track.end {
                continue;
            }
            // The bridge is streamed in the same sections as the player's rails.
            // Do not let an entire train appear beyond the last loaded deck.
            let center = rail.yongsan + c.dir * at;
            let back = rail.from.max(position - c.half_train - 105.);
            let front = rail.to.min(position + c.half_train + if c.tunnel(position) { 330. } else { 620. });
            if center - half < back || center + half > front {
                continue;
            }
            let Some(cars) = yongsan_cars(rail, path, at, lengths) else { continue };
            self.poses.clear();
            let pose = |(i, [p, q]): (usize, &[_; 2])| pose(i, &Frame::from(*p), &Frame::from(*q), path.forward);
            self.poses.extend(cars.iter().enumerate().map(pose));
            // Both directions share the single physical alignment.
            return Some(TrainId::Flyover(index));
        }
        None
    }
}
