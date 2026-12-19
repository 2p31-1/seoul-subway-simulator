use super::*;
use crate::oracle::{Value, check, course};
use crate::scene::boarding::{Doorway, tests as boarding};
use crate::scene::platform_access::set_platform_exits;

fn models() -> Value {
    let list = [false, true].into_iter().flat_map(|sitting| (0..OUTFITS).map(move |id| commuter(id, sitting)));
    list.map(|g| Value::from([Value::from(&*g), g.sphere.unwrap().into()])).collect::<Vec<_>>().into()
}
/// The material of a kit, under the web's name.
fn material() -> Value {
    let kit = Surfaces::default();
    Passengers::set_material(&kit);
    Value::from(&Material { name: String::new(), ..(*kit.material(RIDERS)).clone() })
}
/// One call at a station: every group of riders after each step.
fn call(input: &Value) -> Value {
    let c = course(input);
    let st = &c.stations[input["station"].num() as usize];
    set_platform_exits(&c, st, input["exits"].list().iter().map(boarding::exit).collect());
    let spec = &c.line.train;
    let car = input["car"].num() as usize;
    let mut people = Passengers::default();
    let step = |f: &Value| {
        let at = |name: &str| f[name].num();
        let cars: Vec<Carriage> = f["worlds"]
            .list()
            .iter()
            .map(|w| {
                let w = w.nums();
                Carriage { world: Matrix4 { elements: w[..16].try_into().unwrap() }, yaw: w[16] }
            })
            .collect();
        let coaches =
            Coaches { cars: &cars, doors: &spec.doors, width: spec.width, floor: spec.floor, length: spec.length };
        let doorway = Doorway {
            elapsed: at("elapsed"),
            stage: at("stage"),
            phase: boarding::phase(&f["phase"]),
            doors: at("doors"),
            speed: at("speed"),
            position: at("position"),
            current: at("current") as usize,
            last: c.stations.len() - 1,
        };
        let motion = Motion { doorway, target: at("target") as usize, course: &c, clock: at("clock") };
        people.update(&coaches, &motion, car, f["eye"].vec3(), f["enabled"].bool(), at("unloading"));
        let groups = people.groups().map(|g| {
            // The web numbers its groups like this.
            let key = g.outfit + [0, 10, 24][g.place as usize];
            let columns: Vec<f32> = g.instances.iter().flat_map(|i| i.columns).flatten().collect();
            Value::from([key.into(), Value::F32(columns), Value::F32(g.weights.clone())])
        });
        Value::List(groups.collect())
    };
    Value::List(input["frames"].list().iter().map(step).collect())
}
#[test]
fn same_as_web() {
    check("scene/passengers", |case, input| match case {
        "models" => models(),
        "material" => material(),
        _ => call(input),
    });
}

/// Keeps what reaches the renderer.
#[derive(Default)]
struct Screen {
    draws: Vec<Option<(Draw, usize)>>,
}
impl SceneSink for Screen {
    fn insert(&mut self, mut model: Model) -> ModelId {
        self.draws.push(Some((model.draws.remove(0), 0)));
        ModelId(self.draws.len() as u64 - 1)
    }
    fn remove(&mut self, id: ModelId) {
        self.draws[id.0 as usize].take().expect("removed twice");
    }
    fn set_transform(&mut self, _: ModelId, node: usize, _: &Matrix4) {
        assert_eq!(node, 1);
    }
    fn set_node_visible(&mut self, _: ModelId, _: usize, _: bool) {}
    fn set_draw_visible(&mut self, _: ModelId, _: usize, _: bool) {}
    fn write_instances(&mut self, id: ModelId, draw: usize, first: usize, instances: &[Instance]) {
        assert_eq!(draw, 0);
        let room = &mut self.draws[id.0 as usize].as_mut().unwrap().0.instances;
        room[first..first + instances.len()].copy_from_slice(instances);
    }
    fn set_instance_count(&mut self, id: ModelId, _: usize, count: usize) {
        self.draws[id.0 as usize].as_mut().unwrap().1 = count;
    }
    fn write_morph_weights(&mut self, id: ModelId, _: usize, weights: &[f32]) {
        self.draws[id.0 as usize].as_mut().unwrap().0.morph_weights[..weights.len()].copy_from_slice(weights);
    }
    fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {
        unreachable!("riders have no textures");
    }
}
#[test]
fn the_renderer_follows_the_crowd() {
    let mut people = Passengers::default();
    let mut screen = Screen::default();
    let cars = [Carriage { world: Matrix4::new(), yaw: 0. }];
    let t = Coaches { cars: &cars, doors: &[-5., 0., 5.], width: 3., floor: 1.1, length: 20. };
    people.sync(&t, 0, &mut screen);
    assert!(screen.draws.is_empty());
    let rider = Rider { id: 3, height: 1. };
    let gait = Gait { stride: 0.5, lift: -0.25, sit: 0. };
    people.crowd.add(v3(0., 1., 2.), rider, Place::Walking, 0.3, gait);
    people.crowd.add(v3(0., 1., 4.), rider, Place::Seated, 0., Gait::default());
    people.crowd.0.iter_mut().for_each(|g| g.changed = true);
    people.sync(&t, 0, &mut screen);
    let shown: Vec<_> = screen.draws.iter().flatten().collect();
    assert_eq!(shown.len(), 2);
    // The one on foot came first.
    assert_eq!(people.aboard().collect::<Vec<_>>(), [ModelId(1)]);
    assert_eq!((shown[0].1, shown[0].0.instances.len()), (1, ROOM));
    assert_eq!(shown[0].0.instances[0].columns[3], [0., 1., 2.]);
    assert_eq!(shown[0].0.morph_weights[..4], [0.5, 0.25, 0., 0.]);
    assert!(shown[1].0.morph_weights.is_empty() && shown[1].0.sphere.is_some());
    for g in &mut people.crowd.0 {
        g.instances.clear();
        g.weights.clear();
        g.changed = true;
    }
    people.sync(&t, 0, &mut screen);
    assert!(screen.draws.iter().flatten().all(|d| d.1 == 0));
    people.dispose(&mut screen);
    assert!(screen.draws.iter().all(Option::is_none));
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
    let models: Vec<_> = (0..20).map(|i| commuter(i % 10, i >= 10)).collect();
    let vertices: usize = models.iter().map(|g| g.vertices.len()).sum();
    println!("20 models, {vertices} vertices: {:?}", busy() - start);
    let mut crowd = Crowd::new();
    let start = busy();
    for i in 0..1000 {
        for k in 0..120 {
            let rider = Rider { id: k % 10, height: 1. };
            crowd.add(v3(i as f64, 0., k as f64), rider, Place::Walking, k as f64, Gait::default());
        }
        crowd.0.iter_mut().for_each(|g| {
            g.instances.clear();
            g.weights.clear();
        });
    }
    println!("120 walkers: {:?}", (busy() - start) / 1000);
}
