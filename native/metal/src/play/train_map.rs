//! A pause reads one service day for the selected line. The timetable fills
//! in journeys outside the simulation. The player, signals and the scene
//! replace their entries with observations, never the other way round.
use super::{Railway, Ride, Scene};
use seoul_port::{
    course::Course,
    lines::{mix, point_at},
    scene::{
        intercity::{self, IntercityKind, TrainId},
        world::trains::OtherTrains,
    },
    seoul::{
        calendar::service_clock,
        city,
        service::{self, Run},
    },
    simulation::{Phase, Simulation},
};
use seoul_ui::{
    start::catalog::{Catalog, Route},
    train_map::data::{Call, Role, Snapshot, Source, Train},
};
use std::collections::{HashMap, HashSet};

fn clock(sim: &Simulation) -> (f64, bool) {
    if let Some(service) = &sim.plan.service {
        return (sim.service_time(), service.day == Some(1.));
    }
    let time = sim.environment_start / 1000. + sim.elapsed;
    let when = service_clock(time);
    (when.now + time.rem_euclid(1.), when.day != 0)
}

fn direction(dir: f64) -> i8 {
    if dir > 0. { 1 } else { -1 }
}

/// Same signed distance as Traffic::follow for a free journey on the
/// circle. A train just beyond the cut is still the one ahead.
fn relative(delta: f64, lap: Option<f64>) -> f64 {
    lap.map_or(delta, |length| (delta + length * 0.5).rem_euclid(length) - length * 0.5)
}

/// At the ends of the circle the interpolating interval crosses the seam.
/// The K6 loop has two separate Eungam visits, at indices 0 and 6.
fn distance(route: &Route, a: f64, b: f64, f: f64) -> f64 {
    if route.circular() && (a - b).abs() > route.length / 2. && route.length > 0. {
        return mix(a, b + (a - b).signum() * route.length, f).rem_euclid(route.length);
    }
    mix(a, b, f)
}

/// Index on the route in the catalog. The course itself can have been
/// rotated (Line 2), or reversed around Eungam (Line 6).
fn on_route(c: &Course, k: usize, route: &Route) -> Option<usize> {
    let station = c.stations.get(k)?;
    if c.line.code == route.code && !route.circular() {
        let i = if route.code == "K6" && c.dir < 0. && station.i <= 6 {
            6 - station.i
        } else {
            station.i
        };
        return (i < route.stops.len()).then_some(i);
    }
    route
        .stops
        .iter()
        .position(|s| s.code == station.stop.code)
        .or_else(|| route.stops.iter().position(|s| s.name == station.stop.name))
}

fn route_distance(c: &Course, at: f64, route: &Route) -> Option<f64> {
    let at = if c.closed_circuit() { at.rem_euclid(c.length) } else { at };
    let i = c.before(at).index;
    let (a, b) = (&c.stations[i], &c.stations[i + 1]);
    let f = ((at - a.d) / (b.d - a.d).max(0.01)).clamp(0., 1.);
    let (mut left, mut right) = (on_route(c, i, route)?, on_route(c, i + 1, route)?);
    if route.code == "K6" {
        if left == 7 && right == 0 {
            right = 6;
        }
        if left == 0 && right == 7 {
            left = 6;
        }
    }
    Some(distance(route, route.stops[left].d, route.stops[right].d, f))
}

fn at(time: f64) -> Option<f64> {
    (time > 0. && time.is_finite()).then_some(time)
}

/// Keep the first and last actual visits distinct from through calls.
/// A few express runs omit passed stations completely. Distance-based
/// times are estimates, and are never put into the driving timetable.
fn visits(run: &Run, route: &Route) -> Vec<Call> {
    let mut visits: Vec<Call> = Vec::with_capacity(run.calls.len());
    for (j, raw) in run.calls.iter().enumerate() {
        let Some(stop) = (raw.station as usize).checked_sub(usize::from(route.code == "K9X")) else {
            continue;
        };
        let Some(station) = route.stops.get(stop) else { continue };
        let (arr, dep) = (at(raw.arr), at(raw.dep));
        if !route.circular()
            && let Some(prev) = visits.last()
        {
            let (p, x, start) = (prev.stop, prev.d, prev.dep);
            for step in 1..stop.abs_diff(p) {
                let k = if p < stop { p + step } else { p - step };
                let d = route.stops[k].d;
                let estimate = start
                    .zip(arr.or(dep))
                    .filter(|(a, b)| b > a && x != station.d)
                    .map(|(a, b)| mix(a, b, ((d - x) / (station.d - x)).clamp(0., 1.)));
                visits.push(Call {
                    stop: k,
                    d,
                    pass: true,
                    dep: estimate,
                    estimated: estimate.is_some(),
                    ..Call::default()
                });
            }
        }
        visits.push(Call {
            stop,
            d: station.d,
            pass: j != 0 && arr.is_none(),
            arr,
            dep,
            other: raw.other.clone(),
            ..Call::default()
        });
    }
    visits
}

