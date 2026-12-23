//! Replace the stations of a web scene with the ported ones and write
//! packets for the packet renderer:
//!
//! ```sh
//! node scripts/port/station-base.mjs free-oksu-platform <dir>
//! cargo run --release -p seoul-port --features oracle --example station-swap -- <dir>/free-oksu-platform
//! seoul-metal --headless --mute --scene <dir>/free-oksu-platform.native.scn --capture native.png
//! ```
//!
//! `.bare.scn` has no station in it, to show what the swap covers.
use seoul_port::lines::Network;
use seoul_port::material::Surfaces;
use seoul_port::model::Model;
use seoul_port::oracle::{course, line, read};
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::station::Station;
use seoul_port::scn::Packet;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

fn main() {
    let base = std::env::args().nth(1).expect("path of the pose without its extension");
    let packet = std::fs::read(format!("{base}.scn")).unwrap();
    let input = read(&mut std::fs::read(format!("{base}.port")).unwrap().as_slice());
    let course = course(&input);
    let net: Network = input["net"].list().iter().map(|l| Arc::new(line(l))).collect();
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let mut objects = HashSet::new();
    let mut models: Vec<Model> = vec![];
    for s in input["stations"].list() {
        objects.extend(s["objects"].nums().into_iter().map(|v| v as u64));
        let st = &course.stations[s["index"].num() as usize];
        let start = Instant::now();
        let mut station = Station::new(&course, &kit, st, &net);
        let took = start.elapsed();
        station.update(s["open"].num(), input["elapsed"].num());
        let (passing, moving) = (station.passing, [station.slide_a, station.slide_b, station.steps]);
        models.extend(passing.into_iter().flat_map(|p| p.leaves).map(|leaf| leaf.model));
        models.extend(station.shaft);
        models.push(station.model);
        models.extend(moving.into_iter().map(|s| s.model));
        println!("{} {}: {:.1} ms", st.stop.code, st.stop.name, took.as_secs_f64() * 1000.);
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
