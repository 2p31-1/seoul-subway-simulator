//! The player's train: the cars, what is printed in them, the riders, the
//! soft shadows beneath it and the saloon monitor in the cab.
use super::build::Builder;
use super::state;
use super::view::{Body, View};
use crate::canvas::canvas_map;
use crate::course::Course;
use crate::geom::{Matrix4, Order, PlaneGeometry, Vector3, v3, Euler};
use crate::lines::{Line, Network, clamp};
use crate::material::{Mat, Material, Surfaces, mat};
use crate::model::{Draw, Model, ModelId, SceneSink};
use crate::scene::derailment::Pose;
use crate::scene::passengers::{Carriage, Coaches, Passengers};
use crate::scene::train_contact::{Bounds, Coach, Player as Moving};
use crate::seoul::dispatch::{CabDisplay, Dispatch};
use crate::simulation::Simulation;
use crate::texture::Texture;
use crate::train::automated::open_end;
use crate::train::cctv::{SaloonMonitor, Shot};
use crate::train::coatings::{Canvases, Coatings, has_route_monitor};
use crate::train::crew_window::crew_limits;
use crate::train::fleet::TrainSpec;
use crate::train::index::{Role, Train, make_train, saloon, shade, train_spec};
use crate::train::metro_desk::{RouteMonitor, route_canvas};
use crate::train::printing::{PrintState, Prints, RunLabels, StopLabel, printing};
use std::sync::Arc;

#[derive(Clone, Copy)]
pub(super) struct Labels<'a> {
    pub stops: &'a [StopLabel],
}
/// The prints of a set and the textures its coatings are made from.
pub(super) fn run_canvases(
    code: &str, spec: &TrainSpec, destination: &str, service: &str, stops: &[StopLabel], run: &RunLabels,
) -> (Prints, Canvases) {
    let prints = printing(spec, destination, service, stops, run, code);
    let route = (has_route_monitor(&spec.code) && !run.low_detail).then(|| Arc::new(route_map(|_, _, _| {})));
    let canvases = Canvases { atlas: prints.atlas.clone(), display: prints.display.clone(), route };
    (prints, canvases)
}
fn route_map(draw: impl FnOnce(&crate::canvas::Pen, f64, f64)) -> Texture {
    let mut map = canvas_map(1200., 594., draw);
    (map.srgb, map.anisotropy) = (true, 4.);
    map
}

/// The picture of the saloon cameras. The renderer draws every `Shot` of a
/// frame into `TARGET`, which the display shows.
pub struct Monitor {
    pub feed: SaloonMonitor,
    pub model: ModelId,
}
/// Material of the display. Its map is a render target of `feed.size`.
pub const CCTV: Mat = mat("saloon-cctv");

/// What is built on a worker thread when the viewer walks to another car.
struct Interior {
    spec: TrainSpec,
    coatings: Coatings,
}
pub struct Player {
    pub train: Train,
    pub body: Body,
    pub monitor: Option<Monitor>,
    pub display: Option<CabDisplay>,
    prints: Prints,
    route: RouteMonitor,
    dispatch: Option<Dispatch>,
    passengers: Option<Passengers>,
    cars: Vec<Coach>,
    turns: Vec<Matrix4>,
    carriages: Vec<Carriage>,
    contacts: ModelId,
    saloons: Builder<u8, Interior, Model>,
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
        last_door: *spec.doors.last().unwrap(),
        reach: back,
    }
}
/// The code a set is ordered by, and the number of its service.
fn service(line: &Line, sim: &Simulation) -> (String, String) {
    let code = if line.train.code == "KeX" { "KeX".into() } else { line.code.clone() };
    let number = match &sim.plan.train {
        Some(train) => train.number.clone(),
        None if line.code.starts_with("K1") => "0107".into(),
        None if line.code.starts_with('K') => line.train.number.clone(),
        None => "21S".into(),
    };
    (code, number)
}

