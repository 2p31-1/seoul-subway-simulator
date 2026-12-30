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
use crate::seoul::intercity_schedule::position_on_day;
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

/// 배치·접촉과 무관하게, 현재 화면의 눈에서 보이는 각 차량의 끝까지 잰다.
#[derive(Clone, Copy)]
struct TrainView {
    eye: Vector3,
    detailed: bool,
}
impl TrainView {
    fn distance(self, [x, y, z]: [f64; 3], length: f64) -> f64 {
        v3(x, y + 1.8, z).distance_to(self.eye) - length / 2.
    }
    /// 중경에는 움직이는 문과 행선판이 있다. 꺼진 동안과 근경을 준비하는 동안에도 그대로 보인다.
    fn level(self, position: [f64; 3], length: f64, current: Level, full: bool) -> Level {
        if self.detailed && full { Level::other(self.distance(position, length), current) } else { Level::Middle }
    }
    /// 첫 화면처럼 미리 만들 시간이 없었을 때는 기본 차체를 그대로 둔다.
    fn available(self, position: [f64; 3], length: f64, current: Level, ready: Option<bool>) -> Level {
        ready.map_or(Level::Far, |full| self.level(position, length, current, full))
    }
}

/// 거리 전환을 보류한 차종은 상세 끔과 같은 가동문 중경을 쓴다.
/// 준비 전 기본 차체와 편성별 열번·문 동작은 기존 경로에 맡긴다.
const MIDDLE_ONLY: &[IntercityKind] = &[IntercityKind::Mugunghwa];

fn full_detail(kind: IntercityKind, requested: bool, middle_only: &[IntercityKind]) -> bool {
    requested && !middle_only.contains(&kind)
}