/// First departure inclusive, last arrival exclusive. Actual trains
/// which remain at their terminal are added separately from the signals.
fn scheduled(calls: &[Call], route: &Route, now: f64) -> Option<(f64, usize, f64)> {
    if now < calls.first()?.dep? || now >= calls.last()?.arr? {
        return None;
    }
    let i = calls.partition_point(|c| c.dep.or(c.arr).is_some_and(|t| t <= now));
    let next = calls.get(i)?;
    let end = next.arr.or(next.dep)?;
    if now >= end {
        return Some((next.d, i, 0.));
    }
    let prev = calls.get(i.checked_sub(1)?)?;
    let start = prev.dep?;
    if end <= start {
        return None;
    }
    let d = distance(route, prev.d, next.d, (now - start) / (end - start));
    let delta = (prev.d - next.d).abs();
    let metres = if route.circular() { delta.min((route.length - delta).abs()) } else { delta };
    Some((d, i, metres / (end - start)))
}

#[derive(Default)]
struct Book {
    trains: Vec<Train>,
    /// Alias for every number in a continuing service.
    ids: HashMap<String, usize>,
}

fn day_runs(code: &str, holiday: bool) -> Result<Vec<Run>, String> {
    let file = service::runs_file(code, if holiday { 1. } else { 0. });
    let bytes = city::unzip(&format!("data/{file}"))?;
    serde_json::from_slice(&bytes).map_err(|e| e.to_string())
}

impl Book {
    fn timetable(railway: &Railway, catalog: &Catalog, own: usize, runs: &[Run], now: f64, player: Option<&str>) -> Self {
        let code = &catalog.routes[own].code;
        let mut by_number = HashMap::new();
        for r in runs {
            let entry = by_number.entry(r.number.as_str()).or_insert(r);
            // Duplicate through services belong on the selected branch.
            if r.key == service::corridor(code) {
                *entry = r;
            }
        }
        let linked: HashSet<&str> = runs.iter().filter_map(|r| r.next.as_deref()).collect();
        let mut book = Self::default();
        // Preserve the ordering of the file, never that of a hash table.
        for first in runs {
            if linked.contains(first.number.as_str()) || book.ids.contains_key(&first.number) {
                continue;
            }
            let mut r = by_number[first.number.as_str()];
            let is_player = player == Some(r.number.as_str());
            let Some(route) = (if is_player && code == "K9X" { Some(own) } else { catalog.find(&r.key) }) else {
                continue;
            };
            let line = &catalog.routes[route];
            let mut train = Train {
                route,
                number: r.number.clone(),
                kind: r.type_.clone(),
                dir: direction(r.dir),
                ..Train::default()
            };
            loop {
                book.ids.insert(r.number.clone(), book.trains.len());
                let mut calls = visits(r, line);
                if let (Some(prev), Some(first)) = (train.calls.last_mut(), calls.first()) {
                    if first.dep.is_some_and(|dep| now >= dep) {
                        train.number = r.number.clone();
                        train.dir = direction(r.dir);
                        train.kind = r.type_.clone();
                    }
                    if prev.stop == first.stop {
                        prev.dep = first.dep;
                        calls.remove(0);
                    } else if line.code == "K6" && prev.stop == 6 && first.stop == 0 {
                        // Same platform. Dwell at the arrival end, depart
                        // on the other axis without crossing five stations.
                        prev.dep = first.dep;
                    }
                }
                train.calls.extend(calls);
                let Some(next) = r.next.as_deref().and_then(|name| by_number.get(name)).copied() else {
                    break;
                };
                if next.key != r.key || book.ids.contains_key(&next.number) {
                    break;
                }
                r = next;
            }
            if let Some(last) = train.calls.last() {
                train.dest = line.stops[last.stop].name.clone();
            }
            if let Some((d, next, v)) = scheduled(&train.calls, line, now)
                && let Some(path) = railway.line(&line.code).filter(|r| r.path.len() > 1)
            {
                let p = point_at(&path.path, d);
                train.pos = Some([p.x, p.y]);
                train.d = d;
                train.speed = Some(v);
                train.next = Some(next);
            }
            book.trains.push(train);
        }
        book
    }

    /// Insert a trajectory even if it is absent from today's timetable.
    fn locate(&mut self, number: Option<&str>, route: usize) -> usize {
        if let Some(i) = number.and_then(|n| self.ids.get(n)) {
            return *i;
        }
        let i = self.trains.len();
        self.trains.push(Train {
            route,
            number: number.unwrap_or_default().into(),
            ..Train::default()
        });
        if let Some(number) = number {
            self.ids.insert(number.into(), i);
        }
        i
    }
}

#[derive(Clone, Copy)]
struct Sample {
    now: f64,
    at: f64,
    current: usize,
    phase: Phase,
}

#[derive(PartialEq, Eq)]
enum Event {
    Arrival,
    Departure,
    Pass,
}

struct Observation {
    station: usize,
    time: f64,
    event: Event,
}

/// Held by the trip, not by the modal window or the save file. Read-only
/// consumers never drain the event queue used by the sound and instruments.
#[derive(Default)]
pub(super) struct History {
    last: Option<Sample>,
    visits: Vec<Observation>,
    trace: Vec<[f64; 2]>,
}

