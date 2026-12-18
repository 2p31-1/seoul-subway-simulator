//! `src/scene/road-flow.ts`.
use super::bus_routes::get_bus_route;
use super::road_models::RoadVehicle;
use super::road_traffic::TrafficLane;
use super::street_signals::SignalSite;
use crate::js::{self, Map, Set};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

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
pub type Crossing = Rc<SignalSite>;

pub fn vehicle_kind(lane: &TrafficLane, id: f64) -> (RoadVehicle, u32) {
    const K: i32 = 0x45d9f3b;
    let mix = js::imul(js::to_int32(id), 34123);
    let mut seed = js::imul(js::to_int32(lane.salt + lane.lane * 2131. + mix as f64 + lane.sign * 163.), K);
    seed = js::imul(seed ^ ((seed as u32 >> 16) as i32), K);
    let seed = seed as u32;
    let r = seed % 100;
    // Illustrative mix, with delivery vehicles concentrated in the right lane.
    let kind = if lane.bus && r < 9 {
        if r < 6 { RoadVehicle::Blue } else { RoadVehicle::Green }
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
struct Driver {
    s: f64,
    v: f64,
    half: f64,
    kind: RoadVehicle,
    seed: u32,
    route: Option<String>,
}
#[derive(Clone, Copy)]
struct Gate {
    stop: f64,
    axis: f64,
    clear: f64,
}
type Lane = Rc<RefCell<TrafficLane>>;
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
    /// Front of the queue first. A driver may pass from an old path to a
    /// new one, and for a moment belong to both.
    drivers: std::collections::VecDeque<Rc<RefCell<Driver>>>,
    start: f64,
    end: f64,
    interval: f64,
    spawn: f64,
    speed: f64,
}
fn start(lane: &TrafficLane) -> f64 {
    if lane.sign > 0. { lane.offset } else { -lane.offset - lane.length }
}
fn car(path: &Path, id: f64, s: f64) -> Rc<RefCell<Driver>> {
    let (kind, seed) = vehicle_kind(&path.links[0].lane.borrow(), id);
    let mut vehicle = Driver { s, v: path.speed, half: vehicle_half(kind), kind, seed, route: None };
    // Choose from stops near the actual spawn position only once. A change
    // of OSM edge, a stream update or a LOD switch must not repaint the bus.
    if matches!(kind, RoadVehicle::Blue | RoadVehicle::Green) {
        let link = path.links.iter().find(|link| s < link.end).unwrap_or(path.links.last().unwrap());
        let lane = link.lane.borrow();
        let TrafficLane { x, z, dx, dz, q, sign, .. } = *lane;
        let d = if sign > 0. { s - link.start } else { link.end - s };
        let (px, pz) = (x + dx * d - dz * q, z + dz * d + dx * q);
        let route = |kind: RoadVehicle| get_bus_route(px, pz, kind == RoadVehicle::Blue, seed as f64).map(str::to_owned);
        vehicle.route = route(kind);
        if vehicle.route.as_deref().unwrap_or("").is_empty() {
            let alternate = if kind == RoadVehicle::Blue { RoadVehicle::Green } else { RoadVehicle::Blue };
            vehicle.route = route(alternate);
            if !vehicle.route.as_deref().unwrap_or("").is_empty() {
                vehicle.kind = alternate;
            }
        }
    }
    Rc::new(RefCell::new(vehicle))
}

/// Signed chainage increases in the direction of travel. Reconnect the
/// short OSM edges before placing a stop bar or queue on the upstream link.
fn routes(tiles: &[Vec<Lane>]) -> Vec<Path> {
    let mut groups: Map<js::Num, Vec<Lane>> = Map::new();
    let mut crossings: Set<ByAddress> = Set::new();
    for lane in tiles.iter().flatten() {
        let l = lane.borrow();
        if let Some(c) = &l.crossing {
            crossings.add(ByAddress(c.clone()));
        }
        let key = l.salt * 32. + l.lane * 2. + (l.sign < 0.) as i32 as f64;
        groups.entry(js::Num(key), Vec::new).push(lane.clone());
    }
    let mut paths: Vec<Path> = vec![];
    for lanes in groups.values_mut() {
        js::sort_by(lanes, |a, b| start(&a.borrow()) - start(&b.borrow()));
        let mut path: Option<Path> = None;
        for handle in lanes.iter() {
            let lane = handle.borrow();
            let s = start(&lane);
            let end = s + lane.length;
            let joined = path.as_ref().is_some_and(|path| {
                let prev = path.links.last().unwrap().lane.borrow();
                let reach = |l: &TrafficLane, d: f64, on: bool| if on { d * l.length } else { 0. };
                !(js::abs(path.end - s) > 0.23
                    || js::hypot(&[
                        prev.x + reach(&prev, prev.dx, lane.sign > 0.) - lane.x - reach(&lane, lane.dx, lane.sign < 0.),
                        prev.z + reach(&prev, prev.dz, lane.sign > 0.) - lane.z - reach(&lane, lane.dz, lane.sign < 0.),
                    ]) > 1.)
            });
            if !joined {
                paths.extend(path.take());
                path = Some(Path {
                    links: vec![],
                    drivers: Default::default(),
                    gates: vec![],
                    start: s,
                    end,
                    speed: lane.speed,
                    interval: 0.,
                    spawn: 0.,
                    source: None,
                });
            }
            let path = path.as_mut().unwrap();
            path.links.push(Link { lane: handle.clone(), start: s, end });
            path.end = end;
            if let Some(stop) = lane.stop {
                let stop = stop * lane.sign;
                match path.gates.last_mut() {
                    Some(last) if stop - last.stop < 38. => last.clear = stop + 8.,
                    _ => path.gates.push(Gate {
                        stop,
                        axis: lane
                            .crossing
                            .as_ref()
                            .map_or((js::abs(lane.dx) < js::abs(lane.dz)) as i32 as f64, |c| c.axis.get()),
                        clear: stop + 8.,
                    }),
                }
            }
        }
        paths.extend(path);
    }
    // A route may begin inside a junction if the upstream map has a
    // different lane count. Keep its source idle while the gate is shut.
    for path in &mut paths {
        path.source = path.gates.iter().find(|g| g.stop < path.start + 6. && g.clear > path.start - 6.).map(|g| g.axis);
        let lane = path.links[0].lane.borrow();
        if path.source.is_some() || lane.freeway {
            continue;
        }
        // A change of lane count can break an OSM way in the middle of a
        // zebra (Saechang-ro, Yongsan). Project just the new source onto
        // nearby parallel crossings. Do not stop traffic on a flyover.
        let TrafficLane { q, dx, dz, sign, .. } = *lane;
        let edge = if sign > 0. { 0. } else { lane.length };
        let t = edge + q * if sign > 0. { js::tan(lane.entry * 0.5) } else { -js::tan(lane.exit * 0.5) };
        let (x, z) = (lane.x + t * dx - q * dz, lane.z + t * dz + q * dx);
        let y = if sign > 0. { lane.a } else { lane.b };
        for ByAddress(c) in crossings.keys() {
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
            path.source = Some(c.axis.get());
            break;
        }
    }
    paths
}
/// A crossing as a key of `Map` and `Set`.
#[derive(Clone)]
pub struct ByAddress(pub Crossing);
impl PartialEq for ByAddress {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for ByAddress {}
impl std::hash::Hash for ByAddress {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        Rc::as_ptr(&self.0).hash(state);
    }
}

fn advance(path: &mut Path, time: f64, dt: f64) {
    let speed = path.speed;
    // Do not admit traffic onto a link that is already full.
    let room = path.drivers.back().is_none_or(|tail| {
        let tail = tail.borrow();
        tail.s - path.start > tail.half + 11.
    });
    if time >= path.spawn && room && path.source.is_none_or(|axis| aspect(time, axis) == Aspect::Green) {
        let next = car(path, js::floor(time / path.interval), path.start);
        path.drivers.push_back(next);
        path.spawn = time + path.interval;
    }
    let Path { drivers, gates, .. } = path;
    let mut ahead: Option<(f64, f64, f64)> = None;
    // The gates from here on are in front of the driver.
    let mut gate = gates.len();
    for driver in drivers.iter() {
        let driver = &mut *driver.borrow_mut();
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
            let light = aspect(time, next.axis);
            if blocked || light == Aspect::Red || light == Aspect::Amber && d >= driver.v * driver.v / 7.6 {
                limit = js::max(0., d);
            }
        }
        let follow = ahead.map_or(f64::INFINITY, |(_, v, _)| {
            js::min(js::max(0., gap) * 0.79, js::sqrt(js::max(0., js::pow(v, 2.) + 6.6 * gap)))
        });
        let target = js::min(js::min(speed, follow), js::sqrt(6.5 * limit));
        driver.v = js::min(target, driver.v + dt * if driver.half > 4. { 1.48 } else { 2.28 });
        driver.s += js::max(0., js::min(js::min(driver.v * dt, limit), gap));
        ahead = Some((driver.s, driver.v, driver.half));
    }
    while drivers.front().is_some_and(|d| d.borrow().s >= path.end) {
        drivers.pop_front();
    }
}

