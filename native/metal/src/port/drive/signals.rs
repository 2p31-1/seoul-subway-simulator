//! The trains ahead and behind on the same road, and the equipment that
//! keeps trains apart. docs/driving-signals.md has the sources.
//!
//! Trains start where the timetable has them. From there each one drives by
//! itself: it keeps to the signals, calls at its stations and leaves late when
//! it must. The order of the trains is that of the timetable, station by
//! station, so nobody waits for a train that waits for them.
use super::effort::{INVERTER, Response, stops_within};
use super::guests::{Body, Guests, too_late};
#[path = "points.rs"]
pub mod points;
#[path = "report.rs"]
mod report;
pub use report::Neighbour;
use crate::course::Course;
use crate::js;
use crate::lines::{Journey, clamp};
use crate::scene::wayside_plan::{Control, SignalRole, WaysidePlan, WaysideSite, number};
use crate::seoul::intercity_schedule::IntercityMotion;
use crate::seoul::map::l1::shared_at_suwon;
use crate::seoul::service::motion::Limits;
use crate::seoul::service::{Call, Service, counterpart, rapid};
use std::sync::Arc;

const TICK: f64 = 0.25;
/// Seconds before a train starts at which its doors begin to close, and some to
/// spare. A train that is held keeps them open that long before it goes. Estimate.
const CLOSES: f64 = 6.;
/// Seconds for which a train stands at the last station of its run. Its doors
/// stay open until it goes.
const ENDS: f64 = 35.;
/// The row of the player's own train.
pub const ME: usize = 0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Time {
    arr: f64,
    dep: f64,
    stop: bool,
}
/// The run of one train over the stations of this course.
#[derive(Clone, Debug)]
struct Row {
    /// Place in `Service::signal_trains`.
    id: usize,
    express: bool,
    /// 서울 급행.
    limited: bool,
    times: Vec<Option<Time>>,
    first: usize,
    last: usize,
    calls: Vec<Call>,
}
impl Row {
    /// The first station from `from` on where it calls.
    fn next_stop(&self, from: usize) -> usize {
        (from..=self.last).find(|&i| self.times[i].is_some_and(|x| x.stop)).unwrap_or(self.last)
    }
}
#[derive(Clone, Copy, Debug)]
struct Head {
    d: f64,
    /// Where its post stands. A train at the platform is always before it.
    post: f64,
    control: Control,
    /// The way in to the platform where the trip ends. The road behind it is shut.
    end: bool,
    /// The starting signal of a station, with lamps beside the track.
    starting: bool,
}
/// Who runs beside the locals on a pair of tracks of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pair {
    Nobody,
    /// 경인선: every rapid.
    Rapid,
    /// 경부선: only those from the surface station of Seoul, as far as Suwon.
    /// The other rapids keep to the road of the locals and pass them at stations.
    Limited,
}
/// What does not change during a trip.
#[derive(Debug)]
struct Plan {
    /// Where the stations are.
    d: Vec<f64>,
    half: f64,
    rows: Vec<Row>,
    /// The order of the trains on the way from each station to the next.
    lists: Vec<Vec<usize>>,
    /// A train may pass another one here.
    passing: Vec<bool>,
    /// Which trains have a pair of tracks of their own from here on.
    quad: Vec<Pair>,
    heads: Vec<Head>,
    /// The platforms are on the mains and those who wait go into a loop.
    refuge: Vec<bool>,
    /// 서울 급행이 완행의 승강장 선로에 서는 수원과, 거기서 두 열차가 한 선로를 쓰는 구간(정차 위치에서 가는 쪽으로).
    joined: Option<(usize, [f64; 2])>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Its run has not begun on this line.
    Waiting,
    Running,
    Standing,
    Done,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Other {
    pub state: State,
    pub at: f64,
    pub v: f64,
    /// Place at the tick before.
    was: f64,
    acceleration: f64,
    frame: Option<MotionFrame>,
    /// The station where it stands or calls next.
    pub station: usize,
    /// Time since it stopped and time when it leaves.
    pub since: f64,
    pub leave: f64,
    /// Seconds it still stays longer at its next stop.
    extra: f64,
}

/// The completed tick displayed by the scene. Keep its initial conditions:
/// a camera frame between ticks needs the derivative of the same displacement.
#[derive(Clone, Copy, Debug, PartialEq)]
struct MotionFrame {
    v: f64,
    a: f64,
    wanted: f64,
    room: f64,
    limits: Limits,
}

impl MotionFrame {
    fn sample(self, dt: f64) -> (f64, IntercityMotion) {
        IntercityMotion { v: self.v, a: self.a }.advance(self.wanted, self.room, None, self.limits, dt)
    }
}

impl Other {
    fn advance(&mut self, wanted: f64, room: f64, limits: Limits) {
        let tick = MotionFrame { v: self.v, a: self.acceleration, wanted, room: room.max(0.), limits };
        let (dx, end) = tick.sample(TICK);
        self.frame = Some(tick);
        self.at += dx;
        self.v = end.v;
        self.acceleration = end.a;
    }

    fn displayed(&self, elapsed: f64) -> (f64, f64) {
        let Some(frame) = self.frame else { return (self.at, self.v) };
        if elapsed >= TICK {
            return (self.at, self.v);
        }
        if elapsed <= 0. {
            return (self.was, frame.v);
        }
        let (dx, state) = frame.sample(elapsed);
        (self.was + dx, state.v)
    }
}

/// How the equipment in the cab holds the train.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Hold {
    #[default]
    None,
    Service,
    Emergency,
}
/// Why the way ahead ends where it does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Cause {
    #[default]
    Clear,
    /// Behind a train on the same road.
    Train,
    /// Behind an intercity train.
    Guest,
    /// At a station where a train of the timetable goes first: one that
    /// begins there, one on the side road, one that is to pass.
    Begins,
    Leaves,
    Passes,
    GuestPasses,
    Fault,
    /// The points beyond the station are still being moved.
    Points,
}
/// The signals of this train.
#[derive(Clone, Debug)]
pub struct Cab {
    pub control: Control,
    /// Allowed speed in km/h, infinite when free.
    pub limit: f64,
    /// Seconds since the warning began.
    pub alarm: Option<f64>,
    pub hold: Hold,
    /// 15 km/h past a stop signal.
    pub special: bool,
    /// Stop signals passed and emergency stops of the equipment.
    pub passed: u32,
    pub stops: u32,
    /// Metres from the front to where it must stop, and to the train ahead.
    pub free: f64,
    pub gap: f64,
    /// What ends `free`.
    pub cause: Cause,
    /// The train of the timetable that ends it, by row.
    who: Option<usize>,
    /// Control let it past a stop signal, up to the next one and no further.
    granted: bool,
    head: Option<usize>,
    /// Up to where the special running goes.
    special_to: f64,
}

#[derive(Clone, Debug)]
pub struct Signals {
    plan: Arc<Plan>,
    others: Vec<Other>,
    /// Service time up to which the trains have moved.
    clock: f64,
    pub cab: Cab,
    /// A signal out of order, which stays at stop, and whether control lets
    /// the train past it.
    fault: Option<(usize, bool)>,
    /// Intercity trains on the same road.
    guests: Option<Guests>,
    points: points::Points,
}

/// km/h. 코레일 운전취급규정 제44~47조, KIEE 67-1 (2018) table 1.
const YY: f64 = 25.;
const Y: f64 = 45.;
const YG: f64 = 65.;
/// Speeds of a coded track circuit. Estimates in round steps.
const CODES: [f64; 8] = [25., 35., 45., 55., 65., 75., 90., 110.];
const SPECIAL: f64 = 15.;
/// Seconds in which the driver must brake (KIEE 67-1).
const ANSWER: f64 = 3.;

fn quad(c: &Course, i: usize) -> Pair {
    let code = |i: usize| {
        let s = &*c.stations[i].stop.code;
        match s.strip_prefix('P') {
            Some(p) if (142. ..=155.).contains(&number(p)) => Pair::Limited,
            None if (133. ..=160.).contains(&number(s)) => Pair::Rapid,
            _ => Pair::Nobody,
        }
    };
    match (code(i), code(i + 1)) {
        _ if !c.line.code.starts_with("K1") => Pair::Nobody,
        (Pair::Nobody, _) | (_, Pair::Nobody) => Pair::Nobody,
        (Pair::Rapid, Pair::Rapid) => Pair::Rapid,
        // South of Guro.
        _ => Pair::Limited,
    }
}