impl History {
    pub(super) fn observe(&mut self, sim: &Simulation) {
        let c = &sim.course;
        let sample = Sample {
            now: clock(sim).0,
            at: sim.position,
            current: sim.current,
            phase: sim.phase,
        };
        let Some(old) = self.last.replace(sample) else {
            self.trace.push([sample.now, sample.at]);
            return;
        };
        let dt = sample.now - old.now;
        let lap = c.closed_circuit() && old.current > sample.current && sample.phase == Phase::Stopped;
        let end = if lap { sample.at + c.length } else { sample.at };
        if dt == 0. && end == old.at && sample.phase == old.phase {
            return;
        }
        if dt < 0. || (end - old.at).abs() > 3. + dt * 100. {
            // Seeks, saved starts and corrections must not invent past calls.
            if dt < 0. {
                self.visits.clear();
                self.trace.clear();
            } else {
                self.trace.push([f64::NAN, f64::NAN]);
            }
            self.trace.push([sample.now, sample.at]);
            return;
        }
        let mut marked = false;
        let changed = (sample.now - sim.stage).clamp(old.now, sample.now);
        if sample.phase == Phase::Driving && old.phase != Phase::Driving {
            self.visits.push(Observation {
                station: sample.current,
                time: changed,
                event: Event::Departure,
            });
            marked = true;
        }
        if end > old.at && dt > 0. && sim.plan.service.is_some() {
            let first = c.stations.partition_point(|p| p.d <= old.at);
            for p in c.stations[first..].iter().take_while(|p| p.d <= end) {
                if sim.calls.contains(&p.index) || p.index <= old.current {
                    continue;
                }
                let time = mix(old.now, sample.now, (p.d - old.at) / (end - old.at));
                self.visits.push(Observation {
                    station: p.index,
                    time,
                    event: Event::Pass,
                });
                marked = true;
            }
        }
        if sample.current != old.current && sim.stopped() {
            self.visits.push(Observation {
                station: sample.current,
                time: changed,
                event: Event::Arrival,
            });
            marked = true;
        }
        // Keep a sparse trace and all the actual transitions. A very long
        // sandbox run retains the most recent part of its trail.
        if marked || self.trace.last().is_none_or(|p| sample.now - p[0] >= 2.) {
            if self.trace.len() >= 65_536 {
                self.trace.drain(..16_384);
            }
            self.trace.push([sample.now, sample.at]);
        }
    }

    fn apply(&self, train: &mut Train, sim: &Simulation, route: &Route, now: f64) {
        let c = &sim.course;
        for [t, x] in self.trace.iter().copied().chain(std::iter::once([now, sim.position])) {
            if train.history.last().is_some_and(|p| p[0] == t) {
                continue;
            }
            let d = if x.is_finite() {
                route_distance(c, x, route).unwrap_or(f64::NAN)
            } else {
                f64::NAN
            };
            if route.code == "K6" && train.history.last().is_some_and(|p| (p[1] - d).abs() > route.stops[6].d * 0.5) {
                train.history.push([f64::NAN, f64::NAN]);
            }
            train.history.push([t, d]);
        }
        let mut cursor = 0;
        for mark in &self.visits {
            let Some(mut stop) = on_route(c, mark.station, route) else { continue };
            let arr = mark.event == Event::Arrival;
            let pass = mark.event == Event::Pass;
            if arr && route.code == "K6" && c.dir < 0. && stop == 0 {
                stop = 6;
            }
            // A circular run may make many visits. Match them in travel
            // order, starting with the part actually boarded.
            let candidates = train.calls.iter().enumerate().skip(cursor).filter_map(|(i, v)| {
                if v.stop != stop || v.pass != pass {
                    return None;
                }
                let t = if arr { v.arr? } else { v.dep? };
                Some((i, t))
            });
            let chosen = if cursor == 0 {
                candidates.min_by(|a, b| (a.1 - mark.time).abs().total_cmp(&(b.1 - mark.time).abs()))
            } else {
                candidates.into_iter().next()
            };
            if let Some((i, planned)) = chosen {
                if arr {
                    train.calls[i].actual_arr = Some(mark.time);
                } else {
                    train.calls[i].actual_dep = Some(mark.time);
                }
                cursor = i + usize::from(!arr);
                train.delay = Some(mark.time - planned);
            }
        }
    }
}

/// The first visit to come, using the real position, not where a late
/// train would have been according to the timetable.
fn next_call(train: &Train, route: &Route, now: f64) -> Option<usize> {
    let planned = now - train.delay.unwrap_or(0.);
    train
        .calls
        .iter()
        .enumerate()
        .filter_map(|(i, v)| {
            if v.actual_dep.is_some() {
                return None;
            }
            let mut ahead = (v.d - train.d) * f64::from(train.dir);
            if route.circular() && ahead < -1.25 {
                ahead += route.length;
            }
            if ahead < -1.25 {
                return None;
            }
            let time = v.arr.or(v.dep).map_or(f64::INFINITY, |s| (s - planned).abs());
            Some((i, ahead, time))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1).then(a.2.total_cmp(&b.2)))
        .map(|r| r.0)
}

