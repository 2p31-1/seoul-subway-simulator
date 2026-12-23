//! Replace the track of a web scene with the ported one and write both
//! variants for the packet renderer:
//!
//! ```sh
//! node scripts/port/scene-base.mjs cab-k3-oksu <dir>
//! cargo run --release -p seoul-port --features oracle --example scn-swap -- <dir>/cab-k3-oksu
//! seoul-metal --headless --mute --scene <dir>/cab-k3-oksu.native.scn --capture native.png
//! ```
//!
//! `.bare.scn` has the track taken out, to show what the swap covers.
use seoul_port::material::{Material, Surfaces};
use seoul_port::model::Model;
use seoul_port::oracle::{Value, course, read};
use seoul_port::scene::verge::{VergeLand, set_verge_land};
use seoul_port::scene::way::{TrackSection, track_section};
use seoul_port::scn::Packet;
use seoul_port::seoul::network::{Database, departure};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Instant;

fn main() {
    let base = std::env::args().nth(1).expect("path of the pose without its extension");
    let packet = std::fs::read(format!("{base}.scn")).unwrap();
    let input = read(&mut std::fs::read(format!("{base}.port")).unwrap().as_slice());
    let mut course = course(&input);
    if course.line.code.starts_with("K2") {
        // The other roads at Seongsu, which the comparison files leave out.
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../public/data/seoul.json");
        let network = Database::read(&std::fs::read(file).unwrap()).unwrap();
        let roads = departure(&network, &course.line.code, 0, 1., None, None).1[&course.line.code][0].seongsu.clone();
        Arc::make_mut(&mut Arc::get_mut(&mut course).unwrap().track).seongsu = roads;
        // The roads look the network up when a cell first needs them.
        std::mem::forget(network);
    }
    let kit = Surfaces::open();
    if input["asked"]["ground"].some().is_some() {
        let ground = answers(&input["asked"]["ground"]);
        let [planting, piers] = ["plantingClear", "railPierClear"].map(|k| answers(&input["asked"][k]));
        set_verge_land(
            &course,
            VergeLand {
                roof_at: None,
                street: None,
                yard: None,
                ground: Some(Box::new(move |x, z| ground(x, z, 0.))),
                planting_clear: Box::new(move |x, z, w| planting(x, z, w) != 0.),
                rail_pier_clear: Some(Box::new(move |x, z, r| piers(x, z, r) != 0.)),
                water: None,
                joins: None,
            },
        );
    }
    // Planted by the city, which the packet keeps.
    kit.set("Seoul foliage", Material { vertex_colors: true, ..Material::standard() });
    let mut objects = HashSet::new();
    let mut models: Vec<Model> = vec![];
    for chunk in input["chunks"].list() {
        objects.extend(chunk["objects"].nums().into_iter().map(|v| v as u64));
        let at = chunk["index"].num() * 60.;
        let start = Instant::now();
        let TrackSection { mut model, lamps } = track_section(&course, &kit, at, at + 60.);
        println!("chunk {at}: {} draws in {:.2} ms", model.draws.len(), start.elapsed().as_secs_f64() * 1000.);
        // The lamps as the web shows them in this moment of the run.
        if let Some(lamps) = lamps.filter(|_| chunk["lamps"].some().is_some()) {
            let colors = chunk["lamps"].nums();
            for (i, c) in model.draws[lamps.draw].instances.iter_mut().zip(colors.chunks(3)) {
                i.color = [c[0] as f32, c[1] as f32, c[2] as f32];
            }
        }
        models.push(model);
    }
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

/// What the web terrain answered, for the same questions. Another question
/// means that the port went a different way.
fn answers(list: &Value) -> impl Fn(f64, f64, f64) -> f64 + Send + Sync + use<> {
    let known: HashMap<[u64; 3], f64> =
        list.nums().chunks(4).map(|q| ([q[0], q[1], q[2]].map(|v| (v + 0.).to_bits()), q[3])).collect();
    move |x, z, w| {
        let key = [x, z, w].map(|v| (v + 0.).to_bits());
        *known.get(&key).unwrap_or_else(|| panic!("the web never asked the terrain for {x}, {z}, {w}"))
    }
}
