//! What belongs to the player's train: the cars and their displays, the
//! riders, and the soft shadows beneath it.
use super::build::Builder;
use super::state;
use super::stroll::Plan;
use super::view::{Body, View};
use crate::course::Course;
use crate::geom::{Euler, Matrix4, Order, PlaneGeometry, Vector3, v3};
use crate::js;
use crate::lines::{Network, clamp};
use crate::material::{Mat, Surfaces};
use crate::model::{Draw, Model, ModelId, SceneSink};
use crate::scene::derailment::Pose;
use crate::scene::passengers::{Carriage, Coaches, Passengers, glow::Fittings};
use crate::scene::wayside_plan::signal_name;
use crate::scene::windscreen::Windscreen;
use crate::scene::train_contact::{Bounds, Coach, Player as Moving};
use crate::scene::world::view::Mode;
use crate::seoul::dispatch::Dispatch;
use crate::simulation::Simulation;
use crate::train::automated::open_end;
use crate::train::coatings::{Canvases, Coatings};
use crate::train::crew_window::crew_limits;
use crate::train::fleet::TrainSpec;
use crate::train::index::{Role, saloon};
use crate::train::player::{FeedShots, PlayerTrain, Run};
use crate::train::printing::{PrintState, RunLabels, StopLabel, printing};
use std::sync::Arc;

/// The canvases of a train in the background.
pub(super) fn distant_canvases(code: &str, spec: &TrainSpec, destination: &str, service: &str, stops: &[StopLabel], run: &RunLabels) -> Canvases {
    let prints = printing(spec, destination, service, stops, run, code);
    Canvases { atlas: prints.atlas.clone(), display: prints.display.clone(), route: None }
}

