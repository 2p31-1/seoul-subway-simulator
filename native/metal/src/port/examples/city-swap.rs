//! Replace the buildings of a web scene with the ported ones and write both
//! variants for the packet renderer:
//!
//! ```sh
//! node scripts/port/city-base.mjs city-skyline-day <dir>
//! cargo run --release -p seoul-port --features oracle --example city-swap -- <dir>/city-skyline-day
//! seoul-metal --headless --mute --scene <dir>/city-skyline-day.native.scn --capture native.png
//! ```
//!
//! `.bare.scn` has the buildings taken out, to show what the swap covers.
//! The terrain answers with the values the web gave at the same places.
use seoul_port::geom::Matrix4;
use seoul_port::material::Surfaces;
use seoul_port::model::{Instance, Model, ModelId, SceneSink};
use seoul_port::oracle::{Value, course, read};
use seoul_port::scene::cityscape::{Blocks, City, Job, Skyline, View};
use seoul_port::scene::land::{Land, Surface, Towers};
use seoul_port::scene::materials::LightMode;
use seoul_port::scene::road_network::{RoadMap, RoadNetwork};
use seoul_port::scene::seoul_facades::{SeoulBlock, load_seoul_trees};
use seoul_port::scene::shop_map::load_shop_map;
use seoul_port::scene::street_finish::Streets;
use seoul_port::scn::Packet;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

static UNKNOWN: AtomicUsize = AtomicUsize::new(0);
/// Answers by the bits of the arguments.
struct Asked(HashMap<Vec<u64>, f64>);
impl Asked {
    fn new(v: &Value) -> Self {
        let width = v["width"].num() as usize;
        let rows = v["values"].nums();
        let bits = |n: &f64| (n + 0.).to_bits();
        Self(rows.chunks_exact(width.max(1)).map(|r| (r[..width - 1].iter().map(bits).collect(), r[width - 1])).collect())
    }
    fn find(&self, args: &[f64]) -> Option<f64> {
        self.0.get(&args.iter().map(|n| (n + 0.).to_bits()).collect::<Vec<_>>()).copied()
    }
    fn get(&self, args: &[f64]) -> Option<f64> {
        let found = self.find(args);
        if found.is_none() {
            UNKNOWN.fetch_add(1, Ordering::Relaxed);
        }
        found
    }
}
struct Recorded {
    ground: Asked,
    base: Asked,
    track: Asked,
    water: Asked,
}
impl Surface for Recorded {
    fn ground(&self, x: f64, z: f64) -> f64 {
        self.ground.get(&[x, z]).unwrap_or(0.)
    }
}
impl Land for Recorded {
    fn road_base(&self, x: f64, z: f64) -> f64 {
        // Every distant tower in range is placed up front. The web asks only
        // for those it draws, so an unknown one is not a difference.
        self.base.find(&[x, z]).unwrap_or(0.)
    }
    fn water(&self, x: f64, z: f64) -> bool {
        self.water.get(&[x, z]) == Some(1.)
    }
    fn on_track(&self, x: f64, z: f64, w: f64, l: f64, angle: f64) -> bool {
        self.track.get(&[x, z, w, l, angle]) == Some(1.)
    }
}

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
        let list = &mut self.model(id).draws[draw].instances;
        list.truncate(first);
        list.extend(instances);
    }
    fn set_instance_count(&mut self, id: ModelId, draw: usize, count: usize) {
        self.model(id).draws[draw].instances.truncate(count);
    }
    fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {}
    fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {}
}

