//! src/train/index.ts: an articulated set with one detailed interior, shared
//! intermediate geometry and a correctly reversed trailing cab.
use super::automated::{automated_end, open_end};
use super::cab::{cab_position, driver_cab, master_handle, master_position, rotary_handle, rotary_position};
use super::coatings::{Canvases, Coatings, make_coatings};
use super::equipment::{equipment, pantograph};
use super::fleet::{TrainSpec, get_train_spec};
use super::geometry::{CoachBuffers, CoachMesh, clamp};
use super::handle_layout::{HandleLayout, handle_angle, handle_layout};
use super::interior::passenger_space;
use super::levitation::levitation;
use super::line5::{line_five_collector, line_five_lead};
use super::metro_desk::route_planes;
use super::nose::nose;
use super::partition::driverless;
use super::printing::{RunLabels, StopLabel};
use super::rooftop::rooftop;
use super::saloon_profile::light_rail_profile;
use super::seoul_saloon::individual_end_bay;
use super::shell::{car_space, roof, sides_and_doors};
use super::util::rgb;
use super::woojin::woojin_numbers;
use crate::geom::{Box3, Euler, Matrix4, Quaternion, Vector3, v3};
use crate::js;
use crate::material::{Mat, Surfaces};
use crate::model::{CoachGeometry, CoachVertex, Draw, Leaf, Model, ModelId, SceneSink, Shape};
use crate::scene::windscreen::{Arms, Pane};
use std::ops::Range;
use std::sync::{Arc, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Lead,
    Coach,
    Rear,
}
fn role(f: &TrainSpec, car: usize) -> Role {
    if car == 0 {
        Role::Lead
    } else if car == f.count as usize - 1 {
        Role::Rear
    } else {
        Role::Coach
    }
}
/// The interiors kept: one for each kind of car, and a second coach, so that
/// two coaches side by side can show theirs at once.
const INTERIORS: usize = 4;
const SECOND: usize = 3;
/// Which of them a car shows. It is never that of the next car.
fn slot(f: &TrainSpec, car: usize) -> usize {
    match role(f, car) {
        Role::Coach if car % 2 == 0 => SECOND,
        role => role as usize,
    }
}
/// The same interior once more, with doors of its own to slide.
fn twin(model: &Model) -> Model {
    let mut twin = model.clone();
    for draw in &mut twin.draws {
        if let Shape::Coach(g) = &mut draw.shape
            && !g.leaves.is_empty()
        {
            *g = Arc::new(CoachGeometry::clone(g));
        }
    }
    twin
}
/// One body with its furniture. `detailed` is the car the player is in.
pub fn build_coach(f: &TrainSpec, role: Role, detailed: bool, distant: bool) -> CoachBuffers {
    body_of(f, role, detailed, distant, true)
}
fn body_of(f: &TrainSpec, role: Role, detailed: bool, distant: bool, desk: bool) -> CoachBuffers {
    let rear = role == Role::Rear;
    let m = &CoachMesh::new(detailed, distant, rear);
    let cab = role != Role::Coach;
    let g = &car_space(f, cab);
    sides_and_doors(m, f, g, cab, rear);
    roof(m, f, g);
    passenger_space(m, f, g, cab);
    if f.code == "Kp" {
        levitation(m, f, g, cab)
    } else {
        equipment(m, f, g, cab)
    }
    rooftop(m, f, g);
    if cab {
        let from = m.mark();
        let draw = || if open_end(&f.code) { automated_end(m, f, g, rear, false) } else { nose(m, f, g, rear) };
        if role == Role::Lead && f.code.starts_with('K') { m.front_lamps(draw) } else { draw() }
        if f.code == "Kk" {
            automated_end(m, f, g, true, true)
        }
        if detailed && f.code.starts_with('K') {
            // The covers of the corner posts lie 28 mm behind the shell, and on steep
            // corners a lining further in would come through them. Cars without a
            // cab have none, but flat backs of lamps on a curved front.
            let gap = if open_end(&f.code) { 0.014 } else { 0.008 };
            let lining = rgb(if driverless(&f.code) { 0xe4e4df } else { 0xc9c8bf });
            let deck = light_rail_profile(&f.code).map_or(f.deck, |v| v.deck);
            m.line_inside(from, f.floor + 0.004, gap, g.half, lining, [-g.front - 0.03, deck]);
        }
        if desk && !open_end(&f.code) {
            driver_cab(m, f, g, !(detailed && role == Role::Lead))
        }
    }
    m.take()
}
fn mesh(draw: impl FnOnce(&CoachMesh)) -> CoachBuffers {
    let m = CoachMesh::new(false, false, false);
    draw(&m);
    m.take()
}

/// The parts that have something to draw, with the number of their material.
type Parts = Vec<(usize, Arc<CoachGeometry>)>;
fn parts(buffers: CoachBuffers) -> Parts {
    let list = buffers.parts().into_iter().enumerate();
    list.filter(|(_, g)| !g.indices.is_empty()).map(|(kind, g)| (kind, Arc::new(g))).collect()
}
fn add(model: &mut Model, node: usize, coatings: &Coatings, parts: &Parts, distant: bool) -> Range<usize> {
    let from = model.draws.len();
    for (kind, g) in parts {
        let mut draw = Draw::new(Shape::Coach(g.clone()), coatings.keys[*kind]);
        draw.depth = Some(coatings.depth);
        draw.node = node;
        draw.cast_shadow = *kind == 0 && !distant;
        draw.receive_shadow = *kind == 0;
        model.push(draw);
    }
    from..model.draws.len()
}
fn share_shadows(kit: &Surfaces, draw: &mut Draw) {
    draw.cast_shadow = !kit.material(draw.material).transparent;
    draw.receive_shadow = true;
}
pub(super) fn posed(position: Vector3, turn: Euler) -> Matrix4 {
    let mut q = Quaternion::default();
    q.set_from_euler(turn);
    *Matrix4::new().compose(position, q, v3(1., 1., 1.))
}
/// The rear car faces the other way.
fn facing(model: &mut Model, car: usize, rear: bool) -> usize {
    if rear { model.node(car, about()) } else { car }
}

