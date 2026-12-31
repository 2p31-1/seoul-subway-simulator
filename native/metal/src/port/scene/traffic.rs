//! src/scene/traffic.ts
//!
//! Where the nearest opposing train and an overtaking express stand. The
//! models belong to the renderer, which moves their cars to these poses.
use super::guil::{Guil, guil_axis, guil_limits};
use super::guro_junction::guro_traffic;
use super::guro_yard::guro_layout;
use super::way::{gap_at, is_tube, far_siding_at, siding_at};
use super::wire_height::at_shoe;
use crate::course::{Course, Frame, Platform};
use crate::drive::signals::{self, Signals};
use crate::js;
use crate::lines::{clamp, mix, segment};
use crate::seoul::calendar::service_clock;
use crate::seoul::headways;
use crate::lines::{Journey, Network};
use crate::seoul::service::{Call, Service, SignalTrain, available, booked_counterpart, counterpart, free_trains, read_runs, runs_file};
use crate::seoul::map::l1::{self, beside_the_limited, joined_at_suwon, passed_at, seoul_bay, under};
use crate::seoul::track_spacing::shared_route;
use crate::seoul::trunk::{beside_view, refuge};
use crate::train::fleet::get_train_spec;

mod following;
mod continuation;
mod jumps;
#[cfg(test)]
mod continuity;
#[cfg(test)]
mod live_tests;
pub use following::FreeDay;
use following::{Observed, second_road};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarPose {
    /// Place in the formation, from the leading end.
    pub car: usize,
    /// 이 량의 집전판 위치에서 레일 윗면부터 전선까지의 거리.
    pub wire: f64,
    pub position: [f64; 3],
    /// Radians about x, y and z, applied in the order YXZ.
    pub rotation: [f64; 3],
}
/// What a train shows besides its place: `Train.update` of the web.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Motion {
    /// km/h
    pub speed: f64,
    /// 0 closed, 1 open, by the sides of the train itself.
    pub left: f64,
    pub right: f64,
    /// The nearest station, in `course.stations`.
    pub station: usize,
    pub standing: bool,
    pub limit: f64,
}
#[derive(Clone, Debug, Default)]
pub struct Shown {
    /// The visible cars only.
    pub cars: Vec<CarPose>,
    /// Whether the train moved on in this step, when `motion` is new. An
    /// overtaking train does so even while all of its cars are out of range.
    pub updated: bool,
    pub motion: Motion,
    /// Where its open doors meet a platform, on the map at rail height.
    pub edge: Option<[f64; 3]>,
}
impl Shown {
    /// Whether the doors that are open face `p`, by the heading of the cars. True while all are shut.
    pub fn faces(&self, p: [f64; 3]) -> bool {
        let near = |c: &&CarPose| (c.position[0] - p[0]).hypot(c.position[2] - p[2]);
        let Some(car) = self.cars.iter().min_by(|a, b| near(a).total_cmp(&near(b))) else { return true };
        let (s, k) = car.rotation[1].sin_cos();
        // It runs to (-s, -k), so that its right is (k, -s).
        let right = (p[0] - car.position[0]) * k - (p[2] - car.position[2]) * s;
        (if right > 0. { self.motion.left } else { self.motion.right }) == 0.
    }
    /// How far its doors are open, on whichever side.
    pub fn open(&self) -> f64 {
        self.motion.left.max(self.motion.right)
    }
}
/// Beside the middle of a train at `at`, where its side is. `side` as in `Course::place`.
pub(crate) fn beside(c: &Course, d: f64, at: [f64; 3], side: f64) -> [f64; 3] {
    let (p, q) = (c.place(d, 0., 0.), c.place(d, 1., 0.));
    [at[0] + (q.x - p.x) * side * SILL, at[1], at[2] + (q.z - p.z) * side * SILL]
}
/// From the middle of a train to its doors.
const SILL: f64 = 1.55;
/// The headlight of the opposing train.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beam {
    pub position: [f64; 3],
    pub target: [f64; 3],
    pub intensity: f64,
}

/// The beam is dim in the open and bright in a tunnel. It changes over the 40 m about a portal,
/// not in one step as the head of the train goes through.
fn beam_at(c: &Course, head: f64) -> f64 {
    const REACH: i32 = 10;
    let inside = (-REACH..=REACH).filter(|i| c.tunnel(head + f64::from(*i) * crate::course::STEP)).count();
    mix(5., 96., inside as f64 / f64::from(2 * REACH + 1))
}

/// How far behind and ahead of the train the other one is drawn.
const SIGHT: [f64; 2] = if crate::material::WEB_LOOK { [180., 355.] } else { [420., 480.] };

// Snapshot the opposite-direction service spacing once at boarding. Traffic
// proceeds on the same local simulation clock as the player, including pause
// and fast-forward. Only the nearest visible consist gets a 3D model.
#[derive(Clone, Copy, Debug)]
struct PathRun {
    at: f64,
    v: f64,
    /// Past the first station when none is left.
    target: Option<usize>,
    dwell: f64,
    id: usize,
}
/// Seconds at a stop without a timetable.
const STAY: f64 = 22.;
impl PathRun {
    fn step(&mut self, c: &Course, dt: f64) {
        let Some(target) = self.target.filter(|_| self.dwell <= 0.) else {
            self.dwell -= dt;
            return;
        };
        let stop = c.stations[target].meets;
        let dist = self.at - stop;
        let desired = (dist.max(0.) * 1.47).sqrt().min(c.suggested(self.at) / 3.6);
        let a = clamp((desired - self.v) * 2., -1.04, 0.82);
        self.v = (self.v + a * dt).max(0.);
        self.at -= self.v * dt;
        // The last half metre is still part of the approach. Clamp only
        // when this step actually reaches the stopping point.
        if self.at <= stop {
            self.at = stop;
            self.v = 0.;
            self.dwell = STAY;
            self.target = target.checked_sub(1);
        }
    }
}

/// `freeTimetable`: both directions of both service days, for a
/// free run on a line with a timetable. `start` and the stops of Line 2 begin
/// at the boarding station, which the timetable numbers by its own order.
/// `read` gives a file of the data folder, as `service/K2-0.bin`.
pub fn free_timetable(plan: &Journey, c: &Course, net: &Network, read: impl Fn(&str) -> Option<Vec<u8>>) -> Option<[FreeDay; 2]> {
    let line = &plan.line;
    if plan.service.is_some() || !available(&line.code) {
        return None;
    }
    let index = if line.code == "K2" {
        let own = net.iter().find(|l| l.code == line.code)?;
        let name = &line.stops[plan.start].name;
        own.stops.iter().position(|s| s.name == *name).unwrap_or(usize::MAX)
    } else {
        plan.start
    };
    Some([0., 1.].map(|day| {
        let runs = read(&runs_file(&line.code, day)).and_then(|file| read_runs(&file, &line.code).ok());
        runs.map_or_else(FreeDay::default, |runs| {
            let table = FreeDay::on_day(c, &runs, index, day);
            // 거리로 옮긴 정차표에는 시발 계통과 대피 정보가 없다. 원표를 읽은 자리에서
            // 공통 구간 필터를 거친 맞은편 열차 순서로만 배정을 남긴다.
            if down_islands(c) {
                c.memo.peek(FreeDown::default).0[day as usize].get_or_init(|| down_stops(c, &runs, &table.against));
            }
            table
        })
    }))
}

/// Metres within which the cars of a train on the same road are drawn.
pub const SEEN: f64 = 900.;

/// 하행 섬의 어느 면에 서는가. 기준 하행이 이미 2번이면 1번이 상대편의 대피선 자리에 있다.
struct DownStop {
    station: usize,
    second: bool,
    across: bool,
}

/// 같은 선형에서 평일과 휴일의 열번과 열차 순서가 서로 다르다.
#[derive(Default)]
struct FreeDown([std::sync::OnceLock<Vec<Vec<DownStop>>>; 2]);

