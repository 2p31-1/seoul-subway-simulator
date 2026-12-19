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
use seoul_port::course::Course;
use seoul_port::oracle::{self, Value, course, read};
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::signal_traffic::{Estimates, SignalState};
use seoul_port::scene::verge::{VergeLand, set_verge_land};
use seoul_port::scene::way::track_section;
use seoul_port::scn::Packet;
use seoul_port::seoul::network::{Database, departure};
use seoul_port::seoul::service::{Call, Service, SignalTrain};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

static UNKNOWN: AtomicUsize = AtomicUsize::new(0);
/// The answers of the web terrain by the bits of the place.
fn answers<const N: usize>(v: &Value) -> impl Fn([f64; N]) -> Option<f64> + Send + Sync + 'static {
    let bits = |p: &[f64]| p.iter().map(|n| (n + 0.).to_bits()).collect::<Vec<_>>();
    let known: HashMap<_, _> = v.nums().chunks_exact(N + 1).map(|r| (bits(&r[..N]), r[N])).collect();
    move |place| {
        let found = known.get(&bits(&place)).copied();
        if found.is_none() {
            UNKNOWN.fetch_add(1, Ordering::Relaxed);
        }
        found
    }
}
/// Line 2 with its other roads at Seongsu. The web finds them through the
/// track object, so they are not in the input.
fn junction(input: &Value) -> Option<Arc<Course>> {
    let line = oracle::line(&input["line"]);
    if line.code != "K2" && line.code != "K2S" {
        return None;
    }
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../public/data/seoul.json");
    let db = Database::read(&std::fs::read(file).unwrap()).unwrap();
    let (_, tracks) = departure(&db, &line.code, 0, 1., None, None);
    let mut track = oracle::track(&input["track"]);
    track.seongsu = tracks[&line.code][0].seongsu.clone();
    // The roads are made on first use and need the database.
    std::mem::forget(db);
    let (code, track) = (line.code.clone(), Arc::new(track));
    Some(Arc::new(Course::new(&Arc::new(line), input["dir"].num(), &[(code, [track.clone(), track])].into())))
}
fn calls(v: &Value) -> Vec<Call> {
    v.list().iter().map(|c| Call::new(c[0].num(), c[1].num(), c[2].num())).collect()
}
fn service(v: &Value) -> Service {
    let train = |t: &Value| SignalTrain { calls: calls(&t["calls"]), reverse: t["reverse"].bool(), express: t["express"].bool() };
    Service {
        opposing: v["opposing"].list().iter().map(calls).collect(),
        signal_trains: v["signal"].some().map(|l| l.list().iter().map(train).collect()),
        ..Service::default()
    }
}

fn main() {
    let base = std::env::args().nth(1).expect("path of the pose without its extension");
    let packet = std::fs::read(format!("{base}.scn")).unwrap();
    let input = read(&mut std::fs::read(format!("{base}.port")).unwrap().as_slice());
    let course = junction(&input).unwrap_or_else(|| course(&input));
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let asked = &input["asked"];
    if asked["ground"].some().is_some() {
        let (clear, ground, pier) = (answers(&asked["plantingClear"]), answers(&asked["ground"]), answers(&asked["railPierClear"]));
        set_verge_land(
            &course,
            VergeLand {
                planting_clear: Box::new(move |x, z, w| clear([x, z, w]) == Some(1.)),
                ground: Some(Box::new(move |x, z| ground([x, z]).unwrap_or(0.))),
                rail_pier_clear: Some(Box::new(move |x, z, r| pier([x, z, r]) != Some(0.))),
            },
        );
    }
    let s = &input["signal"];
    let service = s["service"].some().map(service);
    let estimates = Estimates::default();
    let signals = SignalState {
        course: &course,
        service: service.as_ref(),
        service_time: s["time"].num(),
        position: s["position"].num(),
        last: s["last"].num() as usize,
        current: s["current"].num() as usize,
        stopped: s["stopped"].bool(),
        closed: s["closed"].bool(),
        departure_time: s["departure"].some().map(Value::num),
        estimates: &estimates,
    };
    let mut objects = HashSet::new();
    let mut models: Vec<Model> = vec![];
    for chunk in input["chunks"].list() {
        objects.extend(chunk["objects"].nums().into_iter().map(|v| v as u64));
        let at = chunk["index"].num() * 60.;
        let start = Instant::now();
        let section = track_section(&course, &kit, at, at + 60.);
        let mut model = section.model;
        println!("chunk {at}: {} draws in {:.2} ms", model.draws.len(), start.elapsed().as_secs_f64() * 1000.);
        if let Some(mut lamps) = section.lamps {
            lamps.update(&signals);
            let heads = lamps.instances.len();
            model.draws[lamps.draw].instances = lamps.instances;
            println!("  {heads} signal lenses");
        }
        models.push(model);
    }
    println!("places the web did not ask about: {}", UNKNOWN.load(Ordering::Relaxed));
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