fn needs_detail(ready: Option<bool>, full: bool, pending: bool) -> bool {
    !pending && ready.is_none_or(|built| full && !built)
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
    fn update(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink, shown: &Shown, elapsed: f64, view: TrainView) {
        for i in 0..self.cars.len() {
            let pose = shown.cars.iter().find(|p| p.car == i);
            let car = &mut self.cars[i];
            if car.visible != pose.is_some() {
                car.visible = pose.is_some();
                self.train.set_car_visible(sink, i, car.visible);
            }
            if let Some(CarPose { position, rotation, wire, .. }) = pose {
                let distance = view.distance(*position, self.train.spec.length);
                self.train.set_other_detail(sink, i, distance, view.detailed);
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
    /// 근경도 들어 있는 주형인지. 간편형에서 바꿀 때 문과 차체 단계가 같아도 새로 표시한다.
    full: bool,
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
    /// 차종마다 약 25~60 MB. 현재 보이는 편성 외에는 한 차종만 미리 준비한다.
    detail: Option<(bool, Detail)>,
    /// When one was last about.
    seen: f64,
}
/// Seconds for which the closer levels outlast the trains that show them.
const LINGER: f64 = 15.;
/// 차체가 가시권에 들기 전의 선행 준비 한계. 실제 열차 표시 범위는 바꾸지 않는다.
const PREFETCH: f64 = 1800.;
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
}
enum Made {
    Train(Box<Train>),
    Intercity(Box<Stand>),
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
    /// 기본 차체가 기다리는 대기열에 근경 작업을 넣지 않는다. 간선이 있는 노선마다 한 작업자만 둔다.
    closer: Option<Builder<(IntercityKind, bool), (), Detail>>,
    prefetched: Option<i64>,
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
        });
        let intercity = IntercityTraffic::new(c);
        let closer = intercity.as_ref().map(|_| {
            let shared = kit.clone();
            Builder::new(1, move |(kind, full), ()| {
                let detail = make_detail(&shared, stock(kind)).expect("closer levels of every kind").for_traffic();
                let detail = if full { detail } else { detail.middle_only() };
                shared.draw_maps(&detail.model);
                detail
            })
        });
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
            closer,
            prefetched: None,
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
        detailed: bool,
    ) {
        let (c, elapsed) = (sim.course, sim.elapsed);
        let view = TrainView { eye, detailed };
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
        self.follow(c, sim.service(), kit, sink, elapsed, view);
        self.meet(sim, clock, kit, sink, view);
        self.other.update(kit, sink, &self.traffic.other, elapsed, view);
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
            passing.update(kit, sink, &self.traffic.passing, elapsed, view);
        }
        let Some(intercity) = &mut self.intercity else { return };
        let opposing: Vec<[f64; 2]> = self.traffic.other.cars.iter().map(|p| [p.position[0], p.position[2]]).collect();
        intercity.update(sim, &opposing, signals);
        let mut kinds = Vec::new();
        // 문이 열린 열차를 먼저 준비한다. 같은 차종의 여러 편성은 한 주형을 쓴다.
        for open in [true, false] {
            for t in intercity.trains().iter().filter(|t| t.doors.iter().any(|d| *d > 0.) == open) {
                if !kinds.iter().any(|&(kind, _)| kind == t.kind) {
                    kinds.push((t.kind, u8::from(!open)));
                }
            }
        }
        self.poll_detail();
        for &(kind, rank) in &kinds {
            while !self.stock.contains_key(&kind) && let Some(made) = self.works.wait() {
                self.receive(made, sink);
            }
            self.order_detail(kind, detailed, elapsed, rank);
        }
        // 가시권을 벗어난 차종은 가장 최근 것 하나만, 최대 LINGER초 보관한다.
        let spare = self.stock.iter()
            .filter(|(k, s)| s.detail.is_some() && (elapsed - s.seen).abs() <= LINGER && !kinds.iter().any(|(kind, _)| kind == *k))
            .max_by(|a, b| a.1.seen.total_cmp(&b.1.seen))
            .map(|(&k, _)| k);
        for (&kind, stand) in &mut self.stock {
            if spare != Some(kind) && !kinds.iter().any(|&(k, _)| k == kind) {
                stand.detail = None;
            }
        }
        self.prepare_next(sim, signals, detailed, &kinds);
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
            let view = TrainView { detailed: full_detail(t.kind, detailed, MIDDLE_ONLY), ..view };
            let Stand { model, high: fast, shells, detail, .. } = &self.stock[&t.kind];
            let high = high(t.id);
            let guest = self.guests.entry(t.id).or_insert_with(|| {
                let hidden = |s: &Shell| Coach { visible: false, anchor: Matrix4::new(), body: s.turn, shell: s.bounds };
                let cars: Vec<Coach> = shells.iter().map(hidden).collect();
                let model = if high { fast.as_ref().unwrap_or(model) } else { model };
                let id = sink.insert(model.clone().under_roof());
                (0..cars.len()).for_each(|i| sink.set_node_visible(id, i + 1, false));
                Guest { id, high, levels: vec![Level::Far; cars.len()], cars, detail: None, full: false, screen: None, sign: None, doors: [0.; 2] }
            });
            let ready = detail.as_ref().map(|(full, _)| *full);
            let full = ready == Some(true);
            let detail = detail.as_ref().map(|(_, set)| set);
            let replaced = guest.detail.is_some() && detail.is_some() && guest.full != full;
            if replaced {
                guest.detail.take().into_iter().for_each(|id| sink.remove(id));
                guest.screen.take().into_iter().for_each(|s| s.remove(kit));
                guest.sign.take().into_iter().for_each(|s| s.remove(kit));
            }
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
                let now = guest.levels[i];
                let level = pose.map_or(Level::Far, |p| view.available(p.position, t.kind.lengths()[i], now, ready));
                if let Some(detail) = detail {
                    if level != Level::Far && guest.detail.is_none() {
                        guest.full = full;
                        let mut model = detail.model.clone();
                        let wire = if high { crate::scene::gwangmyeong_yard::WIRE } else { pickup::NORMAL };
                        pickup::align(&mut model, &detail.cars, stock(t.kind), wire);
                        let name = format!("{:?}", t.id);
                        if full {
                            guest.screen = guide::Live::new(kit, &name, &mut model);
                        }
                        let service = self.intercity.as_ref().and_then(|list| list.service(t.id));
                        guest.sign = signs::Live::for_service(kit, &name, &mut model, stock(t.kind), service);
                        guest.detail = Some(sink.insert(model.under_roof()));
                    }
                }
                if replaced || shown != car.visible || now != level {
                    sink.set_node_visible(guest.id, i + 1, car.visible && level == Level::Far);
                }
                guest.levels[i] = level;
                let (Some(id), Some(detail)) = (guest.detail, detail) else { continue };
                if level != Level::Far {
                    sink.set_transform(id, i + 1, &car.anchor);
                }
                if replaced || now != level || moved {
                    let parts = &detail.cars[i];
                    parts.show(sink, id, level, t.doors.iter().any(|d| *d > 0.));
                    for (node, local) in parts.opened(t.doors) {
                        sink.set_transform(id, node, &local);
                    }
                }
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
        for (kind, stand) in self.stock.iter_mut().filter(|(kind, _)| !about.contains(kind)) {
            stand.detail = None;
            if let Some(closer) = &mut self.closer {
                closer.cancel((*kind, false));
                closer.cancel((*kind, true));
            }
        }
    }
    /// 준비된 주형이 실제 화면의 편성에 쓰일 때만 정지 화면도 한 번 더 그린다.
    /// 기본 차체나 이미 보이던 가동문 중경을 먼저 지우지 않으며, 완료를 기다리지 않는다.
    pub fn poll_detail(&mut self) -> bool {
        let Some(closer) = &mut self.closer else { return false };
        let mut redraw = false;
        while let Some(((kind, full), detail)) = closer.poll() {
            let Some(stand) = self.stock.get_mut(&kind) else { continue };
            stand.detail = Some((full, detail));
            redraw |= self.intercity.as_ref().is_some_and(|list| list.trains().iter().any(|t| t.kind == kind && !t.cars.is_empty()));
        }
        drop(closer.take_discarded());
        redraw
    }
    fn order_detail(&mut self, kind: IntercityKind, full: bool, elapsed: f64, rank: u8) {
        let full = full_detail(kind, full, MIDDLE_ONLY);
        let (Some(stand), Some(closer)) = (self.stock.get_mut(&kind), &mut self.closer) else { return };
        stand.seen = elapsed;
        // 연달아 설정을 바꿔도 차종별로 진행 중인 한 건을 버리지 않고 쓴다.
        // 간편형 한 번, 켰을 때 필요하면 근경 한 번. 근경에도 간편형이 있어 그 반대 주문은 없다.
        let pending = closer.waits_for((kind, false)) || closer.waits_for((kind, true));
        if needs_detail(stand.detail.as_ref().map(|(ready, _)| *ready), full, pending) {
            closer.request((kind, full), rank, ());
        }
    }
    fn prepare_next(&mut self, sim: &DriveState, signals: Option<&Signals>, detailed: bool, visible: &[(IntercityKind, u8)]) {
        let tick = sim.elapsed.floor() as i64;
        if self.prefetched.replace(tick) == Some(tick) || self.closer.as_ref().is_none_or(|q| q.pending() != 0) {
            return;
        }
        let Some(list) = &self.intercity else { return };
        let showing = |kind| visible.iter().any(|&(k, _)| k == kind);
        // 직전에 지나간 차종을 보관 중이면 그 자리를 먼저 쓴다.
        let cached = self.stock.iter().any(|(&k, s)| !showing(k) && s.detail.is_some());
        let clock = intercity_clock(sim);
        let next = list.paths().iter().enumerate().filter_map(|(i, p)| {
            if showing(p.kind) || self.stock.get(&p.kind).is_none_or(|s| cached && s.detail.is_none()) {
                return None;
            }
            let held = signals.filter(|_| p.forward > 0.).and_then(|s| s.guest(i, sim.service_time())).map(|g| g.0);
            let at = held.or_else(|| position_on_day(&p.calls, p.forward, p.days, clock))?;
            let gap = (at - sim.position).abs();
            (gap <= PREFETCH).then_some((p.kind, gap))
        }).min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((kind, _)) = next {
            self.order_detail(kind, detailed, sim.elapsed, 2);
        }
    }
    /// The trains at the shared platforms of Gimpo Airport.
    fn meet(&mut self, sim: &DriveState, clock: Option<f64>, kit: &Surfaces, sink: &mut dyn SceneSink, view: TrainView) {
        let (c, elapsed) = (sim.course, sim.elapsed);
        let Some(mut across) = self.across.take() else { return };
        let service = c.track.service.as_ref().map(|s| (s.day.unwrap_or(0.) as usize, s.start + elapsed));
        let free = || clock.map(|at| (service_clock(at), at)).map(|(day, at)| (day.day, day.now + at - at.floor()));
        if let Some((day, time)) = service.or_else(free) {
            across.update(c, sim.position, day, time, view.eye);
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
                    train.update(kit, sink, &road.shown, elapsed, view);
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
    fn follow(&mut self, c: &Course, service: Option<&Service>, kit: &Surfaces, sink: &mut dyn SceneSink, elapsed: f64, view: TrainView) {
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
                consist.update(kit, sink, shown, elapsed, view);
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

#[cfg(test)]
mod visibility;

#[cfg(test)]
mod tests {
    use super::*;

    /// 준비 전에는 기본 차체, 준비 뒤에는 선택된 차종만 상세 끔과 같은 중경을 유지한다.
    #[test]
    fn intercity_middle_only_is_local_to_the_selected_kinds() {
        use IntercityKind::*;
        let choices = [Mugunghwa, Ktx, Cheongchun];
        assert!(MIDDLE_ONLY.iter().all(|k| choices.contains(k)));
        for mask in 0u8..8 {
            let mut held = Vec::new();
            for (bit, kind) in choices.into_iter().enumerate() {
                if mask & (1 << bit) != 0 {
                    held.push(kind);
                }
            }
            for kind in [Ktx, Sancheon, Srt, Eum, Cheongryong, Itx, Maeum, Cheongchun, Mugunghwa] {
                let fixed = match kind {
                    Mugunghwa => mask & 1 != 0,
                    Ktx => mask & 2 != 0,
                    Cheongchun => mask & 4 != 0,
                    _ => false,
                };
                for requested in [false, true] {
                    let detailed = full_detail(kind, requested, &held);
                    let view = TrainView { eye: v3(0., 1.8, 0.), detailed };
                    assert_eq!(detailed, requested && !fixed);
                    assert!(needs_detail(None, detailed, false));
                    assert!(!needs_detail(None, detailed, true));
                    assert_eq!(needs_detail(Some(false), detailed, false), requested && !fixed);
                    assert!(!needs_detail(Some(true), detailed, false));
                    for distance in [0., 99., 100., 100.1, 104., 107.9, 108., 900.] {
                        let p = [0., 0., distance + 10.];
                        for previous in [Level::Far, Level::Middle, Level::Near] {
                            let level = |ready| view.available(p, 20., previous, ready);
                            assert_eq!(level(None), Level::Far);
                            assert_eq!(level(Some(false)), Level::Middle);
                            let expected = if requested && !fixed {
                                Level::other(distance, previous)
                            } else {
                                Level::Middle
                            };
                            assert_eq!(level(Some(true)), expected, "{kind:?} {mask} {distance} {previous:?}");
                        }
                    }
                }
            }
        }
    }

    /// 정지 화면에서 완성 전 여러 번 설정을 뒤집어도 같은 작업은 겹치지 않는다.
    /// 기본형과 중경을 비우지 않고 완성된 단계로 한 번씩만 옮긴다.
    #[test]
    fn traffic_detail_does_not_hide_or_requeue_a_pending_train() {
        let position = [0., 0., 40.];
        let eye = v3(0., 1.8, 0.);
        let mut ready = None;
        let mut pending = None;
        let (mut orders, mut changes) = (0, 0);
        let mut old = Level::Far;
        for frame in 0..60 {
            if matches!(frame, 20 | 40) {
                ready = pending.take();
            }
            let detailed = frame >= 20 || frame % 2 == 1;
            let view = TrainView { eye, detailed };
            if needs_detail(ready, detailed, pending.is_some()) {
                pending = Some(detailed);
                orders += 1;
            }
            let level = view.available(position, 20., old, ready);
            let expected = if frame < 20 { Level::Far } else if frame < 40 { Level::Middle } else { Level::Near };
            assert_eq!(level, expected);
            changes += usize::from(level != old);
            old = level;
        }
        assert_eq!((orders, changes), (2, 2));
        assert!(!needs_detail(ready, false, false));
    }

    /// 정차 중 설정을 바꿔도 시점·차체가 움직일 필요가 없다. 근경이 아직 없으면 같은 가동문 중경을 유지한다.
    #[test]
    fn switching_traffic_detail_keeps_a_body_at_every_distance() {
        let on = TrainView { eye: v3(0., 1.8, 0.), detailed: true };
        let off = TrainView { detailed: false, ..on };
        for d in [0., 99., 100., 104., 109., 170., 184., 480., 700., 900.] {
            let position = [0., 0., d + 10.];
            assert_eq!(on.distance(position, 20.), d);
            for was in [Level::Far, Level::Middle, Level::Near] {
                assert_eq!(off.level(position, 20., was, false), Level::Middle);
                assert_eq!(off.level(position, 20., was, true), Level::Middle);
                assert_eq!(on.level(position, 20., was, false), Level::Middle);
                let expected = if d <= 100. || was == Level::Near && d < 108. { Level::Near } else { Level::Middle };
                assert_eq!(on.level(position, 20., was, true), expected);
            }
        }
    }

    /// 0.1초 간격의 접근과 이탈에 사용되는 거리 판정만 검증한다. 색·조명과 프레임 시간은 그림과 기기로 따로 잰다.
    #[test]
    fn all_intercity_cars_keep_their_moving_door_body_on_approach() {
        use IntercityKind::*;
        let on = TrainView { eye: v3(0., 1.8, 0.), detailed: true };
        let off = TrainView { detailed: false, ..on };
        for kind in [Ktx, Sancheon, Srt, Eum, Cheongryong, Itx, Maeum, Cheongchun, Mugunghwa] {
            for &length in kind.lengths() {
                for speed in [60., 100.] {
                    let mut level = Level::Middle;
                    let mut changes = 0;
                    for frame in -550..=550 {
                        let z = f64::from(frame) * speed / 36.;
                        let p = [0., 0., z];
                        let gap = z.abs() - length / 2.;
                        let next = on.level(p, length, level, true);
                        assert_eq!(off.level(p, length, level, true), Level::Middle);
                        assert_ne!(next, Level::Far);
                        if gap <= 100. {
                            assert_eq!(next, Level::Near);
                        } else if gap >= 108. {
                            assert_eq!(next, Level::Middle);
                        }
                        changes += usize::from(next != level);
                        level = next;
                    }
                    assert_eq!(changes, 2, "{kind:?} {speed} km/h");
                }
            }
        }
    }
}