pub struct Traffic {
    trains: Vec<PathRun>,
    /// Where a run without any timetable began, until its trains are set out.
    untimed: Option<f64>,
    /// Whether each opposing train of the timetable takes the inner pair at Guil.
    inner: Vec<bool>,
    /// Whether each of them has the other pair of roads at the stations where an
    /// express passes the local trains.
    swapped: Vec<bool>,
    /// 1호선 상행에서 보는 하행의 선로와 문 쪽. 시각표의 마주 오는 열차 순서다.
    down: Vec<Vec<DownStop>>,
    free_down: Option<std::sync::Arc<FreeDown>>,
    /// 본선을 달리는 서울 급행에서만: `signal_trains`의 차례로, 옆의 다른 선로를 달리는 열차가 급행 선로의 것인가.
    /// 서울 급행끼리는 같은 선로를 쓰므로 None이다.
    others: Vec<Option<bool>>,
    /// 그 가운데 마주 오는 열차.
    against: Vec<Option<bool>>,
    cars: usize,
    car_length: f64,
    /// Time of the trip up to which the trains have moved.
    previous: f64,
    trajectory: Option<usize>,
    pub other: Shown,
    /// Empty except while an express overtakes the player.
    pub passing: Shown,
    /// The nearest trains ahead and behind on this road, by their place in
    /// the timetable. Those farther than `SEEN` have no visible cars.
    pub same: Vec<(usize, Shown)>,
    pub light: Option<Beam>,
    /// To the opposing train, infinite when it is out of sight.
    pub distance: f64,
    /// Free runs, indexed by weekday and holiday.
    timetable: Option<[FreeDay; 2]>,
    /// The road at Gwangun, indexed as in signal_trains.
    second: Vec<bool>,
    opposing_numbers: Vec<String>,
    /// Scene-only paths beyond a signal timetable's shared track.
    branches: continuation::Branches,
    booked_surface: continuation::Seoul,
    same_paths: Vec<(usize, continuation::Path)>,
    /// Last scheduled train actually placed in the opposing slot.
    visible_other: Option<usize>,
    last_clock: Option<f64>,
    observed: Vec<Observed>,
}
impl Traffic {
    /// `start` is where the player boards, `elapsed` the time of a trip that
    /// is gone on with: it has not left these trains behind. `timetable` holds the
    /// opposite-direction runs of a free run on a line with a timetable, by
    /// service day (weekday, holiday): see `free_timetable`.
    pub fn new(c: &Course, start: f64, elapsed: f64, timetable: Option<[FreeDay; 2]>) -> Self {
        let service = c.track.service.as_deref();
        // A free run follows the timetable at the environment clock. A line
        // without one has the published intervals (seoul/headways.rs).
        let timetable = timetable.filter(|_| service.is_none());
        let untimed = (service.is_none() && timetable.is_none()).then_some(start);
        let spec = get_train_spec(&c.line.code, None);
        let list = || service.filter(|_| seoul_bay(c).is_some()).and_then(|s| s.signal_trains.as_ref()).into_iter().flatten();
        let other = |t: &SignalTrain| (!t.limited).then_some(t.express);
        let scheduled = service.and_then(|s| s.signal_trains.as_deref()).unwrap_or_default();
        Self {
            trains: vec![],
            untimed,
            inner: guil_limits(c).zip(service).map_or(vec![], |(g, s)| inner_pair(c, &g, s)),
            swapped: service.map_or(vec![], |s| swapped(c, s)),
            down: service
                .and_then(|s| s.booking.as_ref())
                .filter(|_| down_islands(c))
                .map_or_else(Vec::new, |b| down_stops(c, &b.runs, scheduled)),
            free_down: (timetable.is_some() && down_islands(c)).then(|| c.memo.get(FreeDown::default)),
            others: list().map(other).collect(),
            against: list().filter(|t| t.reverse).map(other).collect(),
            cars: spec.count as usize,
            car_length: spec.length,
            previous: elapsed,
            trajectory: None,
            other: Shown::default(),
            passing: Shown::default(),
            same: vec![],
            light: None,
            distance: f64::INFINITY,
            timetable,
            second: service.and_then(|s| s.booking.as_ref()).map_or_else(Vec::new, |b| second_road(c, &b.runs, scheduled)),
            opposing_numbers: scheduled.iter().filter(|t| t.reverse).map(|t| t.number.clone()).collect(),
            branches: service.and_then(|s| s.booking.as_ref()).map_or_else(Default::default, |b| {
                continuation::Branches::new(c, &b.runs, scheduled, b.day, true)
            }),
            booked_surface: continuation::Seoul::new(c, scheduled.iter()),
            same_paths: Vec::new(),
            visible_other: None,
            last_clock: None,
            observed: Vec::new(),
        }
    }
    /// An express passing the player's train at a station, on the siding road.
    fn overtake(&mut self, c: &Course, guil: Option<&Guil>, service: &Service, d: f64, elapsed: f64) {
        self.passing.cars.clear();
        self.passing.updated = false;
        self.passing.edge = None;
        let station = c.nearest(d);
        let time = |t: Option<f64>| t.filter(|t| *t != 0.);
        let call = service.times.get(&station.i);
        let Some((arrival, departure)) = call.and_then(|c| time(c.pass_at).zip(time(c.leave))) else { return };
        let t = service.start + elapsed;
        if station.siding.is_none() || t < arrival - 26. || t > departure + 26. || (station.d - d).abs() > 240. {
            return;
        }
        let dt = if t < arrival { t - arrival } else { (t - departure).max(0.) };
        let stop = departure > arrival;
        let speed = if stop { (dt.abs() * 0.88).min(16.) } else { 18. };
        let distance = if stop {
            js::sign(dt) * (speed * speed / 1.76 + 16. * (dt.abs() - 16. / 0.88).max(0.))
        } else {
            dt * speed
        };
        let center = station.berth + distance;
        let point = |p: f64| match guil.filter(|g| p >= g.a && p <= g.b) {
            Some(g) => {
                let q = guil_axis(c, g, p, if c.dir > 0. { 1. } else { 2. });
                c.place(p, q.x * c.layout_sign(p), q.y)
            }
            None => c.place(p, siding_at(c, p) * c.layout_sign(p), 0.),
        };
        for car in 0..self.cars {
            let at = c.car(center, car as f64);
            if station.away(at) >= 150. {
                continue;
            }
            let (pos, a, b) = (point(at), point(at - 4.), point(at + 4.));
            self.passing.cars.push(CarPose {
                car,
                wire: at_shoe(c, at, true),
                position: [pos.x, pos.y, pos.z],
                rotation: [pos.pitch, js::atan2(a.x - b.x, a.z - b.z), c.frame(at).roll],
            });
        }
        let door = if station.side > 0. { clamp((t - arrival).min(departure - t) / 2., 0., 1.) } else { 0. };
        // The other road is at the back of the island where there is one between.
        let side = c.door_side(station) * if island_between(c, station) { -1. } else { 1. };
        let p = point(center);
        self.passing.edge = (door > 0.).then(|| beside(c, center, [p.x, p.y, p.z], side));
        self.passing.updated = true;
        self.passing.motion = Motion {
            speed: speed * 3.6,
            left: if side < 0. { door } else { 0. },
            right: if side > 0. { door } else { 0. },
            station: station.index,
            standing: dt == 0.,
            limit: c.limit(center),
        };
    }
    /// The trains that share the road with the player.
    fn follow(&mut self, c: &Course, mut near: Vec<signals::Shown>, d: f64, waits: bool) {
        let circle = self.timetable.is_some() && c.closed_circuit();
        let delta = |p: f64| if circle { (p - d + c.length * 0.5).rem_euclid(c.length) - c.length * 0.5 } else { p - d };
        near.sort_by(|a, b| delta(a.at).abs().total_cmp(&delta(b.at).abs()));
        let ahead = near.iter().filter(|t| delta(t.at) > 0.).take(2);
        let behind = near.iter().filter(|t| delta(t.at) <= 0.).take(1);
        let guil = guil_limits(c);
        self.same.clear();
        for t in ahead.chain(behind) {
            // One of two trains side by side stands on the road beside.
            let station = c.nearest(t.at);
            // On Line 9 only an express goes past; the next local comes on the road of the player.
            let passes = t.express || !c.line.code.starts_with("K9");
            // Seen from a local, one that is passed waits on the road of the player, too, unless it
            // is where the player is.
            let passed = t.aside && (t.express || c.line.code != "K9" || (t.at - d).abs() < 2. * c.half_train + 20.);
            // The road of an express has no platform where it goes past. Every local train stops
            // on the loop there, also one that nobody passes.
            let loops = c.line.code == "K9X" && !t.express && station.siding.as_deref() == Some("bypass");
            let beside = loops || passed || waits && passes && (t.at - d).abs() < 420.;
            let second = self.gwangun(station, t.id);
            if second.is_none() && beside && station.siding.is_none() {
                continue;
            }
            // 서울 급행이 본선에 있는 동안 완행과 다른 급행은 제 선로를 달린다. 비켜 선 열차는 대피선에 있다.
            let kind = self.others.get(t.id).copied().flatten().filter(|_| !t.aside);
            let road = |p: f64| kind.map(|rapid| beside_the_limited(c, p, rapid, false));
            if road(t.at) == Some(None) {
                continue;
            }
            let point = |p: f64| match guil.filter(|g| beside && p >= g.a && p <= g.b) {
                // Follow the actual turnout on either side of the island, including curves
                // under the end cars. On the second road siding_at points back to the first.
                _ if let Some(second) = second => {
                    let shift = if second != (c.door_side(station) < 0.) && c.nearest(p).stop.code == "119" { siding_at(c, p) } else { 0. };
                    c.place(p, shift * c.layout_sign(p), 0.)
                }
                _ if let Some(Some([x, y])) = road(p) => c.place(p, x * c.layout_sign(p), y),
                Some(g) => {
                    let q = guil_axis(c, &g, p, if c.dir > 0. { 1. } else { 2. });
                    c.place(p, q.x * c.layout_sign(p), q.y)
                }
                // The roads in the middle of Gunpo are the mains. The express goes around the platforms.
                None if beside => c.place(p, passed_at(c, p).unwrap_or_else(|| siding_at(c, p)) * c.layout_sign(p), 0.),
                None => c.place(p, 0., 0.),
            };
            let mut shown = Shown { updated: true, ..Shown::default() };
            let branch = self.same_paths.iter().find(|(id, _)| *id == t.id).map(|v| &v.1);
            for car in 0..self.cars {
                let at = c.car(t.at, car as f64);
                let at = if circle { at.rem_euclid(c.length) } else { at };
                if let Some(path) = branch {
                    if delta(at).abs() <= SEEN {
                        shown.cars.push(path.car(t.at, car));
                    }
                    continue;
                }
                // Track chainage ends at the stopping point, not at the
                // platform end. Each half of a berthed train still exists.
                if delta(at).abs() > SEEN || at < -c.half_train || at > c.length + c.half_train || road(at) == Some(None) {
                    continue;
                }
                let (pos, a, b) = (point(at), point(at - 4.), point(at + 4.));
                let rotation = [pos.pitch, js::atan2(a.x - b.x, a.z - b.z), c.frame(at).roll];
                shown.cars.push(CarPose { car, wire: at_shoe(c, at, true), position: [pos.x, pos.y, pos.z], rotation });
            }
            let door = t.standing.map_or(0., |[since, left]| clamp((since - 1.).min(left - 3.) / 1.9, 0., 1.));
            let side = c.door_side(station) * if beside && passed_at(c, station.d).is_none() && island_between(c, station) { -1. } else { 1. };
            let side = second.map_or_else(|| kind.and_then(|rapid| their_side(c, t.at, rapid, false)).unwrap_or(side), |on| if on { -1. } else { 1. });
            let p = point(t.at);
            shown.edge = (door > 0.).then(|| self::beside(c, t.at, [p.x, p.y, p.z], side));
            shown.motion = Motion {
                speed: t.v * 3.6,
                left: if side < 0. { door } else { 0. },
                right: if side > 0. { door } else { 0. },
                station: station.index,
                standing: t.standing.is_some(),
                limit: c.limit(t.at),
            };
            if beside && !t.aside && !loops {
                // Whoever listens for a passing train finds it here too.
                self.passing = shown.clone();
            }
            self.same.push((t.id, shown));
        }
    }
    /// Where trains stand with open doors, and how far those are open. The
    /// screen doors there move with them.
    pub fn doors(&self) -> Vec<([f64; 3], f64)> {
        let all = [&self.other, &self.passing].into_iter().chain(self.same.iter().map(|s| &s.1));
        all.filter_map(|s| Some((s.edge?, s.open()))).collect()
    }
    /// `d` is the player's position, `elapsed` the time since boarding and
    /// `clock` the environment time of a free run in epoch seconds.
    /// `signals` has the trains on the player's own road.
    /// `service` is that of the trip, which changes on every lap of Line 2.
    pub fn update(&mut self, c: &Course, service: Option<&Service>, d: f64, elapsed: f64, clock: Option<f64>, signals: Option<&Signals>) {
        self.observed.clear();
        self.same_paths.clear();
        let mut dt = (elapsed - self.previous).max(0.);
        let now = service.map(|s| s.start + elapsed).or(clock);
        let consecutive = self.last_clock.zip(now).is_some_and(|(before, after)| {
            after >= before && (after - before - dt).abs() < 0.5 && dt < TURN
        });
        self.last_clock = now;
        let seen = self.visible_other.take().filter(|_| consecutive && !self.other.cars.is_empty());
        let mut chosen = None;
        self.previous = elapsed;
        while dt > 0.0001 {
            let chunk = dt.min(0.2);
            self.trains.iter_mut().for_each(|t| t.step(c, chunk));
            self.trains.retain(|t| t.target.is_some() || t.dwell > 0.);
            dt -= chunk;
        }
        if let Some((start, clock)) = self.untimed.zip(clock) {
            self.trains = set_out(c, start, clock);
            self.untimed = None;
        }
        let behind = d - c.half_train * 2. - 45.;
        let followed = self.trajectory.and_then(|id| self.trains.iter().find(|t| t.id == id));
        let mut near = followed.filter(|t| t.at >= behind);
        if near.is_none() {
            for t in self.trains.iter().filter(|t| t.at > behind && t.dwell <= TURN) {
                if near.is_none_or(|n| (t.at - d).abs() < (n.at - d).abs()) {
                    near = Some(t);
                }
            }
        }
        self.trajectory = near.map(|t| t.id);
        let mut run = near.map(|t| (t.at, t.v, t.dwell, STAY - t.dwell));
        let (mut inner, mut swapped, mut kind) = (false, false, None);
        let mut branch = None;
        let mut parked = None;
        let mut down: &[DownStop] = &[];
        let guil = guil_limits(c);
        if let Some(service) = service {
            match signals {
                Some(signals) => {
                    self.passing = Shown::default();
                    let near = signals.trains(service.start + elapsed).filter(|t| (t.at - d).abs() < SEEN + 600.).filter(|t| {
                        if let Some(path) = self.booked_surface.path(t.id, t.at) {
                            if path.separate(c, d) { return false; }
                            self.same_paths.push((t.id, path));
                        }
                        true
                    }).collect();
                    self.follow(c, near, d, signals.waits());
                }
                None => {
                    self.same.clear();
                    self.overtake(c, guil.as_ref(), service, d, elapsed);
                }
            }
            for (i, calls) in service.opposing.iter().enumerate() {
                let time = service.start + elapsed;
                let Some((other, route)) = self.branches.sample(c, i, calls, time, true) else {
                    if seen == Some(i) {
                        parked = self.branches.retain(c, i, calls, time, true, d).map(|(t, path)| (i, t, path));
                    }
                    continue;
                };
                if route.as_ref().is_some_and(|p| p.separate(c, d)) { continue; }
                let its = self.against.get(i).copied().flatten();
                if its.is_some_and(|rapid| beside_the_limited(c, other.at, rapid, true).is_none()) {
                    continue;
                }
                // The extra stop at either end of a circular route is for rendering
                // the same train across the seam. Keep only one copy on the map.
                if !c.closed_circuit() || (0. ..c.length).contains(&other.at) {
                    self.observed.push(Observed::new(i, true, other));
                }
                if run.is_none_or(|r| (other.at - d).abs() < (r.0 - d).abs()) {
                    run = Some((other.at, other.v, other.dwell, other.since));
                    inner = self.inner.get(i).copied().unwrap_or(false);
                    swapped = self.swapped.get(i).copied().unwrap_or(false);
                    down = self.down.get(i).map_or(&[], Vec::as_slice);
                    kind = its;
                    branch = route;
                    chosen = Some(i);
                }
            }
        } else if let Some((timetable, clock)) = self.timetable.as_ref().zip(clock) {
            // The service clock counts whole seconds. Keep the fraction so
            // that trains move smoothly.
            let day = service_clock(clock);
            let time = day.now + (clock - clock.floor());
            let table = &timetable[day.day];
            let mut nearest = None;
            for (i, train) in table.against.iter().enumerate() {
                if train.onward && !train.calls.is_empty() && time >= crate::seoul::service::actual(&train.calls, train.calls.len() - 1).1 {
                    continue;
                }
                let id = i * 2 + day.day;
                let Some((other, route)) = table.branches.sample(c, i, &train.calls, time, true) else {
                    if seen == Some(id) {
                        parked = table.branches.retain(c, i, &train.calls, time, true, d).map(|(t, path)| (id, t, path));
                    }
                    continue;
                };
                if route.as_ref().is_some_and(|p| p.separate(c, d)) { continue; }
                if !c.closed_circuit() || (0. ..c.length).contains(&other.at) {
                    self.observed.push(Observed::new(id, true, other));
                }
                if run.is_none_or(|r| (other.at - d).abs() < (r.0 - d).abs()) {
                    run = Some((other.at, other.v, other.dwell, other.since));
                    nearest = Some(i);
                    branch = route;
                    chosen = Some(id);
                }
            }
            let visible = if consecutive { self.same.as_slice() } else { &[] };
            let near = table.following(c, day.day, d, time, &mut self.observed, visible, &mut self.same_paths);
            self.follow(c, near, d, false);
            if let Some((days, i)) = self.free_down.as_ref().zip(nearest) {
                down = days.0[day.day].get().and_then(|rows| rows.get(i)).map_or(&[], Vec::as_slice);
            }
        } else {
            self.same.clear();
        }
        // Never let a turnback estimate conceal a fresh departure or
        // reserve the same platform twice.
        let mut retained = false;
        if let Some((id, t, path)) = parked
            && run.is_none_or(|r| (r.0 - t.at).abs() >= 2. * c.half_train + 20. && (r.0 - d).abs() > (t.at - d).abs())
        {
            if service.is_some() {
                inner = self.inner.get(id).copied().unwrap_or(false);
                swapped = self.swapped.get(id).copied().unwrap_or(false);
                down = self.down.get(id).map_or(&[], Vec::as_slice);
                kind = self.against.get(id).copied().flatten();
            } else {
                down = self.free_down.as_ref().and_then(|days| days.0[id % 2].get()?.get(id / 2)).map_or(&[], Vec::as_slice);
            }
            run = Some((t.at, 0., 0., t.since));
            branch = path;
            chosen = Some(id);
            retained = true;
        }
        self.light = None;
        self.distance = f64::INFINITY;
        self.other.cars.clear();
        self.other.updated = false;
        self.other.edge = None;
        // The same single-track block cannot contain the player and a phantom
        // opposing train. Only show a crossing on separated station roads.
        let Some((at, v, dwell, since)) = run.filter(|r| (r.0 - d).abs() <= 480. && !shared_route(c, r.0, c.half_train + 96.)) else {
            return;
        };
        let road = |p: f64| kind.map(|rapid| beside_the_limited(c, p, rapid, true));
        let island = |p: f64| {
            if down.is_empty() {
                return None;
            }
            let i = c.nearest(p).index;
            down.iter().find(|s| s.station == i)
        };
        let facing = if branch.is_none() { jumps::facing(c, at) } else { None };
        let ortho = |p: f64| match road(p) {
            _ if let Some(path) = &branch => path.position(p),
            _ if let Some(other) = facing => {
                let f = other.frame(c.length - p);
                [f.x, f.y, f.z]
            }
            Some(Some([x, y])) => {
                let f = c.place(p, x * c.layout_sign(p), y);
                [f.x, f.y, f.z]
            }
            _ if island(p).is_some_and(|s| s.across) => {
                let f = c.place(p, far_siding_at(c, p) * c.layout_sign(p), 0.);
                [f.x, f.y, f.z]
            }
            _ => opposite(c, guil.as_ref(), p, inner, swapped),
        };
        for car in 0..self.cars {
            let center = match facing {
                Some(other) => c.length - other.car(c.length - at, car as f64),
                None => at - c.half_train + self.car_length * (car as f64 + 0.5),
            };
            let station = c.nearest(center);
            let apart = |s: &Platform| s.layout.as_deref() == Some("stacked") || (s.d - center).abs().min((s.meets - center).abs()) > s.half + 3.;
            let separate = c.tunnel(center) && is_tube(c, center) && apart(station);
            if separate || road(center) == Some(None) || center >= d + SIGHT[1] + c.half_train || center <= d - SIGHT[0] {
                continue;
            }
            if let Some(path) = &branch {
                self.other.cars.push(path.car(at, car));
                continue;
            }
            if let Some(other) = facing {
                self.other.cars.push(jumps::pose(other, c.length - center, car));
                continue;
            }
            let (p, a, b) = (ortho(center), ortho(center - 6.), ortho(center + 6.));
            let frame = c.frame(center);
            let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
            let pitch = if guil.is_some() { js::atan2(b[1] - a[1], js::hypot(&[dx, dz])) } else { frame.pitch };
            self.other.cars.push(CarPose { car, wire: at_shoe(c, center, false), position: p, rotation: [-pitch, js::atan2(dx, dz), -frame.roll] });
        }
        if retained && self.same.iter().any(|(_, s)| continuation::overlaps(c, &self.other, s)) {
            self.other.cars.clear();
        }
        if self.other.cars.is_empty() {
            return;
        }
        if let Some(id) = chosen.filter(|_| retained) {
            let t = crate::seoul::service::Counterpart { at, v, dwell, since };
            self.observed.push(Observed::retained(id, true, t));
        } else if self.observed.iter().any(|o| o.retained) {
            self.same.retain(|(id, s)| {
                let old = |o: &Observed| o.retained && !o.reverse && o.id == *id;
                if self.observed.iter().any(old) && continuation::overlaps(c, s, &self.other) {
                    self.observed.retain(|o| !old(o));
                    return false;
                }
                true
            });
        }
        self.visible_other = chosen;
        self.distance = (at - d).abs();
        let nearest = c.nearest(at);
        let turned = crossed(c, at, swapped) && island_between(c, nearest);
        let side = match far_side(c, nearest, inner) {
            Some(side) => side * c.layout_sign(nearest.d) * if island(at).is_some_and(|s| s.second) { -1. } else { 1. },
            None => c.door_side(nearest) * if turned { -1. } else { 1. },
        };
        let side = kind.and_then(|rapid| their_side(c, at, rapid, true)).unwrap_or(side);
        let door = clamp((dwell - 1.).min(since - 1.) / 1.9, 0., 1.);
        // It faces the other way.
        self.other.edge = (door > 0.).then(|| beside(c, at, ortho(at), -side));
        self.other.updated = true;
        self.other.motion = Motion {
            speed: v * 3.6,
            left: if side < 0. { door } else { 0. },
            right: if side > 0. { door } else { 0. },
            station: nearest.index,
            standing: retained || dwell > 0.,
            limit: c.limit(at),
        };
        if self.other.cars[0].car == 0 {
            let ahead = |m: f64| match facing {
                Some(other) => c.length - other.shift(c.length - at, c.half_train + m),
                None => at - c.half_train - m,
            };
            let head = ahead(0.);
            let ([x, y, z], [u, v, w]) = (ortho(ahead(0.4)), ortho(ahead(35.)));
            self.light = Some(Beam {
                position: [x, y + 2.34, z],
                target: [u, v + 0.7, w],
                intensity: beam_at(c, head),
            });
        }
    }
}