/// The calls of a run by station. Stations it passes without a time get one.
fn row(d: &[f64], id: usize, [express, limited]: [bool; 2], calls: &[Call]) -> Option<Row> {
    let mut times = vec![None; d.len()];
    let mut placed: Vec<(usize, Time)> = vec![];
    for (j, c) in calls.iter().enumerate() {
        let Some(i) = d.iter().position(|d| (d - c.station).abs() < 1.) else { continue };
        let time = Time { arr: js::or(c.arr, c.dep), dep: js::or(c.dep, c.arr), stop: j == 0 || js::truthy(c.arr) };
        if placed.last().is_none_or(|p| i > p.0 && time.arr >= p.1.dep) {
            placed.push((i, time));
        }
    }
    let (first, last) = (placed.first()?.0, placed.last()?.0);
    if first == last {
        return None;
    }
    for w in placed.windows(2) {
        let ((a, from), (b, to)) = (w[0], w[1]);
        for i in a + 1..b {
            let t = from.dep + (to.arr - from.dep) * (d[i] - d[a]) / (d[b] - d[a]);
            times[i] = Some(Time { arr: t, dep: t, stop: false });
        }
    }
    for (i, t) in placed {
        times[i] = Some(t);
    }
    Some(Row { id, express, limited, times, first, last, calls: calls.to_vec() })
}

/// Whether the timetable has one train pass another that stands here for long.
fn overtakes(rows: &[Row], s: usize) -> bool {
    let times = |r: &Row| r.times[s].filter(|_| r.first < s && r.last > s);
    let long = rows.iter().filter_map(times).filter(|t| t.stop && t.dep - t.arr >= 120.);
    long.into_iter().any(|t| rows.iter().filter_map(times).any(|o| o.arr > t.arr && o.dep < t.dep))
}

impl Plan {
    fn new(c: &Course, journey: &Journey, service: &Service, last: usize) -> Option<Self> {
        let d: Vec<f64> = c.stations.iter().map(|s| s.d).collect();
        let n = d.len();
        let mine: Vec<Call> = {
            let mut out: Vec<Call> = vec![];
            for (i, s) in c.stations.iter().enumerate().take(last + 1) {
                let call = service.times.get(&s.i);
                let pass = service.pass_times.as_ref().and_then(|p| p.get(&s.i));
                match (call, pass) {
                    (Some(t), _) => out.push(Call::new(d[i], t.arr, t.dep)),
                    (None, Some(t)) => out.push(Call::new(d[i], 0., *t)),
                    _ => {}
                }
            }
            if journey.service.is_none() {
                // Nobody to keep an order with.
                out = d.iter().enumerate().take(last + 1).map(|(i, d)| Call::new(*d, i as f64 * 100., i as f64 * 100.)).collect();
            }
            out
        };
        let express = journey.train.as_ref().is_some_and(|t| rapid(&journey.line.code, &t.type_));
        let limited = journey.train.as_ref().is_some_and(|t| t.type_ == "서울 급행");
        let mut rows = vec![row(&d, usize::MAX, [express, limited], &mine)?];
        for (id, t) in service.signal_trains.iter().flatten().enumerate().filter(|t| !t.1.reverse) {
            // A run around the circular line comes back to its beginning.
            let mut part = vec![t.calls[0].clone()];
            for call in &t.calls[1..] {
                let before = part.last().unwrap();
                if call.station <= before.station {
                    let again = ((before.station - d[n - 1]).abs() < 1.).then(|| Call::new(d[0], 0., before.dep));
                    rows.extend(row(&d, id, [t.express, t.limited], &part));
                    part = again.into_iter().collect();
                }
                part.push(call.clone());
            }
            rows.extend(row(&d, id, [t.express, t.limited], &part));
        }
        let quad: Vec<Pair> = (0..n - 1).map(|i| quad(c, i)).collect();
        let passing: Vec<bool> = (0..n)
            .map(|i| {
                c.stations[i].siding.is_some()
                    || i > 0 && quad[i - 1] == Pair::Rapid
                    || quad.get(i) == Some(&Pair::Rapid)
                    // Where the main line parts and joins.
                    || i > 0 && quad.get(i).is_some_and(|q| *q != quad[i - 1])
                    || overtakes(&rows, i)
                    || service.times.get(&c.stations[i].i).is_some_and(|t| t.other.is_some())
                    || rows.iter().any(|r| r.first == i && i > 0)
            })
            .collect();
        let mut lists: Vec<Vec<usize>> = vec![];
        for s in 0..n - 1 {
            let dep = |r: usize| rows[r].times[s].map_or(f64::INFINITY, |t| t.dep);
            let mut list: Vec<usize> = lists.last().into_iter().flatten().copied().filter(|&r| rows[r].last > s).collect();
            if passing[s] {
                list.extend((0..rows.len()).filter(|&r| rows[r].first == s));
                list.sort_by(|&a, &b| dep(a).total_cmp(&dep(b)).then(a.cmp(&b)));
            } else {
                for r in (0..rows.len()).filter(|&r| rows[r].first == s) {
                    let at = list.iter().position(|&o| dep(o) > dep(r)).unwrap_or(list.len());
                    list.insert(at, r);
                }
            }
            lists.push(list);
        }
        let mut heads: Vec<Head> = WaysidePlan::of(c)
            .sites
            .iter()
            .filter_map(|s| match s {
                WaysideSite::Signal(h) if !h.reverse => {
                    let end = h.role == SignalRole::Home && h.station == last && !journey.goes_round();
                    let lamps = matches!(h.control, Control::Ats | Control::MetroAts | Control::Mixed | Control::Atp);
                    Some(Head { d: h.d, post: h.d, control: h.control, end, starting: lamps && h.role == SignalRole::Departure })
                }
                _ => None,
            })
            .collect();
        // 시간표의 호출은 역의 기준에 적혀 있고, 열차는 제 정차 위치에 선다.
        let berths: Vec<f64> = c.stations.iter().map(|s| s.berth).collect();
        for h in &mut heads {
            let stop = berths[berths.partition_point(|s| *s <= h.d).saturating_sub(1)] + c.half_train + 30.;
            if h.d > stop - c.half_train - 30. && h.d < stop {
                h.d = stop;
            }
        }
        heads.sort_by(|a, b| a.d.total_cmp(&b.d));
        let refuge = c.stations.iter().map(|s| s.siding.as_deref() == Some("inner")).collect();
        let at_suwon = |s: &crate::course::Platform| matches!(c.line.code.as_str(), "K1S" | "K1D") && c.line.shared && s.stop.code == "P155";
        let joined = c.stations.iter().position(at_suwon).map(|i| (i, shared_at_suwon(c.dir > 0.)));
        let mut plan = Self { d: berths, half: c.half_train, rows, lists, passing, quad, heads, refuge, joined };
        // A train that is passed calls there, whatever its timetable says.
        for r in 1..plan.rows.len() {
            for s in plan.rows[r].first + 1..plan.rows[r].last {
                if plan.passed(r, s) {
                    plan.rows[r].times[s].as_mut().unwrap().stop = true;
                }
            }
        }
        Some(plan)
    }
    fn conflict(&self, a: usize, b: usize, section: usize) -> bool {
        let (a, b) = (&self.rows[a], &self.rows[b]);
        match self.quad[section] {
            Pair::Nobody => true,
            // 서울 급행 comes from the main line, beside both.
            Pair::Rapid => a.express == b.express && a.limited == b.limited,
            Pair::Limited => a.limited == b.limited,
        }
    }
    /// The same where a train is. Where the pairs of tracks join, trains
    /// still stand at platforms of their own.
    fn meets(&self, a: usize, b: usize, at: f64) -> bool {
        let s = self.section(at).min(self.quad.len() - 1);
        self.conflict(a, b, s) && (s == 0 || at - self.d[s] > 2. * self.half || self.conflict(a, b, s - 1))
    }
    /// 서울 급행과 비키지 않는 완행인가. 비키는 완행은 다른 선로에 선다.
    fn mixed(&self, a: usize, b: usize, s: usize) -> bool {
        self.rows[a].limited != self.rows[b].limited && !self.waits(a, s) && !self.waits(b, s)
    }
    /// 두 열차가 지금 한 선로에 있는가.
    fn shares(&self, a: usize, b: usize, x: f64, y: f64) -> bool {
        let (rear, front) = (js::min(x, y), js::max(x, y));
        self.meets(a, b, rear)
            || self.joined.is_some_and(|(s, [from, to])| rear > self.d[s] + from && front - self.half < self.d[s] + to && self.mixed(a, b, s))
    }
    /// 아직 옆 선로에 있어도 앞에서 한 선로에 모이는가. 나란히 있을 때는 `turn`이 차례를 정한다.
    fn nears(&self, a: usize, b: usize, x: f64, y: f64) -> bool {
        let (rear, front) = (js::min(x, y), js::max(x, y));
        self.shares(a, b, x, y)
            || self.joined.is_some_and(|(s, [from, to])| {
                let (rear, front) = (rear - self.d[s], front - self.d[s]);
                rear > from - 1500. && front > from && front - self.half < to && front - rear > 2. * self.half && self.mixed(a, b, s)
            })
    }
    /// 선로가 모이는 자리의 앞. 신호기가 있으면 그 앞이다. 이미 지났으면 None.
    fn turn(&self, front: f64) -> Option<f64> {
        let (s, [from, _]) = self.joined?;
        let fork = self.d[s] + from - 20.;
        let post = self.head(fork).map(|i| self.heads[i].d - 8.).filter(|p| *p > front && *p > fork - 1500.);
        (front < fork && front > fork - 1500.).then(|| post.unwrap_or(fork))
    }
    /// Trains before `r` on the way from station `s`, the nearest first.
    fn before(&self, r: usize, s: usize) -> impl Iterator<Item = usize> + '_ {
        let list = self.lists.get(s).map_or(&[][..], |l| l);
        let at = list.iter().position(|&o| o == r).unwrap_or(0);
        list[..at].iter().rev().copied().filter(move |&o| self.conflict(r, o, s))
    }
    /// Whether a train that came after `r` leaves station `s` before it.
    fn passed(&self, r: usize, s: usize) -> bool {
        if !self.passing[s] || s == 0 {
            return false;
        }
        let was = &self.lists[s - 1];
        let mine = was.iter().position(|&o| o == r);
        // Those that left before the player came here pass nobody. A train
        // that begins here has no time of arrival.
        let after = |o: usize| self.rows[o].times[s].zip(self.rows[r].times[s]).is_some_and(|(o, me)| o.arr > me.arr.min(me.dep - 30.));
        self.before(r, s).any(|o| match was.iter().position(|&x| x == o) {
            Some(at) => mine.map_or_else(|| r != ME || after(o), |m| at > m),
            // The player begins the trip here on a train that came after `r`.
            None => {
                let (me, other) = (self.rows[ME].times[s], self.rows[r].times[s]);
                o == ME && mine.is_some() && self.rows[ME].first == s && me.zip(other).is_some_and(|(me, r)| r.arr < me.dep)
            }
        })
    }
    /// Whether the timetable has a train stand here for long, as it does only
    /// where others are to pass.
    fn waits(&self, r: usize, s: usize) -> bool {
        let row = &self.rows[r];
        s < row.last && row.times[s].is_some_and(|t| t.stop && t.dep - t.arr >= 120.)
    }
    /// The last station behind a train.
    fn section(&self, at: f64) -> usize {
        self.d.partition_point(|d| *d <= at + 2.).saturating_sub(1)
    }
    /// The last signal at or before a place.
    fn head(&self, front: f64) -> Option<usize> {
        self.heads.partition_point(|h| h.d <= front).checked_sub(1)
    }
    /// Where a train must stop behind a tail at `rear`.
    fn block(&self, rear: f64) -> f64 {
        let Some(i) = self.head(rear) else { return rear - 100. };
        match self.heads[i].control {
            Control::Cbtc => rear - 60.,
            // Two signals at stop behind a train.
            Control::MetroAts | Control::Mixed => self.heads[i.saturating_sub(1)].d - 8.,
            // The way a train may slide past the signal is an estimate. A train
            // that stands at a platform is some 60 m past the home signal.
            Control::Ats | Control::Atp => self.head(rear - 50.).map_or(rear - 50., |i| self.heads[i].d - 8.),
            _ => self.head(rear - 100.).map_or(rear - 100., |i| self.heads[i].d - 8.),
        }
    }
}

