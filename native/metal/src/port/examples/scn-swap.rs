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
use seoul_port::material::Surfaces;
use seoul_port::model::Model;
use seoul_port::oracle::{course, read};
use seoul_port::scn::Packet;
use std::collections::HashSet;
use std::time::Instant;

fn main() {
    let base = std::env::args().nth(1).expect("path of the pose without its extension");
    let packet = std::fs::read(format!("{base}.scn")).unwrap();
    let input = read(&mut std::fs::read(format!("{base}.port")).unwrap().as_slice());
    let course = course(&input);
    let kit = Surfaces::open();
    let mut objects = HashSet::new();
    let mut models: Vec<Model> = vec![];
    for chunk in input["chunks"].list() {
        objects.extend(chunk["objects"].nums().into_iter().map(|v| v as u64));
        let at = chunk["index"].num() * 60.;
        let start = Instant::now();
        if let Some(model) = build(&course, &kit, at) {
            println!("chunk {at}: {} draws in {:.2} ms", model.draws.len(), start.elapsed().as_secs_f64() * 1000.);
            models.push(model);
        }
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

/// One 60 m chunk of track.
fn build(course: &std::sync::Arc<seoul_port::course::Course>, kit: &std::sync::Arc<Surfaces>, at: f64) -> Option<Model> {
    Some(seoul_port::scene::way::track_section(course, kit, at, at + 60.).model)
}
