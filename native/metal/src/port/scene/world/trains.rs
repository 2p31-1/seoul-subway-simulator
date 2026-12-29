//! The trains beside the player's: one from the other direction, one that
//! overtakes at a station, and the intercity trains.
use super::build::Builder;
use super::player::distant_canvases;
use super::shelter::Shelter;
use crate::course::Course;
use crate::geom::{Euler, Matrix4, Order, Quaternion, Vector3, v3};
use crate::material::Surfaces;
use crate::drive::signals::Signals;
use crate::lines::Line;
use crate::model::{Draw, Model, ModelId, SceneSink};
use crate::scene::gimpo_trains::Across;
use crate::scene::intercity::{IntercityKind, IntercityTraffic, TrainId, intercity_clock};
use crate::scene::passengers::Carriage;
use crate::scene::passengers::others::{Sight, Strangers};
use crate::scene::road_rail::{Cars, car};
use crate::scene::traffic::{CarPose, FreeDay, Shown, Traffic};
use crate::scene::train_contact::{Bounds, Coach, Contact, Formation, Player, train_contact};
use crate::seoul::calendar::service_clock;
use crate::seoul::drive_state::DriveState;
use crate::seoul::service::Service;
use crate::train::index::{Train, make_train, train_spec};
use crate::train::express::{Detail, Level, guide, make_detail, pickup, signs};
use crate::train::seated_load::seat_density;
use crate::train::intercity::{self, make_intercity};
use crate::train::printing::{RunLabels, StopLabel};
use std::collections::HashMap;
use std::sync::Arc;

pub(super) fn matrix(position: [f64; 3], rotation: [f64; 3]) -> Matrix4 {
    let ([x, y, z], [a, b, c]) = (position, rotation);
    let turn = *Quaternion::default().set_from_euler(Euler::ordered(a, b, c, Order::YXZ));
    *Matrix4::new().compose(v3(x, y, z), turn, v3(1., 1., 1.))
}

/// A background train whose cars are all in the scene, mostly hidden.
struct Consist {
    train: Train,
    /// As last drawn, for `train_contact`.
    cars: Vec<Coach>,
    turns: Vec<Matrix4>,
    /// Those aboard, from when it first comes near.
    people: Option<Strangers>,
}
/// How a background train is labelled.
struct Labels {
    id: String,
    line: Arc<Line>,
    destination: String,
    service: String,
    run: RunLabels,
}
/// Takes a while, so it is done ahead on a thread of its own.
fn assemble(kit: &Surfaces, order: Labels) -> Train {
    let Labels { id, line, destination, service, run } = order;
    let spec = train_spec(&line.code, &destination, &line.stops, &run);
    let canvases = distant_canvases(&line.code, &spec, &destination, &service, &line.stops, &run);
    make_train(kit, &id, &line.code, spec, &canvases, true)
}
fn calls(list: impl Iterator<Item = StopLabel>, type_: &str) -> RunLabels {
    RunLabels { calls: Some(list.collect()), type_: Some(type_.into()), low_detail: true, ..RunLabels::default() }
}
impl Consist {
    fn new(mut train: Train, sink: &mut dyn SceneSink) -> Self {
        let bodies = train.bodies();
        train.show(sink);
        let length = train.spec.length;
        let (mut cars, mut turns) = (vec![], vec![]);
        for (i, (turn, size)) in bodies.into_iter().enumerate() {
            train.set_car_visible(sink, i, false);
            let shell = Some(Bounds { min: size.min, max: size.max }).filter(|b| b.is_shell(length));
            cars.push(Coach { visible: false, anchor: Matrix4::new(), body: turn, shell });
            turns.push(turn);
        }
        Self { train, cars, turns, people: None }
    }
    fn update(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink, shown: &Shown, elapsed: f64) {
        for i in 0..self.cars.len() {
            let pose = shown.cars.iter().find(|p| p.car == i);
            let car = &mut self.cars[i];
            if car.visible != pose.is_some() {
                car.visible = pose.is_some();
                self.train.set_car_visible(sink, i, car.visible);
            }
            if let Some(CarPose { position, rotation, wire, .. }) = pose {
                car.anchor = matrix(*position, *rotation);
                car.body = *Matrix4::new().multiply_matrices(car.anchor, self.turns[i]);
                self.train.place(sink, i, car.anchor);
                self.train.touch(sink, i, *wire);
            }
        }
        // It may run on while none of its cars is in range.
        if shown.updated {
            let m = &shown.motion;
            self.train.update(kit, sink, m.speed, 0., m.left, m.right, elapsed);
        }
    }
    /// The people in its cars. `id` tells it from the other trains of this trip.
    fn board(&mut self, sink: &mut dyn SceneSink, shown: &Shown, density: f64, id: i64, sight: &Sight) {
        let spec = &self.train.spec;
        let cars: Vec<(usize, Carriage)> = self.cars.iter().zip(0..).filter(|(c, _)| c.visible).filter_map(|(c, i)| {
            let pose = shown.cars.iter().find(|p| p.car == i)?;
            Some((i, Carriage { world: c.anchor, yaw: pose.rotation[1] }))
        }).collect();
        if cars.is_empty() && self.people.is_none() {
            return;
        }
        let people = self.people.get_or_insert_with(|| Strangers::new(&spec.code, [id, spec.count as i64, 0], density));
        people.update(spec, &cars, shown.motion.speed / 3.6, sight, sink);
    }
    fn dispose(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink) {
        self.train.dispose(kit, sink);
        if let Some(people) = &mut self.people {
            people.dispose(sink);
        }
    }
}