/// Something fixed to a car that is not its detailed interior.
#[derive(Clone)]
pub struct Fixture {
    pub shape: Arc<CoachGeometry>,
    /// Number of the material.
    pub kind: usize,
    /// Built facing the back of the car.
    pub turned: bool,
    /// Moves in the shadow pass too.
    pub depth: bool,
    /// The plain body of the lead car, which keeps its own shadows.
    pub own: bool,
}
/// The plain bodies of a set, made when one is asked for.
#[derive(Default)]
pub struct Wardrobe([OnceLock<Parts>; 3]);
impl Wardrobe {
    /// `Train.fixtures`: what a car carries, in the order of the web.
    pub fn fixtures(&self, f: &TrainSpec, car: usize) -> Vec<Fixture> {
        let kind = role(f, car);
        let rear = kind == Role::Rear;
        let body = self.0[kind as usize].get_or_init(|| parts(build_coach(f, kind, false, false)));
        let mut out = vec![];
        let mut hang = |parts: &Parts, turned: bool, depth: bool, own: bool| {
            out.extend(parts.iter().map(|(kind, shape)| Fixture { shape: shape.clone(), kind: *kind, turned, depth, own }));
        };
        hang(body, rear, true, kind == Role::Lead);
        extras(f, car, |parts, turned, collector| hang(&parts, turned, !collector, false));
        out
    }
}
/// End bays, number plates and current collectors: the parts, whether they
/// face back, and whether it is a collector.
fn extras(f: &TrainSpec, car: usize, mut hang: impl FnMut(Parts, bool, bool)) {
    let (role, cars) = (role(f, car), f.count as usize);
    if f.code == "Ko" || f.code == "K3" {
        let bay = CoachMesh::new(true, false, false);
        individual_end_bay(&bay, f, &car_space(f, role != Role::Coach), car as f64);
        hang(parts(bay.take()), role == Role::Rear, false);
    }
    if f.code == "K5" {
        hang(parts(mesh(|m| woojin_numbers(m, f, car as f64))), false, false);
    }
    let powered = if f.code == "K5" { line_five_collector(&f.number, car as f64) } else { car % 3 == 1 && car < cars - 1 };
    if f.wire != 0. && powered {
        hang(parts(mesh(|m| pantograph(m, f))), f.code == "K5" && f.number == "5001", true);
    }
}
/// The turn of what faces the back of a car.
pub fn about() -> Matrix4 {
    posed(v3(0., 0., 0.), Euler::new(0., js::PI, 0.))
}

/// A model on its way to the renderer.
enum Stage {
    Missing,
    Ready(Model),
    Shown(ModelId),
}
/// Node 1 of a saloon follows the car, these two turn with the controller.
const MASTER: usize = 2;
const BRAKE: usize = 3;
/// The open desk and its cover, on the trains that nobody drives.
const DESK: usize = 4;
const COVER: usize = 5;
fn has_cover(f: &TrainSpec) -> bool {
    driverless(&f.code) && !open_end(&f.code)
}

