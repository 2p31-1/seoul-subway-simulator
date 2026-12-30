//! `src/scene/road-flow.ts`.
use super::bus_routes::get_bus_route;
use super::road_models::RoadVehicle;
use super::road_traffic::{LaneGate, Rule, TrafficLane};
use super::street_signals::SignalSite;
use crate::js;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
mod turns;
use turns::{Bend, Body, Field, SIGHT, Turn, turns, wait};

// Shared all-walk interval as at the Guro public health centre junction.
// These are simulation timings, not city signal-controller data.
// https://go.seoul.co.kr/news/newsView.php?id=20251128500175
pub const CYCLE: f64 = 90.;
pub fn phase(time: f64) -> f64 {
    (time % CYCLE + CYCLE) % CYCLE
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aspect {
    Green,
    Amber,
    Red,
}
pub fn aspect(time: f64, axis: f64) -> Aspect {
    let t = phase(time) - axis * 31.;
    if (0. ..25.).contains(&t) {
        Aspect::Green
    } else if (25. ..28.).contains(&t) {
        Aspect::Amber
    } else {
        Aspect::Red
    }
}
pub const WALK_START: f64 = 63.;
pub const WALK_END: f64 = 88.;
/// `Crossing` and `SignalSite` are one object on the web.
pub type Crossing = Arc<SignalSite>;

pub fn vehicle_kind(lane: &TrafficLane, id: f64) -> (RoadVehicle, u32) {
    const K: i32 = 0x45d9f3b;
    let mix = js::imul(js::to_int32(id), 34123);
    let mut seed = js::imul(js::to_int32(lane.salt + lane.lane * 2131. + mix as f64 + lane.sign * 163.), K);
    seed = js::imul(seed ^ ((seed as u32 >> 16) as i32), K);
    let seed = seed as u32;
    let r = seed % 100;
    // Illustrative mix, with delivery vehicles concentrated in the right lane.
    let kind = if lane.bus && r < 9 {
        if r < 6 {
            RoadVehicle::Blue
        } else {
            RoadVehicle::Green
        }
    } else if r >= 94 {
        RoadVehicle::Taxi
    } else if r >= 64 {
        RoadVehicle::Suv
    } else if r >= 58 {
        RoadVehicle::Van
    } else if r >= if lane.lane == 0. { 50 } else { 56 } {
        RoadVehicle::Truck
    } else if r >= 44 {
        // 이 칸은 경차다. 서울 사진의 큰길에서는 열에 하나쯤이라 세단보다 드물다(어림).
        RoadVehicle::Kia
    } else {
        RoadVehicle::Sedan
    };
    // 낮은 굴에는 키 큰 차가 들어오지 않는다.
    let kind = match kind {
        RoadVehicle::Blue | RoadVehicle::Green | RoadVehicle::Truck if lane.height < 4. => RoadVehicle::Kia,
        RoadVehicle::Van if lane.height < 2.6 => RoadVehicle::Sedan,
        kind => kind,
    };
    (kind, seed)
}
/// Bumper clearance from the model centre, shared by queue and collision tests.
pub use super::props::road_cars::street::vehicle_half;
use super::props::road_cars::street::delivery_spec;
#[derive(Clone, Copy, Debug, PartialEq)]
struct Driver {
    /// 길에 들어온 차례. 사라질 때까지 그대로다.
    name: u64,
    s: f64,
    /// 교차로 안에 갇혀 선 시간.
    stuck: f64,
    v: f64,
    half: f64,
    kind: RoadVehicle,
    bike: bool,
    seed: u32,
    route: Option<&'static str>,
    /// 다른 길에서 옮겨 오는 굽은 길. 다 지나면 없다.
    bend: Option<Bend>,
    /// 교차로에서 돌아 나온 차는 이 앞의 횡단보도에서 서지 않고 교차로를 비운다.
    skip: f64,
    /// 다른 길의 차에 막혀 선 시간.
    wait: f64,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Watch {
    Road(Rule),
    /// 차단기가 있는 건널목.
    Rail(usize),
}
/// 한 길에서 설 수 있는 자리. 거리는 길의 시작부터 가는 방향으로 잰다.
#[derive(Clone)]
struct Gate {
    stop: f64,
    clear: f64,
    axis: usize,
    watch: Watch,
    /// 지도의 교차로 이름과 `RoadFlow::boxes`의 자리.
    junction: Option<u64>,
    place: usize,
    site: Option<Crossing>,
}
impl Gate {
    /// 짝을 이룬 횡단보도는 신호등이 축을 바꾼다.
    fn axis(&self) -> usize {
        self.site.as_ref().map_or(self.axis, |c| c.axis() as usize)
    }
    fn aspect(&self, time: f64, shut: &[bool]) -> Aspect {
        match self.watch {
            Watch::Rail(i) if shut.get(i).is_some_and(|s| *s) => Aspect::Red,
            Watch::Road(Rule::Signal) => aspect(time, self.axis() as f64),
            _ => Aspect::Green,
        }
    }
}
/// 교차로 하나에 들어 있거나 곧 들어올 차. 축마다 센다.
#[derive(Clone, Copy, Default)]
struct Busy {
    inside: [u32; 2],
    coming: [bool; 2],
}
/// A lane of one street tile. The same lane stays the same `Arc` for as long
/// as its tile is kept.
pub type Lane = Arc<TrafficLane>;
struct Link {
    lane: Lane,
    start: f64,
    end: f64,
}
struct Path {
    links: Vec<Link>,
    gates: Vec<Gate>,
    /// 차로 수가 바뀌는 곳에서 옆으로 옮겨 이은 자리와 그 거리.
    shifts: Vec<(f64, f64)>,
    /// 시작점을 품은 교차로. 그 신호를 받아 새 차가 들어온다.
    source: Option<usize>,
    /// Front of the queue first.
    drivers: VecDeque<Driver>,
    start: f64,
    end: f64,
    interval: f64,
    spawn: f64,
    speed: f64,
    /// 지난 걸음에서 본, 앞차들이 다음 정지선에 모두 멈추면 맨 뒤 범퍼가 놓일 자리.
    rest: f64,
    turns: Vec<Turn>,
    /// 첫머리와 끝이 보이는가. 보이는 곳에서는 차가 새로 나거나 없어지지 않는다.
    seen: [bool; 2],
    /// 건널목의 선로 위에서 끝난다. 차를 들이지 않고, 이미 든 차는 그 위에 세우지 않는다.
    on_track: bool,
}
impl Path {
    /// 이은 자리에서 옛 차로에 있던 만큼 벗어났다가 새 차로로 옮겨 간다. 가는 방향의 오른쪽이 양이다.
    fn aside(&self, s: f64) -> f64 {
        let ease = |(at, aside): &(f64, f64)| {
            let k = (s - at) / EASE;
            if (0. ..1.).contains(&k) { aside * (1. - k * k * (3. - 2. * k)) } else { 0. }
        };
        self.shifts.iter().map(ease).sum()
    }
    /// 중앙 버스전용차로를 지나는 길. 차로를 바꾸지 않으므로 처음부터 버스만 들어온다.
    fn reserved(&self) -> bool {
        self.links.iter().any(|link| link.lane.reserved)
    }
}
/// 버스전용차로의 버스 사이는 다른 차로의 차 사이보다 이만큼 멀다. 신호가 있는 큰길에서 24초쯤에 한 대(어림).
const HEADWAY: f64 = 3.;
fn start(lane: &TrafficLane) -> f64 {
    if lane.sign > 0. {
        lane.offset
    } else {
        -lane.offset - lane.length
    }
}
/// 차의 종류, 씨앗, 배달 오토바이인지, 반길이.
fn body(path: &Path, id: f64) -> (RoadVehicle, u32, bool, f64) {
    let (kind, seed) = vehicle_kind(&path.links[0].lane, id);
    let lane = &path.links[0].lane;
    let kind = match path.reserved() {
        // 간선 버스가 많고 지선 버스가 섞인다. 비율은 어림이다.
        true if seed % 100 < 70 => RoadVehicle::Blue,
        true => RoadVehicle::Green,
        false => kind,
    };
    // 배달 오토바이. 서울 큰길의 사진에서 스무 대에 하나쯤이다(어림). 자동차 전용 도로에는 들어오지 못한다.
    let bike = !matches!(kind, RoadVehicle::Blue | RoadVehicle::Green) && !lane.freeway && seed / 100 % 100 < 5;
    (kind, seed, bike, if bike { delivery_spec().half } else { vehicle_half(kind) })
}
/// `born`은 지금까지 길에 들어온 차의 수다.
fn car(path: &Path, id: f64, s: f64, born: &mut u64) -> Driver {
    *born += 1;
    let (kind, seed, bike, half) = body(path, id);
    let mut vehicle = Driver { name: *born, s, stuck: 0., v: path.speed, half, kind, bike, seed, route: None, bend: None, skip: f64::NEG_INFINITY, wait: 0. };
    // Choose from stops near the actual spawn position only once. A change
    // of OSM edge, a stream update or a LOD switch must not repaint the bus.
    if matches!(kind, RoadVehicle::Blue | RoadVehicle::Green) {
        let link = path.links.iter().find(|link| s < link.end).unwrap_or(path.links.last().unwrap());
        let TrafficLane { x, z, dx, dz, q, sign, .. } = *link.lane;
        let d = if sign > 0. { s - link.start } else { link.end - s };
        let (px, pz) = (x + dx * d - dz * q, z + dz * d + dx * q);
        let route = |kind: RoadVehicle| get_bus_route(px, pz, kind == RoadVehicle::Blue, seed as f64);
        vehicle.route = route(kind);
        if vehicle.route.is_none() {
            let alternate = if kind == RoadVehicle::Blue { RoadVehicle::Green } else { RoadVehicle::Blue };
            vehicle.route = route(alternate);
            if vehicle.route.is_some() {
                vehicle.kind = alternate;
            }
        }
    }
    vehicle
}

/// 차로 수가 바뀌는 곳에서 옆으로 옮겨 가는 거리(m).
const EASE: f64 = 22.;
/// 이 앞 차가 다음 정지선에서 멈출 때의 간격.
const GAP: f64 = 1.86;

/// 가는 방향의 끝점: x, 높이, z와 방향.
fn tip(lane: &TrafficLane, last: bool) -> ([f64; 3], [f64; 2]) {
    let p = super::road_traffic::lane_position(lane, if last == (lane.sign > 0.) { 1. } else { 0. });
    ([p.x, p.y, p.z], [lane.dx * lane.sign, lane.dz * lane.sign])
}
/// 이 차로에서 본 정지선들을 길의 거리로 옮긴다.
fn gates_of(lane: &TrafficLane, at: f64) -> Vec<Gate> {
    let along = |s: f64| at + if lane.sign > 0. { s } else { lane.length - s };
    let mut out: Vec<Gate> = vec![];
    let road = |g: &LaneGate| Gate {
        stop: along(g.stop),
        clear: along(g.clear),
        axis: g.axis,
        watch: Watch::Road(g.rule),
        junction: g.junction,
        place: 0,
        site: g.site.clone(),
    };
    out.extend(lane.gates.iter().map(road));
    if let Some(stop) = lane.stop {
        let stop = along(stop - lane.offset);
        let axis = lane.crossing.as_ref().map_or(usize::from(js::abs(lane.dx) < js::abs(lane.dz)), |c| c.axis() as usize);
        let (watch, clear) = lane.rail.map_or((Watch::Road(Rule::Signal), 8.), |(i, clear)| (Watch::Rail(i), clear));
        out.push(Gate { stop, clear: stop + clear, axis, watch, junction: None, place: 0, site: lane.crossing.clone() });
    }
    out
}
/// 같은 교차로와 같은 횡단보도를 여러 토막에서 적은 것을 하나로 합친다.
fn settle(gates: &mut Vec<Gate>) {
    js::sort_by(gates, |a, b| a.stop - b.stop);
    let mut out: Vec<Gate> = vec![];
    for g in gates.drain(..) {
        let same = |o: &&mut Gate| match (o.junction, g.junction) {
            (Some(a), Some(b)) => a == b && g.stop < o.clear,
            (None, None) => o.watch == g.watch && g.stop - o.stop < 4.,
            _ => false,
        };
        match out.iter_mut().rev().take(3).find(same) {
            Some(o) => {
                o.clear = js::max(o.clear, g.clear);
                o.site = o.site.take().or(g.site);
            }
            None => out.push(g),
        }
    }
    *gates = out;
}

/// Reconnect the short OSM edges, and then the chains whose number of lanes
/// changes, before placing a stop line or queue on the upstream link.
fn routes(lanes: &[Lane]) -> Vec<Path> {
    // Chains in the order of their first lane.
    let mut groups: Vec<Vec<&Lane>> = vec![];
    let mut at: HashMap<u64, usize> = HashMap::new();
    for lane in lanes {
        let key = lane.salt * 32. + lane.lane * 2. + (lane.sign < 0.) as u32 as f64;
        let group = *at.entry(key.to_bits()).or_insert_with(|| {
            groups.push(vec![]);
            groups.len() - 1
        });
        groups[group].push(lane);
    }
    let mut paths: Vec<Path> = vec![];
    for lanes in &mut groups {
        js::sort_by(lanes, |a, b| start(a) - start(b));
        let first = paths.len();
        for lane in lanes {
            let s = start(lane);
            let end = s + lane.length;
            let joined = paths[first..].last().is_some_and(|path| {
                let prev = &path.links.last().unwrap().lane;
                let reach = |d: f64, length: f64, on: bool| if on { d * length } else { 0. };
                let (ahead, behind) = (lane.sign > 0., lane.sign < 0.);
                js::abs(path.end - s) <= 0.23
                    && js::hypot(&[
                        prev.x + reach(prev.dx, prev.length, ahead) - lane.x - reach(lane.dx, lane.length, behind),
                        prev.z + reach(prev.dz, prev.length, ahead) - lane.z - reach(lane.dz, lane.length, behind),
                    ]) <= 1.
            });
            if !joined {
                paths.push(Path {
                    links: vec![],
                    drivers: VecDeque::new(),
                    gates: vec![],
                    shifts: vec![],
                    start: s,
                    end,
                    speed: lane.speed,
                    interval: 0.,
                    spawn: 0.,
                    rest: f64::INFINITY,
                    source: None,
                    turns: vec![],
                    seen: [false; 2],
                    on_track: false,
                });
            }
            let path = paths.last_mut().unwrap();
            path.links.push(Link { lane: (*lane).clone(), start: s, end });
            path.end = end;
            path.gates.extend(gates_of(lane, s));
        }
    }
    // Where the road changes its lanes on a level crossing, a new lane has no
    // stop line behind it. Let its cars set out from the far side.
    for path in &mut paths {
        let zones = path.links.iter().filter_map(|link| link.lane.track);
        let far = zones.filter(|[a, b]| path.start > a + 0.01 && path.start < *b).map(|z| z[1] + 6.).fold(path.start, js::max);
        path.start = far;
    }
    paths.retain(|path| path.start < path.end);
    let mut paths = join(paths);
    for path in &mut paths {
        settle(&mut path.gates);
        path.source = path.gates.iter().position(|g| !matches!(g.watch, Watch::Rail(_)) && g.stop < path.start + 6. && g.clear > path.start - 2.);
    }
    paths
}
/// 차로 수가 바뀌면 지도의 길이 거기서 끊겨 차가 교차로 한가운데서 사라지고 새로 나타났다. 곧게 이어지는
/// 다음 차로가 있으면 하나로 잇는다. 한 차로에는 하나만 이어지고, 남는 차로는 그대로 끝난다.
fn join(mut paths: Vec<Path>) -> Vec<Path> {
    let cell = |p: &[f64; 3]| ((p[0] / 8.).floor() as i32, (p[2] / 8.).floor() as i32);
    let mut starts: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    let tips: Vec<_> = paths.iter().map(|p| (tip(&p.links[0].lane, false), tip(&p.links[p.links.len() - 1].lane, true))).collect();
    for (i, path) in paths.iter().enumerate() {
        // 건널목 너머에서 시작하도록 옮긴 길은 잇지 않는다.
        if path.start == path.links[0].start {
            starts.entry(cell(&tips[i].0.0)).or_default().push(i);
        }
    }
    let mut pairs: Vec<(f64, usize, usize, f64)> = vec![];
    for (i, (_, (p, d))) in tips.iter().enumerate() {
        let (u, v) = cell(p);
        for j in (u - 1..=u + 1).flat_map(|a| (v - 1..=v + 1).map(move |b| (a, b))).flat_map(|c| starts.get(&c).into_iter().flatten()) {
            let ((q, e), _) = &tips[*j];
            let (x, z) = (p[0] - q[0], p[2] - q[2]);
            let (along, aside) = (x * e[0] + z * e[1], z * e[0] - x * e[1]);
            if *j != i && d[0] * e[0] + d[1] * e[1] > 0.8 && js::abs(along) < 4. && js::abs(aside) < 4.2 && js::abs(p[1] - q[1]) < 1.2 {
                pairs.push((js::hypot(&[along, aside]), i, *j, aside));
            }
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    let (mut next, mut before) = (vec![None; paths.len()], vec![false; paths.len()]);
    // 고리가 되지 않게 이어진 길의 머리를 따라가 본다.
    let mut last: Vec<usize> = (0..paths.len()).collect();
    fn tail(last: &mut [usize], mut i: usize) -> usize {
        while last[i] != i {
            last[i] = last[last[i]];
            i = last[i];
        }
        i
    }
    for (_, i, j, aside) in pairs {
        if next[i].is_some() || before[j] || tail(&mut last, j) == i {
            continue;
        }
        (next[i], before[j]) = (Some((j, aside)), true);
        last[i] = j;
    }
    let mut parts: Vec<Option<Path>> = paths.drain(..).map(Some).collect();
    let mut out = vec![];
    for i in 0..parts.len() {
        if before[i] {
            continue;
        }
        let mut path = parts[i].take().unwrap();
        let mut at = i;
        while let Some((j, aside)) = next[at] {
            let part = parts[j].take().unwrap();
            let move_by = path.end - part.start;
            path.shifts.push((path.end, aside));
            path.links.extend(part.links.into_iter().map(|l| Link { start: l.start + move_by, end: l.end + move_by, ..l }));
            path.gates.extend(part.gates.into_iter().map(|g| Gate { stop: g.stop + move_by, clear: g.clear + move_by, ..g }));
            path.end = part.end + move_by;
            at = j;
        }
        out.push(path);
    }
    out
}
/// 정지선으로 다가가는 차 한 대.
struct Nose {
    /// 앞 범퍼의 자리.
    front: f64,
    v: f64,
    half: f64,
    stuck: f64,
    /// 앞 교차로에 꼬리가 남았는가.
    held: bool,
    /// 정지선 앞에 멈출 수 있는가.
    halt: bool,
    /// 길의 끝에서 옮겨 갈 자리와, 지금 거기에 들 수 있는가.
    leave: Option<(f64, bool)>,
}
/// 한 걸음 동안 길 위의 차가 함께 보는 것. `now`는 지난 걸음에서 본 교차로들이다.
struct Sight<'a> {
    time: f64,
    speed: f64,
    shut: &'a [bool],
    now: &'a [Busy],
}
impl Sight<'_> {
    fn free(&self, g: &Gate) -> bool {
        g.junction.is_none() || self.now[g.place].inside[1 - g.axis] == 0
    }
    /// `gates`의 첫 정지선 앞에 서야 하는가. `ahead`는 앞차의 자리, 빠르기, 반길이다.
    fn closed(&self, gates: &[Gate], car: &Nose, ahead: Option<(f64, f64, f64)>, rest: f64) -> bool {
        let &Self { time, speed, shut, now } = self;
        let &Nose { front, v, half, stuck, held, halt, leave } = car;
        let next = &gates[0];
        let d = next.stop - front;
        // 교차로가 바짝 이어지면 그 사이에 설 자리가 없다. 모두 지나갈 수 있을 때 첫 교차로에 들어간다.
        let mut end = next.clear;
        let mut chain = 0;
        while let Some(g) = gates.get(1 + chain).filter(|g| next.junction.is_some() && chain < 3 && g.stop < end + 2. * half + 0.5) {
            end = js::max(end, g.clear);
            chain += 1;
        }
        let need = end + 2. * half + 2.;
        // Clear the whole crosswalk before entering a blocked junction.
        let full = leave.is_some_and(|(at, open)| !open && at - half < need);
        let blocked = full || rest < need || ahead.is_some_and(|(s, v, half)| s - half < need && (v < 3. || matches!(next.watch, Watch::Rail(_))));
        // 두 교차로의 차가 서로 비켜 주기를 기다리면 아무도 못 나간다. 오래 갇히면 한쪽 축부터 빠져나간다.
        let patient = |g: &Gate| stuck < 10. + 15. * g.axis() as f64;
        let shuts = |g: &Gate, d: f64, after: f64| {
            let light = g.aspect(time + after, shut);
            let crossed = match g.watch {
                Watch::Road(Rule::Signal) => halt && d < 25. && !self.free(g) && patient(g),
                // 앞 교차로에 꼬리가 남은 차는 달려오는 차를 기다리느라 그 안에 서지 않는다.
                Watch::Road(Rule::Yield) => !self.free(g) && patient(g) || !held && now[g.place].coming[0],
                _ => false,
            };
            crossed || light == Aspect::Red || light == Aspect::Amber && halt && !held
        };
        // 두 신호의 축이 다르면 함께 초록인 때가 없다. 그때는 첫 신호만 본다.
        let signal = |g: &Gate| g.watch == Watch::Road(Rule::Signal);
        let apart = |g: &Gate| signal(g) && signal(next) && g.axis() != next.axis();
        let beyond = halt && gates[1..][..chain].iter().any(|g| {
            // 다음 정지선에 닿을 때의 신호로 정한다. 초록의 끝에 들어가면 첫 교차로 안에 서게 된다.
            let far = js::max(0., g.stop - front);
            let after = js::max(far / speed, (js::sqrt(v * v + 3. * far) - v) / 1.5);
            !apart(g) && (shuts(g, d, 0.) || shuts(g, d, after))
        });
        blocked || beyond || shuts(next, d, 0.)
    }
    /// 길이 교차로 안에서 시작하면 새 차도 그 정지선을 넘는 차와 같은 것을 본다. 전에는 신호만 보고 들어와, 앞차가
    /// 바로 뒤의 횡단보도에 선 동안 교차로 안에 갇혔다(4호선 화랑로와 동산로의 네거리).
    fn enters(&self, path: &Path, id: f64) -> bool {
        let Some(i) = path.source.filter(|i| path.gates[*i].junction.is_some()) else { return true };
        let half = body(path, id).3;
        let car = Nose { front: path.start + half, v: path.speed, half, stuck: 0., held: false, halt: true, leave: None };
        !self.closed(&path.gates[i..], &car, path.drivers.back().map(|d| (d.s, d.v, d.half)), path.rest)
    }
}
/// `now`는 지난 걸음에서 본 교차로들이고, 이번에 본 것은 `then`에 적는다.
/// `leave`는 이 길의 끝에서 옮겨 갈 자리다. `field`가 있으면 다른 길의 차도 본다.
fn advance(path: &mut Path, time: f64, dt: f64, shut: &[bool], now: &[Busy], then: &mut [Busy], born: &mut u64, leave: Option<(f64, bool)>, mut field: Option<(&mut Field, usize)>, eye: Option<[f64; 2]>) {
    let speed = path.speed;
    let sight = Sight { time, speed, shut, now };
    // Do not admit traffic onto a link that is already full.
    let room = path.drivers.back().is_none_or(|tail| tail.s - path.start > tail.half + 11.);
    let open = path.source.is_none_or(|i| {
        let g = &path.gates[i];
        g.aspect(time, shut) == Aspect::Green && sight.free(g) && (g.watch != Watch::Road(Rule::Yield) || !now[g.place].coming[0])
    });
    let id = js::floor(time / path.interval);
    // 이번에 들어오는 차는 `field`에 없다. 다음 걸음부터 다른 길의 차를 본다.
    let known = path.drivers.len();
    if time >= path.spawn && room && open && !path.seen[0] && sight.enters(path, id) {
        let next = car(path, id, path.start, born);
        path.drivers.push_back(next);
        path.spawn = time + path.interval;
    }
    let mut drivers = std::mem::take(&mut path.drivers);
    let Path { gates, turns, .. } = &*path;
    let mut ahead: Option<(f64, f64, f64)> = None;
    // 앞차들이 다음 정지선에 모두 멈추면 맨 뒤 범퍼가 놓일 자리.
    let mut rest = f64::INFINITY;
    for (k, driver) in drivers.iter_mut().enumerate() {
        let front = driver.s + driver.half;
        // The gates from here on are in front of the driver. A bend ends beyond the stop lines beside it.
        let past = driver.bend.filter(|b| !b.along).map_or(front, |b| js::max(front, b.to));
        let mut gate = gates.partition_point(|g| g.stop < past - 0.01);
        let passes = |g: &Gate| g.junction.is_none() && g.watch == Watch::Road(Rule::Signal) && g.stop < driver.skip;
        while gates.get(gate).is_some_and(passes) {
            gate += 1;
        }
        // 이미 지난 정지선 가운데 아직 비우지 못한 교차로.
        let mut held = false;
        for g in gates[..gate].iter().rev().take(3) {
            if g.junction.is_some() && driver.s - driver.half < g.clear {
                then[g.place].inside[g.axis] += 1;
                held = true;
            }
        }
        let gap = ahead.map_or(f64::INFINITY, |(s, _, half)| s - half - front - GAP);
        driver.stuck = if held && driver.v < 0.05 { driver.stuck + dt } else { 0. };
        let mut limit = f64::INFINITY;
        if let Some(next) = gates.get(gate) {
            let d = next.stop - front;
            // 지나가는 차가 남아 있으면 초록이어도 기다린다. 이미 달려오던 차는 멈출 수 있을 때만.
            // 빠르기는 앞 걸음의 값이라, 줄이던 차가 한 걸음 사이에 못 멈추는 차로 바뀌지 않게 그만큼 여유를 둔다.
            let halt = d + driver.v * 0.12 + 0.05 >= driver.v * driver.v / 7.6;
            let car = Nose { front, v: driver.v, half: driver.half, stuck: driver.stuck, held, halt, leave };
            if sight.closed(&gates[gate..], &car, ahead, rest) {
                limit = js::max(0., d);
            }
            if next.watch == Watch::Road(Rule::Major) && limit == f64::INFINITY && d < speed * 4.5 + 8. {
                then[next.place].coming[0] = true;
            }
        }
        let follow =
            ahead.map_or(f64::INFINITY, |(_, v, _)| js::min(js::max(0., gap) * 0.79, js::sqrt(js::max(0., js::pow(v, 2.) + 6.6 * gap))));
        // 길의 끝에서 자리를 기다리거나, 이어 갈 길이 없으면 선다.
        if let Some((at, open)) = leave.filter(|_| !path.on_track) {
            let end = if open { path.end - driver.s } else { at - driver.s };
            limit = js::min(limit, js::max(0., end));
        }
        // 돌기 앞에서 줄인다. 이미 빠른 차가 한 걸음에 느려지지 않는다.
        let mut slow = driver.bend.map_or(speed, |b| js::min(speed, b.speed));
        for turn in turns.iter().filter(|t| t.at >= driver.s && t.takes(driver, path.seen[1])) {
            slow = js::min(slow, js::sqrt(turn.speed * turn.speed + 4.4 * (turn.at - driver.s)));
        }
        let slow = js::max(slow, js::min(speed, driver.v - 3.3 * dt));
        // 건널목 위에서는 다른 차를 보느라 서지 않는다.
        let on_rails = gates.iter().any(|g| matches!(g.watch, Watch::Rail(_)) && g.stop < front && driver.s - driver.half < g.clear);
        let mut free = f64::INFINITY;
        if let Some((field, i)) = &field
            && k < known
            && !on_rails
        {
            let at = field.at(*i, k);
            if eye.is_some_and(|e| js::hypot(&[at.x - e[0], at.z - e[1]]) < SIGHT + 40.) {
                free = field.clear(path, *i, k, driver);
            }
        }
        driver.wait = wait(driver.wait, free < 0.5 && driver.v < 0.3, dt);
        if driver.wait >= 0. {
            limit = js::min(limit, free);
        }
        let target = js::min(js::min(slow, follow), js::sqrt(6.5 * limit));
        driver.v = js::min(target, driver.v + dt * if driver.half > 4. { 1.48 } else { 2.28 });
        driver.s += js::max(0., js::min(js::min(driver.v * dt, limit), gap));
        if driver.bend.is_some_and(|b| driver.s >= b.to) {
            driver.bend = None;
        }
        if let Some((field, i)) = &mut field
            && k < known
        {
            field.place(path, *i, k, driver);
        }
        rest = js::min(rest - GAP, front + limit) - 2. * driver.half;
        ahead = Some((driver.s, driver.v, driver.half));
    }
    path.rest = rest;
    while (!path.seen[1] || path.on_track) && drivers.front().is_some_and(|d| d.s >= path.end) {
        drivers.pop_front();
    }
    path.drivers = drivers;
}

/// One vehicle on the road.
#[derive(Clone, Copy)]
pub struct Visit<'a> {
    /// 이 차만의 번호. 앞차가 나가도 바뀌지 않는다.
    pub name: u64,
    pub lane: &'a TrafficLane,
    /// Share of the lane's length, in the direction of the map.
    pub t: f64,
    /// 차로 한가운데에서 오른쪽(지도 방향)으로 벗어난 거리.
    pub aside: f64,
    pub kind: RoadVehicle,
    /// 배달 오토바이. `kind`를 쓰지 않는다.
    pub bike: bool,
    pub seed: u32,
    pub braking: bool,
    pub route: Option<&'static str>,
    /// 다른 길로 돌아 드는 동안의 자리, 방향, 앞뒤 기울기. 그때는 `lane`과 `t`의 자리에 있지 않다.
    pub bend: Option<(crate::geom::Vector3, [f64; 2], f64)>,
}
pub struct RoadFlow {
    paths: Vec<Path>,
    boxes: Vec<Busy>,
    time: f64,
    born: u64,
    /// 카메라의 자리. 모르면 길의 끝에서 차가 나고 든다.
    eye: Option<[f64; 2]>,
    /// 길에 세워 둔 구급차들.
    still: Vec<Body>,
    field: Field,
}
impl Default for RoadFlow {
    fn default() -> Self {
        Self { paths: vec![], boxes: vec![], time: f64::NAN, born: 0, eye: None, still: vec![], field: Field::default() }
    }
}
impl RoadFlow {
    /// 카메라의 자리와 길에 세워 둔 차. 보이는 동안 차를 지우거나 새로 내지 않고, 서로 겹치지 않게 한다.
    pub fn look(&mut self, eye: [f64; 2], still: &[(crate::geom::Vector3, f64)]) {
        self.eye = Some(eye);
        self.still.clear();
        self.still.extend(still.iter().map(|(at, yaw)| Body::still(*at, *yaw)));
    }
    /// `lanes` are read only when the set of tiles changed or the clock
    /// jumped. `shut` tells which level crossings wait for a train.
    pub fn update(&mut self, lanes: &[Lane], time: f64, rebuild: bool, shut: &[bool]) {
        if !time.is_finite() {
            return;
        }
        let then = self.time;
        // Also true before the first update, when the time is NaN.
        let reset = then.is_nan() || time < then || time - then > 15.;
        if rebuild || reset {
            self.rebuild(lanes, time, reset, shut);
        }
        if !reset && time > then {
            let steps = ((time - then) * 10.).ceil();
            let dt = (time - then) / steps;
            for i in 1..=steps as usize {
                self.step(then + dt * i as f64, dt, shut, |_| true, true);
            }
        }
        self.time = time;
    }
    /// 고른 길의 차를 한 걸음 옮긴다.
    ///
    /// `shown`이 아니면 아직 그리지 않은 차를 미리 움직이는 것이라, 길의 끝에서 차가 나고 든다.
    fn step(&mut self, time: f64, dt: f64, shut: &[bool], chosen: impl Fn(usize) -> bool, shown: bool) {
        let eye = self.eye.filter(|_| shown);
        for path in &mut self.paths {
            let seen = |s: f64| eye.is_some_and(|e| {
                let at = path.spot(s).at;
                js::hypot(&[at.x - e[0], at.z - e[1]]) < SIGHT
            });
            path.seen = [seen(path.start), seen(path.end)];
        }
        if eye.is_some() {
            self.field.fill(&self.paths, &self.still);
        }
        let leaves: Vec<Option<(f64, bool)>> = self.paths.iter().map(|path| {
            if !path.seen[1] {
                return None;
            }
            // 이어 갈 길이 없는 끝에는 차를 들이지 않는다. 교차로 안에서 끝나는 길의 차가 가로지르는 길을 막는다.
            let Some(turn) = path.turns.iter().find(|t| t.end) else { return Some((path.end - 0.5, false)) };
            let half = path.drivers.front().map_or(2.7, |d| d.half);
            Some((turn.waits(half), self.paths[turn.path].room(turn, half)))
        }).collect();
        let mut next = vec![Busy::default(); self.boxes.len()];
        for (i, path) in self.paths.iter_mut().enumerate().filter(|(i, _)| chosen(*i)) {
            let field = eye.map(|_| (&mut self.field, i));
            advance(path, time, dt, shut, &self.boxes, &mut next, &mut self.born, leaves[i], field, eye);
        }
        self.boxes = next;
        if eye.is_some() {
            self.hand_over();
        }
    }
    /// 돌 자리에 닿은 차를 다른 길로 옮긴다.
    fn hand_over(&mut self) {
        for i in 0..self.paths.len() {
            let mut k = 0;
            while k < self.paths[i].drivers.len() && !self.paths[i].turns.is_empty() {
                let path = &self.paths[i];
                let d = path.drivers[k];
                let due = |t: &&Turn| {
                    let from = t.waits(d.half);
                    let there = if t.end { k == 0 && d.s >= from - 0.05 } else { (from..from + 3.).contains(&d.s) };
                    // 빨간불에 선 차는 정지선을 넘은 뒤에 돈다.
                    let held = path.gates.iter().any(|g| g.stop >= d.s + d.half - 0.01 && g.stop < t.at + 12.);
                    there && !(t.radius.is_some() && held) && t.takes(&d, path.seen[1]) && self.paths[t.path].room(t, d.half)
                };
                let Some(turn) = path.turns.iter().find(due).copied().filter(|_| d.bend.is_none()) else {
                    k += 1;
                    continue;
                };
                let bend = self.paths[turn.path].bend(path.spot(d.s), &turn);
                self.paths[i].drivers.remove(k);
                let to = &mut self.paths[turn.path];
                let at = to.drivers.partition_point(|o| o.s > bend.from());
                to.drivers.insert(at, Driver { s: bend.from(), bend: Some(bend), skip: if bend.along { f64::NEG_INFINITY } else { bend.to + 14. }, stuck: 0., ..d });
            }
        }
    }
    fn rebuild(&mut self, lanes: &[Lane], time: f64, reset: bool, shut: &[bool]) {
        let before = std::mem::replace(&mut self.paths, routes(lanes));
        let mut places: HashMap<u64, usize> = HashMap::new();
        for gate in self.paths.iter_mut().flat_map(|p| &mut p.gates) {
            if let Some(id) = gate.junction {
                let n = places.len();
                gate.place = *places.entry(id).or_insert(n);
            }
        }
        self.boxes = vec![Busy::default(); places.len()];
        if self.eye.is_some() {
            let found = turns(&self.paths);
            for (path, list) in self.paths.iter_mut().zip(found) {
                path.turns = list;
                let last = &path.links[path.links.len() - 1];
                let end = start(&last.lane) + last.lane.length;
                path.on_track = last.lane.track.is_some_and(|[a, b]| end > a && end < b);
            }
        }
        // 남은 토막 위의 차는 그대로 둔다. 길이 이어지거나 끊겨 거리의 기준이 바뀌어도 토막 안의 자리는 같다.
        let mut kept: HashMap<*const TrafficLane, (usize, f64)> = HashMap::new();
        for (i, path) in self.paths.iter().enumerate() {
            kept.extend(path.links.iter().map(|link| (Arc::as_ptr(&link.lane), (i, link.start))));
        }
        let mut old = vec![false; self.paths.len()];
        for section in before.iter().filter(|_| !reset) {
            for link in &section.links {
                if let Some((i, _)) = kept.get(&Arc::as_ptr(&link.lane)) {
                    old[*i] = true;
                    self.paths[*i].spawn = js::max(self.paths[*i].spawn, section.spawn);
                }
            }
            for driver in &section.drivers {
                // 돌아 드는 차는 오를 자리의 토막을 따라간다.
                let on = driver.bend.map_or(driver.s, |b| b.to);
                let Some(link) = section.links.iter().rfind(|link| link.start <= on) else { continue };
                let Some((i, start)) = kept.get(&Arc::as_ptr(&link.lane)) else { continue };
                let path = &mut self.paths[*i];
                let by = start - link.start;
                let bend = driver.bend.map(|b| Bend { to: b.to + by, ..b });
                let s = driver.s + by;
                if (s >= path.start || bend.is_some()) && s <= path.end {
                    path.drivers.push_back(Driver { s, bend, skip: driver.skip + by, ..*driver });
                }
            }
        }
        for (path, old) in self.paths.iter_mut().zip(&old) {
            let lane = path.links[0].lane.clone();
            let free = path.gates.iter().all(|g| g.watch != Watch::Road(Rule::Signal));
            path.interval = if free { lane.spacing / path.speed } else { 8.1 + lane.lane * 0.27 };
            if path.reserved() {
                path.interval *= HEADWAY;
            }
            if *old {
                js::sort_by(path.drivers.make_contiguous(), |a, b| b.s - a.s);
                continue;
            }
            let warm = if path.gates.is_empty() { 0. } else { WARM };
            let spacing = path.interval * path.speed;
            let offset = ((lane.phase + (time - warm) * path.speed) % spacing + spacing) % spacing;
            let mut s = path.start + offset;
            while s < path.end {
                let next = car(path, js::round((s - time * path.speed) / spacing), s, &mut self.born);
                // 교차로 안에서 시작하는 차는 두지 않는다.
                if !path.gates.iter().any(|g| g.junction.is_some() && s + next.half > g.stop && s - next.half < g.clear) {
                    path.drivers.push_front(next);
                }
                s += spacing;
            }
            path.spawn = time - warm + path.interval - offset / path.speed;
        }
        // 새 길의 차는 신호에 맞춰 줄을 설 때까지 함께 미리 움직인다.
        let fresh: Vec<bool> = self.paths.iter().zip(&old).map(|(p, old)| !old && !p.gates.is_empty()).collect();
        if fresh.contains(&true) {
            for step in 0..(WARM * 4.) as usize {
                self.step(time - WARM + step as f64 * 0.25, 0.25, shut, |i| fresh[i], false);
            }
        }
        // 아직 그리지 않은 새 차 가운데 다른 차와 겹친 것은 두지 않는다.
        if self.eye.is_some() {
            let new: Vec<_> = self.paths.iter_mut().zip(&old).map(|(p, old)| if *old { VecDeque::new() } else { std::mem::take(&mut p.drivers) }).collect();
            self.field.fill(&self.paths, &self.still);
            for (i, list) in new.into_iter().enumerate() {
                for d in list {
                    if self.field.settle(&self.paths[i], i, &d) {
                        self.paths[i].drivers.push_back(d);
                    }
                }
            }
        }
    }
    pub fn vehicles(&self) -> impl Iterator<Item = Visit<'_>> {
        self.paths.iter().flat_map(|path| {
            let mut i = path.links.len() - 1;
            path.drivers.iter().map(move |car| {
                while i > 0 && path.links[i].start > car.s {
                    i -= 1;
                }
                let Link { lane, start, .. } = &path.links[i];
                let t = js::max(0., js::min(1., (car.s - start) / lane.length));
                Visit {
                    name: car.name,
                    lane,
                    t: if lane.sign > 0. { t } else { 1. - t },
                    aside: path.aside(car.s) * lane.sign,
                    kind: car.kind,
                    bike: car.bike,
                    seed: car.seed,
                    braking: car.v < car.bend.map_or(path.speed, |b| js::min(path.speed, b.speed)) * 0.64,
                    route: car.route,
                    bend: car.bend.map(|b| {
                        let turns::Spot { at, dir } = b.spot(car.s);
                        (at, dir, b.pitch())
                    }),
                }
            })
        })
    }
    /// 교차로 한가운데 서 있는 차: 교차로의 이름과 빠르기. 시험이 본다.
    pub fn inside(&self) -> impl Iterator<Item = (u64, usize, f64, f64)> + '_ {
        self.paths.iter().flat_map(|path| {
            path.drivers.iter().flat_map(move |d| {
                let held = path.gates.iter().filter(move |g| d.s + d.half > g.stop + 0.5 && d.s - d.half < g.clear);
                held.filter_map(move |g| Some((g.junction?, g.axis, d.v, d.s)))
            })
        })
    }
}
/// 신호 한 바퀴의 절반쯤.
const WARM: f64 = 41.;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::road_traffic::{RoadSpan, lanes};

    #[test]
    fn only_buses_drive_in_a_reserved_lane() {
        let span = RoadSpan { x: 0., z: 0., dx: 1., dz: 0., length: 900., a: 0., b: 0., width: 13.62, forward: 4., back: 0., freeway: false, salt: 5., offset: 0., entry: 0., exit: 0. };
        let mut road = lanes(&span);
        road[3].reserved = true;
        let road: Vec<Lane> = road.into_iter().map(Arc::new).collect();
        let mut flow = RoadFlow::default();
        let (mut buses, mut others) = (0, 0);
        for step in 0..600 {
            flow.update(&road, 100. + f64::from(step), step == 0, &[]);
            for v in flow.vehicles() {
                let bus = matches!(v.kind, RoadVehicle::Blue | RoadVehicle::Green) && !v.bike;
                assert!(bus || !v.lane.reserved, "{:?}", v.kind);
                (buses, others) = (buses + usize::from(v.lane.reserved), others + usize::from(!v.lane.reserved));
            }
        }
        // 비지 않되 다른 차로보다 드물다.
        assert!(buses > 600 && buses * 6 < others, "{buses} {others}");
    }

    /// 교차로 안에서 시작하는 길의 새 차는, 앞차가 바로 뒤의 횡단보도에 선 동안 교차로에 들어오지 않는다.
    #[test]
    fn nobody_sets_out_into_a_junction_without_room_behind_it() {
        for salt in 0..7 {
            let span = RoadSpan { x: 0., z: 0., dx: 1., dz: 0., length: 260., a: 0., b: 0., width: 3.5, forward: 1., back: 0., freeway: false, salt: f64::from(salt), offset: 0., entry: 0., exit: 0. };
            let mut road = lanes(&span);
            // 두 신호의 축이 달라, 교차로를 나온 차는 늘 횡단보도에서 기다린다.
            road[0].gates = vec![
                LaneGate { stop: -6., clear: 20., rule: Rule::Signal, axis: 1, junction: Some(1), site: None },
                LaneGate { stop: 28., clear: 35., rule: Rule::Signal, axis: 0, junction: None, site: None },
            ];
            let road: Vec<Lane> = road.into_iter().map(Arc::new).collect();
            let mut flow = RoadFlow::default();
            let (mut still, mut longest, mut through) = (0, 0, 0);
            for step in 0..4 * CYCLE as usize * 10 {
                flow.update(&road, 100. + step as f64 * 0.1, step == 0, &[]);
                still = if flow.inside().any(|(_, _, v, _)| v < 0.05) { still + 1 } else { 0 };
                longest = longest.max(still);
                through += usize::from(flow.vehicles().any(|v| v.t * 260. > 60.));
            }
            assert!(longest < 20 && through > 60, "{salt} {longest} {through}");
        }
    }

    /// 큰길에 부딪쳐 끝나는 길의 차는 보이는 동안 없어지지 않고 큰길로 돌아 나가며, 그 길로는 큰길의 차가 돌아 든다.
    #[test]
    fn cars_turn_off_where_their_road_ends() {
        // 횡단보도가 있는 정지선과 없는 정지선, 큰길이 양방향인 곳과 왼쪽으로만 나갈 수 있는 곳.
        for (stop, both) in [(8., true), (1.6, true), (8., false), (1.6, false)] {
            turn_off(stop, both);
        }
    }
    fn turn_off(stop: f64, both: bool) {
        use crate::scene::road_traffic::{VehicleGrid, vehicle_pose};
        let span = |x: f64, z: f64, dx: f64, dz: f64, length: f64, salt: f64| RoadSpan { x, z, dx, dz, length, a: 0., b: 0., width: 6.5, forward: 1., back: 1., freeway: false, salt, offset: 0., entry: 0., exit: 0. };
        let mut side = lanes(&span(-900., 0., 1., 0., 900., 5.));
        side[0].gates = vec![LaneGate { stop: 896.75 - stop, clear: 903., rule: Rule::Signal, axis: 1, junction: Some(1), site: None }];
        let mut main = lanes(&RoadSpan { forward: f64::from(u8::from(both)), ..span(0., -900., 0., 1., 1800., 6.) });
        for lane in &mut main {
            let sign = lane.sign;
            lane.gates = vec![LaneGate { stop: 900. - (3.25 + stop) * sign, clear: 900. + 4. * sign, rule: Rule::Signal, axis: 0, junction: Some(1), site: None }];
        }
        let road: Vec<Lane> = side.into_iter().chain(main).map(Arc::new).collect();
        let mut flow = RoadFlow::default();
        let mut last: HashMap<u64, ([f64; 2], f64)> = HashMap::new();
        let (mut out, mut back, mut over, mut cars) = (0, 0, 0, 0);
        let mut still: HashMap<u64, usize> = HashMap::new();
        for step in 0..6 * CYCLE as usize * 10 {
            flow.look([-20., 10.], &[]);
            flow.update(&road, 100. + step as f64 * 0.1, step == 0, &[]);
            let mut grid = VehicleGrid::default();
            let mut now = HashMap::new();
            for v in flow.vehicles() {
                let (p, _, yaw) = vehicle_pose(&v);
                now.insert(v.name, ([p.x, p.z], v.lane.salt));
                cars += 1;
                over += usize::from(!v.bike && !grid.claim(p, js::sin(yaw), js::cos(yaw), v.kind));
            }
            let far = |p: &[f64; 2]| js::hypot(&[p[0] + 20., p[1] - 10.]) > SIGHT - 5.;
            for (name, (p, salt)) in &last {
                match now.get(name) {
                    Some((q, to)) => {
                        assert!(js::hypot(&[p[0] - q[0], p[1] - q[1]]) < 2.5, "{step}: {p:?} {q:?}");
                        out += usize::from(*salt == 5. && *to == 6.);
                        let n = still.entry(*name).or_default();
                        *n = if js::hypot(&[p[0] - q[0], p[1] - q[1]]) < 0.01 { *n + 1 } else { 0 };
                        assert!(*n < 1000, "{stop} {both} {step}: {p:?}에서 100초를 섬");
                        back += usize::from(*salt == 6. && *to == 5.);
                    }
                    None => assert!(far(p), "{step}: {p:?}에서 없어짐"),
                }
            }
            assert!(step == 0 || now.iter().all(|(name, (p, _))| last.contains_key(name) || far(p)), "{step}: 새로 생김");
            last = now;
        }
        println!("정지선 {stop} m, 양방향 {both}: 나간 차 {out}, 들어온 차 {back}, 겹친 차 {over} / {cars}");
        assert!(out > 10 && (back > 5 || !both) && over * 200 < cars, "{stop} {both}: {out} {back} {over} {cars}");
    }
    #[test]
    fn nobody_waits_between_two_close_junctions() {
        for (salt, second) in (0..7).flat_map(|i| [113., 114., 118.].map(|at| (f64::from(i), at))) {
            wait(salt, second);
        }
    }
    fn wait(salt: f64, second: f64) {
        let span = RoadSpan { x: 0., z: 0., dx: 1., dz: 0., length: 260., a: 0., b: 0., width: 3.5, forward: 1., back: 0., freeway: false, salt, offset: 0., entry: 0., exit: 0. };
        let gate = |stop: f64, rule: Rule, id: u64| LaneGate { stop, clear: stop + 12., rule, axis: 0, junction: Some(id), site: None };
        let mut road = lanes(&span);
        assert_eq!(road.len(), 1);
        road[0].gates = vec![gate(100., Rule::Major, 1), gate(second, Rule::Signal, 2)];
        let road: Vec<Lane> = road.into_iter().map(Arc::new).collect();
        let mut flow = RoadFlow::default();
        let (mut still, mut longest, mut through, mut waited) = (0, 0, 0, 0);
        for step in 0..4 * CYCLE as usize * 10 {
            flow.update(&road, 100. + step as f64 * 0.1, step == 0, &[]);
            still = if flow.inside().any(|(id, _, v, _)| id == 1 && v < 0.05) { still + 1 } else { 0 };
            longest = longest.max(still);
            through += usize::from(flow.vehicles().any(|v| v.t * 260. > 140.));
            waited += usize::from(flow.vehicles().any(|v| (85. ..100.).contains(&(v.t * 260.)) && v.braking));
        }
        assert!(longest < 20, "{salt} {second} {longest}");
        // 길이 막히지도, 신호를 지나치지도 않는다.
        assert!(through > 300 && waited > 300, "{salt} {second} {through} {waited}");
    }
}