struct Guest {
    id: ModelId,
    high: bool,
    cars: Vec<Coach>,
    /// The two closer levels, added when the train first comes near.
    detail: Option<ModelId>,
    /// What the displays of the saloon say.
    screen: Option<guide::Live>,
    /// 문 옆 표시기의 번호와 행선.
    sign: Option<signs::Live>,
    levels: Vec<Level>,
    doors: [f64; 2],
}
/// Everything ready to be shown of one kind of intercity train.
struct Stand {
    model: Model,
    /// 별도 원경은 고속선을 함께 쓰는 두 계통에서만 보관한다.
    high: Option<Model>,
    shells: Arc<[Shell]>,
    /// The two closer levels of one set are 25 to 60 MB, so they are made when a train of the
    /// kind turns up, half a kilometre away, and go some time after the last one has.
    detail: Option<Detail>,
    /// When one was last about.
    seen: f64,
}
/// Seconds for which the closer levels outlast the trains that show them.
const LINGER: f64 = 15.;
pub(in crate::scene) struct Shell {
    pub turn: Matrix4,
    pub bounds: Option<Bounds>,
}
pub(in crate::scene) fn shells(model: &Model, lengths: &[f64]) -> Arc<[Shell]> {
    let car = |(i, length): (usize, &f64)| {
        // The body is the first draw below the node of the car.
        let below = |d: &&Draw| d.node == i + 1 || model.nodes[d.node].parent == Some(i + 1);
        let draw = model.draws.iter().find(below).expect("a body for each car");
        let size = draw.shape.bounding_box();
        let turn = if draw.node == i + 1 { Matrix4::new() } else { model.nodes[draw.node].local };
        Shell { turn, bounds: Some(Bounds { min: size.min, max: size.max }).filter(|b| b.is_shell(*length)) }
    };
    lengths.iter().enumerate().map(car).collect()
}
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Stock {
    Passing,
    /// A train on the same road, by its place in the timetable.
    Same(usize),
    /// On a road of `Across`.
    Across(usize),
    Intercity(IntercityKind),
    /// The closer levels of one.
    Closer(IntercityKind),
}
enum Made {
    Train(Box<Train>),
    Intercity(Box<Stand>),
    Closer(Box<Detail>),
}
pub struct OtherTrains {
    pub traffic: Traffic,
    intercity: Option<IntercityTraffic>,
    other: Consist,
    /// Opposing trains met so far.
    met: i64,
    passing: Option<Consist>,
    same: HashMap<usize, Consist>,
    /// All that were asked for, and in which service.
    ordered: Vec<usize>,
    lap: usize,
    /// The trains of both lines at Gimpo Airport on the roads that are not the player's.
    pub across: Option<Across>,
    beyond: HashMap<usize, Consist>,
    across_ids: HashMap<usize, String>,
    guests: HashMap<TrainId, Guest>,
    /// One set of each kind that can turn up, and its bodies.
    stock: HashMap<IntercityKind, Stand>,
    works: Builder<Stock, Option<Labels>, Made>,
}
impl OtherTrains {
    /// The train from the other direction. May run on any thread.
    pub fn assemble(c: &Course, kit: &Surfaces) -> Train {
        let run = calls(c.stations.iter().rev().map(|s| s.stop.clone()), "일반");
        let destination = if c.closed_circuit() { "순환".into() } else { c.stations[0].stop.name.clone() };
        assemble(kit, Labels { id: "other".into(), line: c.line.clone(), destination, service: "34".into(), run })
    }
    pub fn new(
        other: Train,
        c: &Course,
        kit: &Arc<Surfaces>,
        sink: &mut dyn SceneSink,
        [start, elapsed]: [f64; 2],
        timetable: Option<[FreeDay; 2]>,
    ) -> Self {
        let shared = kit.clone();
        let shared_fast_line = crate::train::collector::variable(&c.line.code);
        let mut works = Builder::new(1, move |key, order: Option<Labels>| match key {
            Stock::Passing | Stock::Same(_) | Stock::Across(_) => Made::Train(Box::new(assemble(&shared, order.expect("the labels of the train")))),
            Stock::Intercity(kind) => {
                let kind = stock(kind);
                let (mut model, lengths) = make_intercity(&shared, kind);
                // 이음·청룡은 정지 자세의 습판이 기존선 높이와도 조금 달라 함께 맞춘다.
                if matches!(kind, intercity::IntercityKind::Eum | intercity::IntercityKind::Cheongryong) {
                    model = pickup::far(&model, kind, pickup::NORMAL).expect("an EMU with a collector");
                }
                let high = if shared_fast_line {
                    pickup::far(&model, kind, crate::scene::gwangmyeong_yard::WIRE)
                } else {
                    None
                };
                let shells = shells(&model, &lengths);
                shared.draw_maps(&model);
                Made::Intercity(Box::new(Stand { model, high, shells, detail: None, seen: 0. }))
            }
            Stock::Closer(kind) => {
                let detail = make_detail(&shared, stock(kind)).expect("closer levels of every kind");
                shared.draw_maps(&detail.model);
                Made::Closer(Box::new(detail))
            }
        });
        let intercity = IntercityTraffic::new(c);
        if let Some(list) = &intercity {
            list.kinds().for_each(|kind| works.request(Stock::Intercity(kind), 1, None));
        }
        Self {
            traffic: Traffic::new(c, start, elapsed, timetable),
            intercity,
            other: Consist::new(other, sink),
            met: 0,
            passing: None,
            same: HashMap::new(),
            ordered: vec![],
            lap: 0,
            across: None,
            beyond: HashMap::new(),
            across_ids: HashMap::new(),
            guests: HashMap::new(),
            stock: HashMap::new(),
            works,
        }
    }
    /// The train that overtakes at `station`, if one does. The web makes it
    /// when it is first needed and keeps its number from then on.
    fn expect(&mut self, c: &Course, station: usize) -> bool {
        let Some(service) = &c.track.service else { return false };
        let st = &c.stations[station];
        let Some(call) = service.times.get(&st.i).filter(|t| st.siding.is_some() && t.pass_at.is_some_and(|t| t != 0.)) else { return false };
        let run = calls(c.stations.iter().map(|s| s.stop.clone()), "급행");
        let destination = c.stations.last().unwrap().stop.name.clone();
        let service = call.other.clone().unwrap_or_default();
        self.works.request(Stock::Passing, 0, Some(Labels { id: "passing".into(), line: c.line.clone(), destination, service, run }));
        true
    }
    fn receive(&mut self, (key, made): (Stock, Made), sink: &mut dyn SceneSink) {
        match (key, made) {
            (Stock::Passing, Made::Train(train)) => self.passing = Some(Consist::new(*train, sink)),
            (Stock::Same(id), Made::Train(train)) => drop(self.same.insert(id, Consist::new(*train, sink))),
            (Stock::Across(i), Made::Train(train)) => drop(self.beyond.insert(i, Consist::new(*train, sink))),
            (Stock::Intercity(kind), Made::Intercity(stand)) => drop(self.stock.insert(kind, *stand)),
            (Stock::Closer(kind), Made::Closer(detail)) => self.stock.get_mut(&kind).expect("the kind itself comes first").detail = Some(*detail),
            _ => unreachable!("stock of another kind"),
        }
    }
    /// The visible cars of every train but the player's.
    pub fn cars(&self) -> Vec<Cars> {
        let shown = [&self.traffic.other, &self.traffic.passing].into_iter().chain(self.traffic.same.iter().map(|(_, s)| s));
        let trains = self.intercity.iter().flat_map(|list| list.trains());
        shown
            .map(|t| t.cars.iter().map(|p| car(p.position, p.rotation)).collect())
            .chain(trains.map(|t| t.cars.iter().map(|p| car(p.position, p.rotation)).collect()))
            .collect()
    }
    pub fn update(
        &mut self,
        kit: &Surfaces,
        sink: &mut dyn SceneSink,
        sim: &DriveState,
        signals: Option<&Signals>,
        eye: Vector3,
    ) {
        let (c, elapsed) = (sim.course, sim.elapsed);
        while let Some(made) = self.works.poll() {
            self.receive(made, sink);
        }
        for made in self.works.take_discarded() {
            if let Made::Train(mut train) = made {
                train.dispose(kit, sink);
            }
        }
        // A free run keeps to the environment clock.
        let clock = sim.service().is_none().then(|| sim.environment_start / 1000. + elapsed);
        self.traffic.update(c, sim.service(), sim.position, elapsed, clock, signals);
        self.follow(c, sim.service(), kit, sink, elapsed);
        self.meet(sim, clock, kit, sink, eye);
        self.other.update(kit, sink, &self.traffic.other, elapsed);
        if self.passing.is_none() && signals.is_none() {
            let needed = self.traffic.passing.updated;
            // Under way to a station where one is due, or already there.
            if !self.works.waits_for(Stock::Passing) {
                self.expect(c, if needed { c.nearest(sim.position).index } else { sim.target });
            }
            while needed && self.passing.is_none() && let Some(made) = self.works.wait() {
                self.receive(made, sink);
            }
        }
        if let Some(passing) = &mut self.passing {
            passing.update(kit, sink, &self.traffic.passing, elapsed);
        }
        let Some(intercity) = &mut self.intercity else { return };
        let opposing: Vec<[f64; 2]> = self.traffic.other.cars.iter().map(|p| [p.position[0], p.position[2]]).collect();
        intercity.update(sim, &opposing, signals);
        let kinds: Vec<IntercityKind> = intercity.trains().iter().map(|t| t.kind).collect();
        for kind in kinds {
            while !self.stock.contains_key(&kind) && let Some(made) = self.works.wait() {
                self.receive(made, sink);
            }
            let stand = self.stock.get_mut(&kind).expect("a set of every kind");
            stand.seen = elapsed;
            if stand.detail.is_none() {
                self.works.request(Stock::Closer(kind), 0, None);
            }
        }
        for stand in self.stock.values_mut().filter(|s| (elapsed - s.seen).abs() > LINGER) {
            stand.detail = None;
        }
        self.close_up(sink, eye);
        let Some(list) = &self.intercity else { return };
        let trains = list.trains();
        // 수서 쪽은 합류한 뒤에만, 광명 쪽은 구내에서만 배경 고속열차가 보인다.
        // 같은 열번이 기존선에서 사라진 뒤 광명에서 다시 나타나도 그 구간의 원경을 고른다.
        let high = |id| match c.line.code.as_str() {
            "KoS" => true,
            "K1G" => list.run(id).is_some_and(|(path, d)| path.via_gm && c.nearest(d).stop.code == "P144-1"),
            _ => false,
        };
        self.guests.retain(|id, guest| {
            let stays = trains.iter().any(|t| t.id == *id) && guest.high == high(*id);
            if !stays {
                sink.remove(guest.id);
                guest.detail.into_iter().for_each(|id| sink.remove(id));
                guest.screen.take().into_iter().for_each(|s| s.remove(kit));
                guest.sign.take().into_iter().for_each(|s| s.remove(kit));
            }
            stays
        });
        for t in trains {
            let Stand { model, high: fast, shells, detail, .. } = &self.stock[&t.kind];
            let high = high(t.id);
            let guest = self.guests.entry(t.id).or_insert_with(|| {
                let hidden = |s: &Shell| Coach { visible: false, anchor: Matrix4::new(), body: s.turn, shell: s.bounds };
                let cars: Vec<Coach> = shells.iter().map(hidden).collect();
                let model = if high { fast.as_ref().unwrap_or(model) } else { model };
                let id = sink.insert(model.clone().under_roof());
                (0..cars.len()).for_each(|i| sink.set_node_visible(id, i + 1, false));
                Guest { id, high, levels: vec![Level::Far; cars.len()], cars, detail: None, screen: None, sign: None, doors: [0.; 2] }
            });
            let moved = guest.doors != t.doors;
            guest.doors = t.doors;
            for (i, car) in guest.cars.iter_mut().enumerate() {
                let pose = t.cars.iter().find(|p| p.car == i);
                let shown = car.visible;
                car.visible = pose.is_some();
                if let Some(p) = pose {
                    car.anchor = matrix(p.position, p.rotation);
                    car.body = *Matrix4::new().multiply_matrices(car.anchor, shells[i].turn);
                    sink.set_transform(guest.id, i + 1, &car.anchor);
                }
                let (now, mut level) = (guest.levels[i], Level::Far);
                if let (Some(p), Some(detail)) = (pose, detail) {
                    let [x, y, z] = p.position;
                    level = Level::at(v3(x, y + 1.8, z).distance_to(eye) - t.kind.lengths()[i] / 2., now);
                    if level != Level::Far && guest.detail.is_none() {
                        let mut model = detail.model.clone();
                        let wire = if high { crate::scene::gwangmyeong_yard::WIRE } else { pickup::NORMAL };
                        pickup::align(&mut model, &detail.cars, stock(t.kind), wire);
                        let name = format!("{:?}", t.id);
                        guest.screen = guide::Live::new(kit, &name, &mut model);
                        let service = self.intercity.as_ref().and_then(|list| list.service(t.id));
                        let words = service.map_or_else(signs::Words::default, |(number, end)| signs::Words::new(number, end));
                        guest.sign = signs::Live::new(kit, &name, &mut model, stock(t.kind), words);
                        guest.detail = Some(sink.insert(model.under_roof()));
                    }
                }
                if shown != car.visible || now != level {
                    sink.set_node_visible(guest.id, i + 1, car.visible && level == Level::Far);
                }
                let (Some(id), Some(detail)) = (guest.detail, detail) else { continue };
                if level != Level::Far {
                    sink.set_transform(id, i + 1, &car.anchor);
                }
                if now != level || moved {
                    let parts = &detail.cars[i];
                    parts.show(sink, id, level, t.doors.iter().any(|d| *d > 0.));
                    for (node, local) in parts.opened(t.doors) {
                        sink.set_transform(id, node, &local);
                    }
                }
                guest.levels[i] = level;
            }
            let run = list.run(t.id);
            if let (Some(screen), Some((path, at))) = (&mut guest.screen, run)
                && guest.levels.contains(&Level::Near)
            {
                screen.update(kit, path, intercity_clock(sim), at, elapsed);
            }
        }
    }
    /// 보이는 차마다 역의 등을 받는 몫을 넘긴다.
    pub fn shade(&self, sink: &mut dyn SceneSink, shelter: &Shelter) {
        let visible = |cars: &[Coach]| -> Vec<(usize, Matrix4)> {
            cars.iter().enumerate().filter(|(_, car)| car.visible).map(|(i, car)| (i, car.anchor)).collect()
        };
        let own = [&self.other].into_iter().chain(&self.passing).chain(self.same.values()).chain(self.beyond.values());
        for one in own {
            for (i, at) in visible(&one.cars) {
                one.train.light_outside(sink, i, shelter.share(&at, one.train.spec.length));
            }
        }
        for t in self.guests() {
            let Some(guest) = self.guests.get(&t.id) else { continue };
            for (i, at) in visible(&guest.cars) {
                let share = shelter.share(&at, t.kind.lengths()[i]);
                for id in [Some(guest.id), guest.detail].into_iter().flatten() {
                    sink.set_node_shade(id, i + 1, share);
                }
            }
        }
    }
    /// Drop the closer levels of the trains that are not about.
    pub fn spare(&mut self) {
        let about: Vec<IntercityKind> = self.guests().iter().map(|t| t.kind).collect();
        self.stock.iter_mut().filter(|(kind, _)| !about.contains(kind)).for_each(|(_, stand)| stand.detail = None);
    }
    /// The closer levels are here before a train is near enough for them.
    fn close_up(&mut self, sink: &mut dyn SceneSink, eye: Vector3) {
        let trains = self.intercity.as_ref().map_or(&[][..], |list| list.trains());
        let near = |t: &crate::scene::intercity::Train| {
            let gap = |p: &crate::scene::intercity::CarPose| v3(p.position[0], p.position[1] + 1.8, p.position[2]).distance_to(eye) - t.kind.lengths()[p.car] / 2.;
            t.cars.iter().any(|p| Level::at(gap(p), Level::Middle) != Level::Far)
        };
        let kinds: Vec<IntercityKind> = trains.iter().filter(|t| near(t)).map(|t| t.kind).collect();
        for kind in kinds {
            while self.stock[&kind].detail.is_none() && let Some(made) = self.works.wait() {
                self.receive(made, sink);
            }
        }
    }
    /// The trains at the shared platforms of Gimpo Airport.
    fn meet(&mut self, sim: &DriveState, clock: Option<f64>, kit: &Surfaces, sink: &mut dyn SceneSink, eye: Vector3) {
        let (c, elapsed) = (sim.course, sim.elapsed);
        let Some(mut across) = self.across.take() else { return };
        let service = c.track.service.as_ref().map(|s| (s.day.unwrap_or(0.) as usize, s.start + elapsed));
        let free = || clock.map(|at| (service_clock(at), at)).map(|(day, at)| (day.day, day.now + at - at.floor()));
        if let Some((day, time)) = service.or_else(free) {
            across.update(c, sim.position, day, time, eye);
            for (i, road) in across.roads.iter().enumerate() {
                let key = Stock::Across(i);
                let current = road.current();
                if self.across_ids.get(&i) != current.map(|r| &r.number) {
                    self.works.cancel(key);
                    self.across_ids.remove(&i);
                    if let Some(mut old) = self.beyond.remove(&i) {
                        old.dispose(kit, sink);
                    }
                }
                let Some(active) = current else { continue };
                if !self.beyond.contains_key(&i) && !self.works.waits_for(key) {
                    let line = &road.line;
                    let stops = active.calls.iter().enumerate().filter(|(j, row)| *j == 0 || row.arr > 0.);
                    let run = calls(stops.filter_map(|(_, row)| line.stops.get(row.station as usize).cloned()), &active.type_);
                    let last = active.calls.last().and_then(|row| line.stops.get(row.station as usize));
                    let destination = last.map_or_else(String::new, |s| s.name.clone());
                    let id = format!("across{i}");
                    self.across_ids.insert(i, active.number.clone());
                    self.works.request(key, 1, Some(Labels { id, line: line.clone(), destination, service: active.number.clone(), run }));
                }
                while !road.shown.cars.is_empty() && !self.beyond.contains_key(&i) && let Some(made) = self.works.wait() {
                    self.receive(made, sink);
                }
                if let Some(train) = self.beyond.get_mut(&i) {
                    train.update(kit, sink, &road.shown, elapsed);
                }
            }
        }
        self.across = Some(across);
    }
    /// The people in the trains near by, after `update`. `clock` is in seconds of the day.
    pub fn board(&mut self, sink: &mut dyn SceneSink, c: &Course, clock: f64, sight: &Sight) {
        // Loads differ from train to train by up to a tenth.
        let load = |station: usize, id: i64| {
            let stop = &c.stations[station.min(c.stations.len() - 1)].stop;
            let own = seat_density(clock / 3600., &stop.name, stop.transfers.as_ref().map_or(0, Vec::len) as f64);
            (own + (id.rem_euclid(7) as f64 - 3.) / 30.).clamp(0.02, 0.97)
        };
        // The next opposing train has the same models but other people.
        let shown = &self.traffic.other;
        if shown.cars.is_empty() && let Some(mut people) = self.other.people.take() {
            people.dispose(sink);
            self.met += 1;
        }
        let met = self.met;
        self.other.board(sink, shown, load(shown.motion.station, met), met, sight);
        if let Some(passing) = &mut self.passing {
            let shown = &self.traffic.passing;
            passing.board(sink, shown, load(shown.motion.station, -1), -1, sight);
        }
        for (id, shown) in &self.traffic.same {
            if let Some(consist) = self.same.get_mut(id) {
                let own = 10_000 + *id as i64;
                consist.board(sink, shown, load(shown.motion.station, own), own, sight);
            }
        }
        for (i, road) in self.across.iter().flat_map(|a| a.roads.iter().enumerate()) {
            if let Some(consist) = self.beyond.get_mut(&i) {
                let own = 20_000 + i as i64;
                consist.board(sink, &road.shown, load(road.shown.motion.station, own), own, sight);
            }
        }
    }
    /// Where the doors of those trains are open, for the screen doors.
    pub fn across_doors(&self, c: &Course) -> Vec<([f64; 3], f64)> {
        self.across.as_ref().map_or(vec![], |a| a.doors(c))
    }
    /// The trains ahead and behind on the same road.
    fn follow(&mut self, c: &Course, service: Option<&Service>, kit: &Surfaces, sink: &mut dyn SceneSink, elapsed: f64) {
        let same = std::mem::take(&mut self.traffic.same);
        // On the next lap of Line 2 they have other places in the timetable.
        let lap = service.map_or(0, |s| std::ptr::from_ref(s) as usize);
        if std::mem::replace(&mut self.lap, lap) != lap {
            for (id, mut consist) in self.same.drain() {
                self.works.cancel(Stock::Same(id));
                consist.dispose(kit, sink);
            }
            for id in std::mem::take(&mut self.ordered) {
                self.works.cancel(Stock::Same(id));
            }
        }
        let gone: Vec<usize> = self.same.keys().copied().filter(|id| same.iter().all(|s| s.0 != *id)).collect();
        for id in gone {
            self.same.remove(&id).unwrap().dispose(kit, sink);
        }
        for (id, shown) in &same {
            let key = Stock::Same(*id);
            if !self.same.contains_key(id) && !self.works.waits_for(key) {
                self.order(c, service, *id);
            }
            // It is made a while before it comes into sight.
            while !shown.cars.is_empty() && !self.same.contains_key(id) && let Some(made) = self.works.wait() {
                self.receive(made, sink);
            }
            if let Some(consist) = self.same.get_mut(id) {
                consist.update(kit, sink, shown, elapsed);
            }
        }
        self.traffic.same = same;
    }
    fn order(&mut self, c: &Course, service: Option<&Service>, id: usize) {
        let Some(train) = service.and_then(|s| s.signal_trains.as_ref()?.get(id)).or_else(|| self.traffic.free_train(id)) else { return };
        let end = train.calls.last().map_or(c.length, |c| c.station);
        let run = calls(c.stations.iter().map(|s| s.stop.clone()), if train.express || train.calls.iter().skip(1).any(|c| c.arr == 0.) { "급행" } else { "일반" });
        let labels = Labels {
            id: format!("same{id}"),
            line: c.line.clone(),
            destination: if train.onward { "순환".into() } else { c.nearest(end).stop.name.clone() },
            service: train.number.clone(),
            run,
        };
        self.works.request(Stock::Same(id), 0, Some(labels));
        // 자유 운전은 영업일과 열번에 고유한 id를 쓰며 회차 때 재사용할 주문이 없다.
        if service.is_some() {
            self.ordered.push(id);
        }
    }
    /// Where the cars of the trains on this line stand that can be seen.
    pub fn places(&self) -> impl Iterator<Item = Vector3> {
        let cars = self.other.cars.iter().chain(self.passing.iter().chain(self.same.values()).flat_map(|p| &p.cars));
        cars.filter(|c| c.visible).map(|c| {
            let e = &c.anchor.elements;
            v3(e[12], e[13], e[14])
        })
    }
    /// The wipers of those that face the player.
    pub fn wipe(&mut self, sink: &mut dyn SceneSink, at: f64) {
        let list = [Some(&mut self.other), self.passing.as_mut()];
        for consist in list.into_iter().flatten().chain(self.beyond.values_mut()).filter(|c| c.cars.iter().any(|car| car.visible)) {
            consist.train.wipe(sink, at);
        }
    }
    /// The intercity trains on the other tracks.
    pub fn guests(&self) -> &[crate::scene::intercity::Train] {
        self.intercity.as_ref().map_or(&[], |list| list.trains())
    }
    pub fn intercity(&self) -> Option<&IntercityTraffic> {
        self.intercity.as_ref()
    }
    /// The models of the train from the other direction.
    pub fn opposing(&self) -> impl Iterator<Item = ModelId> {
        self.other.train.models().chain(self.other.people.iter().flat_map(|p| p.models()))
    }
    /// `checkContact` for a train that is being driven.
    pub fn contact(&self, player: &Player) -> Option<Contact> {
        let mut cars = vec![&self.other.cars[..]];
        cars.extend(self.passing.iter().chain(self.same.values()).map(|p| &p.cars[..]));
        let guests: Vec<Formation> = match &self.intercity {
            None => vec![],
            Some(list) => {
                let train = |t: &crate::scene::intercity::Train| {
                    Some(Formation { cars: &self.guests.get(&t.id)?.cars, lengths: t.kind.lengths() })
                };
                list.trains().iter().filter_map(train).collect()
            }
        };
        train_contact(player, &cars, &guests)
    }
    pub fn dispose(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink) {
        self.other.dispose(kit, sink);
        if let Some(mut passing) = self.passing.take() {
            passing.dispose(kit, sink);
        }
        self.same.drain().chain(self.beyond.drain()).for_each(|(_, mut s)| s.dispose(kit, sink));
        self.guests.drain().for_each(|(_, g)| {
            sink.remove(g.id);
            g.detail.into_iter().for_each(|id| sink.remove(id));
            g.screen.into_iter().for_each(|s| s.remove(kit));
            g.sign.into_iter().for_each(|s| s.remove(kit));
        });
    }
}
fn stock(kind: IntercityKind) -> intercity::IntercityKind {
    use intercity::IntercityKind as To;
    match kind {
        IntercityKind::Ktx => To::Ktx,
        IntercityKind::Sancheon => To::Sancheon,
        IntercityKind::Eum => To::Eum,
        IntercityKind::Cheongryong => To::Cheongryong,
        IntercityKind::Mugunghwa => To::Mugunghwa,
        IntercityKind::Itx => To::Itx,
        IntercityKind::Srt => To::Srt,
        IntercityKind::Cheongchun => To::Cheongchun,
        IntercityKind::Maeum => To::Maeum,
    }
}