/// How long before it leaves a train stands at the terminus. A guess.
const TURN: f64 = 300.;
/// How far ahead departures are set out.
const AHEAD: f64 = 4. * 3600.;
/// The opposing trains of a line without a timetable, by the intervals of its operator. One runs
/// the whole line, and each of the others is where it was as long after leaving the terminus.
/// `clock` is in epoch seconds.
fn set_out(c: &Course, start: f64, clock: f64) -> Vec<PathRun> {
    const STEP: f64 = 0.5;
    let day = service_clock(clock);
    // 1970-01-01 was a Thursday. The service day begins at three.
    let monday = ((clock + 6. * 3600.) / 86400.).floor().rem_euclid(7.) == 4.;
    let target = Some(segment(&c.stations, c.length, |z| z.d));
    let mut run = PathRun { at: c.length, v: 0., target, dwell: 0., id: 0 };
    let mut way = vec![run];
    while run.target.is_some() && way.len() < (3. * 3600. / STEP) as usize {
        run.step(c, STEP);
        way.push(run);
    }
    let whole = way.len() as f64 * STEP;
    let times = headways::departures(&c.line.code, day.day, monday, day.now - whole, day.now + AHEAD);
    let set = times.into_iter().enumerate().filter_map(|(id, t)| {
        let ago = day.now - t;
        if ago < 0. {
            return Some(PathRun { dwell: -ago, id, ..way[0] });
        }
        way.get((ago / STEP) as usize).map(|run| PathRun { id, ..*run })
    });
    // None appears beside the player at once.
    set.filter(|t| t.at >= start + 775. || t.at == c.length).collect()
}

