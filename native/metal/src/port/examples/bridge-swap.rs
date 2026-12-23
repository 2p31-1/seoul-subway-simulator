//! Replace the bridges of a web scene with the ported ones and write both
//! variants for the packet renderer:
//!
//! ```sh
//! node scripts/port/bridge-base.mjs cab-k3-dongho <dir>
//! cargo run --release -p seoul-port --features oracle --example bridge-swap -- <dir>/cab-k3-dongho
//! seoul-metal --headless --mute --scene <dir>/cab-k3-dongho.native.scn --capture native.png
//! ```
//!
//! `.bare.scn` has the bridges taken out, to show what the swap covers.
//! A second argument `track` swaps the 60 m chunks of track as well, with
//! the tunnels and portals in them. The terrain answers with the values the
//! web gave at the same places.
use seoul_port::geom::Matrix4;
use seoul_port::material::Surfaces;
use seoul_port::model::{Instance, Model, ModelId, SceneSink};
use seoul_port::oracle::{Value, course, read};
use seoul_port::scene::far_bridges::FarBridges;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::materials::LightMode;
use seoul_port::scene::seoul_bridges::seoul_bridge;
use seoul_port::scene::seoul_facades::{MIRROR_LAYER, load_seoul_trees};
use seoul_port::scene::verge::{VergeLand, set_verge_land};
use seoul_port::scene::way::track_section;
use seoul_port::scn::Packet;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

static UNKNOWN: AtomicUsize = AtomicUsize::new(0);
/// What the web terrain answered, by the bits of the arguments.
fn asked(v: &Value) -> impl Fn(&[f64]) -> Option<f64> + use<> {
    let width = v["width"].num() as usize;
    let bits = |n: &f64| (n + 0.).to_bits();
    let key = move |args: &[f64]| args.iter().map(bits).collect::<Vec<_>>();
    let answers: HashMap<_, _> = v["values"].nums().chunks_exact(width.max(1)).map(|r| (key(&r[..width - 1]), r[width - 1])).collect();
    move |args| {
        let found = answers.get(&key(args)).copied();
        if found.is_none() {
            UNKNOWN.fetch_add(1, Ordering::Relaxed);
        }
        found
    }
}

/// Keeps the models a renderer would show.
#[derive(Default)]
struct Stage {
    models: BTreeMap<u64, Model>,
    next: u64,
}
impl Stage {
    fn model(&mut self, id: ModelId) -> &mut Model {
        self.models.get_mut(&id.0).unwrap()
    }
}
impl SceneSink for Stage {
    fn insert(&mut self, model: Model) -> ModelId {
        self.next += 1;
        self.models.insert(self.next, model);
        ModelId(self.next)
    }
    fn remove(&mut self, id: ModelId) {
        self.models.remove(&id.0);
    }
    fn set_transform(&mut self, id: ModelId, node: usize, local: &Matrix4) {
        self.model(id).nodes[node].local = *local;
    }
    fn set_node_visible(&mut self, id: ModelId, node: usize, visible: bool) {
        self.model(id).nodes[node].visible = visible;
    }
    fn set_draw_visible(&mut self, id: ModelId, draw: usize, visible: bool) {
        self.model(id).draws[draw].visible = visible;
    }
    fn write_instances(&mut self, id: ModelId, draw: usize, first: usize, instances: &[Instance]) {
        self.model(id).draws[draw].instances[first..first + instances.len()].copy_from_slice(instances);
    }
    fn set_instance_count(&mut self, id: ModelId, draw: usize, count: usize) {
        self.model(id).draws[draw].instances.truncate(count);
    }
    fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {}
    fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {}
}

fn main() {
    let base = std::env::args().nth(1).expect("path of the pose without its extension");
    let track = std::env::args().nth(2).is_some_and(|v| v == "track");
    let packet = std::fs::read(format!("{base}.scn")).unwrap();
    let input = read(&mut std::fs::read(format!("{base}.bridge")).unwrap().as_slice());
    let (course, kit) = (course(&input), Surfaces::open());
    let ids = |v: &Value| v["objects"].nums().into_iter().map(|n| n as u64).collect::<HashSet<_>>();
    // Each group goes where its web objects were in the order of drawing.
    let mut groups: Vec<(HashSet<u64>, Vec<Model>)> = vec![];
    let mut timed = |name: String, objects: HashSet<u64>, build: &mut dyn FnMut() -> Vec<Model>| {
        let start = Instant::now();
        let models = build();
        println!("{name}: {} draws in {:.2} ms", models.iter().map(|m| m.draws.len()).sum::<usize>(), start.elapsed().as_secs_f64() * 1e3);
        groups.push((objects, models));
    };
    for v in input["bridges"].list() {
        let (a, b) = (v["a"].num(), v["b"].num());
        timed(format!("bridge {a:.0} to {b:.0} m"), ids(v), &mut || {
            let mut model = seoul_bridge(Batch::new(&course, &kit, "River crossing"), a, b);
            model.draws.iter_mut().for_each(|d| d.layers |= MIRROR_LAYER);
            vec![model]
        });
    }
    let far = &input["far"];
    if far.some().is_some() {
        timed("distant bridges".into(), ids(far), &mut || {
            let mode = match far["mode"].text() {
                "day" => LightMode::Day,
                "dusk" => LightMode::Dusk,
                _ => LightMode::Night,
            };
            let mut stage = Stage::default();
            let d = far["d"].some().map(Value::num);
            FarBridges::new(&kit, &course).update(&mut stage, far["x"].num(), far["z"].num(), mode, far["visible"].bool(), d);
            stage.models.into_values().collect()
        });
    }
    if track {
        load_seoul_trees(&kit);
        if let Some(land) = input["asked"].entries().first().map(|_| &input["asked"]) {
            let (ground, plants, piers) = (asked(&land["ground"]), asked(&land["plantingClear"]), asked(&land["railPierClear"]));
            set_verge_land(&course, VergeLand {
                roof_at: None,
                street: None,
                yard: None,
                ground: Some(Box::new(move |x, z| ground(&[x, z]).unwrap_or(0.))),
                planting_clear: Box::new(move |x, z, w| plants(&[x, z, w]) == Some(1.)),
                rail_pier_clear: Some(Box::new(move |x, z, r| piers(&[x, z, r]) == Some(1.))),
                water: None,
                joins: None,
            });
        }
        for v in input["chunks"].list() {
            let at = v["index"].num() * 60.;
            timed(format!("track at {at} m"), ids(v), &mut || vec![track_section(&course, &kit, at, at + 60.).model]);
        }
    }
    println!("{} questions the web did not ask", UNKNOWN.load(Ordering::Relaxed));
    for name in ["bare", "native"] {
        let mut p = Packet::read(&packet);
        let mut total = (0, 0);
        for (objects, models) in &groups {
            let (gone, came, missing) = p.swap(objects, if name == "bare" { &[] } else { models }, &kit);
            total = (total.0 + gone, total.1 + came);
            if !missing.is_empty() {
                println!("  materials not in the packet: {}", missing.join(", "));
            }
        }
        std::fs::write(format!("{base}.{name}.scn"), p.write()).unwrap();
        println!("{name}: {} draws out, {} in", total.0, total.1);
    }
}