/// Each car is an independent local rail-level transform, ready to follow
/// the sampled track. Forward is -Z.
pub struct Train {
    pub spec: TrainSpec,
    pub coatings: Coatings,
    /// Lead-car eye positions, looking in the direction of travel.
    pub cab: Vector3,
    pub passenger: Vector3,
    /// The car with the detailed interior.
    pub selected: Option<usize>,
    /// One next to it that shows its interior as well.
    beside: Option<usize>,
    distant: bool,
    layout: HandleLayout,
    /// Whether the cover of the desk is up. None before the first frame.
    desk_open: Option<bool>,
    first_card: Option<f64>,
    /// Draws of the plain body of each car, hidden while its interior shows.
    bodies: Vec<Range<usize>>,
    places: Vec<Matrix4>,
    shells: Stage,
    saloons: [Stage; INTERIORS],
    /// Interiors that already take part in the shadows, and the material
    /// of each draw of those the renderer has.
    shared: [bool; INTERIORS],
    interiors: [Vec<Mat>; INTERIORS],
    last_time: Option<f64>,
    last_speed: f64,
    front: Option<Front>,
    /// The doors to the next cars of each interior shown, and how far those
    /// in front and at the back are open.
    leaves: [(Vec<Ajar>, [f64; 2]); INTERIORS],
    /// The same of the plain bodies. Cars of one kind share them, so the
    /// doors of all of them move.
    plain: [(Vec<Ajar>, [f64; 2]); 3],
}
/// Part of a door between two cars, closed.
struct Ajar {
    draw: usize,
    back: bool,
    slide: f64,
    first: usize,
    rest: Vec<CoachVertex>,
}
fn ajar(model: &Model, draws: Range<usize>, rear: bool) -> Vec<Ajar> {
    let shapes = model.draws.iter().enumerate().filter(|(i, _)| draws.contains(i)).filter_map(|(i, d)| match &d.shape {
        Shape::Coach(g) => Some((i, g)),
        _ => None,
    });
    // The rear car is a leading one turned round.
    let turned = if rear { -1. } else { 1. };
    let of = |(draw, g): (usize, &Arc<CoachGeometry>)| {
        let part = |l: &Leaf| {
            let range = l.vertices.clone();
            Ajar { draw, back: l.end * turned > 0., slide: l.slide, first: range.start, rest: g.vertices[range].to_vec() }
        };
        g.leaves.iter().map(part).collect::<Vec<_>>()
    };
    shapes.flat_map(of).collect()
}
/// The front window of the lead car with its wipers.
struct Front {
    pane: Arc<Pane>,
    /// The wipers of the plain body and of the one with the interior, and
    /// where they were last drawn.
    arms: [(Option<Arms>, f64); 2],
}
impl Front {
    /// The body comes first of what `add` makes, and then the glass.
    fn new(plain: &Model, saloon: Option<&Model>) -> Option<Self> {
        let shape = |model: &Model, draw: usize| match &model.draws.get(draw)?.shape {
            Shape::Coach(g) => Some(g.clone()),
            _ => None,
        };
        let pane = Pane::new(&*shape(saloon.unwrap_or(plain), 1)?)?;
        let arms = |model: Option<&Model>| {
            let arms = model.and_then(|m| shape(m, 0)).map(|g| Arms::new(&pane, &g));
            (arms.filter(|a| !a.is_empty()), 0.)
        };
        Some(Self { arms: [arms(Some(plain)), arms(saloon)], pane: Arc::new(pane) })
    }
}
/// The set that runs a service. `code` may name a branch, such as K2S.
pub fn train_spec(code: &str, destination: &str, stops: &[StopLabel], run: &RunLabels) -> TrainSpec {
    if code.starts_with("K5") {
        fn names(list: &[StopLabel]) -> Vec<&str> {
            list.iter().map(|s| &*s.name).collect()
        }
        let calls = run.calls.as_deref().map(names).unwrap_or_default();
        return get_train_spec(code, Some(line_five_lead(&names(stops), &calls, destination)));
    }
    get_train_spec(code, run.vehicle.as_deref())
}
/// `id` tells the trains of one scene apart. Safe to call on a worker thread.
pub fn make_train(
    kit: &Surfaces, id: &str, code: &str, spec: TrainSpec, canvases: &Canvases, distant: bool,
) -> Train {
    // Rotate complete print slots by line and coach. Keep the choice stable
    // across camera changes and the ordinary / photo identity switch.
    let first_card = match code {
        _ if code.starts_with('K') => None,
        "G" => Some(1.),
        "M" | "A" => Some(7.),
        "Mb" | "Y" => Some(4.),
        "H" | "N" => Some(2.),
        "T" | "F" => Some(6.),
        "C" | "S" => Some(3.),
        "Z" => Some(5.),
        "I" => Some(1.),
        _ => Some(0.),
    };
    let coatings = make_coatings(kit, id, &spec, canvases);
    let f = &spec;
    let cars = f.count as usize;
    let (model, bodies, saloon) = std::thread::scope(|s| {
        let body = |role| s.spawn(move || parts(build_coach(f, role, false, distant)));
        let [lead, coach, rear] = [Role::Lead, Role::Coach, Role::Rear].map(body);
        let saloon = (!distant).then(|| s.spawn(|| saloon(f, Role::Lead, &coatings)));
        let [lead, coach, rear] = [lead, coach, rear].map(|t| t.join().unwrap());
        let keys = &coatings;
        let collector = (f.wire != 0.).then(|| parts(mesh(|m| pantograph(m, f))));
        let mut model = Model::default();
        let mut bodies = vec![];
        for i in 0..cars {
            let node = model.node(0, Matrix4::new());
            debug_assert_eq!(node, i + 1);
        }
        for i in 0..cars {
            let (car, role) = (i + 1, role(f, i));
            let facing = facing(&mut model, car, role == Role::Rear);
            let body = match role {
                Role::Lead => &lead,
                Role::Coach => &coach,
                Role::Rear => &rear,
            };
            bodies.push(add(&mut model, facing, keys, body, distant));
            if (f.code == "Ko" || f.code == "K3") && !distant {
                let bay = CoachMesh::new(true, false, false);
                individual_end_bay(&bay, f, &car_space(f, role != Role::Coach), i as f64);
                add(&mut model, facing, keys, &parts(bay.take()), false);
            }
            if f.code == "K5" && !distant {
                add(&mut model, car, keys, &parts(mesh(|m| woojin_numbers(m, f, i as f64))), false);
            }
            let powered = if f.code == "K5" { line_five_collector(&f.number, i as f64) } else { i % 3 == 1 && i < cars - 1 };
            if let Some(collector) = collector.as_ref().filter(|_| powered) {
                let turned = f.code == "K5" && f.number == "5001";
                let node = self::facing(&mut model, car, turned);
                // A clone in three.js loses its material for shadows.
                for draw in add(&mut model, node, keys, collector, false) {
                    model.draws[draw].depth = None
                }
            }
        }
        (model, bodies, saloon.map(|t| t.join().unwrap()))
    });
    let front = Front::new(&model, saloon.as_ref());
    let mut plain: [(Vec<Ajar>, [f64; 2]); 3] = Default::default();
    for car in [0, 1, cars - 1].into_iter().filter(|car| *car < cars && !distant) {
        let kind = role(f, car);
        plain[kind as usize].0 = ajar(&model, bodies[car].clone(), kind == Role::Rear);
    }
    Train {
        cab: cab_position(f),
        // Standing at the last vestibule, just inside the doorway,
        // keeps the near straps and hanging cards at the scale of the real car.
        passenger: v3(-0.038, f.floor + 1.48, f.doors.last().unwrap() + 0.055),
        selected: None,
        beside: None,
        distant,
        layout: handle_layout(&f.code, Some(&f.number)),
        desk_open: None,
        first_card,
        bodies,
        places: vec![Matrix4::new(); cars],
        shells: Stage::Ready(model),
        saloons: [saloon.map_or(Stage::Missing, Stage::Ready), Stage::Missing, Stage::Missing, Stage::Missing],
        shared: [false; INTERIORS],
        interiors: Default::default(),
        last_time: None,
        last_speed: 0.,
        front,
        leaves: Default::default(),
        plain,
        coatings,
        spec,
    }
}
/// The detailed interior of one kind of car. Takes a while, so prepare the
/// one needed next on a worker thread and hand it over with `set_saloon`.
pub fn saloon(f: &TrainSpec, role: Role, coatings: &Coatings) -> Model {
    let keys = coatings;
    let mut model = Model::default();
    let car = model.node(0, Matrix4::new());
    let lead = role == Role::Lead && !open_end(&f.code);
    let layout = handle_layout(&f.code, Some(&f.number));
    if lead {
        for brake in [false, true] {
            model.node(car, lever(f, layout, 0., brake));
        }
        if has_cover(f) {
            for _ in [DESK, COVER] {
                model.node(car, Matrix4::new());
            }
        }
    }
    let facing = facing(&mut model, car, role == Role::Rear);
    add(&mut model, facing, keys, &parts(body_of(f, role, true, false, !(lead && has_cover(f)))), false);
    if lead {
        // After the body: the body is the first draw of every saloon.
        if has_cover(f) {
            for (node, shut) in [(DESK, false), (COVER, true)] {
                let m = CoachMesh::new(true, false, false);
                driver_cab(&m, f, &car_space(f, true), shut);
                add(&mut model, node, keys, &parts(m.take()), false);
            }
        }
        let grip = |draw: &dyn Fn(&CoachMesh)| {
            let m = CoachMesh::new(true, false, false);
            draw(&m);
            parts(m.take())
        };
        if layout == HandleLayout::Twin {
            add(&mut model, MASTER, keys, &grip(&|m| rotary_handle(m, false)), false);
            add(&mut model, BRAKE, keys, &grip(&|m| rotary_handle(m, true)), false);
        } else {
            add(&mut model, MASTER, keys, &grip(&|m| master_handle(m, f.code.starts_with('K'), matches!(&*f.code, "K2" | "K3"))), false);
        }
        if let Some(route) = coatings.route {
            let planes = route_planes(cab_position(f).x, f.floor, -f.length / 2., &f.code);
            for (plane, key) in planes.into_iter().zip(route) {
                let mut draw = Draw::new(plane, key);
                draw.node = if has_cover(f) { DESK } else { car };
                model.push(draw);
            }
        }
    }
    model
}
/// Where a controller stands for a notch.
fn lever(f: &TrainSpec, layout: HandleLayout, notch: f64, brake: bool) -> Matrix4 {
    if layout == HandleLayout::Twin {
        return posed(rotary_position(f, brake), Euler::new(0., handle_angle(layout, notch, brake), 0.));
    }
    let pitch = if f.code.starts_with('K') { handle_angle(layout, notch, false) } else { -clamp(notch, -9., 5.) * 0.069 };
    posed(master_position(f), Euler::new(pitch, 0., 0.))
}

