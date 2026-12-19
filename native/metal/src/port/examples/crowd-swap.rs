//! Replace the riders and sidewalk walkers of a web scene with the ported
//! ones, as the renderer would receive them through `SceneSink`, compare
//! them bit by bit and write packets for the packet renderer:
//!
//! ```sh
//! node scripts/port/crowd-base.mjs saloon-k3 <dir>
//! cargo run --release -p seoul-port --features oracle --example crowd-swap -- <dir>/saloon-k3
//! seoul-metal --headless --mute --scene <dir>/saloon-k3.native.scn --capture native.png
//! ```
//!
//! `.bare.scn` has nobody in it, to show what the swap covers.
use seoul_port::geom::Matrix4;
use seoul_port::material::{Mat, Surfaces, mat};
use seoul_port::model::{Draw, Instance, Model, ModelId, SceneSink, Shape};
use seoul_port::oracle::{Value, course, read};
use seoul_port::scene::boarding::{Doorway, Motion, Phase};
use seoul_port::scene::passengers::{Carriage, Coaches, Passengers};
use seoul_port::scene::platform_access::{PlatformExit, set_platform_exits};
use seoul_port::scene::street_walkers::{Parade, Walker};
use seoul_port::scn::Packet;
use std::collections::HashSet;
use std::time::{Duration, Instant};

/// What a renderer holds after the calls: models, and how many instances
/// of each draw are in use.
#[derive(Default)]
struct Stage {
    models: Vec<Option<(Model, Vec<usize>)>>,
    calls: usize,
}
impl Stage {
    fn model(&mut self, id: ModelId) -> &mut (Model, Vec<usize>) {
        self.calls += 1;
        self.models[id.0 as usize].as_mut().expect("the model is gone")
    }
    /// Everything on screen, without the spare room of the buffers.
    fn shown(self) -> Vec<(ModelId, Model)> {
        let cut = |(mut m, counts): (Model, Vec<usize>)| {
            for (d, n) in m.draws.iter_mut().zip(counts) {
                let targets = d.morph_weights.len() / d.instances.len().max(1);
                d.instances.truncate(n);
                d.morph_weights.truncate(n * targets);
            }
            m.draws.retain(|d| d.visible && !d.instances.is_empty());
            m
        };
        let models = self.models.into_iter().enumerate();
        let models = models.filter_map(|(i, m)| Some((ModelId(i as u64), cut(m?))));
        models.filter(|(_, m)| !m.draws.is_empty()).collect()
    }
}
impl SceneSink for Stage {
    fn insert(&mut self, model: Model) -> ModelId {
        self.calls += 1;
        let counts = model.draws.iter().map(|d| d.instances.len()).collect();
        self.models.push(Some((model, counts)));
        ModelId(self.models.len() as u64 - 1)
    }
    fn remove(&mut self, id: ModelId) {
        self.models[id.0 as usize] = None;
    }
    fn set_transform(&mut self, id: ModelId, node: usize, local: &Matrix4) {
        self.model(id).0.nodes[node].local = *local;
    }
    fn set_node_visible(&mut self, id: ModelId, node: usize, visible: bool) {
        self.model(id).0.nodes[node].visible = visible;
    }
    fn set_draw_visible(&mut self, id: ModelId, draw: usize, visible: bool) {
        self.model(id).0.draws[draw].visible = visible;
    }
    fn write_instances(&mut self, id: ModelId, draw: usize, first: usize, instances: &[Instance]) {
        self.model(id).0.draws[draw].instances[first..first + instances.len()].copy_from_slice(instances);
    }
    fn set_instance_count(&mut self, id: ModelId, draw: usize, count: usize) {
        self.model(id).1[draw] = count;
    }
    fn write_morph_weights(&mut self, id: ModelId, draw: usize, weights: &[f32]) {
        self.model(id).0.draws[draw].morph_weights[..weights.len()].copy_from_slice(weights);
    }
    fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {
        unreachable!("people have no textures");
    }
}

fn exit(v: &Value) -> PlatformExit {
    let [d, x, y, end_d, end_x, end_y, width, steps] = v.nums().try_into().unwrap();
    PlatformExit { d, x, y, end_d, end_x, end_y, width, steps }
}
fn phase(v: &Value) -> Phase {
    match v.text() {
        "open" => Phase::Open,
        "closing" => Phase::Closing,
        "closed" => Phase::Closed,
        "driving" => Phase::Driving,
        "end" => Phase::End,
        _ => Phase::Stopped,
    }
}
fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|f| f.to_bits()).collect()
}
/// What differs between a draw of the web and a ported one.
fn difference(web: &Value, model: &Model, d: &Draw) -> Vec<&'static str> {
    let list = |name: &str| match &web[name] {
        Value::F32(v) => bits(v),
        _ => panic!("{name}"),
    };
    let Shape::Standard(g) = &d.shape else { panic!("people are no coaches") };
    let positions: Vec<f32> = g.vertices.iter().flat_map(|v| v.position).collect();
    let world: Vec<u64> = web["world"].nums().iter().map(|v| v.to_bits()).collect();
    [
        ("shape", list("position") == bits(&positions)),
        ("instances", list("instances") == bits(bytemuck::cast_slice(&d.instances))),
        ("weights", list("weights") == bits(&d.morph_weights)),
        ("world", world == model.world(d.node).elements.map(f64::to_bits)),
        ("shadows", web["cast"].bool() == d.cast_shadow && web["receive"].bool() == d.receive_shadow),
        ("order", web["order"].num() == d.order && web["layers"].num() == d.layers as f64),
    ]
    .into_iter()
    .filter_map(|(name, same)| (!same).then_some(name))
    .collect()
}

