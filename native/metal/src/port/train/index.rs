//! src/train/index.ts: an articulated set with one detailed interior, shared
//! intermediate geometry and a correctly reversed trailing cab.
use super::automated::{automated_end, open_end};
use super::cab::{cab_position, driver_cab, master_handle, master_position, rotary_handle, rotary_position};
use super::coatings::{Canvases, Coatings, make_coatings};
use super::collector;
use super::equipment::{equipment, pantograph, pantograph_parts};
use super::express::Level;
use super::fleet::{TrainSpec, get_train_spec};
use super::geometry::{CoachBuffers, CoachMesh, clamp, finish_bytes};
use super::handle_layout::{HandleLayout, handle_angle, handle_layout};
use super::interior::passenger_space;
use super::levitation::levitation;
use super::line5::{line_five_collector, line_five_lead};
use super::metro_desk::route_planes;
use super::nose::nose;
use super::partition::driverless;
use super::photo::COATS;
use super::printing::{RunLabels, StopLabel};
use super::rooftop::rooftop;
use super::saloon_profile::light_rail_profile;
use super::seoul_saloon::individual_end_bay;
use super::shell::{CarSpace, car_space, leaf_face, roof, sides_and_doors};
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
    body_of(f, role, detailed, distant, true, Gear::Fixed)
}
fn all(t: [&CoachVertex; 3], test: impl Fn(&CoachVertex) -> bool) -> bool {
    t.into_iter().all(test)
}
fn height(v: &CoachVertex) -> f64 {
    v.position[1] as f64
}
/// `line_inside`가 안벽을 대는 도장면과 같다.
fn painted(v: &CoachVertex) -> bool {
    COATS.iter().any(|f| finish_bytes(*f) == v.finish) && v.color[..3].iter().any(|c| *c > 18)
}
/// 옆벽과 문의 바깥면. 창 고무의 안쪽 면은 바깥면보다 14 mm 안에 있어 객실에서 보인다.
fn on_the_side(f: &TrainSpec, g: &CarSpace, t: [&CoachVertex; 3]) -> bool {
    let (wall, leaf) = (g.half - 0.0132, g.half + leaf_face(f) - 0.0025);
    all(t, |v| height(v) < f.floor - 0.02) || all(t, |v| v.position[0].abs() as f64 >= if v.slide == [0; 2] { wall } else { leaf })
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Gear {
    Fixed,
    Separate,
}
fn running_gear(m: &CoachMesh, f: &TrainSpec, g: &CarSpace, role: Role) {
    let cab = role != Role::Coach;
    if f.code == "Kp" {
        levitation(m, f, g, cab)
    } else {
        equipment(m, f, g, cab)
    }
    // 이웃 차로 가는 통로의 막은 객실에서 보이므로 뺀다.
    m.expose(|t| all(t, |v| height(v) < f.floor) || all(t, |v| height(v) > f.height - 0.06) || painted(t[0]));
    rooftop(m, f, g, role == Role::Rear);
    m.outdoors();
}
fn body_of(f: &TrainSpec, role: Role, detailed: bool, distant: bool, desk: bool, gear: Gear) -> CoachBuffers {
    let rear = role == Role::Rear;
    let m = &CoachMesh::new(detailed, distant, rear);
    let cab = role != Role::Coach;
    let g = &car_space(f, cab);
    sides_and_doors(m, f, g, cab, rear);
    m.expose(|t| on_the_side(f, g, t));
    roof(m, f, g);
    m.outdoors();
    passenger_space(m, f, g, cab);
    m.indoors();
    if gear == Gear::Fixed {
        running_gear(m, f, g, role);
    }
    if cab {
        let from = m.mark();
        let draw = || if open_end(&f.code) { automated_end(m, f, g, rear, false) } else { nose(m, f, g, rear) };
        if role == Role::Lead && f.code.starts_with('K') { m.front_lamps(draw) } else { draw() }
        if f.code == "Kk" {
            automated_end(m, f, g, true, true)
        }
        // 객실과 이어진 앞머리에서는 도장면만 바깥으로 친다. 차 안에서 볼 때는 `RailWorld`가 그 차를 등의 빛에 둔다.
        let closed = !open_end(&f.code);
        m.expose(|t| closed || all(t, |v| height(v) < f.floor) || all(t, |v| height(v) > g.ceiling) || painted(t[0]));
        if detailed && f.code.starts_with('K') {
            // These noses have an opaque brow below the ceiling. The tall
            // quarter lights on K7 and K8 meet their own curved seals instead.
            if !distant && !rear && matches!(&*f.code, "K3" | "K4" | "K5" | "K6" | "K9" | "Ka" | "Ke" | "Kf" | "Kh" | "Ko") {
                m.cab_header(from, g.front, g.ceiling, g.half);
            }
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

/// 지붕의 집전 장치. 모두 바깥에 있다.
fn collector(f: &TrainSpec) -> CoachBuffers {
    mesh(|m| {
        pantograph(m, f);
        m.outdoors();
    })
}

/// The parts that have something to draw, with the number of their material.
type Parts = Vec<(usize, Arc<CoachGeometry>)>;
fn parts(buffers: CoachBuffers) -> Parts {
    let list = buffers.parts().into_iter().enumerate();
    list.filter(|(_, g)| !g.indices.is_empty()).map(|(kind, g)| (kind, Arc::new(g))).collect()
}
/// 주변 차는 중간 객차가 몇 량이든 앞·중간·뒤 세 벌만 만든다.
/// 문과 와이퍼, 등화, 운행 표시는 차체에 남기고 대차와 지붕 기기만 바꾼다.
fn shell(f: &TrainSpec, role: Role, other: bool) -> (Parts, Option<[Parts; 2]>) {
    if !other {
        return (parts(build_coach(f, role, false, false)), None);
    }
    // 주변 차의 글자 그림에는 객실 LCD가 없다. 두 단계 모두 같은 외부용 창과 문을 쓴다.
    let body = parts(body_of(f, role, false, true, true, Gear::Separate));
    let g = car_space(f, role != Role::Coach);
    let gear = [true, false].map(|simple| {
        let m = CoachMesh::new(!simple, simple, role == Role::Rear);
        running_gear(&m, f, &g, role);
        parts(m.take())
    });
    (body, Some(gear))
}
struct OtherGear {
    simple: Range<usize>,
    detailed: Range<usize>,
    level: Level,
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
        hang(parts(collector(f)), f.code == "K5" && f.number == "5001", true);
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
    /// 높이가 바뀌는 계통만 량 번호, 두 팔과 머리의 노드, 마지막 접촉 높이를 보관한다.
    pickups: Vec<(usize, [usize; 3], f64)>,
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
    other_gear: Vec<OtherGear>,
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
    let (model, bodies, other_gear, pickups, saloon) = std::thread::scope(|s| {
        let body = |role| s.spawn(move || shell(f, role, distant));
        let [lead, coach, rear] = [Role::Lead, Role::Coach, Role::Rear].map(body);
        let saloon = (!distant).then(|| s.spawn(|| saloon(f, Role::Lead, &coatings)));
        let [lead, coach, rear] = [lead, coach, rear].map(|t| t.join().unwrap());
        let keys = &coatings;
        let articulated = f.wire != 0. && collector::variable(code);
        let fixed = (f.wire != 0. && !articulated).then(|| parts(self::collector(f)));
        let moving = articulated.then(|| {
            let shapes: [_; 4] = std::array::from_fn(|_| CoachMesh::new(false, false, false));
            pantograph_parts(shapes.each_ref(), f);
            shapes.map(|m| {
                m.outdoors();
                parts(m.take())
            })
        });
        let mut pickups = vec![];
        let mut model = Model::default();
        let mut bodies = vec![];
        let mut other_gear = vec![];
        for i in 0..cars {
            let node = model.node(0, Matrix4::new());
            debug_assert_eq!(node, i + 1);
        }
        for i in 0..cars {
            let (car, role) = (i + 1, role(f, i));
            let facing = facing(&mut model, car, role == Role::Rear);
            let (body, gear) = match role {
                Role::Lead => &lead,
                Role::Coach => &coach,
                Role::Rear => &rear,
            };
            bodies.push(add(&mut model, facing, keys, body, distant));
            if let Some([simple, detailed]) = gear {
                let simple = add(&mut model, facing, keys, simple, true);
                let detailed = add(&mut model, facing, keys, detailed, true);
                for draw in &mut model.draws[detailed.clone()] {
                    draw.visible = false;
                }
                other_gear.push(OtherGear { simple, detailed, level: Level::Middle });
            }
            if (f.code == "Ko" || f.code == "K3") && !distant {
                let bay = CoachMesh::new(true, false, false);
                individual_end_bay(&bay, f, &car_space(f, role != Role::Coach), i as f64);
                add(&mut model, facing, keys, &parts(bay.take()), false);
            }
            if f.code == "K5" && !distant {
                add(&mut model, car, keys, &parts(mesh(|m| woojin_numbers(m, f, i as f64))), false);
            }
            let powered = if f.code == "K5" { line_five_collector(&f.number, i as f64) } else { i % 3 == 1 && i < cars - 1 };
            if let Some(collector) = fixed.as_ref().filter(|_| powered) {
                let turned = f.code == "K5" && f.number == "5001";
                let node = self::facing(&mut model, car, turned);
                // A clone in three.js loses its material for shadows.
                for draw in add(&mut model, node, keys, collector, false) {
                    model.draws[draw].depth = None
                }
            }
            if let Some([base, lower, upper, head]) = moving.as_ref().filter(|_| powered) {
                let first = model.draws.len();
                add(&mut model, car, keys, base, false);
                let nodes = [lower, upper, head].map(|shape| {
                    let node = model.node(car, Matrix4::new());
                    add(&mut model, node, keys, shape, false);
                    node
                });
                for draw in &mut model.draws[first..] {
                    draw.depth = None;
                }
                pickups.push((i, nodes, f.wire));
            }
        }
        (model, bodies, other_gear, pickups, saloon.map(|t| t.join().unwrap()))
    });
    let front = Front::new(&model, saloon.as_ref());
    let mut plain: [(Vec<Ajar>, [f64; 2]); 3] = Default::default();
    for car in [0, 1, cars - 1].into_iter().filter(|car| *car < cars && !distant) {
        let kind = role(f, car);
        plain[kind as usize].0 = ajar(&model, bodies[car].clone(), kind == Role::Rear);
    }
    Train {
        pickups,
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
        other_gear,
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
    add(&mut model, facing, keys, &parts(body_of(f, role, true, false, !(lead && has_cover(f)), Gear::Fixed)), false);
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
    /// Identity of each opposing car's opaque parts before the stage takes them.
    /// Middle coaches share shapes, so the caller must also check the car root.
    #[cfg(test)]
    pub(crate) fn other_opaque_parts(&self) -> Vec<[Arc<CoachGeometry>; 3]> {
        let Stage::Ready(model) = &self.shells else { panic!("capture parts before show") };
        assert!(self.distant && self.bodies.len() == self.other_gear.len());
        let opaque = |range: &Range<usize>| {
            let mut parts = model.draws[range.clone()].iter().filter(|d| d.material == self.coatings.keys[0]);
            let Shape::Coach(g) = &parts.next().expect("missing opaque part").shape else { panic!("unexpected shell") };
            assert!(parts.next().is_none() && !g.indices.is_empty());
            g.clone()
        };
        self.bodies.iter().zip(&self.other_gear).map(|(body, gear)| [body, &gear.simple, &gear.detailed].map(opaque)).collect()
    }

    /// The corners of the opaque body of each car as a whole, with its place
    /// in the car. Call it before `show`.
    pub fn bodies(&self) -> Vec<(Matrix4, Box3)> {
        let Stage::Ready(model) = &self.shells else { return vec![] };
        let part = |(car, draws): (usize, &Range<usize>)| {
            let draw = draws.clone().map(|i| &model.draws[i]).find(|d| d.material == self.coatings.keys[0])?;
            let turn = if draw.node > self.bodies.len() { model.nodes[draw.node].local } else { Matrix4::new() };
            // 분리한 대차도 접촉 판정에 넣는다. 거리에 따라 접촉 경계가 바뀌면 안 된다.
            let mut bounds = draw.shape.bounding_box();
            if let Some(gear) = self.other_gear.get(car) {
                for d in &model.draws[gear.simple.clone()] {
                    if d.material == draw.material {
                        bounds.union(d.shape.bounding_box());
                    }
                }
            }
            Some((turn, bounds))
        };
        self.bodies.iter().enumerate().filter_map(part).collect()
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
    pub fn set_other_detail(&mut self, sink: &mut dyn SceneSink, car: usize, distance: f64, enabled: bool) {
        let Stage::Shown(id) = self.shells else { return };
        let Some(gear) = self.other_gear.get_mut(car) else { return };
        let level = if enabled { Level::other(distance, gear.level) } else { Level::Middle };
        if level != gear.level {
            for (draws, visible) in [(&gear.simple, level == Level::Middle), (&gear.detailed, level == Level::Near)] {
                for i in draws.clone() {
                    sink.set_draw_visible(id, i, visible);
                }
            }
            gear.level = level;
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
    /// 차체를 놓은 다음 집전장치만 움직인다. 높이가 같은 동안에는 장면을 갱신하지 않는다.
    pub fn touch(&mut self, sink: &mut dyn SceneSink, car: usize, wire: f64) {
        let Stage::Shown(id) = self.shells else { return };
        let Some((_, nodes, last)) = self.pickups.iter_mut().find(|p| p.0 == car) else { return };
        if (*last - wire).abs() < 1e-7 {
            return;
        }
        for (node, turn) in nodes.iter().zip(collector::transforms(&self.spec, wire)) {
            sink.set_transform(id, *node, &turn);
        }
        *last = wire;
    }
    /// 차의 겉면이 역의 등을 받는 몫.
    pub fn light_outside(&self, sink: &mut dyn SceneSink, car: usize, share: f64) {
        if let Stage::Shown(id) = self.shells {
            sink.set_node_shade(id, car + 1, share);
        }
        if self.furnished(car)
            && let Stage::Shown(id) = self.saloons[slot(&self.spec, car)]
        {
            sink.set_node_shade(id, 1, share);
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
    /// `Motion::cab` of the coatings.
    pub fn light_cab(&mut self, kit: &Surfaces, level: [f64; 2]) {
        self.coatings.light_cab(kit, level);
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
        Stage::Ready(model) => sink.insert(model.under_roof()),
        Stage::Shown(id) => id,
        Stage::Missing => panic!("nothing to show"),
    };
    *stage = Stage::Shown(id);
    id
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::texture::{Format, Texture};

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

    /// 하늘빛을 받을 면이 바깥에만 있고, 지붕과 옆면과 대차에 빠짐없이 있다.
    #[test]
    fn only_the_outside_lies_under_the_sky() {
        let codes = ["K1", "K2", "K3", "K4", "K5", "K6", "K7", "K8", "K9", "Ka", "Kb", "Kc", "Kd", "Ke", "KeX", "Kf", "Kg", "Kh", "Ki", "Kj", "Kk", "Kl", "Km", "Kn", "Ko", "Kp"];
        for code in codes {
            let spec = get_train_spec(code, None);
            let f = &spec;
            for (role, detailed) in [(Role::Lead, true), (Role::Lead, false), (Role::Coach, true), (Role::Rear, false)] {
                let what = format!("{code} {role:?} {detailed}");
                let g = car_space(f, role != Role::Coach);
                let made = build_coach(f, role, detailed, false);
                let (mut roof, mut side, mut low) = (false, false, false);
                for v in made.body.vertices.iter().filter(|v| v.outside()) {
                    let [x, y, z] = v.position.map(f64::from);
                    assert!(v.finish[2] <= 4, "{what}: 빛나는 면 {:?}", v.finish);
                    // 앞머리와 차 끝을 뺀 객실의 안쪽.
                    let room = x.abs() < g.half - 0.05 && y > f.floor + 0.05 && y < g.eave - 0.05;
                    let within = z > g.cab_back.max(g.shoulder) + 1.2 && z < g.back - 1.2;
                    assert!(!(room && within), "{what}: 객실 안 [{x:.3}, {y:.3}, {z:.3}]");
                    roof |= y > f.height - 0.1;
                    side |= (x.abs() - g.half).abs() < 0.02 && y > f.floor + 0.3;
                    low |= y < f.floor - 0.4;
                }
                assert!(roof && side && low, "{what}: 지붕 {roof}, 옆면 {side}, 밑 {low}");
                let (list, first) = made.body.parted();
                assert!(first > 0 && first < list.len(), "{what}");
                for part in [&made.glass, &made.atlas, &made.screen] {
                    assert_eq!(part.parted().1, part.indices.len(), "{what}: 유리와 글자");
                }
            }
            if f.wire != 0. {
                let made = collector(f).body;
                assert!(made.parted().1 * 10 < made.indices.len(), "{code} 집전 장치");
            }
        }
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
            self.models[id.0 as usize].draws[draw].visible = visible;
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
    #[test]
    fn traffic_gear_changes_without_replacing_windows_doors_or_lamps() {
        // 다른 차가 모두 시야에 든 경우. 정점·인덱스만 같은 모양을 한 번씩 세고,
        // 삼각형·그리기는 보이는 차마다 센다. 실제 렌더 패스 수와 기기 메모리는 별도다.
        fn cost(stage: &Stage, keep: impl Fn(usize, &Draw) -> bool) -> [usize; 3] {
            let mut seen = std::collections::HashSet::new();
            let mut out = [0; 3];
            for (i, draw) in stage.models[0].draws.iter().enumerate() {
                if !keep(i, draw) {
                    continue;
                }
                let Shape::Coach(g) = &draw.shape else { unreachable!() };
                out[0] += g.indices.len() / 3 * draw.instances.len().max(1);
                out[1] += 1;
                if seen.insert(Arc::as_ptr(g)) {
                    out[2] += std::mem::size_of_val(g.vertices.as_slice()) + std::mem::size_of_val(g.indices.as_slice());
                }
            }
            out
        }
        // 38계통의 기본 편성과 공항철도 직통을 한 편성씩 만든다.
        let codes = [
            "K1", "K1S", "K1D", "K1G", "K2", "K2S", "K2D", "K3", "K4", "K5", "K5M", "K6", "K7", "K8", "K9", "K9X", "Ka", "Kb", "Ke", "Kc", "KcS",
            "KcN", "KcD", "Kd", "Kf", "KfG", "Kg", "Kh", "Ki", "Kj", "KjD", "Kp", "Kk", "Kl", "Km", "Kn", "Ko", "KoS", "KeX",
        ];
        for code in codes {
            let (kit, mut stage) = (Surfaces::default(), Stage::default());
            let mut train = make_train(&kit, "gear", code, get_train_spec(code, None), &blank(), true);
            let cars = train.cars();
            let bounds = train.bodies();
            assert_eq!(bounds.len(), cars);
            assert_eq!(train.other_gear.len(), cars);
            for i in [0, cars - 1] {
                let old = build_coach(&train.spec, role(&train.spec, i), false, true);
                assert_eq!(bounds[i].1, Shape::Coach(Arc::new(old.body)).bounding_box());
            }
            train.show(&mut stage);
            train.set_lamps(false, true);
            train.update(&kit, &mut stage, 0., 0., 0.625, 0., 0.);
            let common = cost(&stage, |i, _| !train.other_gear.iter().any(|g| g.simple.contains(&i) || g.detailed.contains(&i)));
            let stored = cost(&stage, |_, _| true)[2];
            let off = cost(&stage, |_, d| d.visible);
            let mut extra_triangles = 0;
            let triangles = |stage: &Stage, range: Range<usize>| {
                stage.models[0].draws[range]
                    .iter()
                    .map(|d| match &d.shape {
                        Shape::Coach(g) => g.indices.len() / 3,
                        _ => unreachable!(),
                    })
                    .sum::<usize>()
            };
            for (i, gear) in train.other_gear.iter().enumerate() {
                let body = &stage.models[0].draws[train.bodies[i].clone()];
                assert!(body.iter().any(|d| d.material == train.coatings.keys[1]));
                assert!(body.iter().any(|d| matches!(&d.shape, Shape::Coach(g) if g.vertices.iter().any(|v| v.slide != [0; 2]))));
                let simple = triangles(&stage, gear.simple.clone());
                let detailed = triangles(&stage, gear.detailed.clone());
                assert!(detailed > simple && simple > 0, "{code} {i} {simple} {detailed}");
                extra_triangles += detailed - simple;
                for (list, visible) in [(&gear.simple, true), (&gear.detailed, false)] {
                    let parts = &stage.models[0].draws[list.clone()];
                    assert!(parts.iter().all(|d| d.visible == visible && d.node == body[0].node));
                }
            }
            for (distance, enabled, near) in [
                (600., true, false),
                (100., true, true),
                (107., true, true),
                (108., true, false),
                (2., true, true),
                (2., false, false),
                (400., false, false),
                (0., false, false),
            ] {
                for i in [0, cars - 1] {
                    train.set_other_detail(&mut stage, i, distance, enabled);
                }
                let draws = &stage.models[0].draws;
                for (i, gear) in train.other_gear.iter().enumerate() {
                    let detailed = near && (i == 0 || i == cars - 1);
                    assert!(draws[train.bodies[i].clone()].iter().all(|d| d.visible));
                    assert!(draws[gear.simple.clone()].iter().all(|d| d.visible != detailed));
                    assert!(draws[gear.detailed.clone()].iter().all(|d| d.visible == detailed));
                }
                assert_eq!(train.coatings.state.doors, [0.625, 0.]);
                assert_eq!(train.coatings.state.headlamps, [0., 1.]);
            }
            assert_eq!(off, cost(&stage, |_, d| d.visible));
            // 직선에서 같은 높이로 정면 접근. 100 m는 첫 차만, 0 m는 선두에 눈이 닿은 순간이다.
            let length = train.spec.length;
            let [at100, at0, all] = [100., 0., -0.5 * length * cars as f64].map(|front| {
                for i in 0..cars {
                    let distance = if front >= 0. { front + i as f64 * length } else { (front + (i as f64 + 0.5) * length).abs() - length * 0.5 };
                    train.set_other_detail(&mut stage, i, distance, true);
                }
                cost(&stage, |_, d| d.visible)
            });
            assert!(common[0] < off[0] && off[0] < at100[0] && at100[0] <= at0[0] && at0[0] <= all[0], "{code}");
            assert_eq!(off[0] + extra_triangles, all[0], "{code}");
            assert!(stored > off[2] && stored > all[2]);
            println!("traffic-gear {code} {cars} common={common:?} off={off:?} at100={at100:?} at0={at0:?} all={all:?} stored={stored}");
        }
    }
    #[test]
    fn both_the_player_and_the_opposing_train_follow_the_height_profile() {
        for (code, distant) in [("K1G", false), ("KoS", true)] {
            let (kit, mut stage) = (Surfaces::default(), Stage::default());
            let mut train = make_train(&kit, "wire", code, get_train_spec(code, None), &blank(), distant);
            train.show(&mut stage);
            let super::Stage::Shown(id) = train.shells else { panic!() };
            assert!(!train.pickups.is_empty());
            for (car, [_, _, head], _) in train.pickups.clone() {
                let world = *Matrix4::new().make_translation(0., 2., car as f64 * 20.);
                train.place(&mut stage, car, world);
                for wire in [4.60, 4.75, 4.91, 5.08, 4.60] {
                    train.touch(&mut stage, car, wire);
                    let model = &stage.models[id.0 as usize];
                    assert_eq!(model.world(car + 1), world);
                    let top = model.draws.iter().filter(|d| d.node == head).map(|d| {
                        let mut bounds = d.shape.bounding_box();
                        bounds.apply_matrix4(model.world(head));
                        bounds.max.y
                    }).fold(f64::NEG_INFINITY, f64::max);
                    assert!((top - 2. - wire).abs() < 1e-5, "{code} {car} {wire} {top}");
                }
            }
        }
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