impl Train {
    /// The corners of the opaque body of each car as a whole, with its place
    /// in the car. Call it before `show`.
    pub fn bodies(&self) -> Vec<(Matrix4, Box3)> {
        let Stage::Ready(model) = &self.shells else { return vec![] };
        let part = |draws: &Range<usize>| {
            let draw = draws.clone().map(|i| &model.draws[i]).find(|d| d.material == self.coatings.keys[0])?;
            let turn = if draw.node > self.bodies.len() { model.nodes[draw.node].local } else { Matrix4::new() };
            Some((turn, draw.shape.bounding_box()))
        };
        self.bodies.iter().filter_map(part).collect()
    }
    /// What the renderer has of this train.
    pub fn models(&self) -> impl Iterator<Item = ModelId> {
        std::iter::once(&self.shells).chain(&self.saloons).filter_map(|s| if let Stage::Shown(id) = s { Some(*id) } else { None })
    }
    /// The car with its interior.
    pub fn set_whole_visible(&self, sink: &mut dyn SceneSink, car: usize, visible: bool) {
        self.set_car_visible(sink, car, visible);
        if self.furnished(car)
            && let Stage::Shown(id) = self.saloons[slot(&self.spec, car)]
        {
            sink.set_node_visible(id, 1, visible);
        }
    }
    pub fn set_car_visible(&self, sink: &mut dyn SceneSink, car: usize, visible: bool) {
        if let Stage::Shown(id) = self.shells {
            sink.set_node_visible(id, car + 1, visible);
        }
    }
    /// Hand the bodies to the renderer and open the interior of the lead car.
    pub fn show(&mut self, sink: &mut dyn SceneSink) {
        insert(&mut self.shells, sink);
        self.set_interior_car(sink, 0.);
    }
    /// `show` for the train the player rides, opened at a car. The world
    /// lets every part it finds in the cars take part in the shadows. The
    /// plain body of the open car is not among them and keeps its own.
    pub fn show_own(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink, car: f64) {
        let first = self.car_at(car);
        if let Stage::Ready(shells) = &mut self.shells {
            let hidden = if self.distant { 0..0 } else { self.bodies[first].clone() };
            for (_, draw) in shells.draws.iter_mut().enumerate().filter(|(i, _)| !hidden.contains(i)) {
                share_shadows(kit, draw)
            }
        }
        insert(&mut self.shells, sink);
        self.choose_car(kit, sink, car);
    }
    /// Whether a car shows its interior.
    fn furnished(&self, car: usize) -> bool {
        [self.selected, self.beside].contains(&Some(car))
    }
    /// `set_interior_car` for a passenger who picks a car, which brings its
    /// interior into the shadows too.
    pub fn choose_car(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink, car: f64) {
        if self.distant || !car.is_finite() {
            return;
        }
        let index = self.car_at(car);
        self.make(index);
        self.shade(kit, sink, index);
        self.set_interior_car(sink, car);
    }
    /// Bring the interior of a car into the shadows.
    fn shade(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink, car: usize) {
        let slot = slot(&self.spec, car);
        let shared = std::mem::replace(&mut self.shared[slot], true);
        match &mut self.saloons[slot] {
            Stage::Ready(model) => model.draws.iter_mut().for_each(|draw| share_shadows(kit, draw)),
            Stage::Shown(id) if !shared => {
                for (i, key) in self.interiors[slot].iter().enumerate() {
                    sink.set_draw_shadow(*id, i, !kit.material(*key).transparent, true)
                }
            }
            _ => (),
        }
    }
    /// Show the interior of the car before or behind the open one as well, for
    /// a passenger who sees it through the end. It has to be there already:
    /// see `needs_saloon`.
    pub fn choose_beside(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink, car: Option<usize>) {
        let next = |car: &usize| self.selected.is_some_and(|open| open.abs_diff(*car) == 1);
        let car = car.filter(|car| next(car) && *car < self.places.len() && self.needs_saloon(*car).is_none());
        if self.distant || car == self.beside {
            return;
        }
        if let Some(old) = self.beside.take() {
            self.strip(sink, old);
        }
        if let Some(car) = car {
            self.shade(kit, sink, car);
            self.furnish(sink, car);
            self.beside = Some(car);
        }
    }
    /// Show a car with its interior.
    fn furnish(&mut self, sink: &mut dyn SceneSink, car: usize) {
        let Stage::Shown(shells) = self.shells else { return };
        for draw in self.bodies[car].clone() {
            sink.set_draw_visible(shells, draw, false)
        }
        let slot = slot(&self.spec, car);
        if let Stage::Ready(model) = &self.saloons[slot] {
            self.interiors[slot] = model.draws.iter().map(|d| d.material).collect();
            self.leaves[slot] = (ajar(model, 0..model.draws.len(), role(&self.spec, car) == Role::Rear), [0.; 2]);
        }
        let id = insert(&mut self.saloons[slot], sink);
        sink.set_transform(id, 1, &self.places[car]);
        sink.set_node_visible(id, 1, true);
    }
    /// Show the plain body of a car again.
    fn strip(&self, sink: &mut dyn SceneSink, car: usize) {
        if let Stage::Shown(id) = self.saloons[slot(&self.spec, car)] {
            sink.set_node_visible(id, 1, false)
        }
        if let Stage::Shown(shells) = self.shells {
            for draw in self.bodies[car].clone() {
                sink.set_draw_visible(shells, draw, true)
            }
        }
    }
    fn car_at(&self, index: f64) -> usize {
        clamp(js::trunc(index), 0., self.places.len() as f64 - 1.) as usize
    }
    /// Move a car. The matrix puts the local rail-level frame in the world.
    pub fn place(&mut self, sink: &mut dyn SceneSink, car: usize, world: Matrix4) {
        self.places[car] = world;
        if let Stage::Shown(id) = self.shells {
            sink.set_transform(id, car + 1, &world);
        }
        if self.furnished(car)
            && let Stage::Shown(id) = self.saloons[slot(&self.spec, car)]
        {
            sink.set_transform(id, 1, &world);
        }
    }
    /// An interior that the renderer does not have yet.
    pub fn interior(&self, role: Role) -> Option<&Model> {
        match &self.saloons[role as usize] {
            Stage::Ready(model) => Some(model),
            _ => None,
        }
    }
    /// True when `set_interior_car` would have to build the interior itself.
    pub fn needs_saloon(&self, car: usize) -> Option<Role> {
        let role = role(&self.spec, car);
        (!self.distant && matches!(self.saloons[slot(&self.spec, car)], Stage::Missing)).then_some(role)
    }
    fn make(&mut self, car: usize) {
        if let Some(role) = self.needs_saloon(car) {
            self.set_saloon(role, saloon(&self.spec, role, &self.coatings))
        }
    }
    pub fn set_saloon(&mut self, role: Role, model: Model) {
        if role == Role::Coach && self.places.len() > 3 && matches!(self.saloons[SECOND], Stage::Missing) {
            self.saloons[SECOND] = Stage::Ready(twin(&model))
        }
        if matches!(self.saloons[role as usize], Stage::Missing) {
            self.saloons[role as usize] = Stage::Ready(model)
        }
    }
    pub fn cars(&self) -> usize {
        self.places.len()
    }
    /// Where a car stands, as last given to `place`.
    pub fn car(&self, index: usize) -> &Matrix4 {
        &self.places[index]
    }
    /// Select the visible passenger interior without moving any axle or
    /// parent transform.
    pub fn set_interior_car(&mut self, sink: &mut dyn SceneSink, index: f64) {
        if !matches!(self.shells, Stage::Shown(_)) || self.distant || !index.is_finite() {
            return;
        }
        let index = self.car_at(index);
        if self.selected == Some(index) {
            return;
        }
        self.make(index);
        let old = self.selected.replace(index);
        if self.beside == Some(index) {
            // Through the door between the two: both stay as they are.
            self.beside = old;
        } else {
            for old in [old, self.beside.take()].into_iter().flatten() {
                self.strip(sink, old);
            }
            self.furnish(sink, index);
        }
        // Seoul coach sheets include fixed livery marks and priority placards.
        self.coatings.state.motion[3] = self.first_card.map_or(0., |card| (card + index as f64) % 8.);
    }
    pub fn set_power(&mut self, kit: &Surfaces, power: [f64; 2]) {
        if self.coatings.state.power != power {
            self.coatings.state.power = power;
            self.coatings.power_route(kit);
        }
    }
    /// Put the cover of a driverless train up while somebody drives by hand.
    pub fn open_desk(&mut self, sink: &mut dyn SceneSink, open: bool) {
        if self.desk_open == Some(open) || !has_cover(&self.spec) {
            return;
        }
        let Stage::Shown(id) = self.saloons[Role::Lead as usize] else { return };
        for (node, visible) in [(DESK, open), (MASTER, open), (BRAKE, open), (COVER, !open)] {
            sink.set_node_visible(id, node, visible);
        }
        self.desk_open = Some(open);
    }
    pub fn set_lamps(&mut self, headlight: bool, foglight: bool) {
        if self.spec.code.starts_with('K') {
            self.coatings.state.headlamps = [f64::from(headlight), f64::from(foglight)]
        }
    }
    /// Once a frame. Doors run from 0 (shut) to 1. The displays are a
    /// matter of `Prints::update`.
    pub fn update(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink, speed: f64, notch: f64, left: f64, right: f64, time: f64) {
        let state = &mut self.coatings.state;
        state.doors = [clamp(left, 0., 1.), clamp(right, 0., 1.)];
        let dt = clamp(time - self.last_time.unwrap_or(time), 0., 0.25);
        state.travel = (state.travel + speed * dt / 3.6) % 240.;
        let wind = if dt > 0.0001 { clamp((speed - self.last_speed) / (3.6 * dt), -1.5, 1.1) } else { 0. };
        state.motion[0] = time % 3600.;
        state.motion[1] += (wind * 0.084 - state.motion[1]) * (1. - js::exp(-dt * 3.9));
        state.motion[2] = clamp(speed / 68., 0., 1.) * 0.015;
        self.last_speed = speed;
        self.last_time = Some(time);
        self.coatings.apply(kit);
        if !open_end(&self.spec.code)
            && let Stage::Shown(id) = self.saloons[Role::Lead as usize]
        {
            sink.set_transform(id, MASTER, &lever(&self.spec, self.layout, notch, false));
            if self.layout == HandleLayout::Twin {
                sink.set_transform(id, BRAKE, &lever(&self.spec, self.layout, notch, true));
            }
        }
    }
    /// The front window, and its wipers as the driver sees them.
    pub fn windscreen(&self) -> Option<(Arc<Pane>, Arms)> {
        let front = self.front.as_ref()?;
        let [(plain, _), (saloon, _)] = &front.arms;
        let arms = saloon.as_ref().or(plain.as_ref()).cloned().unwrap_or_default();
        Some((front.pane.clone(), arms))
    }
    /// Lay the wipers of the lead car where they are now, from 0 (parked) to
    /// 1. As long as they stay nothing is written.
    pub fn wipe(&mut self, sink: &mut dyn SceneSink, at: f64) {
        let Some(front) = &mut self.front else { return };
        for (stage, (arms, last)) in [&self.shells, &self.saloons[Role::Lead as usize]].into_iter().zip(&mut front.arms) {
            if let (Stage::Shown(id), Some(arms)) = (stage, arms)
                && *last != at
            {
                *last = at;
                arms.pose(&front.pane, at, |first, list| sink.write_vertices(*id, 0, first, list));
            }
        }
    }
    /// Whether the open car has doors in front and at the back.
    pub fn has_ends(&self) -> [bool; 2] {
        let leaves = self.selected.map_or(&[][..], |car| &self.leaves[slot(&self.spec, car)].0[..]);
        [false, true].map(|back| leaves.iter().any(|l| l.back == back))
    }
    /// Slide the doors to the cars in front and behind, 0 being closed, and
    /// those of these cars which face them.
    pub fn slide_ends(&mut self, sink: &mut dyn SceneSink, open: [f64; 2]) {
        let Some(car) = self.selected else { return };
        let own = slot(&self.spec, car);
        if let Stage::Shown(id) = self.saloons[own] {
            slide(sink, id, &mut self.leaves[own], open);
        }
        let mut facing = [[0.; 2]; 3];
        let behind = (car + 1 < self.bodies.len()).then_some(car + 1);
        for (next, end, open) in [(car.checked_sub(1), 1, open[0]), (behind, 0, open[1])] {
            let Some(next) = next else { continue };
            let slot = slot(&self.spec, next);
            if self.beside != Some(next) {
                facing[role(&self.spec, next) as usize][end] = open;
            } else if let Stage::Shown(id) = self.saloons[slot] {
                let mut ends = [0.; 2];
                ends[end] = open;
                slide(sink, id, &mut self.leaves[slot], ends);
            }
        }
        if let Stage::Shown(id) = self.shells {
            for (leaves, open) in self.plain.iter_mut().zip(facing) {
                slide(sink, id, leaves, open);
            }
        }
    }
    pub fn dispose(&mut self, kit: &Surfaces, sink: &mut dyn SceneSink) {
        for stage in std::iter::once(&mut self.shells).chain(&mut self.saloons) {
            if let Stage::Shown(id) = std::mem::replace(stage, Stage::Missing) {
                sink.remove(id)
            }
        }
        (self.selected, self.beside) = (None, None);
        self.coatings.dispose(kit);
    }
}
fn slide(sink: &mut dyn SceneSink, id: ModelId, (leaves, last): &mut (Vec<Ajar>, [f64; 2]), open: [f64; 2]) {
    for leaf in leaves.iter().filter(|l| open[usize::from(l.back)] != last[usize::from(l.back)]) {
        let by = (leaf.slide * open[usize::from(leaf.back)]) as f32;
        let moved = |v: &CoachVertex| CoachVertex { position: [v.position[0] + by, v.position[1], v.position[2]], ..*v };
        sink.write_vertices(id, leaf.draw, leaf.first, &leaf.rest.iter().map(moved).collect::<Vec<_>>());
    }
    *last = open;
}
fn insert(stage: &mut Stage, sink: &mut dyn SceneSink) -> ModelId {
    let id = match std::mem::replace(stage, Stage::Missing) {
        Stage::Ready(model) => sink.insert(model),
        Stage::Shown(id) => id,
        Stage::Missing => panic!("nothing to show"),
    };
    *stage = Stage::Shown(id);
    id
}

