//! Build the whole ported scene at the poses `crowd-base.mjs` has recorded
//! and compare everyone in it with the web: the walkers each street tile
//! owns, the exits each station registers, and what is drawn of them.
//!
//! ```sh
//! node scripts/port/crowd-base.mjs poses.json <dir>
//! cargo run --release -p seoul-port --features oracle --example crowd-world -- poses.json <dir> [pose...]
//! ```
//!
//! Poses must not use `aim` or `spot`, which move the camera by hand.
#[path = "crowd/shared.rs"]
#[allow(dead_code)]
mod shared;
use shared::{difference, exit};

use seoul_port::course::Course;
use seoul_port::lines::{Network, Stop};
use seoul_port::material::{Mat, mat};
use seoul_port::model::{Draw, Model, Shape};
use seoul_port::oracle::{Value, read};
use seoul_port::scene::platform_access::platform_exits;
use seoul_port::scene::street_walkers::Walker;
use seoul_port::scene::world::RailWorld;
use seoul_port::scene::world::stage::Stage;
use seoul_port::scene::world::view::Mode;
use seoul_port::seoul::environment::{Preferences, Quality, Weather, environmental_start};
use seoul_port::seoul::network::{Database, boardable, departure, seoul_network};
use seoul_port::simulation::{self, Phase, Simulation};
use serde_json::Value as J;
use std::collections::BTreeMap;
use std::sync::Arc;

const RIDERS: Mat = mat("riders");

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [poses, dir, wanted @ ..] = &args[..] else { panic!("crowd-world <poses.json> <dir> [pose...]") };
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let poses: Vec<J> = serde_json::from_slice(&std::fs::read(poses).unwrap()).unwrap();
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let mut failed = 0;
    for p in &poses {
        let id = p["id"].as_str().unwrap();
        if !wanted.is_empty() && !wanted.iter().any(|w| w == id) {
            continue;
        }
        let web = read(&mut std::fs::read(format!("{dir}/{id}.port")).unwrap().as_slice());
        let same = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| compare(&db, &net, id, p, &web)));
        failed += usize::from(!same.unwrap_or(false));
    }
    println!("{failed} poses differ");
    std::process::exit(i32::from(failed > 0));
}