/// The same for the same train on every day, 0 to 1.
fn chance(id: usize, station: usize, start: f64) -> f64 {
    let mut x = (id as u64) << 32 ^ (station as u64) << 8 ^ start as u64 ^ 0x9e37_79b9_7f4a_7c15;
    for _ in 0..3 {
        x = (x ^ x >> 31).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    }
    (x >> 40) as f64 / f64::from(1 << 24)
}

impl Signals {
    /// None without a timetable or without other trains.
    /// `wall` is the clock at the start in seconds, for a trip without one. `v` is the speed of the player's train.
    pub fn new(c: &Course, journey: &Journey, last: usize, [at, v]: [f64; 2], time: f64, wall: f64) -> Option<Self> {
        let guests = Guests::new(c, journey.service.as_deref(), wall);
        if journey.service.is_none() && guests.is_none() {
            return None;
        }
        let empty = Service::default();
        let plan = Plan::new(c, journey, journey.service.as_deref().unwrap_or(&empty), last)?;
        if plan.rows.len() == 1 && guests.is_none() {
            return None;
        }
        let station = plan.section(at);
        let me = Other { state: State::Running, at, v: 0., was: at, acceleration: 0., frame: None, station, since: time, leave: time, extra: 0. };
        let mut others = vec![me];
        for (r, row) in plan.rows.iter().enumerate().skip(1) {
            let mut o = Other { state: State::Waiting, at: plan.d[row.first], station: row.first, ..me };
            if let Some(t) = counterpart(&row.calls, time, false) {
                let station = if t.dwell > 0. { plan.section(t.at) } else { row.next_stop(plan.section(t.at) + 1) };
                o = Other {
                    state: if t.dwell > 0. { State::Standing } else { State::Running },
                    at: t.at,
                    v: t.v,
                    was: t.at,
                    acceleration: 0.,
                    frame: None,
                    station,
                    since: time - 20.,
                    leave: if t.dwell > 0. && station == row.last { time - 20. + ENDS } else { time + t.dwell },
                    extra: 0.,
                };
            } else if row.times[row.last].is_some_and(|t| time > t.arr) {
                o.state = State::Done;
            }
            debug_assert!(r < plan.rows.len());
            others.push(o);
        }
        let control = plan.heads.first().map_or(Control::Ato, |h| h.control);
        let cab = Cab {
            control,
            limit: f64::INFINITY,
            alarm: None,
            hold: Hold::None,
            special: false,
            passed: 0,
            stops: 0,
            free: f64::INFINITY,
            gap: f64::INFINITY,
            cause: Cause::Clear,
            who: None,
            granted: false,
            head: None,
            special_to: 0.,
        };
        let mut out = Self { plan: Arc::new(plan), others, clock: (time / TICK).floor() * TICK, cab, fault: None, guests, points: Default::default() };
        out.part();
        // 경부 본선에서는 첫 화면부터 열차가 보인다. 다른 노선에서는 첫 걸음에 들어온다.
        if out.guests.as_ref().is_some_and(Guests::mains) {
            // 달리는 중에 켜면 이미 설 수 없는 급행일 수 있다. 서 있는 것으로 보면 간선열차가 그 앞의 진로를 잡는다.
            out.others[ME].v = v;
            out.lead_guests(c, true);
        }
        out.cab.head = out.plan.head(at + out.plan.half);
        Some(out)
    }
    /// The timetable knows nothing of a late player. Move back the trains
    /// that would stand where they must not be.
    fn part(&mut self) {
        for _ in 0..self.others.len() {
            let mut moved = false;
            for r in 1..self.others.len() {
                let t = self.others[r];
                if !matches!(t.state, State::Running | State::Standing) || self.aside(r) {
                    continue;
                }
                let front = t.at + self.plan.half;
                let end = self.free_to(r) - 1.;
                let short = front - end;
                // A hold at the station where it stands is no overlap.
                if short > 0. {
                    let at = t.at - short.max(5.);
                    if at < self.plan.d[self.plan.rows[r].first] {
                        self.others[r].state = State::Waiting;
                        self.others[r].station = self.plan.rows[r].first;
                    } else {
                        let station = self.plan.rows[r].next_stop(self.plan.section(at) + 1);
                        self.others[r] = Other { state: State::Running, at, was: at, v: 0., station, ..t };
                    }
                    moved = true;
                }
            }
            if !moved {
                break;
            }
        }
    }
    /// On the side road of a station, out of the way of those that pass.
    fn aside(&self, r: usize) -> bool {
        let (t, plan) = (&self.others[r], &*self.plan);
        let first = plan.rows[r].first;
        // A train that begins here comes out of a siding.
        if r != ME && first > 0 && t.at <= plan.d[first] + 2. * plan.half {
            return true;
        }
        self.near(t.at).is_some_and(|s| t.v < 0.3 && (t.state == State::Standing || r == ME) && plan.passed(r, s))
    }
    /// 열차 `r`과 선로를 함께 쓰는 간선열차. 경부 본선의 것은 서울 급행만 만난다.
    fn guests_of(&self, r: usize) -> Option<&Guests> {
        self.guests.as_ref().filter(|g| !g.mains() || self.plan.rows[r].limited)
    }
    /// In the loop, out of the way of the intercity trains only.
    fn refuged(&self, r: usize) -> bool {
        self.refuge_of(r).is_some()
    }
    fn refuge_of(&self, r: usize) -> Option<f64> {
        let t = &self.others[r];
        self.guests.as_ref().filter(|g| !g.mains())?;
        let s = self.near(t.at).filter(|s| self.plan.refuge[*s] && self.plan.waits(r, *s))?;
        (t.v < 0.3 && (t.state == State::Standing || r == ME)).then_some(self.plan.d[s])
    }
    /// Whether a train that ran past its hold stands where the siding joins.
    fn shut(&self, r: usize) -> bool {
        let (plan, t) = (&*self.plan, &self.others[r]);
        let first = plan.rows[r].first;
        if first == 0 || t.station != first {
            return false;
        }
        let d = plan.d[first];
        self.guests_of(r).is_some_and(|g| g.between(d - 700., d + 4. * plan.half + 30.))
            || self.others.iter().enumerate().any(|(o, x)| {
                let past = x.at - plan.d[first];
                o != r && matches!(x.state, State::Running | State::Standing) && past > 2. && past < 4. * plan.half + 30. && plan.shares(r, o, x.at, x.at)
            })
    }
    fn near(&self, at: f64) -> Option<usize> {
        let s = self.plan.section(at + 38.);
        ((self.plan.d[s] - at).abs() < 40.).then_some(s)
    }
    /// Up to where the front of a train may go.
    fn free_to(&self, r: usize) -> f64 {
        self.way(r).0
    }
    fn way(&self, r: usize) -> (f64, Cause, Option<usize>) {
        let (plan, t) = (&*self.plan, &self.others[r]);
        let k = plan.section(t.at);
        type End = (f64, Cause, Option<usize>);
        let mut end = (f64::INFINITY, Cause::Clear, None);
        let nearer = |end: End, at: f64, why: Cause, who: Option<usize>| if at < end.0 { (at, why, who) } else { end };
        for s in k..plan.lists.len().min(plan.rows[r].last) {
            // 25 m past the stop stands the starting signal.
            let here = plan.d[s] + plan.half + 25.;
            if s > k && here > (t.at + plan.half + 1500.).min(end.0) {
                break;
            }
            for o in plan.before(r, s) {
                let other = &self.others[o];
                let hold = match other.state {
                    State::Done => continue,
                    State::Waiting => (s == plan.rows[o].first).then_some(Cause::Begins),
                    _ if self.aside(o) => {
                        (other.at <= plan.d[s] + 2. * plan.half + 2. && other.at >= plan.d[s] - 40.).then_some(Cause::Leaves)
                    }
                    _ if other.at > t.at => {
                        end = nearer(end, plan.block(other.at - plan.half), Cause::Train, Some(o));
                        break;
                    }
                    // Behind, but to pass this train here.
                    _ => plan.passed(r, s).then_some(Cause::Passes),
                };
                if let Some(why) = hold.filter(|_| t.at <= plan.d[s] + 2.) {
                    end = nearer(end, here, why, Some(o));
                }
            }
        }
        // 수원에서 한 선로에 모이는 두 열차가 나란히 오면 시각표에서 뒤인 쪽이 그 앞에서 기다린다.
        if let Some((s, stop)) = plan.joined.map(|j| j.0).zip(plan.turn(t.at + plan.half)) {
            let beside = |o: &usize| {
                let other = &self.others[*o];
                let off = other.at - t.at;
                matches!(other.state, State::Running | State::Standing) && off > -600. && off <= 2. * plan.half && plan.mixed(r, *o, s)
            };
            if let Some(o) = plan.before(r, s).find(beside) {
                end = nearer(end, stop, Cause::Train, Some(o));
            }
        }
        if let Some((i, false)) = self.fault.filter(|_| r == ME) {
            end = nearer(end, plan.heads[i].d - 8., Cause::Fault, None);
        }
        let here = self.near(t.at).filter(|s| t.at <= plan.d[*s] + 2.);
        if let Some(s) = here.filter(|s| self.guests_of(r).is_some_and(|g| g.passes(plan.d[*s], plan.waits(r, *s)))) {
            end = nearer(end, plan.d[s] + plan.half + 25., Cause::GuestPasses, None);
        }
        // 간선열차가 먼저 진로를 잡은 합류점.
        if let Some(join) = self.guests_of(r).and_then(|g| g.claimed(t.at + plan.half)) {
            end = nearer(end, plan.block(join), Cause::Guest, None);
        }
        // One that went ahead against the signals.
        let gap = self.gap(r);
        if gap < f64::INFINITY {
            let guest = self.guest_rear(r).is_some_and(|d| d - t.at - plan.half <= gap);
            end = nearer(end, plan.block(t.at + plan.half + gap), if guest { Cause::Guest } else { Cause::Train }, None);
        }
        end
    }
    /// Metres of empty track before the front of a train.
    fn gap(&self, r: usize) -> f64 {
        let (plan, t) = (&*self.plan, &self.others[r]);
        let front = t.at + plan.half;
        let mut gap = f64::INFINITY;
        for (o, other) in self.others.iter().enumerate() {
            let on = matches!(other.state, State::Running | State::Standing);
            if o != r && on && other.at > t.at && !self.aside(o) && !self.aside(r) && plan.nears(r, o, t.at, other.at) {
                gap = gap.min(other.at - plan.half - front);
            }
        }
        self.guest_rear(r).map_or(gap, |rear| gap.min(rear - front))
    }
    /// The rear of the intercity train ahead. For a train on a side road only
    /// one that is past it altogether is ahead.
    fn guest_rear(&self, r: usize) -> Option<f64> {
        let body = Body { at: self.others[r].at, half: self.plan.half };
        let rear = self.guests_of(r)?.rear(body)?;
        (rear > body.at + body.half || !self.aside(r) && !self.refuged(r)).then_some(rear)
    }
    /// Speed of the train ahead when the front of this one touches it.
    pub fn touched(&self) -> Option<f64> {
        let me = Body { at: self.others[ME].at, half: self.plan.half };
        // Much less than zero is a train that was put there.
        if !(-6. ..=0.).contains(&self.cab.gap) {
            return None;
        }
        let guest = self.guests.as_ref().filter(|g| g.rear(me).is_some_and(|d| d - me.at - me.half <= 0.)).map(|g| g.speed(me));
        guest.or_else(|| {
            // Not one beside it on another road.
            let near = |r: &usize| {
                let t = &self.others[*r];
                let on = matches!(t.state, State::Running | State::Standing) && !self.aside(*r) && self.plan.shares(ME, *r, me.at, t.at);
                on && t.at > me.at && t.at - me.at <= 2. * me.half
            };
            let nearest = (1..self.others.len()).filter(near).min_by(|a, b| self.others[*a].at.total_cmp(&self.others[*b].at));
            nearest.map(|r| self.others[r].v)
        })
    }
    /// Let an intercity train stand with its rear at a place on the shared
    /// road for some seconds.
    pub fn park_guest(&mut self, rear: f64, seconds: f64) -> bool {
        let until = self.clock + seconds;
        self.guests.as_mut().is_some_and(|g| g.park(rear, until))
    }
    /// Whether an intercity train, by its place in `intercity_paths`, keeps to these signals at `at`.
    pub fn shares(&self, path: usize, at: f64) -> bool {
        self.guests.as_ref().is_some_and(|g| g.governs(path, at))
    }
    /// Where an intercity train is, by its place in `intercity_paths`, and
    /// from where to where it takes the side road past the player's train.
    pub fn guest(&self, path: usize, time: f64) -> Option<(f64, Option<[f64; 2]>)> {
        let f = clamp((time - self.clock) / TICK, 0., 1.);
        self.guests.as_ref()?.trains(f).find(|g| g.0 == path).map(|g| (g.1, g.2))
    }
    /// The intercity trains on the player's road, for the signals of both roads. 경부 본선의 것은 옆 완행의 신호기와 상관없으므로
    /// 빠지고, 급행의 신호기에는 `shown_at`이 넣는다.
    pub fn guests(&self, time: f64) -> impl Iterator<Item = Shown> + '_ {
        let f = clamp((time - self.clock) / TICK, 0., 1.);
        self.guests.iter().filter(|g| !g.mains()).flat_map(move |g| g.shown(f))
    }

    /// 간선열차를 한 걸음 움직인다. `begins`이면 움직이지 않고 시각표의 자리에 놓기만 한다.
    fn lead_guests(&mut self, c: &Course, begins: bool) {
        if self.guests.is_none() {
            return;
        }
        let on = |r: &usize| self.guests_of(*r).is_some() && matches!(self.others[*r].state, State::Running | State::Standing) && (*r == ME || !self.aside(*r)) && !self.refuged(*r);
        let runs: Vec<Other> = (0..self.others.len()).filter(on).map(|r| self.others[r]).collect();
        let waits = self.refuge_of(ME);
        let (half, plan, now) = (self.plan.half, self.plan.clone(), self.clock);
        let bodies: Vec<Body> = runs.iter().map(|t| Body { at: t.at, half }).collect();
        let block = |rear: f64| plan.block(rear);
        let holds = |i: usize, join: f64| runs[i].at - half < join && too_late(runs[i].at + half, runs[i].v, plan.block(join));
        if let Some(guests) = &mut self.guests {
            if begins {
                guests.begin(c, now, &bodies, block, holds);
            } else {
                guests.step(c, now, TICK, &bodies, waits, block, holds);
            }
        }
    }
    /// `at` and `v` are those of the player.
    pub(crate) fn step(&mut self, c: &Course, time: f64, at: f64, v: f64) {
        (self.others[ME].at, self.others[ME].v) = (at, v);
        while self.clock + TICK <= time {
            self.clock += TICK;
            for r in 1..self.others.len() {
                self.drive(c, r);
            }
            self.lead_guests(c, false);
            self.turn_points(c);
        }
        let front = at + self.plan.half;
        let (mut end, mut cause, mut who) = self.way(ME);
        // The signal before points that are being moved waits for them.
        if let Some(toe) = self.turning(c, front, end) {
            let post = self.plan.head(toe).map(|i| self.plan.heads[i].d - 8.).filter(|p| *p > front);
            // At a platform without a signal before the points the train waits where it stands.
            let stop = post.or_else(|| (v == 0. && self.near(at).is_some()).then_some(js::min(toe, front + 22.)));
            if let Some(stop) = stop.filter(|p| *p < end) {
                (end, cause, who) = (stop, Cause::Points, None);
            }
        }
        (self.cab.free, self.cab.cause, self.cab.who) = (end - front, cause, who);
        self.cab.gap = self.gap(ME);
    }
    /// Show what a train put here would see. Nothing brakes it.
    pub fn look(&mut self, c: &Course, time: f64, at: f64, v: f64) {
        self.step(c, time, at, v);
        self.cab.head = None;
        self.guard(0., 0, 1., true, &INVERTER);
    }
    fn drive(&mut self, c: &Course, r: usize) {
        let now = self.clock;
        let mut t = self.others[r];
        let plan = self.plan.clone();
        let row = &plan.rows[r];
        t.was = t.at;
        t.frame = None;
        match t.state {
            State::Done => return,
            State::Waiting => {
                let dep = row.times[row.first].unwrap().dep;
                // From a siding, or at the end of the course out of nothing.
                let clear = row.first > 0
                    || self.others.iter().enumerate().all(|(o, x)| o == r || matches!(x.state, State::Done | State::Waiting) || x.at - t.at > 3. * plan.half);
                let begins = Body { at: plan.d[row.first], half: plan.half };
                let clear = clear && (row.first > 0 || self.guests_of(r).is_none_or(|g| !g.takes(begins)));
                if now >= dep - 60. && clear {
                    (t.state, t.since, t.leave) = (State::Standing, now, dep.max(now + 15.));
                    (t.at, t.v, t.was) = (plan.d[row.first], 0., plan.d[row.first]);
                }
            }
            State::Standing => {
                t.v = 0.;
                if t.station == row.last {
                    if now - t.since > ENDS {
                        t.state = State::Done;
                    }
                } else if t.leave - now < CLOSES {
                    if self.kept(t.at, self.free_to(r)) || self.shut(r) {
                        // The doors stay open until the signal clears.
                        t.leave = now + CLOSES;
                    } else if now >= t.leave {
                        t.state = State::Running;
                        t.station = row.next_stop(t.station + 1);
                    }
                }
            }
            State::Running => {
                let goal = plan.d[t.station];
                let dist = goal - t.at;
                let free = self.free_to(r) - t.at - plan.half - 3.;
                let time = row.times[t.station].unwrap();
                // No faster than the timetable needs.
                let pace = if time.arr > now + 5. { js::max(7., 1.12 * dist / (time.arr - now)) } else { f64::INFINITY };
                let wanted = js::min(c.suggested(t.at) / 3.6, pace)
                    .min((1.2 * dist.max(0.)).sqrt())
                    .min((1.2 * free.max(0.)).sqrt());
                // On the fast lines a train takes long to get up to speed.
                let pull = if c.line.max > crate::simulation::FAST { c.line.drive.acceleration(t.v, 0., 5) } else { 0.75 };
                let mut limits = Limits::line(&c.line);
                limits.accel = limits.accel.min(0.75).min(pull.max(1e-6));
                // Retain the speed request, signal margin and stopping mark.
                // Integrate the brake to rest instead of snapping the last metre.
                t.advance(wanted, free.min(dist), limits);
                if (goal - t.at).abs() <= 1e-6 && t.v.abs() <= 1e-6 && t.acceleration.abs() <= 1e-6 {
                    (t.at, t.v, t.acceleration, t.state, t.since) = (goal, 0., 0., State::Standing, now);
                    let x = chance(row.id, t.station, row.times[row.first].unwrap().dep);
                    // Most trains leave in time. Now and then the doors take longer.
                    let late = 45. * x.powi(8);
                    let dwell = clamp(time.dep - time.arr, 15., 30.);
                    let extra = std::mem::take(&mut t.extra);
                    t.leave = if t.station == row.last { now + ENDS } else { js::max(time.dep, now + dwell) + late + extra };
                }
            }
        }
        self.others[r] = t;
    }

    /// The speed in m/s at which a careful driver goes here.
    /// `on` metres further, where the brake begins to work.
    pub(crate) fn advice(&self, v: f64, brake: f64, on: f64) -> f64 {
        let brake = js::min(0.55, brake);
        let mut out = (2. * brake * js::max(0., self.cab.free - 3. - on)).sqrt();
        if self.cab.free < 3.5 {
            return 0.;
        }
        out = js::min(out, if self.cab.special { SPECIAL - 2. } else { js::max(0., self.cab.limit - 2.) } / 3.6);
        if self.wayside() {
            let front = self.others[ME].at + self.plan.half;
            let from = self.plan.head(front).map_or(0, |i| i + 1);
            for (i, h) in self.plan.heads.iter().enumerate().skip(from) {
                let ahead = h.d - front;
                if ahead > v * v / (2. * brake) + 60. + on {
                    break;
                }
                let limit = js::max(0., self.speed_at(i) - 2.) / 3.6;
                out = js::min(out, js::sqrt(limit * limit + 2. * brake * js::max(0., ahead - 5. - on)));
            }
        }
        out
    }
    /// Whether the way out of the station is shut.
    pub fn held(&self) -> bool {
        let at = self.others[ME].at;
        self.kept(at, at + self.plan.half + self.cab.free)
    }
    /// Whether a train at `at` that may go as far as `end` must stay at the platform.
    /// The starting signal may stand far beyond the stop. It holds the train all the same.
    fn kept(&self, at: f64, end: f64) -> bool {
        let front = at + self.plan.half;
        let next = || self.plan.heads.get(self.plan.head(front).map_or(0, |i| i + 1));
        end < front + 30. || self.near(at).is_some() && next().is_some_and(|h| h.starting && end <= h.d + 1.)
    }
    /// Whether the signals stand beside the track here.
    pub fn lamps(&self) -> bool {
        self.wayside() || self.cab.control == Control::Atp
    }
    fn wayside(&self) -> bool {
        matches!(self.cab.control, Control::Ats | Control::MetroAts | Control::Mixed)
    }
    /// Speed at a signal ahead of this train, in km/h.
    fn speed_at(&self, i: usize) -> f64 {
        // The home signal of the last station is at caution and the one before it prepares for that.
        let ends = |i: usize| self.plan.heads.get(i).is_some_and(|h| h.end && h.control != Control::Atp);
        let metro = matches!(self.plan.heads[i].control, Control::MetroAts | Control::Mixed);
        let most = if ends(i) {
            Y
        } else if !metro && ends(i + 1) {
            YG
        } else {
            f64::INFINITY
        };
        js::min(most, self.aspect(i))
    }
    fn aspect(&self, i: usize) -> f64 {
        let end = self.others[ME].at + self.plan.half + self.cab.free;
        if self.cab.free == f64::INFINITY {
            return f64::INFINITY;
        }
        // The first signal at stop.
        let stop = self.plan.heads.partition_point(|h| h.d < end - 1.);
        let metro = matches!(self.plan.heads[i].control, Control::MetroAts | Control::Mixed);
        match (stop.saturating_sub(i), metro) {
            (0, _) => 0.,
            (1, true) => YY,
            (1, false) | (2, true) => Y,
            (2, false) => YG,
            _ => f64::INFINITY,
        }
    }
    /// What the signal at `d` shows, 0 for stop. None where the signal has
    /// nothing to do with trains of this road.
    pub fn shown_at(&self, d: f64) -> Option<f64> {
        self.own_at(d).or_else(|| self.beyond(d))
    }
    /// 급행이 지난 신호기와 첫 정지 신호 너머의 신호기에서, 그 뒤 세 폐색에 있는 간선열차가 만드는 현시. 없으면 None이다.
    fn beyond(&self, d: f64) -> Option<f64> {
        let guests = self.guests.as_ref().filter(|g| g.mains())?;
        let i = self.plan.heads.iter().position(|h| (h.post - d).abs() < 0.01)?;
        let at = |k: usize| self.plan.heads.get(i + k).map_or(f64::INFINITY, |h| h.d);
        let me = self.others[ME].at;
        let taken = |k: usize| guests.within(at(k), at(k + 1)) || me + self.plan.half >= at(k) && me - self.plan.half < at(k + 1);
        let first = guests.within(at(0), at(3)).then(|| (0..3).find(|k| taken(*k))).flatten()?;
        Some([0., Y, YG][first])
    }
    /// 급행 앞의 첫 정지 신호까지. 그 밖의 신호기에서는 None이다.
    fn own_at(&self, d: f64) -> Option<f64> {
        let i = self.plan.heads.iter().position(|h| (h.post - d).abs() < 0.01)?;
        let front = self.others[ME].at + self.plan.half;
        let ahead = self.plan.heads[i].d >= front;
        // Beyond the first signal at stop the lamps are those of the trains there.
        let stop = self.plan.heads.partition_point(|h| h.d < front + self.cab.free - 1.);
        if i > stop && self.fault.is_none_or(|f| f.0 != i) {
            return None;
        }
        ahead.then(|| if self.fault.is_some_and(|f| f.0 == i) { 0. } else { self.speed_at(i) })
    }
    /// Emergency braking has ended and the driver has confirmed it.
    fn confirm(&mut self) {
        self.cab.hold = Hold::None;
        self.cab.alarm = None;
        // Past the stop signal only at walking pace, up to the next signal.
        if self.cab.free < 0. {
            self.slowly(1);
        }
    }
    /// Go on at 15 km/h past a signal that stays at stop. Only at a stand.
    pub fn allow_special(&mut self) -> bool {
        let still = self.others[ME].v == 0. && self.cab.hold == Hold::None;
        if still {
            let past = self.at_fault();
            if let Some((_, open)) = self.fault.as_mut().filter(|_| past) {
                *open = true;
            }
            self.slowly(1 + usize::from(past));
        }
        still
    }
    /// Walking pace up to the signal after the next, or the next.
    fn slowly(&mut self, signals: usize) {
        let front = self.others[ME].at + self.plan.half;
        let next = self.plan.head(front).map_or(0, |i| i + 1) + signals - 1;
        (self.cab.special, self.cab.granted) = (true, false);
        self.cab.special_to = self.plan.heads.get(next).map_or(front, |h| h.d);
    }
    /// Let the first signal more than `metres` ahead stay at stop, if there
    /// is one before the next station and no train is near.
    pub fn fail_signal(&mut self, metres: f64) -> bool {
        let front = self.others[ME].at + self.plan.half;
        let next = self.plan.d.get(self.plan.section(self.others[ME].at) + 1).map_or(0., |d| d - self.plan.half);
        let i = self.plan.heads.partition_point(|h| h.d < front + metres);
        let fits = self.fault.is_none() && self.cab.free > 1500. && self.plan.heads.get(i).is_some_and(|h| h.d < next - 60.);
        if fits {
            self.fault = Some((i, false));
        }
        fits
    }
    /// Whether the train is held by the signal that is out of order.
    pub fn at_fault(&self) -> bool {
        let front = self.others[ME].at + self.plan.half;
        self.fault.is_some_and(|(i, open)| !open && (self.plan.heads[i].d - 8. - front - self.cab.free).abs() < 1. && self.cab.free < 60.)
    }
    /// The train ahead stays this much longer at its next stop.
    pub fn delay_ahead(&mut self, seconds: f64) {
        let Some((id, _)) = self.ahead() else { return };
        let at = self.others[ME].at;
        for (r, t) in self.others.iter_mut().enumerate().skip(1) {
            if self.plan.rows[r].id == id && t.at > at {
                if t.state == State::Standing { t.leave += seconds } else { t.extra += seconds }
            }
        }
    }
    /// The train ahead does not wait any longer than it has to.
    pub fn hurry_ahead(&mut self) {
        let Some((id, _)) = self.ahead() else { return };
        let (at, now) = (self.others[ME].at, self.clock);
        for (r, t) in self.others.iter_mut().enumerate().skip(1) {
            if self.plan.rows[r].id == id && t.at > at {
                t.extra = 0.;
                if t.state == State::Standing {
                    t.leave = t.leave.min(now + 15.);
                }
            }
        }
    }
    /// The signal out of order works again.
    pub fn mend(&mut self) {
        // Special running past another signal goes on.
        if self.fault.take().is_some_and(|f| f.1) {
            self.cab.special = false;
        }
    }
    /// The equipment in the cab, for a train in the hands of the driver.
    /// `brake` is the emergency braking to count on.
    pub(crate) fn guard(&mut self, dt: f64, notch: i32, brake: f64, auto: bool, train: &Response) -> Hold {
        let me = self.others[ME];
        let (front, v) = (me.at + self.plan.half, me.v);
        let head = self.plan.head(front);
        if let Some(h) = head.map(|i| self.plan.heads[i]) {
            self.cab.control = h.control;
        }
        let new = head != self.cab.head;
        self.cab.head = head;
        if self.fault.is_some_and(|(i, _)| front > self.plan.heads[i].d + 2. * self.plan.half) {
            self.fault = None;
        }
        // The special running ends at a signal behind which the way is free.
        if self.cab.special && (self.cab.free > 0. || self.cab.granted) && front >= self.cab.special_to {
            (self.cab.special, self.cab.granted) = (false, false);
        }
        let mut red = false;
        if self.wayside() {
            if new {
                // Under the front stands the signal just passed.
                self.cab.limit = head.map_or(f64::INFINITY, |i| self.speed_at(i));
                red = self.cab.limit == 0.;
            } else if v == 0. && self.cab.limit == 0. && self.cab.free > 30. {
                self.cab.limit = head.map_or(f64::INFINITY, |i| self.speed_at(i));
            }
        } else if self.cab.free == f64::INFINITY {
            self.cab.limit = f64::INFINITY;
        } else {
            let brake = 0.7;
            let end = match self.cab.control {
                // The code holds for the whole block.
                Control::Atc | Control::Ato => {
                    let next = self.plan.heads.get(head.map_or(0, |i| i + 1)).map_or(f64::INFINITY, |h| h.d);
                    js::min(js::max(0., front + self.cab.free - next), self.cab.free)
                }
                _ => self.cab.free,
            };
            let speed = stops_within(end, brake, train.late(brake)) * 3.6;
            self.cab.limit = match self.cab.control {
                Control::Atc | Control::Ato => {
                    let code = CODES.iter().rev().find(|c| **c <= speed).copied().unwrap_or(CODES[0]);
                    // In the last block the code would stop the train too early.
                    if self.cab.free <= 0. { 0. } else if speed >= CODES[7] { f64::INFINITY } else { code }
                }
                _ if speed > 130. => f64::INFINITY,
                _ => js::max(if self.cab.free > 0. { 5. } else { 0. }, speed.floor()),
            };
            red = self.cab.free < -2. && v > 0.;
        }
        if auto {
            self.cab.alarm = None;
            self.cab.hold = Hold::None;
            return Hold::None;
        }
        if self.cab.hold == Hold::Emergency {
            if v == 0. && notch == -9 {
                self.confirm();
            }
            return self.cab.hold;
        }
        let limit = if self.cab.special { SPECIAL } else { self.cab.limit };
        // Beside the track only the signals tell of a train ahead.
        let close = !self.wayside() && v * v / (2. * js::min(1., brake)) + v * train.late_emergency() + 10. > self.cab.gap && v > 0.;
        // At walking pace the driver goes by sight.
        if !self.cab.special && (red || close) {
            self.cab.passed += u32::from(red);
            return self.stop();
        }
        let kmh = v * 3.6;
        let over = kmh > limit + 1.;
        if !over && (self.cab.hold == Hold::None || kmh < limit - 2.) {
            (self.cab.alarm, self.cab.hold) = (None, Hold::None);
            return Hold::None;
        }
        let since = self.cab.alarm.unwrap_or(0.) + dt;
        self.cab.alarm = Some(since);
        if self.wayside() || self.cab.special {
            // The driver answers with the brake.
            if since >= ANSWER && notch > -3 {
                return self.stop();
            }
        } else if since >= 0.6 {
            self.cab.hold = Hold::Service;
        }
        self.cab.hold
    }
    fn stop(&mut self) -> Hold {
        self.cab.stops += 1;
        self.cab.hold = Hold::Emergency;
        self.cab.alarm = Some(0.);
        Hold::Emergency
    }

    /// The other trains for the scene and the signals, by `signal_trains`:
    /// place, speed, station, seconds since the stop, seconds to the start.
    pub fn trains(&self, time: f64) -> impl Iterator<Item = Shown> + '_ {
        let elapsed = time - self.clock;
        self.others.iter().enumerate().skip(1).filter(|(_, t)| matches!(t.state, State::Running | State::Standing)).map(move |(r, t)| {
            let (at, v) = t.displayed(elapsed);
            let stopped = t.state == State::Standing && (at - t.at).abs() <= 1e-6 && v.abs() <= 1e-6;
            Shown {
                id: self.plan.rows[r].id,
                express: self.plan.rows[r].express,
                at,
                v,
                station: t.station,
                standing: stopped.then_some([time - t.since, t.leave - time]),
                aside: self.aside(r) || self.refuged(r),
            }
        })
    }
    /// Where the train ahead is late, in seconds, and its speed and place.
    pub fn leader(&self) -> Option<(f64, Other)> {
        let (id, _) = self.ahead()?;
        let r = (1..self.others.len()).find(|r| self.plan.rows[*r].id == id && self.others[*r].at > self.others[ME].at)?;
        let (t, row) = (self.others[r], &self.plan.rows[r]);
        let next = row.times[t.station]?;
        let due = if t.state == State::Standing { next.dep } else { next.arr };
        let to_go = if t.state == State::Standing { 0. } else { (self.plan.d[t.station] - t.at) / t.v.max(8.) };
        Some((self.clock + to_go - due, t))
    }
    /// The signals of this road, for the tests.
    pub fn heads(&self) -> impl Iterator<Item = f64> + '_ {
        self.plan.heads.iter().map(|h| h.post)
    }
    /// Whether a train of the timetable is to pass the player at a station.
    pub fn lets_pass(&self, station: usize) -> bool {
        self.plan.passed(ME, station)
    }
    /// Whether the player lets another train pass.
    pub fn waits(&self) -> bool {
        self.aside(ME)
    }
    /// The next train on this road, by `signal_trains`, and how far it is. It
    /// may have begun its run at a station still ahead.
    pub fn ahead(&self) -> Option<(usize, f64)> {
        let me = self.others[ME].at;
        (1..self.others.len())
            .filter(|&o| {
                let t = &self.others[o];
                matches!(t.state, State::Running | State::Standing) && t.at > me && !self.aside(o) && self.plan.shares(ME, o, me, t.at)
            })
            .min_by(|&a, &b| self.others[a].at.total_cmp(&self.others[b].at))
            .map(|o| (self.plan.rows[o].id, self.others[o].at - me))
    }
    /// The nearest following train on the same road. A parallel express
    /// or a train waiting in a loop is not the follower.
    pub fn behind(&self) -> Option<usize> {
        let me = self.others[ME].at;
        (1..self.others.len())
            .filter(|&o| {
                let t = &self.others[o];
                matches!(t.state, State::Running | State::Standing)
                    && t.at < me && !self.aside(o) && !self.refuged(o) && self.plan.shares(ME, o, me, t.at)
            })
            .max_by(|&a, &b| self.others[a].at.total_cmp(&self.others[b].at))
            .map(|o| self.plan.rows[o].id)
    }
    /// Include intercity trains on the player's road. The scene's guest list
    /// omits the Gyeongbu mains even for a Seoul express using those tracks.
    pub(crate) fn followed(&self) -> bool {
        self.behind().is_some()
            || self.guests_of(ME).is_some_and(|g| g.within(f64::NEG_INFINITY, self.others[ME].at))
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub id: usize,
    pub express: bool,
    pub at: f64,
    pub v: f64,
    pub station: usize,
    pub standing: Option<[f64; 2]>,
    /// It lets another train pass.
    pub aside: bool,
}

