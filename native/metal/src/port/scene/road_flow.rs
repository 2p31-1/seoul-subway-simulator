//! `src/scene/road-flow.ts`.
use super::bus_routes::get_bus_route;
use super::road_models::RoadVehicle;
use super::road_traffic::{LaneGate, Rule, TrafficLane};
use super::street_signals::SignalSite;
use crate::geom::Vector3;
use crate::js;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
mod turns;
use turns::{Bend, Body, Field, LOCKED, SIGHT, SLIP, Turn, first, turns, wait};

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
    /// 양보하는 정지선이나 길의 끝에서 자리를 기다린 시간.
    idle: f64,
    /// 서로 앞을 막고 선 차와 그 시간.
    lock: Option<(u64, f64)>,
    /// 그렇게 선 뒤 보지 않고 비켜 가는 차와 남은 시간.
    past: Option<(u64, f64)>,
    /// 지난 걸음에서 본, 앞이 멈추면 이 차의 뒤 범퍼가 놓일 자리. 이 뒤에 설 차가 본다.
    rear: f64,
    /// 정지선에서 자리나 가로지르는 차 때문에 선 시간. 빨간불은 세지 않는다.
    starved: f64,
    /// 그 가운데 자리만 나면 가는 차에게 비어야 할 데까지. 아니면 무한대다.
    need: f64,
    /// 오래 기다려 큰길의 차가 들여보낸 차. 교차로를 비울 때까지 그렇다.
    let_in: bool,
    /// 길이 새로 이어지거나 끊길 때 있던 자리에 남으려고 차로에서 벗어난 만큼(지도의 X와 Z)과 그때의 거리.
    drift: Option<([f64; 2], f64)>,
}
impl Driver {
    /// `s`까지 가는 동안 아직 남은 벗어남. 이음을 지날 때처럼 달린 만큼만 차로로 돌아가고, 서 있으면 그대로다.
    fn drift(&self, s: f64) -> [f64; 2] {
        let Some((gap, from)) = self.drift else { return [0.; 2] };
        let k = js::max(0., s - from) / ease_over(gap);
        let left = if k < 1. { 1. - k * k * (3. - 2. * k) } else { 0. };
        gap.map(|g| g * left)
    }
}
/// 이만큼 벗어난 차가 차로로 돌아가는 거리.
fn ease_over(gap: [f64; 2]) -> f64 {
    js::max(EASE[0], js::min(EASE[1], js::hypot(&gap) * 7.))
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
    /// 양보하는 길의 차가 오래 기다려, 큰길의 차가 한 번 들여보낸다.
    begged: bool,
}
/// A lane of one street tile. The same lane stays the same `Arc` for as long
/// as its tile is kept.
pub type Lane = Arc<TrafficLane>;
/// 지도에서 같은 차로의 같은 토막이면 같다. 버린 조각을 다시 받으면 `Arc`는 달라진다.
fn mark(lane: &TrafficLane) -> [u64; 6] {
    [lane.salt, lane.lane, lane.sign, lane.offset, lane.x, lane.z].map(f64::to_bits)
}
struct Link {
    lane: Lane,
    start: f64,
    end: f64,
}
struct Path {
    links: Vec<Link>,
    gates: Vec<Gate>,
    /// 토막이 어긋나게 이어진 자리마다 그 자리, 새 토막으로 옮겨 가는 거리, 지도에서 어긋난 만큼.
    shifts: Vec<(f64, f64, [f64; 2])>,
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
    /// 끝에서 갈 데가 없다. 보이는 곳이면 차를 들이지 않는다.
    dead: bool,
    /// 첫머리와 끝이 보이는가. 보이는 곳에서는 차가 새로 나거나 없어지지 않는다.
    seen: [bool; 2],
    /// 건널목의 선로 위나 그 바로 뒤에서 끝난다. 차를 들이지 않고, 이미 든 차는 그 위에 세우지 않는다. 그 차가 다 빠진 뒤에
    /// 끝이 보이도록 `seen`의 끝은 `FLUSH`만큼 먼저 본다.
    on_track: bool,
    /// 합칠 차가 옆 차로에 틈이 없어 선 시간. 교차로 안에서 자리를 기다린 시간도 여기에 센다.
    asks: f64,
    /// 그런 차를 들이려고 이 길의 차가 앞을 비우고 기다릴 자리들. 두 차가 떨어진 두 자리에서 청하면 둘이다.
    holds: Vec<f64>,
}
impl Path {
    /// 앞 범퍼가 `front`에 있는 차가 처음 만날, 비울 자리. 없으면 무한대다. 길마다 맨 뒤의 자리 하나만 적던 때에는, 뒤에서
    /// 다른 차가 청하는 동안 앞자리가 지워졌다. 그사이 줄이 그 자리를 채워 앞의 차가 200초 넘게 서 있었다
    /// (경원선 옆 서빙고로 x 1067, z 5082).
    fn hold(&self, front: f64) -> f64 {
        self.holds.iter().copied().filter(|hold| hold - front > -0.05).fold(f64::INFINITY, js::min)
    }
    /// 이 거리가 드는 토막. 길의 밖이면 가까운 끝이다.
    fn link(&self, s: f64) -> &Link {
        &self.links[self.links.partition_point(|l| l.start <= s).max(1) - 1]
    }
    /// 이은 자리에서 앞 토막의 끝에 있던 만큼 벗어났다가 새 토막의 차로로 옮겨 간다. 지도의 X와 Z다.
    fn aside(&self, s: f64) -> [f64; 2] {
        let past = self.shifts.partition_point(|shift| shift.0 <= s);
        let mut out = [0.; 2];
        for (at, reach, [x, z]) in self.shifts[..past].iter().rev().take_while(|shift| s - shift.0 < EASE[1]) {
            let k = (s - at) / reach;
            if k < 1. {
                let left = 1. - k * k * (3. - 2. * k);
                out = [out[0] + x * left, out[1] + z * left];
            }
        }
        out
    }
    /// 토막의 이음마다 앞 토막의 차로와 새 토막의 차로가 어긋난 만큼을 적는다. 한 도로 안에서 폭만 바뀌어도 어긋난다.
    fn level_joints(&mut self) {
        let at = |link: &Link, s: f64| {
            let t = (s - link.start) / link.lane.length;
            super::road_traffic::lane_position(&link.lane, if link.lane.sign > 0. { t } else { 1. - t })
        };
        for pair in self.links.windows(2) {
            let s = pair[1].start;
            let (p, q) = (at(&pair[0], s), at(&pair[1], s));
            let gap = [p.x - q.x, p.z - q.z];
            if js::hypot(&gap) > 0.02 {
                self.shifts.push((s, ease_over(gap), gap));
            }
        }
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
    let mut vehicle = Driver { name: *born, s, stuck: 0., v: path.speed, half, kind, bike, seed, route: None, bend: None, skip: f64::NEG_INFINITY, wait: 0., idle: 0., lock: None, past: None, drift: None, rear: f64::INFINITY, starved: 0., need: f64::INFINITY, let_in: false };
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

/// 어긋난 이음을 지나 새 차로로 옮겨 가는 거리(m)의 가장 짧은 것과 긴 것. 그사이에서는 어긋난 만큼의 일곱 배다(어림).
const EASE: [f64; 2] = [22., 45.];
/// 토막 사이가 벌어졌으면 앞 토막을 곧게 늘여 간다. `join`이 잇는 틈보다 조금 길다.
const OVER: f64 = 5.;
/// 양보하는 차가 이만큼 기다리면 큰길의 차가 들여보내고, 그래도 못 들어가면 처음부터 다시 센다(초, 어림).
const BEG: [f64; 2] = [15., 27.];
/// 길의 끝에서 이만큼 기다린 차는 가로지르는 차의 틈을 더 보지 않고 돈다(초, 어림).
const BOLD: f64 = 20.;
/// 돌 자리의 이만큼 앞(m)부터 가로지르는 차를 보고, 기다린 시간도 센다.
const NEAR: f64 = 1.;
/// 옆 차로에 합치거나 교차로 안에서 자리를 기다리는 차가 이만큼 서면 그 길의 차가 한 대 앞을 비운다(초, 어림). 합치는 데에
/// 5초를 두었더니 문산의 세 차로가 두 차로가 되는 곳에서 한 대에 20초쯤 걸려 줄이 신호 한 바퀴를 넘겨 섰다.
const SOON: f64 = 0.5;
/// 이 앞 차가 다음 정지선에서 멈출 때의 간격.
const GAP: f64 = 1.86;

/// 가는 방향의 끝점: x, 높이, z와 방향.
fn tip(lane: &TrafficLane, last: bool) -> ([f64; 3], [f64; 2]) {
    let p = super::road_traffic::lane_position(lane, if last == (lane.sign > 0.) { 1. } else { 0. });
    ([p.x, p.y, p.z], [lane.dx * lane.sign, lane.dz * lane.sign])
}
/// 이은 길의 거리로 옮긴 건널목마다의 앞뒤 정지선. 여러 토막이 같은 건널목을 적었으면 모두 감싼다.
fn rails(path: &Path) -> Vec<(usize, [f64; 2])> {
    let mut out: Vec<(usize, [f64; 2])> = vec![];
    for link in &path.links {
        let Some((site, zone)) = link.lane.track else { continue };
        let [a, b] = zone.map(|s| s + link.start - start(&link.lane));
        match out.iter_mut().find(|z| z.0 == site) {
            Some((_, z)) => *z = [js::min(z[0], a), js::max(z[1], b)],
            None => out.push((site, [a, b])),
        }
    }
    out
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
                    dead: false,
                    seen: [false; 2],
                    on_track: false,
                    asks: 0.,
                    holds: vec![],
                });
            }
            let path = paths.last_mut().unwrap();
            path.links.push(Link { lane: (*lane).clone(), start: s, end });
            path.end = end;
            path.gates.extend(gates_of(lane, s));
        }
    }
    let mut paths = join(paths);
    for path in &mut paths {
        path.level_joints();
        let zones = rails(path);
        // 정지선이 이은 자리의 앞이나 뒤로 밀려 어느 토막에도 적히지 않은 건널목.
        for &(site, [a, b]) in &zones {
            // 나란한 두 건널목을 토막마다 달리 적었어도 앞의 건널목 안에는 정지선을 두지 않는다.
            let apart = |g: &Gate| !matches!(g.watch, Watch::Rail(_)) || g.clear <= a || g.stop >= b;
            if a >= path.start && a < path.end && path.gates.iter().all(apart) {
                path.gates.push(Gate { stop: a, clear: b, axis: 0, watch: Watch::Rail(site), junction: None, place: 0, site: None });
            }
        }
        // Where the road changes its lanes on a level crossing, a new lane that
        // continues no other has no stop line behind it. Let its cars set out
        // from the far side.
        path.start = zones.iter().filter(|(_, [a, b])| path.start > a + 0.01 && path.start < *b).map(|(_, z)| z[1] + 6.).fold(path.start, js::max);
    }
    paths.retain(|path| path.start < path.end);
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
    for (i, tip) in tips.iter().enumerate() {
        starts.entry(cell(&tip.0.0)).or_default().push(i);
    }
    let mut pairs: Vec<(f64, usize, usize, f64)> = vec![];
    for (i, (_, (p, d))) in tips.iter().enumerate() {
        let (u, v) = cell(p);
        for j in (u - 1..=u + 1).flat_map(|a| (v - 1..=v + 1).map(move |b| (a, b))).flat_map(|c| starts.get(&c).into_iter().flatten()) {
            let ((q, e), _) = &tips[*j];
            let (x, z) = (p[0] - q[0], p[2] - q[2]);
            let (along, aside) = (x * e[0] + z * e[1], z * e[0] - x * e[1]);
            if *j != i && d[0] * e[0] + d[1] * e[1] > 0.8 && js::abs(along) < 4. && js::abs(aside) < 4.2 && js::abs(p[1] - q[1]) < 1.2 {
                pairs.push((js::hypot(&[along, aside]), i, *j, along));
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
    for (_, i, j, along) in pairs {
        if next[i].is_some() || before[j] || tail(&mut last, j) == i {
            continue;
        }
        (next[i], before[j]) = (Some((j, along)), true);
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
        while let Some((j, along)) = next[at] {
            let part = parts[j].take().unwrap();
            // 두 토막이 겹치거나 벌어진 만큼도 거리로 센다. 그러지 않으면 차가 이음에서 그만큼 뛴다.
            let along = js::min(along, path.links[path.links.len() - 1].lane.length - 0.5);
            let move_by = path.end - along - part.start;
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
    /// 앞 교차로나 건널목에 꼬리가 남았는가.
    held: bool,
    /// 다음 정지선이 아직 비우지 못한 교차로 안에 있는가.
    nested: bool,
    /// 정지선 앞에 멈출 수 있는가.
    halt: bool,
    /// 길의 끝에서 옮겨 갈 자리와, 지금 거기에 들 수 있는가.
    leave: Option<(f64, bool)>,
}
/// 첫 교차로와 그 뒤에 바짝 이어진 것들을 모두 비우는 자리와, 이어진 것의 수.
fn reach(gates: &[Gate], half: f64) -> (f64, usize) {
    let (mut end, mut chain) = (gates[0].clear, 0);
    while let Some(g) = gates.get(1 + chain).filter(|g| chain < 3 && g.stop < end + 2. * half + 0.5) {
        end = js::max(end, g.clear);
        chain += 1;
    }
    (end, chain)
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
        let &Nose { front, v, half, stuck, held, nested, halt, leave } = car;
        let next = &gates[0];
        let d = next.stop - front;
        // 교차로가 바짝 이어지면 그 사이에 설 자리가 없다. 모두 지나갈 수 있을 때 첫 교차로에 들어간다.
        // 건널목 바로 뒤의 신호에 걸리면 선로 위에 서게 되므로 건널목도 같다.
        let tight = next.junction.is_some() || matches!(next.watch, Watch::Rail(_));
        let (end, chain) = if tight { reach(gates, half) } else { (next.clear, 0) };
        let need = end + 2. * half + 2.;
        // Clear the whole crosswalk before entering a blocked junction.
        let full = leave.is_some_and(|(at, open)| !open && at - half < need);
        let blocked = full || rest < need || ahead.is_some_and(|(s, v, half)| s - half < need && (v < 3. || matches!(next.watch, Watch::Rail(_))));
        // 비스듬한 길들이 만나는 곳에서는 두 교차로가 겹쳐, 뒤의 정지선이 앞 교차로 안에 놓인다. 거기서 신호를 기다리면
        // 앞 교차로를 막으므로 가로지르는 차만 잠시 보내고 비운다(4호선 옆 x 612, z 7355의 네거리). 3초는 어림이다.
        if nested && !matches!(next.watch, Watch::Rail(_)) {
            return blocked || stuck < 3. && !self.free(next);
        }
        // 두 교차로의 차가 서로 비켜 주기를 기다리면 아무도 못 나간다. 오래 갇히면 한쪽 축부터 빠져나간다.
        let patient = |g: &Gate| stuck < 10. + 15. * g.axis() as f64;
        let shuts = |g: &Gate, d: f64, after: f64| {
            let light = g.aspect(time + after, shut);
            let crossed = match g.watch {
                Watch::Road(Rule::Signal) => halt && d < 25. && !self.free(g) && patient(g),
                // 앞 교차로에 꼬리가 남은 차는 달려오는 차를 기다리느라 그 안에 서지 않는다.
                Watch::Road(Rule::Yield) => !self.free(g) && patient(g) || !held && now[g.place].coming[0],
                Watch::Road(Rule::Major) => halt && now[g.place].begged,
                Watch::Rail(_) => false,
            };
            crossed || light == Aspect::Red || light == Aspect::Amber && halt && !held
        };
        // 두 신호의 축이 다르면 함께 초록인 때가 없다. 그때는 첫 신호만 본다. 건널목 뒤에 이어진 신호들도 같다.
        let signal = |g: &Gate| g.watch == Watch::Road(Rule::Signal);
        let first = gates[..=chain].iter().find(|g| signal(g)).map(|g| g.axis());
        let apart = |g: &Gate| signal(g) && first.is_some_and(|axis| axis != g.axis());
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
        let car = Nose { front: path.start + half, v: path.speed, half, stuck: 0., held: false, nested: false, halt: true, leave: None };
        !self.closed(&path.gates[i..], &car, path.drivers.back().map(|d| (d.s, d.v, d.half)), path.rest)
    }
}
/// `now`는 지난 걸음에서 본 교차로들이고, 이번에 본 것은 `then`에 적는다.
/// `leave`는 이 길의 끝에서 옮겨 갈 자리다. `field`가 있으면 다른 길의 차도 본다. `closed_off`이면 새 차를 들이지 않는다.
fn advance(path: &mut Path, time: f64, dt: f64, shut: &[bool], now: &[Busy], then: &mut [Busy], born: &mut u64, leave: Option<(f64, bool)>, mut field: Option<(&mut Field, usize)>, eye: Option<[f64; 2]>, closed_off: bool) {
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
    if time >= path.spawn && room && open && !path.seen[0] && !closed_off && sight.enters(path, id) {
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
        let hold = path.hold(front);
        // The gates from here on are in front of the driver. A bend ends beyond the stop lines beside it.
        let past = driver.bend.filter(|b| !b.along).map_or(front, |b| js::max(front, b.to));
        let mut gate = gates.partition_point(|g| g.stop < past - 0.01);
        let passes = |g: &Gate| g.junction.is_none() && g.watch == Watch::Road(Rule::Signal) && g.stop < driver.skip;
        while gates.get(gate).is_some_and(passes) {
            gate += 1;
        }
        // 이미 지난 정지선 가운데 아직 비우지 못한 교차로.
        let (mut held, mut nested) = (false, false);
        for g in gates[..gate].iter().rev().take(3) {
            if g.junction.is_some() && driver.s - driver.half < g.clear {
                then[g.place].inside[g.axis] += 1;
                held = true;
                // 교차로 바로 뒤의 횡단보도도 같다. 거기서 빨간불을 기다리던 차가 교차로 안에 한 바퀴를 서서 가로지르는 길을
                // 모두 막았다(2호선 옆 x 8214, z 2894). 같은 교차로의 다음 구간도 그렇다. 다른 교차로의 정지선에서는 꼬리가 조금
                // 남았다고 빨간불을 지나지 않는다.
                let own = |next: &Gate| next.junction.is_none() || next.junction == g.junction;
                let tail = |next: &Gate| if own(next) { 2. * driver.half } else { 0. };
                nested |= gates.get(gate).is_some_and(|next| matches!(next.watch, Watch::Road(_)) && next.stop < g.clear + tail(next));
            }
        }
        // 건널목 위에서는 다른 차를 보느라 서지 않는다.
        let on_rails = gates.iter().any(|g| matches!(g.watch, Watch::Rail(_)) && g.stop < front && driver.s - driver.half < g.clear);
        let gap = ahead.map_or(f64::INFINITY, |(s, _, half)| s - half - front - GAP);
        driver.stuck = if held && driver.v < 0.05 { driver.stuck + dt } else { 0. };
        let mut limit = f64::INFINITY;
        let (mut starves, mut need) = (false, f64::INFINITY);
        if let Some(next) = gates.get(gate) {
            let d = next.stop - front;
            // 지나가는 차가 남아 있으면 초록이어도 기다린다. 이미 달려오던 차는 멈출 수 있을 때만.
            // 빠르기는 앞 걸음의 값이라, 줄이던 차가 한 걸음 사이에 못 멈추는 차로 바뀌지 않게 그만큼 여유를 둔다.
            let halt = d + driver.v * 0.12 + 0.05 >= driver.v * driver.v / 7.6;
            let car = Nose { front, v: driver.v, half: driver.half, stuck: driver.stuck, held: held || on_rails, nested, halt, leave };
            // 합칠 차에게 비울 자리나 구급차 때문에 교차로나 건널목 바로 뒤에서 서야 하면, 그 앞에서 기다린다.
            let mut rest = js::min(rest, hold + 2.);
            let rail = matches!(next.watch, Watch::Rail(_));
            if let Some((field, i)) = &field
                && k < known
                && (rail || next.junction.is_some())
                && d < driver.v * driver.v / 6.6 + 3.
            {
                let look = next.clear + 2. * driver.half + 2. - driver.s;
                rest = js::min(rest, front + field.parked(path, *i, k, driver, look) + 2.);
            }
            if sight.closed(&gates[gate..], &car, ahead, rest) {
                // 선로 위에서 끝나는 길의 차는 1 m 물러서서, 정지선이 조금 어긋난 옆 차로에도 그 정지선을 넘지 않고 합친다.
                limit = js::max(0., d - if rail && path.on_track { 1. } else { 0. });
                if d < 1.5 && driver.v < 0.1 {
                    starves = next.aspect(time, shut) == Aspect::Green;
                    // 앞의 자리만 나면 가는 차다.
                    if next.junction.is_some() && !sight.closed(&gates[gate..], &car, None, f64::INFINITY) {
                        (starves, need) = (true, reach(&gates[gate..], driver.half).0 + 2. * driver.half + 2.);
                    }
                }
            }
            if next.watch == Watch::Road(Rule::Major) && limit == f64::INFINITY && d < speed * 4.5 + 8. {
                then[next.place].coming[0] = true;
            }
        }
        // 합치려고 오래 기다린 차에게 자리를 낸다. 이미 지났거나, 멈출 수 없거나, 교차로와 건널목을 비우는 차는 그대로 간다.
        let spare = hold - front;
        if !held && !on_rails && spare + driver.v * 0.12 + 0.05 >= driver.v * driver.v / 7.6 {
            limit = js::min(limit, js::max(0., spare));
        }
        let follow =
            ahead.map_or(f64::INFINITY, |(_, v, _)| js::min(js::max(0., gap) * 0.79, js::sqrt(js::max(0., js::pow(v, 2.) + 6.6 * gap))));
        // 길의 끝에서 자리를 기다리거나, 이어 갈 길이 없으면 선다.
        if let Some((at, open)) = leave.filter(|_| !path.on_track) {
            let end = if open { path.end - driver.s } else { at - driver.s };
            limit = js::min(limit, js::max(0., end));
        }
        // 돌기 앞에서 줄인다. 이미 빠른 차가 한 걸음에 느려지지 않는다.
        let mut slow = driver.bend.map_or(speed, |b| js::min(speed, b.pace(driver.s)));
        for turn in turns.iter().filter(|t| t.at >= driver.s && t.takes(driver, path.seen[1])) {
            slow = js::min(slow, js::sqrt(turn.speed * turn.speed + 4.4 * (turn.at - driver.s)));
        }
        let slow = js::max(slow, js::min(speed, driver.v - 3.3 * dt));
        let (mut free, mut locked) = (f64::INFINITY, None);
        if let Some((field, i)) = &field
            && k < known
        {
            // 구급차는 비키지 않으므로 오래 기다렸어도 뚫고 가지 않는다.
            limit = js::min(limit, field.parked(path, *i, k, driver, driver.v * driver.v / 6.6 + 3.));
            let at = field.at(*i, k);
            if !on_rails && eye.is_some_and(|e| js::hypot(&[at.x - e[0], at.z - e[1]]) < SIGHT + 40.) {
                (free, locked) = field.clear(path, *i, k, driver);
            }
        }
        // 서로 앞을 막은 두 차는 하나씩, 상대만 보지 않고 빠져나간다. 먼저 난 차가 먼저다.
        driver.past = driver.past.map(|(name, left)| (name, left - dt)).filter(|past| past.1 > 0.);
        driver.lock = locked.map(|name| (name, dt + driver.lock.filter(|lock| lock.0 == name).map_or(0., |lock| lock.1)));
        if let Some((name, _)) = driver.lock.filter(|(name, time)| *time > LOCKED[usize::from(driver.name > *name)]) {
            (driver.past, driver.lock) = (Some((name, SLIP)), None);
        }
        if driver.v >= 0.1 {
            (driver.starved, driver.need) = (0., f64::INFINITY);
        } else if starves {
            driver.starved += dt;
            driver.need = js::min(driver.need, need);
        } else {
            // 제 신호가 닫힌 동안은 그 자리를 남에게 둔다. 빨간불에 선 차에게 양보하던 두 차로가 초록불을 내내 놓쳤다
            // (4호선 옆 x 144, z 7091).
            driver.need = f64::INFINITY;
        }
        let begs = gates.get(gate).filter(|g| g.watch == Watch::Road(Rule::Yield) && g.stop - front < 1.5);
        // 정지선이 돌 자리보다 조금 앞이면 차는 거기에 못 미쳐 선다. 0.1 m 안에서만 세던 때에는 0.25 m 앞에 선 버스가 맞은편
        // 빨간불에 선 차를 끝없이 기다렸다(경의중앙선 옆 x -16306, z -10343). 거기서 돌 자리까지 나가는 동안에도 잊지 않는다.
        let ends = leave.is_some_and(|(at, _)| driver.s >= at - NEAR);
        driver.idle = match driver.v < 0.1 {
            true if begs.is_some() || ends => driver.idle + dt,
            false if ends => driver.idle,
            _ => 0.,
        };
        // 들여보낸 차가 교차로를 비울 때까지 큰길은 기다린다. 정지선을 떠나자마자 다시 달리던 때에는 큰길의 버스가 그 차와
        // 교차로 안에서 맞물렸다(1호선 옆 x -11101, z 7557).
        let inside = gates[..gate].iter().rev().take(3).find(|g| g.watch == Watch::Road(Rule::Yield) && driver.s - driver.half < g.clear);
        driver.let_in = if begs.is_some() { driver.idle > BEG[0] || driver.let_in && driver.v >= 0.1 } else { driver.let_in && inside.is_some() };
        if let Some(g) = inside.or(begs).filter(|_| driver.let_in) {
            then[g.place].begged = true;
        }
        if let Some(g) = begs {
            if driver.idle > BEG[1] {
                driver.idle = 0.;
            }
            then[g.place].begged |= driver.idle > BEG[0];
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
        driver.rear = rest;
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
    /// 차로 한가운데에서 벗어난 만큼. 지도의 X와 Z다.
    pub aside: [f64; 2],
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
    /// 지난 장의 카메라 자리와, 카메라가 열차보다 빨리 날고 있는가.
    was: Option<[f64; 2]>,
    flying: bool,
    /// 길에 세워 둔 구급차들.
    still: Vec<Body>,
    field: Field,
}
impl Default for RoadFlow {
    fn default() -> Self {
        Self { paths: vec![], boxes: vec![], time: f64::NAN, born: 0, eye: None, was: None, flying: false, still: vec![], field: Field::default() }
    }
}
impl RoadFlow {
    /// 카메라의 자리와 길에 세워 둔 차. 보이는 동안 차를 지우거나 새로 내지 않고, 서로 겹치지 않게 한다.
    pub fn look(&mut self, eye: [f64; 2], still: &[(Vector3, f64)]) {
        self.eye = Some(eye);
        self.still.clear();
        self.still.extend(still.iter().map(|(at, yaw)| Body::still(*at, *yaw)));
    }
    /// 이 자리에 구급차가 섰다. 그때까지 비키지 못한 차는 뺀다.
    pub fn make_way(&mut self, still: &[(Vector3, f64)]) {
        let still: Vec<Body> = still.iter().map(|(at, yaw)| Body::still(*at, *yaw)).collect();
        for (i, path) in self.paths.iter_mut().enumerate() {
            let mut drivers = std::mem::take(&mut path.drivers);
            drivers.retain(|d| {
                let body = Body::of(path, i, d);
                !still.iter().any(|o| body.covers(o))
            });
            path.drivers = drivers;
        }
    }
    /// 다음 `update`는 처음처럼 모든 길을 새로 채운다.
    pub fn restart(&mut self) {
        self.time = f64::NAN;
    }
    /// `lanes` are read only when the set of tiles changed or the clock
    /// jumped. `shut` tells which level crossings wait for a train.
    pub fn update(&mut self, lanes: &[Lane], time: f64, rebuild: bool, shut: &[bool]) {
        if !time.is_finite() {
            return;
        }
        let then = self.time;
        // 하늘을 이보다 빨리 날면(m/s) 조각이 늘 눈앞에서 온다. 길도 그때 나타나므로 차를 함께 놓는다. 비워 두면 가는 데마다 길이 빈다.
        const FAST: f64 = 100.;
        self.flying = self.eye.zip(self.was).is_some_and(|(e, w)| js::hypot(&[e[0] - w[0], e[1] - w[1]]) > FAST * (time - then));
        self.was = self.eye;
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
            let seen = |s: f64, reach: f64| eye.is_some_and(|e| {
                let at = path.spot(s).at;
                js::hypot(&[at.x - e[0], at.z - e[1]]) < reach
            });
            path.seen = [seen(path.start, SIGHT), seen(path.end, if path.on_track || path.merge().is_some() { SIGHT + FLUSH } else { SIGHT })];
        }
        // 합칠 자리를 지나친 뒤에 끝이 보이게 된 차는 합치지도 나가지도 못하고 옆 차로까지 세운다. 아직 보이지 않는 동안 뺀다.
        if let Some(e) = eye {
            for i in 0..self.paths.len() {
                let path = &self.paths[i];
                let Some(turn) = path.merge().filter(|_| path.seen[1] && !path.on_track) else { continue };
                let last = js::max(turn.at + 0.05, turn.at + self.paths[turn.path].end - 2. - turn.to);
                let late = |d: &&Driver| {
                    let at = path.spot(d.s).at;
                    d.bend.is_none() && d.s >= last && js::hypot(&[at.x - e[0], at.z - e[1]]) >= SIGHT
                };
                let late = path.drivers.iter().take_while(late).count();
                self.paths[i].drivers.drain(..late);
            }
        }
        if eye.is_some() {
            self.field.fill(&self.paths, &self.still);
        }
        let leaves: Vec<Option<(f64, bool)>> = self.paths.iter().enumerate().map(|(i, path)| {
            if !path.seen[1] {
                return None;
            }
            // 이어 갈 길이 없는 끝에는 차를 들이지 않는다. 교차로 안에서 끝나는 길의 차가 가로지르는 길을 막는다.
            let Some(turn) = path.turns.iter().find(|t| t.end) else { return Some((path.end - 0.5, false)) };
            let to = &self.paths[turn.path];
            let Some(d) = path.drivers.front() else { return Some((turn.waits(2.7), to.room(turn, 2.7))) };
            // 합칠 자리를 지나 선 차는 지난 만큼 앞의 자리를 본다. 처음 자리가 비었다고 건널목에 들어서지 않는다.
            let there = turn.shifted(d);
            let open = path.fits(turn, d, to) && to.room(&there, d.half) && first(&self.paths, i);
            // 정지선을 넘기 전에, 더 오래 기다린 차가 없고 새 길에서 교차로를 다 비울 자리가 있는지 본다.
            let open = open && (path.boxed(d) || to.yields(&there, d)) && (!path.outside(turn, d) || to.drains(&there, d.half));
            // 가로지르는 차 때문에 아직 돌지 못하면, 자리가 비었다고 길 끝까지 굴러 나가 교차로 안에 서지 않는다.
            // 옆 차로에 합치는 차는 마주 오는 차로를 넘어야 할 때만 기다린다. 곧게 오는 차가 먼저다.
            let near = d.idle < BOLD && d.s >= turn.waits(d.half) - NEAR;
            Some((turn.waits(d.half), open && (!near || self.field.swept(path, i, d, turn.path, &to.bend(path.place(d, d.s), &there), turn.side))))
        }).collect();
        // 붐비면 옆 차로의 줄에 틈이 나지 않는다. 합칠 차, 되돌아 들 차, 교차로 안에서 자리를 기다리는 차에게는 곧 한 대
        // 앞을 비운다.
        self.paths.iter_mut().for_each(|p| p.holds.clear());
        for i in 0..self.paths.len() {
            let path = &self.paths[i];
            let front = path.drivers.front().copied();
            let ask = front.and_then(|d| path.asking(&d).copied()).zip(front).filter(|(t, d)| path.seen[1] && d.v < 0.1 && d.s >= t.waits(d.half) - 0.05 && path.fits(t, d, &self.paths[t.path]));
            let asks = if ask.is_some() { path.asks + dt } else { 0. };
            self.paths[i].asks = asks;
            // 더 오래 기다린 차에게 양보하는 동안에는 틈을 청하지 않는다. 그 차가 이 차의 청에 막혀 둘 다 영영 서 있었다.
            let ask = ask.filter(|(t, d)| asks > SOON && (self.paths[i].boxed(d) || self.paths[t.path].yields(&t.shifted(d), d)));
            if let Some((t, d)) = ask {
                let hold = t.radius.map_or(t.to + js::max(0., d.s - t.at) - t.arc - d.half - 1., |r| t.to - r - 1.75);
                self.paths[t.path].holds.push(hold);
            }
        }
        let mut next = vec![Busy::default(); self.boxes.len()];
        for (i, path) in self.paths.iter_mut().enumerate().filter(|(i, _)| chosen(*i)) {
            let field = eye.map(|_| (&mut self.field, i));
            let closed_off = path.closed_off(self.eye);
            advance(path, time, dt, shut, &self.boxes, &mut next, &mut self.born, leaves[i], field, eye, closed_off);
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
                    let to = &self.paths[t.path];
                    let there = there && path.fits(t, &d, to);
                    // 빨간불에 선 차는 정지선을 넘은 뒤에 돈다.
                    let held = path.gates.iter().any(|g| g.stop >= d.s + d.half - 0.01 && g.stop < t.at + 12.);
                    let there = there && !(t.radius.is_some() && held) && t.takes(&d, path.seen[1]) && to.room(&t.shifted(&d), d.half);
                    let there = there && if t.end { first(&self.paths, i) && (path.boxed(&d) || to.yields(&t.shifted(&d), &d)) } else { to.yields(t, &d) && to.drains(t, d.half) };
                    // 가로지르는 차의 앞으로 나서지 않는다. 옆 차로에 합칠 때는 마주 오는 차만 본다(1호선 옆 x -10741, z 7629).
                    let aim = if t.side { t.shifted(&d) } else { **t };
                    there && (d.idle >= BOLD || self.field.swept(path, i, &d, t.path, &to.bend(path.place(&d, d.s), &aim), t.side))
                };
                let Some(turn) = path.turns.iter().find(due).map(|t| t.shifted(&d)).filter(|_| d.bend.is_none()) else {
                    k += 1;
                    continue;
                };
                let bend = self.paths[turn.path].bend(path.place(&d, d.s), &turn);
                self.paths[i].drivers.remove(k);
                let to = &mut self.paths[turn.path];
                // 정지선에 선 차는 굽은 길의 시작보다 앞에 있어도 도는 차의 뒤다(`Path::room`). 앞차로 알면 도는 차가 그 뒤에 선다.
                let still = turn.radius.map_or(f64::NEG_INFINITY, |r| turn.to - r - 1.7);
                let behind = |o: &Driver| o.s <= bend.from() || o.v < 0.1 && o.s + o.half <= still;
                let at = to.drivers.iter().position(behind).unwrap_or(to.drivers.len());
                to.drivers.insert(at, Driver { s: bend.from(), bend: Some(bend), skip: if bend.along { f64::NEG_INFINITY } else { bend.to + 14. }, stuck: 0., drift: None, rear: f64::INFINITY, starved: 0., need: f64::INFINITY, ..d });
            }
        }
    }
    /// 조각과 함께 버린 토막 가운데 보이는 차가 있거나 곧 오를 것. 토막은 가운데 점으로 조각을 정해 길이(48 m쯤)의 절반까지
    /// 조각 밖으로 나오고, 굽은 길은 70 m까지 간다. 그래서 버린 조각이 500 m 밖이어도 그 차는 보이는 데서 없어졌다.
    fn spared(&self, lanes: &[Lane]) -> Vec<Lane> {
        let Some(e) = self.eye else { return vec![] };
        let seen = |at: Vector3| js::hypot(&[at.x - e[0], at.z - e[1]]) < SIGHT;
        let known: HashSet<[u64; 6]> = lanes.iter().map(|lane| mark(lane)).collect();
        let mut out: Vec<Lane> = vec![];
        for path in &self.paths {
            for d in &path.drivers {
                let on = d.bend.map_or(d.s, |b| b.to);
                let Some(n) = path.links.iter().rposition(|link| link.start <= on) else { continue };
                if known.contains(&mark(&path.links[n].lane)) || !seen(path.place(d, d.s).at) {
                    continue;
                }
                // 보이지 않는 데까지 이어 둔다.
                for link in &path.links[n..] {
                    if !known.contains(&mark(&link.lane)) && !out.iter().any(|l| Arc::ptr_eq(l, &link.lane)) {
                        out.push(link.lane.clone());
                    }
                    if !seen(path.spot(link.end).at) {
                        break;
                    }
                }
            }
        }
        out
    }
    fn rebuild(&mut self, lanes: &[Lane], time: f64, reset: bool, shut: &[bool]) {
        let spare = if reset { vec![] } else { self.spared(lanes) };
        let before = std::mem::replace(&mut self.paths, routes(&[lanes, &spare[..]].concat()));
        let mut places: HashMap<u64, usize> = HashMap::new();
        for gate in self.paths.iter_mut().flat_map(|p| &mut p.gates) {
            if let Some(id) = gate.junction {
                let n = places.len();
                gate.place = *places.entry(id).or_insert(n);
            }
        }
        self.boxes = vec![Busy::default(); places.len()];
        if self.eye.is_some() {
            let found = turns(&self.paths, &spare);
            for (path, (list, dead)) in self.paths.iter_mut().zip(found) {
                (path.turns, path.dead) = (list, dead);
                // 건널목을 벗어나자마자 끝나면 기다리는 차의 꼬리가 선로에 남는다. `turns`가 물러나 합치게 하는 거리와 같다.
                let on_track = rails(path).iter().any(|(_, [a, b])| path.end > *a && path.end < b + 9.);
                path.on_track = on_track;
            }
        }
        // 남은 토막 위의 차는 그대로 둔다. 길이 이어지거나 끊겨 거리의 기준이 바뀌어도 토막 안의 자리는 같다.
        let mut kept: HashMap<[u64; 6], (usize, f64)> = HashMap::new();
        for (i, path) in self.paths.iter().enumerate() {
            kept.extend(path.links.iter().map(|link| (mark(&link.lane), (i, link.start))));
        }
        let mut old = vec![false; self.paths.len()];
        for section in before.iter().filter(|_| !reset) {
            for link in &section.links {
                if let Some((i, _)) = kept.get(&mark(&link.lane)) {
                    old[*i] = true;
                    self.paths[*i].spawn = js::max(self.paths[*i].spawn, section.spawn);
                }
            }
            for driver in &section.drivers {
                // 돌아 드는 차는 오를 자리의 토막을 따라간다.
                let on = driver.bend.map_or(driver.s, |b| b.to);
                let Some(link) = section.links.iter().rfind(|link| link.start <= on) else { continue };
                let Some((i, start)) = kept.get(&mark(&link.lane)) else { continue };
                let path = &mut self.paths[*i];
                let by = start - link.start;
                let bend = driver.bend.map(|b| Bend { to: b.to + by, ..b });
                // 이음이 바뀌어 길의 시작이 건널목 뒤로 물러나거나 뒤의 토막이 없어져도, 토막 위의 차는 남는다.
                let s = if bend.is_some() { driver.s + by } else { js::min(driver.s + by, path.end) };
                if (s >= path.links[0].start || bend.is_some()) && s <= path.end {
                    // 길의 앞뒤가 바뀌면 이음의 어긋남도 바뀐다. 이미 이음을 지난 차가 그만큼 한꺼번에 옆으로 뛰지 않게 한다.
                    let anew = bend.map_or(s, |b| b.to);
                    let (was, is) = (section.place(driver, on).at, path.spot(anew).at);
                    let gap = [was.x - is.x, was.z - is.z];
                    let drift = (js::hypot(&gap) > 0.02).then_some((gap, anew));
                    path.drivers.push_back(Driver { s, bend, skip: driver.skip + by, rear: driver.rear + by, need: driver.need + by, drift, ..*driver });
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
            if path.closed_off(self.eye) {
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
            // 조각이 늦게 오면 새 길이 이미 보이는 데에 놓인다. 거기는 비워 두고, 차는 먼 쪽에서 달려 들어온다.
            let eye = self.eye.filter(|_| !reset && !self.flying);
            let seen = |at: Vector3| eye.is_some_and(|e| js::hypot(&[at.x - e[0], at.z - e[1]]) < SIGHT);
            let new: Vec<_> = self.paths.iter_mut().zip(&old).map(|(p, old)| if *old { VecDeque::new() } else { std::mem::take(&mut p.drivers) }).collect();
            self.field.fill(&self.paths, &self.still);
            for (i, list) in new.into_iter().enumerate() {
                // 선로 위에서 끝나는 길의 새 차는 정지선 앞에만, 건널목 앞에서 옆 차로에 합치는 길의 새 차는 그 앞에만 둔다.
                let path = &self.paths[i];
                let last = path.gates.iter().filter(|g| path.on_track && matches!(g.watch, Watch::Rail(_))).map(|g| g.stop).fold(f64::NEG_INFINITY, js::max);
                let last = if last.is_finite() { last } else { f64::INFINITY };
                let merge = path.merge().map_or(f64::INFINITY, |t| t.at);
                for d in list {
                    if d.s <= merge && d.s + d.half <= last && !seen(self.paths[i].spot(d.s).at) && self.field.settle(&self.paths[i], i, &d) {
                        self.paths[i].drivers.push_back(d);
                    }
                }
            }
        }
    }
    pub fn vehicles(&self) -> impl Iterator<Item = Visit<'_>> {
        self.paths.iter().flat_map(|path| {
            path.drivers.iter().map(move |car| {
                // 돌아 드는 차는 정지선에 선 차보다 뒤에서 굽은 길에 들어도 줄에서는 그 앞이다(`hand_over`). 앞차의 토막에서부터
                // 뒤로 찾던 때에는 그사이에 이음이 있으면 선 차를 앞 토막에 그려, 어긋난 만큼 옆으로 뛰었다가 돌아왔다
                // (1호선 옆 x -12413, z 8071).
                let Link { lane, start, .. } = path.link(car.s);
                let t = js::max(0., js::min(1. + OVER / lane.length, (car.s - start) / lane.length));
                Visit {
                    name: car.name,
                    lane,
                    t: if lane.sign > 0. { t } else { 1. - t },
                    aside: {
                        let ([x, z], [u, v]) = (path.aside(car.s), car.drift(car.s));
                        [x + u, z + v]
                    },
                    kind: car.kind,
                    bike: car.bike,
                    seed: car.seed,
                    braking: car.v < car.bend.map_or(path.speed, |b| js::min(path.speed, b.pace(car.s))) * 0.64,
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
/// 선로 위에서 끝나는 길을 이만큼 먼저 닫는다. 비스듬한 건널목 70 m를 차가 7초쯤에 비우고(어림), 그동안 열차는
/// 시속 100 km로 200 m를 간다.
const FLUSH: f64 = 200.;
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
    /// 신호 없이 비스듬히 만나는 두 길에서 차들이 서로의 앞을 막은 채 맞물려 서지 않는다.
    #[test]
    fn crossing_cars_do_not_lock_each_other() {
        use crate::scene::road_traffic::{VehicleGrid, vehicle_pose};
        for degrees in [60f64, 90., 120.] {
            let (dz, dx) = degrees.to_radians().sin_cos();
            let other = RoadSpan { x: -900. * dx, z: -900. * dz, dx, dz, length: 1800., a: 0., b: 0., width: 3.82, forward: 1., back: 0., freeway: false, salt: 6., offset: 0., entry: 0., exit: 0. };
            let road: Vec<Lane> = one_way(-900., 1800., 1., 5.).into_iter().chain(lanes(&other)).map(Arc::new).collect();
            let mut flow = RoadFlow::default();
            let mut last: HashMap<u64, ([f64; 2], usize, f64)> = HashMap::new();
            let (mut longest, mut crossed, mut over, mut cars) = (0, 0, 0, 0);
            for step in 0..4000 {
                flow.look([0., 10.], &[]);
                flow.update(&road, 100. + f64::from(step) * 0.1, step == 0, &[]);
                let mut grid = VehicleGrid::default();
                let mut now = HashMap::new();
                for v in flow.vehicles() {
                    let (p, _, yaw) = vehicle_pose(&v);
                    cars += 1;
                    over += usize::from(!v.bike && !grid.claim(p, js::sin(yaw), js::cos(yaw), v.kind));
                    let (from, still, t) = last.get(&v.name).copied().unwrap_or(([p.x, p.z], 0, v.t));
                    let far = js::hypot(&[p.x - from[0], p.z - from[1]]);
                    assert!(far < 2.5, "{degrees} {step}: {from:?}에서 {far} m를 뜀");
                    let still = if far < 0.01 && step > 0 { still + 1 } else { 0 };
                    longest = longest.max(still);
                    crossed += usize::from(t <= 0.5 && v.t > 0.5);
                    now.insert(v.name, ([p.x, p.z], still, v.t));
                }
                last = now;
            }
            println!("{degrees}도: 지난 차 {crossed}, 가장 오래 선 장 {longest}, 겹친 차 {over} / {cars}");
            assert!(longest < 100 && crossed > 60 && over * 500 < cars, "{degrees}: {longest} {crossed} {over} {cars}");
        }
    }
    /// 폭이 바뀌거나 토막의 끝이 겹치고 벌어져도 차는 빠르기만큼만 움직인다.
    #[test]
    fn cars_do_not_leap_where_the_width_changes() {
        use crate::scene::road_traffic::vehicle_pose;
        // 한 도로 안에서 폭만 바뀌는 곳, 다른 도로와 1.2 m 겹치는 곳과 1.2 m 벌어진 곳.
        for (x, salt, offset) in [(200., 5., 1100.), (198.8, 6., 0.), (201.2, 6., 0.)] {
            let near = one_way(-900., 1100., 2., 5.);
            let far = lanes(&RoadSpan { x, z: 0., dx: 1., dz: 0., length: 1100., a: 0., b: 0., width: 10.02, forward: 2., back: 0., freeway: false, salt, offset, entry: 0., exit: 0. });
            let road: Vec<Lane> = near.into_iter().chain(far).map(Arc::new).collect();
            let mut flow = RoadFlow::default();
            let mut last: HashMap<u64, ([f64; 2], f64)> = HashMap::new();
            let mut crossed = 0;
            for step in 0..900 {
                flow.look([200., 10.], &[]);
                flow.update(&road, 100. + f64::from(step) * 0.1, step == 0, &[]);
                let mut now = HashMap::new();
                for v in flow.vehicles() {
                    let (p, ..) = vehicle_pose(&v);
                    let far = last.get(&v.name).map_or(2.5, |(q, before)| {
                        let far = js::hypot(&[p.x - q[0], p.z - q[1]]);
                        assert!(far < before + 0.3, "{x} {step}: {q:?}에서 {far} m를 뜀");
                        crossed += usize::from(q[0] < x && p.x >= x);
                        far
                    });
                    now.insert(v.name, ([p.x, p.z], far));
                }
                last = now;
            }
            assert!(crossed > 5, "{x}: {crossed}");
        }
    }
    /// 어긋난 토막이 뒤에 새로 이어지거나 없어져도, 이음 바로 앞의 빨간불에 선 차는 그 자리에 있고 떠날 때 차로로 돌아간다.
    #[test]
    fn waiting_cars_stay_where_they_are_when_the_road_behind_is_joined() {
        use crate::scene::road_traffic::vehicle_pose;
        let near = lanes(&RoadSpan { x: -600., z: 1.1, dx: 1., dz: 0., length: 600., a: 0., b: 0., width: 3.82, forward: 1., back: 0., freeway: false, salt: 5., offset: 0., entry: 0., exit: 0. });
        let mut far = one_way(0., 1100., 1., 6.);
        far[0].gates = vec![LaneGate { stop: 12., clear: 24., rule: Rule::Signal, axis: 0, junction: Some(1), site: None }];
        let (near, far): (Vec<Lane>, Vec<Lane>) = (near.into_iter().map(Arc::new).collect(), far.into_iter().map(Arc::new).collect());
        let both: Vec<Lane> = near.iter().chain(&far).cloned().collect();
        /// 뒤의 토막 600 m를 초속 8.3 m로 지나 신호에 줄을 서기까지 이어 둔다(장).
        const WHOLE: i32 = 1200;
        let (mut joined, mut parted) = (0, 0);
        for change in 0..40 {
            let mut flow = RoadFlow::default();
            let mut last: HashMap<u64, ([f64; 2], f64)> = HashMap::new();
            let join = 300 + change * 23;
            for step in 0..join + WHOLE + 100 {
                // 이음이 보이지 않는 데서 차가 들어온 뒤에 다가간다.
                let eye = if step < 300 { 900. } else { 300. };
                let whole = (join..join + WHOLE).contains(&step);
                let turned = [0, join, join + WHOLE].contains(&step);
                flow.look([eye, 10.], &[]);
                flow.update(if whole { &both } else { &far }, 100. + f64::from(step) * 0.1, turned, &[]);
                let mut now = HashMap::new();
                for v in flow.vehicles() {
                    let (p, ..) = vehicle_pose(&v);
                    let far = last.get(&v.name).map_or(0., |(q, before)| {
                        let far = js::hypot(&[p.x - q[0], p.z - q[1]]);
                        assert!(far < before + 0.3, "{change} {step}: {q:?}에서 {far} m를 뜀");
                        if turned && far < 0.01 && (1. ..20.).contains(&p.x) {
                            if whole { joined += 1 } else { parted += 1 }
                        }
                        far
                    });
                    assert!(p.x < 80. || js::abs(p.z - far_lane(&both)) < 0.02, "{change} {step}: 차로로 돌아가지 않음 {p:?}");
                    now.insert(v.name, ([p.x, p.z], if last.contains_key(&v.name) { far } else { 2.5 }));
                }
                last = now;
            }
        }
        println!("이어질 때 서 있던 차 {joined}, 끊길 때 서 있던 차 {parted}");
        assert!(joined > 5 && parted > 5, "{joined} {parted}");
    }
    /// 어긋난 이음의 앞에서 굽은 길에 든 차가 줄의 앞에 끼어도, 이음 바로 뒤의 정지선에 선 차는 그 자리에 있다.
    #[test]
    fn a_waiting_car_stays_where_it_is_when_another_turns_in_behind_the_joint() {
        use crate::scene::road_traffic::vehicle_pose;
        let span = |x: f64, z: f64, dx: f64, dz: f64, length: f64, salt: f64| RoadSpan { x, z, dx, dz, length, a: 0., b: 0., width: 3.82, forward: 1., back: 0., freeway: false, salt, offset: 0., entry: 0., exit: 0. };
        let near = lanes(&span(-600., 1.1, 1., 0., 600., 5.));
        let mut far = lanes(&span(0., 0., 1., 0., 1100., 6.));
        far[0].gates = vec![LaneGate { stop: 3.5, clear: 9.3, rule: Rule::Signal, axis: 0, junction: Some(1), site: None }];
        // 옆길에는 버스만 다닌다. 긴 차는 물러선 자리에서 돌므로 굽은 길이 이음의 앞에서 시작한다.
        let mut side = lanes(&span(5.3, 903., 0., -1., 900., 7.));
        side[0].gates = vec![LaneGate { stop: 894., clear: 903., rule: Rule::Signal, axis: 1, junction: Some(1), site: None }];
        side[0].reserved = true;
        let road: Vec<Lane> = near.into_iter().chain(far).chain(side).map(Arc::new).collect();
        let mut flow = RoadFlow::default();
        let mut last: HashMap<u64, ([f64; 2], f64)> = HashMap::new();
        let mut mixed = 0;
        for step in 0..6 * CYCLE as usize * 10 {
            flow.look([-20., 40.], &[]);
            flow.update(&road, 100. + step as f64 * 0.1, step == 0, &[]);
            // 줄에서는 앞인 차가 아직 이음의 앞에 있고, 뒤인 차는 이음의 뒤에 있는 장.
            let pairs = flow.paths.iter().flat_map(|p| p.drivers.iter().zip(p.drivers.iter().skip(1)));
            mixed += pairs.filter(|(a, b)| a.s < 600. && b.s > 600.).count();
            let mut now = HashMap::new();
            for v in flow.vehicles() {
                let (p, ..) = vehicle_pose(&v);
                let far = last.get(&v.name).map_or(2.5, |(q, before)| {
                    let far = js::hypot(&[p.x - q[0], p.z - q[1]]);
                    assert!(far < before + 0.3, "{step}: {q:?}에서 {far} m를 뜀");
                    far
                });
                now.insert(v.name, ([p.x, p.z], far));
            }
            last = now;
        }
        println!("줄의 차례가 이음을 사이에 두고 어긋난 장 {mixed}");
        assert!(mixed > 20, "{mixed}");
    }
    /// 이은 두 길 가운데 뒤의 차로의 z.
    fn far_lane(both: &[Lane]) -> f64 {
        crate::scene::road_traffic::lane_position(&both[1], 0.5).z
    }
    /// 한쪽으로 가는 길: 시작의 x, 길이, 차로 수.
    fn one_way(x: f64, length: f64, count: f64, salt: f64) -> Vec<TrafficLane> {
        let width = 0.62 + 3.2 * count;
        lanes(&RoadSpan { x, z: 0., dx: 1., dz: 0., length, a: 0., b: 0., width, forward: count, back: 0., freeway: false, salt, offset: 0., entry: 0., exit: 0. })
    }
    /// 차로 수가 선로 바로 옆에서 바뀌는 비스듬한 건널목(문산 통일로). 보이는 차가 선로 위에서 없어지거나 서지 않는다.
    #[test]
    fn cars_cross_the_rails_where_the_lanes_change() {
        use crate::scene::road_rail::{RailCrossing, stop_for_trains};
        // 선로는 x = 198에 있고 두 길은 200에서 만난다. 가운데에서 정지선까지 20 m.
        for (before, after, noted) in [(2., 3., true), (3., 2., true), (3., 2., false), (2., 2., false)] {
            let (mut near, mut far) = (one_way(-900., 1100., before, 5.), one_way(200., 1100., after, 6.));
            // 앞의 길이 건널목에 닿는 줄 모르는 때도 있다. 그때 정지선은 뒤의 길이 시작하기 바로 앞이다.
            let (at, stop) = if noted { (-2., 20.) } else { (19., 20.2) };
            if noted {
                stop_for_trains(&mut near, &RailCrossing { site: 0, at: 1098., stop, level: [0.; 2] });
            }
            stop_for_trains(&mut far, &RailCrossing { site: 0, at, stop, level: [0.; 2] });
            let rails = 200. + at;
            let road: Vec<Lane> = near.into_iter().chain(far).map(Arc::new).collect();
            let mut flow = RoadFlow::default();
            let mut last: HashMap<u64, (f64, usize)> = HashMap::new();
            let (mut crossed, mut waited) = (0, 0);
            for step in 0..4000 {
                let time = 100. + f64::from(step) * 0.1;
                let shut = step % 1200 < 200;
                flow.look([150., 10.], &[]);
                flow.update(&road, time, step == 0, &[shut]);
                let mut now = HashMap::new();
                for v in flow.vehicles() {
                    let x = v.bend.map_or_else(|| super::super::road_traffic::lane_position(v.lane, v.t).x, |b| b.0.x);
                    let (from, still) = last.get(&v.name).copied().unwrap_or((x, 0));
                    assert!((x - from).abs() < 2.5, "{before} {after} {step}: {from} {x}");
                    let still = if (x - from).abs() < 0.01 && step > 0 { still + 1 } else { 0 };
                    let over = js::abs(x - rails) < 3. + vehicle_half(v.kind);
                    assert!(!over || still < 10, "{before} {after} {step}: 선로 위 {x}에 섬");
                    // 닫히고 12초가 지나면 선로가 비어야 한다.
                    assert!(!over || step % 1200 < 120 || !shut, "{before} {after} {step}: 닫힌 선로 위 {x}");
                    assert!(still < 1000, "{before} {after} {step}: {x}에서 100초를 섬");
                    crossed += usize::from(from <= rails && x > rails);
                    waited += usize::from(still > 0 && x < rails);
                    now.insert(v.name, (x, still));
                }
                for (name, (x, _)) in last.iter().filter(|(name, _)| !now.contains_key(*name)) {
                    assert!(js::abs(x - 150.) > SIGHT - 5., "{before} {after} {step}: {name}이 {x}에서 없어짐");
                }
                last = now;
            }
            println!("차로 {before} → {after}: 건넌 차 {crossed}, 기다린 차 {waited}");
            assert!(crossed > 20 && waited > 0, "{before} {after}: {crossed} {waited}");
        }
    }
    /// 차가 드문 길에서도, 차로가 건널목을 지나자마자 끝나도, 끝나는 차로의 차가 선로로 나가 없어지거나 정지선에 갇히지 않는다.
    #[test]
    fn a_lane_that_ends_at_the_rails_merges_in_thin_traffic() {
        use crate::scene::road_rail::{RailCrossing, stop_for_trains};
        // 선로 한가운데에서 두 길이 만나는 x = 200까지.
        for (past, spacing) in [(2., 42.), (2., 100.), (2., 170.), (25., 42.), (25., 170.)] {
            let (mut near, mut far) = (one_way(-900., 1100., 3., 5.), one_way(200., 1100., 2., 6.));
            stop_for_trains(&mut near, &RailCrossing { site: 0, at: 1100. - past, stop: 20., level: [0.; 2] });
            if past < 20. {
                stop_for_trains(&mut far, &RailCrossing { site: 0, at: -past, stop: 20., level: [0.; 2] });
            }
            let road: Vec<Lane> = near.into_iter().chain(far).map(|lane| Arc::new(TrafficLane { spacing, ..lane })).collect();
            let rails = 200. - past;
            let mut flow = RoadFlow::default();
            let mut last: HashMap<u64, (f64, usize)> = HashMap::new();
            let mut crossed = 0;
            for step in 0..3000 {
                flow.look([150., 10.], &[]);
                flow.update(&road, 100. + f64::from(step) * 0.1, step == 0, &[step % 1200 < 200]);
                let mut now = HashMap::new();
                for v in flow.vehicles() {
                    let x = v.bend.map_or_else(|| super::super::road_traffic::lane_position(v.lane, v.t).x, |b| b.0.x);
                    let (from, still) = last.get(&v.name).copied().unwrap_or((x, 0));
                    let still = if (x - from).abs() < 0.01 && step > 0 { still + 1 } else { 0 };
                    assert!(still < 1000, "{past} {spacing} {step}: {x}에서 100초를 섬");
                    assert!(still < 10 || js::abs(x - rails) >= 3. + vehicle_half(v.kind), "{past} {spacing} {step}: 선로 위 {x}에 섬");
                    crossed += usize::from(from <= rails && x > rails);
                    now.insert(v.name, (x, still));
                }
                for (name, (x, _)) in last.iter().filter(|(name, _)| !now.contains_key(*name)) {
                    assert!(js::abs(x - 150.) > SIGHT - 5., "{past} {spacing} {step}: {name}이 {x}에서 없어짐");
                }
                last = now;
            }
            assert!(crossed > 10, "{past} {spacing}: {crossed}");
        }
    }
    /// 건널목 바로 뒤에 축이 다른 두 신호가 이어져도 건널목 앞에서 영원히 기다리지 않는다.
    #[test]
    fn two_signals_behind_the_rails_let_cars_through() {
        use crate::scene::road_rail::{RailCrossing, stop_for_trains};
        let mut road = one_way(-900., 1800., 1., 5.);
        stop_for_trains(&mut road, &RailCrossing { site: 0, at: 908., stop: 8., level: [0.; 2] });
        let signal = |stop: f64, axis: usize, id: u64| LaneGate { stop, clear: stop + 10., rule: Rule::Signal, axis, junction: Some(id), site: None };
        road[0].gates = vec![signal(920., 0, 1), signal(934., 1, 2)];
        let road: Vec<Lane> = road.into_iter().map(Arc::new).collect();
        let mut flow = RoadFlow::default();
        let mut last: HashMap<u64, f64> = HashMap::new();
        let mut crossed = 0;
        for step in 0..4 * CYCLE as usize * 10 {
            flow.look([0., 10.], &[]);
            flow.update(&road, 100. + step as f64 * 0.1, step == 0, &[]);
            let now: HashMap<u64, f64> = flow.vehicles().map(|v| (v.name, v.t * 1800.)).collect();
            crossed += now.iter().filter(|(name, s)| **s > 908. && last.get(*name).is_some_and(|from| *from <= 908.)).count();
            last = now;
        }
        assert!(crossed > 1, "{crossed}");
    }
    /// 차로에 선 구급차 앞에서 오래 기다려도 뚫고 가지 않고, 옆 차로는 흐르며, 치우면 다시 간다.
    #[test]
    fn cars_stop_behind_an_ambulance() {
        use crate::scene::road_traffic::{VehicleGrid, vehicle_pose};
        let road = one_way(-900., 1800., 2., 5.);
        let z = road[0].q;
        let road: Vec<Lane> = road.into_iter().map(Arc::new).collect();
        let place = [(crate::geom::v3(40., 0., z), std::f64::consts::FRAC_PI_2)];
        let mut flow = RoadFlow::default();
        let mut last: HashMap<u64, [f64; 2]> = HashMap::new();
        let (mut waited, mut beside, mut behind) = (0, 0, 0);
        for step in 0..1500 {
            let here = (300..900).contains(&step);
            let still: &[_] = if here { &place } else { &[] };
            flow.look([0., 10.], still);
            if step == 300 {
                flow.make_way(&place);
            }
            flow.update(&road, 100. + f64::from(step) * 0.1, step == 0, &[]);
            let mut now = HashMap::new();
            for v in flow.vehicles() {
                let (p, _, yaw) = vehicle_pose(&v);
                let mut grid = VehicleGrid::default();
                grid.claim(place[0].0, 1., 0., RoadVehicle::Sedan);
                assert!(!here || v.bike || grid.claim(p, js::sin(yaw), js::cos(yaw), v.kind), "{step}: 구급차를 뚫음 {}", p.x);
                let from = last.get(&v.name).map_or(p.x, |q| q[0]);
                assert!(js::abs(p.x - from) < 2.5, "{step}: {from} {}", p.x);
                let mine = v.lane.lane == 0.;
                waited += usize::from(here && mine && p.x == from && p.x < 40.);
                beside += usize::from(here && !mine && from < 40. && p.x >= 40.);
                behind += usize::from(step >= 900 && mine && from < 40. && p.x >= 40.);
                now.insert(v.name, [p.x, p.z]);
            }
            for (_, p) in last.iter().filter(|(name, _)| !now.contains_key(*name)) {
                assert!(js::abs(p[0]) > SIGHT - 5. || step == 300 && js::abs(p[0] - 40.) < 14., "{step}: {p:?}에서 없어짐");
            }
            last = now;
        }
        println!("기다린 차 {waited}, 옆으로 지난 차 {beside}, 치운 뒤 지난 차 {behind}");
        assert!(waited > 100 && beside > 2 && behind > 2, "{waited} {beside} {behind}");
    }
    /// 폭 3.5 m의 한 방향 길 하나.
    fn narrow(x: f64, z: f64, dx: f64, dz: f64, length: f64, salt: f64, gates: Vec<LaneGate>) -> TrafficLane {
        let span = RoadSpan { x, z, dx, dz, length, a: 0., b: 0., width: 3.5, forward: 1., back: 0., freeway: false, salt, offset: 0., entry: 0., exit: 0. };
        TrafficLane { gates, ..lanes(&span).remove(0) }
    }
    fn gate(stop: f64, clear: f64, rule: Rule, axis: usize, junction: Option<u64>) -> LaneGate {
        LaneGate { stop, clear, rule, axis, junction, site: None }
    }
    /// 교차로를 나가는 곳의 횡단보도가 빨간불이어도 교차로 안에서 기다리지 않는다.
    #[test]
    fn nobody_waits_inside_for_the_crosswalk_behind() {
        let gates = vec![gate(100., 152., Rule::Signal, 0, Some(1)), gate(150., 158., Rule::Signal, 0, None)];
        let road = [Arc::new(narrow(0., 0., 1., 0., 260., 5., gates))];
        let mut flow = RoadFlow::default();
        flow.update(&road, 40., true, &[]);
        assert_eq!(aspect(40., 0.), Aspect::Red);
        // 횡단보도의 정지선에 막 선 차.
        let path = &mut flow.paths[0];
        let me = car(path, 0., 0., &mut 1000);
        path.drivers = [Driver { s: 149.9 - me.half, v: 0., ..me }].into();
        for step in 1..=60 {
            flow.update(&road, 40. + f64::from(step) * 0.1, false, &[]);
        }
        let there = flow.paths[0].drivers.iter().find(|d| d.name == me.name).map(|d| d.s);
        assert!(there.is_none_or(|s| s > 160.), "{there:?}");
    }
    /// 꼬리가 앞 교차로에 조금 남았어도, 바로 뒤에 있는 다른 교차로의 빨간불을 지나지 않는다.
    #[test]
    fn a_tail_left_behind_does_not_excuse_the_next_red_light() {
        let gates = vec![gate(100., 120., Rule::Signal, 1, Some(1)), gate(123., 140., Rule::Signal, 0, Some(2))];
        let road = [Arc::new(narrow(0., 0., 1., 0., 260., 5., gates))];
        let mut flow = RoadFlow::default();
        flow.update(&road, 40., true, &[]);
        assert_eq!((aspect(40., 0.), aspect(46., 0.)), (Aspect::Red, Aspect::Red));
        let path = &mut flow.paths[0];
        let me = Driver { half: 2.46, v: 0., ..car(path, 0., 0., &mut 1000) };
        path.drivers = [Driver { s: 122.9 - me.half, ..me }].into();
        for step in 1..=60 {
            flow.update(&road, 40. + f64::from(step) * 0.1, false, &[]);
        }
        let front = flow.paths[0].drivers.iter().find(|d| d.name == me.name).map(|d| d.s + d.half);
        assert!(front.is_some_and(|s| s < 123.1), "{front:?}");
    }
    /// 끝나는 차로의 차와, 옆 차로의 정지선에서 더 오래 기다린 긴 차가 서로를 기다리며 서 있지 않는다.
    #[test]
    fn a_merging_car_and_a_waiting_bus_do_not_hold_each_other() {
        let major = || vec![gate(100., 120., Rule::Major, 0, Some(1))];
        let road = [Arc::new(narrow(0., 0., 1., 0., 600., 5., major())), Arc::new(narrow(0., 3.5, 1., 0., 131., 6., major()))];
        let mut flow = RoadFlow::default();
        flow.look([131., 0.], &[]);
        flow.update(&road, 100., true, &[]);
        assert!(flow.paths[1].merge().is_some_and(|t| t.path == 0));
        let still = |path: &Path, name: u64| Driver { name, v: 0., bike: false, ..car(path, 0., 0., &mut 0) };
        let bus = Driver { kind: RoadVehicle::Blue, half: 5.54, s: 100. - 5.54, starved: 20., need: 133.08, ..still(&flow.paths[0], 1001) };
        let me = Driver { kind: RoadVehicle::Sedan, half: 2.46, s: flow.paths[1].end, idle: 5., ..still(&flow.paths[1], 1002) };
        flow.paths[0].drivers = [bus].into();
        flow.paths[1].drivers = [me].into();
        flow.paths[1].asks = 5.;
        for step in 1..=300 {
            flow.update(&road, 100. + f64::from(step) * 0.1, false, &[]);
        }
        let waits = |i: usize, name: u64, s: f64| flow.paths[i].drivers.iter().any(|d| d.name == name && d.s <= s);
        assert!(!waits(0, 1001, 110.) && !waits(1, 1002, 131.));
    }
    /// 돌 자리보다 0.25 m 앞의 정지선에 선 버스도, 맞은편 빨간불에 선 차를 스무 초만 기다린다.
    #[test]
    fn a_bus_short_of_its_turn_does_not_wait_for_ever() {
        let road = [
            Arc::new(narrow(0., 0., 1., 0., 103., 5., vec![gate(101.95, 110.95, Rule::Signal, 0, Some(1))])),
            Arc::new(narrow(105., -60., 0., 1., 200., 6., vec![gate(57., 66., Rule::Signal, 1, Some(1))])),
            Arc::new(narrow(108.5, 60., 0., -1., 120., 7., vec![])),
        ];
        assert_eq!((aspect(180.1, 0.), aspect(204., 0.), aspect(204., 1.)), (Aspect::Green, Aspect::Green, Aspect::Red));
        let mut flow = RoadFlow::default();
        flow.look([103., 0.], &[]);
        flow.update(&road, 180., true, &[]);
        let still = |path: &Path, name: u64| Driver { name, v: 0., bike: false, ..car(path, 0., 0., &mut 0) };
        let bus = Driver { kind: RoadVehicle::Blue, half: 5.54, s: 101.95 - 5.54, ..still(&flow.paths[0], 1001) };
        let other = Driver { kind: RoadVehicle::Sedan, half: 2.46, s: 57. - 2.46, ..still(&flow.paths[1], 1002) };
        let turn = *flow.paths[0].turns.iter().find(|t| t.end).unwrap();
        let short = turn.waits(bus.half) - bus.s;
        assert!(turn.path == 2 && (0.2..0.3).contains(&short), "{turn:?} {short}");
        flow.paths[0].drivers = [bus].into();
        flow.paths[1].drivers = [other].into();
        flow.paths[2].drivers.clear();
        let waits = |flow: &RoadFlow| flow.paths[0].drivers.iter().any(|d| d.name == 1001);
        for step in 1..=240 {
            flow.update(&road, 180. + f64::from(step) * 0.1, false, &[]);
            assert!(step > 190 || waits(&flow), "{step}");
        }
        assert!(!waits(&flow));
    }
    /// 한 길의 떨어진 두 자리에 두 차가 합치려고 하면, 줄은 두 자리를 모두 비운다.
    #[test]
    fn a_queue_leaves_room_at_both_merges() {
        let signals = vec![gate(139., 145., Rule::Signal, 0, None), gate(339., 345., Rule::Signal, 0, None)];
        let road = [Arc::new(narrow(0., 0., 1., 0., 600., 5., signals)), Arc::new(narrow(0., 3.5, 1., 0., 131., 6., vec![])), Arc::new(narrow(200., 3.5, 1., 0., 131., 7., vec![]))];
        let mut flow = RoadFlow::default();
        flow.look([231., 0.], &[]);
        flow.update(&road, 40., true, &[]);
        assert!(flow.paths[1..].iter().all(|p| p.merge().is_some_and(|t| t.path == 0)));
        let sedan = |path: &Path, name: u64, s: f64, v: f64| Driver { name, s, v, kind: RoadVehicle::Sedan, half: 2.46, bike: false, ..car(path, 0., 0., &mut 0) };
        // 두 빨간불에 선 차가 두 자리를 막고, 앞자리로 한 대가 달려온다.
        let line = [(1003, 336.4, 0.), (1004, 300., 8.), (1005, 136.4, 0.)].map(|(name, s, v)| sedan(&flow.paths[0], name, s, v));
        let (near, far) = (sedan(&flow.paths[1], 1001, 131., 0.), sedan(&flow.paths[2], 1002, 131., 0.));
        flow.paths[0].drivers = line.into();
        flow.paths[1].drivers = [near].into();
        flow.paths[2].drivers = [far].into();
        for step in 1..=200 {
            flow.update(&road, 40. + f64::from(step) * 0.1, false, &[]);
        }
        let find = |name: u64| flow.paths[0].drivers.iter().find(|d| d.name == name).map(|d| d.s);
        // 달려온 차는 앞차 바로 뒤(329.8 m)까지 가지 않고 합칠 차의 뒤가 될 자리에 선다.
        assert!(find(1004).is_some_and(|s| (320. ..326.).contains(&s)), "{:?}", find(1004));
        assert!(find(1002).is_none() && flow.paths[2].drivers.iter().any(|d| d.name == 1002));
        // 초록불이 되면 그 앞으로 든다.
        for step in 201..=560 {
            flow.update(&road, 40. + f64::from(step) * 0.1, false, &[]);
        }
        let find = |name: u64| flow.paths[0].drivers.iter().find(|d| d.name == name).map(|d| d.s);
        assert!(find(1002).zip(find(1004)).is_some_and(|(a, b)| a > b), "{:?} {:?}", find(1002), find(1004));
    }
    /// 옆 길의 이음이 꺾인 데서 끝나는 차로도, 두 토막 사이의 틈에 빠지지 않고 그 길에 합친다.
    #[test]
    fn a_lane_that_ends_beside_a_bent_joint_merges() {
        let (dz, dx) = 0.13f64.sin_cos();
        let next = TrafficLane { offset: 200., ..narrow(200., 0., dx, dz, 400., 5., vec![]) };
        let road = [Arc::new(narrow(0., 0., 1., 0., 200., 5., vec![])), Arc::new(next), Arc::new(narrow(0., -3.5, 1., 0., 200.2, 6., vec![]))];
        let paths = routes(&road);
        assert_eq!(paths.iter().map(|p| p.links.len()).collect::<Vec<_>>(), [2, 1]);
        // 끝점은 앞 토막의 끝을 지났고 다음 토막의 시작에는 못 미친다.
        let (tail, joint) = (paths[1].spot(paths[1].end), paths[0].spot(200.));
        let gap = [tail.at.x - joint.at.x, tail.at.z - joint.at.z];
        assert!(gap[0] > 0. && gap[0] * dx + gap[1] * dz < 0., "{gap:?}");
        let (list, dead) = &turns(&paths, &[])[1];
        assert!(!dead && list.iter().any(|t| t.end && t.side && t.path == 0), "{list:?}");
    }
    /// 조각이 버려져도, 거기서 삐져나온 토막 위의 차와 거기로 돌던 차는 보이는 동안 없어지지 않는다. 조각이 다시 와도 같다.
    #[test]
    fn a_dropped_tile_does_not_take_the_cars_in_sight() {
        use crate::scene::road_traffic::vehicle_pose;
        for bends in [true, false] {
            let road = [Arc::new(narrow(0., 0., 1., 0., 103., 5., vec![])), Arc::new(narrow(105., -60., 0., 1., 290., 6., vec![]))];
            let again: Vec<Lane> = road.iter().map(|lane| Arc::new(TrafficLane::clone(lane))).collect();
            let eye = [-380., 0.];
            let away = |p: [f64; 2]| js::hypot(&[p[0] - eye[0], p[1] - eye[1]]);
            let mut flow = RoadFlow::default();
            flow.look(eye, &[]);
            flow.update(&road, 100., true, &[]);
            let turn = *flow.paths[0].turns.iter().find(|t| t.end).unwrap();
            assert_eq!(turn.path, 1);
            let bend = flow.paths[1].bend(flow.paths[0].spot(turn.at), &turn);
            let (s, bend) = if bends { (bend.from() + 1., Some(bend)) } else { (40., None) };
            let me = Driver { name: 1001, s, bend, kind: RoadVehicle::Sedan, half: 2.46, bike: false, ..car(&flow.paths[1], 0., 0., &mut 0) };
            flow.paths[0].drivers.clear();
            flow.paths[1].drivers = [me].into();
            let mut last: Option<[f64; 2]> = None;
            for step in 0..300 {
                // 가로지르는 길의 조각이 없어졌다가 6초 뒤에 3초 동안 다시 있다.
                let lanes = if step / 30 == 2 { &again[..] } else { &road[..1] };
                flow.look(eye, &[]);
                flow.update(lanes, 100.1 + f64::from(step) * 0.1, step % 30 == 0, &[]);
                let now = flow.vehicles().find(|v| v.name == 1001).map(|v| vehicle_pose(&v).0).map(|p| [p.x, p.z]);
                match (last, now) {
                    (Some(p), Some(q)) => assert!(js::hypot(&[p[0] - q[0], p[1] - q[1]]) < 1.5, "{bends} {step}: {p:?} {q:?}"),
                    (Some(p), None) => assert!(away(p) > SIGHT - 2., "{bends} {step}: {p:?}에서 없어짐"),
                    (None, Some(_)) => assert_eq!(step, 0, "{bends}: 다시 나옴"),
                    (None, None) => assert!(step > 0, "{bends}: 조각과 함께 없어짐"),
                }
                last = now;
            }
            assert!(last.is_none(), "{bends}: {last:?}");
        }
    }
    /// 마주 오는 차로를 넘어 합치는 차는 곧게 오는 차를 먼저 보낸다. 선 차는 기다리지 않는다.
    #[test]
    fn a_merging_car_lets_the_oncoming_car_pass_first() {
        let road = [Arc::new(narrow(0., 0., 1., 0., 131., 5., vec![])), Arc::new(narrow(0., 7., 1., 0., 400., 6., vec![])), Arc::new(narrow(400., 3.5, -1., 0., 400., 7., vec![]))];
        for (x, v, goes) in [(175., 8., false), (175., 0., true), (250., 8., true)] {
            let mut flow = RoadFlow::default();
            flow.look([131., 0.], &[]);
            flow.update(&road, 100., true, &[]);
            assert!(flow.paths[0].merge().is_some_and(|t| t.path == 1));
            let sedan = |path: &Path, name: u64, s: f64, v: f64| Driver { name, s, v, kind: RoadVehicle::Sedan, half: 2.46, bike: false, ..car(path, 0., 0., &mut 0) };
            let me = sedan(&flow.paths[0], 1001, 131., 0.);
            let other = sedan(&flow.paths[2], 1002, 400. - x, v);
            flow.paths[0].drivers = [me].into();
            flow.paths[1].drivers.clear();
            flow.paths[2].drivers = [other].into();
            flow.update(&road, 100.1, false, &[]);
            assert_eq!(flow.paths[1].drivers.iter().any(|d| d.name == 1001), goes, "{x} {v}");
        }
    }
    /// 늦게 온 조각의 길에는 보이는 데에 차가 생기지 않고, 먼 쪽에서 달려 들어온다.
    #[test]
    fn a_late_tile_fills_only_out_of_sight() {
        use crate::scene::road_traffic::vehicle_pose;
        let road = [Arc::new(narrow(-900., 0., 1., 0., 1100., 5., vec![])), Arc::new(narrow(900., 50., -1., 0., 600., 6., vec![]))];
        let away = |p: &[f64; 2]| js::hypot(&[p[0], p[1] - 10.]);
        let mut flow = RoadFlow::default();
        let mut last: HashMap<u64, [f64; 2]> = HashMap::new();
        let (mut far, mut came) = (0, 0);
        for step in 0..600 {
            flow.look([0., 10.], &[]);
            let lanes = if step < 10 { &road[..1] } else { &road[..] };
            flow.update(lanes, 100. + f64::from(step) * 0.1, step == 0 || step == 10, &[]);
            let now: HashMap<u64, [f64; 2]> = flow.vehicles().map(|v| (v.name, vehicle_pose(&v).0)).map(|(name, p)| (name, [p.x, p.z])).collect();
            for (name, p) in now.iter().filter(|_| step > 0) {
                assert!(last.contains_key(name) || away(p) > SIGHT - 2., "{step}: {p:?}에서 생김");
                far += usize::from(step == 10 && p[1] > 40.);
                came += usize::from(p[1] > 40. && away(p) < SIGHT && last.get(name).is_some_and(|q| away(q) >= SIGHT));
            }
            last = now;
        }
        assert!(far > 3 && came > 3, "{far} {came}");
    }
    /// 하늘을 빨리 날 때는 조각이 늘 늦으므로, 온 길에 바로 차가 있다. 열차의 빠르기에서는 비워 둔다.
    #[test]
    fn a_fast_flight_does_not_see_empty_roads() {
        let road = [Arc::new(narrow(-300., 0., 1., 0., 600., 5., vec![])), Arc::new(narrow(300., 50., -1., 0., 600., 6., vec![]))];
        for (speed, filled) in [(250., true), (30., false)] {
            let mut flow = RoadFlow::default();
            for step in 0..3 {
                flow.look([f64::from(step) * 0.1 * speed, 10.], &[]);
                let lanes = if step < 2 { &road[..1] } else { &road[..] };
                flow.update(lanes, 100. + f64::from(step) * 0.1, step != 1, &[]);
            }
            let there = flow.vehicles().any(|v| crate::scene::road_traffic::vehicle_pose(&v).0.z > 40.);
            assert_eq!(there, filled, "{speed}");
        }
    }
    /// 되돌아 드는 차는 굽이에서 느려지는 동안 닿을 차까지 본다.
    #[test]
    fn turning_back_looks_as_far_as_it_takes() {
        let span = RoadSpan { x: 0., z: 0., dx: 1., dz: 0., length: 300., a: 0., b: 0., width: 6.5, forward: 1., back: 1., freeway: false, salt: 5., offset: 0., entry: 0., exit: 0. };
        let road: Vec<Lane> = lanes(&span).into_iter().chain([narrow(303., -200., 0., 1., 400., 6., vec![])]).map(Arc::new).collect();
        let mut paths = routes(&road);
        let find = |paths: &[Path], salt: f64, sign: f64| paths.iter().position(|p| p.links[0].lane.salt == salt && p.links[0].lane.sign == sign).unwrap();
        let (from, to, across) = (find(&paths, 5., 1.), find(&paths, 5., -1.), find(&paths, 6., 1.));
        let sedan = |path: &Path, name: u64, s: f64, v: f64| Driver { name, s, v, kind: RoadVehicle::Sedan, half: 2.46, bike: false, ..car(path, 0., 0., &mut 0) };
        let me = sedan(&paths[from], 1001, paths[from].end, 0.);
        let turn = Turn { at: paths[from].end, path: to, to: paths[to].start + 1., arc: 10., speed: 3., end: true, radius: None, side: false };
        let bend = paths[to].bend(paths[from].spot(me.s), &turn);
        // 8 m/s로 오는 차가 4초 남짓 뒤에 그 앞을 지난다.
        let other = sedan(&paths[across], 1002, 164., 8.);
        paths.iter_mut().for_each(|p| p.drivers.clear());
        paths[from].drivers = [me].into();
        paths[across].drivers = [other].into();
        let mut field = Field::default();
        field.fill(&paths, &[]);
        assert!(!field.swept(&paths[from], from, &me, to, &bend, false));
        paths[across].drivers[0].v = 0.;
        field.fill(&paths, &[]);
        assert!(field.swept(&paths[from], from, &me, to, &bend, false));
    }
    /// 빨간불에 선 차는 기다린 시간은 간직해도 새 길의 자리를 맡아 두지 않는다.
    #[test]
    fn a_red_light_gives_up_the_claim() {
        let road = [Arc::new(narrow(0., 0., 1., 0., 260., 5., vec![gate(100., 120., Rule::Signal, 0, Some(1))]))];
        let mut flow = RoadFlow::default();
        flow.update(&road, 40., true, &[]);
        assert_eq!(aspect(40., 0.), Aspect::Red);
        let path = &mut flow.paths[0];
        let me = car(path, 0., 0., &mut 1000);
        path.drivers = [Driver { s: 99.9 - me.half, v: 0., starved: 20., need: 127., ..me }].into();
        flow.update(&road, 40.1, false, &[]);
        let there = flow.paths[0].drivers.iter().find(|d| d.name == me.name).map(|d| (d.starved, d.need.is_finite()));
        assert_eq!(there, Some((20., false)));
    }
    /// 오래 기다린 옆길의 차를 들여보낸 큰길의 차는, 그 차가 교차로를 비울 때까지 들어가지 않는다.
    #[test]
    fn the_avenue_waits_until_the_admitted_car_is_out() {
        let main = TrafficLane { spacing: 24., ..narrow(-300., 0., 1., 0., 600., 5., vec![gate(290., 312., Rule::Major, 0, Some(1))]) };
        let side = narrow(0., -200., 0., 1., 400., 6., vec![gate(190., 212., Rule::Yield, 1, Some(1))]);
        let road = [Arc::new(main), Arc::new(side)];
        let mut flow = RoadFlow::default();
        let (mut both, mut entered) = (0, 0);
        for step in 0..6000 {
            flow.update(&road, 100. + f64::from(step) * 0.1, step == 0, &[]);
            let inside: Vec<usize> = flow.inside().map(|(_, axis, ..)| axis).collect();
            both += usize::from(inside.contains(&0) && inside.contains(&1));
            entered += usize::from(inside.contains(&1));
        }
        // 그 뒤를 바짝 따라 든 차와는 조금 겹친다. 고치기 전에는 옆길의 차가 든 동안 늘 겹쳤다.
        assert!(both * 3 < entered && entered > 300, "{both} {entered}");
    }
    /// 새 길의 교차로 안으로 돌아 드는 차는, 거기를 다 비울 자리가 있고 더 오래 기다린 차가 없을 때만 든다.
    #[test]
    fn a_turning_car_needs_room_beyond_the_junction() {
        let lane = Arc::new(narrow(0., 0., 1., 0., 400., 5., vec![gate(100., 120., Rule::Signal, 0, Some(1))]));
        let mut to = routes(&[lane]).remove(0);
        let turn = Turn { at: 50., path: 0, to: 110., arc: 10., speed: 5., end: false, radius: Some(6.), side: false };
        let mut born = 0;
        let me = car(&to, 0., 0., &mut born);
        let half = me.half;
        assert!(to.drains(&turn, half) && to.yields(&turn, &me));
        let front = Driver { s: 128., v: 0., half, rear: 200., ..car(&to, 1., 0., &mut born) };
        let room = |to: &mut Path, d: Driver| {
            to.drivers = [d].into();
            to.drains(&turn, half)
        };
        // 필요한 자리는 120 + 2 half + 2부터다.
        assert!(!room(&mut to, front));
        assert!(room(&mut to, Driver { v: 8., ..front }));
        assert!(!room(&mut to, Driver { v: 8., rear: 121., ..front }));
        // 정지선에서 자리를 기다리는 차.
        to.drivers = [Driver { s: 95., v: 0., starved: 30., need: 127., ..front }].into();
        assert!(!to.yields(&turn, &me) && to.yields(&turn, &Driver { idle: 40., ..me }));
    }
    /// 한 자리에 합치는 두 길은 오래 청한 쪽이 먼저고, 되돌아 드는 차도 틈을 청한다.
    #[test]
    fn whoever_asked_longest_merges_first() {
        let lane = |z: f64, salt: f64| Arc::new(narrow(0., z, 1., 0., 400., salt, vec![]));
        let mut paths: Vec<Path> = [lane(0., 5.), lane(3.5, 6.), lane(7., 7.)].iter().flat_map(|l| routes(&[l.clone()])).collect();
        let turn = Turn { at: 398., path: 2, to: 300., arc: 14., speed: 3., end: true, radius: None, side: false };
        (paths[0].turns, paths[1].turns) = (vec![turn], vec![Turn { to: 304., ..turn }]);
        (paths[0].asks, paths[1].asks) = (3., 8.);
        assert!(!first(&paths, 0) && first(&paths, 1) && first(&paths, 2));
        paths[1].asks = 3.;
        assert!(first(&paths, 0) && !first(&paths, 1));
        // 먼 자리로 옮겨 가는 길과는 다투지 않는다.
        paths[1].turns[0].to = 340.;
        assert!(first(&paths, 0) && first(&paths, 1));
        let me = car(&paths[0], 0., 390., &mut 0);
        assert!(paths[0].asking(&me).is_some());
        paths[0].turns[0].radius = Some(6.);
        assert!(paths[0].asking(&me).is_none());
    }
    /// 막다른 좁은 길에서 되돌아 드는 차는 사람이 몰 만한 빠르기로 돈다.
    #[test]
    fn cars_turn_back_no_faster_than_they_can() {
        use crate::scene::road_traffic::vehicle_pose;
        let span = RoadSpan { x: 0., z: 0., dx: 1., dz: 0., length: 300., a: 0., b: 0., width: 6.5, forward: 1., back: 1., freeway: false, salt: 5., offset: 0., entry: 0., exit: 0. };
        let road: Vec<Lane> = lanes(&span).into_iter().map(Arc::new).collect();
        let mut flow = RoadFlow::default();
        let mut last: HashMap<u64, f64> = HashMap::new();
        let mut turned = 0;
        for step in 0..3600 {
            flow.look([150., 0.], &[]);
            flow.update(&road, 500. + f64::from(step) / 60., step == 0, &[]);
            let now: HashMap<u64, f64> = flow.vehicles().map(|v| (v.name, vehicle_pose(&v).2)).collect();
            for (name, yaw) in &now {
                let Some(before) = last.get(name) else { continue };
                let by = js::abs(js::atan2(js::sin(yaw - before), js::cos(yaw - before)));
                assert!(by * 60. < 1.5, "{step}: 초에 {} rad", by * 60.);
                turned += usize::from(by > 1e-4);
            }
            last = now;
        }
        assert!(turned > 60, "{turned}");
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