/// One vehicle as `RoadFlow::each` shows it.
pub struct Visit<'a> {
    pub lane: &'a TrafficLane,
    pub t: f64,
    pub kind: RoadVehicle,
    pub seed: u32,
    pub braking: bool,
    pub route: Option<&'a str>,
}
pub struct RoadFlow {
    paths: Vec<Path>,
    time: Cell<f64>,
}
impl Default for RoadFlow {
    fn default() -> Self {
        Self { paths: vec![], time: Cell::new(f64::NAN) }
    }
}
impl RoadFlow {
    pub fn update(&mut self, tiles: &[Vec<Lane>], time: f64, rebuild: bool) {
        if !time.is_finite() {
            return;
        }
        let then = self.time.get();
        // Also true before the first update, when the time is NaN.
        let reset = then.is_nan() || time < then || time - then > 15.;
        if rebuild || reset {
            let before = std::mem::replace(&mut self.paths, routes(tiles));
            let mut old = std::collections::HashMap::new();
            if !reset {
                for (i, path) in before.iter().enumerate() {
                    for link in &path.links {
                        old.insert(Rc::as_ptr(&link.lane), i);
                    }
                }
            }
            for path in &mut self.paths {
                let (number, spacing, origin) = {
                    let lane = path.links[0].lane.borrow();
                    (lane.lane, lane.spacing, lane.phase)
                };
                path.interval = if path.gates.is_empty() { spacing / path.speed } else { 8.1 + number * 0.27 };
                if !old.is_empty() {
                    // A tile stream may merge two chains. Keep the vehicles from
                    // both halves, not just the first link in the new chain.
                    let mut previous: Set<usize> = Set::new();
                    for link in &path.links {
                        if let Some(i) = old.get(&Rc::as_ptr(&link.lane)) {
                            previous.add(*i);
                        }
                    }
                    if !previous.is_empty() {
                        for i in previous.keys() {
                            let section = &before[*i];
                            for driver in &section.drivers {
                                let s = driver.borrow().s;
                                if s >= path.start && s < path.end {
                                    path.drivers.push_back(driver.clone());
                                }
                            }
                            path.spawn = js::max(path.spawn, section.spawn);
                        }
                        if previous.size() > 1 {
                            js::sort_by(path.drivers.make_contiguous(), |a, b| b.borrow().s - a.borrow().s);
                        }
                        continue;
                    }
                }
                let warm = if !path.gates.is_empty() || path.source.is_some() { 41. } else { 0. };
                let spacing = path.interval * path.speed;
                let offset = ((origin + (time - warm) * path.speed) % spacing + spacing) % spacing;
                let mut s = path.start + offset;
                while s < path.end {
                    let next = car(path, js::round((s - time * path.speed) / spacing), s);
                    path.drivers.push_front(next);
                    s += spacing;
                }
                path.spawn = time - warm + path.interval - offset / path.speed;
                for step in 0..(warm * 4.) as usize {
                    advance(path, time - warm + step as f64 * 0.25, 0.25);
                }
            }
        }
        if !reset && time > then {
            let steps = js::ceil((time - then) * 10.);
            let dt = (time - then) / steps;
            for i in 1..=steps as usize {
                for path in &mut self.paths {
                    advance(path, then + dt * i as f64, dt);
                }
            }
        }
        self.time.set(time);
    }
    pub fn each(&self, mut visit: impl FnMut(Visit)) {
        for Path { drivers, links, speed, .. } in &self.paths {
            let mut i = links.len() - 1;
            for car in drivers {
                let car = car.borrow();
                while i > 0 && links[i].start > car.s {
                    i -= 1;
                }
                let lane = links[i].lane.borrow();
                let t = js::max(0., js::min(1., (car.s - links[i].start) / lane.length));
                visit(Visit {
                    lane: &lane,
                    t: if lane.sign > 0. { t } else { 1. - t },
                    kind: car.kind,
                    seed: car.seed,
                    braking: car.v < speed * 0.64,
                    route: car.route.as_deref(),
                });
            }
        }
    }
}