/// Populate the player's visits using the same station assignments and
/// call seconds as the instruments. Unknown side roads are left unset.
fn player_details(t: &mut Train, sim: &Simulation, route: &Route) {
    let Some(service) = &sim.plan.service else { return };
    let c = &sim.course;
    for st in &c.stations {
        let Some(index) = on_route(c, st.index, route) else { continue };
        let stop = service.times.get(&st.i);
        let pass = service.pass_times.as_ref().and_then(|times| times.get(&st.i)).copied();
        let join = route.code == "K6" && c.dir < 0. && index == 0;
        for call in t.calls.iter_mut().filter(|v| v.stop == index || (join && v.stop == 6)) {
            let corresponds = if call.pass {
                pass.is_some_and(|p| Some(p) == call.dep)
            } else {
                stop.is_some_and(|s| at(s.arr).is_some_and(|a| Some(a) == call.arr) || at(s.dep).is_some_and(|d| Some(d) == call.dep))
            };
            if !corresponds && !call.estimated {
                continue;
            }
            call.limit = Some(c.limit(st.d));
            if !call.pass {
                call.platform = st.platform.clone();
                if !st.absent {
                    call.door = Some(if c.door_side(st) > 0. { "오른쪽" } else { "왼쪽" }.into());
                }
                if let Some(stop) = stop {
                    call.other.clone_from(&stop.other);
                }
            }
            if let Some(signals) = &sim.signals
                && signals.lets_pass(st.index)
                && !call.pass
                && call.other.is_some()
            {
                call.track = Some("대피선".into());
            } else if st.siding.is_none() && !st.absent {
                call.track = Some("본선".into());
            }
        }
    }
}

fn put_player(book: &mut Book, ride: &Ride, own: usize, route: &Route, now: f64) -> usize {
    let sim = &ride.game.sim;
    let c = &sim.course;
    let run = sim.plan.train.as_ref().filter(|_| sim.plan.service.is_some());
    let id = book.locate(run.map(|r| r.number.as_str()), own);
    let t = &mut book.trains[id];
    let point = c.frame(sim.position);
    t.route = own;
    t.pos = Some([point.x, point.z]);
    t.d = route_distance(c, sim.position, route).unwrap_or_else(|| c.chainage(sim.position));
    t.dir = if route.code == "K6" && c.dir < 0. && c.nearest(sim.position).i <= 6 && t.d < route.stops[6].d {
        1
    } else {
        direction(c.dir)
    };
    t.role = Role::Player;
    t.source = Source::Player;
    t.dest = sim.circuit().map(str::to_owned).unwrap_or_else(|| sim.destination().to_owned());
    if let Some(run) = run {
        t.number.clone_from(&run.number);
        t.kind.clone_from(&run.type_);
        t.delay = run.delay;
    }
    t.speed = Some(sim.speed);
    player_details(t, sim, route);
    ride.history.apply(t, sim, route, now);
    t.next = next_call(t, route, now);
    id
}

/// Use the rendered middle vehicles to preserve the actual road across
/// turnouts. Never treat the average of the visible tail as the train centre.
fn middle(count: usize, cars: impl Iterator<Item = (usize, [f64; 3])>) -> Option<[f64; 2]> {
    let (mut a, mut b) = (None, None);
    for (i, [x, _, z]) in cars {
        if i == count.checked_sub(1)? / 2 {
            a = Some([x, z]);
        }
        if i == count / 2 {
            b = Some([x, z]);
        }
    }
    let ([x, z], [u, v]) = (a?, b?);
    Some([(x + u) * 0.5, (z + v) * 0.5])
}

fn shown_middle(c: &Course, shown: &seoul_port::scene::traffic::Shown) -> Option<[f64; 2]> {
    middle(c.line.train.count as usize, shown.cars.iter().map(|car| (car.car, car.position)))
}

fn locate_position(c: &Course, at: f64, reverse: bool) -> [f64; 2] {
    let p = if reverse {
        let offset = seoul_port::scene::way::gap_at(c, at) * c.layout_sign(at);
        c.place(at, offset, 0.)
    } else {
        c.frame(at)
    };
    [p.x, p.z]
}

struct Observed<'a> {
    name: Option<&'a str>,
    at: f64,
    speed: Option<f64>,
    reverse: bool,
    pos: Option<[f64; 2]>,
    role: Role,
    source: Source,
    delay: Option<f64>,
}

struct Pause<'a> {
    sim: &'a Simulation,
    catalog: &'a Catalog,
    map: Snapshot,
    book: Book,
}

