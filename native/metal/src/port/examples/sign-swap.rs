//! Put the ported station signs into a web scene for the packet renderer:
//!
//! ```sh
//! node scripts/port/sign-base.mjs free-gangnam-platform <dir>
//! cargo run --release -p seoul-port --features oracle --example sign-swap -- <dir>/free-gangnam-platform
//! seoul-metal --headless --mute --scene <dir>/free-gangnam-platform.native.scn --capture native.png
//! ```
//!
//! Everything but the pictures comes from the web, so any difference on the
//! screen is one of the signs. Settings of materials and textures that
//! differ are listed, and so are signs only one side has. In `.marked.scn`
//! the same signs are plain magenta, to show which surfaces the swap covers.
use seoul_port::canvas::{Pen, canvas_map, css};
use seoul_port::course::Track;
use seoul_port::lines::Network;
use seoul_port::material::Surfaces;
use seoul_port::oracle::{Value, course, line, read};
use seoul_port::scene::signs::signs;
use seoul_port::scn::Packet;
use seoul_port::seoul::service::Service;
use std::collections::HashSet;
use std::process::ExitCode;
use std::sync::Arc;

fn main() -> ExitCode {
    let mut failed = false;
    for base in std::env::args().skip(1) {
        println!("{base}");
        failed |= !swap(&base);
    }
    if failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}
fn swap(base: &str) -> bool {
    let packet = std::fs::read(format!("{base}.scn")).unwrap();
    let input = read(&mut std::fs::read(format!("{base}.signs")).unwrap().as_slice());
    let mut c = course(&input);
    if let Some(calls) = input["calls"].some() {
        let times = calls.nums().into_iter().map(|i| (i as usize, Default::default())).collect();
        let track = Track { service: Some(Arc::new(Service { times, ..Service::default() })), ..(*c.track).clone() };
        Arc::get_mut(&mut c).unwrap().track = Arc::new(track);
    }
    let net: Network = input["network"].list().iter().map(|l| Arc::new(line(l))).collect();
    let (mut native, mut marked) = (Packet::read(&packet), Packet::read(&packet));
    let names: HashSet<String> = native.materials().into_iter().collect();
    let (mut good, mut seen) = (true, HashSet::new());
    for v in input["stations"].list() {
        let st = &c.stations[v["index"].num() as usize];
        let kit = Arc::new(Surfaces::default());
        let mut sheets = vec![];
        let mut s = signs(&kit, &c, st, &net, Box::new(|_: &Pen| ()), Some(&mut sheets));
        sheets.iter().for_each(|sheet| {
            sheet.paint(&kit);
        });
        if let [position, open, elapsed] = v["guide"].list() {
            // JSON has no infinity, the position at all but the next stop.
            let position = position.some().map_or(f64::INFINITY, Value::num);
            s.update_guide(position, open.num(), elapsed.num());
        }
        let (mut painted, mut unseen) = (0, vec![]);
        for sheet in &sheets {
            seen.insert(sheet.name().to_string());
            // The arrival board is compared with board.rs.
            if sheet.name().ends_with("_led") {
                continue;
            }
            let ours = kit.material(sheet.key);
            let Some(differences) = native.repaint(&ours) else {
                unseen.push(sheet.name());
                continue;
            };
            painted += 1;
            for d in differences {
                good = false;
                println!("  {} {d}", sheet.name());
            }
            let plain = canvas_map(sheet.width as f64, sheet.height as f64, |p, w, h| {
                p.set_fill_style(css("#f0f"));
                p.fill_rect(0., 0., w, h);
            });
            kit.edit(sheet.key, false, |m| m.map = Some(Arc::new(plain)));
            marked.repaint(&kit.material(sheet.key));
        }
        println!("  {}: {painted} signs, not in the scene: {}", st.stop.name, unseen.join(" "));
        // Signs of this station that only the web has.
        let prefix = sheets[0].name().split('_').next().unwrap().to_string() + "_";
        for name in names.iter().filter(|n| n.starts_with(&prefix) && !seen.contains(*n)) {
            good = false;
            println!("  {name} is not made here");
        }
    }
    std::fs::write(format!("{base}.native.scn"), native.write()).unwrap();
    std::fs::write(format!("{base}.marked.scn"), marked.write()).unwrap();
    good
}