/// The measurements of a set that `View` needs.
pub fn body(spec: &TrainSpec, cab: Vector3, passenger: Vector3) -> Body {
    let back = if open_end(&spec.code) {
        [-0.25, 0.28]
    } else {
        let rear = crew_limits(spec).cab_back;
        [if spec.code == "Ke" { -0.35 } else { -0.42 }, clamp(rear - cab.z - 0.07, 0., 0.3)]
    };
    Body {
        cars: spec.count as usize,
        length: spec.length,
        width: spec.width,
        height: spec.height,
        floor: spec.floor,
        cab,
        passenger,
        last_doors: [0, spec.count as usize - 1].map(|car| spec.ways_in(car).pop().unwrap_or(0.)),
        reach: back,
    }
}
/// What an interior is built from on a worker thread.
struct Interior {
    spec: TrainSpec,
    coatings: Coatings,
}
/// Whether somebody can walk to the car in front and to the one behind.
pub fn passages(spec: &TrainSpec, role: Role) -> [bool; 2] {
    // The doors between the two cars of the Uijeongbu line are locked.
    // https://2427junction.com/61a-8u108.jpg
    let joined = spec.count > 1. && spec.code != "Kj";
    [joined && role != Role::Lead, joined && role != Role::Rear]
}
/// The floor of a car, as far as people get on it.
pub fn plan(model: &Model, spec: &TrainSpec, role: Role, body: &Body) -> Plan {
    let standing = body.standing(if role == Role::Rear { body.cars - 1 } else { 0 });
    Plan::new(model, [spec.width, spec.length], spec.floor, passages(spec, role), [standing.x, standing.z])
}
/// The floor of the cab in the leading car.
pub fn cab_plan(model: &Model, spec: &TrainSpec, body: &Body) -> Option<Plan> {
    // Without a wall behind the desk the cab is the front of the saloon.
    let back = if open_end(&spec.code) { 3.2 - spec.length / 2. } else { crew_limits(spec).cab_back };
    Plan::cab(model, [spec.width, spec.length], spec.floor, back, [body.cab.x, body.cab.z])
}
const ROLES: [Role; 3] = [Role::Lead, Role::Coach, Role::Rear];
pub struct Player {
    pub body: Body,
    own: PlayerTrain,
    dispatch: Option<Dispatch>,
    passengers: Passengers,
    cars: Vec<Coach>,
    turns: Vec<Matrix4>,
    carriages: Vec<Carriage>,
    contacts: ModelId,
    saloons: Builder<u8, Interior, (Model, Plan)>,
    /// The floors of the interiors made so far.
    plans: [Option<Arc<Plan>>; 3],
    cab: Option<Arc<Plan>>,
}
impl Player {
    /// The train itself. Takes the longest, and may run on any thread.
    pub fn assemble(c: &Course, kit: &Surfaces, sim: &Simulation, net: &Arc<Network>) -> PlayerTrain {
        let booked = sim.plan.train.as_ref();
        let run = Run {
            destination: if sim.goes_round() { sim.plan.bound() } else { sim.destination() }.into(),
            number: booked.map(|t| t.number.clone()),
            type_: booked.map(|t| t.type_.clone()),
            calls: sim.calls.iter().map(|i| c.stations[*i].stop.clone()).collect(),
            network: Some(net.clone()),
            clock: Some(state::clock(sim) - sim.elapsed),
        };
        PlayerTrain::new(kit, "player", &c.line, &run)
    }
    pub fn new(mut own: PlayerTrain, kit: &Surfaces, sink: &mut dyn SceneSink, dispatch: Option<Dispatch>) -> Self {
        let spec = &own.train.spec;
        let (mut cars, mut turns) = (vec![], vec![]);
        for (turn, size) in own.train.bodies() {
            let shell = Some(Bounds { min: size.min, max: size.max }).filter(|b| b.is_shell(spec.length));
            cars.push(Coach { visible: true, anchor: Matrix4::new(), body: turn, shell });
            turns.push(turn);
        }
        let body = body(spec, own.train.cab, own.train.passenger);
        let lead = own.train.interior(Role::Lead).map(|model| Arc::new(plan(model, spec, Role::Lead, &body)));
        let cab = own.train.interior(Role::Lead).and_then(|model| cab_plan(model, spec, &body)).map(Arc::new);
        own.show(kit, sink);
        let measures = body.clone();
        let mut ground = Model::default();
        let plane = Arc::new(PlaneGeometry(&[]).bound());
        for _ in 0..body.cars {
            let node = ground.node(0, Matrix4::new());
            ground.push(Draw { node, order: 1., ..Draw::new(plane.clone(), Mat::SHADOW) });
        }
        Passengers::set_material(kit);
        Self {
            body,
            own,
            dispatch,
            passengers: Passengers::default(),
            cars,
            turns,
            carriages: vec![],
            contacts: sink.insert(ground),
            saloons: Builder::new(1, move |role, Interior { spec, coatings }| {
                // The first riders turn up soon as well.
                Passengers::prepare();
                let role = ROLES[role as usize];
                let model = saloon(&spec, role, &coatings);
                let plan = plan(&model, &spec, role, &measures);
                (model, plan)
            }),
            plans: [lead, None, None],
            cab,
        }
    }
    fn ask(&mut self, car: usize) -> bool {
        let Some(role) = self.own.needs_saloon(car) else { return false };
        let job = Interior { spec: self.own.train.spec.clone(), coatings: self.own.train.coatings.clone() };
        self.saloons.request(role as u8, 0, job);
        true
    }
    /// Build the interiors ahead of the viewer, so that walking on never waits.
    pub fn prepare(&mut self) {
        for car in [1, self.body.cars - 1] {
            self.ask(car);
        }
        // The figures are kept for good, so a second trip finds them made.
        std::thread::spawn(Passengers::prepare);
    }
    /// `setInteriorCar`
    pub fn set_car(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink, car: usize) {
        while self.ask(car) {
            let Some((role, (model, plan))) = self.saloons.wait() else { break };
            self.plans[role as usize] = Some(Arc::new(plan));
            self.own.train.set_saloon(ROLES[role as usize], model);
        }
        self.own.open_car(kit, sink, car as f64);
    }
    /// Furnish the car seen through an end of the one of the passenger, as soon
    /// as its interior is made. `whole` waits for that.
    pub fn set_beside(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink, car: Option<usize>, whole: bool) {
        while let Some(car) = car
            && self.ask(car)
        {
            let made = if whole { self.saloons.wait() } else { self.saloons.poll() };
            let Some((role, (model, plan))) = made else { break };
            self.plans[role as usize] = Some(Arc::new(plan));
            self.own.train.set_saloon(ROLES[role as usize], model);
        }
        self.own.train.choose_beside(kit, sink, car);
    }
    /// Whether one can walk from a car to the one in front and the one behind,
    /// and whether doors are in the way. The car is the open one.
    pub fn ends(&self, car: usize) -> [(bool, bool); 2] {
        let ways = passages(self.spec(), self.role(car));
        let doors = self.own.train.has_ends();
        [0, 1].map(|end| (ways[end], doors[end]))
    }
    /// Take over the poses `View::locate` has worked out, and run the doors,
    /// the controller and the displays. `finish` hands over the displays.
    pub fn place(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink, sim: &Simulation, view: &View, power: [f64; 2]) {
        self.own.set_power(kit, power);
        let lit = power[0] > 0.5;
        self.carriages.clear();
        let size = v3(self.body.width * 1.83, self.body.length * 1.57, 1.);
        for (i, (Pose { position, rotation }, shadow)) in view.coaches.iter().zip(&view.contacts).enumerate() {
            let world = *Matrix4::new().compose(*position, *rotation, v3(1., 1., 1.));
            self.own.place(sink, i, world);
            if crate::train::collector::variable(&sim.course.line.code) {
                let center = sim.course.car(sim.position, i as f64);
                self.own.train.touch(sink, i, crate::scene::wire_height::at_shoe(&sim.course, center, true));
            }
            let car = &mut self.cars[i];
            car.anchor = world;
            car.body = *Matrix4::new().multiply_matrices(world, self.turns[i]);
            let yaw = Euler::default().set_from_quaternion(*rotation, Order::YXZ).y;
            self.carriages.push(Carriage { world, yaw });
            sink.set_transform(self.contacts, i + 1, &Matrix4::new().compose(shadow.position, shadow.rotation, size));
        }
        let at = if sim.stopped() { sim.current_platform() } else { sim.target_platform() };
        let state = sim.state();
        let display = self.dispatch.as_mut().map(|d| d.update(&state));
        self.own.train.open_desk(sink, view.mode == Mode::Cab);
        self.own.train.set_lamps(sim.headlight && lit, sim.foglight && lit);
        let print = PrintState {
            speed: sim.rim_speed() * 3.6,
            notch: sim.notch as f64,
            drawing: sim.powering() > 0.02,
            left: sim.left(),
            right: sim.right(),
            next: &at.stop.name,
            at_station: sim.stopped(),
            line_speed: sim.signals.as_ref().map_or(sim.line_speed(), |s| js::min(sim.line_speed(), s.cab.limit)),
            time: sim.elapsed,
            door_side: sim.course.door_side(at),
            remaining: if sim.stopped() { 0. } else { at.berth - sim.position },
            display: display.map(|d| &*d),
            changeover: sim.changeover.as_ref(),
            signal: signal_name(&sim.course, sim.position),
            brakes: sim.brakes.as_ref(),
            clock: Some(state::clock(sim)),
        };
        self.own.update(kit, sink, &print);
    }
    pub fn shade(&self, sink: &mut dyn SceneSink, car: usize, share: f64) {
        self.own.train.light_outside(sink, car, share);
    }
    /// `Motion::cab` of the coatings.
    pub fn light_cab(&mut self, kit: &Surfaces, level: [f64; 2]) {
        self.own.light_cab(kit, level);
    }
    /// The floor of a car whose interior has been shown.
    pub fn plan(&self, car: usize) -> Option<Arc<Plan>> {
        self.plans[self.role(car) as usize].clone()
    }
    /// The floor of the cab, if there is one to walk on.
    pub fn cab(&self) -> Option<Arc<Plan>> {
        self.cab.clone()
    }
    fn role(&self, car: usize) -> Role {
        match car {
            0 => Role::Lead,
            _ if car + 1 == self.body.cars => Role::Rear,
            _ => Role::Coach,
        }
    }
    /// Where the others are in the car of the viewer, sitting or standing.
    pub fn company(&self) -> Vec<[f64; 2]> {
        self.passengers.places()
    }
    /// Dry glass and parked wipers, if the train has any glass in front.
    pub fn windscreen(&self) -> Option<Windscreen> {
        self.own.train.windscreen().map(|(pane, arms)| Windscreen::new(pane, arms))
    }
    pub fn wipe(&mut self, sink: &mut dyn SceneSink, at: f64) {
        self.own.train.wipe(sink, at);
    }
    /// The doors to the cars in front and behind the viewer.
    pub fn slide_ends(&mut self, sink: &mut dyn SceneSink, open: [f64; 2]) {
        self.own.train.slide_ends(sink, open);
    }
    /// Where the lead car stands.
    pub fn lead(&self) -> Option<&Matrix4> {
        self.cars.first().map(|c| &c.anchor)
    }
    /// A damaged car takes the place of the whole one.
    pub fn show_car(&self, sink: &mut dyn SceneSink, car: usize, visible: bool) {
        self.own.show_car(sink, car, visible);
    }
    pub fn spec(&self) -> &TrainSpec {
        &self.own.train.spec
    }
    pub fn coatings(&self) -> &Coatings {
        &self.own.train.coatings
    }
    /// The displays of this frame, drawn while the rest was worked out.
    /// `whole` waits for them however long they take.
    pub fn finish(&mut self, sink: &mut dyn SceneSink, whole: bool) {
        if whole { self.own.settle(sink) } else { self.own.finish(sink) }
    }
    /// The riders, once the eye is known.
    pub fn board(&mut self, sink: &mut dyn SceneSink, sim: &Simulation, view: &View, enabled: bool, unloading: f64, fittings: Option<(&Fittings, f64)>) {
        let spec = &self.own.train.spec;
        let coaches =
            Coaches { cars: &self.carriages, doors: &spec.doors, width: spec.width, floor: spec.floor, length: spec.length, power: self.own.train.coatings.state.power[0], fittings };
        let car = view.listener_car();
        self.passengers.look_through(view.eye.fov);
        self.passengers.keep_to(sim.plan.service.as_ref().map(|s| s.day));
        self.passengers.update(&coaches, &state::boarding(sim), car, view.eye.position, enabled, unloading);
        self.passengers.sync(&coaches, sink);
    }
    /// The pictures of the saloon cameras due now.
    pub fn feed(&mut self, now: f64, low: bool) -> Option<FeedShots> {
        self.own.feed(now, low)
    }
    pub fn moving(&self) -> Moving<'_> {
        Moving { cars: &self.cars, length: self.body.length, width: self.body.width, height: self.body.height }
    }
    pub fn has_dispatch(&self) -> bool {
        self.dispatch.is_some()
    }
    /// Everything that moves with the train.
    pub fn models(&self) -> Vec<ModelId> {
        self.own.models().chain(self.passengers.aboard()).chain([self.contacts]).collect()
    }
    pub fn dispose(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink) {
        self.own.dispose(kit, sink);
        self.passengers.dispose(sink);
        sink.remove(self.contacts);
    }
}