impl Pause<'_> {
    fn actual(&mut self, obs: Observed<'_>) -> Option<usize> {
        let sim = self.sim;
        let c = &sim.course;
        let own = self.map.routes[0];
        let i = self.book.locate(obs.name, own);
        if i == self.map.player {
            return None;
        }
        let t = &mut self.book.trains[i];
        let mut line = &self.catalog.routes[t.route];
        if let Some(d) = route_distance(c, obs.at, line) {
            t.d = d;
        } else if let Some(d) = route_distance(c, obs.at, &self.catalog.routes[own]) {
            // A train represented only in this corridor has no connecting
            // route for its other end. Do not project its stops onto ours.
            if t.calls.is_empty() {
                t.route = own;
                line = &self.catalog.routes[own];
                t.d = d;
            }
        }
        t.pos = Some(obs.pos.unwrap_or_else(|| locate_position(c, obs.at, obs.reverse)));
        t.dir = direction(if obs.reverse { -c.dir } else { c.dir });
        t.speed = obs.speed;
        t.delay = obs.delay;
        t.source = obs.source;
        t.role = obs.role;
        let lap = (sim.plan.service.is_none() && c.closed_circuit()).then_some(c.length);
        t.gap = Some(relative(obs.at - sim.position, lap).abs());
        t.next = next_call(t, line, self.map.now);
        Some(i)
    }

    fn signals(&mut self, others: Option<&OtherTrains>) {
        let sim = self.sim;
        let Some(signals) = &sim.signals else { return };
        let Some(rows) = sim.plan.service.as_ref().and_then(|s| s.signal_trains.as_ref()) else {
            return;
        };
        let ahead = signals.next_ahead().filter(|a| !a.intercity).map(|a| a.id);
        let behind = signals.behind();
        for train in signals.trains(sim.service_time()) {
            let Some(row) = rows.get(train.id) else { continue };
            let traffic = others.map(|list| &list.traffic);
            let shown = traffic.and_then(|list| list.same.iter().find(|(id, _)| *id == train.id).map(|(_, shown)| shown));
            let passing = shown
                .zip(traffic)
                .is_some_and(|(s, t)| t.passing.updated && !s.cars.is_empty() && s.cars == t.passing.cars);
            let role = if ahead == Some(train.id) {
                Role::Ahead
            } else if behind == Some(train.id) {
                Role::Behind
            } else if passing {
                Role::Passing
            } else {
                Role::Other
            };
            let delay = train
                .standing
                .and_then(|[since, _]| {
                    let station = sim.course.stations.get(train.station)?;
                    let call = row.calls.iter().find(|call| (call.station - station.d).abs() < 0.1)?;
                    Some(self.map.now - since - at(call.arr)?)
                })
                .or_else(|| (ahead == Some(train.id)).then(|| signals.leader().map(|r| r.0)).flatten());
            self.actual(Observed {
                name: Some(&row.number),
                at: train.at,
                speed: Some(train.v),
                reverse: false,
                pos: shown.and_then(|s| shown_middle(&sim.course, s)),
                role,
                source: Source::Signal,
                delay,
            });
        }
    }

    fn scene(&mut self, others: &OtherTrains) {
        let sim = self.sim;
        let c = &sim.course;
        let traffic = &others.traffic;
        let mut ahead: Option<(usize, f64)> = None;
        let mut behind: Option<(usize, f64)> = None;
        let lap = (sim.plan.service.is_none() && c.closed_circuit()).then_some(c.length);
        for (number, reverse, d, speed, interval) in traffic.scene_runs() {
            let delta = relative(d - sim.position, lap);
            let shown = if reverse {
                ((traffic.distance - (d - sim.position).abs()).abs() < 0.01).then_some(&traffic.other)
            } else {
                traffic
                    .same
                    .iter()
                    .find(|(id, _)| traffic.free_train(*id).is_some_and(|r| Some(&*r.number) == number))
                    .map(|(_, s)| s)
            };
            let crossing = reverse && shown.is_some_and(|s| !s.cars.is_empty()) && delta.abs() <= 2. * c.half_train;
            let Some(i) = self.actual(Observed {
                name: number,
                at: d,
                speed: Some(speed),
                reverse,
                pos: shown.and_then(|s| shown_middle(c, s)),
                role: if crossing { Role::Meeting } else { Role::Other },
                source: if interval { Source::Interval } else { Source::Scene },
                delay: None,
            }) else {
                continue;
            };
            if !reverse && sim.plan.service.is_none() {
                let side = if delta > 0. { &mut ahead } else { &mut behind };
                if side.is_none_or(|(_, gap)| delta.abs() < gap) {
                    *side = Some((i, delta.abs()));
                }
            }
        }
        for (near, role) in [(ahead, Role::Ahead), (behind, Role::Behind)] {
            if let Some((i, _)) = near {
                self.book.trains[i].role = role;
            }
        }
        // Without signals the game explicitly animates a passing express
        // named in the current booked call.
        if sim.signals.is_none()
            && traffic.passing.updated
            && let Some(pos) = shown_middle(c, &traffic.passing)
            && let Some(call) = sim.plan.service.as_ref().and_then(|s| s.times.get(&c.nearest(sim.position).i))
            && let Some(number) = call.other.as_deref()
        {
            let d = nearest_position(c, pos, c.nearest(sim.position).berth);
            self.actual(Observed {
                name: Some(number),
                at: d,
                speed: Some(traffic.passing.motion.speed / 3.6),
                reverse: false,
                pos: Some(pos),
                role: Role::Passing,
                source: Source::Scene,
                delay: None,
            });
        }
        // Same-line branches in view may be running on a different set of
        // axes. Keep their own catalog positions and record their scene pose.
        for road in others.across.iter().flat_map(|a| &a.roads) {
            if !road.shown.updated || !road.line.code.starts_with(self.catalog.routes[self.map.routes[0]].group()) {
                continue;
            }
            let Some(run) = road.current() else { continue };
            let Some(&i) = self.book.ids.get(&run.number) else { continue };
            let t = &mut self.book.trains[i];
            if t.source != Source::Timetable {
                continue;
            }
            if let Some(pos) = middle(road.line.train.count as usize, road.shown.cars.iter().map(|car| (car.car, car.position))) {
                t.pos = Some(pos);
                t.source = Source::Scene;
                t.speed = Some(road.shown.motion.speed / 3.6);
            }
        }
    }

    fn intercity(&mut self, others: &OtherTrains) {
        let Some(list) = others.intercity() else { return };
        let sim = self.sim;
        let c = &sim.course;
        let clock = intercity::intercity_clock(&sim.state());
        let signals = sim.signals.as_ref();
        let leader = signals.and_then(|s| s.next_ahead()).filter(|a| a.intercity);
        let roads = intercity::Roads::new(c);
        for (id, path) in list.paths().iter().enumerate() {
            let shown = list.run(TrainId::Road(id)).map(|(_, d)| d);
            let signal = signals.filter(|_| path.forward > 0.).and_then(|s| s.guest(id, sim.service_time()));
            let planned = intercity::position_on_day(&path.calls, path.forward, path.days, clock)
                .filter(|d| roads.corridor(c, path).is_none_or(|(a, b)| (a..=b).contains(d)))
                .filter(|p| path.forward < 0. || !signals.is_some_and(|s| s.shares(id, *p)));
            let Some(d) = shown.or(signal.map(|p| p.0)).or(planned).filter(|d| *d >= 0. && *d <= c.length) else {
                continue;
            };
            let source = if shown.is_some() {
                Source::Scene
            } else if signal.is_some() {
                Source::Signal
            } else {
                Source::Timetable
            };
            let pos = list
                .trains()
                .iter()
                .find(|t| t.id == TrainId::Road(id))
                .and_then(|t| middle(t.kind.lengths().len(), t.cars.iter().map(|car| (car.car, car.position))));
            // Guests::shown leaves the road ID unset. Match only a known
            // signal guest, at its own interpolated centre in this frame.
            let speed = signals
                .filter(|_| signal.is_some())
                .and_then(|s| s.guests(sim.service_time()).find(|t| (t.at - d).abs() < 0.001))
                .map(|t| t.v);
            let role = if leader.is_some_and(|a| a.id == id) {
                Role::Ahead
            } else if signal.is_some_and(|(_, pass)| pass.is_some()) {
                Role::Passing
            } else if shown.is_some() && path.forward < 0. && (d - sim.position).abs() < 2. * c.half_train {
                Role::Meeting
            } else {
                Role::Other
            };
            let Some(i) = self.actual(Observed {
                name: Some(path.number),
                at: d,
                speed,
                reverse: path.forward < 0.,
                pos,
                role,
                source,
                delay: None,
            }) else {
                continue;
            };
            let t = &mut self.book.trains[i];
            t.kind = intercity_name(path.kind).into();
            if let Some(dest) = intercity::ROWS.iter().find(|r| r.number == path.number).and_then(|r| r.stops.last()) {
                t.dest = dest.0.to_string();
            }
            let route = &self.catalog.routes[t.route];
            t.calls = intercity_calls(path, c, route);
            t.next = next_call(t, route, self.map.now);
        }
        for train in list.trains().iter().filter(|t| matches!(t.id, TrainId::Flyover(_))) {
            let Some(pos) = middle(train.kind.lengths().len(), train.cars.iter().map(|car| (car.car, car.position))) else {
                continue;
            };
            let d = nearest_position(c, pos, sim.position);
            if let Some(i) = self.actual(Observed {
                name: None,
                at: d,
                speed: None,
                reverse: false,
                pos: Some(pos),
                role: Role::Other,
                source: Source::Scene,
                delay: None,
            }) {
                let t = &mut self.book.trains[i];
                t.kind = intercity_name(train.kind).into();
                t.dir = 0;
            }
        }
    }

    fn finish(mut self) -> Snapshot {
        let player = &self.book.trains[self.map.player];
        let mut gaps = Vec::new();
        for (id, t) in self
            .book
            .trains
            .iter()
            .enumerate()
            .filter(|(_, t)| matches!(t.role, Role::Ahead | Role::Behind))
        {
            let Some(own) = player.next else { continue };
            let Some(other) = t.next else { continue };
            let line = &self.catalog.routes[t.route];
            let home = &self.catalog.routes[player.route];
            let interval = player.calls[own..].iter().find_map(|a| {
                let b = t.calls[other..].iter().find(|b| line.stops[b.stop].code == home.stops[a.stop].code)?;
                let (x, y) = a.dep.zip(b.dep).or_else(|| a.arr.zip(b.arr))?;
                Some((x - y).abs())
            });
            gaps.push((id, interval));
        }
        for (id, headway) in gaps {
            self.book.trains[id].headway = headway;
        }
        self.map.trains = self.book.trains;
        self.map
    }
}