fn main() {
    let base = std::env::args().nth(1).expect("path of the pose without its extension");
    let packet = std::fs::read(format!("{base}.scn")).unwrap();
    let input = read(&mut std::fs::read(format!("{base}.port")).unwrap().as_slice());
    let c = course(&input);
    let spec = &c.line.train;
    let kit = Surfaces::open();
    Passengers::set_material(&kit);
    // The web gives this material no name.
    const RIDERS: Mat = mat("riders");
    kit.edit(RIDERS, false, |m| m.name.clear());

    let mut people = Passengers::default();
    let mut stage = Stage::default();
    let mut slowest = Duration::ZERO;
    let frames = input["frames"].list();
    for f in frames {
        let at = |name: &str| f[name].num();
        for e in f["exits"].list() {
            let [index, list] = e.list() else { panic!("exits") };
            set_platform_exits(&c, &c.stations[index.num() as usize], list.list().iter().map(exit).collect());
        }
        let carriage = |w: &Value| {
            let w = w.nums();
            Carriage { world: Matrix4 { elements: w[..16].try_into().unwrap() }, yaw: w[16] }
        };
        let cars: Vec<Carriage> = f["worlds"].list().iter().map(carriage).collect();
        let coaches =
            Coaches { cars: &cars, doors: &spec.doors, width: spec.width, floor: spec.floor, length: spec.length };
        let doorway = Doorway {
            elapsed: at("elapsed"),
            stage: at("stage"),
            phase: phase(&f["phase"]),
            doors: at("doors"),
            speed: at("speed"),
            position: at("position"),
            current: at("current") as usize,
            last: at("last") as usize,
        };
        let motion = Motion { doorway, target: at("target") as usize, course: &c, clock: at("clock") };
        let car = at("car") as usize;
        let start = Instant::now();
        people.update(&coaches, &motion, car, f["eye"].vec3(), f["enabled"].bool(), at("unloading"));
        people.sync(&coaches, car, &mut stage);
        slowest = slowest.max(start.elapsed());
    }
    let tiles: Vec<Vec<Walker>> =
        input["tiles"].list().iter().map(|t| t.list().iter().map(Walker::read).collect()).collect();
    let s = &input["street"];
    let (elapsed, clock) = (s["elapsed"].num(), s["clock"].num());
    let shown = tiles.iter().map(Vec::as_slice);
    Parade::default().update(shown, s["eye"].vec3(), elapsed, clock, s["enabled"].bool(), s["low"].bool(), &mut stage);

    println!("{} updates, {} calls to the renderer, slowest update {slowest:?}", frames.len(), stage.calls);
    let (aboard, outside): (Vec<_>, Vec<_>) = stage.shown().into_iter().partition(|(id, _)| people.aboard().any(|a| a == *id));
    let [aboard, outside] = [aboard, outside].map(|list| list.into_iter().map(|(_, m)| m).collect::<Vec<Model>>());
    let web = input["web"].list();
    let mut draws: Vec<(&Model, &Draw)> = aboard.iter().chain(&outside).flat_map(|m| m.draws.iter().map(move |d| (m, d))).collect();
    let ported = draws.len();
    let mut same = ported == web.len();
    for w in web {
        // Draws carry no names, so take the closest one, each only once.
        let best = (0..draws.len()).map(|i| (difference(w, draws[i].0, draws[i].1), i)).min_by_key(|b| b.0.len());
        let best = best.map(|(d, i)| {
            draws.swap_remove(i);
            d
        });
        let Value::F32(instances) = &w["instances"] else { panic!("instances") };
        let count = instances.len() / 15;
        match best {
            Some(d) if d.is_empty() => println!("  {} x {count}: same bits", w["name"].text()),
            best => {
                same = false;
                println!("  {} x {count}: DIFFERS in {}", w["name"].text(), best.unwrap_or_default().join(", "));
            }
        }
    }
    println!("{} draws of the web, {} ported: {}", web.len(), ported, if same { "identical" } else { "DIFFERENT" });

    // Reflections of a station leave out the train and everyone in it, so
    // the two kinds take the places of their own counterparts.
    let objects = |inside: bool| -> HashSet<u64> {
        web.iter().filter(|w| w["aboard"].bool() == inside).map(|w| w["object"].num() as u64).collect()
    };
    for (name, aboard, outside) in [("bare", &[][..], &[][..]), ("native", &aboard[..], &outside[..])] {
        let mut p = Packet::read(&packet);
        for (objects, models) in [(objects(true), aboard), (objects(false), outside)] {
            let (gone, came, missing) = p.swap(&objects, models, &kit);
            println!("{name}: {gone} draws out, {came} in");
            if !missing.is_empty() {
                println!("  materials not in the packet: {}", missing.join(", "));
            }
        }
        std::fs::write(format!("{base}.{name}.scn"), p.write()).unwrap();
    }
    if !same {
        std::process::exit(1);
    }
}