/// The rules of `resolve` and `arrange` in js/host/index.js.
fn compare(db: &Arc<Database>, net: &Arc<Network>, id: &str, p: &J, web: &Value) -> bool {
    let text = |k: &str| p[k].as_str().unwrap_or("");
    let num = |k: &str| p[k].as_f64().unwrap_or(0.);
    let (route, dir) = (text("route"), p["dir"].as_f64().unwrap_or(1.));
    let line = net.iter().find(|l| l.code == route).unwrap();
    let stops = &line.stops;
    let named = |s: &Stop| s.name == text("station") || s.code == text("station");
    let at = stops.iter().position(|s| named(s) && boardable(route, &s.name)).unwrap();
    let ring = (route == "K2").then(|| stops.len() as i64 - 1);
    let back = |i: i64| ring.map_or(i - dir as i64, |n| (i - dir as i64).rem_euclid(n));
    let mut from = at as i64;
    if num("offset") < -1.25 || ring.is_some() || at == if dir == 1. { stops.len() - 1 } else { 0 } {
        from = back(from);
        while !boardable(route, &stops[from as usize].name) {
            from = back(from);
        }
    }
    let (plan, tracks) = departure(db, route, from as usize, dir, None, Some(p["vehicle"].as_str().unwrap_or("312025")));
    let course = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
    let mut sim = Simulation::new(course.clone(), Arc::new(plan), simulation::Mode::Drive).unwrap_or_else(|_| panic!("{id}: terminal"));
    let prefs = Preferences {
        quality: if text("quality") == "low" { Quality::Low } else { Quality::High },
        time: p["time"].as_str().unwrap_or("12:00").into(),
        weather: Weather::parse(text("weather")).unwrap_or(Weather::Clear),
        shake: false,
        ..Preferences::default()
    };
    let noon = p["now"].as_f64().expect("a pose needs `now`, in milliseconds");
    sim.environment_start = environmental_start(&prefs, 0., noon, None);
    let mode = match text("view") {
        "passenger" => Mode::Passenger,
        "window" => Mode::Window,
        "exterior" => Mode::Exterior,
        "front" => Mode::Front,
        "drone" => Mode::Drone,
        _ => Mode::Cab,
    };
    let mut stage = Stage::default();
    let mut world = RailWorld::open(&sim, net, Mode::Cab, 16. / 9., &mut stage).unwrap();

    // The web draws the first station before the tool moves the train on.
    let mut now = 1e6;
    world.render(&sim, &prefs, now, 0., true, &mut stage);

    let (code, name) = (&stops[at].code, &stops[at].name);
    let d = course.stations[sim.current].d - 0.1;
    let marker = course.stations.iter().find(|s| s.stop.code == *code && s.d >= d);
    let marker = marker.or_else(|| course.stations.iter().find(|s| s.stop.name == *name)).unwrap();
    sim.position = (marker.d + num("offset")).clamp(0., course.length);
    sim.elapsed = 3.;
    sim.environment_start -= 3000.;
    (sim.speed, sim.accel, sim.notch, sim.buzzer, sim.stage) = (num("speed") / 3.6, 0., 0, 0., 1.);
    let here = sim.calls.iter().rposition(|i| course.stations[*i].d <= sim.position + 1.25).unwrap_or(0);
    sim.current = sim.calls[here];
    sim.target = sim.calls.get(here + 1).copied().unwrap_or(sim.last);
    let stopped = num("speed") == 0. && (course.stations[sim.current].d - sim.position).abs() <= 1.25;
    let doors = p["doors"].as_bool().unwrap_or(false);
    sim.phase = if !stopped { Phase::Driving } else if doors { Phase::Open } else { Phase::Closed };
    sim.doors = f64::from(stopped && doors);
    let position = sim.position;
    if let Some(changeover) = &mut sim.changeover {
        changeover.update(position, true);
    }
    sim.update_brakes(0.);
    world.switch_to(&sim, mode, &mut stage);
    world.view.aim(-num("yaw").to_radians(), num("pitch").to_radians());
    now += 125.;
    let (mut unloading, end) = (0., p["end"].as_bool().unwrap_or(false));
    world.render(&sim, &prefs, now, unloading, true, &mut stage);
    if end {
        (sim.phase, sim.doors) = (Phase::End, 1.);
    }
    let mut t = 0.;
    while t < num("seconds") {
        if end {
            sim.elapsed += 0.125;
            unloading += 0.125;
        } else {
            sim.step(0.125);
        }
        now += 125.;
        world.render(&sim, &prefs, now, unloading, true, &mut stage);
        t += 0.125;
    }
    now += 125.;
    world.render(&sim, &prefs, now, unloading, true, &mut stage);

    let mut faults: Vec<String> = vec![];
    let last = web["frames"].list().last().unwrap();
    for (what, ours, theirs) in [("position", sim.position, &last["position"]), ("elapsed", sim.elapsed, &last["elapsed"])] {
        if ours.to_bits() != theirs.num().to_bits() {
            faults.push(format!("{what} {ours} instead of {}", theirs.num()));
        }
    }
    let eye = web["street"]["eye"].vec3();
    if world.view.eye.position != eye {
        faults.push(format!("eye {:?} instead of {eye:?}", world.view.eye.position));
    }

    // Exits. The web keeps those of stations it has dropped, as we do.
    let theirs: BTreeMap<usize, _> =
        last["exits"].list().iter().map(|e| (e.list()[0].num() as usize, e.list()[1].list().iter().map(exit).collect::<Vec<_>>())).collect();
    let mut exits = 0;
    for st in &course.stations {
        let ours = platform_exits(&course, st);
        let none = vec![];
        let theirs = theirs.get(&st.index).unwrap_or(&none);
        exits += theirs.len();
        if *ours != *theirs {
            faults.push(format!("exits of {}: {ours:?} instead of {theirs:?}", st.stop.name));
        }
    }

    // Sidewalks, whatever order the tiles came in.
    let mut theirs: Vec<Vec<Walker>> = web["tiles"].list().iter().map(|t| t.list().iter().map(Walker::read).collect()).collect();
    let (tiles, walkers) = (theirs.len(), theirs.iter().map(Vec::len).sum::<usize>());
    for ours in world.walkers() {
        match theirs.iter().position(|t| t == ours) {
            Some(i) => {
                theirs.swap_remove(i);
            }
            None => faults.push(format!("a street tile with {} walkers the web does not have{}", ours.len(), nearest(ours, &theirs))),
        }
    }
    for left in &theirs {
        faults.push(format!("missing a street tile with {} walkers", left.len()));
    }

    let whole = stage.whole();
    let people = |d: &&Draw| {
        // The ball all parts of a pedestrian are made of.
        let ball = matches!(&d.shape, Shape::Standard(g) if g.vertices.len() == 48);
        d.material == RIDERS || (d.material == Mat::BASE && !d.culled && ball && !d.instances.is_empty())
    };
    let mut ours: Vec<Draw> = whole.draws.iter().filter(people).cloned().collect();
    for d in &mut ours {
        d.morph_weights.truncate(d.instances.len() * 4);
        d.instances = d.instances.clone();
    }
    let list = web["web"].list();
    if ours.len() != list.len() {
        faults.push(format!("{} draws of people instead of {}", ours.len(), list.len()));
    }
    let mut drawn = 0;
    for w in list {
        let Value::F32(v) = &w["instances"] else { panic!("instances") };
        let name = w["name"].text();
        drawn += v.len() / 15;
        let mut best = (0..ours.len()).map(|i| (check(w, &whole, &ours[i]), i)).min_by_key(|b| b.0.len());
        if let Some((d, i)) = best.take() {
            ours.swap_remove(i);
            if !d.is_empty() {
                faults.push(format!("{name} x {}: {}", v.len() / 15, d.join(", ")));
            }
        }
    }
    println!(
        "{id}: {exits} exits, {walkers} walkers on {tiles} tiles, {} draws of {drawn} instances: {}",
        list.len(),
        if faults.is_empty() { "identical" } else { "DIFFERENT" }
    );
    faults.iter().for_each(|f| println!("  {f}"));
    world.dispose(&mut stage);
    faults.is_empty()
}
/// The first walker that differs from the closest tile of the web.
fn nearest(ours: &[Walker], theirs: &[Vec<Walker>]) -> String {
    let like = |t: &&Vec<Walker>| t.iter().zip(ours).filter(|(a, b)| a == b).count();
    let Some(close) = theirs.iter().filter(|t| t.len() == ours.len()).max_by_key(like) else { return String::new() };
    let pair = close.iter().zip(ours).find(|(a, b)| a != b);
    pair.map_or(String::new(), |(web, own)| format!("\n    {own:?}\n    {web:?}"))
}
/// `difference`, but pedestrians may come in any order: the web lists them
/// by tile as the tiles were built.
fn check(w: &Value, whole: &Model, d: &Draw) -> Vec<&'static str> {
    let mut out = difference(w, whole, d);
    if d.material != RIDERS && out.contains(&"instances") {
        let Value::F32(v) = &w["instances"] else { panic!("instances") };
        let sorted = |v: &[f32]| {
            let mut v: Vec<Vec<u32>> = v.chunks(15).map(|c| c.iter().map(|f| f.to_bits()).collect()).collect();
            v.sort();
            v
        };
        if sorted(v) == sorted(bytemuck::cast_slice(&d.instances)) {
            out.retain(|n| *n != "instances");
        }
    }
    out
}