fn nearest_position(c: &Course, pos: [f64; 2], near: f64) -> f64 {
    // Only for an observed body with no signal position (a train passing
    // at a platform, or on the Yongsan flyover). Stay near this encounter.
    let squared = |d| {
        let p = c.frame(d);
        (p.x - pos[0]).powi(2) + (p.z - pos[1]).powi(2)
    };
    let mut best = near.clamp(0., c.length);
    let mut error = squared(best);
    for (step, count) in [(10., 110), (1., 10), (0.1, 10)] {
        let start = best;
        for k in -count..=count {
            let d = (start + f64::from(k) * step).clamp(0., c.length);
            let e = squared(d);
            if e < error {
                best = d;
                error = e;
            }
        }
    }
    best
}

fn intercity_name(kind: IntercityKind) -> &'static str {
    match kind {
        IntercityKind::Ktx => "KTX",
        IntercityKind::Sancheon => "KTX-산천",
        IntercityKind::Eum => "KTX-이음",
        IntercityKind::Cheongryong => "KTX-청룡",
        IntercityKind::Mugunghwa => "무궁화호",
        IntercityKind::Itx => "ITX-새마을",
        IntercityKind::Srt => "SRT",
        IntercityKind::Cheongchun => "ITX-청춘",
        IntercityKind::Maeum => "ITX-마음",
    }
}

