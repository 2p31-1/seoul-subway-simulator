use super::cast::HEADS;
use super::portrait::LAYERS;
use super::rig::BONES;
use super::wardrobe::Piece;
use super::*;
use crate::course::Course;
use crate::geom::{Euler, Order, Quaternion};
use crate::lines::Journey;
use crate::model::{Draw, Instance, Model, Part, Shape};
use crate::scene::boarding::{Doorway, Phase};
use crate::scene::platform_access::{PlatformExit, set_platform_exits};
use crate::seoul::network::{Database, departure};
use std::sync::Arc;

/// Where a joint of somebody shown is, in the space of the cast.
fn joint(i: &Instance, row: &[[f32; 4]], bone: usize) -> V3 {
    let rest = rig::REST[bone];
    let own = [0, 1, 2].map(|k| {
        let r = row[bone * 3 + k].map(f64::from);
        r[0] * rest[0] + r[1] * rest[1] + r[2] * rest[2] + r[3]
    });
    let c = i.columns.map(|c| c.map(f64::from));
    [0, 1, 2].map(|k| c[0][k] * own[0] + c[1][k] * own[1] + c[2][k] * own[2] + c[3][k])
}
type Seen = (String, V3, [V3; 2]);
/// Everybody shown: how they look, where their hips are and their ankles.
fn everybody(cast: &Cast) -> Vec<Seen> {
    let mut out: Vec<(String, Vec<Piece>, V3, [V3; 2])> = vec![];
    let base = cast.base().elements;
    for (piece, i, row) in cast.worn() {
        let place = |bone| rig::add(joint(i, row, bone), [base[12], base[13], base[14]]);
        // The bag on a lap has bones of its own.
        if matches!(piece, Piece::Bag(_) | Piece::Load(_)) {
            continue;
        }
        let paint = format!("{:?}", &row[BONES * 3..]);
        match out.iter_mut().find(|o| o.0 == paint && o.2 == place(0)) {
            Some(o) => o.1.push(piece),
            None => out.push((paint, vec![piece], place(0), [place(rig::leg(0, rig::FOOT)), place(rig::leg(1, rig::FOOT))])),
        }
    }
    out.into_iter().map(|(paint, pieces, hips, feet)| (format!("{pieces:?}{paint}"), hips, feet)).collect()
}
struct Ride {
    course: Arc<Course>,
    station: usize,
    car: usize,
    people: Passengers,
}
impl Ride {
    /// One frame of a train `offset` metres past its mark, in a phase for
    /// `stage` seconds, `after` seconds from the start of the stop.
    fn step(&mut self, phase: Phase, offset: f64, stage: f64, after: f64, unloading: f64) {
        let c = &self.course;
        let spec = &c.line.train;
        let position = c.stations[self.station].berth + offset;
        let cars: Vec<Carriage> = (0..spec.count as usize)
            .map(|i| {
                let p = c.coach(position + c.half_train - spec.length * (i as f64 + 0.5));
                let turn = *Quaternion::default().set_from_euler(Euler { x: p.pitch, y: p.yaw, z: p.roll, order: Order::YXZ });
                Carriage { world: *Matrix4::new().compose(v3(p.x, p.y, p.z), turn, v3(1., 1., 1.)), yaw: p.yaw }
            })
            .collect();
        let eye = *v3(spec.width / 2. - 0.6, spec.floor + 1.2, 0.3).apply_matrix4(cars[self.car].world);
        let coaches = Coaches { cars: &cars, doors: &spec.doors, width: spec.width, floor: spec.floor, length: spec.length, power: 1., fittings: None };
        let doorway = Doorway {
            elapsed: 200. + after,
            stage,
            phase,
            doors: if matches!(phase, Phase::Open | Phase::End) { 1. } else { 0. },
            speed: 0.,
            position,
            current: self.station,
            last: c.stations.len() - 1,
        };
        let motion = Motion { doorway, target: self.station, course: c, clock: 8.5 * 3600. + after };
        self.people.update(&coaches, &motion, self.car, eye, true, unloading);
    }
}
/// 급행이 지나는 역에서 승강장 앞에 완행 선로가 있으면, 기다리는 사람은 그 선로 너머에 선다.
#[test]
fn people_wait_beyond_the_road_of_the_locals() {
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    for dir in [1., -1.] {
        let beyond = |key: &str| -> Vec<String> {
            let count = crate::seoul::network::seoul_network(&db).iter().find(|l| l.code == key).unwrap().stops.len();
            let (plan, tracks): (Journey, _) = departure(&db, key, if dir > 0. { 0 } else { count - 1 }, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let far = |st: &&crate::course::Platform| {
                let x = crate::scene::way::platform_road(&c, st, st.d) * st.side;
                assert!(x == 0. || (3.5..5.).contains(&x), "{key} {dir} {}: {x:.2}", st.stop.name);
                x != 0.
            };
            c.stations.iter().filter(far).map(|st| st.stop.name.clone()).collect()
        };
        assert_eq!(beyond("K9"), [""; 0]);
        let express = beyond("K9X");
        println!("K9X {dir}: {express:?}");
        assert!(["샛강", "사평", "송파나루"].iter().all(|n| express.iter().any(|e| e == n)), "{express:?}");
        assert!(["가양", "여의도", "노량진"].iter().all(|n| express.iter().all(|e| e != n)), "{express:?}");
    }
}
/// In the middle of a line and at its end, nobody is there twice, and those on
/// foot move without a jump.
#[test]
#[ignore = "walks everybody of many stations"]
fn nobody_is_there_twice_or_jumps() {
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let (mut met, mut fastest) = (0, 0f64);
    for (key, at, car, exits) in [
        ("K1", 12, 3, true), ("K2", 4, 0, true), ("K3", 7, 4, true), ("K4", 15, 2, false), ("K5", 20, 1, true), ("K7", 30, 5, true),
        ("K9", 11, 5, true), ("Kc", 14, 6, false), ("Kd", 20, 5, true), ("Ki", 8, 3, false), ("Kj", 4, 1, false), ("K5", usize::MAX, 3, true),
        ("K7", usize::MAX, 7, true),
    ] {
        let (plan, tracks): (Journey, _) = departure(&db, key, 0, 1., None, None);
        let c = Arc::new(Course::new(&plan.line, 1., &tracks));
        let end = at == usize::MAX;
        let station = at.min(c.stations.len() - 1);
        let st = &c.stations[station];
        if exits {
            let (x, floor) = (st.side * (st.edge + 3.1), c.line.train.floor - 0.026);
            let way = |k: f64| PlatformExit { d: st.d + k * 41., x, y: floor, end_d: st.d + k * 55., end_x: x, end_y: floor - 6., width: 2.4, steps: 38. };
            set_platform_exits(&c, st, vec![way(-1.), way(1.)]);
        }
        let car = car.min(c.line.train.count as usize - 1);
        let mut ride = Ride { course: c.clone(), station, car, people: Passengers::default() };
        let mut last: HashMap<String, Seen> = HashMap::new();
        for i in 0..60 * 14 {
            let t = i as f64 / 60.;
            if end { ride.step(Phase::End, 0.31, 0., 0., t) } else { ride.step(Phase::Open, 0.31, t, t, 0.) }
            let (aboard, afoot) = (everybody(&ride.people.aboard), everybody(&ride.people.afoot));
            met += aboard.len() + afoot.len();
            let mut looks: Vec<&str> = aboard.iter().chain(&afoot).map(|p| &*p.0).collect();
            looks.sort();
            if let Some(w) = looks.windows(2).find(|w| w[0] == w[1]) {
                let at = |cast: &Vec<Seen>| cast.iter().filter(|p| p.0 == w[0]).map(|p| p.1).collect::<Vec<_>>();
                panic!("twins on {key} {station} {t:.2}: aboard {:?}, afoot {:?}", at(&aboard), at(&afoot));
            }
            let now: HashMap<String, Seen> = afoot.into_iter().map(|p| (p.0.clone(), p)).collect();
            for (who, p) in &now {
                if let Some(old) = last.get(who) {
                    let speed = rig::length(rig::sub(p.1, old.1)) * 60.;
                    fastest = fastest.max(speed);
                    // Short people start up a stair with a small jerk.
                    assert!(speed < 4.5, "{key} {station} {t:.2}: {speed:.2} m/s from {:?} to {:?}", old.1, p.1);
                }
            }
            last = now;
        }
    }
    println!("{met} people, fastest {fastest:.2} m/s");
    assert!(met > 5000);
}
/// Everybody in a car is lit by its lamps alone, whatever they are made of, and
/// nobody on the platform is.
#[test]
fn the_lamps_of_the_car_light_all_of_everybody_in_it() {
    let kit = Surfaces::open();
    Passengers::set_material(&kit);
    for slot in 0..HEADS + portrait::heads().len() * LAYERS.len() {
        for coat in cast::Slot::coats(slot) {
            let program = kit.material(coat.material).program.expect("riders have a shader of their own");
            // `rider.rs` of the renderer tests that these four read the lamps.
            assert!(["rider", "rider-skin", "rider-eye", "rider-hair"].contains(&program.0), "{:?}", program.0);
        }
    }
    let world = |x: f64, z: f64, yaw: f64| {
        let mut world = *Matrix4::new().make_rotation_y(yaw);
        (world.elements[12], world.elements[14]) = (x, z);
        Carriage { world, yaw }
    };
    let cars = [world(40., -20., 0.2), world(41., 0., 0.3)];
    let coaches = Coaches { cars: &cars, doors: &[], width: 2.8, floor: 1.1, length: 19.5, power: 0.4, fittings: None };
    let at = |car: usize, x: f64| coaches.lamps(cars[car].to_world(x, 1.1, 3.), 1.);
    for car in 0..2 {
        let sat = at(car, -1.);
        assert!(sat.inside == 1. && (sat.x + 1.).abs() < 1e-9 && (sat.yaw - 1. + cars[car].yaw).abs() < 1e-9 && sat.power == 0.4);
    }
    let through: Vec<f64> = (0..12).map(|i| at(1, 1. + 0.07 * f64::from(i)).inside).collect();
    assert!(through.is_sorted_by(|a, b| a >= b) && through.windows(2).all(|w| w[0] - w[1] < 0.15), "{through:?}");
    assert_eq!(at(1, 1.8), Lamps::default());
    // Upstairs, over the train.
    assert_eq!(coaches.lamps(cars[1].to_world(0., 6., 0.), 0.), Lamps::default());
}
#[test]
fn the_next_car_shows_through_its_end() {
    // From a seat across from the way through.
    let eye = [1., 2.3, 3.];
    let seen = |x: f64, z: f64| through_the_end(eye, [x, 1.1, z], 19.5);
    assert!(seen(0., 12.) && seen(-1.16, 12.) && seen(-1.16, 28.) && seen(0.2, -17.));
    // Behind the wall on the same side.
    assert!(!seen(1.16, 28.) && !seen(3.4, 20.));
    // The one behind on a bend: its people go with it.
    let car = |x: f64, z: f64, yaw: f64| {
        let mut world = *Matrix4::new().make_rotation_y(yaw);
        world.elements[12] = x;
        world.elements[14] = z;
        Carriage { world, yaw }
    };
    let cars = [car(40., -20., 0.2), car(41., 0., 0.3), car(43., 20., 0.4)];
    let all = Neighbour::all(&cars, 1);
    assert_eq!(all.iter().map(|n| n.coach).collect::<Vec<_>>(), [0, 1, 2]);
    assert_eq!(Neighbour::all(&cars, 2).len(), 2);
    let own = *v3(1., 1.1, -4.).apply_matrix4(all[2].across);
    let there = cars[1].to_world(own.x, own.y, own.z);
    assert!(rig::length(rig::sub(there, cars[2].to_world(1., 1.1, -4.))) < 1e-9);
    assert!((all[2].yaw - 0.1).abs() < 1e-12);
}
/// Checks that a name always stands for the same place.
#[derive(Default)]
struct Roll {
    screen: Screen,
    names: HashMap<(u64, usize), Vec<u64>>,
    /// Where each name stood the last time.
    places: HashMap<(u64, usize, u64), [[f32; 3]; 4]>,
    known: usize,
}
impl SceneSink for Roll {
    fn insert(&mut self, model: Model) -> ModelId {
        self.screen.insert(model)
    }
    fn remove(&mut self, id: ModelId) {
        self.screen.remove(id);
    }
    fn set_transform(&mut self, _: ModelId, _: usize, _: &Matrix4) {}
    fn set_node_visible(&mut self, _: ModelId, _: usize, _: bool) {}
    fn set_draw_visible(&mut self, _: ModelId, _: usize, _: bool) {}
    fn follows(&self) -> bool {
        true
    }
    fn name_instances(&mut self, id: ModelId, draw: usize, who: &[u64]) {
        self.names.insert((id.0, draw), who.to_vec());
    }
    fn write_instances(&mut self, id: ModelId, draw: usize, first: usize, instances: &[Instance]) {
        // The shades on the ground have no names.
        let Some(names) = self.names.remove(&(id.0, draw)) else { return };
        assert_eq!((first, names.len()), (0, instances.len()));
        for (name, i) in names.into_iter().zip(instances) {
            if let Some(old) = self.places.insert((id.0, draw, name), i.columns) {
                assert_eq!(old, i.columns, "somebody else's place");
                self.known += 1;
            }
        }
    }
    fn set_instance_count(&mut self, _: ModelId, _: usize, _: usize) {}
    fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {}
    fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {}
}
/// Whoever stays keeps the name when others come before them.
#[test]
fn names_stay_with_people() {
    let (mut roll, mut cast) = (Roll::default(), Cast::new(false));
    for skipped in [None, Some(2), Some(0)] {
        roll.known = 0;
        cast.begin(Matrix4::new());
        for who in (0..12).filter(|who| Some(*who) != skipped) {
            let l = look(who, false);
            cast.add(&l, &act::standing(&l, 0., 0.), [who as f64, 1., 2.], 0.3, 3., false, Lamps::default());
        }
        cast.sync(&mut roll);
        assert_eq!(roll.known > 0, skipped.is_some());
    }
}
/// Old meshes of whole people, still made for others to look at.
#[test]
fn whole_figures_are_whole() {
    assert!((0..10).all(|id| !commuter::commuter(id, false).vertices.is_empty()));
}

/// Keeps what reaches the renderer.
#[derive(Default)]
struct Screen {
    /// The draws of each model with how many instances they show.
    models: Vec<Option<Vec<(Draw, usize)>>>,
    /// What each draw shows and what casts its shadow.
    parts: HashMap<(u64, usize), [Vec<Part>; 2]>,
}
impl Screen {
    fn draw(&mut self, id: ModelId, draw: usize) -> &mut (Draw, usize) {
        &mut self.models[id.0 as usize].as_mut().unwrap()[draw]
    }
}
impl SceneSink for Screen {
    fn insert(&mut self, model: Model) -> ModelId {
        self.models.push(Some(model.draws.into_iter().map(|d| (d, 0)).collect()));
        ModelId(self.models.len() as u64 - 1)
    }
    fn remove(&mut self, id: ModelId) {
        self.models[id.0 as usize].take().expect("removed twice");
    }
    fn set_transform(&mut self, _: ModelId, node: usize, _: &Matrix4) {
        assert_eq!(node, 1);
    }
    fn set_node_visible(&mut self, _: ModelId, _: usize, _: bool) {}
    fn set_draw_visible(&mut self, _: ModelId, _: usize, _: bool) {}
    fn write_instances(&mut self, id: ModelId, draw: usize, first: usize, instances: &[Instance]) {
        self.draw(id, draw).0.instances[first..first + instances.len()].copy_from_slice(instances);
    }
    fn set_instance_count(&mut self, id: ModelId, draw: usize, count: usize) {
        self.draw(id, draw).1 = count;
    }
    fn write_morph_weights(&mut self, id: ModelId, draw: usize, weights: &[f32]) {
        self.draw(id, draw).0.morph_weights[..weights.len()].copy_from_slice(weights);
    }
    fn write_poses(&mut self, id: ModelId, draw: usize, poses: &[[f32; 4]]) {
        self.draw(id, draw).0.poses[..poses.len()].copy_from_slice(poses);
    }
    fn set_parts(&mut self, id: ModelId, draw: usize, seen: &[Part], thrown: &[Part]) {
        self.parts.insert((id.0, draw), [seen.to_vec(), thrown.to_vec()]);
    }
    fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {
        unreachable!("riders have no textures");
    }
}
#[test]
fn the_renderer_follows_the_crowd() {
    let mut screen = Screen::default();
    let mut cast = Cast::new(true);
    cast.sync(&mut screen);
    assert!(screen.models.is_empty());
    let shown = |s: &Screen| s.models.iter().flatten().filter(|m| !m[0].0.poses.is_empty()).map(|m| m[0].1).sum::<usize>();
    // Across every distance.
    let far = |who: u32| 0.6 * 1.08f64.powi(who as i32);
    // One, then many of them: the draws make room.
    for n in [1, 60, 7, 0] {
        cast.begin(Matrix4::new());
        for who in 0..n {
            let l = look(who, false);
            cast.add(&l, &act::standing(&l, 0., 0.), [who as f64, 1., 2.], 0.3, far(who), false, Lamps::default());
        }
        cast.sync(&mut screen);
        cast.place(&mut screen);
        assert_eq!(cast.count(), n as usize);
        // Heads up close come in layers beside the pieces.
        let heads = (0..n).filter(|who| look(*who, false).portrait.is_some()).count();
        assert!(n < 60 || heads > 30);
        // A hat is made for one head, which stays under it at every distance.
        let hat = |who: u32| look(who, false).hat.is_some();
        let layers = |who: u32| if far(who) < 4.6 { LAYERS.len() } else if far(who) < 32. || hat(who) { LAYERS.len() - 1 } else { 0 };
        let layers = (0..n).filter(|who| look(*who, false).portrait.is_some()).map(layers).sum::<usize>();
        assert_eq!(shown(&screen), cast.worn().len() + layers);
        // Each instance is part of its draw exactly once, but where hair is
        // too far away for its soft edges, and nobody far casts a shadow.
        for (id, m) in screen.models.iter().enumerate().filter_map(|(id, m)| Some((id, m.as_ref()?))).filter(|(_, m)| !m[0].0.poses.is_empty()) {
            for (k, (d, count)) in m.iter().enumerate().filter(|(_, (_, count))| *count > 0) {
                let Shape::Standard(shape) = &d.shape else { unreachable!() };
                for (thrown, parts) in screen.parts[&(id as u64, k)].iter().enumerate() {
                    let mut at = 0;
                    for p in parts {
                        assert!(p.instances[0] >= at && p.instances[0] < p.instances[1] && p.indices[1] <= 3 * shape.triangles() as u32);
                        at = p.instances[1];
                    }
                    assert!(at as usize <= *count && (k > 0 || thrown > 0 || at as usize == *count), "{:?}", d.material);
                }
            }
        }
        for (d, count) in screen.models.iter().flatten().flatten() {
            // The shade on the floor has no bones.
            assert!(*count <= d.instances.len() && (d.poses.is_empty() || d.poses.len() == d.instances.len() * rig::ROW));
        }
    }
    cast.dispose(&mut screen);
    assert!(screen.models.iter().all(Option::is_none));
}

/// The renderer takes the meshes, and they are not kept. Asked for again they are the same.
#[test]
fn the_meshes_come_back_as_they_were() {
    Cast::prepare();
    let first = Cast::taken();
    let again = Cast::taken();
    assert_eq!(first.len(), 2 + LAYERS.len());
    for ((a, told), (b, _)) in first.iter().zip(&again) {
        assert!(!a.vertices.is_empty() && a.later.is_none() && a.indices.len() == 3 * told);
        assert!(a == b);
    }
}
/// Time this thread has spent computing, which a busy machine hardly changes.
#[cfg(target_os = "macos")]
fn busy() -> std::time::Duration {
    unsafe extern "C" {
        fn clock_gettime_nsec_np(clock: u32) -> u64;
    }
    const THREAD_CPUTIME: u32 = 16;
    std::time::Duration::from_nanos(unsafe { clock_gettime_nsec_np(THREAD_CPUTIME) })
}
/// Timings: `cargo test --release speed -- --ignored --nocapture`.
#[cfg(target_os = "macos")]
#[test]
#[ignore = "measures time"]
fn speed() {
    let start = busy();
    Cast::prepare();
    println!("every piece: {:?}", busy() - start);
    let mut cast = Cast::new(true);
    let looks: Vec<Look> = (0..120).map(|i| look(i, false)).collect();
    let start = busy();
    for i in 0..1000 {
        cast.begin(Matrix4::new());
        for (k, l) in looks.iter().enumerate() {
            let marks = Marks::Endless { step: step(l) };
            let w = walk(&l.build, i as f64 * 0.1, &marks, &|d| Spot { at: [k as f64, 0., d], yaw: 0. });
            cast.add(l, &strolling(l, &w, i as f64), w.body.at, 0., 5., false, Lamps::default());
        }
    }
    println!("120 walkers: {:?}", (busy() - start) / 1000);
}
/// 옆 열차의 사람은 가까운 차에만 있고, 모두 제 차 안에 있으며, 열차가 멀어지거나 끄면 사라진다.
#[test]
fn strangers_ride_inside_the_cars_near_by() {
    use super::others::{Sight, Strangers};
    use crate::train::fleet::get_train_spec;
    for code in ["K1", "K3", "K5", "K8", "K9", "Ke", "Kg", "Kj", "Kk"] {
        let spec = get_train_spec(code, None);
        let mut screen = Screen::default();
        let mut people = Strangers::new(code, [1, 2, 3], 0.6);
        // 곧은 선로에 선 열차. 앞은 -z다.
        let train = |ahead: f64| -> Vec<(usize, Carriage)> {
            (0..spec.count as usize).map(|i| (i, Carriage { world: *Matrix4::new().make_translation(0., 0., i as f64 * spec.length - ahead), yaw: 0. })).collect()
        };
        let sight = |now: f64, x: f64, enabled: bool| Sight { eye: v3(x, 2.5, 0.), fov: 65., now, enabled };
        people.update(&spec, &train(0.), 0., &sight(0., 5., true), &mut screen);
        let all: Vec<V3> = people.places().collect();
        println!("{code}: {}명", all.len());
        assert!(all.len() > 12, "{code}: {}명", all.len());
        for p in &all {
            assert!(p[0].abs() < spec.width / 2., "{code}: 옆으로 {:.2} m", p[0]);
            assert!(p[2] > -spec.length / 2. && p[2] < spec.length * 2.5, "{code}: 앞뒤로 {:.2} m", p[2]);
        }
        // 0.2초 안에는 자세를 새로 잡지 않고 차와 함께 옮긴다.
        let models = screen.models.len();
        people.update(&spec, &train(2.), 20., &sight(0.1, 5., true), &mut screen);
        assert_eq!(people.places().collect::<Vec<_>>(), all);
        assert_eq!(screen.models.len(), models);
        people.update(&spec, &train(4.), 20., &sight(0.4, 200., true), &mut screen);
        assert_eq!(people.places().count(), 0, "{code}: 멀리 있음");
        people.update(&spec, &train(0.), 0., &sight(1., 5., true), &mut screen);
        assert!(people.places().count() > 12);
        people.update(&spec, &train(0.), 0., &sight(2., 5., false), &mut screen);
        assert_eq!(people.places().count(), 0, "{code}: 끔");
        people.dispose(&mut screen);
        assert!(screen.models.iter().all(Option::is_none), "{code}");
    }
}
