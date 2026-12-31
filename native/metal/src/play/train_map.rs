//! A pause reads one service day for the selected line. The timetable fills
//! in journeys outside the simulation. The player, signals and the scene
//! replace their entries with observations, never the other way round.
use super::{Railway, Ride, Scene};
use seoul_port::{
    course::Course,
    lines::{mix, point_at},
    scene::{
        intercity::{self, IntercityKind, TrainId},
        traffic::Traffic,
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
    #[cfg(test)]
    let start = std::time::Instant::now();
    let bytes = city::unzip(&format!("data/{file}"))?;
    #[cfg(test)]
    let decoded = std::time::Instant::now();
    let runs = serde_json::from_slice(&bytes).map_err(|e| e.to_string());
    #[cfg(test)]
    crate::tests::opening::loaded(decoded.duration_since(start), decoded.elapsed());
    runs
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
        #[cfg(test)]
        let mut adopted = 0;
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
                // The first leg already owns its complete visit buffer.
                // Only a connecting service needs to append to it.
                if train.calls.is_empty() {
                    #[cfg(test)]
                    { adopted += calls.len() * std::mem::size_of::<Call>(); }
                    train.calls = calls;
                } else {
                    train.calls.extend(calls);
                }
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
        #[cfg(test)]
        crate::tests::opening::adopted(adopted);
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
    partial: bool,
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
            // Saved results keep leg durations, not full arrival and pass
            // times. The first point we can vouch for is the resumed frame.
            self.partial = sim.elapsed > sim.begun;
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
            self.partial = true;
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
                self.partial = true;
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
                train.delay_estimated = train.calls[i].estimated;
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
    // A short consist can stand well beyond the platform reference.
    // While the doors are open the current booked visit is still next.
    let standing = sim
        .stopped()
        .then(|| {
            let stop = on_route(c, sim.current, route)?;
            let dep = at(sim.departure_time()?)?;
            t.calls.iter().position(|v| v.stop == stop && !v.pass && v.dep == Some(dep))
        })
        .flatten();
    t.next = standing.or_else(|| next_call(t, route, now));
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
        // Signal lead time is a prediction. A train standing when the
        // simulation started also has a synthetic initial dwell time.
        t.delay_estimated = obs.source == Source::Signal && obs.delay.is_some();
        t.source = obs.source;
        t.role = obs.role;
        let lap = (sim.plan.service.is_none() && c.closed_circuit()).then_some(c.length);
        t.gap = Some(relative(obs.at - sim.position, lap).abs());
        t.next = next_call(t, line, self.map.now);
        Some(i)
    }

    fn signals(&mut self, traffic: Option<&Traffic>) {
        let sim = self.sim;
        let Some(signals) = &sim.signals else { return };
        let Some(rows) = sim.plan.service.as_ref().and_then(|s| s.signal_trains.as_ref()) else {
            return;
        };
        let ahead = signals.next_ahead().filter(|a| !a.intercity).map(|a| a.id);
        let behind = signals.behind();
        for train in signals.trains(sim.service_time()) {
            let Some(row) = rows.get(train.id) else { continue };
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

    fn scene(&mut self, traffic: &Traffic) {
        let sim = self.sim;
        let c = &sim.course;
        let mut ahead: Option<(usize, f64)> = None;
        let mut behind: Option<(usize, f64)> = None;
        let lap = (sim.plan.service.is_none() && c.closed_circuit()).then_some(c.length);
        // scene_runs appends these same trajectories in the same order.
        let mut intervals = traffic.interval_runs();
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
            if interval {
                self.book.trains[i].interval_id = intervals.next().map(|r| r.0);
            }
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
    }

    fn branches(&mut self, others: &OtherTrains) {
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
        self.intercity_runs(list);
    }

    fn intercity_runs(&mut self, list: &intercity::IntercityTraffic) {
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
    let others = scene.paused_trains();
    let Some(mut pause) = paused(ride, railway, catalog, others.map(|o| &o.traffic), day_runs) else {
        return Snapshot::default();
    };
    if let Some(others) = others {
        pause.branches(others);
        pause.intercity(others);
    }
    pause.finish()
}

/// Only the last observations and the bundled day plan are needed here.
/// This is also the path tested without creating a renderer or a 3D world.
fn paused<'a>(
    ride: &'a Ride,
    railway: &Railway,
    catalog: &'a Catalog,
    traffic: Option<&Traffic>,
    load: impl FnOnce(&str, bool) -> Result<Vec<Run>, String>,
) -> Option<Pause<'a>> {
    let sim = &ride.game.sim;
    let (now, holiday) = clock(sim);
    let own = catalog.find(&ride.pick.key).or_else(|| catalog.find(&sim.course.line.code))?;
    let line = &catalog.routes[own];
    let routes = std::iter::once(own).chain(catalog.related(own).map(|(i, _)| i).filter(|&i| i != own)).collect();
    // An unscheduled branch of a scheduled line still shows the other
    // branches. No daily trains are fabricated when a file is unavailable.
    let published = service::available(line.group());
    let mut data = published.then(|| load(&line.code, holiday).ok()).flatten();
    let timetable_missing = published && data.is_none();
    // If the file has become unavailable since departure, keep the
    // corridor's already loaded plan. Other branches may be incomplete.
    if timetable_missing && let Some(booking) = sim.plan.service.as_ref().and_then(|s| s.booking.as_ref()) {
        data = Some(
            booking
                .runs
                .iter()
                .filter(|r| r.key == service::corridor(&line.code))
                .map(|r| (**r).clone())
                .collect(),
        );
    }
    let booked = sim.plan.train.as_ref().filter(|_| sim.plan.service.is_some()).map(|t| t.number.as_str());
    #[cfg(test)]
    let started = std::time::Instant::now();
    let mut book = Book::timetable(railway, catalog, own, data.as_deref().unwrap_or_default(), now, booked);
    #[cfg(test)]
    crate::tests::opening::located(started.elapsed(), book.trains.len());
    let player = put_player(&mut book, ride, own, line, now);
    let map = Snapshot {
        routes,
        player,
        now,
        holiday,
        estimated: !service::available(&line.code),
        timetable_missing,
        partial_history: ride.history.partial,
        ..Snapshot::default()
    };
    let mut pause = Pause { sim, catalog, book, map };
    pause.signals(traffic);
    if let Some(traffic) = traffic {
        pause.scene(traffic);
    }
    Some(pause)
}

#[cfg(test)]
pub(super) mod tests {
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
    fn booked_express_preserves_the_plan_and_live_train_positions_across_a_pause() {
        let (rail, catalog) = lines();
        let mut ride = express(&rail, true);
        let mut untouched = ride.game.sim.clone();
        let sim = &ride.game.sim;
        let mut traffic = traffic_of(&rail, sim);
        update(&mut traffic, sim);
        let before = sim.signals.as_ref().unwrap().trains(sim.service_time()).collect::<Vec<_>>();
        assert!(!before.is_empty());
        let pause = paused(&ride, &rail, &catalog, Some(&traffic), day_runs).unwrap();
        let controls = sim.plan.service.as_ref().unwrap();
        let signals = sim.signals.as_ref().unwrap();
        let rows = controls.signal_trains.as_ref().unwrap();
        for observed in &before {
            let name = &rows[observed.id].number;
            let train = &pause.book.trains[pause.book.ids[name]];
            assert_eq!(train.source, Source::Signal);
            let rendered = traffic
                .same
                .iter()
                .find(|(id, _)| *id == observed.id)
                .and_then(|(_, s)| shown_middle(&sim.course, s));
            let frame = sim.course.frame(observed.at);
            assert_eq!(train.pos, Some(rendered.unwrap_or([frame.x, frame.z])));
            assert_eq!(train.speed, Some(observed.v));
            assert_eq!(train.gap, Some((observed.at - sim.position).abs()));
            if signals.next_ahead().is_some_and(|n| !n.intercity && n.id == observed.id) {
                assert_eq!(train.role, Role::Ahead);
            }
            if signals.behind() == Some(observed.id) {
                assert_eq!(train.role, Role::Behind);
            }
            if train.delay.is_some() {
                assert!(train.delay_estimated);
            }
        }
        let opposing = traffic.scene_runs().filter(|r| r.1).collect::<Vec<_>>();
        assert!(!opposing.is_empty());
        for (name, _, at, v, interval) in opposing {
            assert!(!interval);
            let train = &pause.book.trains[pause.book.ids[name.unwrap()]];
            assert_eq!(train.source, Source::Scene);
            assert_eq!(train.gap, Some((at - sim.position).abs()));
            assert_eq!(train.speed, Some(v));
        }
        let map = pause.finish();
        let t = &map.trains[map.player];
        let here = sim.course.frame(sim.position);
        assert_eq!(t.route, catalog.find("K9X").unwrap());
        assert_eq!(t.pos, Some([here.x, here.z]));
        assert_eq!(t.speed, Some(sim.speed));
        assert_eq!(t.number, "E9517");
        let call = |stop| t.calls.iter().find(|v| v.stop == stop).unwrap();
        assert_eq!(call(sim.current_platform().i).dep, sim.departure_time());
        assert_eq!(t.calls[t.next.unwrap()].stop, sim.current_platform().i);
        assert_eq!(call(sim.target_platform().i).arr, sim.arrival_time());
        for (&k, &seconds) in controls.pass_times.as_ref().unwrap() {
            let visit = call(k);
            assert!(visit.pass && !visit.estimated);
            assert_eq!(visit.dep, Some(seconds));
            assert!(visit.limit.is_some());
        }
        // A second look while paused cannot consume the current samples.
        let second = paused(&ride, &rail, &catalog, Some(&traffic), day_runs).unwrap().finish();
        assert_eq!(map.now, second.now);
        let positions = |m: &Snapshot| m.trains.iter().map(|t| (t.pos, t.speed, t.role)).collect::<Vec<_>>();
        assert_eq!(positions(&map), positions(&second));
        assert_eq!(before, signals.trains(sim.service_time()).collect::<Vec<_>>());

        let mut control_traffic = traffic_of(&rail, &untouched);
        update(&mut control_traffic, &untouched);
        let resumed = &mut ride.game.sim;
        for dt in [1. / 60., 11. / 60., 1.125] {
            untouched.step(dt);
            resumed.step(dt);
            assert_eq!(
                (resumed.elapsed, resumed.position, resumed.speed),
                (untouched.elapsed, untouched.position, untouched.speed)
            );
            let active = |s: &Simulation| s.signals.as_ref().unwrap().trains(s.service_time()).collect::<Vec<_>>();
            assert_eq!(active(resumed), active(&untouched));
            update(&mut traffic, resumed);
            update(&mut control_traffic, &untouched);
            assert!(traffic.scene_runs().eq(control_traffic.scene_runs()));
        }
    }

    const MONDAY: f64 = 1_798_383_600.; // 2026-12-28 00:00 KST

    fn express(rail: &Railway, trains: bool) -> Ride {
        use seoul_port::{seoul::environment::Preferences, session::Pick, simulation::Mode};
        let runs = rail.runs("K9X", 0.).unwrap();
        let booking = service::departures(&runs, "K9X", 18, -1., 0.)
            .into_iter()
            .find(|b| b.run.number == "E9517")
            .unwrap();
        let pick = Pick {
            key: "K9X".into(),
            index: 18,
            dir: -1.,
            booking: Some(booking),
            vehicle: "312025".into(),
        };
        let prefs = Preferences {
            trains,
            radio: false,
            incidents: false,
            ..Preferences::default()
        };
        let game = rail.depart(&pick, Mode::Ride, prefs, MONDAY * 1000., None).unwrap();
        Ride::new(game, pick, MONDAY * 1000.)
    }

    fn traffic_of(rail: &Railway, sim: &Simulation) -> Traffic {
        let table = seoul_port::scene::traffic::free_timetable(&sim.plan, &sim.course, &rail.network, |file| city::read(&format!("data/{file}")).ok());
        Traffic::new(&sim.course, sim.position, sim.elapsed, table)
    }

    fn update(traffic: &mut Traffic, sim: &Simulation) {
        let time = sim.plan.service.is_none().then_some(sim.environment_start / 1000. + sim.elapsed);
        traffic.update(&sim.course, sim.plan.service.as_deref(), sim.position, sim.elapsed, time, sim.signals.as_ref());
    }

    /// Supply actual timetable and traffic data without constructing a world.
    /// No cross-branch observations or rendered models in this control.
    pub(crate) fn with_traffic(ride: &Ride, rail: &Railway, catalog: &Catalog) -> (Snapshot, HashSet<String>) {
        let sim = &ride.game.sim;
        let mut traffic = traffic_of(rail, sim);
        update(&mut traffic, sim);
        let mut list = intercity::IntercityTraffic::new(&sim.course).unwrap();
        let opposing: Vec<_> = traffic.other.cars.iter().map(|p| [p.position[0], p.position[2]]).collect();
        list.update(&sim.state(), &opposing, sim.signals.as_ref());
        let mut pause = paused(ride, rail, catalog, Some(&traffic), day_runs).unwrap();
        let old = pause.book.trains.len();
        pause.intercity_runs(&list);
        let added = pause.book.trains[old..].iter().map(|t| t.number.clone()).collect();
        (pause.finish(), added)
    }

    #[test]
    fn an_unreadable_timetable_never_turns_a_booked_express_into_an_interval_train() {
        let (rail, catalog) = lines();
        let ride = express(&rail, false);
        let map = paused(&ride, &rail, &catalog, None, |_, _| Err("no timetable".into())).unwrap().finish();
        let train = &map.trains[map.player];
        assert!(map.timetable_missing && !map.estimated);
        assert_eq!((train.number.as_str(), train.source), ("E9517", Source::Player));
        assert!(train.calls.iter().any(|v| v.stop == 18 && v.dep == ride.game.sim.departure_time()));
        assert!(train.calls.iter().any(|v| v.pass && v.dep.is_some() && !v.estimated));
        assert!(map.trains.iter().all(|t| t.source != Source::Interval));
    }

    #[test]
    fn loaded_trip_starts_its_history_at_the_restored_position() {
        use seoul_port::{
            game::Game,
            simulation::saved::{Look, Saved},
        };
        let (rail, catalog) = lines();
        let mut ride = express(&rail, false);
        // Isolate the automatic drive from traffic. Observe the departure
        // and first pass, then round trip the usual save entirely in memory.
        for _ in 0..960 {
            ride.game.sim.step(0.25);
            ride.history.observe(&ride.game.sim);
            if ride.history.visits.iter().any(|v| v.event == Event::Pass) {
                break;
            }
        }
        let before = paused(&ride, &rail, &catalog, None, day_runs).unwrap().finish();
        let own = &before.trains[before.player];
        assert!(!before.partial_history);
        let frame = ride.game.sim.course.frame(ride.game.sim.position);
        assert!(ride.game.sim.speed > 0.);
        assert_eq!(own.pos, Some([frame.x, frame.z]));
        assert_eq!(own.speed, Some(ride.game.sim.speed));
        assert!(own.calls.iter().any(|v| !v.pass && v.actual_dep.is_some()));
        let through = own.calls.iter().find(|v| v.pass && v.actual_dep.is_some()).unwrap();
        assert_eq!(own.delay, Some(through.actual_dep.unwrap() - through.dep.unwrap()));
        assert!(!own.delay_estimated);
        let sim = &ride.game.sim;
        let look = Look {
            view: Game::first_view(sim.mode),
            car: 0,
            sitting: false,
            at: None,
            cab: None,
        };
        let saved = Saved::new(sim, &ride.pick, look, "", MONDAY * 1000.).unwrap();
        let loaded = Saved::read(&saved.write(), &rail.network).unwrap();
        let (key, day) = loaded.timetable().unwrap();
        let pick = loaded.pick(Some(rail.runs(key, day).unwrap())).unwrap();
        let mut game = rail.depart(&pick, loaded.mode(), ride.game.preferences.clone(), MONDAY * 1000., None).unwrap();
        game.resume_from(&loaded, "", MONDAY * 1000.).unwrap();
        let resumed = Ride::new(game, pick, MONDAY * 1000.);
        let after = paused(&resumed, &rail, &catalog, None, day_runs).unwrap().finish();
        let train = &after.trains[after.player];
        assert!(after.partial_history);
        assert!((after.now - before.now).abs() < 0.001);
        assert!((train.d - own.d).abs() < 0.001);
        assert!((train.speed.unwrap() - own.speed.unwrap()).abs() < 0.001);
        assert_eq!(train.history.as_slice(), &[[after.now, train.d]]);
        assert!(train.calls.iter().all(|c| c.actual_arr.is_none() && c.actual_dep.is_none()));
        assert_eq!(train.delay, None);
    }

    fn free(rail: &Railway, key: &str, index: usize, start: f64) -> Ride {
        use seoul_port::{seoul::environment::Preferences, session::Pick, simulation::Mode};
        let pick = Pick {
            key: key.into(),
            index,
            dir: 1.,
            booking: None,
            vehicle: "312025".into(),
        };
        let prefs = Preferences {
            trains: false,
            radio: false,
            incidents: false,
            ..Preferences::default()
        };
        let mut game = rail.depart(&pick, Mode::Drive, prefs, start * 1000., None).unwrap();
        game.sim.environment_start = start * 1000.;
        Ride::new(game, pick, start * 1000.)
    }

    #[test]
    fn inner_circle_neighbours_are_the_same_trains_on_both_sides_of_guui() {
        let (rail, catalog) = lines();
        let index = rail.line("K2").unwrap().stops.iter().position(|s| s.name == "구의").unwrap();
        for clock in [MONDAY + 18. * 3600. + 17. * 60. + 15., MONDAY - 86400. + 9. * 3600. + 24. * 60. + 15.] {
            let ride = free(&rail, "K2", index, clock);
            let sim = &ride.game.sim;
            let mut traffic = traffic_of(&rail, sim);
            update(&mut traffic, sim);
            let pause = paused(&ride, &rail, &catalog, Some(&traffic), day_runs).unwrap();
            for (role, side) in [(Role::Ahead, 1.), (Role::Behind, -1.)] {
                let (name, gap, speed) = traffic
                    .scene_runs()
                    .filter(|r| !r.1)
                    .filter_map(|(name, _, at, speed, _)| {
                        let gap = ((at - sim.position) * side).rem_euclid(sim.course.length);
                        (gap > 0.).then_some((name?, gap, speed))
                    })
                    .min_by(|a, b| a.1.total_cmp(&b.1))
                    .unwrap();
                let train = &pause.book.trains[pause.book.ids[name]];
                assert_eq!((train.role, train.source, train.speed), (role, Source::Scene, Some(speed)));
                assert!((train.gap.unwrap() - gap).abs() < 0.001);
                assert!(gap < 900.);
            }
        }
    }

    #[test]
    #[ignore = "Full traffic sweep. Run separately with one test worker."]
    fn free_traffic_228_snapshots_match_the_observed_trajectories() {
        let (rail, catalog) = lines();
        let mut samples = [0; 2];
        for line in &catalog.routes {
            let key = &line.code;
            // One course and one set of traffic tables at a time. No vehicle
            // geometry, rendered frames, files of saves or device needed.
            let index = line.stops.iter().take(line.stops.len() - 1).position(|s| s.boardable).unwrap();
            let mut ride = free(&rail, key, index, MONDAY);
            let timed = service::available(key);
            let mut traffic = traffic_of(&rail, &ride.game.sim);
            for midnight in [MONDAY, MONDAY - 86400.] {
                for at in [28800., 46800., 84600.] {
                    let sim = &mut ride.game.sim;
                    sim.environment_start = (midnight + at) * 1000.;
                    ride.history = History::default();
                    ride.history.observe(sim);
                    // Interval trains are seeded at the beginning of a trip.
                    // Each time must be a fresh start, not a clock seek.
                    if !timed {
                        traffic = traffic_of(&rail, sim);
                    }
                    update(&mut traffic, sim);
                    let sim = &ride.game.sim;
                    let pause = paused(&ride, &rail, &catalog, Some(&traffic), day_runs).unwrap();
                    assert_eq!(
                        (pause.map.now, pause.map.holiday, pause.map.estimated),
                        (at, midnight < MONDAY, !timed),
                        "{key} {at}"
                    );
                    assert!(!pause.map.timetable_missing);
                    let own = &pause.book.trains[pause.map.player];
                    let center = sim.course.frame(sim.position);
                    assert_eq!(own.pos, Some([center.x, center.z]));
                    assert!(own.calls.is_empty());
                    let rows = &pause.book.trains;
                    let lap = sim.course.closed_circuit().then_some(sim.course.length);
                    let mut observed = HashSet::new();
                    for (name, reverse, d, v, interval) in traffic.scene_runs() {
                        if interval {
                            continue;
                        }
                        let name = name.unwrap();
                        let id = pause.book.ids[name];
                        let train = &rows[id];
                        observed.insert(id);
                        assert_eq!(train.source, Source::Scene, "{key} {at} {name}");
                        assert_eq!(train.dir, if reverse { -1 } else { 1 }, "{key} {at} {name}");
                        assert_eq!(train.speed, Some(v), "{key} {at} {name}");
                        assert_eq!(train.gap, Some(relative(d - sim.position, lap).abs()), "{key} {at} {name}");
                        assert!(train.pos.is_some());
                        if let Some(expected) = route_distance(&sim.course, d, &catalog.routes[train.route]) {
                            assert!((train.d - expected).abs() < 0.001, "{key} {at} {name}");
                        }
                    }
                    assert_eq!(rows.iter().filter(|t| t.source == Source::Scene).count(), observed.len(), "{key} {at}");
                    let intervals = rows.iter().filter(|t| t.source == Source::Interval).collect::<Vec<_>>();
                    assert_eq!(intervals.len(), traffic.interval_runs().count(), "{key} {at}");
                    for (id, d, v) in traffic.interval_runs() {
                        let train = intervals.iter().find(|t| t.interval_id == Some(id)).unwrap();
                        assert!(!timed && train.number.is_empty() && train.calls.is_empty());
                        assert_eq!(train.speed, Some(v));
                        assert_eq!(train.gap, Some((d - sim.position).abs()));
                        assert_eq!(train.d, route_distance(&sim.course, d, line).unwrap());
                    }
                    samples[usize::from(timed)] += 1;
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
