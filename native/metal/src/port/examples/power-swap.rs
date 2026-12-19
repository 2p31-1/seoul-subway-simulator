//! Replace the poles, towers and wires of a web scene with the ported ones,
//! on the ported ground, and write both variants for the packet renderer:
//!
//! ```sh
//! node scripts/port/power-base.mjs front-seongsu <dir>
//! cargo run --release -p seoul-port --features oracle --example power-swap -- <dir>/front-seongsu
//! seoul-metal --headless --mute --scene <dir>/front-seongsu.native.scn --capture native.png
//! ```
//!
//! `.bare.scn` has them taken out, to show what the swap covers.
use seoul_port::material::Surfaces;
use seoul_port::model::Model;
use seoul_port::oracle::{course, read};
use seoul_port::scene::clearance::Clearance;
use seoul_port::scene::powerlines::{Data, Site, build};
use seoul_port::scene::seoul_land::{LandData, SeoulLand};
use seoul_port::scn::Packet;
use seoul_port::seoul::city::{set_source_dir, unzip};
use seoul_port::seoul::network::{Database, departure};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

fn main() {
    let base = std::env::args().nth(1).expect("path of the pose without its extension");
    set_source_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../public").to_string());
    let packet = std::fs::read(format!("{base}.scn")).unwrap();
    let input = read(&mut std::fs::read(format!("{base}.power")).unwrap().as_slice());
    let (mut course, kit) = (course(&input), Surfaces::open());
    // Kept as functions on the web, which the file cannot hold: the tracks
    // around Seongsu, where the clearance looks at all four.
    let code = course.line.code.to_string();
    let database = Database::read(&std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../public/data/seoul.json")).unwrap()).unwrap();
    if code.starts_with("K2") {
        let (_, tracks) = departure(&database, &code, 0, 1., None, None);
        let own = Arc::get_mut(&mut course).unwrap();
        Arc::make_mut(&mut own.track).seongsu = tracks[&code][0].seongsu.clone();
    }
    let start = Instant::now();
    let data = Data::read(&String::from_utf8(unzip("data/seoul-power.bin").unwrap()).unwrap()).unwrap();
    println!("power lines read in {:.1} ms", start.elapsed().as_secs_f64() * 1e3);
    let start = Instant::now();
    let files = LandData::load().unwrap();
    println!("ground files read in {:.1} ms", start.elapsed().as_secs_f64() * 1e3);
    let land = SeoulLand::new(&course, &files, &Arc::new(Clearance::new(&course)));
    let site = Site { course: &course, kit: &kit, land: &*land, clearance: &land.envelope };
    let mut slowest = 0f64;
    let start = Instant::now();
    let tile = |id: &f64| {
        let t = Instant::now();
        let (k, high) = ((*id as i64).div_euclid(2), id.rem_euclid(2.) == 1.);
        let model = build(site, &data.nodes, &data.grids[usize::from(high)][&k], high);
        slowest = slowest.max(t.elapsed().as_secs_f64() * 1e3);
        model
    };
    let models: Vec<Model> = input["tiles"].nums().iter().map(tile).collect();
    let instances: usize = models.iter().flat_map(|m| &m.draws).map(|d| d.instances.len()).sum();
    println!("{} tiles, {instances} instances in {:.2} ms, slowest {slowest:.2} ms", models.len(), start.elapsed().as_secs_f64() * 1e3);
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