fn main() {
    let base = std::env::args().nth(1).expect("path of the pose without its extension");
    let public = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../public/");
    seoul_port::seoul::city::set_source(move |file| std::fs::read(format!("{public}{file}")).ok());
    load_shop_map(&std::fs::read(format!("{public}data/seoul-shops.bin")).unwrap()).unwrap();
    let packet = std::fs::read(format!("{base}.scn")).unwrap();
    let input = read(&mut std::fs::read(format!("{base}.city")).unwrap().as_slice());
    let (course, kit, asked) = (course(&input), Surfaces::open(), &input["asked"]);
    load_seoul_trees(&kit);
    let ask = |name: &str| Asked::new(&asked[name]);
    let land = Arc::new(Recorded { ground: ask("ground"), base: ask("roadBase"), track: ask("onTrack"), water: ask("water") });
    let floor = ask("floor");
    let map: RoadMap = serde_json::from_str(input["roads"].text()).unwrap();
    let roads = RoadNetwork::new(Arc::new(map)).finish();
    let tiles: HashSet<(i32, i32)> = input["streets"].list().iter().map(|k| (k.nums()[0] as i32, k.nums()[1] as i32)).collect();
    let streets = Streets { roads: roads.clone(), tiles: Arc::new(tiles) };
    let rows: Vec<Vec<f64>> = input["rows"].list().iter().map(Value::nums).collect();
    let block = |r: &Vec<f64>| SeoulBlock { x: r[0], z: r[1], w: r[2], l: r[3], yaw: r[4], h: r[5], ..SeoulBlock::default() };
    let background = rows.iter().map(block).collect::<Vec<_>>();
    let mut city = City::new(
        course,
        kit.clone(),
        land,
        Box::new(move |x, z, w, l, a| floor.get(&[x, z, w, l, a]).filter(|y| *y > -1e9).unwrap_or(f64::NEG_INFINITY)),
        roads,
        Blocks::load().unwrap(),
        Box::new(move |_, _, _, tower| background.iter().for_each(tower)),
        |_, _, _, _, _, _, _| (),
    );
    city.streets = Some(Arc::new(move |x, z, gap| streets.contains(x, z, gap)));
    let last = input["last"].text().to_string();
    let mode = [("day", LightMode::Day), ("dusk", LightMode::Dusk), ("night", LightMode::Night)]
        .into_iter()
        .find(|m| last.contains(m.0))
        .unwrap()
        .1;
    let towers: Towers = serde_json::from_slice::<(serde::de::IgnoredAny, HashMap<String, Vec<[f64; 6]>>)>(
        &seoul_port::seoul::city::unzip("./data/seoul-streets.bin").unwrap(),
    )
    .unwrap()
    .1
    .into_iter()
    .map(|(k, v)| {
        let (i, j) = k.split_once(',').unwrap();
        ((i.parse().unwrap(), j.parse().unwrap()), v.into())
    })
    .collect();
    let mut skyline = Skyline::new(Arc::new(city), &towers);
    let at = input["origin"].nums();
    let view = View {
        x: at[0],
        z: at[1],
        active: last.ends_with("true"),
        mode,
        clear: input["clear"].bool(),
        low: false,
        terrain: true,
        roads: true,
        cars: true,
    };
    let mut stage = Stage::default();
    let start = Instant::now();
    for job in skyline.update(&mut stage, view) {
        let t = Instant::now();
        let piece = skyline.city.make(job);
        if matches!(job, Job::Horizon(..)) || t.elapsed().as_millis() > 8 {
            println!("{job:?} in {:.2} ms", t.elapsed().as_secs_f64() * 1e3);
        }
        skyline.accept(&mut stage, job, piece);
    }
    skyline.update(&mut stage, view);
    let models: Vec<Model> = stage
        .models
        .into_values()
        .map(|mut m| {
            m.draws.retain(|d| d.visible);
            m
        })
        .collect();
    println!("{} models in {:.0} ms, {} questions the web did not ask", models.len(), start.elapsed().as_secs_f64() * 1e3, UNKNOWN.load(Ordering::Relaxed));
    let objects: HashSet<u64> = input["objects"].nums().into_iter().map(|v| v as u64).collect();
    for (name, models) in [("bare", &[][..]), ("native", &models[..])] {
        let mut p = Packet::read(&packet);
        let (gone, came, missing) = p.swap(&objects, models, &kit);
        std::fs::write(format!("{base}.{name}.scn"), p.write()).unwrap();
        println!("{name}: {gone} draws out, {came} in");
        if !missing.is_empty() {
            println!("  materials not in the packet: {}", missing.join(", "));
        }
    }
}