fn intercity_calls(path: &intercity::Path, c: &Course, route: &Route) -> Vec<Call> {
    let Some(row) = intercity::ROWS.iter().find(|r| r.number == path.number) else {
        return Vec::new();
    };
    // The published timetable has only one time at a stop. The extra
    // formation and clearance times are animation anchors, not calls.
    path.calls
        .iter()
        .filter_map(|raw| {
            let (stop, origin) = if raw.pass {
                let platform = c.nearest(raw.at);
                if (platform.d - raw.at).abs() > 50. {
                    return None;
                }
                (on_route(c, platform.index, route)?, false)
            } else {
                let (j, (name, _)) = row.stops.iter().enumerate().find(|(_, s)| s.1 == raw.time)?;
                (route.stops.iter().position(|s| s.name == *name)?, j == 0)
            };
            Some(Call {
                stop,
                d: route.stops[stop].d,
                pass: raw.pass,
                estimated: raw.pass,
                arr: (!raw.pass && !origin).then_some(raw.time),
                dep: (raw.pass || origin).then_some(raw.time),
                ..Call::default()
            })
        })
        .collect()
}

pub(super) fn snapshot(ride: &Ride, railway: &Railway, catalog: &Catalog, scene: &impl Scene) -> Snapshot {
    let sim = &ride.game.sim;
    let (now, holiday) = clock(sim);
    let Some(own) = catalog.find(&ride.pick.key).or_else(|| catalog.find(&sim.course.line.code)) else {
        return Snapshot::default();
    };
    let line = &catalog.routes[own];
    let routes = std::iter::once(own).chain(catalog.related(own).map(|(i, _)| i).filter(|&i| i != own)).collect();
    // An unscheduled branch of a scheduled line still shows the other
    // branches. No daily trains are fabricated when a file is unavailable.
    let data = service::available(line.group()).then(|| day_runs(&line.code, holiday).ok()).flatten();
    let booked = sim.plan.train.as_ref().filter(|_| sim.plan.service.is_some()).map(|t| t.number.as_str());
    let mut book = Book::timetable(railway, catalog, own, data.as_deref().unwrap_or_default(), now, booked);
    let player = put_player(&mut book, ride, own, line, now);
    let map = Snapshot {
        routes,
        player,
        now,
        holiday,
        estimated: !service::available(&line.code) || data.is_none(),
        ..Snapshot::default()
    };
    let mut pause = Pause { sim, catalog, book, map };
    let others = scene.paused_trains();
    pause.signals(others);
    if let Some(others) = others {
        pause.scene(others);
        pause.intercity(others);
    }
    pause.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines() -> (Railway, Catalog) {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../assets");
        city::set_source_dir(dir);
        let rail = Railway::open().unwrap();
        let catalog = crate::convert::catalog(&rail.network);
        (rail, catalog)
    }

    // Independent counts from the bundled service files. Line group,
    // weekday and holiday. Day plans, 08:00, 13:00, 23:30 respectively.
    const GROUPS: &[(&str, [[usize; 4]; 2])] = &[
        ("K1", [[843, 92, 64, 46], [731, 66, 68, 47]]),
        ("K2", [[526, 61, 37, 28], [473, 36, 39, 20]]),
        ("K3", [[407, 45, 24, 18], [369, 27, 28, 16]]),
        ("K4", [[475, 55, 32, 22], [398, 31, 40, 18]]),
        ("K5", [[430, 45, 29, 20], [342, 27, 29, 19]]),
        ("K6", [[176, 28, 16, 14], [131, 14, 15, 13]]),
        ("K7", [[420, 52, 33, 20], [332, 28, 29, 20]]),
        ("K8", [[324, 21, 13, 7], [242, 11, 12, 9]]),
        ("K9", [[492, 39, 26, 26], [388, 25, 26, 15]]),
        ("Ka", [[312, 26, 14, 11], [262, 15, 15, 12]]),
        ("Kb", [[468, 37, 16, 11], [372, 18, 18, 12]]),
        ("Kc", [[245, 37, 19, 17], [193, 21, 22, 13]]),
        ("Kd", [[437, 47, 27, 21], [342, 26, 29, 16]]),
        ("Ke", [[421, 25, 22, 13], [373, 21, 22, 13]]),
        ("Kf", [[129, 9, 8, 9], [87, 8, 7, 7]]),
        ("Kg", [[332, 18, 12, 9], [267, 12, 10, 7]]),
        ("Kh", [[124, 9, 6, 3], [97, 4, 5, 4]]),
        ("Ki", [[172, 11, 8, 8], [148, 9, 9, 8]]),
        ("Kl", [[516, 15, 10, 4], [424, 7, 12, 4]]),
        ("Kn", [[384, 8, 4, 2], [312, 4, 4, 2]]),
        ("Ko", [[402, 9, 8, 6], [402, 9, 8, 6]]),
    ];

    #[test]
    fn counts_on_every_branch_and_service_day_before_scene_overrides() {
        let (rail, catalog) = lines();
        let mut samples = [0; 2];
        for (own, line) in catalog.routes.iter().enumerate() {
            for day in 0..2 {
                let scheduled = service::available(&line.code);
                let runs = if service::available(line.group()) {
                    day_runs(&line.code, day == 1).unwrap()
                } else {
                    vec![]
                };
                let counts = GROUPS
                    .iter()
                    .find(|(group, _)| *group == line.group())
                    .map_or([0; 4], |(_, counts)| counts[day]);
                for (i, now) in [28800., 46800., 84600.].into_iter().enumerate() {
                    let book = Book::timetable(&rail, &catalog, own, &runs, now, None);
                    let active = book.trains.iter().filter(|t| t.pos.is_some()).count();
                    assert_eq!((book.trains.len(), active), (counts[0], counts[i + 1]), "{} day {day} time {now}", line.code);
                    for train in book.trains.iter().filter(|t| t.pos.is_some()) {
                        let route = &catalog.routes[train.route];
                        assert!(train.d.is_finite() && train.pos.unwrap().into_iter().all(f64::is_finite));
                        let next = &train.calls[train.next.unwrap()];
                        assert!(next.dep.or(next.arr).unwrap() > now);
                        assert_eq!(next.d, route.stops[next.stop].d);
                        if !scheduled {
                            assert_ne!(train.route, own);
                        }
                    }
                    samples[usize::from(scheduled)] += 1;
                }
            }
        }
        assert_eq!(samples, [36, 192]);
    }

    #[test]
    fn linked_laps_and_reversal_keep_one_vehicle() {
        let (rail, catalog) = lines();
        for (key, number, next) in [("K2", "S2002", "S2028"), ("K6", "S6002", "S6013")] {
            let runs = day_runs(key, false).unwrap();
            let own = catalog.find(key).unwrap();
            let now = runs.iter().find(|r| r.number == next).unwrap().calls[0].dep;
            for time in [now - 0.1, now] {
                let book = Book::timetable(&rail, &catalog, own, &runs, time, None);
                let id = book.ids[number];
                assert_eq!(book.ids[next], id);
                let t = &book.trains[id];
                assert_eq!(t.number, if time < now { number } else { next });
                assert!(t.pos.is_some());
                if key == "K6" {
                    let k = if time < now { 6 } else { 0 };
                    assert_eq!(t.d, catalog.routes[own].stops[k].d);
                    assert_eq!(t.dir, if time < now { -1 } else { 1 });
                } else {
                    assert!(t.calls.iter().any(|call| call.dep == Some(now) && call.arr.is_some()));
                }
            }
        }
    }

    #[test]
    fn borrowed_express_axis_and_estimated_missing_passes() {
        let (rail, catalog) = lines();
        let k9 = day_runs("K9X", false).unwrap();
        let line = catalog.find("K9X").unwrap();
        let book = Book::timetable(&rail, &catalog, line, &k9, 28800., Some("E9523"));
        let express = &book.trains[book.ids["E9523"]];
        assert_eq!(express.route, line);
        assert_eq!(express.calls[0].stop, 36);
        assert_eq!(express.calls.last().unwrap().stop, 0);
        assert!(express.calls.iter().any(|v| v.pass && !v.estimated && v.dep.is_some()));
        let local = &catalog.routes[catalog.find("K1S").unwrap()];
        let k1 = day_runs("K1S", false).unwrap();
        let calls = visits(k1.iter().find(|r| r.number == "K1945").unwrap(), local);
        assert_eq!(calls.len(), 37);
        assert_eq!(calls.iter().filter(|v| v.estimated).count(), 12);
        assert!(calls.iter().all(|v| !v.estimated || v.pass && v.arr.is_none() && v.dep.is_some()));
        assert!(scheduled(&calls, local, calls[0].dep.unwrap()).is_some());
        assert!(scheduled(&calls, local, calls.last().unwrap().arr.unwrap()).is_none());
    }

    #[test]
    fn at_pass_time_the_next_segment_has_already_begun() {
        let station = |d, arr, dep, pass| Call {
            d,
            arr,
            dep,
            pass,
            ..Call::default()
        };
        let visits = [
            station(0., None, Some(86400.), false),
            station(600., None, Some(86460.), true),
            station(1400., Some(86500.), Some(86530.), false),
            station(1900., Some(86580.), None, false),
        ];
        let line = Route::default();
        assert_eq!(scheduled(&visits, &line, 86460.), Some((600., 2, 20.)));
        assert_eq!(scheduled(&visits, &line, 86500.), Some((1400., 2, 0.)));
        assert_eq!(scheduled(&visits, &line, 86530.), Some((1400., 3, 10.)));
        assert_eq!(scheduled(&visits, &line, 86580.), None);
    }

    #[test]
    fn free_trains_cross_the_line_two_seam_in_both_directions() {
        assert_eq!(relative(120. - 49700., Some(50000.)), 420.);
        assert_eq!(relative(49700. - 120., Some(50000.)), -420.);
        assert_eq!(relative(120. - 49700., None), -49580.);
    }

    #[test]
    fn centre_is_never_inferred_from_a_visible_tail() {
        let poses = [(4, [10., 0., 30.]), (5, [12., 0., 50.]), (9, [60., 0., 90.])];
        assert_eq!(middle(10, poses.into_iter()), Some([11., 40.]));
        assert_eq!(middle(10, poses.into_iter().skip(1)), None);
        assert_eq!(middle(9, poses.into_iter()), Some([10., 30.]));
    }
}