impl Signals {
    /// Two trains in one place, if any: for the tests of the rules.
    pub fn overlap_of(&self, player: f64) -> Option<String> {
        let at = |r: usize| if r == ME { player } else { self.others[r].at };
        let on: Vec<usize> = (0..self.others.len())
            .filter(|&r| matches!(self.others[r].state, State::Running | State::Standing) && !self.aside(r))
            .collect();
        if self.guests.is_some() {
            for &r in &on {
                let Some(guests) = self.guests_of(r).filter(|_| !self.refuged(r)) else { continue };
                if let Some(g) = guests.overlap_of(Body { at: at(r), half: self.plan.half }) {
                    return Some(format!("an intercity train at {g:.0} and {r} {:?}", self.others[r]));
                }
            }
        }
        for (i, &a) in on.iter().enumerate() {
            for &b in &on[i + 1..] {
                let apart = (at(a) - at(b)).abs() - 2. * self.plan.half;
                if apart < 0. && self.plan.shares(a, b, at(a), at(b)) {
                    let show = |r: usize| format!("{r} {:?} last {}", self.others[r], self.plan.rows[r].last);
                    return Some(format!("{apart:.0} m: {} and {}", show(a), show(b)));
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signal_train_frames_share_one_jerk_limited_curve_and_do_not_creep_at_rest() {
        let mut t = Other {
            state: State::Running, at: 12., was: 12., v: 0., acceleration: 0., frame: None,
            station: 1, since: 0., leave: 0., extra: 0.,
        };
        let mut limits = Limits::metro();
        limits.accel = 0.75;
        t.advance(8., 30., limits);
        let h = 0.125_f64;
        assert_eq!(t.displayed(-1.), (12., 0.));
        let (x, v) = t.displayed(h);
        assert!((x - 12. - 0.90 * h.powi(3) / 6.).abs() < 1e-9);
        assert!((v - 0.90 * h * h / 2.).abs() < 1e-9);
        assert_eq!(t.displayed(h), (x, v));
        assert_eq!(t.displayed(1.), (t.at, t.v));
        let mut old = t.displayed(TICK);
        let mut acceleration = (old.1 - v) / h;
        for _ in 0..100 {
            t.was = t.at;
            let room = 42. - t.at;
            t.advance(8_f64.min((1.2 * room.max(0.)).sqrt()), room, limits);
            assert_eq!(t.displayed(0.), old);
            for f in [h, TICK] {
                let next = t.displayed(f);
                let a = (next.1 - old.1) / h;
                assert!((a - acceleration).abs() <= h * 1.0 + 1e-6);
                assert!(a <= 0.75 + 1e-6 && a >= -limits.brake - 1e-6);
                assert!(next.0 <= 42. + 1e-6 && next.0 >= old.0 && next.1 >= -1e-6);
                let residual = next.0 - old.0 - h * (old.1 + next.1) / 2.;
                assert!(residual.abs() <= h.powi(3) / 12. + 1e-6);
                old = next;
                acceleration = a;
            }
        }
        assert!((t.at - 42.).abs() < 1e-6 && t.v.abs() < 1e-6);
        t.frame = None;
        t.state = State::Standing;
        assert_eq!(t.displayed(h), t.displayed(-1.));
        assert_eq!(t.displayed(h), t.displayed(TICK * 4.));
    }

    #[test]
    fn a_rapid_under_way_makes_for_a_station_where_it_calls() {
        let time = |stop: bool| Some(Time { arr: 0., dep: 0., stop });
        let times = vec![None, time(true), time(false), time(true), None];
        let row = Row { id: 0, express: true, limited: false, times, first: 1, last: 3, calls: vec![] };
        assert_eq!([0, 1, 2, 3, 4].map(|i| row.next_stop(i)), [1, 1, 3, 3, 3]);
    }
    /// 수원에서 서울 급행은 비키지 않는 완행과 한 선로를 쓴다. 비키는 완행, 구내 밖의 완행과는 만나지 않는다.
    #[test]
    fn the_seoul_express_and_the_local_share_a_road_at_suwon() {
        let row = |id: usize, limited: bool, dwell: f64| {
            let times = [0., 300., 600.].map(|t| Some(Time { arr: t, dep: t + dwell, stop: true })).to_vec();
            Row { id, express: limited, limited, times, first: 0, last: 2, calls: vec![] }
        };
        for down in [true, false] {
            // 하행은 역에 올 때까지, 상행은 역을 떠난 뒤에 급행의 선로가 따로 있다.
            let quad = if down { vec![Pair::Limited, Pair::Nobody] } else { vec![Pair::Nobody, Pair::Limited] };
            let plan = Plan {
                d: vec![0., 5000., 10000.],
                half: 100.,
                // 급행, 비키지 않는 완행, 비키는 완행.
                rows: vec![row(0, true, 30.), row(1, false, 30.), row(2, false, 330.)],
                lists: vec![vec![1, 0, 2]; 2],
                passing: vec![false, true, false],
                quad,
                heads: vec![],
                refuge: vec![false; 3],
                joined: Some((1, shared_at_suwon(down))),
            };
            // 승강장에서.
            assert!(plan.shares(0, 1, 5000., 5000.) && !plan.shares(0, 2, 5000., 5000.), "{down}");
            // 승강장과 그 앞뒤 300 m.
            assert!(plan.shares(0, 1, 4700., 5000.) && plan.shares(1, 0, 5000., 5300.), "{down}");
            // 급행의 선로가 따로 있는 구간에서 나란히.
            let apart = if down { 3500. } else { 6500. };
            assert!(!plan.shares(0, 1, apart, apart + 50.), "{down}");
            if down {
                // 건넘선에 닿기 전에 승강장의 완행을 본다. 나란히 오면 건넘선 앞에 서는 자리가 있다.
                assert!(plan.nears(0, 1, 3500., 5000.) && !plan.nears(0, 2, 3500., 5000.) && !plan.nears(0, 1, 4100., 4150.));
                let stop = plan.turn(3500.).unwrap();
                assert!(stop > 3500. && stop < 5000. + shared_at_suwon(true)[0], "{stop}");
                assert!(plan.turn(4900.).is_none());
            }
        }
    }
    /// 시각표에서 6분 떨어진 서울 급행과 완행이 지연되어 수원에서 만나도 뒤의 열차는 앞 열차의 꼬리 뒤에서 선다. 신호는 열차의 자리를
    /// 보고 시각표의 간격은 보지 않는다.
    #[test]
    fn late_trains_keep_behind_each_other_at_suwon_whatever_the_timetable_says() {
        let row = |id: usize, limited: bool, late: f64| {
            let times = [0., 300., 600.].map(|t| Some(Time { arr: t + late, dep: t + late + 30., stop: true })).to_vec();
            Row { id, express: limited, limited, times, first: 0, last: 2, calls: vec![] }
        };
        let signals = |down: bool, at: [f64; 2]| {
            let plan = Plan {
                d: vec![0., 5000., 10000.],
                half: 100.,
                // 급행이 완행보다 6분 늦다.
                rows: vec![row(0, true, 360.), row(1, false, 0.)],
                lists: vec![vec![1, 0]; 2],
                passing: vec![false, true, false],
                quad: if down { vec![Pair::Limited, Pair::Nobody] } else { vec![Pair::Nobody, Pair::Limited] },
                heads: vec![],
                refuge: vec![false; 3],
                joined: Some((1, shared_at_suwon(down))),
            };
            let others = at.map(|at| Other { state: State::Running, at, v: 10., was: at, acceleration: 0., frame: None, station: if at > 5000. { 2 } else { 1 }, since: 0., leave: 0., extra: 0. });
            let cab = Cab {
                control: Control::Ats,
                limit: f64::INFINITY,
                alarm: None,
                hold: Hold::None,
                special: false,
                passed: 0,
                stops: 0,
                free: f64::INFINITY,
                gap: f64::INFINITY,
                cause: Cause::Clear,
                who: None,
                granted: false,
                head: None,
                special_to: 0.,
            };
            Signals { plan: Arc::new(plan), others: others.to_vec(), clock: 0., cab, fault: None, guests: None, points: Default::default() }
        };
        // 하행은 건넘선 앞에서 승강장의 열차를, 상행은 승강장에서 북쪽의 같은 선로에 있는 열차를 본다.
        for (down, behind, ahead) in [(true, 3700., 5000.), (true, 4600., 5000.), (false, 4600., 5000.), (false, 5000., 5350.)] {
            // 누가 앞이든, 시각표에서 뒤인 열차가 앞에 있어도 같다.
            for (me, other) in [(0, 1), (1, 0)] {
                let mut at = [behind; 2];
                at[other] = ahead;
                let s = signals(down, at);
                let (end, cause, _) = s.way(me);
                assert!(end <= ahead - 100. && cause == Cause::Train, "{down} {me} {behind} {ahead}: {end} {cause:?}");
                assert_eq!(s.way(other).0, f64::INFINITY, "{down} {other} {behind} {ahead}");
            }
        }
        // 하행에서 나란히 오면 시각표에서 뒤인 급행만 건넘선 앞에서 기다린다. 둘 다 기다리지는 않는다.
        // 후진을 막는 후속 열차도 수원에서 실제로 한 선로를 쓰는 구간만 센다.
        assert!(signals(true, [5000., 4700.]).followed());
        assert!(!signals(true, [4700., 5000.]).followed());
        for off in [-150., -50., 50., 150.] {
            let s = signals(true, [3800., 3800. + off]);
            assert!(!s.followed());
            let fork = 5000. + shared_at_suwon(true)[0];
            assert!(s.way(0).0 < fork && s.way(1).0 == f64::INFINITY, "{off}: {:?} {:?}", s.way(0), s.way(1));
        }
    }
}
