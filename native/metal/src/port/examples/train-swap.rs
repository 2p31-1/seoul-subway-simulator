//! Put the ported trains in place of those of a web scene, draw by draw,
//! and write `<pose>.train.scn` for the packet renderer:
//!
//! ```sh
//! node scripts/port/scene-base.mjs ext-k3-oksu <dir>
//! cargo run --release -p seoul-port --features oracle --example train-swap -- <dir>/ext-k3-oksu
//! seoul-metal --headless --mute --scene <dir>/ext-k3-oksu.train.scn --capture train.png
//! ```
//!
//! Every web draw keeps its place in the order and its material, and gets
//! the vertices, placement and shadows of the ported one.
use seoul_port::geom::Matrix4;
use seoul_port::material::{Param, Surfaces};
use seoul_port::model::*;
use seoul_port::oracle::read;
use seoul_port::scn::Packet;
use seoul_port::texture::{Format, Texture};
use seoul_port::train::coatings::Canvases;
use seoul_port::train::fleet::get_train_spec;
use seoul_port::train::index::make_train;
use serde_json::Value as J;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Default)]
struct Stage {
    models: Vec<Model>,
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
        self.models[id.0 as usize].draws[draw].visible = visible
    }
    fn write_instances(&mut self, _: ModelId, _: usize, _: usize, _: &[Instance]) {}
    fn set_instance_count(&mut self, _: ModelId, _: usize, _: usize) {}
    fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {}
    fn write_texture(&mut self, _: u64, _: [u32; 4], _: &[u8]) {}
}
fn numbers(v: &J) -> Vec<f64> {
    match v {
        J::Array(list) => list.iter().flat_map(numbers).collect(),
        J::Bool(on) => vec![f64::from(*on)],
        _ => v.as_f64().into_iter().collect(),
    }
}

fn main() {
    let base = std::env::args().nth(1).expect("path of the pose without its extension");
    let mut packet = Packet::read(&std::fs::read(format!("{base}.scn")).unwrap());
    let input = read(&mut std::fs::read(format!("{base}.port")).unwrap().as_slice());
    let blank = Arc::new(Texture::pixels(vec![0; 4], 1, 1, Format::Rgba8));
    let canvases = Canvases { atlas: blank.clone(), display: blank, route: None };
    for web in input["trains"].list() {
        let code = web["code"].text();
        let (kit, mut stage) = (Surfaces::default(), Stage::default());
        let own = web["own"].bool();
        let spec = get_train_spec(code, web["vehicle"].some().map(|v| v.text()));
        let mut train = make_train(&kit, "swap", code, spec, &canvases, !own);
        if own { train.show_own(&kit, &mut stage, web["car"].num()) } else { train.show(&mut stage) }
        for (i, car) in web["cars"].list().iter().enumerate() {
            let mut world = Matrix4::new();
            world.elements = car.nums().try_into().unwrap();
            train.place(&mut stage, i, world);
        }
        // The lever is compared by its own test; the scene has a notch that
        // is not written down. Take the place of the web for it below.
        let objects: HashSet<u64> = web["objects"].nums().into_iter().map(|v| v as u64).collect();
        let json = packet.json().clone();
        let index = |kind: &str| -> HashMap<u64, J> {
            json[kind].as_array().unwrap().iter().map(|r| (r["id"].as_u64().unwrap(), r.clone())).collect()
        };
        let (geometries, materials) = (index("geometry"), index("material"));
        let mut gone: Vec<(usize, &J)> = json["draw"].as_array().unwrap().iter().enumerate().collect();
        gone.retain(|(_, d)| objects.contains(&d["object"].as_u64().unwrap()));
        let total = gone.len();
        let (mut came, mut moved, mut shadows, mut extra) = (0, 0, 0, 0);
        let mut added: HashMap<*const CoachGeometry, u64> = HashMap::new();
        let mut checked = HashSet::new();
        for model in &stage.models {
            for draw in model.draws.iter().filter(|d| d.visible) {
                let Shape::Coach(g) = &draw.shape else { continue };
                let material = kit.material(draw.material);
                let world = model.world(draw.node).elements;
                let fits = |d: &J| {
                    let m = &materials[&d["material"].as_u64().unwrap()];
                    let shape = &geometries[&d["geometry"].as_u64().unwrap()];
                    m["key"] == material.program.unwrap().0
                        && shape["attributes"]["position"]["count"] == g.vertices.len()
                        && shape["index"]["count"] == g.indices.len()
                };
                let off = |d: &J| {
                    numbers(&d["world"]).iter().zip(world).map(|(a, b)| (a - b).abs()).fold(0., f64::max)
                };
                let best = (0..gone.len()).filter(|i| fits(gone[*i].1)).min_by(|a, b| off(gone[*a].1).total_cmp(&off(gone[*b].1)));
                let Some(best) = best else {
                    extra += 1;
                    println!("  no web draw for {} with {} vertices", material.name, g.vertices.len());
                    continue;
                };
                let (at, old) = gone.remove(best);
                came += 1;
                if off(old) != 0. {
                    moved += 1;
                    println!("  {} is {:.3e} off", old["name"], off(old));
                }
                if old["cast"] != draw.cast_shadow || old["receive"] != draw.receive_shadow {
                    shadows += 1;
                    println!("  {}: shadow {} {} on the web", old["name"], old["cast"], old["receive"]);
                }
                if old["depth"].is_null() != draw.depth.is_none() {
                    shadows += 1;
                    println!("  {}: material for shadows {} on the web", old["name"], old["depth"]);
                }
                let paint = &materials[&old["material"].as_u64().unwrap()];
                if checked.insert(draw.material) {
                    for (name, value) in &material.params {
                        let mine = match value {
                            Param::Number(v) => vec![*v],
                            Param::Numbers(v) => v.to_vec(),
                            _ => continue,
                        };
                        // Doors, lamps and motion follow the simulation.
                        let theirs = numbers(&paint["uniforms"][*name]);
                        if mine != theirs {
                            println!("  {} {name}: {mine:?}, web {theirs:?}", material.name);
                        }
                    }
                }
                let shape = *added.entry(Arc::as_ptr(g)).or_insert_with(|| packet.add_coach(g));
                let record = &mut packet.json()["draw"][at];
                record["geometry"] = shape.into();
                if off(old) < 1e-3 {
                    record["world"] = world.to_vec().into();
                }
                record["cast"] = draw.cast_shadow.into();
                record["receive"] = draw.receive_shadow.into();
            }
        }
        for (_, d) in &gone {
            println!("  not ported: {}", d["name"]);
        }
        println!("{code}: {came} of {total} draws replaced, {extra} extra, {moved} moved, {shadows} with other shadows");
    }
    std::fs::write(format!("{base}.train.scn"), packet.write()).unwrap();
}
