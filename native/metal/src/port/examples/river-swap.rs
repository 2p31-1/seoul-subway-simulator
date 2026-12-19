//! Replace the river bus of a web scene with the ported one, as the renderer
//! would receive it through `SceneSink`, and write packets for the packet
//! renderer:
//!
//! ```sh
//! node scripts/port/river-base.mjs city-river-jamsil <dir>
//! cargo run --release -p seoul-port --features oracle --example river-swap -- <dir>/city-river-jamsil
//! seoul-metal --headless --mute --scene <dir>/city-river-jamsil.native.scn --capture native.png
//! ```
//!
//! `.bare.scn` has no river bus, to show what the swap covers.
use seoul_port::material::Surfaces;
use seoul_port::oracle::read;
use seoul_port::scene::materials::LightMode;
use seoul_port::scene::riverbus::RiverBus;
use seoul_port::scene::world::stage::Stage;
use seoul_port::scn::Packet;
use std::collections::HashSet;

fn main() {
    for base in std::env::args().skip(1) {
        let packet = std::fs::read(format!("{base}.scn")).unwrap();
        let input = read(&mut std::fs::read(format!("{base}.river")).unwrap().as_slice());
        let eye: [f64; 3] = input["eye"].nums().try_into().unwrap();
        let mode = match input["mode"].text() {
            "night" => LightMode::Night,
            "dusk" => LightMode::Dusk,
            _ => LightMode::Day,
        };
        let (kit, mut stage, mut bus) = (Surfaces::open(), Stage::default(), RiverBus::default());
        bus.update(&mut stage, &kit, eye, input["clock"].num(), mode, input["low"].bool());
        let mut whole = stage.whole();
        whole.draws.retain(|d| d.visible);
        let objects: HashSet<u64> = input["objects"].nums().into_iter().map(|v| v as u64).collect();
        for (name, models) in [("bare", &[][..]), ("native", std::slice::from_ref(&whole))] {
            let mut p = Packet::read(&packet);
            let (gone, came, missing) = p.swap(&objects, models, &kit);
            std::fs::write(format!("{base}.{name}.scn"), p.write()).unwrap();
            println!("{base} {name}: {gone} draws out, {came} in");
            if !missing.is_empty() {
                println!("  materials not in the packet: {}", missing.join(", "));
            }
        }
    }
}
