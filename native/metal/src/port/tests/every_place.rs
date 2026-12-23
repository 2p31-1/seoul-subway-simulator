//! 모든 노선을 양방향으로 처음부터 끝까지 옮겨 가며 앱과 같은 장면(선로, 역,
//! 땅, 도시, 열차)을 만든다. 등록하지 않은 재질처럼 앱을 멈추게 하는 자리를 찾는다.
//! 웹과의 비교는 하지 않는다. 오래 걸리므로 평소에는 건너뛴 시험(ignored)으로 센다.
//! `PLACES=K1S,Kc cargo test --release -p seoul-port --features oracle --test every_place -- --ignored --nocapture`
#![cfg(feature = "oracle")]
use seoul_port::course::Course;
use seoul_port::scene::world::RailWorld;
use seoul_port::scene::world::stage::Stage;
use seoul_port::scene::world::view::Mode;
use seoul_port::seoul::environment::{Preferences, Quality, environmental_start};
use seoul_port::seoul::network::{Database, departure, seoul_network};
use seoul_port::simulation::{self, Phase, Simulation};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

const NOON: f64 = 1_790_000_000_000.;
/// 지하에서도 앞쪽 330 m와 뒤쪽 105 m까지 만들므로 빠지는 칸이 없다.
const STEP: f64 = 300.;

#[test]
#[ignore = "takes minutes for each line"]
fn every_place_of_every_line_can_be_built() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}public"));
    let db = Database::read(&std::fs::read(format!("{root}public/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let wanted = std::env::var("PLACES").ok();
    let mut failed = vec![];
    for line in net.iter() {
        if wanted.as_ref().is_some_and(|w| !w.split(',').any(|w| w == line.code)) {
            continue;
        }
        for dir in [1., -1.] {
            let n = line.stops.len();
            // 끝 역이 타는 곳이 아닌 노선은 다음 역에서 떠난다.
            let sim = (0..n).map(|i| if dir > 0. { i } else { n - 1 - i }).find_map(|i| {
                catch_unwind(AssertUnwindSafe(|| {
                    let (plan, tracks) = departure(&db, &line.code, i, dir, None, None);
                    let course = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
                    Simulation::new(course, Arc::new(plan), simulation::Mode::Drive).ok()
                }))
                .ok()
                .flatten()
            });
            let mut sim = sim.unwrap_or_else(|| panic!("{} {dir}: no trip", line.code));
            let prefs = Preferences { quality: Quality::High, shake: false, ..Preferences::default() };
            sim.environment_start = environmental_start(&prefs, 0., NOON, None);
            let course = sim.course.clone();
            let c = &*course;
            // 하늘에서 볼 때는 더 멀리까지 만든다. 역마다 한 번씩 본다.
            let mut places: Vec<(f64, Mode)> = vec![];
            let mut d = 0.;
            while d < c.length {
                places.push((d, Mode::Cab));
                d += STEP;
            }
            places.extend(c.stations.iter().map(|s| (s.d.clamp(0., c.length), Mode::Drone)));
            places.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (count, before) = (places.len(), failed.len());
            // 이어서 달리는 장면과, 그 자리에서 막 시작한 장면. 앞서 지난 역이
            // 등록해 둔 재질 덕에 넘어가는 자리는 새로 연 장면에서만 드러난다.
            for fresh in [false, true] {
                let mut open: Option<(RailWorld, Stage)> = None;
                let mut now = 1e6;
                for &(d, mode) in &places {
                    place(&mut sim, d);
                    now += 250.;
                    let made = catch_unwind(AssertUnwindSafe(|| {
                        let (mut world, mut stage) = open.take().filter(|_| !fresh).unwrap_or_else(|| {
                            let mut stage = Stage::default();
                            (RailWorld::open(&sim, &net, Mode::Cab, 16. / 9., &mut stage).unwrap(), stage)
                        });
                        world.switch_to(&sim, mode, &mut stage);
                        world.render(&sim, &prefs, now, 0., true, &mut stage);
                        // 화면에 그릴 때 찾는 재질도 모두 있어야 한다.
                        for (key, tinted) in stage.materials.drain(..) {
                            if tinted { drop(world.kit.vertex_material(key)) } else { drop(world.kit.material(key)) }
                        }
                        (world, stage)
                    }));
                    match made {
                        Ok(made) => open = Some(made),
                        Err(_) => {
                            let near = c.stations.iter().min_by(|a, b| (a.d - d).abs().total_cmp(&(b.d - d).abs())).unwrap();
                            let how = if fresh { "새로 연 장면" } else { "이어 달린 장면" };
                            failed.push(format!("{} {dir} {d:.0} m ({} {:+.0} m, {how})", line.code, near.stop.name, d - near.d));
                        }
                    }
                }
            }
            println!("{} {dir}: {:.1} km, {count}곳, 실패 {}", line.code, c.length / 1000., failed.len() - before);
        }
    }
    assert!(failed.is_empty(), "만들지 못한 곳 {}: {failed:#?}", failed.len());
}

/// 열차를 달리는 채로 `d`에 옮긴다.
fn place(sim: &mut Simulation, d: f64) {
    let course = sim.course.clone();
    sim.position = d;
    sim.elapsed += 3.;
    (sim.speed, sim.accel, sim.notch, sim.buzzer, sim.stage) = (12., 0., 0, 0., 1.);
    let here = sim.calls.iter().rposition(|i| course.stations[*i].d <= d + 1.25).unwrap_or(0);
    sim.current = sim.calls[here];
    sim.target = sim.calls.get(here + 1).copied().unwrap_or(sim.last);
    (sim.phase, sim.doors) = (Phase::Driving, 0.);
    if let Some(changeover) = &mut sim.changeover {
        changeover.update(d, true);
    }
    sim.update_brakes(0.);
}