/// For every opposing train of the timetable, in the same order.
fn inner_pair(c: &Course, guil: &Guil, service: &Service) -> Vec<bool> {
    let guro = guil.entry - c.dir * 1100.;
    // Guro short workings call at Guil on the express pair.
    let turns = |calls: &[Call]| if c.dir > 0. { calls.last() } else { calls.first() }.is_some_and(|c| c.station == guro);
    let opposing = service.signal_trains.iter().flatten().filter(|t| t.reverse);
    opposing.map(|t| t.express || turns(&t.calls)).collect()
}
/// The same on the lines whose expresses have the middle roads of the stations.
fn swapped(c: &Course, service: &Service) -> Vec<bool> {
    let line = &c.line;
    if !line.shared || !matches!(&*line.code, "K9" | "K9X" | "Ke") {
        return vec![];
    }
    let express = line.code == "K9X" || line.train.code == "KeX";
    service.signal_trains.iter().flatten().filter(|t| t.reverse).map(|t| t.express != express).collect()
}
fn down_islands(c: &Course) -> bool {
    c.dir < 0. && c.line.shared && c.line.code.starts_with("K1") && seoul_bay(c).is_none()
}
/// 병점과 광운대의 하행 섬. 기준 선로와 열차가 설 선로는 줄기의 같은 단면에서 비교한다.
/// 승강장을 바꾸면 문 쪽이 달라지고, 기준과 다른 선로에 설 때만 차체를 옮긴다.
fn down_stops(c: &Course, runs: &crate::seoul::service::Runs, trains: &[SignalTrain]) -> Vec<Vec<DownStop>> {
    let Some(lane) = &c.track.lane else { return vec![] };
    let islands = c
        .stations
        .iter()
        .filter_map(|st| {
            if super::turnout::lone_road(st) != Some(2) {
                return None;
            }
            let p = lane.reference(st.d);
            let (base, d, down) = beside_view(&lane.course, p).unwrap_or((&lane.course, p, 0.));
            let at = base.nearest(d);
            if super::turnout::lone_road(at) != Some(1) || at.stop.code != st.stop.code {
                return None;
            }
            let other = siding_at(base, d);
            let second = |x: f64| (x - other).abs() < 0.05;
            if other.abs() < 0.05 || (down.abs() >= 0.05 && !second(down)) {
                return None;
            }
            let shinchang = second(l1::rapid(base, d)[0]);
            let dongtan = second(l1::turnback(base, d)[0]);
            (shinchang || dongtan).then_some((st, second(down), shinchang, dongtan))
        })
        .collect::<Vec<_>>();
    if islands.is_empty() {
        return vec![];
    }
    let names: Vec<&str> = c.line.stops.iter().map(|s| s.name.as_str()).collect();
    let runs: std::collections::HashMap<_, _> = runs.iter().filter(|r| r.dir > 0.).map(|r| (r.number.as_str(), r.as_ref())).collect();
    let stands = |t: &SignalTrain| {
        let Some(&run) = runs.get(t.number.as_str()) else { return vec![] };
        // 같은 구간만 옮겨 적은 시간표에서 첫 역에 도착 시각이 있으면 시발 열차가 아니다.
        let starts = run.calls.first().is_some_and(|a| !js::truthy(a.arr));
        let (_, stances) = l1::own_roads(&run.key, &names, run.dir, Some(run));
        islands
            .iter()
            .filter_map(|&(st, basis, shinchang, dongtan)| {
                let own = stances.iter().any(|s| s.down && s.name == st.stop.name && s.berth.0 < 0.);
                // 병점 완행은 직접 운전할 때와 같이 대피하면 1번에 남고 그 밖에는 2번이다.
                let second = if st.stop.code == "P157" && run.key == "K1S" && run.type_.starts_with("일반") {
                    own
                } else {
                    (starts && own) || (run.key == "K1S" && shinchang) || (run.key == "K1D" && dongtan)
                };
                (second || basis).then_some(DownStop { station: st.index, second, across: second != basis })
            })
            .collect()
    };
    trains.iter().filter(|t| t.reverse).map(stands).collect()
}
/// Whether the opposing train is not on the counterpart of the player's road. A
/// player who waits on the loop has the other loop across, not the main.
fn crossed(c: &Course, p: f64, swapped: bool) -> bool {
    refuge(c, p).is_some() || swapped && c.nearest(p).siding.is_some() && !joined_at_suwon(c, p, c.dir < 0.)
}
/// On which side of itself an opposing train of Line 1, or one at International Business District,
/// has its platform, where that does not mirror the player's: `side` of the stops that seoul/network.rs and gyeongin_platforms.rs make.
/// `inner` is whether it runs on the express pair.
fn far_side(c: &Course, st: &Platform, inner: bool) -> Option<f64> {
    // Each has its own island on the same side of the map.
    if c.line.code == "Ka" && st.stop.code == "I138" {
        return Some(-st.side);
    }
    if !c.line.code.starts_with("K1") {
        return None;
    }
    let down = c.dir < 0.;
    match &*st.stop.name {
        // The island is on the right of the trains down, and those up have a platform on their left.
        // 의정부, 광운대, 병점의 섬은 하행의 두 선로 사이에 있다. 하행 1번 기준이며 2번은 반대쪽이다.
        "외대앞" | "의정부" | "광운대" | "병점" => Some(if down { 1. } else { -1. }),
        // 4번에서 떠나는 시발 열차는 오른쪽 문을 열지만(seoul/map/l1.rs의 `own_roads`), 맞은편 열차는 언제나 왼쪽이다.
        "양주" => Some(-1.),
        // 비키지 않는 열차는 하행이 2번, 상행이 8번에 선다(seoul/map/l1.rs의 `own_roads`).
        "수원" => Some(if down { 1. } else { -1. }),
        // Seen from a train up, those down open the same side as the player.
        "구로" if down => Some(-st.side),
        "신도림" => Some(if inner || down { 1. } else { -1. }),
        // Two islands, each between the two roads of one direction.
        _ if c.line.code == "K1" && st.parallel && matches!(st.siding.as_deref(), Some("inner" | "outer")) && st.layout.as_deref() == Some("twin") => Some(if inner { -1. } else { 1. }),
        _ => None,
    }
}
/// 서울 급행 옆에서 다른 선로의 역에 선 열차가 문을 여는 쪽. 그 열차의 앞에서 본 것이다. 급행의 역이 아니라 줄기의 역에서
/// 읽는다.
fn their_side(c: &Course, at: f64, rapid: bool, against: bool) -> Option<f64> {
    let (trunk, at) = under(c, at)?;
    let st = trunk.nearest(at);
    let across = if rapid && island_between(trunk, st) { -1. } else { 1. };
    // 줄기는 하행의 선형이다. 상행은 그 맞은편이다.
    let up = (c.dir > 0.) == against;
    let far = if up { far_side(trunk, st, rapid) } else { None };
    Some(far.map_or_else(|| trunk.door_side(st) * across, |side| side * trunk.layout_sign(st.d)))
}
/// Whether the platform of a station is between the main and the loop. Trains on
/// the two open their doors toward each other.
/// Two roads side by side with the platform beyond both open them the same way.
pub(crate) fn island_between(c: &Course, st: &Platform) -> bool {
    st.side * siding_at(c, st.d) > ISLAND
}
/// Between the middles of two roads with room for a platform: two half trains and 3 m.
const ISLAND: f64 = 6.2;
/// A point of the opposing road at rail height.
fn opposite(c: &Course, guil: Option<&Guil>, p: f64, inner: bool, swapped: bool) -> [f64; 3] {
    let at = |f: Frame| [f.x, f.y, f.z];
    let pick = |a: usize, b: usize, x: usize, y: usize| match (c.dir > 0., inner) {
        (true, true) => a,
        (true, false) => b,
        (false, true) => x,
        (false, false) => y,
    };
    if let Some(g) = guil {
        if p >= g.a && p <= g.b {
            let q = guil_axis(c, g, p, pick(2, 3, 1, 0) as f64);
            return at(c.place(p, q.x * c.layout_sign(p), q.y));
        }
        if let Some(junction) = guro_traffic(c, p, inner) {
            return [junction.x, junction.y, junction.z];
        }
        if let Some(yard) = guro_layout(c, p) {
            return at(c.place(p, yard.positions[pick(5, 1, 7, 3)] * c.layout_sign(p), 0.));
        }
        let s = c.nearest(p);
        if (s.d - g.st.d) * c.dir > 0. && s.parallel {
            let express = match s.siding.as_deref() {
                Some("inner" | "bypass") => Some(true),
                Some(_) => Some(false),
                None => None,
            };
            if express.is_some_and(|express| express != inner) {
                return at(c.place(p, far_siding_at(c, p) * c.layout_sign(p), 0.));
            }
        }
    }
    let x = if crossed(c, p, swapped) { far_siding_at(c, p) } else { gap_at(c, p) };
    at(c.place(p, x * c.layout_sign(p), 0.))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::{Database, departure};
    use crate::seoul::service::departures;

    /// 맞은편 열차가 굴을 드나들 때 전조등은 1 m에 5보다 많이 바뀌지 않고, 굴 어귀에서 떨어지면 전과 같은 값이다.
    #[test]
    fn the_beam_changes_little_by_little_at_a_portal() {
        let db = Database::read(include_bytes!("../../../../assets/data/seoul.json")).unwrap();
        let (mut low, mut high) = (0, 0);
        for key in ["K4", "K1", "K3"] {
            let (plan, tracks) = departure(&db, key, 0, 1., None, None);
            let c = Course::new(&plan.line, 1., &tracks);
            let mut last = beam_at(&c, 0.);
            for d in 1..c.length as i32 {
                let now = beam_at(&c, f64::from(d));
                assert!((now - last).abs() < 5., "{key} {d} m: {last} {now}");
                assert!((5. ..=96.).contains(&now));
                (low, high) = (low + i32::from(now == 5.), high + i32::from(now == 96.));
                last = now;
            }
        }
        assert!(low > 1000 && high > 1000, "{low} {high}");
    }

    /// 문산에서 온 서울역 급행의 신호 구간은 능곡에서 끝나도 차체는 실제 서울역 방면 선로를 따른다.
    #[test]
    fn booked_gyeongui_express_leaves_the_shared_road_at_neunggok() {
        use crate::seoul::service::{Booking, actual, book};
        use std::sync::Arc;
        let db = Database::read(include_bytes!("../../../../assets/data/seoul.json")).unwrap();
        let (main, branch) = (db.route("Kc"), db.route("KcS"));
        let index = |code: &str| main.stops.iter().position(|s| s.code == code).unwrap();
        let (baengma, end) = (index("K324"), index("K321"));
        assert_eq!(&main.forward[..end], &branch.forward[..end]);
        assert_eq!(&main.back[main.back.len() - end..], &branch.back[branch.back.len() - end..]);
        assert_ne!(main.forward[end], branch.forward[end]);
        let file = crate::seoul::city::read(&format!("data/{}", runs_file("Kc", 0.))).unwrap();
        let runs = read_runs(&file, "Kc").unwrap();
        let source = read_runs(&file, "KcS").unwrap();
        let (cut, rest): (Vec<_>, Vec<_>) = runs.iter().cloned().partition(|r| r.key == "KcS" && r.calls.last().unwrap().arr == 0.);
        assert_eq!(cut.len(), 3);
        let rest = Arc::new(rest);
        for r in &cut {
            let original = source.iter().find(|s| s.key == r.key && s.number == r.number).unwrap();
            assert_eq!(&r.calls[..=end], &original.calls[..=end]);
            let (start, scheduled) = (r.calls[0].dep, r.calls[end].dep);
            let ride = runs.iter().find(|s| {
                let last = s.calls.last().unwrap();
                s.key == "Kc" && s.dir < 0. && s.type_ == "일반" && s.calls[0].dep < start && last.station == 0. && last.arr > scheduled
            }).unwrap();
            let from = ride.calls[0].station as usize;
            let b = Booking { run: ride.clone(), at: 0, day: 0., runs: runs.clone() };
            let (plan, tracks) = departure(&db, "Kc", from, -1., Some(&b), None);
            let c = Course::new(&plan.line, -1., &tracks);
            let s = plan.service.as_deref().unwrap();
            let signals = s.signal_trains.as_ref().unwrap();
            // 빠진 편성을 뺀 원래 시간표의 순서와 신호 ID를 보존한다.
            let mut before = plan.clone();
            book(&mut before, &c.track, &Booking { runs: rest.clone(), ..b }, from);
            let before = before.service.unwrap();
            let old = before.signal_trains.as_ref().unwrap();
            assert!(signals.starts_with(old) && s.opposing.starts_with(&before.opposing));
            assert!(signals[old.len()..].iter().all(|t| t.reverse && t.express && !t.limited));
            assert!(signals.iter().filter(|t| t.reverse).map(|t| &t.calls).eq(s.opposing.iter()));
            assert_eq!(signals.iter().filter(|t| t.number == r.number).count(), 1);
            let calls = &signals.iter().find(|t| t.number == r.number).unwrap().calls;
            let id = signals.iter().filter(|t| t.reverse).position(|t| t.number == r.number).unwrap();
            assert_eq!(calls, &s.opposing[id]);
            assert_eq!(calls.len(), end + 1);
            for (call, row) in calls.iter().zip(&original.calls) {
                assert_eq!((call.arr, call.dep), (row.arr, row.dep));
                let st = c.nearest(call.station);
                assert_eq!(st.i, row.station as usize);
                let own = c.frame(st.meets);
                let [x, _, z] = opposite(&c, None, st.meets, false, false);
                assert!((x - own.x).hypot(z - own.z) > c.line.train.width, "{} {}", r.number, st.stop.name);
            }
            let at = |time| booked_counterpart("Kc", calls, time, true);
            let shown = |i: usize, time: f64| {
                let d = c.nearest(calls[i].station).meets;
                let elapsed = time - s.start;
                let mut traffic = Traffic::new(&c, d, elapsed, None);
                traffic.update(&c, Some(s), d, elapsed, None, None);
                if time >= start {
                    assert_eq!(traffic.visible_other, Some(id), "{} at {time}", r.number);
                }
                traffic.other
            };
            assert!(at(start - 0.25).is_none() && shown(0, start - 0.25).cars.is_empty());
            let first = at(start).unwrap();
            let mid = at(start + 0.125).unwrap();
            let moving = at(start + 0.25).unwrap();
            assert_eq!((first.at, first.v, first.dwell), (calls[0].station, 0., 0.));
            assert!(0. < mid.v && mid.v < moving.v && moving.at < mid.at && mid.at < first.at);
            // 출발 저크 구간에서 속도는 시간의 이차식이다. 세 시점의 속도로 실제 이동 거리를 적분한다.
            let mean = (first.v + 4. * mid.v + moving.v) / 6.;
            let jerk = (moving.v - 2. * mid.v + first.v) / (0.125 * 0.125);
            assert!((first.at - moving.at - mean * 0.25).abs() < 1e-6);
            assert!(mid.v <= 0.5 * 0.125 * 0.125 && jerk.abs() <= 1.000001, "{} {jerk}", r.number);
            let leaving = shown(0, start + 0.25);
            assert!(leaving.updated && !leaving.motion.standing && leaving.open() == 0.);
            assert!((leaving.motion.speed / 3.6 - moving.v).abs() < 1e-6);
            let (arrive, leave) = actual(calls, baengma);
            let stopped = shown(baengma, (arrive + leave) / 2.);
            assert!(stopped.updated && stopped.motion.standing && stopped.open() == 1.);
            let pass = actual(calls, end).1;
            assert!(pass >= scheduled);
            let passing = shown(end, pass - 0.25);
            assert!(passing.updated && passing.motion.speed > 0. && !passing.motion.standing && passing.open() == 0.);
            assert!(at(pass).is_none() && at(pass + 1.).is_none());
            let on_guest = shown(end, pass);
            assert!(on_guest.updated && on_guest.motion.speed > 0. && !on_guest.motion.standing && on_guest.open() == 0.);
            assert_eq!(on_guest.cars.len(), c.line.train.count as usize);
            let beyond = shown(end, pass + 0.25);
            assert!(beyond.updated && beyond.motion.speed > 0. && !beyond.motion.standing && beyond.open() == 0.);
            let speeds = [&passing, &on_guest, &beyond].map(|train| train.motion.speed / 3.6);
            let join_jerk = (speeds[2] - 2. * speeds[1] + speeds[0]) / (0.25 * 0.25);
            assert!(join_jerk.abs() <= 1.000001, "{} at {pass}: {speeds:?}", r.number);
            for (a, b) in [(&passing, &on_guest), (&on_guest, &beyond)] {
                assert_eq!(a.cars.len(), b.cars.len());
                let accel = (b.motion.speed - a.motion.speed) / (3.6 * 0.25);
                assert!((-3.5 / 3.6 - 1e-6..=3. / 3.6 + 1e-6).contains(&accel), "{} {accel}", r.number);
                let bound = a.motion.speed.max(b.motion.speed) / 3.6 * 0.25 + 0.5 * 0.25 * 0.25 + 0.10;
                for car in &a.cars {
                    let [x, y, z] = car.position;
                    let [u, v, w] = b.cars.iter().find(|p| p.car == car.car).unwrap().position;
                    let moved = (x - u).hypot(y - v).hypot(z - w);
                    assert!(moved <= bound, "{} car {}: {moved} > {bound}", r.number, car.car);
                }
            }
            let guest = &db.trunk("KcS")[0];
            let at_branch = guest.stations[end].d;
            let st = c.nearest(calls[end].station);
            // 차량을 대조하는 지점은 고정하고, 이 속도 곡선으로 그 지점을 지나는 시각을 찾는다.
            let mut traffic = Traffic::new(&c, st.meets, pass - s.start, None);
            let mut time = pass;
            let mut split = false;
            let mut max_error = 0_f64;
            // As the front switches to the inner pair, check the rear on
            // the old road too. Neither end may take the outer main.
            for distance in [0., 260., 300., 320., 350.] {
                let offset = |t| {
                    let (p, path) = traffic.branches.sample(&c, id, calls, t, true).unwrap();
                    assert!(path.is_some());
                    st.meets - p.at
                };
                let mut lo = time;
                while offset(time) < distance {
                    time += 1.;
                    assert!(time < pass + 300., "{} {distance}", r.number);
                }
                for _ in 0..36 {
                    let mid = 0.5 * (lo + time);
                    if offset(mid) < distance { lo = mid; } else { time = mid; }
                }
                assert!((offset(time) - distance).abs() < 1e-6);
                let d = st.meets - distance;
                traffic.update(&c, Some(s), d, time - s.start, None, None);
                assert_eq!(traffic.visible_other, Some(id), "{} {distance}", r.number);
                let shown = &traffic.other;
                assert_eq!(shown.cars.len(), c.line.train.count as usize, "{} {distance}", r.number);
                let mut far = false;
                let mut shared = false;
                for pos in &shown.cars {
                    let d = guest.car(at_branch + distance, pos.car as f64);
                    let p = guest.coach(d);
                    let [x, y, z] = pos.position;
                    let error = (x - p.x).hypot(y - p.y).hypot(z - p.z);
                    assert!(error < 0.05, "{} {distance} car {}: {error}", r.number, pos.car);
                    max_error = max_error.max(error);
                    let main = opposite(&c, None, st.meets - (d - at_branch), false, false);
                    let offset = (x - main[0]).hypot(z - main[2]);
                    shared |= offset < 0.10;
                    far |= offset > 0.50;
                }
                split |= shared && far;
            }
            assert!(split, "{} did not span the turnout", r.number);
            let old_v = (calls[0].station - calls[1].station) / (js::or(calls[1].arr, calls[1].dep) - start);
            eprintln!("KcS {} old_linear_mps={old_v:.4} start_mps=[0,{:.6},{:.6}] jerk={jerk:.4} scheduled={scheduled} actual={pass:.4} join_mps={speeds:.4?} join_jerk={join_jerk:.4} max_error_m={max_error:.5}",
                r.number, mid.v, moving.v);
        }
    }

    /// 1호선에서 두 방향의 승강장이 서로 비치지 않는 역에서도, 맞은편에 선 열차는 그 열차를 직접 탈 때와 같은 쪽 문을 연다.
    /// 다른 선로에서 떠나는 시발 열차에서 보아도 같다.
    #[test]
    fn the_train_across_opens_the_side_it_opens_for_its_own_passengers() {
        let db = Database::read(include_bytes!("../../../../assets/data/seoul.json")).unwrap();
        let mut wrong = vec![];
        let (mut seen, mut moved) = (0, 0);
        for dir in [1., -1.] {
            let (plan, tracks) = departure(&db, "K1S", 0, 1., None, None);
            let [own, across] = [dir, -dir].map(|dir| Course::new(&plan.line, dir, &tracks));
            let find = |c: &Course, name: &str| c.stations.iter().find(|s| s.stop.name == name).cloned();
            for key in ["K1", "K1S", "K1D"] {
                let runs = read_runs(&crate::seoul::city::read(&format!("data/{}", runs_file(key, 0.))).unwrap(), key).unwrap();
                let (plan, tracks) = departure(&db, key, 0, 1., None, None);
                let mut rides = vec![("보통".to_string(), Course::new(&plan.line, dir, &tracks))];
                for name in ["의정부", "광운대", "양주"] {
                    let Some(from) = plan.line.stops.iter().position(|s| s.name == name).filter(|_| dir > 0.) else { continue };
                    let Some(b) = departures(&runs, key, from, dir, 0.).into_iter().find(|b| b.at == 0) else { continue };
                    let (plan, tracks) = departure(&db, key, from, dir, Some(&b), None);
                    rides.push((format!("{name} 시발 {}", b.run.number), Course::new(&plan.line, dir, &tracks)));
                }
                for (ride, c) in &rides {
                    for name in ["외대앞", "의정부", "광운대", "병점", "양주"] {
                        let Some(st) = find(c, name) else { continue };
                        let there = find(&across, name).unwrap();
                        let side = far_side(c, &st, false).map_or_else(|| c.door_side(&st), |side| side * c.layout_sign(st.d));
                        seen += 1;
                        moved += usize::from(ride != "보통" && c.door_side(&st) != own.door_side(&find(&own, name).unwrap()));
                        if side != across.door_side(&there) {
                            wrong.push(format!("{key} {dir:+} {ride} {name}: 문 쪽 {side:+}, 직접 타면 {:+}", across.door_side(&there)));
                        }
                    }
                }
            }
        }
        println!("본 자리 {seen}곳, 다른 선로에서 떠나는 자리 {moved}곳");
        assert!(moved > 0, "다른 선로에서 떠나는 열차를 보지 못함");
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// 같은 역의 반대 방향 기준점은 다를 수 있다. 직접 탄 하행의 정차 중심에 가장 가까운 차량을 본다.
    fn check_island_face(traffic: &Traffic, st: &Platform, own: &Course, start: usize, number: &str) {
        let name = &st.stop.name;
        let there = own.stations.iter().find(|s| &s.stop.name == name).unwrap();
        let t = &traffic.other;
        assert!(t.updated && t.motion.station == st.index && !t.cars.is_empty(), "{name} {number}");
        let mid = own.frame(there.berth);
        let near = |p: &[f64; 3]| (p[0] - mid.x).hypot(p[2] - mid.z);
        let car = t.cars.iter().min_by(|a, b| near(&a.position).total_cmp(&near(&b.position))).unwrap();
        let [x, _, z] = car.position;
        let off = ((z - mid.z) * mid.dx - (x - mid.x) * mid.dz).abs();
        assert!(near(&car.position) < 15. && off < 0.3, "{name} {number}: 옆으로 {off:.3}m");
        if there.i == start {
            assert_eq!(t.open(), 0., "{name} {number}");
            assert!(t.edge.is_none());
        } else {
            assert_eq!(t.open(), 1., "{name} {number}");
            assert_eq!(t.motion.right - t.motion.left, own.door_side(there), "{name} {number}");
            assert!(t.faces(t.edge.unwrap()), "{name} {number}");
        }
    }

    /// 광운대 시발과 도중 정차, 병점 일반과 대피. 열번이 겹치면 관찰 계통의 공통 구간에서 원 계통을 찾는다.
    #[test]
    fn free_trains_across_stand_at_their_own_island_face() {
        use crate::seoul::service::Booking;
        let db = Database::read(include_bytes!("../../../../assets/data/seoul.json")).unwrap();
        let read = |name: &str| crate::seoul::city::read(&format!("data/{name}")).ok();
        for (key, name, numbers) in [
            ("K1", "광운대", &["K641", "K447", "K425", "K103"][..]),
            ("K1D", "광운대", &["K447", "K103"][..]), // 기준 선로가 이미 2번인 경우
            ("K1S", "병점", &["K625", "K425", "K655", "K679"][..]),
        ] {
            let index = db.route(key).stops.iter().position(|s| s.name == name).unwrap();
            let (plan, tracks) = departure(&db, key, index, -1., None, None);
            let c = Course::new(&plan.line, -1., &tracks);
            let st = c.stations.iter().find(|s| s.i == index).unwrap();
            let tables = free_timetable(&plan, &c, &Network::default(), read).unwrap();
            let mut traffic = Traffic::new(&c, st.meets, 0., Some(tables));
            for day in [0., 1.] {
                let midnight = 1_798_383_600. - day * 86400.; // 2026-12-28 월요일과 전날 일요일
                let file = read(&runs_file(key, day)).unwrap();
                let rows = read_runs(&file, key).unwrap();
                for &number in numbers {
                    let r = rows.iter().find(|r| r.dir > 0. && r.number == number).unwrap();
                    let call = r.calls.iter().find(|a| a.station == index as f64).unwrap();
                    let held = call.pass_at.is_some_and(js::truthy);
                    assert_eq!(held, day == 0. && matches!(number, "K655" | "K679"));
                    // 대피 중 급행이 함께 서기 전에 본다. 시발은 출발 정각에만 문 닫힌 위치를 대조한다.
                    let time = if call.arr == 0. { call.dep } else if held { call.arr + 10. } else { (call.arr + call.dep) / 2. };
                    let clock = midnight + time;
                    if call.arr == 0. {
                        for (offset, count) in [(-0.25, 0), (0.25, 1)] {
                            traffic.update(&c, None, st.meets, 0., Some(clock + offset), None);
                            assert_eq!(traffic.scene_runs().filter(|t| t.1 && t.0 == Some(number)).count(), count, "{day} {number}");
                        }
                    }
                    traffic.update(&c, None, st.meets, 0., Some(clock), None);
                    let closest = traffic
                        .scene_runs()
                        .filter(|t| t.1)
                        .min_by(|a, b| (a.2 - st.meets).abs().total_cmp(&(b.2 - st.meets).abs()))
                        .unwrap();
                    assert_eq!(closest.0, Some(number), "{day} {name}");
                    let runs = if r.key == key { rows.clone() } else { read_runs(&file, &r.key).unwrap() };
                    let run = runs.iter().find(|t| t.key == r.key && t.number == number).unwrap().clone();
                    let start = run.calls[0].station as usize;
                    let booked = Booking { run, day, at: 0, runs };
                    let (line, tracks) = departure(&db, &r.key, start, 1., Some(&booked), None);
                    let own = Course::new(&line.line, 1., &tracks);
                    check_island_face(&traffic, st, &own, start, number);
                    if held {
                        let trips = departures(&rows, key, index, -1., day);
                        let up = trips.iter().rev().find(|b| b.start() < time && b.run.type_.starts_with("일반")).unwrap();
                        let (plan, tracks) = departure(&db, key, index, -1., Some(up), None);
                        let c = Course::new(&plan.line, -1., &tracks);
                        let st = c.stations.iter().find(|s| s.i == index).unwrap();
                        let service = plan.service.as_deref().unwrap();
                        let elapsed = time - service.start;
                        let mut seen = Traffic::new(&c, st.meets, elapsed, None);
                        seen.update(&c, Some(service), st.meets, elapsed, None, None);
                        assert!(seen.scene_runs().any(|t| t.1 && t.0 == Some(number) && t.3 == 0.));
                        check_island_face(&seen, st, &own, start, number);
                    }
                }
            }
        }
    }

    /// 기본 하행 선로가 이미 2번인 상행에서, 실제 하행 시간표로 직접 탔을 때의 위치와 문 쪽을 대조한다.
    #[test]
    fn booked_trains_across_stand_at_their_own_island_face() {
        use crate::seoul::service::Booking;
        let db = Database::read(include_bytes!("../../../../assets/data/seoul.json")).unwrap();
        let file = crate::seoul::city::read(&format!("data/{}", runs_file("K1", 0.))).unwrap();
        // 병점에서 마주친 일반, 광운대의 경원 급행과 일반, 광운대에서 출발하는 신창·서동탄 계통.
        for (key, ride, name, cases) in [
            ("K1S", "K1908", "병점", &[("K1S", 32230.)][..]),
            ("K1D", "S452", "광운대", &[("K1", 43440.), ("K1", 44010.), ("K1S", 43740.), ("K1D", 44820.)][..]),
        ] {
            let up = read_runs(&file, key).unwrap();
            let from = db.route(key).stops.len() - 1;
            let trips = departures(&up, key, from, -1., 0.);
            let b = trips.iter().find(|b| b.run.number == ride).unwrap();
            let (plan, tracks) = departure(&db, key, from, -1., Some(b), None);
            let c = Course::new(&plan.line, -1., &tracks);
            let st = c.stations.iter().find(|s| s.stop.name == name).unwrap();
            let service = plan.service.as_deref().unwrap();
            for &(other, time) in cases {
                // 시발 열차는 출발 순간부터 보인다. 도중역에서는 문을 열고 선 시간을 고른다.
                let here = |a: &Call| a.station == st.d && (if a.arr == 0. { time == a.dep } else { a.arr < time && time < a.dep });
                let seen = service.signal_trains.iter().flatten().find(|t| t.reverse && t.calls.iter().any(here)).unwrap();
                let runs = read_runs(&file, other).unwrap();
                let run = runs.iter().find(|r| r.key == other && r.number == seen.number).unwrap().clone();
                let start = run.calls[0].station as usize;
                let booked = Booking { run, day: 0., at: 0, runs };
                let (line, tracks) = departure(&db, other, start, 1., Some(&booked), None);
                let own = Course::new(&line.line, 1., &tracks);
                let elapsed = time - service.start;
                let mut traffic = Traffic::new(&c, st.meets, elapsed, None);
                traffic.update(&c, Some(service), st.meets, elapsed, None, None);
                check_island_face(&traffic, st, &own, start, &seen.number);
            }
        }
    }
}