impl Player {
    pub fn new(c: &Arc<Course>, kit: &Arc<Surfaces>, sink: &mut dyn SceneSink, sim: &Simulation, net: &Arc<Network>, dispatch: Option<Dispatch>) -> Self {
        let line = &c.line;
        let (code, number) = service(line, sim);
        let calls: Arc<[StopLabel]> = sim.calls.iter().map(|i| c.stations[*i].stop.clone()).collect();
        let run = RunLabels {
            network: Some(net.clone()),
            vehicle: Some(line.train.number.clone()),
            calls: Some(calls),
            type_: sim.plan.train.as_ref().map(|t| t.type_.clone()),
            low_detail: false,
            clock: Some(state::clock(sim)),
        };
        let spec = train_spec(&code, sim.destination(), &line.stops, &run);
        let (prints, canvases) = run_canvases(&code, &spec, sim.destination(), &number, &line.stops, &run);
        let mut train = make_train(kit, "player", &code, spec, &canvases, false);
        train.shade(kit);
        let spec = train.spec.clone();
        let (mut cars, mut turns) = (vec![], vec![]);
        for (turn, size) in train.bodies() {
            let shell = Some(Bounds { min: size.min, max: size.max }).filter(|b| b.is_shell(spec.length));
            cars.push(Coach { visible: true, anchor: Matrix4::new(), body: turn, shell });
            turns.push(turn);
        }
        train.show(sink);
        let body = body(&spec, train.cab, train.passenger);
        // The consist of line 1 has a monitor on the 312 series only.
        let own = &line.train;
        let watched = own.code == "K1" && own.number.starts_with("312") || matches!(code.as_bytes(), [b'K', b'2'..=b'8', ..]);
        let monitor = watched.then(|| {
            let feed = SaloonMonitor::new(train.cab, train.spec.floor, train.spec.length, own.code != "K1");
            kit.set("saloon-cctv", Material { tone_mapped: false, ..Material::basic() });
            let mut model = Model::default();
            let car = model.node(0, Matrix4::new());
            let node = model.node(car, feed.place);
            // `traverse` in buildTrain reaches the display as well.
            model.push(Draw { node, cast_shadow: true, receive_shadow: true, ..Draw::new(feed.display.clone(), CCTV) });
            Monitor { model: sink.insert(model), feed }
        });
        let mut ground = Model::default();
        let plane = Arc::new(PlaneGeometry(&[]).bound());
        for _ in 0..body.cars {
            let node = ground.node(0, Matrix4::new());
            ground.push(Draw { node, order: 1., ..Draw::new(plane.clone(), Mat::SHADOW) });
        }
        let passengers = code.starts_with('K').then(|| {
            Passengers::set_material(kit);
            Passengers::default()
        });
        let surfaces = kit.clone();
        Self {
            body,
            monitor,
            display: None,
            prints,
            route: RouteMonitor::default(),
            dispatch,
            passengers,
            cars,
            turns,
            carriages: vec![],
            contacts: sink.insert(ground),
            saloons: Builder::new(1, move |role, Interior { spec, coatings }| {
                let role = [Role::Lead, Role::Coach, Role::Rear][role as usize];
                let mut model = saloon(&spec, role, &coatings);
                shade(&surfaces, &mut model);
                model
            }),
            train,
        }
    }
    /// Build the interiors ahead of the viewer, so that walking on never waits.
    pub fn prepare(&mut self) {
        for car in [1, self.body.cars - 1] {
            if let Some(role) = self.train.needs_saloon(car) {
                let job = Interior { spec: self.train.spec.clone(), coatings: self.train.coatings.clone() };
                self.saloons.request(role as u8, 0, job);
            }
        }
    }
    /// `setInteriorCar`
    pub fn set_car(&mut self, sink: &mut dyn SceneSink, car: usize) {
        if self.train.selected == Some(car) {
            return;
        }
        while let Some(role) = self.train.needs_saloon(car) {
            if !self.saloons.waits_for(role as u8) {
                let job = Interior { spec: self.train.spec.clone(), coatings: self.train.coatings.clone() };
                self.saloons.request(role as u8, 0, job);
            }
            let Some((built, model)) = self.saloons.wait() else { break };
            self.train.set_saloon([Role::Lead, Role::Coach, Role::Rear][built as usize], model);
        }
        self.train.set_interior_car(sink, car as f64);
        for r in self.prints.set_car(car as f64) {
            sink.write_texture(r.texture.id, [r.x, r.y, r.bitmap.width as u32, r.bitmap.height as u32], &r.bitmap.pixels);
        }
    }
    /// Take over the poses `View::locate` has worked out, and run the doors,
    /// the controller and the displays.
    pub fn place(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink, sim: &Simulation, view: &View) {
        let one = v3(1., 1., 1.);
        self.carriages.clear();
        for (i, (Pose { position, rotation }, shadow)) in view.coaches.iter().zip(&view.contacts).enumerate() {
            let world = *Matrix4::new().compose(*position, *rotation, one);
            self.train.place(sink, i, world);
            let car = &mut self.cars[i];
            car.anchor = world;
            car.body = *Matrix4::new().multiply_matrices(world, self.turns[i]);
            let yaw = Euler::default().set_from_quaternion(*rotation, Order::YXZ).y;
            self.carriages.push(Carriage { world, yaw });
            let size = v3(self.body.width * 1.83, self.body.length * 1.57, 1.);
            sink.set_transform(self.contacts, i + 1, &Matrix4::new().compose(shadow.position, shadow.rotation, size));
        }
        if let Some(m) = &self.monitor {
            sink.set_transform(m.model, 1, &self.carriages[0].world);
        }
        let c = &sim.course;
        let at = if sim.stopped() { sim.current_platform() } else { sim.target_platform() };
        let state = sim.state();
        let display = self.dispatch.as_mut().map(|d| d.update(&state));
        self.train.set_lamps(sim.headlight, sim.foglight);
        self.train.update(kit, sink, sim.velocity(), sim.notch as f64, sim.left(), sim.right(), sim.elapsed);
        self.prints.set_clock(state::clock(sim));
        let repaints = self.prints.update(&PrintState {
            speed: sim.velocity(),
            notch: sim.notch as f64,
            left: clamp(sim.left(), 0., 1.),
            right: clamp(sim.right(), 0., 1.),
            next: &at.stop.name,
            at_station: sim.stopped(),
            line_speed: crate::js::round(sim.line_speed()),
            time: sim.elapsed,
            clock: Some(state::clock(sim)),
            door_side: c.door_side(at),
            remaining: if sim.stopped() { 0. } else { at.d - sim.position },
            display,
            changeover: sim.changeover.as_ref(),
            brakes: sim.brakes.as_ref(),
        });
        for r in repaints {
            sink.write_texture(r.texture.id, [r.x, r.y, r.bitmap.width as u32, r.bitmap.height as u32], &r.bitmap.pixels);
        }
        if let (Some(0), Some(display), Some([screen, _])) = (self.train.selected, display, self.train.coatings.route)
            && self.route.due(display, &at.stop.name)
            && let Some(map) = kit.material(screen).map.clone()
        {
            let code = &self.train.spec.code;
            let pixels = route_map(|p, _, _| route_canvas(p, code, display, &at.stop.name));
            if let crate::texture::Image::Canvas(b) = &pixels.image {
                sink.write_texture(map.id, [0, 0, b.width as u32, b.height as u32], &b.pixels);
            }
        }
    }
    /// The riders, once the eye is known.
    pub fn board(&mut self, sink: &mut dyn SceneSink, sim: &Simulation, view: &View, enabled: bool, unloading: f64) {
        let Some(people) = &mut self.passengers else { return };
        let spec = &self.train.spec;
        let coaches =
            Coaches { cars: &self.carriages, doors: &spec.doors, width: spec.width, floor: spec.floor, length: spec.length };
        let car = view.listener_car();
        people.update(&coaches, &state::boarding(sim), car, view.eye.position, enabled, unloading);
        people.sync(&coaches, car, sink);
    }
    /// The pictures of the saloon cameras due now.
    pub fn watch(&mut self, now: f64, low: bool) -> Vec<Shot> {
        self.monitor.as_mut().map_or(vec![], |m| m.feed.update(now, low))
    }
    pub fn moving(&self) -> Moving<'_> {
        Moving { cars: &self.cars, length: self.body.length, width: self.body.width, height: self.body.height }
    }
    pub fn coach(&self, car: usize) -> Matrix4 {
        self.carriages[car].world
    }
    pub fn dispose(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink) {
        self.train.dispose(kit, sink);
        if let Some(people) = &mut self.passengers {
            people.dispose(sink);
        }
        if let Some(m) = self.monitor.take() {
            sink.remove(m.model);
            kit.remove(&[CCTV]);
        }
        sink.remove(self.contacts);
    }
}