#[cfg(test)]
mod tests {
    use super::super::fleet::{metro_car, rear_number};
    use super::super::intercity::{IntercityKind::*, make_intercity};
    use super::*;
    use crate::oracle::{Value, check};
    use crate::texture::{Format, Texture};

    fn crc(bytes: &[u8]) -> f64 {
        let mut crc = flate2::Crc::new();
        crc.update(bytes);
        crc.sum() as f64
    }
    fn digest(g: &CoachGeometry, plain: bool) -> Value {
        // The web has no padding, and no doors or texture on background trains.
        let strip = |v: &CoachVertex| {
            let mut v = *v;
            v.normal[3] = 0;
            v.color[3] = 0;
            if plain {
                v.uv = [0.; 2];
                v.slide = [0; 2];
            }
            v
        };
        let vertices: Vec<_> = g.vertices.iter().map(strip).collect();
        let (c, r) = (g.sphere.center, g.sphere.radius);
        let counts = [g.vertices.len(), g.indices.len()].map(|n| n as f64);
        let sums = [bytemuck::cast_slice(&vertices), bytemuck::cast_slice(&g.indices)].map(crc);
        [counts[0], counts[1], sums[0], sums[1], c.x, c.y, c.z, r].into()
    }
    fn mesh(detailed: bool, distant: bool, rear: bool, draw: impl Fn(&CoachMesh)) -> Value {
        let m = CoachMesh::new(detailed, distant, rear);
        draw(&m);
        let parts = m.take().parts().map(|g| if g.indices.is_empty() { Value::Null } else { digest(&g, false) });
        parts.into()
    }

