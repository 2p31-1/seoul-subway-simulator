//! 기준 입력마다 이식한 장면 전체를 만들어 PMD1로 쓰고 걸린 시간을 적는다.
//! 웹과의 비교는 scripts/port/coverage.mjs run --native 가 한다.
//!
//! ```sh
//! cargo run --release -p seoul-port --features oracle --example world-scene -- <폴더> K3a-bridge K9a-hall
//! node scripts/port/coverage.mjs run K3a-bridge K9a-hall --native <폴더>
//! ```
use seoul_port::course::Course;
use seoul_port::pmd;
use seoul_port::scene::world::stage::Stage;
use seoul_port::scene::world::view::Mode;
use seoul_port::scene::world::RailWorld;
use seoul_port::seoul::environment::{Preferences, Quality, Weather, environmental_start};
use seoul_port::seoul::network::{Database, boardable, departure, seoul_network};
use seoul_port::simulation::{self, Phase, Simulation};
use serde_json::Value as J;
use std::sync::Arc;
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (dir, wanted) = args.split_first().expect("world-scene <폴더> <입력>...");
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let list = |name: &str| -> Vec<J> { serde_json::from_slice(&std::fs::read(format!("{root}scripts/port/{name}.json")).unwrap()).unwrap() };
    let inputs: Vec<J> = list("coverage-inputs").into_iter().chain(list("coverage-extra")).collect();
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    // SAFETY: nothing else runs yet.
    unsafe { std::env::set_var("PORT_DUMP", dir) };
    let mut failed = 0;
    for id in wanted {
        let p = inputs.iter().find(|p| p["id"] == id.as_str()).unwrap_or_else(|| panic!("{id}: no such input"));
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| scene(&db, &net, id, p)));
        failed += usize::from(made.is_err());
    }
    std::process::exit(i32::from(failed > 0));
}

fn scene(db: &Arc<Database>, net: &Arc<seoul_port::lines::Network>, id: &str, p: &J) {
    let text = |k: &str| p[k].as_str().unwrap_or("");
    let num = |k: &str| p[k].as_f64().unwrap_or(0.);
    let (route, dir) = (text("route"), num("dir"));
    let line = net.iter().find(|l| l.code == route).unwrap();
    let stops = &line.stops;
    // The rules of `resolve` in js/host/index.js.
    let at = stops.iter().position(|s| (s.name == text("station") || s.code == text("station")) && boardable(route, &s.name)).unwrap();
    let last = if route == "K2" { stops.len() - 1 } else { stops.len() };
    let wrap = |i: i64| if route == "K2" { i.rem_euclid(last as i64) } else { i };
    let mut from = at as i64;
    if num("offset") < -1.25 || route == "K2" || at == if dir == 1. { stops.len() - 1 } else { 0 } {
        loop {
            from = wrap(from - dir as i64);
            if boardable(route, &stops[from as usize].name) {
                break;
            }
        }
    }
    let vehicle = p["vehicle"].as_str().unwrap_or("312025");
    let start = Instant::now();
    let (plan, tracks) = departure(db, route, from as usize, dir, None, Some(vehicle));
    let course = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
    let mut sim = Simulation::new(course.clone(), Arc::new(plan), simulation::Mode::Drive).unwrap_or_else(|_| panic!("{id}: terminal"));
    let prefs = Preferences {
        quality: Quality::High,
        time: text("time").into(),
        weather: Weather::parse(text("weather")).unwrap_or(Weather::Clear),
        shake: false,
        ..Preferences::default()
    };
    let noon = noon(text("date"));
    sim.environment_start = environmental_start(&prefs, 0., noon, None);
    let mode = match text("view") {
        "passenger" => Mode::Passenger,
        "window" => Mode::Window,
        "exterior" => Mode::Exterior,
        "front" => Mode::Front,
        "drone" => Mode::Drone,
        "free" => Mode::Free,
        "glide" => Mode::Glide,
        _ => Mode::Cab,
    };
    let mut stage = Stage::default();
    let mut world = RailWorld::open(&sim, net, Mode::Cab, 16. / 9., &mut stage).unwrap();
    let opened = start.elapsed();

    // The web draws the first station before the train is moved, and keeps
    // the tiles it has built there.
    let mut now = 1e6;
    world.render(&sim, &prefs, now, 0., true, &mut stage);

    // `arrange`
    let c = &*course;
    let (code, name) = (&stops[at].code, &stops[at].name);
    let d = c.stations[sim.current].d - 0.1;
    let marker = c.stations.iter().find(|s| s.stop.code == *code && s.d >= d).or_else(|| c.stations.iter().find(|s| s.stop.name == *name)).unwrap();
    sim.position = (marker.d + num("offset")).clamp(0., c.length);
    sim.elapsed = 3.;
    sim.environment_start -= 3000.;
    (sim.speed, sim.accel, sim.notch, sim.buzzer, sim.stage) = (num("speed") / 3.6, 0., num("notch") as i32, 0., 1.);
    let here = sim.calls.iter().rposition(|i| c.stations[*i].d <= sim.position + 1.25).unwrap_or(0);
    sim.current = sim.calls[here];
    sim.target = sim.calls.get(here + 1).copied().unwrap_or(sim.last);
    let stopped = num("speed") == 0. && (c.stations[sim.current].d - sim.position).abs() <= 1.25;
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

    let start = Instant::now();
    now += 250.;
    world.render(&sim, &prefs, now, 0., true, &mut stage);
    let first = start.elapsed();
    let mut frames = vec![];
    stage.take();
    for _ in 0..20 {
        now += 250.;
        let t = Instant::now();
        world.render(&sim, &prefs, now, 0., true, &mut stage);
        frames.push(t.elapsed().as_secs_f64() * 1e3);
    }
    frames.sort_by(f64::total_cmp);
    let whole = stage.whole();
    let vertices: usize = whole.draws.iter().map(|d| d.instances.len().max(1)).sum();
    println!(
        "{id}: 열기 {:.0} ms, 첫 장면 {:.0} ms, 멈춘 프레임 {:.2} ms, 그리기 {}, 물체 {vertices}, 20프레임 호출 {:?}",
        opened.as_secs_f64() * 1e3,
        first.as_secs_f64() * 1e3,
        frames[10],
        whole.draws.len(),
        stage.calls
    );
    // Opaque draws in one plane are settled by the order of their materials.
    let mut order: Vec<_> = stage.materials.iter().filter(|m| m.1).map(|m| m.0).collect();
    // Asked as the renderer does, at the first draw.
    order.iter().for_each(|m| drop((world.kit.vertex_material(*m), world.kit.made(*m, true))));
    order.sort_by_key(|m| world.kit.made(*m, true));
    let order: Vec<_> = order.into_iter().map(|m| world.kit.material(m).name.to_string()).collect();
    println!("{id}: 정점색 재질 {}", order.join(", "));
    pmd::dump(id, "world", None, &whole, &world.kit);
    world.dispose(&mut stage);
    assert!(stage.is_empty(), "{id}: models left behind");
}
/// Noon in Seoul on an ISO date, in milliseconds.
fn noon(date: &str) -> f64 {
    let n: Vec<i64> = date.split('-').map(|v| v.parse().unwrap()).collect();
    let [y, m, d] = n[..] else { panic!("date {date}") };
    let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let days = y * 365 + y / 4 - y / 100 + y / 400 + (m * 153 + 2) / 5 + d - 1 - 719468;
    ((days * 24 + 3) * 3600000) as f64
}
