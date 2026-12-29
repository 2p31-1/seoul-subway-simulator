//! In a window the pieces of the scene arrive some frames after they were
//! asked for. Afterwards the scene must be the one that waits for each of
//! them, as the web does and as captures do.
use super::RailWorld;
use super::stage::Stage;
use super::view::Mode;
use crate::course::Course;
use crate::model::{Draw, Model, Shape};
use crate::scene::street_finish::{PANELS, SignSheet};
use crate::seoul::city::read;
use crate::seoul::environment::{Preferences, Quality, Weather, environmental_start};
use crate::seoul::network::{Database, departure, seoul_network};
use crate::simulation::{self, Phase, Simulation};
use std::collections::BTreeMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

const TRAFFIC: [&str; 5] = ["Seoul road vehicles", "Vehicle brake lamps", "Street lighting", "Headlamp pools", "shadow"];

/// All of a mesh as one number. The passengers' are made anew whenever they
/// are read, as the renderer keeps the only copy.
fn mesh(shape: &Shape) -> u64 {
    let mut h = DefaultHasher::new();
    match shape {
        Shape::Standard(g) => {
            let g = g.whole();
            bytemuck::cast_slice::<_, u8>(&g.vertices).hash(&mut h);
            g.indices.hash(&mut h);
            format!("{:?}{:?}", g.extra, g.groups).hash(&mut h);
        }
        Shape::Coach(g) => {
            bytemuck::cast_slice::<_, u8>(&g.vertices).hash(&mut h);
            g.indices.hash(&mut h);
        }
    }
    h.finish()
}
/// Everything the renderer reads of a draw, as one number. The threads take
/// places on the shared sheet of street signs in any order, so there it is
/// the text that counts.
fn digest(model: &Model, d: &Draw, mesh: u64, signs: &SignSheet) -> u64 {
    let mut h = DefaultHasher::new();
    mesh.hash(&mut h);
    if d.material == PANELS {
        for i in &d.instances {
            bytemuck::bytes_of(&i.columns).hash(&mut h);
            signs.label(i.color).hash(&mut h);
        }
    } else {
        bytemuck::cast_slice::<_, u8>(&d.instances).hash(&mut h);
    }
    let rest = (&d.instance_extra, &d.morph_weights, d.group, d.topology, d.order, d.layers, d.range);
    format!("{rest:?}{:?}", (d.vertex_colors, d.depth, d.cast_shadow, d.receive_shadow, d.culled)).hash(&mut h);
    let mut node = Some(d.node);
    while let Some(n) = node {
        model.nodes[n].local.elements.map(f64::to_bits).hash(&mut h);
        node = model.nodes[n].parent;
    }
    h.finish()
}
/// How often each draw is there, by the name of its material. Cars set out
/// when their road arrives, so the moving ones are some frames behind and
/// left out. Those and the people are the draws that are never culled.
fn draws(stage: &Stage, world: &RailWorld) -> BTreeMap<(String, u64), i32> {
    let (whole, mut out, mut meshes) = (stage.whole(), BTreeMap::new(), BTreeMap::new());
    for d in &whole.draws {
        let name = world.kit.material(d.material).name.to_string();
        if !d.culled && TRAFFIC.contains(&&*name) {
            continue;
        }
        let place = match &d.shape {
            Shape::Standard(g) => Arc::as_ptr(g).cast::<()>(),
            Shape::Coach(g) => Arc::as_ptr(g).cast(),
        };
        let mesh = *meshes.entry(place).or_insert_with(|| mesh(&d.shape));
        *out.entry((name, digest(&whole, d, mesh, &world.signs))).or_default() += 1;
    }
    out
}

/// Another setting or view every five seconds, and the usual ones again in
/// time for the next station.
fn turn(frame: usize, prefs: &mut Preferences) -> Option<Mode> {
    let (step, rest) = (frame / 300, frame % 300);
    if rest != 0 {
        return None;
    }
    match step {
        2 => prefs.terrain = false,
        3 => prefs.roads = false,
        4 => (prefs.terrain, prefs.weather) = (true, Weather::Rain),
        5 => (prefs.roads, prefs.cars) = (true, false),
        6 => return Some(Mode::Drone),
        7 => (prefs.weather, prefs.quality) = (Weather::Clear, Quality::Low),
        8 => return Some(Mode::Front),
        9 => (prefs.cars, prefs.quality) = (true, Quality::High),
        _ => (),
    }
    None
}

/// A ride from station to station, seen once with every piece in time and
/// once with pieces as late as the threads are behind a loop without pause.
fn ride(route: &str, station: &str, dir: f64, restless: bool) {
    let db = Database::read(&read("data/seoul.json").unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let line = net.iter().find(|l| l.code == route).unwrap();
    let from = line.stops.iter().position(|s| s.name == station).unwrap();
    let (plan, tracks) = departure(&db, route, from, dir, None, Some("312025"));
    let course = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
    let mut sim = Simulation::new(course, Arc::new(plan), simulation::Mode::Ride).unwrap_or_else(|_| panic!("terminal"));
    let mut prefs = Preferences { time: "12:00".into(), shake: false, quality: Quality::High, ..Preferences::default() };
    sim.environment_start = environmental_start(&prefs, 0., 1_773_975_600_000., None);
    let mut sides = [true, false].map(|whole| {
        let mut stage = Stage::default();
        let world = RailWorld::open(&sim, &net, Mode::Front, 16. / 9., &mut stage).unwrap();
        (whole, world, stage)
    });
    let (mut now, mut late, mut left) = (1e6, 0, false);
    for frame in 0.. {
        assert!(frame < 60 * 400, "{route} {station}: never arrives");
        let view = if restless { turn(frame, &mut prefs) } else { None };
        for (whole, world, stage) in &mut sides {
            if restless && frame % 300 == 0 {
                world.update_settings();
            }
            if let Some(view) = view {
                world.switch_to(&sim, view, stage);
            }
            world.render(&sim, &prefs, now, 0., *whole, stage);
        }
        late += usize::from(sides[1].1.pending() > 0);
        if left && sim.phase == Phase::Open {
            break;
        }
        left |= sim.phase == Phase::Driving;
        sim.step(1. / 60.);
        now += 1000. / 60.;
    }
    assert!(late > 60, "{route} {station}: nothing was late");
    let [once, later] = sides.each_mut().map(|(_, world, stage)| {
        world.render(&sim, &prefs, now + 250., 0., true, stage);
        draws(stage, world)
    });
    let mut other = once.clone();
    later.iter().for_each(|(k, n)| *other.entry(k.clone()).or_default() -= n);
    let mut names: BTreeMap<String, [i32; 2]> = BTreeMap::new();
    for ((name, _), n) in other {
        names.entry(name).or_default()[usize::from(n < 0)] += n.abs();
    }
    names.retain(|_, n| *n != [0; 2]);
    println!("{route} {station}: {} draws, pieces late in {late} frames, different {names:?}", once.len());
    assert!(names.is_empty(), "{route} {station}: only in time / only late {names:?}");
}

#[test]
fn late_pieces_leave_the_same_scene() {
    ride("K3", "옥수", 1., false);
    ride("K1", "서울역", 1., false);
    ride("K1", "남영", 1., true);
}
