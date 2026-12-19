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
//! The city stands on the ported terrain, so this compares both at once.
use seoul_port::geom::Matrix4;
use seoul_port::material::Surfaces;
use seoul_port::model::{Instance, Model, ModelId, SceneSink};
use seoul_port::oracle::{Value, course, read};
use seoul_port::scene::clearance::Clearance;
use seoul_port::scene::cityscape::{Blocks, City, Job, Piece, Skyline, View};
use seoul_port::scene::materials::LightMode;
use seoul_port::scene::seoul_land::{LandData, SeoulLand};
use seoul_port::scene::seoul_facades::{SeoulBlock, load_seoul_trees};
use seoul_port::scene::shop_map::load_shop_map;
use seoul_port::scene::street_finish::Streets;
use seoul_port::scn::Packet;
use seoul_port::seoul::network::{Database, departure};
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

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
        let draw = &mut self.model(id).draws[draw];
        draw.instances.truncate(count);
        // An empty list would mean a single object.
        draw.visible &= count > 0;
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
    let mut course = course(&input);
    // The clearance at Seongsu looks at all four tracks of the junction.
    let db = Database::read(&std::fs::read(format!("{public}data/seoul.json")).unwrap()).unwrap();
    let code = course.line.code.clone();
    if code == "K2" || code == "K2S" {
        let (_, tracks) = departure(&db, &code, 0, 1., None, None);
        let line = Arc::get_mut(&mut course).unwrap();
        Arc::make_mut(&mut line.track).seongsu = tracks[&code][0].seongsu.clone();
    }
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let data = LandData::load().unwrap();
    let envelope = Arc::new(Clearance::new(&course));
    let land = SeoulLand::new(&course, &data, &envelope);
    let tiles: HashSet<(i32, i32)> = input["streets"].list().iter().map(|k| (k.nums()[0] as i32, k.nums()[1] as i32)).collect();
    let streets = Streets { roads: land.roads.clone(), tiles: Arc::new(tiles) };
    let rows: Vec<Vec<f64>> = input["rows"].list().iter().map(Value::nums).collect();
    let block = |r: &Vec<f64>| SeoulBlock { x: r[0], z: r[1], w: r[2], l: r[3], yaw: r[4], h: r[5], ..SeoulBlock::default() };
    let background = rows.iter().map(block).collect::<Vec<_>>();
    let mut city = City::new(
        course,
        kit.clone(),
        land.clone(),
        Box::new(move |x, z, w, l, a| envelope.floor(x, z, w, l, a)),
        land.roads.clone(),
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
    let mut skyline = Skyline::new(Arc::new(city), data.towers.values().flat_map(|t| t.iter().copied()));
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
        // Every tile has signs of its own: one name for the shops, none for the cafés.
        if let (Job::Tile((i, j), _), Piece::Tile(model)) = (job, &piece) {
            for draw in model.draws.iter().filter(|d| matches!(&*kit.material(d.material).name, "" | "Seoul shop signs")) {
                kit.edit(draw.material, false, |m| m.name += &format!(" {i},{j}"));
            }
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
    println!("{} models in {:.0} ms", models.len(), start.elapsed().as_secs_f64() * 1e3);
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