    /// The rear car has its door in front, the others where cars follow.
    #[test]
    fn doors_between_cars_are_at_their_ends() {
        let spec = get_train_spec("K7", None);
        for (role, ends) in [(Role::Lead, vec![true]), (Role::Coach, vec![false, true]), (Role::Rear, vec![false])] {
            let mut model = Model::default();
            for (_, shape) in parts(build_coach(&spec, role, true, false)) {
                model.push(Draw::new(Shape::Coach(shape), Mat(0)));
            }
            let list = ajar(&model, 0..model.draws.len(), role == Role::Rear);
            let mut found: Vec<bool> = list.iter().map(|l| l.back).collect();
            found.sort();
            found.dedup();
            assert_eq!(found, ends, "{role:?}");
            assert!(list.iter().all(|l| l.slide.abs() > 0.5 && !l.rest.is_empty()));
        }
    }

    #[test]
    fn bodies_same_as_web() {
        check("train/body", |case, input| {
            if let Some(kind) = input["kind"].some() {
                let kind = match kind.text() {
                    "ktx" => Ktx,
                    "sancheon" => Sancheon,
                    "eum" => Eum,
                    "cheongryong" => Cheongryong,
                    "mugunghwa" => Mugunghwa,
                    "itx" => Itx,
                    _ => panic!("{case}"),
                };
                let kit = Surfaces::default();
                let (model, lengths) = make_intercity(&kit, kind);
                let cars = model.draws.iter().zip(lengths).map(|(draw, length)| {
                    let Shape::Coach(g) = &draw.shape else { panic!() };
                    Value::object([
                        ("length", length.into()),
                        ("at", model.world(draw.node).into()),
                        ("shadow", [draw.cast_shadow, draw.receive_shadow].into()),
                        ("program", kit.material(draw.material).program.unwrap().0.into()),
                        ("mesh", digest(g, true)),
                    ])
                });
                return cars.collect::<Vec<_>>().into();
            }
            let code = input["code"].text();
            let f = &get_train_spec(code, input["vehicle"].some().map(Value::text));
            let mut meshes = vec![];
            for (mode, detailed, distant) in [("plain", false, false), ("detailed", true, false), ("distant", false, true)] {
                for role in ["lead", "coach", "rear"] {
                    let (cab, rear) = (role != "coach", role == "rear");
                    let g = &car_space(f, cab);
                    let mut add = |part: &str, draw: &dyn Fn(&CoachMesh)| {
                        meshes.push((format!("{mode} {role} {part}"), mesh(detailed, distant, rear, draw)));
                    };
                    add("sides", &|m| sides_and_doors(m, f, g, cab, rear));
                    add("roof", &|m| roof(m, f, g));
                    add("equipment", &|m| if f.code == "Kp" { levitation(m, f, g, cab) } else { equipment(m, f, g, cab) });
                    if matches!(&*f.code, "Km" | "Kp") {
                        add("rooftop", &|m| rooftop(m, f, g));
                    }
                    if cab {
                        add("face", &|m| {
                            let draw = || if open_end(&f.code) { automated_end(m, f, g, rear, false) } else { nose(m, f, g, rear) };
                            if role == "lead" && f.code.starts_with('K') { m.front_lamps(draw) } else { draw() }
                            if f.code == "Kk" {
                                automated_end(m, f, g, true, true)
                            }
                        });
                    }
                }
            }
            if f.wire != 0. {
                meshes.push(("pantograph".into(), mesh(false, false, false, |m| pantograph(m, f))));
            }
            if code == "K5" {
                meshes.extend((0..8).map(|i| (format!("number {i}"), mesh(false, false, false, |m| woojin_numbers(m, f, i as f64)))));
            }
            let cars: Vec<Option<String>> = (0..f.count as usize).map(|i| metro_car(f, i as f64)).collect();
            let n = [f.count, f.length, f.width, f.height, f.floor, f.gauge, f.wire, f.door_width];
            let paint = [f.body, f.band, f.accent, f.seat, f.back, f.deck, f.grip];
            let spec = [n.to_vec(), f.doors.clone(), paint.to_vec()].concat();
            let text = [&f.code, &f.series, &f.number].map(|s| &**s);
            Value::object([("text", text.into()), ("spec", spec.into()), ("rear", rear_number(f).into()), ("cars", cars.into()), ("meshes", Value::Object(meshes))])
        });
    }

