//! `src/scene/road-flow.ts`.
use super::bus_routes::get_bus_route;
use super::road_models::RoadVehicle;
use super::road_traffic::TrafficLane;
use super::street_signals::SignalSite;
use crate::js;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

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
    } else if r >= 35 {
        RoadVehicle::Kia
    } else {
        RoadVehicle::Sedan
    };
    (kind, seed)
}
/// Bumper clearance from the model centre, shared by queue and collision tests.
pub fn vehicle_half(kind: RoadVehicle) -> f64 {
    match kind {
        RoadVehicle::Sedan | RoadVehicle::Suv | RoadVehicle::Taxi => 2.46,
        RoadVehicle::Kia => 2.47,
        RoadVehicle::Truck => 2.60,
        RoadVehicle::Van => 2.65,
        RoadVehicle::Blue | RoadVehicle::Green => 5.54,
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Driver {
    s: f64,
    v: f64,
    half: f64,
    kind: RoadVehicle,
    seed: u32,
    route: Option<&'static str>,
}
#[derive(Clone, Copy)]
struct Gate {
    stop: f64,
    axis: f64,
    clear: f64,
    /// A level crossing instead of a signal.
    rail: Option<usize>,
}
impl Gate {
    fn aspect(&self, time: f64, shut: &[bool]) -> Aspect {
        match self.rail {
            Some(i) if shut.get(i).is_some_and(|s| *s) => Aspect::Red,
            Some(_) => Aspect::Green,
            None => aspect(time, self.axis),
        }
    }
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
    /// `gates.find(…)` hands out the gate itself, but only its axis is read.
    source: Option<f64>,
    /// Front of the queue first.
    drivers: VecDeque<Driver>,
    start: f64,
    end: f64,
    interval: f64,
    spawn: f64,
    speed: f64,
}
fn start(lane: &TrafficLane) -> f64 {
    if lane.sign > 0. {
        lane.offset
    } else {
        -lane.offset - lane.length
    }
}
fn car(path: &Path, id: f64, s: f64) -> Driver {
    let (kind, seed) = vehicle_kind(&path.links[0].lane, id);
    let mut vehicle = Driver { s, v: path.speed, half: vehicle_half(kind), kind, seed, route: None };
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

/// Signed chainage increases in the direction of travel. Reconnect the
/// short OSM edges before placing a stop bar or queue on the upstream link.
fn routes(lanes: &[Lane]) -> Vec<Path> {
    // Chains in the order of their first lane.
    let mut groups: Vec<Vec<&Lane>> = vec![];
    let mut at: HashMap<u64, usize> = HashMap::new();
    let mut crossings: Vec<&Crossing> = vec![];
    let mut seen = HashSet::new();
    for lane in lanes {
        if let Some(c) = &lane.crossing
            && seen.insert(Arc::as_ptr(c))
        {
            crossings.push(c);
        }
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
                    start: s,
                    end,
                    speed: lane.speed,
                    interval: 0.,
                    spawn: 0.,
                    source: None,
                });
            }
            let path = paths.last_mut().unwrap();
            path.links.push(Link { lane: (*lane).clone(), start: s, end });
            path.end = end;
            if let Some(stop) = lane.stop {
                let stop = stop * lane.sign;
                let axis = || lane.crossing.as_ref().map_or((js::abs(lane.dx) < js::abs(lane.dz)) as u32 as f64, |c| c.axis());
                match path.gates.last_mut() {
                    Some(last) if stop - last.stop < 38. && last.rail.is_none() && lane.rail.is_none() => last.clear = stop + 8.,
                    _ => {
                        let clear = stop + lane.rail.map_or(8., |(_, clear)| clear);
                        path.gates.push(Gate { stop, axis: axis(), clear, rail: lane.rail.map(|(site, _)| site) });
                    }
                }
            }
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
    // A route may begin inside a junction if the upstream map has a
    // different lane count. Keep its source idle while the gate is shut.
    for path in &mut paths {
        path.source = path.gates.iter().find(|g| g.rail.is_none() && g.stop < path.start + 6. && g.clear > path.start - 6.).map(|g| g.axis);
        let lane = &path.links[0].lane;
        if path.source.is_some() || lane.freeway {
            continue;
        }
        // A change of lane count can break an OSM way in the middle of a
        // zebra (Saechang-ro, Yongsan). Project just the new source onto
        // nearby parallel crossings. Do not stop traffic on a flyover.
        let TrafficLane { q, dx, dz, sign, .. } = **lane;
        let edge = if sign > 0. { 0. } else { lane.length };
        let t = edge + q * if sign > 0. { js::tan(lane.entry * 0.5) } else { -js::tan(lane.exit * 0.5) };
        let (x, z) = (lane.x + t * dx - q * dz, lane.z + t * dz + q * dx);
        let y = if sign > 0. { lane.a } else { lane.b };
        for c in &crossings {
            if js::abs(c.x - x) > 26. || js::abs(c.z - z) > 26. || js::abs(c.y - y) > 2.6 {
                continue;
            }
            if js::abs(c.dx * dx + c.dz * dz) < 0.88 {
                continue;
            }
            let along = (x - c.x) * c.dx + (z - c.z) * c.dz;
            let across = (z - c.z) * c.dx - (x - c.x) * c.dz;
            if js::abs(along) > 8. || js::abs(across) > c.width * 0.5 + 1.35 {
                continue;
            }
            path.source = Some(c.axis());
            break;
        }
    }
    paths
}
fn advance(path: &mut Path, time: f64, dt: f64, shut: &[bool]) {
    let speed = path.speed;
    // Do not admit traffic onto a link that is already full.
    let room = path.drivers.back().is_none_or(|tail| tail.s - path.start > tail.half + 11.);
    if time >= path.spawn && room && path.source.is_none_or(|axis| aspect(time, axis) == Aspect::Green) {
        let next = car(path, js::floor(time / path.interval), path.start);
        path.drivers.push_back(next);
        path.spawn = time + path.interval;
    }
    let Path { drivers, gates, .. } = path;
    let mut ahead: Option<(f64, f64, f64)> = None;
    // The gates from here on are in front of the driver.
    let mut gate = gates.len();
    for driver in drivers.iter_mut() {
        let front = driver.s + driver.half;
        while gate > 0 && gates[gate - 1].stop >= front - 0.01 {
            gate -= 1;
        }
        let gap = ahead.map_or(f64::INFINITY, |(s, _, half)| s - half - front - 1.86);
        let mut limit = f64::INFINITY;
        if let Some(next) = gates.get(gate) {
            let d = next.stop - front;
            // Clear the whole crosswalk before entering a blocked junction.
            let blocked = ahead.is_some_and(|(s, v, half)| s - half < next.clear + 2. * driver.half + 2. && v < 3.);
            let light = next.aspect(time, shut);
            if blocked || light == Aspect::Red || light == Aspect::Amber && d >= driver.v * driver.v / 7.6 {
                limit = js::max(0., d);
            }
        }
        let follow =
            ahead.map_or(f64::INFINITY, |(_, v, _)| js::min(js::max(0., gap) * 0.79, js::sqrt(js::max(0., js::pow(v, 2.) + 6.6 * gap))));
        let target = js::min(js::min(speed, follow), js::sqrt(6.5 * limit));
        driver.v = js::min(target, driver.v + dt * if driver.half > 4. { 1.48 } else { 2.28 });
        driver.s += js::max(0., js::min(js::min(driver.v * dt, limit), gap));
        ahead = Some((driver.s, driver.v, driver.half));
    }
    while drivers.front().is_some_and(|d| d.s >= path.end) {
        drivers.pop_front();
    }
}

/// One vehicle on the road.
#[derive(Clone, Copy)]
pub struct Visit<'a> {
    pub lane: &'a TrafficLane,
    /// Share of the lane's length, in the direction of the map.
    pub t: f64,
    pub kind: RoadVehicle,
    pub seed: u32,
    pub braking: bool,
    pub route: Option<&'static str>,
}
pub struct RoadFlow {
    paths: Vec<Path>,
    time: f64,
}
impl Default for RoadFlow {
    fn default() -> Self {
        Self { paths: vec![], time: f64::NAN }
    }
}
impl RoadFlow {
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
            let before = std::mem::replace(&mut self.paths, routes(lanes));
            let mut old = HashMap::new();
            if !reset {
                for (i, path) in before.iter().enumerate() {
                    old.extend(path.links.iter().map(|link| (Arc::as_ptr(&link.lane), i)));
                }
            }
            for path in &mut self.paths {
                let lane = path.links[0].lane.clone();
                path.interval = if path.gates.iter().all(|g| g.rail.is_some()) { lane.spacing / path.speed } else { 8.1 + lane.lane * 0.27 };
                // A tile stream may merge two chains. Keep the vehicles from
                // both halves, not just the first link in the new chain.
                let mut previous: Vec<usize> = vec![];
                for link in &path.links {
                    if let Some(i) = old.get(&Arc::as_ptr(&link.lane))
                        && !previous.contains(i)
                    {
                        previous.push(*i);
                    }
                }
                if !previous.is_empty() {
                    for section in previous.iter().map(|i| &before[*i]) {
                        let inside = |driver: &&Driver| driver.s >= path.start && driver.s < path.end;
                        path.drivers.extend(section.drivers.iter().filter(inside));
                        path.spawn = js::max(path.spawn, section.spawn);
                    }
                    if previous.len() > 1 {
                        js::sort_by(path.drivers.make_contiguous(), |a, b| b.s - a.s);
                    }
                    continue;
                }
                let warm = if !path.gates.is_empty() || path.source.is_some() { 41. } else { 0. };
                let spacing = path.interval * path.speed;
                let offset = ((lane.phase + (time - warm) * path.speed) % spacing + spacing) % spacing;
                let mut s = path.start + offset;
                while s < path.end {
                    let next = car(path, js::round((s - time * path.speed) / spacing), s);
                    path.drivers.push_front(next);
                    s += spacing;
                }
                path.spawn = time - warm + path.interval - offset / path.speed;
                for step in 0..(warm * 4.) as usize {
                    advance(path, time - warm + step as f64 * 0.25, 0.25, shut);
                }
            }
        }
        if !reset && time > then {
            let steps = ((time - then) * 10.).ceil();
            let dt = (time - then) / steps;
            for path in &mut self.paths {
                for i in 1..=steps as usize {
                    advance(path, then + dt * i as f64, dt, shut);
                }
            }
        }
        self.time = time;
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
                    lane,
                    t: if lane.sign > 0. { t } else { 1. - t },
                    kind: car.kind,
                    seed: car.seed,
                    braking: car.v < path.speed * 0.64,
                    route: car.route,
                }
            })
        })
    }
}
