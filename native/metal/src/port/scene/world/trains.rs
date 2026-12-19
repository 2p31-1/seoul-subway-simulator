//! The trains beside the player's: one from the other direction, one that
//! overtakes at a station, and the intercity trains.
use super::player::distant_canvases;
use crate::course::Course;
use crate::geom::{Euler, Matrix4, Order, Quaternion, v3};
use crate::material::Surfaces;
use crate::model::{ModelId, SceneSink};
use crate::scene::intercity::{IntercityKind, IntercityTraffic, TrainId};
use crate::scene::traffic::{CarPose, Shown, Traffic};
use crate::scene::train_contact::{Bounds, Coach, Contact, Formation, Player, train_contact};
use crate::seoul::drive_state::DriveState;
use crate::train::index::{Train, make_train, train_spec};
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
}
impl Consist {
    fn new(kit: &Surfaces, sink: &mut dyn SceneSink, id: &str, code: &str, destination: &str, service: &str, stops: &[StopLabel], run: &RunLabels) -> Self {
        let spec = train_spec(code, destination, stops, run);
        let canvases = distant_canvases(code, &spec, destination, service, stops, run);
        let mut train = make_train(kit, id, code, spec, &canvases, true);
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
        Self { train, cars, turns }
    }
    fn update(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink, shown: &Shown, elapsed: f64) {
        for i in 0..self.cars.len() {
            let pose = shown.cars.iter().find(|p| p.car == i);
            let car = &mut self.cars[i];
            if car.visible != pose.is_some() {
                car.visible = pose.is_some();
                self.train.set_car_visible(sink, i, car.visible);
            }
            if let Some(CarPose { position, rotation, .. }) = pose {
                car.anchor = matrix(*position, *rotation);
                car.body = *Matrix4::new().multiply_matrices(car.anchor, self.turns[i]);
                self.train.place(sink, i, car.anchor);
            }
        }
        if !shown.cars.is_empty() {
            let m = &shown.motion;
            self.train.update(kit, sink, m.speed, 0., m.left, m.right, elapsed);
        }
    }
}

struct Guest {
    id: ModelId,
    kind: IntercityKind,
    cars: Vec<Coach>,
}
struct Shell {
    turn: Matrix4,
    bounds: Option<Bounds>,
}
pub struct OtherTrains {
    pub traffic: Traffic,
    intercity: Option<IntercityTraffic>,
    other: Consist,
    passing: Option<Consist>,
    guests: HashMap<TrainId, Guest>,
    /// The bodies of one kind of intercity train, worked out once.
    shells: HashMap<IntercityKind, Vec<Shell>>,
}
impl OtherTrains {
    pub fn new(c: &Arc<Course>, kit: &Surfaces, sink: &mut dyn SceneSink, start: f64) -> Self {
        let calls: Arc<[_]> = c.stations.iter().rev().map(|s| s.stop.clone()).collect();
        let destination = calls.last().unwrap().name.clone();
        let run = RunLabels { calls: Some(calls), type_: Some("일반".into()), low_detail: true, ..RunLabels::default() };
        Self {
            traffic: Traffic::new(c, start),
            intercity: IntercityTraffic::new(c),
            other: Consist::new(kit, sink, "other", &c.line.code, &destination, "34", &c.line.stops, &run),
            passing: None,
            guests: HashMap::new(),
            shells: HashMap::new(),
        }
    }
    pub fn update(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink, sim: &DriveState) {
        let (c, elapsed) = (sim.course, sim.elapsed);
        self.traffic.update(c, sim.position, elapsed);
        self.other.update(kit, sink, &self.traffic.other, elapsed);
        if self.passing.is_none() && !self.traffic.passing.cars.is_empty() {
            let calls: Arc<[_]> = c.stations.iter().map(|s| s.stop.clone()).collect();
            let destination = calls.last().unwrap().name.clone();
            let number = c.track.service.as_ref().and_then(|s| s.times.get(&c.nearest(sim.position).i)).and_then(|t| t.other.clone());
            let run = RunLabels { calls: Some(calls), type_: Some("급행".into()), low_detail: true, ..RunLabels::default() };
                let number = number.unwrap_or_default();
            self.passing = Some(Consist::new(kit, sink, "passing", &c.line.code, &destination, &number, &c.line.stops, &run));
        }
        if let Some(passing) = &mut self.passing {
            passing.update(kit, sink, &self.traffic.passing, elapsed);
        }
        let Some(intercity) = &mut self.intercity else { return };
        let opposing: Vec<[f64; 2]> = self.traffic.other.cars.iter().map(|p| [p.position[0], p.position[2]]).collect();
        intercity.update(sim, &opposing);
        let trains = intercity.trains();
        self.guests.retain(|id, guest| {
            let stays = trains.iter().any(|t| t.id == *id);
            if !stays {
                sink.remove(guest.id);
            }
            stays
        });
        for t in trains {
            let shells = &mut self.shells;
            let guest = self.guests.entry(t.id).or_insert_with(|| {
                let (model, lengths) = make_intercity(kit, stock(t.kind));
                let shells = shells.entry(t.kind).or_insert_with(|| {
                    let car = |(i, length): (usize, &f64)| {
                        let draw = &model.draws[i];
                        let size = draw.shape.bounding_box();
                        let turn = if draw.node == i + 1 { Matrix4::new() } else { model.nodes[draw.node].local };
                        Shell { turn, bounds: Some(Bounds { min: size.min, max: size.max }).filter(|b| b.is_shell(*length)) }
                    };
                    lengths.iter().enumerate().map(car).collect()
                });
                let hidden = |s: &Shell| Coach { visible: false, anchor: Matrix4::new(), body: s.turn, shell: s.bounds };
                let cars: Vec<Coach> = shells.iter().map(hidden).collect();
                let id = sink.insert(model);
                (0..cars.len()).for_each(|i| sink.set_node_visible(id, i + 1, false));
                Guest { id, kind: t.kind, cars }
            });
            let shells = &self.shells[&guest.kind];
            for (i, car) in guest.cars.iter_mut().enumerate() {
                let pose = t.cars.iter().find(|p| p.car == i);
                if car.visible != pose.is_some() {
                    car.visible = pose.is_some();
                    sink.set_node_visible(guest.id, i + 1, car.visible);
                }
                if let Some(p) = pose {
                    car.anchor = matrix(p.position, p.rotation);
                    car.body = *Matrix4::new().multiply_matrices(car.anchor, shells[i].turn);
                    sink.set_transform(guest.id, i + 1, &car.anchor);
                }
            }
        }
    }
    /// The models of the train from the other direction.
    pub fn opposing(&self) -> impl Iterator<Item = ModelId> {
        self.other.train.models()
    }
    /// `checkContact` for a train that is being driven.
    pub fn contact(&self, player: &Player) -> Option<Contact> {
        let mut cars = vec![&self.other.cars[..]];
        cars.extend(self.passing.as_ref().map(|p| &p.cars[..]));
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
        self.other.train.dispose(kit, sink);
        if let Some(mut passing) = self.passing.take() {
            passing.train.dispose(kit, sink);
        }
        self.guests.drain().for_each(|(_, g)| sink.remove(g.id));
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
    }
}