    fn blank() -> Canvases {
        let t = || Arc::new(Texture::pixels(vec![0; 4], 1, 1, Format::Rgba8));
        Canvases { atlas: t(), display: t(), route: Some(t()) }
    }
    /// Keeps what the renderer would keep.
    #[derive(Default)]
    struct Stage {
        models: Vec<Model>,
        hidden: Vec<(usize, usize)>,
        /// Which vertices were moved: model, draw and the first of them.
        moved: Vec<(usize, usize, usize)>,
        digests: std::cell::RefCell<std::collections::HashMap<*const CoachGeometry, Value>>,
    }
    impl SceneSink for Stage {
        fn insert(&mut self, model: Model) -> ModelId {
            self.models.push(model);
            ModelId(self.models.len() as u64 - 1)
        }
        fn remove(&mut self, _: ModelId) {}
        fn set_transform(&mut self, id: ModelId, node: usize, local: &Matrix4) {
            self.models[id.0 as usize].nodes[node].local = *local
        }
        fn set_node_visible(&mut self, id: ModelId, node: usize, visible: bool) {
            self.models[id.0 as usize].nodes[node].visible = visible
        }
        fn set_draw_visible(&mut self, id: ModelId, draw: usize, visible: bool) {
            self.hidden.retain(|h| *h != (id.0 as usize, draw));
            if !visible {
                self.hidden.push((id.0 as usize, draw))
            }
        }
        fn set_draw_shadow(&mut self, id: ModelId, draw: usize, cast: bool, receive: bool) {
            let draw = &mut self.models[id.0 as usize].draws[draw];
            (draw.cast_shadow, draw.receive_shadow) = (cast, receive)
        }
        fn write_vertices(&mut self, id: ModelId, draw: usize, first: usize, _: &[CoachVertex]) {
            self.moved.push((id.0 as usize, draw, first))
        }
        fn write_instances(&mut self, _: ModelId, _: usize, _: usize, _: &[crate::model::Instance]) {}
        fn set_instance_count(&mut self, _: ModelId, _: usize, _: usize) {}
        fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {}
        fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {}
    }
    fn look(train: &Train, stage: &Stage, kit: &Surfaces) -> Value {
        let mut cars = vec![vec![]; train.places.len()];
        let mut views = vec![];
        // Saloons first, as the case file sorts them.
        for (id, model) in stage.models.iter().enumerate().rev() {
            for (index, draw) in model.draws.iter().enumerate() {
                let mut top = draw.node;
                while let Some(up) = model.nodes[top].parent.filter(|p| *p != 0) {
                    top = up
                }
                let car = if id == 0 { top - 1 } else { train.selected.unwrap() };
                if !model.nodes[top].visible || stage.hidden.contains(&(id, index)) {
                    continue;
                }
                let g = match &draw.shape {
                    Shape::Coach(g) => g,
                    Shape::Standard(g) => {
                        let m = kit.material(draw.material);
                        let numbers = |pick: fn(&crate::geom::Vertex) -> Vec<f32>| Value::F32(g.vertices.iter().flat_map(pick).collect());
                        views.push(Value::object([
                            ("at", model.world(draw.node).into()),
                            ("shadow", [draw.cast_shadow, draw.receive_shadow].into()),
                            ("position", numbers(|v| v.position.to_vec())),
                            ("normal", numbers(|v| v.normal.to_vec())),
                            ("uv", numbers(|v| v.uv.to_vec())),
                            ("color", m.color.into()),
                            ("emissive", m.emissive.into()),
                            ("toneMapped", m.tone_mapped.into()),
                            ("front", (m.side == crate::material::Side::Front).into()),
                        ]));
                        continue;
                    }
                };
                cars[car].push(Value::object([
                    ("saloon", (id != 0).into()),
                    ("at", model.world(draw.node).into()),
                    ("shadow", [draw.cast_shadow, draw.receive_shadow].into()),
                    ("depth", draw.depth.map_or(Value::Null, |key| kit.material(key).program.unwrap().0.into())),
                    ("kind", kit.material(draw.material).program.unwrap().0.into()),
                    ("mesh", stage.digests.borrow_mut().entry(Arc::as_ptr(g)).or_insert_with(|| digest(g, false)).clone()),
                ]))
            }
        }
        let body = kit.material(train.coatings.keys[0]);
        let moving = body.params[..4].iter().map(|p| match &p.1 {
            crate::material::Param::Numbers(v) => Value::List(v.iter().map(|x| (*x).into()).collect()),
            _ => panic!(),
        });
        Value::object([("cars", cars.into()), ("moving", Value::List(moving.collect())), ("views", Value::List(views))])
    }

