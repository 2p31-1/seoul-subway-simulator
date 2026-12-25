use super::portrait::LAYERS;
use super::rig::BONES;
use super::wardrobe::Piece;
use super::*;
use crate::model::{Draw, Instance, Model, Part, Shape};
use crate::oracle::{Value, course};
use crate::scene::boarding::{Doorway, tests as boarding};
use crate::scene::platform_access::set_platform_exits;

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
    course: std::sync::Arc<crate::course::Course>,
    car: usize,
    people: Passengers,
}
impl Ride {
    fn new(input: &Value) -> Self {
        let c = course(input);
        let st = &c.stations[input["station"].num() as usize];
        set_platform_exits(&c, st, input["exits"].list().iter().map(boarding::exit).collect());
        Self { car: input["car"].num() as usize, people: Passengers::default(), course: c }
    }
    /// One frame, `after` seconds on in the same phase.
    fn step(&mut self, f: &Value, after: f64, unloading: f64) {
        let at = |name: &str| f[name].num();
        let cars: Vec<Carriage> = f["worlds"]
            .list()
            .iter()
            .map(|w| {
                let w = w.nums();
                Carriage { world: Matrix4 { elements: w[..16].try_into().unwrap() }, yaw: w[16] }
            })
            .collect();
        let c = &self.course;
        let spec = &c.line.train;
        let coaches =
            Coaches { cars: &cars, doors: &spec.doors, width: spec.width, floor: spec.floor, length: spec.length };
        let doorway = Doorway {
            elapsed: at("elapsed") + after,
            stage: at("stage") + after,
            phase: boarding::phase(&f["phase"]),
            doors: at("doors"),
            speed: at("speed"),
            position: at("position"),
            current: at("current") as usize,
            last: c.stations.len() - 1,
        };
        let motion = Motion { doorway, target: at("target") as usize, course: c, clock: at("clock") + after };
        self.people.update(&coaches, &motion, self.car, f["eye"].vec3(), f["enabled"].bool(), unloading);
    }
}
/// Everyone on a seat or beside a door of the car is there as on the web,
/// nobody twice, and those on foot move without a jump.
#[test]
#[ignore = "compares with the web"]
fn the_same_people_and_nobody_twice() {
    let cases = crate::oracle::web("scene/passengers");
    let (mut met, mut fastest) = (0, 0f64);
    for (case, value) in cases.entries().iter().filter(|c| c.0 != "models" && c.0 != "material") {
        let (input, output) = (&value["input"], &value["output"]);
        let mut ride = Ride::new(input);
        let frames = input["frames"].list();
        for (n, (f, web)) in frames.iter().zip(output.list()).enumerate() {
            ride.step(f, 0., f["unloading"].num());
            let count = web.list().iter().filter(|g| g[0].num() >= 10.).map(|g| g[1].nums().len() / 12).sum::<usize>();
            let (aboard, afoot) = (everybody(&ride.people.aboard), everybody(&ride.people.afoot));
            // Those in the cars at its ends come on top.
            assert!(aboard.len() >= count, "{case} {n}");
            assert_eq!(ride.people.aboard.count(), aboard.len());
            met += count + afoot.len();
            let mut looks: Vec<&str> = aboard.iter().chain(&afoot).map(|p| &*p.0).collect();
            looks.sort();
            if let Some(w) = looks.windows(2).find(|w| w[0] == w[1]) {
                let at = |cast: &Vec<Seen>| cast.iter().filter(|p| p.0 == w[0]).map(|p| p.1).collect::<Vec<_>>();
                panic!("twins on {case} {n}: aboard {:?}, afoot {:?}", at(&aboard), at(&afoot));
            }
        }
        // The exchange at the doors again, at 60 frames a second.
        let mut ride = Ride::new(input);
        let out = |f: &&Value| matches!(f["phase"].text(), "open" | "end");
        let first = frames.iter().find(out).unwrap();
        let end = first["phase"].text() == "end";
        let mut last: HashMap<String, Seen> = HashMap::new();
        for i in 0..60 * 14 {
            let t = i as f64 / 60.;
            if end { ride.step(first, 0., t) } else { ride.step(first, t, 0.) }
            let now: HashMap<String, Seen> = everybody(&ride.people.afoot).into_iter().map(|p| (p.0.clone(), p)).collect();
            for (who, p) in &now {
                if let Some(old) = last.get(who) {
                    let speed = rig::length(rig::sub(p.1, old.1)) * 60.;
                    fastest = fastest.max(speed);
                    // Short people start up a stair with a small jerk.
                    assert!(speed < 4.5, "{case} {t:.2}: {speed:.2} m/s from {:?} to {:?}", old.1, p.1);
                }
            }
            last = now;
        }
    }
    println!("{met} people, fastest {fastest:.2} m/s");
    assert!(met > 5000);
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
    let shown = |s: &Screen| s.models.iter().flatten().map(|m| m[0].1).sum::<usize>();
    // Across every distance.
    let far = |who: u32| 0.6 * 1.08f64.powi(who as i32);
    // One, then many of them: the draws make room.
    for n in [1, 60, 7, 0] {
        cast.begin(Matrix4::new());
        for who in 0..n {
            let l = look(who, false);
            cast.add(&l, &act::standing(&l, 0., 0.), [who as f64, 1., 2.], 0.3, far(who), false);
        }
        cast.sync(&mut screen);
        cast.place(&mut screen);
        assert_eq!(cast.count(), n as usize);
        // Heads up close come in layers beside the pieces.
        let heads = (0..n).filter(|who| look(*who, false).portrait.is_some()).count();
        assert!(n < 60 || heads > 30);
        let layers = |who: u32| if far(who) < 4.6 { LAYERS.len() } else if far(who) < 32. { LAYERS.len() - 1 } else { 0 };
        let layers = (0..n).filter(|who| look(*who, false).portrait.is_some()).map(layers).sum::<usize>();
        assert_eq!(shown(&screen), cast.worn().len() + layers);
        // Each instance is part of its draw exactly once, but where hair is
        // too far away for its soft edges, and nobody far casts a shadow.
        for (id, m) in screen.models.iter().enumerate().filter_map(|(id, m)| Some((id, m.as_ref()?))) {
            for (k, (d, count)) in m.iter().enumerate().filter(|(_, (_, count))| *count > 0) {
                let Shape::Standard(shape) = &d.shape else { unreachable!() };
                for (thrown, parts) in screen.parts[&(id as u64, k)].iter().enumerate() {
                    let mut at = 0;
                    for p in parts {
                        assert!(p.instances[0] >= at && p.instances[0] < p.instances[1] && p.indices[1] <= shape.indices.len() as u32);
                        at = p.instances[1];
                    }
                    assert!(at as usize <= *count && (k > 0 || thrown > 0 || at as usize == *count), "{:?}", d.material);
                }
            }
        }
        for (d, count) in screen.models.iter().flatten().flatten() {
            assert!(*count <= d.instances.len() && d.poses.len() == d.instances.len() * rig::ROW);
        }
    }
    cast.dispose(&mut screen);
    assert!(screen.models.iter().all(Option::is_none));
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
            cast.add(l, &strolling(l, &w, i as f64), w.body.at, 0., 5., false);
        }
    }
    println!("120 walkers: {:?}", (busy() - start) / 1000);
}