    /// Somebody walks to the end of the train and back, and sees the next car
    /// furnished before they are in it.
    #[test]
    fn the_next_car_is_furnished_too() {
        for code in ["K5", "K7", "K9", "Kl"] {
            let (kit, mut stage) = (Surfaces::default(), Stage::default());
            let mut train = make_train(&kit, "test", code, get_train_spec(code, None), &blank(), false);
            train.show_own(&kit, &mut stage, 0.);
            let cars = train.cars();
            for i in 0..cars {
                train.place(&mut stage, i, *Matrix4::new().make_translation(0., 1., i as f64 * 20.));
            }
            let furnished = |train: &Train, stage: &Stage| -> Vec<usize> {
                let open = |car: &usize| {
                    let super::Stage::Shown(id) = train.saloons[slot(&train.spec, *car)] else { return false };
                    let node = &stage.models[id.0 as usize].nodes[1];
                    node.visible && node.local.elements[14] == *car as f64 * 20.
                };
                let bare = |car: &usize| train.bodies[*car].clone().all(|draw| stage.hidden.contains(&(0, draw)));
                let list: Vec<usize> = (0..cars).filter(open).collect();
                assert_eq!(list, (0..cars).filter(bare).collect::<Vec<_>>(), "{code}: a car shows its plain body and its interior, or neither");
                list
            };
            let way = (1..cars).chain((0..cars - 1).rev());
            let mut car = 0;
            for next in way {
                train.make(next);
                train.choose_beside(&kit, &mut stage, Some(next));
                let both = vec![car.min(next), car.max(next)];
                assert_eq!(furnished(&train, &stage), both, "{code}: from {car} to {next}");
                // The door between them opens in both, and no other.
                stage.moved.clear();
                let back = next > car;
                train.slide_ends(&mut stage, if back { [0., 1.] } else { [1., 0.] });
                for (car, back) in [(car, back), (next, !back)] {
                    let slot = slot(&train.spec, car);
                    let super::Stage::Shown(id) = train.saloons[slot] else { panic!() };
                    let mut wanted: Vec<_> = train.leaves[slot].0.iter().filter(|l| l.back == back).map(|l| (l.draw, l.first)).collect();
                    let mut moved: Vec<_> = stage.moved.iter().filter(|m| m.0 == id.0 as usize).map(|m| (m.1, m.2)).collect();
                    wanted.sort();
                    moved.sort();
                    assert_eq!(moved, wanted, "{code}: the doors of {car}");
                }
                train.choose_car(&kit, &mut stage, next as f64);
                assert_eq!(furnished(&train, &stage), both, "{code}: on the threshold of {next}");
                train.slide_ends(&mut stage, [0.; 2]);
                train.choose_beside(&kit, &mut stage, None);
                assert_eq!(furnished(&train, &stage), [next]);
                car = next;
            }
            // Coaches have the same shape, but doors that move on their own.
            if let [super::Stage::Shown(a), super::Stage::Shown(b)] = [&train.saloons[1], &train.saloons[SECOND]] {
                for (a, b) in stage.models[a.0 as usize].draws.iter().zip(&stage.models[b.0 as usize].draws) {
                    let (Shape::Coach(a), Shape::Coach(b)) = (&a.shape, &b.shape) else { continue };
                    assert_eq!(Arc::ptr_eq(a, b), a.leaves.is_empty());
                }
            }
        }
    }
    #[test]
    fn trains_same_as_web() {
        check("train/index", |_, input| {
            let code = input["code"].text();
            let spec = get_train_spec(code, input["vehicle"].some().map(Value::text));
            let (kit, mut stage) = (Surfaces::default(), Stage::default());
            let mut train = make_train(&kit, "test", code, spec, &blank(), false);
            train.show(&mut stage);
            train.coatings.apply(&kit);
            let cars = train.places.len();
            for i in 0..cars {
                train.place(&mut stage, i, *Matrix4::new().make_translation(i as f64 * 0.25, 1., i as f64 * 20.));
            }
            let start = look(&train, &stage, &kit);
            train.set_lamps(false, true);
            for step in input["steps"].list() {
                let n = step.nums();
                train.update(&kit, &mut stage, n[0], n[1], n[2], n[3], n[4]);
            }
            let moved = look(&train, &stage, &kit);
            train.set_interior_car(&mut stage, cars as f64 - 1.);
            train.set_interior_car(&mut stage, 1.7);
            train.coatings.apply(&kit);
            Value::object([
                ("length", train.spec.length.into()),
                ("doors", train.spec.doors.clone().into()),
                ("eyes", [train.cab, train.passenger].into()),
                ("start", start),
                ("moved", moved),
                ("switched", look(&train, &stage, &kit)),
            ])
        });
    }

    /// The world shares the shadows of the train a passenger rides.
    #[test]
    fn rides_same_as_web() {
        check("train/ride", |_, input| {
            let code = input["code"].text();
            let (kit, mut stage) = (Surfaces::default(), Stage::default());
            let mut train = make_train(&kit, "test", code, get_train_spec(code, None), &blank(), false);
            train.show_own(&kit, &mut stage, input["first"].num());
            let mut seen = vec![look(&train, &stage, &kit)["cars"].clone()];
            for step in input["steps"].list() {
                let (car, choose) = (step["car"].num(), step["choose"].bool());
                if choose { train.choose_car(&kit, &mut stage, car) } else { train.set_interior_car(&mut stage, car) }
                seen.push(look(&train, &stage, &kit)["cars"].clone());
            }
            seen.into()
        });
    }

    /// Milliseconds this thread has worked. Other programs do not count.
    fn worked() -> f64 {
        unsafe extern "C" {
            fn clock_gettime_nsec_np(clock: u32) -> u64;
        }
        // CLOCK_THREAD_CPUTIME_ID
        (unsafe { clock_gettime_nsec_np(16) }) as f64 / 1e6
    }
    /// `cargo test --release -p seoul-port train_build_time -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn train_build_time() {
        let best = |work: &dyn Fn()| {
            let run = || {
                let start = worked();
                work();
                worked() - start
            };
            (0..5).map(|_| run()).fold(f64::INFINITY, f64::min)
        };
        for code in ["K1", "K2", "K3", "K5", "K9", "Kb", "Ke", "Ko", "T"] {
            let (kit, spec) = (Surfaces::default(), get_train_spec(code, None));
            let train = make_train(&kit, "time", code, spec.clone(), &blank(), false);
            let body = |role, distant| best(&|| drop(parts(build_coach(&spec, role, false, distant))));
            let inside = |role| best(&|| drop(saloon(&spec, role, &train.coatings)));
            println!(
                "{code}: body {:.1} {:.1} {:.1}, far body {:.1} {:.1} {:.1}, interior {:.1} {:.1} ms",
                body(Role::Lead, false),
                body(Role::Coach, false),
                body(Role::Rear, false),
                body(Role::Lead, true),
                body(Role::Coach, true),
                body(Role::Rear, true),
                inside(Role::Lead),
                inside(Role::Coach)
            );
        }
    }
}
