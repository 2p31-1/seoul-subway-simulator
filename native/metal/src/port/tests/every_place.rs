//! 모든 노선을 양방향으로 처음부터 끝까지 옮겨 가며 앱과 같은 장면(선로, 역,
//! 땅, 도시, 열차)을 만든다. 등록하지 않은 재질처럼 앱을 멈추게 하는 자리를 찾는다.
//! 웹과의 비교는 하지 않는다. 오래 걸리므로 평소에는 건너뛴 시험(ignored)으로 센다.
//! 장면을 만드는 시험은 넷이다. 각역 정차, 급행처럼 다른 선로나 승강장을 쓰는 열차, 탈선과
//! 충돌, 걸어서 드나드는 출구. 뒤의 셋은 시각과 날씨를 바꿔 가며 만든다.
//! 넷 모두 이어서 달린 장면과 그 자리에서 막 연 장면을 따로 본다.
//! 다섯째 `every_stair_can_be_walked`는 승강장 계단을 실제 조작으로 끝까지 걸어 본다.
//! 계단 끝에 대합실이 없는 역은 실패하므로 `STOPS=상봉,청평`처럼 역을 고른다.
//! `a_blocked_way_is_found`는 일부러 벽을 세워 이 걷기가 막힌 길을 잡아내는지 본다.
//! 여섯째 `every_exit_can_be_entered`는 거리의 출구로 들어가 역 안에 닿고 되돌아 나오는지 본다.
//! `every_exit_can_be_walked`는 만들다 멈추는 자리만 찾고, 어디에 닿았는지는 보지 않는다.
//! `PLACES=K1S,Kc cargo test --release -p seoul-port --features oracle --test every_place -- --ignored --nocapture`
#![cfg(feature = "oracle")]
use seoul_port::course::{Course, Platform};
use seoul_port::geom::{Vector3, v3};
use seoul_port::lines::Network;
use seoul_port::material::{Material, Param, kind_name, mat, program_key};
use seoul_port::scene::concourse::{Hall, gate_lanes, hall_ways, platform_pair, station_hall, way_through_gates};
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::hall_places::{facing, hall_places, spot};
use seoul_port::scene::land::{Land, Surface};
use seoul_port::scene::other_lines::stop_level;
use seoul_port::scene::passages::Arrival;
use seoul_port::scene::passengers::gate_lines;
use seoul_port::scene::person::Controls;
use seoul_port::scene::platform_access::{PlatformExit, platform_exits};
use seoul_port::scene::clearance::Clearance;
use seoul_port::scene::seoul_land::{LandData, SeoulLand};
use seoul_port::scene::solids::{Solids, shells};
use seoul_port::scene::stations::arex_hall_cheongna::passage_end;
use seoul_port::scene::cityscape::beside_building;
use seoul_port::scene::subway_entrances::{Entry, at_entrance, doorstep, entrance_levels, entrances};
use seoul_port::scene::way::gap_at;
use seoul_port::scene::world::RailWorld;
use seoul_port::scene::world::stage::Stage;
use seoul_port::scene::world::view::Mode;
use seoul_port::seoul::environment::{Preferences, Quality, Weather, environmental_start};
use seoul_port::seoul::guro_profile::guro_local;
use seoul_port::seoul::map::l1::{road_kind, south_turn};
use seoul_port::seoul::network::{Database, departure, seoul_network};
use seoul_port::seoul::service::{Booking, available, corridor, read_runs, runs_file};
use seoul_port::simulation::{self, Cause, Phase, Simulation};
use seoul_port::texture::Image;
use seoul_shaders::program;
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

const NOON: f64 = 1_790_000_000_000.;
/// 지하에서도 앞쪽 330 m와 뒤쪽 105 m까지 만들므로 빠지는 칸이 없다.
const STEP: f64 = 300.;

/// 고른 노선마다 `each`를 부르고, 만들지 못한 곳을 모아 하나라도 있으면 실패한다.
fn every_line(each: impl Fn(&Arc<Database>, &Arc<Network>, &str, f64, &mut Vec<String>)) {
    for_lines(None, each);
}
/// 지정한 회귀 검사는 바깥의 PLACES로 대상이 줄거나 빈 시험이 되지 않게 한다.
fn for_lines(routes: Option<&[&str]>, each: impl Fn(&Arc<Database>, &Arc<Network>, &str, f64, &mut Vec<String>)) {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let wanted = std::env::var("PLACES").ok();
    let mut failed = vec![];
    for &key in routes.unwrap_or_default() {
        assert!(net.iter().any(|line| line.code == key), "없는 운행 계통 {key}");
    }
    for line in net.iter() {
        let selected = match routes {
            Some(keys) => keys.contains(&line.code.as_str()),
            None => wanted.as_ref().is_none_or(|w| w.split(',').any(|w| w == line.code)),
        };
        if !selected {
            continue;
        }
        for dir in [1., -1.] {
            each(&db, &net, &line.code, dir, &mut failed);
        }
    }
    assert!(failed.is_empty(), "만들지 못한 곳 {}: {failed:#?}", failed.len());
}
/// 각역에 서는 열차. 끝 역이 타는 곳이 아닌 노선은 다음 역에서 떠난다.
fn local(db: &Arc<Database>, net: &Network, key: &str, dir: f64) -> Simulation {
    let n = net.iter().find(|l| l.code == key).unwrap().stops.len();
    let sim = (0..n).map(|i| if dir > 0. { i } else { n - 1 - i }).find_map(|i| {
        catch_unwind(AssertUnwindSafe(|| {
            let (plan, tracks) = departure(db, key, i, dir, None, None);
            let course = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
            Simulation::new(course, Arc::new(plan), simulation::Mode::Drive).ok()
        }))
        .ok()
        .flatten()
    });
    let mut sim = sim.unwrap_or_else(|| panic!("{key} {dir}: no trip"));
    sim.environment_start = environmental_start(&noon(), 0., NOON, None);
    sim
}
fn noon() -> Preferences {
    Preferences { quality: Quality::High, shake: false, ..Preferences::default() }
}
/// 자리마다 시각과 날씨를 바꾼다. 둘의 수가 서로 나뉘지 않아 모든 짝이 나온다.
fn varied(i: usize) -> Preferences {
    Preferences { time: ["12:00", "23:00", "18:40", "03:00"][i % 4].into(), weather: Weather::ALL[i % 5], ..noon() }
}
fn scene(fresh: bool) -> &'static str {
    if fresh { "새로 연 장면" } else { "이어 달린 장면" }
}
/// 이어 달린 장면과 새로 연 장면에 든 시간(초). 어디를 줄일지 볼 때 쓴다.
#[derive(Default)]
struct Spent([f64; 2]);
impl Spent {
    fn add(&mut self, fresh: bool, since: Instant) {
        self.0[usize::from(fresh)] += since.elapsed().as_secs_f64();
    }
}
impl std::fmt::Display for Spent {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "이어서 {:.0}초, 새로 {:.0}초", self.0[0], self.0[1])
    }
}
fn near(c: &Course, d: f64) -> String {
    let near = c.stations.iter().min_by(|a, b| (a.d - d).abs().total_cmp(&(b.d - d).abs())).unwrap();
    format!("{d:.0} m ({} {:+.0} m)", near.stop.name, d - near.d)
}
/// 렌더러가 이 재질로 처음 그릴 때 찾는 셰이더와 그림 파일이 있어야 한다. 화면에 그린
/// 그림(canvas)은 재질을 만들 때 이미 그렸으므로 읽지 못하는 색은 거기서 멈춘다.
fn resolve(m: &Material) {
    let program = program_key(m);
    assert!(program::source(kind_name(m.lighting), &program).is_some(), "{}: 셰이더 {program}가 없다", m.name);
    let maps = [&m.map, &m.normal_map, &m.roughness_map, &m.metalness_map, &m.emissive_map, &m.alpha_map, &m.ao_map, &m.bump_map];
    let params = m.params.iter().filter_map(|(_, p)| if let Param::Texture(t) = p { Some(t) } else { None });
    for t in maps.into_iter().flatten().chain(params) {
        if let Image::File(path) = &t.image {
            let file = format!("{}/../../../assets/{path}", env!("CARGO_MANIFEST_DIR"));
            assert!(std::path::Path::new(&file).is_file(), "{}: 그림 {path}가 없다", m.name);
        }
    }
}
/// 한 장면을 만든다. 화면에 그릴 때 찾는 재질도 모두 있어야 한다.
fn draw(world: &mut RailWorld, stage: &mut Stage, sim: &Simulation, prefs: &Preferences, now: &mut f64, unloading: f64) {
    *now += 250.;
    world.render(sim, prefs, *now, unloading, true, stage);
    for (key, tinted) in stage.materials.drain(..) {
        let material = if tinted { world.kit.vertex_material(key) } else { world.kit.material(key) };
        resolve(&material);
    }
}
fn open(sim: &Simulation, net: &Arc<Network>) -> (RailWorld, Stage) {
    let mut stage = Stage::default();
    (RailWorld::open(sim, net, Mode::Cab, 16. / 9., &mut stage).unwrap(), stage)
}

/// 선로를 끝까지 지난다. 이어서 달리는 장면과, 그 자리에서 막 시작한 장면을 모두
/// 본다. 앞서 지난 역이 등록해 둔 재질 덕에 넘어가는 자리는 새로 연 장면에서만
/// 드러난다. 만든 자리 수를 돌려준다.
fn travel(sim: &mut Simulation, net: &Arc<Network>, prefs: impl Fn(usize) -> Preferences, name: &str, spent: &mut Spent, failed: &mut Vec<String>) -> usize {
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
    for fresh in [false, true] {
        let mut kept: Option<(RailWorld, Stage)> = None;
        let mut now = 1e6;
        for (i, &(d, mode)) in places.iter().enumerate() {
            let began = Instant::now();
            place(sim, d);
            let made = catch_unwind(AssertUnwindSafe(|| {
                let (mut world, mut stage) = kept.take().filter(|_| !fresh).unwrap_or_else(|| open(sim, net));
                world.switch_to(sim, mode, &mut stage);
                draw(&mut world, &mut stage, sim, &prefs(i), &mut now, 0.);
                (world, stage)
            }));
            match made {
                Ok(made) => kept = Some(made),
                Err(_) => failed.push(format!("{name} {}, {}", near(c, d), scene(fresh))),
            }
            spent.add(fresh, began);
        }
    }
    places.len()
}

#[test]
#[ignore = "takes minutes for each line"]
fn every_place_of_every_line_can_be_built() {
    every_line(|db, net, key, dir, failed| {
        let (mut sim, before, mut spent) = (local(db, net, key, dir), failed.len(), Spent::default());
        let count = travel(&mut sim, net, |_| noon(), &format!("{key} {dir}"), &mut spent, failed);
        println!("{key} {dir}: {:.1} km, {count}곳, {spent}, 실패 {}", sim.course.length / 1000., failed.len() - before);
    });
}

/// 급행선, 서울·경원 급행, 구로 착발, 오이도행, 중랑 통과처럼 선로나 승강장이 달라지는
/// 열차를 종류마다 하나씩, 가장 긴 것으로 달린다.
#[test]
#[ignore = "takes minutes for each line"]
fn every_place_of_every_service_can_be_built() {
    every_line(|db, net, key, dir, failed| {
        let shift = if key == "K9X" { 1 } else { 0 };
        let stops = &net.iter().find(|l| l.code == key).unwrap().stops;
        let mut kinds: BTreeMap<String, Booking> = BTreeMap::new();
        for day in [0., 1.].into_iter().filter(|_| available(key)) {
            let file = seoul_port::seoul::city::read(&format!("data/{}", runs_file(key, day))).unwrap();
            let runs = read_runs(&file, key).unwrap();
            for run in runs.iter().filter(|r| r.key == corridor(key) && r.dir == dir && r.calls.len() > 1) {
                let booking = Booking { run: run.clone(), at: 0, day, runs: runs.clone() };
                let stop = |i: f64| stops.get((i as usize).wrapping_sub(shift));
                let names: Vec<&str> = stops.iter().map(|s| s.name.as_str()).collect();
                let odd = [
                    guro_local(Some(&booking)).then_some("구로 착발"),
                    south_turn(key, &names, run),
                    road_kind(key, &names, run),
                    (key == "Kd" && run.calls.iter().any(|c| stop(c.station).is_some_and(|s| s.name == "오이도"))).then_some("오이도"),
                    run.calls.iter().skip(1).any(|c| c.arr == 0. && stop(c.station).is_some_and(|s| s.code == "K119")).then_some("중랑 통과"),
                ];
                let kind = [run.type_.as_str()].into_iter().chain(odd.into_iter().flatten()).collect::<Vec<_>>().join("·");
                // 예매하지 않은 열차가 이미 같은 선로를 지난다.
                if kind == "일반" || stop(run.calls[0].station).is_none() {
                    continue;
                }
                let best = kinds.entry(kind).or_insert_with(|| booking.clone());
                if best.run.calls.len() < run.calls.len() {
                    *best = booking;
                }
            }
        }
        let cars = ["312025", "311047", "5111", "312014"];
        let (before, mut count, mut spent) = (failed.len(), 0, Spent::default());
        for (i, (kind, booking)) in kinds.iter().enumerate() {
            let name = format!("{key} {dir} {kind} {}", booking.run.number);
            let made = catch_unwind(AssertUnwindSafe(|| {
                let index = booking.run.calls[0].station as usize - shift;
                let (plan, tracks) = departure(db, key, index, dir, Some(booking), key.starts_with("K1").then_some(cars[i % 4]));
                let course = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
                let mut sim = Simulation::new(course, Arc::new(plan), simulation::Mode::Drive).unwrap();
                let start = sim.plan.service.as_ref().map(|s| s.start);
                sim.environment_start = environmental_start(&noon(), 0., NOON, start);
                sim
            }));
            match made {
                Ok(mut sim) => {
                    let n = travel(&mut sim, net, varied, &name, &mut spent, failed);
                    println!("  {name}: {:.1} km, {n}곳", sim.course.length / 1000.);
                    count += n;
                }
                Err(_) => failed.push(format!("{name}: 떠나지 못함")),
            }
        }
        println!("{key} {dir}: 다른 열차 {}종, {count}곳, {spent}, 실패 {}", kinds.len(), failed.len() - before);
    });
}

/// 역마다 들어서는 자리와 다음 역 사이에서 탈선하거나 부딪치고, 구조대가 온 뒤
/// 달리던 열차로 되돌린다.
#[test]
#[ignore = "takes minutes for each line"]
fn every_accident_can_be_built() {
    every_line(|db, net, key, dir, failed| {
        let mut sim = local(db, net, key, dir);
        let course = sim.course.clone();
        let c = &*course;
        let mut places: Vec<f64> = c.stations.iter().skip(1).map(|s| s.d - 120.).collect();
        places.extend(c.stations.windows(2).map(|s| (s[0].d + s[1].d) / 2.));
        places.retain(|d| *d > 0. && *d < c.length);
        places.sort_by(f64::total_cmp);
        let mut kept: Option<(RailWorld, Stage)> = None;
        let (mut now, before, mut helped, mut spent) = (1e6, failed.len(), 0, Spent::default());
        for (fresh, (i, &d)) in [false, true].into_iter().flat_map(|fresh| places.iter().enumerate().map(move |p| (fresh, p))) {
            let began = Instant::now();
            place(&mut sim, d);
            sim.speed = [15., 24., 31.][i % 3];
            let (prefs, mut wreck) = (varied(i), sim.clone());
            let cause = if i % 2 == 0 { Cause::Overspeed } else { Cause::Collision };
            // 한 칸짜리 편성도 있다.
            let car = if i % 2 == 0 { 0 } else { i / 2 % 3 % c.line.train.count as usize };
            wreck.derail(cause, car, if i / 2 % 2 == 0 { 1. } else { -1. });
            assert!(wreck.derailment.is_some(), "{key} {dir} {d}: 사고가 나지 않음");
            let made = catch_unwind(AssertUnwindSafe(|| {
                let (mut world, mut stage) = kept.take().filter(|_| !fresh).unwrap_or_else(|| open(&sim, net));
                world.switch_to(&sim, Mode::Cab, &mut stage);
                draw(&mut world, &mut stage, &sim, &prefs, &mut now, 0.);
                world.crash(&mut wreck, &mut stage);
                let modes = [Mode::Cab, Mode::Passenger, Mode::Side, Mode::Top, Mode::Scene, Mode::Exterior, Mode::Drone];
                let mut views = modes.iter().cycle().skip(i);
                let mut look = |world: &mut RailWorld, stage: &mut Stage, wreck: &Simulation, unloading: f64| {
                    world.switch_to(wreck, *views.next().unwrap(), stage);
                    draw(world, stage, wreck, &prefs, &mut now, unloading);
                };
                look(&mut world, &mut stage, &wreck, 0.);
                for _ in 0..200 {
                    if wreck.phase == Phase::End {
                        break;
                    }
                    wreck.step(1.);
                    look(&mut world, &mut stage, &wreck, 0.);
                }
                assert!(wreck.phase == Phase::End, "사고가 끝나지 않음");
                for after in [0.2, 6., 40.] {
                    look(&mut world, &mut stage, &wreck, after);
                }
                let came = world.responders();
                world.restore(&mut stage);
                world.switch_to(&sim, Mode::Cab, &mut stage);
                draw(&mut world, &mut stage, &sim, &prefs, &mut now, 0.);
                (world, stage, came)
            }));
            match made {
                Ok((world, stage, came)) => {
                    kept = Some((world, stage));
                    helped += usize::from(came > 0);
                }
                Err(_) => failed.push(format!("{key} {dir} {} {cause:?}, {}", near(c, d), scene(fresh))),
            }
            spent.add(fresh, began);
        }
        println!("{key} {dir}: 사고 {}번, 구조대가 온 것 {helped}번, {spent}, 실패 {}", places.len() * 2, failed.len() - before);
    });
}

/// 역마다 승강장에 내려 보고, 출구마다 거리와 계단에 서서 몇 걸음 걷고 난다.
#[test]
#[ignore = "takes minutes for each line"]
fn every_exit_can_be_walked() {
    every_line(|db, net, key, dir, failed| {
        let mut sim = local(db, net, key, dir);
        let course = sim.course.clone();
        let c = &*course;
        let mut kept: Option<(RailWorld, Stage)> = None;
        let (mut now, before, mut count, mut spent) = (1e6, failed.len(), 0, Spent::default());
        // 역마다 그 역에서 막 시작한 장면으로도 걷는다. 앞 역이 등록해 둔 재질이 없다.
        for (fresh, (i, st)) in [false, true].into_iter().flat_map(|fresh| c.stations.iter().enumerate().map(move |s| (fresh, s))) {
            let began = Instant::now();
            place(&mut sim, st.d.clamp(0., c.length));
            let prefs = varied(i);
            let made = catch_unwind(AssertUnwindSafe(|| {
                let (mut world, mut stage) = kept.take().filter(|_| !fresh).unwrap_or_else(|| open(&sim, net));
                world.switch_to(&sim, Mode::Cab, &mut stage);
                world.switch_to(&sim, Mode::Free, &mut stage);
                draw(&mut world, &mut stage, &sim, &prefs, &mut now, 0.);
                let ways = world.ways(i);
                let walk = Controls { forward: true, ..Controls::default() };
                for to in &ways {
                    world.arrive(to.clone());
                    // 자리를 옮긴 뒤 두 번 그려야 둘레가 다 지어진다.
                    draw(&mut world, &mut stage, &sim, &prefs, &mut now, 0.);
                    draw(&mut world, &mut stage, &sim, &prefs, &mut now, 0.);
                    for _ in 0..90 {
                        world.step_flight(&sim, 1. / 30., walk);
                    }
                    draw(&mut world, &mut stage, &sim, &prefs, &mut now, 0.);
                }
                world.switch_to(&sim, Mode::Glide, &mut stage);
                draw(&mut world, &mut stage, &sim, &prefs, &mut now, 0.);
                (world, stage, ways.len())
            }));
            match made {
                Ok((world, stage, n)) => {
                    kept = Some((world, stage));
                    count += n;
                }
                Err(_) => failed.push(format!("{key} {dir} {}, {}", near(c, st.d), scene(fresh))),
            }
            spent.add(fresh, began);
        }
        println!("{key} {dir}: 걸은 자리 {count}곳, 역 {}, {spent}, 실패 {}", c.stations.len(), failed.len() - before);
    });
}

/// 계단 끝을 이만큼 남기고 거리로 나간 것까지 닿은 것으로 센다. 앱은 0.7 m 앞에 설 수 없으면 거리로
/// 보내고, 발이 닿는 폭 0.28 m와 한 번에 걷는 0.14 m가 더해져 1.12 m까지는 끝에서 막힌 것이다. 더 남았으면
/// 계단 도중에 걸린 것이다.
const NEARLY: f64 = 1.2;
/// 한 번 전진할 때마다 발의 오르내림을 잰다. 표본 사이의 내부 세부 이동은 포함하지 않는다.
#[derive(Default)]
struct Footsteps {
    frames: usize,
    rise: f64,
    fall: f64,
}
impl Footsteps {
    fn push(&mut self, from: f64, to: f64) {
        self.frames += 1;
        self.rise = self.rise.max(to - from);
        self.fall = self.fall.max(from - to);
    }
}
/// 계단 하나를 한 방향으로 걸은 결과.
struct Walk {
    way: &'static str,
    /// 목표까지 가장 가까이 간 거리.
    left: f64,
    /// 걷는 도중에 거리로 자리가 바뀌었다.
    passed: bool,
    /// 끝에 닿기 전에 서 있는 것에 막혀 자리가 바뀌었다.
    walled: bool,
    /// 걸은 줄. 가운데가 0이고, 옆줄은 너비의 몇 배만큼 비켰는지다.
    lane: f64,
    goal: f64,
    /// 자리가 바뀌었을 때 떠난 자리와 닿은 자리. 끝까지 걷고 나간 것과 도중에 옮겨진 것을 가린다.
    went: String,
    /// 거리로 나가기 전에 앞을 막고 서 있던 것. 나간 뒤에는 찾을 수 없다.
    by: String,
    steps: Footsteps,
    /// 역 중심에서 과거에 멈춘 지점까지의 거리에 가장 가까운 표본의 위치와 레일 위 발 높이.
    nearest: Option<(f64, f64)>,
}
impl Walk {
    fn good(&self) -> bool {
        self.left < 0.8 || self.passed && !self.walled && self.left <= NEARLY
    }
}
/// 승강장에서 계단 끝까지, 다시 계단 끝에서 승강장까지 앞으로 걷는다. 결과마다 `each`를 부른다.
/// 거리로 이어지는 계단은 걷는 도중에 자리가 바뀌면 닿은 것으로 센다. 그런 계단은 끝이 뚜껑
/// 아래에 있기도 하므로, 되돌아 걸을 때는 자리가 바뀌기 바로 전에 섰던 곳에서 떠난다. 거기서
/// 머리 위의 뚜껑이 아니라 앞에 선 벽이 막고 있었거나 계단 끝이 `NEARLY`보다 멀었으면 닿은 것으로 세지 않는다.
/// 한 출구에 계단과 에스컬레이터가 나란하면 가운데는 난간이다. 가운데로 못 가면 양쪽
/// 줄을 하나씩 걷고, 어느 한 줄도 못 가야 막힌 것이다.
fn walk_stair(world: &mut RailWorld, stage: &mut Stage, sim: &Simulation, now: &mut f64, e: &PlatformExit, probe: Option<(f64, f64)>, mut each: impl FnMut(&Walk, &RailWorld, &Stage)) {
    let course = sim.course.clone();
    let c = &*course;
    // 평평한 출구는 옆으로 난다. 길 가운데에서 떠난다.
    let ahead = if e.end_d == e.d { 0. } else { (e.end_d - e.d).signum() };
    let (foot, head) = ((e.d - ahead * 1.2, e.x, e.y), (e.end_d, e.end_x, e.end_y));
    let mut stood: Option<(f64, Vector3)> = None;
    for (way, from, to) in [("위아래로", foot, head), ("되돌아", head, foot)] {
        // 되돌아 걸을 때는 올라온 줄이 먼저다.
        let begun = stood.take();
        let first = begun.map_or(0., |(lane, _)| lane);
        let lanes = [first].into_iter().chain([0., -0.25, 0.25].into_iter().filter(|&lane| lane != first));
        let mut last = None;
        for lane in lanes {
            stood = None;
            let aside = lane * e.width;
            let [p, q] = [from, to].map(|(d, x, y)| if ahead == 0. { c.place(d + aside, x, y) } else { c.place(d, x + aside, y) });
            let start = begun.filter(|(at, _)| *at == lane).map_or(v3(p.x, p.y, p.z), |(_, at)| at);
            let mut arrive = |world: &mut RailWorld, at: Vector3| {
                let yaw = (at.x - q.x).atan2(at.z - q.z);
                world.arrive(Arrival { feet: v3(at.x, at.y + 0.1, at.z), yaw, d: from.0, way: None });
                draw(world, stage, sim, &noon(), now, 0.);
                draw(world, stage, sim, &noon(), now, 0.);
            };
            arrive(world, start);
            let mut first_step = None;
            let mut walk = Walk {
                way, left: f64::INFINITY, passed: false, walled: false, lane, goal: q.y, went: String::new(), by: String::new(),
                steps: Footsteps::default(), nearest: None,
            };
            for _ in 0..30 * 40 {
                let (eye, feet) = (world.view.flight.person.eye, world.view.flight.person.feet);
                if let Some((middle, previous)) = probe {
                    let mut d = middle;
                    for _ in 0..3 {
                        let f = c.frame(d);
                        d += (eye.x - f.x) * f.dx + (eye.z - f.z) * f.dz;
                    }
                    let error = |x: f64| (x - previous).abs();
                    if walk.nearest.is_none_or(|(x, _)| error(d - middle) < error(x)) {
                        walk.nearest = Some((d - middle, feet - c.frame(d).y));
                    }
                }
                walk.left = walk.left.min((eye.x - q.x).hypot(eye.z - q.z).max((feet - q.y).abs()));
                if walk.left < 0.8 {
                    break;
                }
                let yaw = (eye.x - q.x).atan2(eye.z - q.z);
                world.view.flight.person.yaw = yaw;
                world.step_flight(sim, 1. / 30., Controls { forward: true, ..Controls::default() });
                walk.steps.push(feet, world.view.flight.person.feet);
                let next = world.view.flight.person.eye;
                if lane == 0. && walk.steps.frames == 1 && probe.is_some_and(|(middle, _)| c.nearest(middle).stop.code == "913") {
                    first_step = Some((next, world.view.flight.person.feet));
                }
                walk.passed = (next.x - eye.x).hypot(next.z - eye.z) > 3.;
                if walk.passed {
                    let at = v3(eye.x, feet, eye.z);
                    let after = world.view.flight.person.feet;
                    let local = |x: f64, y: f64, z: f64| {
                        let mut d = e.d;
                        for _ in 0..20 {
                            let p = c.frame(d);
                            d += (x - p.x) * p.dx + (z - p.z) * p.dz;
                        }
                        let p = c.frame(d);
                        format!("({:+.2}, {:.2}, {:.2})", d - e.d, (z - p.z) * p.dx - (x - p.x) * p.dz, y - p.y)
                    };
                    walk.went = format!("{} -> {}", local(eye.x, feet, eye.z), local(next.x, after, next.z));
                    arrive(world, at);
                    world.step_flight(sim, 1. / 30., Controls::default());
                    walk.walled = world.view.flight.person.walled(yaw);
                    if walk.walled {
                        let found = [0.3, 0.6, 0.9].iter().flat_map(|t| around(world, stage, (at.x - yaw.sin() * t, at.z - yaw.cos() * t), 0.3));
                        let mut found: Vec<_> = found.collect();
                        found.sort();
                        found.dedup();
                        walk.by = found.join(", ");
                    }
                    stood = Some((lane, at));
                    break;
                }
            }
            let good = walk.good();
            // 최초 안착은 첫 전진 중에 일어난다. 전진 전 조준을 바꾸지 않고 둘을 합쳐 잰다.
            if let (Some((middle, _)), Some((placed, initial))) = (probe, first_step) {
                let f = c.frame(from.0);
                let (dx, dz) = (placed.x - start.x, placed.z - start.z);
                let (along, across) = (dx * f.dx + dz * f.dz, dz * f.dx - dx * f.dz);
                let result = if good { "통과" } else { "실패" };
                println!(
                    "{} {} 당산 {:+.2}m {way} 가운데 {result}, 안착과 첫 전진 뒤 변위 앞 {along:+.3}m 옆 {across:+.3}m 높이 {:+.3}m, 남은 거리 {:.2}m",
                    c.line.code,
                    c.dir,
                    e.d - middle,
                    initial - start.y,
                    walk.left
                );
                if !good {
                    blocked(world, c, middle, walk.goal);
                }
            }
            last = Some(walk);
            if good {
                break;
            }
        }
        each(&last.unwrap(), world, stage);
    }
}

/// 계단 도중에 거리로 나간 것은 통과가 아니다.
#[test]
fn leaving_halfway_up_a_stair_is_no_pass() {
    let walk = |left: f64, passed: bool, walled: bool| Walk { way: "위아래로", left, passed, walled, lane: 0., goal: 0., went: String::new(), by: String::new(), steps: Footsteps::default(), nearest: None };
    assert!(walk(0.7, false, false).good() && walk(1.1, true, false).good());
    assert!(!walk(1.1, false, false).good() && !walk(1.1, true, true).good());
    assert!(!walk(1.9, true, false).good() && !walk(4.8, true, false).good());
}

/// 승강장 계단을 모두 `walk_stair`로 걷는다.
#[test]
#[ignore = "역마다 1분쯤 걸린다"]
fn every_stair_can_be_walked() {
    let wanted = std::env::var("STOPS").ok();
    platform_walks(wanted.as_deref(), &[]);
}

/// 바뀐 두 역과 일반 대합실 목록에 들어가지 않는 9호선 세 역. 개화는 일반 열차만 간다.
#[test]
#[ignore = "양방향 계단과 통로를 실제로 걷는다"]
fn station_access_stairs() {
    platform_walks(None, &[
        ("Kh", "신둔도예촌", 1), ("K9", "당산", 8), ("K9X", "당산", 8),
        ("K9", "개화", 2), ("K9", "김포공항", 6), ("K9X", "김포공항", 6),
        ("K9", "가양", 3), ("K9X", "가양", 3),
    ]);
}

/// 가양에는 세 계단 모두 마지막 단 너머로 2.4m의 참이 있다. 이 구간에서는
/// 거리로 전환되어도 도착이 아니다. 실제로 참에 선 뒤 방향만 바꾸어 돌아온다.
fn gayang_landings(
    world: &mut RailWorld,
    stage: &mut Stage,
    sim: &Simulation,
    now: &mut f64,
    station: usize,
    exits: &[PlatformExit],
    failed: &mut Vec<String>,
) {
    let c = &*sim.course;
    let st = &c.stations[station];
    let label = format!("{} {} 가양", c.line.code, c.dir);
    let points = |e: &PlatformExit| {
        let ahead = (e.end_d - e.d).signum();
        let foot = c.place(e.d - 1.2 * ahead, e.x, e.y);
        let top = c.place(e.end_d + ahead, e.end_x, e.end_y);
        (v3(foot.x, foot.y, foot.z), v3(top.x, top.y, top.z))
    };
    let here = |world: &RailWorld| {
        let p = &world.view.flight.person;
        v3(p.eye.x, p.feet, p.eye.z)
    };
    let flat = |a: Vector3, b: Vector3| (a.x - b.x).hypot(a.z - b.z);
    let close = |a: Vector3, b: Vector3| flat(a, b) < 0.3 && (a.y - b.y).abs() < 0.1;
    let mut settle = |world: &mut RailWorld| {
        for _ in 0..2 {
            draw(world, stage, sim, &noon(), now, 0.);
        }
        for _ in 0..45 {
            world.step_flight(sim, 1. / 60., Controls::default());
        }
    };
    // 전환을 명시적으로 요구한 두 구간에서만 큰 위치 변화를 받아들인다.
    let go = |world: &mut RailWorld, goal: Vector3, name: &str, portal: bool| -> Result<(), String> {
        let mut steps = Footsteps::default();
        for _ in 0..30 * 14 {
            let a = here(world);
            world.view.flight.person.yaw = (a.x - goal.x).atan2(a.z - goal.z);
            world.step_flight(sim, 1. / 30., Controls { forward: true, ..Controls::default() });
            let b = here(world);
            if flat(a, b) > 3. || (a.y - b.y).abs() > 2. {
                return if portal { Ok(()) } else { Err(format!("{name} 조기 전환, 수평 {:.2}m 남음, 전환 전 발 {:.2}m", flat(a, goal), a.y)) };
            }
            steps.push(a.y, b.y);
            if !portal && close(b, goal) {
                println!(
                    "{label} {name} {}회 전진, 발 {:.3}m 목표차 {:+.3}m, 최대 상승 {:.3}m 하강 {:.3}m",
                    steps.frames,
                    b.y,
                    b.y - goal.y,
                    steps.rise,
                    steps.fall
                );
                return Ok(());
            }
        }
        blocked(world, c, st.d, goal.y);
        let a = here(world);
        Err(format!("{name} 미도착, 수평 {:.2}m 높이 {:+.2}m", flat(a, goal), a.y - goal.y))
    };
    let mut flights = [None; 3];
    let mut trips = 0;
    for (i, e) in exits.iter().enumerate() {
        let slot = if (e.d - st.d).abs() < st.half / 2. {
            1
        } else if e.d < st.d {
            0
        } else {
            2
        };
        flights[slot] = Some(i);
        if e.steps != 29. {
            failed.push(format!("{label} 계단 {i} {}단, 29단 필요", e.steps));
        }
        let (foot, top) = points(e);
        world.arrive(Arrival { feet: foot, yaw: facing(foot, top), d: e.d, way: None });
        settle(world);
        if !close(here(world), foot) {
            failed.push(format!("{label} 계단 {i} 출발점 밀림"));
            continue;
        }
        let round = go(world, top, &format!("계단 {i} 참"), false).and_then(|_| go(world, foot, &format!("계단 {i} 승강장"), false));
        match round {
            Ok(()) => trips += 1,
            Err(reason) => failed.push(format!("{label} {reason}")),
        }
    }
    println!("{label} 참 왕복 {trips}/3");
    if exits.len() != 3 || flights.contains(&None) {
        failed.push(format!("{label} 중앙과 양끝 계단 확인 불가"));
        return;
    }
    // 중앙 계단에서 거리로 나간 뒤 실제로 연결된 출구에서 돌아온다. 그 출구에서
    // 가장 가까운 계단이 중앙 계단이라는 보장은 없다.
    let mut street = || -> Result<(), String> {
        let e = &exits[flights[1].unwrap()];
        let (foot, top) = points(e);
        world.arrive(Arrival { feet: foot, yaw: facing(foot, top), d: e.d, way: None });
        settle(world);
        if !close(here(world), foot) {
            return Err("중앙 계단 출발점 밀림".into());
        }
        go(world, top, "출구로 가는 참", false)?;
        let beyond = v3(top.x + (top.x - foot.x), top.y, top.z + (top.z - foot.z));
        go(world, beyond, "참에서 거리로", true)?;
        let ways = world.ways(station);
        let origin = c.frame(st.d);
        let mine = entrances().filter(|e| e.station == st.stop.name && (origin.x - e.x).hypot(origin.z - e.z) < 500.);
        let (entry, pair) = mine.zip(ways.chunks_exact(2)).find(|(_, pair)| close(here(world), pair[0].feet)).ok_or("거리 출구가 맞지 않음")?;
        let name = if entry.exit.is_empty() { entry.node } else { entry.exit };
        settle(world);
        let v = 2.6 - entry.length / 2.;
        let mouth = v3(entry.x + entry.yaw.sin() * v, pair[0].feet.y, entry.z + entry.yaw.cos() * v);
        go(world, mouth, "거리에서 역으로", true)?;
        let (i, e) = exits.iter().enumerate().find(|(_, r)| (r.end_d - pair[1].d).abs() < 0.01).ok_or("출구와 연결된 계단 없음")?;
        if !close(here(world), pair[1].feet) {
            return Err(format!("출구 {name}의 연결 계단 {i}와 다름"));
        }
        settle(world);
        let at = here(world);
        let end = *pair[1].way.as_ref().and_then(|path| path.last()).ok_or("계단 참 경로 없음")?;
        println!("{label} 출구 {name} 재진입 계단 {i} 발 {:.3}m, 참에서 수평 {:.3}m 높이 {:+.3}m", at.y, flat(at, end), at.y - end.y);
        if !close(at, end) {
            return Err(format!("출구 {name} 재진입 후 계단 {i}의 참에 서지 못함"));
        }
        go(world, points(e).0, "재진입 뒤 승강장", false)
    };
    if let Err(reason) = street() {
        failed.push(format!("{label} 출구 왕복 {reason}"));
    }
}

/// 당산에서는 0.82m인 한 줄 안에 바로 세우면 최초 안착 반경 0.45m가 난간에 걸린다.
/// hall_places의 갈림길처럼 안내 기둥(1.70m)과 점형 블록(2.02~2.32m) 바깥에서
/// 출발한다. 양끝 네 줄 모두 대합실에서 승강장으로 내려갔다가 같은 줄로 올라간다.
fn dangsan_walks(world: &mut RailWorld, stage: &mut Stage, sim: &Simulation, now: &mut f64, middle: f64, exits: &[PlatformExit], failed: &mut Vec<String>) {
    const APPROACH: f64 = 2.55;
    // person.rs의 보행 반경과 점프 없이 오를 수 있는 최대 높이.
    const BODY: f64 = 0.22;
    const STRIDE: f64 = 0.6;
    let c = &*sim.course;
    let label = format!("{} {} 당산", c.line.code, c.dir);
    let here = |world: &RailWorld| {
        let p = &world.view.flight.person;
        v3(p.eye.x, p.feet, p.eye.z)
    };
    let flat = |a: Vector3, b: Vector3| (a.x - b.x).hypot(a.z - b.z);
    let mut sides = [0, 0];
    let mut trips = 0;
    for (i, e) in exits.iter().enumerate() {
        sides[usize::from(e.d > middle)] += 1;
        let run = e.end_d - e.d;
        if run.abs() < 1. || e.steps < 1. || e.end_y <= e.y {
            failed.push(format!("{label} 계단 {i} 경사 또는 단수 오류"));
            continue;
        }
        let side = run.signum();
        let d = e.end_d + side * APPROACH;
        let p = c.place(d, e.end_x, e.end_y);
        let q = c.place(e.d - side * APPROACH, e.x, e.y);
        let (head, foot) = (v3(p.x, p.y, p.z), v3(q.x, q.y, q.z));
        world.arrive(Arrival { feet: head, yaw: facing(head, foot), d, way: None });
        for _ in 0..2 {
            draw(world, stage, sim, &noon(), now, 0.);
        }
        for _ in 0..45 {
            world.step_flight(sim, 1. / 60., Controls::default());
        }
        let start = here(world);
        if !(flat(start, head) < 0.3 && (start.y - head.y).abs() < 0.1) {
            failed.push(format!("{label} 계단 {i} 참 바깥 안착 밀림 수평 {:.3}m 높이 {:+.3}m", flat(start, head), start.y - head.y));
            continue;
        }
        // 재배치나 줄 변경 없이 방향만 돌린다. 손잡이 위를 걷거나 같은 높이의
        // 대합실로 돌아가는 경로는 수평 위치가 맞아도 디딤판 높이에서 벗어난다.
        let mut at = d;
        let mut walk = |goal: Vector3, way: &str| -> Result<(), String> {
            let mut steps = Footsteps::default();
            let (mut drift, mut error) = (0_f64, 0_f64);
            for _ in 0..30 * 14 {
                let a = here(world);
                world.view.flight.person.yaw = (a.x - goal.x).atan2(a.z - goal.z);
                world.step_flight(sim, 1. / 30., Controls { forward: true, ..Controls::default() });
                let b = here(world);
                steps.push(a.y, b.y);
                if flat(a, b) > 3. || steps.rise > STRIDE || steps.fall > STRIDE {
                    return Err(format!("{way} 위치 급변 수평 {:.3}m 높이 {:+.3}m", flat(a, b), b.y - a.y));
                }
                for _ in 0..3 {
                    let f = c.frame(at);
                    at += (b.x - f.x) * f.dx + (b.z - f.z) * f.dz;
                }
                // 등록된 첫 단 앞면과 마지막 단 끝면 사이를 실제 단수로 나눈다.
                let t = ((at - e.d) / run).clamp(0., 1.);
                let tread = (t * e.steps).ceil();
                let y = e.y + (e.end_y - e.y) * tread / e.steps;
                let centre = c.place(at, e.x + (e.end_x - e.x) * t, y);
                let off = (b.x - centre.x).hypot(b.z - centre.z);
                let height = (b.y - centre.y).abs();
                if !(off + BODY <= e.width / 2. && height <= STRIDE) {
                    return Err(format!("{way} {:+.2}m 줄 중심에서 {off:.3}m, 디딤판 높이차 {:+.3}m", at - middle, b.y - centre.y));
                }
                drift = drift.max(off);
                error = error.max(height);
                if flat(b, goal) < 0.3 && (b.y - goal.y).abs() < 0.1 {
                    println!(
                        "{label} 계단 {i} 연속 {way} {}회 전진, 도착 높이차 {:+.3}m, 최대 옆 {drift:.3}m 디딤판 높이차 {error:.3}m 상승 {:.3}m 하강 {:.3}m",
                        steps.frames,
                        b.y - goal.y,
                        steps.rise,
                        steps.fall
                    );
                    return Ok(());
                }
            }
            Err(format!("{way} 미도착, 수평 {:.3}m 높이 {:+.3}m", flat(here(world), goal), here(world).y - goal.y))
        };
        let result = walk(foot, "하강").map_err(|reason| (reason, foot.y)).and_then(|_| walk(head, "상승").map_err(|reason| (reason, head.y)));
        match result {
            Ok(()) => trips += 1,
            Err((reason, target)) => {
                println!("{label} 계단 {i} 연속 {reason}");
                blocked(world, c, middle, target);
                failed.push(format!("{label} 계단 {i} 연속 {reason}"));
            }
        }
    }
    println!("{label} 연속 왕복 {trips}/8, 양끝 {sides:?}");
    if sides != [4, 4] {
        failed.push(format!("{label} 양끝 네 줄 누락 {sides:?}"));
    }
}

fn platform_walks(wanted: Option<&str>, checks: &[(&str, &str, usize)]) {
    static LAND: OnceLock<Arc<LandData>> = OnceLock::new();
    let keys: Vec<_> = checks.iter().map(|t| t.0).collect();
    for_lines((!keys.is_empty()).then_some(keys.as_slice()), |db, net, key, dir, failed| {
        let mut sim = local(db, net, key, dir);
        let course = sim.course.clone();
        let c = &*course;
        let mut missing: BTreeMap<_, _> = checks.iter().filter(|t| t.0 == key).map(|t| (t.1, t.2)).collect();
        for st in &c.stations {
            if wanted.as_ref().is_some_and(|w| !w.split(',').any(|w| w == st.stop.name)) {
                continue;
            }
            let expected = missing.remove(st.stop.name.as_str());
            if !checks.is_empty() && expected.is_none() {
                continue;
            }
            place(&mut sim, st.d.clamp(0., c.length));
            let (mut world, mut stage) = open(&sim, net);
            world.switch_to(&sim, Mode::Free, &mut stage);
            let mut now = 1e6;
            draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
            if let Some(hall) = station_hall(c, st).filter(|hall| hall.climb() < 0.) {
                // 땅이 낮아 짓지 못한 대합실. 계단 위가 막힌다.
                let land = SeoulLand::new(&course.map(), LAND.get_or_init(|| LandData::load().unwrap()), &Arc::new(Clearance::new(&course.map())));
                let covers: Vec<_> = (0..=8)
                    .map(|i| hall.place(c, hall.a + (hall.z + 5. - hall.a) * f64::from(i) / 8., (hall.left + hall.right) / 2., hall.y))
                    .map(|p| format!("{:.1}", land.ground(p.x, p.z) - p.y))
                    .collect();
                println!("{key} {dir} {} 대합실이 땅 위로 나옴: 바닥 {:.1} m, 땅까지 {}", st.stop.name, hall.y, covers.join(" "));
            }
            let exits = platform_exits(c, st);
            if exits.is_empty() {
                // 있던 계단이 사라져도 막힌 줄은 늘지 않는다. 앞뒤 기록을 견줄 때 보이게 적는다.
                println!("{key} {dir} {} 계단 없음", st.stop.name);
            }
            let (mut attempted, mut stuck) = (0, 0);
            for (i, e) in exits.iter().enumerate() {
                let probe = match (expected, st.stop.name.as_str(), i) {
                    (Some(_), "신둔도예촌", 0) => Some((st.d, 2.19 * dir)),
                    (Some(_), "당산", 0 | 7) => Some((st.d, 17.97 * (e.d - st.d).signum())),
                    _ => None,
                };
                walk_stair(&mut world, &mut stage, &sim, &mut now, e, probe, |walk, world, stage| {
                    let Walk { way, left, .. } = walk;
                    let how = match (walk.passed, walk.walled) {
                        (true, false) => format!("거리로 나감 (계단 끝까지 {left:.1} m)"),
                        (true, true) => format!("벽에 막혀 거리로 나감 (계단 끝까지 {left:.1} m)"),
                        _ => format!("남은 거리 {left:.1} m"),
                    };
                    let lane = if walk.lane == 0. { String::new() } else { format!(", 가운데는 막히고 {:+} 줄", walk.lane) };
                    println!("{key} {dir} {} 계단 {i} {way}: {how}{lane}", st.stop.name);
                    if walk.passed {
                        println!("    옮겨진 자리 (계단 발치에서): {}", walk.went);
                    }
                    if expected.is_some() {
                        attempted += 1;
                        let Footsteps { frames, rise, fall } = walk.steps;
                        let near = walk.nearest.map(|(d, y)| format!(", 관측 {d:+.2}m 발 {y:.2}m")).unwrap_or_default();
                        println!("  {frames}회 전진, 최대 상승 {rise:.3}m 하강 {fall:.3}m{near}");
                        if frames == 0 && walk.good() {
                            stuck += 1;
                            failed.push(format!("{key} {dir} {} 계단 {i} {way} 이동 없음", st.stop.name));
                        }
                    }
                    if !walk.good() {
                        stuck += 1;
                        blocked(world, c, st.d, walk.goal);
                        println!("    막은 것: {}{}", walk.by, blockers(world, stage));
                        failed.push(format!("{key} {dir} {} 계단 {i} {way} {left:.1} m", st.stop.name));
                    }
                });
            }
            if let Some(count) = expected {
                println!("{key} {dir} {} 승강장 길 {attempted}회 실패 {stuck}", st.stop.name);
                if attempted != 2 * exits.len() || attempted < 2 * count {
                    failed.push(format!("{key} {dir} {} 왕복 {attempted}회, 등록 {}개, 최소 {count}개", st.stop.name, exits.len()));
                }
                if st.stop.name == "가양" {
                    gayang_landings(&mut world, &mut stage, &sim, &mut now, st.index, &exits, failed);
                }
                if st.stop.name == "당산" {
                    dangsan_walks(&mut world, &mut stage, &sim, &mut now, st.d, &exits, failed);
                }
            }
        }
        for name in missing.keys() {
            failed.push(format!("{key} {dir} {name} 역 누락"));
        }
    });
}

/// 기흥역 용인경전철의 섬 한가운데 계단을 양방향 열차로 오르내린다. 선로 사이의 바닥이 계단 구멍을 덮으면
/// 두 단만 내려가고 멈춘다.
#[cfg(feature = "app-look")]
#[test]
fn the_stairs_at_giheung_lead_down() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let mut failed = vec![];
    for dir in [1., -1.] {
        let mut sim = local(&db, &net, "Kk", dir);
        let course = sim.course.clone();
        let c = &*course;
        let st = c.stations.iter().find(|st| st.stop.code == "Y110").unwrap();
        place(&mut sim, st.d.clamp(0., c.length));
        let (mut world, mut stage) = open(&sim, &net);
        world.switch_to(&sim, Mode::Free, &mut stage);
        let mut now = 1e6;
        draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
        let exits = platform_exits(c, st);
        assert!(!exits.is_empty(), "{dir}: 기흥에 계단이 없다");
        for (i, e) in exits.iter().enumerate() {
            walk_stair(&mut world, &mut stage, &sim, &mut now, e, None, |walk, world, stage| {
                if !walk.good() {
                    println!("{dir} 계단 {i} {}: 남은 거리 {:.1} m. {}{}", walk.way, walk.left, walk.by, blockers(world, stage));
                    blocked(world, c, st.d, walk.goal);
                    failed.push(format!("{dir} 계단 {i} {}", walk.way));
                }
            });
        }
    }
    assert!(failed.is_empty(), "막힌 자리: {failed:#?}");
}

/// 대림(7호선)의 승강장에서는 가운데 계단 말고도 남구로 쪽 끝의 계단을 오르내린다. 두 방향 모두 끝 벽 너머에 있고
/// 남구로 쪽으로 오른다.
#[cfg(feature = "app-look")]
#[test]
fn the_end_stairs_at_daerim_lead_towards_namguro() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let mut failed = vec![];
    for dir in [1., -1.] {
        let mut sim = local(&db, &net, "K7", dir);
        let course = sim.course.clone();
        let c = &*course;
        let st = c.stations.iter().find(|st| st.stop.code == "744").unwrap();
        let next = c.stations.iter().find(|st| st.stop.name == "남구로").unwrap();
        let ahead = (next.d - st.d).signum();
        place(&mut sim, st.d.clamp(0., c.length));
        let (mut world, mut stage) = open(&sim, &net);
        world.switch_to(&sim, Mode::Free, &mut stage);
        let mut now = 1e6;
        draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
        let exits = platform_exits(c, st);
        let ends: Vec<_> = exits.iter().filter(|e| (e.d - st.d) * ahead > st.half).collect();
        assert_eq!(ends.len(), 1, "{dir}: 끝 계단의 수");
        assert!((ends[0].end_d - ends[0].d) * ahead > 0., "{dir}: 끝 계단이 남구로 쪽으로 오르지 않는다");
        walk_stair(&mut world, &mut stage, &sim, &mut now, ends[0], None, |walk, world, stage| {
            if !walk.good() {
                println!("{dir} 끝 계단 {}: 남은 거리 {:.1} m. {}{}", walk.way, walk.left, walk.by, blockers(world, stage));
                failed.push(format!("{dir} {}", walk.way));
            }
        });
    }
    assert!(failed.is_empty(), "막힌 자리: {failed:#?}");
}

/// 대림(7호선)의 가운데 계단은 두 승강장 모두 남구로 쪽에 발치가 있고 신풍 쪽으로 오르며, 개찰구도 신풍 쪽에 있다.
#[cfg(feature = "app-look")]
#[test]
fn the_middle_stairs_at_daerim_lead_towards_sinpung() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let mut failed = vec![];
    for dir in [1., -1.] {
        let mut sim = local(&db, &net, "K7", dir);
        let course = sim.course.clone();
        let c = &*course;
        let st = c.stations.iter().find(|st| st.stop.code == "744").unwrap();
        let next = c.stations.iter().find(|st| st.stop.name == "신풍").unwrap();
        let ahead = (next.d - st.d).signum();
        place(&mut sim, st.d.clamp(0., c.length));
        let (mut world, mut stage) = open(&sim, &net);
        world.switch_to(&sim, Mode::Free, &mut stage);
        let mut now = 1e6;
        draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
        let hall = station_hall(c, st).expect("대림의 대합실");
        if (hall.track_d(hall.gate) - st.d) * ahead <= 0. {
            failed.push(format!("{dir} 개찰구가 신풍 쪽에 없다"));
        }
        let exits = platform_exits(c, st);
        let middle: Vec<_> = exits.iter().filter(|e| (e.d - st.d).abs() < st.half).collect();
        assert_eq!(middle.len(), 1, "{dir}: 가운데 계단의 수");
        if (middle[0].end_d - middle[0].d) * ahead <= 0. {
            failed.push(format!("{dir} 가운데 계단이 신풍 쪽으로 오르지 않는다"));
        }
        walk_stair(&mut world, &mut stage, &sim, &mut now, middle[0], None, |walk, world, stage| {
            if !walk.good() {
                println!("{dir} 가운데 계단 {}: 남은 거리 {:.1} m. {}{}", walk.way, walk.left, walk.by, blockers(world, stage));
                failed.push(format!("{dir} {}", walk.way));
            }
        });
    }
    assert!(failed.is_empty(), "어긋난 자리: {failed:#?}");
}

/// 상봉(7호선)의 두 승강장에는 중화 쪽으로 오르는 계단이 하나씩 있고(석남행 33187, 29254, 장암행 20166, 24903), 상봉초등학교
/// 쪽 개찰구(26395)도 중화 쪽에 둔다(추정). 시외버스터미널 쪽 개찰구(26396)는 짓지 않았다. 두 승강장에서 계단으로
/// 올라가 개찰구 밖까지 나갔다가 돌아온다. 벽 쪽 줄로도 계단을 오르내린다. 걷다가 거리로 자리가 바뀌어도 실패다.
#[cfg(feature = "app-look")]
#[test]
fn the_stairs_at_sangbong_lead_towards_junghwa() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let mut failed = vec![];
    for dir in [1., -1.] {
        let mut sim = local(&db, &net, "K7", dir);
        let course = sim.course.clone();
        let c = &*course;
        let st = c.stations.iter().find(|st| st.stop.code == "720").unwrap();
        let next = c.stations.iter().find(|st| st.stop.name == "중화").unwrap();
        let ahead = (next.d - st.d).signum();
        place(&mut sim, st.d.clamp(0., c.length));
        let (mut world, mut stage) = open(&sim, &net);
        world.switch_to(&sim, Mode::Free, &mut stage);
        let mut now = 1e6;
        draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
        let hall = station_hall(c, st).expect("상봉의 대합실");
        if (hall.track_d(hall.gate) - st.d) * ahead <= 0. {
            failed.push(format!("{dir} 개찰구가 중화 쪽에 없다"));
        }
        let exits = platform_exits(c, st);
        let stairs: Vec<_> = exits.iter().filter(|e| (e.d - st.d).abs() < st.half).collect();
        assert_eq!(stairs.len(), 1, "{dir}: 승강장 계단의 수");
        if (stairs[0].end_d - stairs[0].d) * ahead <= 0. {
            failed.push(format!("{dir} 계단이 중화 쪽으로 오르지 않는다"));
        }
        walk_stair(&mut world, &mut stage, &sim, &mut now, stairs[0], None, |walk, world, stage| {
            if !walk.good() {
                println!("{dir} 계단 {}: 남은 거리 {:.1} m. {}{}", walk.way, walk.left, walk.by, blockers(world, stage));
                failed.push(format!("{dir} {}", walk.way));
            }
        });
        let floor = c.line.train.floor - 0.026;
        let lane = seoul_port::scene::concourse::wide_gate(c, st, &hall);
        let landing = hall.well[1] + 1.5;
        assert_eq!(hall.flights.len(), 2, "{dir}: 대합실로 오르는 계단의 수");
        // 문의 번호로 셈한 발치는 가운데에서 면목 쪽으로 20 m(석남행)와 25 m(장암행)다.
        let foot = (hall.track_d(hall.flights[0].d) - st.d) * ahead;
        if !(-25. ..=-19.5).contains(&foot) {
            failed.push(format!("{dir} 발치가 가운데에서 {foot:.1} m"));
        }
        for (i, flight) in hall.flights.iter().enumerate() {
            let at = |d: f64, x: f64, y: f64| hall.place(c, d, x, y);
            let out = [at(flight.d - 1.4, flight.x, floor), at(landing, flight.x, hall.y), at(landing, lane, hall.y), at(hall.gate + 2.5, lane, hall.y)];
            let mut back = out;
            back.reverse();
            // 벽에서 0.4 m 떨어진 줄. 꼭대기의 벽에 기대선 물건이 계단을 덮으면 여기서 막힌다.
            let by_wall = flight.x + (flight.x - (hall.left + hall.right) / 2.).signum() * (flight.width / 2. - 0.4);
            let (low, high) = (at(flight.d - 1.4, by_wall, floor), at(landing, by_wall, hall.y));
            for (how, line) in [("밖으로", &out[..]), ("안으로", &back[..]), ("벽 쪽으로 위로", &[low, high][..]), ("벽 쪽으로 아래로", &[high, low][..])] {
                let mut d = st.d;
                for _ in 0..20 {
                    let p = c.frame(d);
                    d += (line[0].x - p.x) * p.dx + (line[0].z - p.z) * p.dz;
                }
                let start = v3(line[0].x, line[0].y + 0.1, line[0].z);
                world.arrive(Arrival { feet: start, yaw: facing(line[0], line[1]), d, way: None });
                draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                for (n, &goal) in line.iter().enumerate().skip(1) {
                    let left = |world: &RailWorld| {
                        let person = &world.view.flight.person;
                        (person.eye.x - goal.x).hypot(person.eye.z - goal.z).max((person.feet - goal.y).abs())
                    };
                    let mut moved = false;
                    for _ in 0..30 * 40 {
                        if left(&world) < 0.35 || moved {
                            break;
                        }
                        let eye = world.view.flight.person.eye;
                        world.view.flight.person.yaw = facing(eye, goal);
                        world.step_flight(&sim, 1. / 30., Controls { forward: true, ..Controls::default() });
                        let next = world.view.flight.person.eye;
                        moved = (next.x - eye.x).hypot(next.z - eye.z) > 3.;
                    }
                    if moved || left(&world) >= 0.35 {
                        let why = if moved { "거리로 나감".to_string() } else { blockers(&world, &stage) };
                        println!("{dir} 승강장 {i} {how}: {n}번째 자리 앞 {:.1} m에서 멈춤. {why}", left(&world));
                        failed.push(format!("{dir} 승강장 {i} {how} {n}번째"));
                        break;
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "어긋난 자리: {failed:#?}");
}

/// 마두, 하남시청, 삼산체육관, 산곡의 승강장에는 서로 반대로 오르는 계단이 둘 있고 꼭대기가 마주 본다. 개찰구는 백석,
/// 하남검단산, 상동, 부평구청 쪽 끝에 있다. 두 승강장에서 한 계단으로 올라가 다른 계단으로 내려오고, 두 계단 모두에서 개찰구
/// 밖까지 나갔다 돌아온다. 하남시청의 네 계단은 모두 이동계단 두 줄이고(42814, 6683, 44441, 18783, 6681) 가운데가
/// 난간이라 두 줄을 모두 걷는다. 걷다가 거리로 자리가 바뀌어도 실패다.
/// 마두(42042, 36377)와 하남시청(42813, 44438)의 개찰구는 가운데 기둥의 양쪽으로 갈린다. 두 무리의 모든 칸을 안팎으로 지나고,
/// 그 사이의 난간은 지나지 못해야 한다.
#[cfg(feature = "app-look")]
#[test]
fn two_flights_face_each_other_inside_the_gates() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let mut failed = vec![];
    for (key, code, gates) in [("K3", "312", "백석"), ("K5", "557", "하남검단산"), ("K7", "757", "상동"), ("K7", "760", "부평구청")] {
        for dir in [1., -1.] {
            let mut sim = local(&db, &net, key, dir);
            let course = sim.course.clone();
            let c = &*course;
            let st = c.stations.iter().find(|st| st.stop.code == code).unwrap();
            let ahead = (c.stations.iter().find(|st| st.stop.name == gates).unwrap().d - st.d).signum();
            place(&mut sim, st.d.clamp(0., c.length));
            let (mut world, mut stage) = open(&sim, &net);
            world.switch_to(&sim, Mode::Free, &mut stage);
            let mut now = 1e6;
            draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
            let hall = station_hall(c, st).unwrap_or_else(|| panic!("{code}의 대합실"));
            if (hall.track_d(hall.gate) - st.d) * ahead <= 0. {
                failed.push(format!("{code} {dir} 개찰구가 {gates} 쪽에 없다"));
            }
            let exits = platform_exits(c, st);
            let stairs: Vec<_> = exits.iter().filter(|e| (e.d - st.d).abs() < st.half).collect();
            let up = |way: f64| stairs.iter().filter(|e| (e.end_d - e.d) * way > 0.).count();
            // 계단마다 나란한 줄의 수와, 계단의 가운데에서 잰 줄의 가운데.
            let lanes: &[f64] = if code == "557" { &[-0.65, 0.65] } else { &[0.] };
            if [up(1.), up(-1.)] != [lanes.len(); 2] {
                failed.push(format!("{code} {dir} 앞으로 오르는 계단 {}, 뒤로 오르는 계단 {}", up(1.), up(-1.)));
                continue;
            }
            let one = |way: f64| stairs.iter().find(|e| (e.end_d - e.d) * way > 0.).unwrap();
            let (fore, back) = (one(1.), one(-1.));
            if (fore.end_d - back.end_d).abs() >= (fore.d - back.d).abs() {
                failed.push(format!("{code} {dir} 두 계단의 꼭대기가 마주 보지 않는다"));
            }
            for e in &stairs {
                walk_stair(&mut world, &mut stage, &sim, &mut now, e, None, |walk, world, stage| {
                    if !walk.good() {
                        println!("{code} {dir} {:+.1} 계단 {}: 남은 거리 {:.1} m. {}{}", e.d - st.d, walk.way, walk.left, walk.by, blockers(world, stage));
                        failed.push(format!("{code} {dir} {:+.1} {}", e.d - st.d, walk.way));
                    }
                });
            }
            let Some(middle) = hall.middle() else {
                failed.push(format!("{code} {dir} 대합실의 계단이 마주 보지 않는다"));
                continue;
            };
            let floor = c.line.train.floor - 0.026;
            let through = way_through_gates(c, st, &hall, middle);
            let parted = matches!(code, "312" | "557");
            let walks: Vec<_> = hall.flights.iter().enumerate().flat_map(|(i, flight)| lanes.iter().map(move |aside| (i, flight, *aside))).collect();
            for (i, flight, aside) in walks {
                let at = |d: f64, x: f64, y: f64| hall.place(c, d, x, y);
                let feet = [flight.d - 1.4, 2. * middle - flight.d + 1.4].map(|d| at(d, flight.x + aside, floor));
                let landing = at(middle, flight.x + aside, hall.y);
                let out: Vec<_> = through.iter().map(|&[d, x]| at(d, x, hall.y)).collect();
                let leave = |foot: Vector3| [foot, landing].into_iter().chain(out.iter().copied()).collect::<Vec<_>>();
                let enter = |foot: Vector3| leave(foot).into_iter().rev().collect::<Vec<_>>();
                let mut ways = vec![
                    ("건너편으로".to_string(), vec![feet[0], landing, feet[1]]),
                    ("되돌아".to_string(), vec![feet[1], landing, feet[0]]),
                    ("첫 계단에서 밖으로".to_string(), leave(feet[0])),
                    ("밖에서 첫 계단으로".to_string(), enter(feet[0])),
                    ("둘째 계단에서 밖으로".to_string(), leave(feet[1])),
                    ("밖에서 둘째 계단으로".to_string(), enter(feet[1])),
                ];
                if parted && i == 0 && aside == lanes[0] {
                    let centre = (hall.left + hall.right) / 2.;
                    let gates = gate_lanes(c, st, &hall);
                    if !gates.iter().any(|x| *x < centre - 1.5) || !gates.iter().any(|x| *x > centre + 1.5) || gates.iter().any(|x| (x - centre).abs() < 1.5) {
                        failed.push(format!("{code} {dir} 개찰구가 가운데에서 갈리지 않는다: {gates:.2?}"));
                    }
                    for (n, x) in gates.into_iter().enumerate() {
                        let [inside, outside] = [-2., 2.].map(|o| at(hall.gate + o, x, hall.y));
                        ways.push((format!("{n}번째 칸으로 나감"), vec![inside, outside]));
                        ways.push((format!("{n}번째 칸으로 들어옴"), vec![outside, inside]));
                    }
                    // 가운데의 난간.
                    let [near, beyond] = [2., -1.].map(|o| at(hall.gate + o, centre, hall.y));
                    world.arrive(Arrival { feet: v3(near.x, near.y + 0.1, near.z), yaw: facing(near, beyond), d: hall.track_d(hall.gate + 2.), way: None });
                    draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                    draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                    for _ in 0..30 * 6 {
                        let eye = world.view.flight.person.eye;
                        if (eye.x - beyond.x).hypot(eye.z - beyond.z) < 0.35 {
                            failed.push(format!("{code} {dir} 두 무리 사이의 난간을 지나간다"));
                            break;
                        }
                        world.view.flight.person.yaw = facing(eye, beyond);
                        world.step_flight(&sim, 1. / 30., Controls { forward: true, ..Controls::default() });
                    }
                }
                for (how, line) in ways {
                    let mut d = st.d;
                    for _ in 0..20 {
                        let p = c.frame(d);
                        d += (line[0].x - p.x) * p.dx + (line[0].z - p.z) * p.dz;
                    }
                    let start = v3(line[0].x, line[0].y + 0.1, line[0].z);
                    world.arrive(Arrival { feet: start, yaw: facing(line[0], line[1]), d, way: None });
                    draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                    draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                    for (n, &goal) in line.iter().enumerate().skip(1) {
                        let left = |world: &RailWorld| {
                            let person = &world.view.flight.person;
                            (person.eye.x - goal.x).hypot(person.eye.z - goal.z).max((person.feet - goal.y).abs())
                        };
                        let mut moved = false;
                        for _ in 0..30 * 40 {
                            if left(&world) < 0.35 || moved {
                                break;
                            }
                            let eye = world.view.flight.person.eye;
                            world.view.flight.person.yaw = facing(eye, goal);
                            world.step_flight(&sim, 1. / 30., Controls { forward: true, ..Controls::default() });
                            let next = world.view.flight.person.eye;
                            moved = (next.x - eye.x).hypot(next.z - eye.z) > 3.;
                        }
                        if moved || left(&world) >= 0.35 {
                            let why = if moved { "거리로 나감".to_string() } else { blockers(&world, &stage) };
                            println!("{code} {dir} 승강장 {i} 줄 {aside:+} {how}: {n}번째 자리 앞 {:.1} m에서 멈춤. {why}", left(&world));
                            failed.push(format!("{code} {dir} 승강장 {i} 줄 {aside:+} {how} {n}번째"));
                            break;
                        }
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "어긋난 자리: {failed:#?}");
}

/// 경찰병원의 두 승강장에는 이동계단이 두 줄씩 있다(41439, 41438). 두 줄을 모두 끝까지 걷고, 스크린도어 앞에서 기둥
/// 사이로 들어와 대합실까지 올라갔다가 그대로 돌아온다. 걷다가 거리로 자리가 바뀌어도 실패다.
#[cfg(feature = "app-look")]
#[test]
fn both_belts_at_police_hospital_can_be_walked() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let mut failed = vec![];
    for dir in [1., -1.] {
        let mut sim = local(&db, &net, "K3", dir);
        let course = sim.course.clone();
        let c = &*course;
        let st = c.stations.iter().find(|st| st.stop.code == "351").unwrap();
        place(&mut sim, st.d.clamp(0., c.length));
        let (mut world, mut stage) = open(&sim, &net);
        world.switch_to(&sim, Mode::Free, &mut stage);
        let mut now = 1e6;
        draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
        let exits = platform_exits(c, st);
        assert_eq!(exits.len(), 2, "{dir}: 나란한 줄의 수");
        assert!(((exits[0].x - exits[1].x).abs() - 1.3).abs() < 0.05, "{dir}: 두 줄의 간격");
        for e in exits.iter() {
            walk_stair(&mut world, &mut stage, &sim, &mut now, e, None, |walk, world, stage| {
                if !walk.good() {
                    println!("{dir} {:+.2} 줄 {}: 남은 거리 {:.1} m. {}{}", e.x, walk.way, walk.left, walk.by, blockers(world, stage));
                    failed.push(format!("{dir} {:+.2} 줄 {}", e.x, walk.way));
                }
            });
        }
        let hall = station_hall(c, st).expect("경찰병원의 대합실");
        assert_eq!(hall.flights.len(), 2, "{dir}: 계단이 있는 승강장의 수");
        let floor = c.line.train.floor - 0.026;
        for (i, flight) in hall.flights.iter().enumerate() {
            // 두 줄의 가운데는 모서리에서 5.26 m, 떠나는 곳은 1.1 m다. 기둥은 발치에서 2.9 m와 9.1 m 앞에 있다.
            let aisle = flight.x + ((hall.left + hall.right) / 2. - flight.x).signum() * 4.16;
            for aside in [-0.65, 0.65] {
                let x = flight.x + aside;
                let up = [(flight.d - 6., aisle, floor), (flight.d - 2.6, x, floor), (hall.well[1] + 1.2, x, hall.y)].map(|(d, x, y)| hall.place(c, d, x, y));
                let mut down = up;
                down.reverse();
                for (how, line) in [("위로", up), ("아래로", down)] {
                    let mut d = st.d;
                    for _ in 0..20 {
                        let p = c.frame(d);
                        d += (line[0].x - p.x) * p.dx + (line[0].z - p.z) * p.dz;
                    }
                    let start = v3(line[0].x, line[0].y + 0.1, line[0].z);
                    world.arrive(Arrival { feet: start, yaw: facing(line[0], line[1]), d, way: None });
                    draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                    draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                    for (n, &goal) in line.iter().enumerate().skip(1) {
                        let left = |world: &RailWorld| {
                            let person = &world.view.flight.person;
                            (person.eye.x - goal.x).hypot(person.eye.z - goal.z).max((person.feet - goal.y).abs())
                        };
                        let mut moved = false;
                        for _ in 0..30 * 40 {
                            if left(&world) < 0.35 || moved {
                                break;
                            }
                            let eye = world.view.flight.person.eye;
                            world.view.flight.person.yaw = facing(eye, goal);
                            world.step_flight(&sim, 1. / 30., Controls { forward: true, ..Controls::default() });
                            let next = world.view.flight.person.eye;
                            moved = (next.x - eye.x).hypot(next.z - eye.z) > 3.;
                        }
                        if moved || left(&world) >= 0.35 {
                            let why = if moved { "거리로 나감".to_string() } else { blockers(&world, &stage) };
                            println!("{dir} 승강장 {i} 줄 {aside:+} {how}: {n}번째 자리 앞 {:.1} m에서 멈춤. {why}", left(&world));
                            failed.push(format!("{dir} 승강장 {i} 줄 {aside:+} {how} {n}번째"));
                            break;
                        }
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "막힌 자리: {failed:#?}");
}

/// 대합실로 이어지지 않는 계단을 끝까지 오르고, 끝에서 더 걸으면 거리로 나간다. 서울숲에서는 계단 위의 판이,
/// 운연에서는 승강장 지붕이 낮아 도중에 머리가 걸리고 거리로 옮겨졌다. 운연의 계단참을 지나 마주 보는
/// 에스컬레이터로 도로 내려가도 안 된다. 광교, 영종, 청라국제도시, 인천공항1터미널에서는 역사와 통로의 바닥, 등,
/// 계단 위의 판이 도중에 머리에 걸렸다. 이 네 역은 계단마다 보고, 위의 통로를 지나 벽에 닿을 때까지 걷는다.
/// 청라국제도시에서는 옆 통로도 끝까지 걸어 역사의 벽에서 거리로 나가는지 본다.
/// 박촌, 작전, 계산, 원종에서는 대합실이 없는 쪽의 계단만 보며, 계단참을 옆줄로도 걷고 마주 보는 에스컬레이터 쪽에서도
/// 걸어 넘는다. 이 네 역에서 끝까지 올랐는지는 `every_stair_can_be_walked`와 같은 기준(`Walk::good`)으로 본다.
#[cfg(feature = "app-look")]
#[test]
fn stairs_without_a_hall_can_be_climbed_to_the_end() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let mut failed = vec![];
    let long = [("Kg", "광교"), ("Ke", "영종"), ("Ke", "청라국제도시"), ("Ke", "인천공항1터미널")];
    let banks = [("Ka", "박촌"), ("Ka", "작전"), ("Ka", "계산"), ("Ki", "원종")];
    for (key, name) in [("Kd", "서울숲"), ("Kb", "운연")].into_iter().chain(long).chain(banks) {
        let bank = banks.contains(&(key, name));
        let (count, frames) = if long.contains(&(key, name)) {
            (usize::MAX, 300)
        } else if bank {
            (usize::MAX, 90)
        } else {
            (1, 90)
        };
        for dir in [1., -1.] {
            let mut sim = local(&db, &net, key, dir);
            let course = sim.course.clone();
            let c = &*course;
            let st = c.stations.iter().find(|st| st.stop.name == name).unwrap();
            place(&mut sim, st.d.clamp(0., c.length));
            let (mut world, mut stage) = open(&sim, &net);
            world.switch_to(&sim, Mode::Free, &mut stage);
            let mut now = 1e6;
            draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
            let exits = platform_exits(c, st);
            assert!(!exits.is_empty(), "{name} {dir}: 계단이 없다");
            // 대합실로 오르는 은행은 계단과 에스컬레이터의 꼭대기가 모두 그 계단의 발치에서 15 m 안이고, 다른 은행은 38 m 넘게 떨어진다.
            let hall = station_hall(c, st).filter(|_| bank);
            let to_hall = |e: &PlatformExit| hall.as_ref().is_some_and(|hall| hall.feet().any(|d| (hall.track_d(d) - e.end_d).abs() < 15.));
            assert!(exits.iter().any(|e| !to_hall(e)), "{name} {dir}: 대합실이 없는 쪽의 계단이 없다");
            for (i, e) in exits.iter().take(count).enumerate().filter(|(_, e)| !to_hall(e)) {
                walk_stair(&mut world, &mut stage, &sim, &mut now, e, None, |walk, world, stage| {
                    if if bank { !walk.good() } else { walk.left >= 0.8 } {
                        println!("{name} {dir} {i} {}: 남은 거리 {:.1} m. {}{}", walk.way, walk.left, walk.by, blockers(world, stage));
                        failed.push(format!("{name} {dir} {i} {} {:.1} m", walk.way, walk.left));
                    }
                });
                let ahead = (e.end_d - e.d).signum();
                // 계단 끝에서 잰 앞뒤 자리, 옆으로 비킨 거리, 계단 쪽으로 되돌아 걷는지.
                let mut starts = vec![(-0.3, 0., false)];
                if bank && e.width > 1.5 {
                    starts.extend([-0.25, 0.25].into_iter().flat_map(|lane| [(-0.3, lane * e.width, false), (2.6, lane * e.width, true)]));
                }
                for (past, aside, back) in starts {
                    let (p, q) = (c.place(e.d, e.x + aside, e.y), c.place(e.end_d + ahead * past, e.end_x + aside, e.end_y));
                    let yaw = if back { (q.x - p.x).atan2(q.z - p.z) } else { (p.x - q.x).atan2(p.z - q.z) };
                    world.arrive(Arrival { feet: v3(q.x, q.y + 0.1, q.z), yaw, d: e.end_d, way: None });
                    draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                    draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                    let left = (0..frames).any(|_| {
                        let eye = world.view.flight.person.eye;
                        world.step_flight(&sim, 1. / 30., Controls { forward: true, ..Controls::default() });
                        let next = world.view.flight.person.eye;
                        (next.x - eye.x).hypot(next.z - eye.z) > 3.
                    });
                    if !left {
                        failed.push(format!("{name} {dir} {i} 계단 끝에서 거리로 나가지 못함 (앞뒤 {past}, 옆 {aside:.1})"));
                    }
                }
            }
            // 계단 위에서 옆 통로로 들어가 역사까지 걷는다. 137 m에 960프레임쯤 걸린다.
            if let Some(([_, end], d)) = passage_end(c, st) {
                let q = c.place(d, exits[0].end_x, exits[0].end_y);
                let yaw = (q.x - end.x).atan2(q.z - end.z);
                world.arrive(Arrival { feet: v3(q.x, q.y + 0.1, q.z), yaw, d, way: None });
                draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                let left = (0..1200).find_map(|i| {
                    // 앱처럼 걷는 동안에도 앞의 거리와 건물을 불러온다. 다 오지 않은 자리에서는 사람이 멈춘다.
                    if i % 90 == 89 {
                        draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                    }
                    let eye = world.view.flight.person.eye;
                    world.step_flight(&sim, 1. / 30., Controls { forward: true, ..Controls::default() });
                    let next = world.view.flight.person.eye;
                    ((next.x - eye.x).hypot(next.z - eye.z) > 3.).then(|| (eye.x - end.x).hypot(eye.z - end.z))
                });
                if left.is_none_or(|far| far > 7.) {
                    let eye = world.view.flight.person.eye;
                    println!("{name} {dir} 옆 통로: 끝에서 {:.1} m 앞, 처음에서 {:.1} m. {}", (eye.x - end.x).hypot(eye.z - end.z), (eye.x - q.x).hypot(eye.z - q.z), blockers(&world, &stage));
                    failed.push(format!("{name} {dir} 옆 통로의 끝에서 거리로 나가지 못함 (나간 자리에서 끝까지 {left:?} m)"));
                }
            }
        }
    }
    assert!(failed.is_empty(), "끝까지 오르지 못한 계단: {failed:#?}");
}

/// 김포공항의 네 층을 한 번에 이어 걷는다. 지하 4층에서 3층과 2층을 지나 1층까지 갔다가 되돌아오고,
/// 지하 3층의 개찰구와 지하 2층의 경사로로 5호선의 두 승강장에 간다. 자리는 역 가운데에서 동쪽으로, 9호선
/// 선로에서 섬 쪽으로, 지하 3층 바닥에서 위로 잰 값이다.
#[test]
fn the_floors_of_gimpo_airport_are_joined() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let mut sim = local(&db, &net, "K9X", 1.);
    let course = sim.course.clone();
    let c = &*course;
    let st = c.stations.iter().find(|st| st.stop.code == "902").unwrap();
    place(&mut sim, st.d);
    let (mut world, mut stage) = open(&sim, &net);
    world.switch_to(&sim, Mode::Free, &mut stage);
    let mut now = 1e6;
    draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
    let floor = c.line.train.floor - 0.026;
    let spot = |[east, u, y]: [f64; 3]| {
        let d = st.d + east;
        let p = c.place(d, st.side * u * c.layout_sign(d), floor + y);
        v3(p.x, p.y, p.z)
    };
    // 이른 곳까지의 점의 수.
    let mut walk = |path: &[[f64; 3]]| {
        let (a, b) = (spot(path[0]), spot(path[1]));
        world.arrive(Arrival { feet: v3(a.x, a.y + 0.1, a.z), yaw: (a.x - b.x).atan2(a.z - b.z), d: st.d + path[0][0], way: None });
        for _ in 0..2 {
            draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
        }
        for (i, goal) in path.iter().enumerate().skip(1) {
            let q = spot(*goal);
            let mut there = false;
            for _ in 0..30 * 30 {
                let (eye, feet) = (world.view.flight.person.eye, world.view.flight.person.feet);
                if (eye.x - q.x).hypot(eye.z - q.z) < 0.5 {
                    there = (feet - q.y).abs() < 0.3;
                    break;
                }
                world.view.flight.person.yaw = (eye.x - q.x).atan2(eye.z - q.z);
                world.step_flight(&sim, 1. / 30., Controls { forward: true, ..Controls::default() });
            }
            if !there {
                let p = &world.view.flight.person;
                println!("{goal:?}에 닿지 못함: {:.1} m 남음, 높이 {:+.1} m", (p.eye.x - q.x).hypot(p.eye.z - q.z), p.feet - q.y);
                return i;
            }
        }
        path.len()
    };
    let (mid, aside) = (10.625, 17.4);
    for lane in [-2.7, -0.9, 0.9, 2.7] {
        let u = mid + lane;
        let mut path = vec![
            [-10., mid, -6.9], [-23., u, -6.9], [-45.5, u, 0.], [-45.5, aside, 0.], [-20., aside, 0.],
            [-20., u, 0.], [-43.6, u, 7.665], [-47., u, 7.665], [-47., 0.5, 7.665], [-20.8, 0.5, 7.665], [-20.8, u, 7.665], [-43., u, 15.065], [-47., mid, 15.065],
        ];
        assert_eq!(walk(&path), path.len(), "올라가기, 줄 {lane}");
        path.reverse();
        assert_eq!(walk(&path), path.len(), "내려가기, 줄 {lane}");
    }
    // 지하 1층으로 가는 두 계단.
    for u in [4.27, 16.77] {
        let mut path = vec![[-22., u, 7.665], [-47., u, 15.065], [-47., mid, 15.065]];
        assert_eq!(walk(&path), path.len(), "지하 1층으로, {u}");
        path.reverse();
        assert_eq!(walk(&path), path.len(), "지하 1층에서, {u}");
    }
    // 지하 1층의 개찰구를 지나 승강기를 돌아 거리로 나가는 자리까지, 그리고 거꾸로.
    for back in [false, true] {
        let open = (0..=24).map(|i| 7.4 + f64::from(i) * 0.26).filter(|&u| {
            let mut path = vec![[-47., u, 15.065], [-51.3, u, 15.065], [-51.3, 17.2, 15.065], [-61., 17.9, 15.065], [-68., mid, 15.065], [-92., mid, 15.065]];
            if back {
                path.reverse();
            }
            walk(&path) == path.len()
        });
        let open = open.collect::<Vec<_>>();
        println!("지하 1층 개찰구를 지난 자리, 안으로 {back}: {open:.1?}");
        assert!(!open.is_empty(), "지하 1층 개찰구가 막혔다, 안으로 {back}");
    }
    // 지하 2층의 끝에서 끝까지, 그리고 경사로로 5호선 동쪽 승강장까지.
    for (door, by) in [(-12.2, -124.9), (-7.2, -123.9)] {
        let mut path = vec![
            [40., 0., 7.665], [-70., 0., 7.665], [-73., -9., 7.665], [-112., -9., 10.7], [-114.5, door, 10.7],
            [by, door, 10.7], [-123.9, -6.8, 10.7], [-121.5, 0., 10.7],
        ];
        assert_eq!(walk(&path), path.len(), "5호선 동쪽 승강장으로, {door}");
        path.reverse();
        assert_eq!(walk(&path), path.len(), "5호선 동쪽 승강장에서, {door}");
    }
    // 개찰구 사이의 어느 한 칸으로는 지나간다.
    let lanes = (-20..=20).map(|i| mid + f64::from(i) * 0.3);
    let open = lanes.filter(|&u| walk(&[[-80., u, 0.], [-93., u, 0.]]) == 2).collect::<Vec<_>>();
    println!("개찰구를 지난 자리 {open:.1?}");
    assert!(!open.is_empty(), "개찰구가 모두 막혔다");
    // 둘째 개찰구도 어느 한 칸으로는 지나간다.
    let open = (0..=22).map(|i| 12.7 + f64::from(i) * 0.2).filter(|&u| walk(&[[-115., 14.8, 0.], [-117., u, 0.], [-123., u, 0.]]) == 3).collect::<Vec<_>>();
    println!("둘째 개찰구를 지난 자리 {open:.1?}");
    assert!(!open.is_empty(), "둘째 개찰구가 모두 막혔다");
    // 오르고, 디딤판에서 뒤로 돌아 5호선 승강장까지. 입에는 가운데 기둥의 양쪽으로 문이 둘 있다.
    for (u, door) in [(13.2, 5.), (15.1, 9.), (16.9, 5.)] {
        let mut path = vec![
            [-124., 14.8, 0.], [-137., u, 0.], [-162.8, u, 10.7], [-167., 13., 10.7], [-167., 8.4, 10.7], [-148., 8.4, 10.7], [-141., door, 10.7],
            [-134.5, door, 10.7], [-133., -4., 10.7], [-139., -18., 10.7],
        ];
        assert_eq!(walk(&path), path.len(), "5호선 승강장으로, {u}");
        path.reverse();
        assert_eq!(walk(&path), path.len(), "5호선 승강장에서, {u}");
    }
}

/// 김포공항에서 거리로 드나드는 자리가 9호선과 공항철도의 두 방향에서 얼마나 떨어져 있는지 잰다.
#[test]
fn the_ways_out_of_gimpo_airport_lie_together() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let mut found: Vec<(&str, f64, Vector3)> = vec![];
    for key in ["K9", "K9X", "Ke"] {
        for dir in [1., -1.] {
            let mut sim = local(&db, &net, key, dir);
            let course = sim.course.clone();
            let st = course.stations.iter().find(|st| matches!(&*st.stop.code, "902" | "A05")).unwrap();
            place(&mut sim, st.d);
            let (world, _) = open(&sim, &net);
            let p = world.ways(st.index)[1].feet;
            println!("{key} {dir}: ({:.2}, {:.2}, {:.2})", p.x, p.y, p.z);
            found.push((key, dir, p));
        }
    }
    // 9호선의 완행과 급행은 꼭 한곳이다. 실제로는 두 노선의 두 층이 위아래로 겹치고 두 노선의
    // 선로가 21.25 m 떨어져 있으나, 지도의 네 선로는 저마다 달라 노선과 방향 사이에는 어긋남이 남는다.
    for (i, &(key, dir, p)) in found.iter().enumerate() {
        for &(other, to, q) in &found[..i] {
            let (gap, most) = ((p.x - q.x).hypot(p.z - q.z), if (key == "Ke") == (other == "Ke") && dir == to { 0.1 } else { 11. });
            println!("{key} {dir}와 {other} {to}: {gap:.2} m, 높이 {:+.2} m", p.y - q.y);
            assert!(gap < most && (p.y - q.y).abs() < 0.5, "{key} {dir}와 {other} {to}: {gap:.2} m 떨어진 곳");
        }
    }
}

/// 걷기 시험이 막힌 길을 놓치지 않는지 본다. 계단과 개찰구의 가운데에 벽을 세우면, 그냥은
/// 끝까지 걷던 길이 모두 실패해야 한다. 대합실로 이어지는 계단은 내려올 때도 막혀야 한다.
/// 다른 시험의 바탕이라 노선마다 도는 시험들과 달리 늘 돌린다. 몇 분 걸린다.
#[test]
fn a_blocked_way_is_found() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let (mut open_ways, mut streets, mut missed) = (0, 0, vec![]);
    // 계단이 대합실로 이어지는 역, 평평한 개찰구가 있는 역, 계단이 뚜껑 아래에서 거리로 이어지는 역.
    for (key, name) in [("K9", "공항시장"), ("K8", "남위례"), ("Ke", "인천공항1터미널")] {
        let mut sim = local(&db, &net, key, 1.);
        let course = sim.course.clone();
        let c = &*course;
        let st = c.stations.iter().find(|st| st.stop.name == name).unwrap();
        place(&mut sim, st.d);
        let (mut world, mut stage) = open(&sim, &net);
        world.switch_to(&sim, Mode::Free, &mut stage);
        let mut now = 1e6;
        draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
        for (i, e) in platform_exits(c, st).iter().enumerate() {
            let mut results = vec![];
            for wall in [false, true] {
                if wall {
                    let b = Batch::new(&course, &world.kit, "Barrier");
                    let d = (e.d + e.end_d) / 2.;
                    let x = (e.x + e.end_x) / 2. * c.layout_sign(d);
                    let (w, l) = if e.end_d == e.d { (0.3, e.width + 1.) } else { (e.width + 1., 0.3) };
                    b.box_(mat("base"), d, x, (e.y + e.end_y) / 2. + 1., w, 5., l, 0xffffff);
                    world.block(Some(&b.finish()));
                }
                walk_stair(&mut world, &mut stage, &sim, &mut now, e, None, |walk, _, _| {
                    let Walk { way, left, passed, walled, .. } = walk;
                    println!("{key} {name} 출구 {i} {way}, 벽 {wall}: 남은 거리 {left:.1} m, 거리로 {passed}, 벽에 막힘 {walled}, 통과 {}", walk.good());
                    results.push((walk.good(), *passed));
                });
            }
            world.block(None);
            let [up, down, up_walled, down_walled] = results[..] else { panic!("걸은 횟수가 다르다") };
            open_ways += usize::from(up.0);
            streets += usize::from(up.0 && up.1);
            if up.0 && up_walled.0 {
                missed.push(format!("{key} {name} 출구 {i} 올라가기"));
            }
            // 거리로 나간 계단은 벽 아래에서 되돌아 걷는다.
            if down.0 && down_walled.0 && !up_walled.1 {
                missed.push(format!("{key} {name} 출구 {i} 되돌아"));
            }
        }
    }
    assert!(open_ways >= 3, "그냥 걸을 수 있는 길이 {open_ways}곳뿐이다");
    assert!(streets > 0, "거리로 나가는 길을 하나도 보지 못했다");
    assert!(missed.is_empty(), "막았는데 지나간 길: {missed:#?}");
}

/// 대합실의 걷는 길을 양쪽으로 걷고, 서는 자리에 서 본다. 자리는 역 가운데와 레일에서 잰 값으로 적는다.
fn walk_halls(db: &Arc<Database>, net: &Arc<Network>, key: &str, dir: f64, wanted: Option<&str>, audit: bool, failed: &mut Vec<String>) {
    let mut sim = local(db, net, key, dir);
    let course = sim.course.clone();
    let c = &*course;
    // 일반 대합실의 기존 계단 길과 개찰구 칸 수. 개화·김포공항·가양은 별개 구조이다.
    let mut required = BTreeMap::new();
    if audit {
        for code in 903..=938 {
            let count = match code {
                907 => continue,
                937 => 8,
                914 | 932 | 934..=936 => 10,
                911 | 913 | 921 | 924 | 933 | 938 => 12,
                904 | 906 | 909 | 912 | 917 | 920 | 923 | 925 | 926 | 930 => 16,
                _ => 14,
            };
            required.insert(code.to_string(), count);
        }
    }
    let (mut stops, mut through, mut walked, mut stood) = (0, 0, 0, 0);
    let (mut blocked_paths, mut shifted) = (0, 0);
    for st in &c.stations {
        if wanted.is_some_and(|w| !w.split(',').any(|w| w == st.stop.name)) {
            continue;
        }
        place(&mut sim, st.d.clamp(0., c.length));
        let (mut world, mut stage) = open(&sim, net);
        world.switch_to(&sim, Mode::Free, &mut stage);
        let mut now = 1e6;
        draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
        let Some(hall) = station_hall(c, st) else { continue };
        let Some(places) = hall_places(c, st, &hall) else { continue };
        let name = format!("{key} {dir} {}", st.stop.name);
        let local = |p: [f64; 2]| format!("[{:.2}, {:.2}]", p[0] - st.d, p[1]);
        println!("{name}: 바닥 {:.2}, 개찰구 {:.2}, 길 {}, 자리 {}", hall.y, places.gate - st.d, places.ways.len(), places.stands.len());
        let mut arrive = |world: &mut RailWorld, stage: &mut Stage, from: [f64; 2], to: [f64; 2]| {
            let (p, q) = (spot(&hall, c, from), spot(&hall, c, to));
            world.arrive(Arrival { feet: v3(p.x, p.y + 0.1, p.z), yaw: facing(p, q), d: hall.track_d(from[0]), way: None });
            draw(world, stage, &sim, &noon(), &mut now, 0.);
            draw(world, stage, &sim, &noon(), &mut now, 0.);
        };
        // 길마다, 그리고 승객이 지나는 개찰구 칸마다.
        let lines: Vec<Vec<_>> = places.ways.iter().map(|way| way.line.clone()).chain(gate_lines(c, st, &hall).into_iter().map(Vec::from)).collect();
        if audit {
            if seoul_port::seoul::network::boardable(key, &st.stop.name) {
                stops += 1;
            } else {
                through += 1;
                println!("{name} 급행 통과역 구조");
            }
            if let Some(min) = required.remove(&st.stop.code) && (lines.len() < min || places.stands.len() < 8) {
                failed.push(format!("{name} 등록 누락, 길 {}/{min} 자리 {}/8", lines.len(), places.stands.len()));
            }
        }
        let mut greatest_rise: f64 = 0.;
        let mut greatest_fall: f64 = 0.;
        for (i, line) in lines.iter().enumerate() {
            println!("{name} 길 {i}: {}", line.iter().map(|&p| local(p)).collect::<Vec<_>>().join(" "));
            let back: Vec<_> = line.iter().rev().copied().collect();
            for (how, line) in [("나감", line), ("들어옴", &back)] {
                arrive(&mut world, &mut stage, line[0], line[1]);
                let mut steps = Footsteps::default();
                let mut reached = 0;
                for leg in line.windows(2) {
                    let q = spot(&hall, c, leg[1]);
                    let left = |world: &RailWorld| {
                        let person = &world.view.flight.person;
                        (person.eye.x - q.x).hypot(person.eye.z - q.z).max((person.feet - q.y).abs())
                    };
                    for _ in 0..30 * 40 {
                        if left(&world) < 0.25 {
                            break;
                        }
                        let eye = world.view.flight.person.eye;
                        world.view.flight.person.yaw = facing(eye, q);
                        let feet = world.view.flight.person.feet;
                        world.step_flight(&sim, 1. / 30., Controls { forward: true, ..Controls::default() });
                        steps.push(feet, world.view.flight.person.feet);
                    }
                    if left(&world) >= 0.25 {
                        println!("{name} 길 {i} {how}: {} 앞 {:.1} m에서 막힘. {}", local(leg[1]), left(&world), blockers(&world, &stage));
                        failed.push(format!("{name} 길 {i} {how} {}", local(leg[1])));
                        blocked_paths += 1;
                        break;
                    }
                    reached += 1;
                }
                if audit {
                    if steps.frames == 0 && reached + 1 == line.len() {
                        failed.push(format!("{name} 길 {i} {how} 이동 없음"));
                        blocked_paths += 1;
                    }
                    walked += 1;
                    greatest_rise = greatest_rise.max(steps.rise);
                    greatest_fall = greatest_fall.max(steps.fall);
                    if steps.rise > 0.6 || steps.fall > 0.6 || reached + 1 != line.len() {
                        println!("{name} 길 {i} {how} 경유 {reached}/{} 최대 상승 {:.3}m 하강 {:.3}m", line.len() - 1, steps.rise, steps.fall);
                    }
                }
            }
        }
        if audit {
            println!("{name} 전진 표본 (1/30초) 최대 상승 {greatest_rise:.3}m 하강 {greatest_fall:.3}m");
        }
        for (i, stand) in places.stands.iter().enumerate() {
            stood += 1;
            arrive(&mut world, &mut stage, stand.at, stand.to);
            for _ in 0..30 {
                world.step_flight(&sim, 1. / 30., Controls::default());
            }
            let p = spot(&hall, c, stand.at);
            let person = &world.view.flight.person;
            let off = (person.eye.x - p.x).hypot(person.eye.z - p.z).max((person.feet - p.y).abs());
            // 그 자리에 선 승객 자신은 막는 것이 아니다.
            let mut near = around(&world, &stage, (p.x, p.z), 0.25);
            near.retain(|name| !name.starts_with("riders"));
            println!("{name} 자리 {i} {:?}: {} → {}, 밀림 {off:.2} m{}", stand.deed, local(stand.at), local(stand.to), if near.is_empty() { String::new() } else { format!(", 닿음 {}", near.join(", ")) });
            if off > 0.2 || !near.is_empty() {
                failed.push(format!("{name} 자리 {i} {:?} {}", stand.deed, local(stand.at)));
                shifted += 1;
            }
        }
    }
    if audit {
        for code in required.keys() {
            failed.push(format!("{key} {dir} {code} 대합실 누락"));
        }
        println!("{key} {dir} 대합실 정차역 {stops} 통과역 {through}, 보행 {walked}회 실패 {blocked_paths}, 자리 {stood}곳 실패 {shifted}");
    }
}
#[test]
#[ignore = "역마다 1분쯤 걸린다"]
fn every_hall_way_is_free() {
    let wanted = std::env::var("STOPS").ok();
    every_line(|db, net, key, dir, failed| walk_halls(db, net, key, dir, wanted.as_deref(), false, failed));
}
#[test]
#[ignore = "9호선 일반·급행 양방향 대합실을 모두 걷는다"]
fn station_access_nine_halls() {
    for_lines(Some(&["K9", "K9X"]), |db, net, key, dir, failed| walk_halls(db, net, key, dir, None, true, failed));
}
/// 대합실 표지의 좌우와 화살표가 계단이 있는 쪽과 맞는지 세계 좌표로 묻고, 역마다 표로 적는다.
/// 개찰구 밖에 서서 안쪽을 본다. 계단이 어느 선로의 것인지는 그 자리에서 두 선로까지의 거리로 가린다.
fn check_boards(db: &Arc<Database>, net: &Arc<Network>, key: &str, dir: f64, wanted: Option<&str>, failed: &mut Vec<String>) {
    let mut sim = local(db, net, key, dir);
    let course = sim.course.clone();
    let c = &*course;
    for st in &c.stations {
        if wanted.is_some_and(|w| !w.split(',').any(|w| w == st.stop.name)) {
            continue;
        }
        place(&mut sim, st.d.clamp(0., c.length));
        let (mut world, mut stage) = open(&sim, net);
        world.switch_to(&sim, Mode::Free, &mut stage);
        let mut now = 1e6;
        draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
        let Some(hall) = station_hall(c, st) else { continue };
        // 옆 선로의 열차에서는 대합실을 만든 기준 노선에서 묻는다.
        if hall.lane.is_some() {
            continue;
        }
        let name = format!("{key} {dir} {} {}", st.stop.code, st.stop.name);
        let [other, own] = platform_pair(c, st);
        let Some(ways) = hall_ways(c, st, &hall) else {
            println!("표지\t{name}\t계단 {}\t나뉘지 않음", hall.flights.len());
            continue;
        };
        let middle = (hall.left + hall.right) / 2.;
        let eye = hall.place(c, hall.gate + 3., middle, 0.);
        let ahead = hall.place(c, hall.gate, middle, 0.);
        let n = (ahead.x - eye.x).hypot(ahead.z - eye.z);
        let (fx, fz) = ((ahead.x - eye.x) / n, (ahead.z - eye.z) / n);
        let gap = gap_at(c, st.d) * c.layout_sign(st.d);
        // 0은 반대쪽 승강장, 1은 이 열차의 승강장으로 가는 계단.
        let mut sides = [vec![], vec![]];
        for f in &hall.flights {
            let d = hall.track_d(f.d);
            let p = hall.place(c, f.d, f.x, 0.);
            let far = |x: f64| {
                let q = c.place(d, x, 0.);
                (p.x - q.x).hypot(p.z - q.z)
            };
            // 오른손 쪽이 양수다.
            let q = hall.place(c, f.d, middle, 0.);
            sides[usize::from(far(0.) < far(gap))].push((p.x - q.x) * -fz + (p.z - q.z) * fx);
        }
        let mean = |list: &[f64]| list.iter().sum::<f64>() / list.len().max(1) as f64;
        let [far, near] = [mean(&sides[0]), mean(&sides[1])];
        let arrow = |i: usize| if ways.aim[i] > 3. { "아래" } else if ways.aim[i] > 0. { "오른쪽" } else { "왼쪽" };
        let (l, r) = if ways.own_right { (other, own) } else { (own, other) };
        println!("표지\t{name}\t{} {l:?}\t{r:?} {}\t계단 반대쪽 {far:+.1}, 이쪽 {near:+.1}", arrow(0), arrow(1));
        if sides.iter().any(Vec::is_empty) || (near > far) != ways.own_right {
            failed.push(format!("{name}: 좌우가 계단과 다르다. 반대쪽 {far:+.1}, 이쪽 {near:+.1}, {ways:?}"));
        }
        for (i, at) in if ways.own_right { [far, near] } else { [near, far] }.into_iter().enumerate() {
            let right = match arrow(i) {
                // 1호선의 승강장 아래 대합실은 계단이 모두 앞에 보여 표지도 앞을 가리킨다. 의정부와 안양의 표지도
                // 앞을 가리킨다(30993, 31692).
                "아래" => at.abs() < 2.21 || (hall.under || matches!(&*st.stop.code, "110" | "P147")) && key.starts_with("K1"),
                "오른쪽" => at > 0.,
                _ => at < 0.,
            };
            if !right {
                failed.push(format!("{name}: {} 화살표인데 계단은 {at:+.1}", arrow(i)));
            }
        }
    }
}
#[test]
#[ignore = "역마다 장면을 만든다"]
fn every_hall_board_points_to_its_stairs() {
    let wanted = std::env::var("STOPS").ok();
    every_line(|db, net, key, dir, failed| check_boards(db, net, key, dir, wanted.as_deref(), failed));
}
/// 간석의 표지는 왼쪽 4번, 오른쪽 1번이다(30864). 두 방향의 열차에서 같은 번호가 나와야 한다.
#[test]
#[ignore = "검사소의 every-place로 맡긴다"]
fn the_hall_boards_of_ganseok_name_both_platforms() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    for (dir, pair) in [(1., [Some(1), Some(4)]), (-1., [Some(4), Some(1)])] {
        let last = db.route("K1").stops.len() - 1;
        let (plan, tracks) = departure(&db, "K1", if dir > 0. { 0 } else { last }, dir, None, None);
        let c = Course::new(&plan.line, plan.dir, &tracks);
        let st = c.stations.iter().find(|st| st.stop.code == "155").expect("간석");
        assert_eq!(platform_pair(&c, st), pair, "{dir}");
    }
}
/// 대합실을 만든 노선에서 본 선형과 역, 대합실. 옆 선로의 열차는 기준 노선의 대합실을 함께 쓰므로, 좌우와 앞뒤는
/// 기준 노선에서 물어야 한다.
fn reference(c: &Arc<Course>, st: &Platform, hall: &Hall) -> Option<(Arc<Course>, Platform, Hall)> {
    let mut hall = hall.clone();
    let Some(lane) = hall.lane.take() else { return Some((c.clone(), st.clone(), hall)) };
    let home = lane.course.clone();
    let at = lane.reference(st.d);
    let found = home.stations.iter().filter(|s| s.stop.name == st.stop.name).min_by(|a, b| (a.d - at).abs().total_cmp(&(b.d - at).abs()))?.clone();
    Some((home, found, hall))
}
/// 간석은 개찰구 밖에서 보아 왼쪽이 4번이고(30864), 오류동은 오른쪽이 4번이다(30902).
/// 동두천은 오른쪽이 소요산 방면 3·4번이고(29397, 31230), 가산디지털단지는 왼쪽이 병점·신창 방면이다(19205).
/// 역곡(30899), 중동(30892), 도화(30855), 안양(31692), 성균관대(31881), 봉명(31556)은 왼쪽이 서울 방면이다.
/// 어느 방향의 열차에서 보아도 대합실은 같은 자리에 있어야 한다.
#[test]
#[ignore = "검사소의 every-place로 맡긴다"]
fn the_halls_of_line_1_face_as_photographed() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let halls = [("K1", "155", true), ("K1", "144", false), ("K1", "102", true), ("K1", "105", true), ("K1", "114", true), ("K1", "154", true)];
    let north = [("K1", "101", true), ("K1", "146", false), ("K1", "149", false), ("K1", "157", false)];
    let south = [("P142", true), ("P147", false), ("P153", false), ("P170", false), ("P173", true), ("P174", true)];
    for (key, code, four_left) in halls.into_iter().chain(north).chain(south.map(|(code, left)| ("K1S", code, left))) {
        let mut gates = vec![];
        for dir in [1., -1.] {
            let mut sim = local(&db, &net, key, dir);
            let course = sim.course.clone();
            let c = &*course;
            let st = c.stations.iter().find(|st| st.stop.code == code).unwrap();
            place(&mut sim, st.d);
            let (mut world, mut stage) = open(&sim, &net);
            world.switch_to(&sim, Mode::Free, &mut stage);
            let mut now = 1e6;
            draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
            let hall = station_hall(c, st).expect("대합실");
            // 상행은 하행이 만든 대합실을 함께 쓴다. 좌우는 만든 노선에서 묻는다.
            let (home, at, own) = reference(&course, st, &hall).expect("기준 노선의 역");
            let ways = hall_ways(&home, &at, &own).expect("두 승강장의 계단");
            println!("{code} {dir}: 만든 노선 {} {}, {ways:?}", home.line.code, home.dir);
            assert_eq!(ways.own_right == (home.dir > 0.), !four_left, "{code} {dir}: {ways:?}");
            let p = hall.place(c, hall.gate, (hall.left + hall.right) / 2., 0.);
            gates.push([p.x, p.z]);
        }
        let apart = (gates[0][0] - gates[1][0]).hypot(gates[0][1] - gates[1][1]);
        assert!(apart < 4., "{code}: 두 방향의 개찰구가 {apart:.1} m 떨어져 있다");
    }
}
/// 연천의 개찰구는 건물의 남쪽 끝에 있고 계단도 남쪽으로 내려간다(26096, 28753). 어느 방향의 열차에서 보아도 같다.
#[test]
fn the_gates_of_yeoncheon_are_at_the_south_end() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let mut gates = vec![];
    for dir in [1., -1.] {
        let mut sim = local(&db, &net, "K1", dir);
        let course = sim.course.clone();
        let c = &*course;
        let st = c.stations.iter().find(|st| st.stop.code == "100-3").unwrap();
        place(&mut sim, st.d);
        let (mut world, mut stage) = open(&sim, &net);
        world.switch_to(&sim, Mode::Free, &mut stage);
        let mut now = 1e6;
        draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
        let hall = station_hall(c, st).expect("대합실");
        let [stairs, gate, back] = [hall.a, hall.gate, hall.z].map(|d| hall.place(c, d, (hall.left + hall.right) / 2., 0.));
        // z는 남쪽으로 커진다.
        assert!(stairs.z > gate.z + 5. && gate.z > back.z + 5., "{dir}: {:.1} {:.1} {:.1}", stairs.z, gate.z, back.z);
        gates.push([gate.x, gate.z]);
    }
    let apart = (gates[0][0] - gates[1][0]).hypot(gates[0][1] - gates[1][1]);
    assert!(apart < 4., "두 방향의 개찰구가 {apart:.1} m 떨어져 있다");
}
/// 가산디지털단지의 계단은 가운데 줄로 끝까지 올라야 한다. 문이 없던 때에는 옆줄에서 지붕 밑의 보에 막혀 거리로
/// 나갔고, `every_stair_can_be_walked`는 그것을 닿은 것으로 세었다.
#[cfg(feature = "app-look")]
#[test]
#[ignore = "앱의 모습으로 지어야 한다. every-place로 돌린다"]
fn the_stairs_at_gasan_end_at_doors() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let mut failed = vec![];
    for (key, dir) in [("K1S", 1.), ("K1S", -1.)] {
        let mut sim = local(&db, &net, key, dir);
        let course = sim.course.clone();
        let c = &*course;
        let st = c.stations.iter().find(|st| st.stop.code == "P142").unwrap();
        place(&mut sim, st.d);
        let (mut world, mut stage) = open(&sim, &net);
        world.switch_to(&sim, Mode::Free, &mut stage);
        let mut now = 1e6;
        draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
        assert!(station_hall(c, st).is_some(), "{key} {dir}: 대합실이 없다");
        let exits = platform_exits(c, st);
        assert!(!exits.is_empty(), "{key} {dir}: 계단이 없다");
        for (i, e) in exits.iter().enumerate() {
            walk_stair(&mut world, &mut stage, &sim, &mut now, e, None, |walk, _, _| {
                if walk.left >= 0.8 || walk.lane != 0. {
                    failed.push(format!("{key} {dir} 계단 {i} {}: {:.1} m, {:+} 줄", walk.way, walk.left, walk.lane));
                }
            });
        }
    }
    assert!(failed.is_empty(), "끝까지 오르지 못한 계단: {failed:#?}");
}
/// 오류동과 성환에서 개찰구 안쪽 바닥의 구멍으로 되돌아 내려가는 둘째 계단(53841, 37406)을 첫 계단과 함께 끝까지 걷고, 두 계단에서
/// 저마다 개찰구 밖까지 나갔다가 돌아온다. 열차가 서는 승강장의 계단만 목록에 있을 수 있어 두 방향에서 본다.
#[cfg(feature = "app-look")]
#[test]
#[ignore = "앱의 모습으로 지어야 한다. every-place로 돌린다"]
fn a_second_flight_leads_back_down_inside_the_gates() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let mut failed = vec![];
    for (line, code) in [("K1", "144"), ("K1S", "P166")] {
        for dir in [1., -1.] {
            let mut sim = local(&db, &net, line, dir);
            let course = sim.course.clone();
            let c = &*course;
            let st = c.stations.iter().find(|st| st.stop.code == code).unwrap();
            place(&mut sim, st.d.clamp(0., c.length));
            let (mut world, mut stage) = open(&sim, &net);
            world.switch_to(&sim, Mode::Free, &mut stage);
            let mut now = 1e6;
            draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
            let hall = station_hall(c, st).expect("대합실이 없다");
            let middle = hall.middle().unwrap_or_else(|| panic!("{code} {dir}: 둘째 계단의 구멍이 없다"));
            let exits = platform_exits(c, st);
            let floor = c.line.train.floor - 0.026;
            let through = way_through_gates(c, st, &hall, middle);
            let mut found = [0; 2];
            for (i, flight) in hall.flights.iter().enumerate() {
                let at = |d: f64, y: f64| hall.place(c, d, flight.x, y);
                for (k, foot) in [flight.d, 2. * middle - flight.d].into_iter().enumerate() {
                    let p = at(foot, 0.);
                    let here = |e: &&PlatformExit| {
                        let q = c.place(e.d, e.x, 0.);
                        e.end_d != e.d && (p.x - q.x).hypot(p.z - q.z) < 1.5
                    };
                    let Some(e) = exits.iter().find(here) else { continue };
                    found[k] += 1;
                    walk_stair(&mut world, &mut stage, &sim, &mut now, e, None, |walk, world, stage| {
                        if !walk.good() {
                            println!("{code} {dir} 승강장 {i} 계단 {k} {}: 남은 거리 {:.1} m. {}{}", walk.way, walk.left, walk.by, blockers(world, stage));
                            failed.push(format!("{code} {dir} 승강장 {i} 계단 {k} {}", walk.way));
                        }
                    });
                    let before = at(foot + if k == 0 { -1.4 } else { 1.4 }, floor);
                    let out = through.iter().map(|&[d, x]| hall.place(c, d, x, hall.y));
                    let leave: Vec<Vector3> = [before, at(middle, hall.y)].into_iter().chain(out).collect();
                    let enter: Vec<Vector3> = leave.iter().rev().copied().collect();
                    for (how, way) in [("나감", leave), ("들어옴", enter)] {
                        world.arrive(Arrival { feet: v3(way[0].x, way[0].y + 0.1, way[0].z), yaw: facing(way[0], way[1]), d: st.d, way: None });
                        for _ in 0..2 {
                            draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                        }
                        for (n, &goal) in way.iter().enumerate().skip(1) {
                            let (mut there, mut left) = (false, f64::INFINITY);
                            for _ in 0..30 * 40 {
                                if !world.surrounded() {
                                    draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                                }
                                let eye = world.view.flight.person.eye;
                                left = (eye.x - goal.x).hypot(eye.z - goal.z).max((world.view.flight.person.feet - goal.y).abs());
                                if left < 0.35 {
                                    there = true;
                                    break;
                                }
                                world.view.flight.person.yaw = facing(eye, goal);
                                world.step_flight(&sim, 1. / 30., Controls { forward: true, ..Controls::default() });
                                let next = world.view.flight.person.eye;
                                if (next.x - eye.x).hypot(next.z - eye.z) > 3. {
                                    break;
                                }
                            }
                            if !there {
                                println!("{code} {dir} 승강장 {i} 계단 {k} {how}: {n}번째 자리 앞 {left:.1} m. {}", blockers(&world, &stage));
                                failed.push(format!("{code} {dir} 승강장 {i} 계단 {k} {how} {n}번째"));
                                break;
                            }
                        }
                    }
                }
            }
            if found[0] == 0 || found[0] != found[1] {
                failed.push(format!("{code} {dir}: 첫 계단과 둘째 계단이 {found:?}곳"));
            }
        }
    }
    assert!(failed.is_empty(), "이어지지 않은 길: {failed:#?}");
}
/// 역곡, 중동, 송내, 전곡, 안양, 병점에서 승강장 두 끝의 계단이 저마다 가까운 개찰구를 지나 두 어귀로 거리에 나가고, 어귀 앞에서 승강장까지
/// 되돌아온다(53840, 53838, 53837, 53844). 거리로는 어귀에서만 나가야 한다. 열차가 서는 승강장의 계단만 목록에 있을 수 있어 두
/// 방향에서 본다.
#[cfg(feature = "app-look")]
#[test]
#[ignore = "앱의 모습으로 지어야 한다. every-place로 돌린다"]
fn the_stairs_at_both_ends_lead_through_the_gates() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let mut failed = vec![];
    for (line, code) in [("K1", "146"), ("K1", "149"), ("K1", "150"), ("K1", "100-2"), ("K1S", "P147"), ("K1S", "P157")] {
        for dir in [1., -1.] {
            let mut sim = local(&db, &net, line, dir);
            let course = sim.course.clone();
            let c = &*course;
            let st = c.stations.iter().find(|st| st.stop.code == code).unwrap();
            place(&mut sim, st.d.clamp(0., c.length));
            let (mut world, mut stage) = open(&sim, &net);
            world.switch_to(&sim, Mode::Free, &mut stage);
            let mut now = 1e6;
            draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
            let hall = station_hall(c, st).expect("대합실이 없다");
            assert!(hall.back.is_some(), "{code} {dir}: 반대쪽 개찰구가 없다");
            let lane = seoul_port::scene::concourse::wide_gate(c, st, &hall);
            // 어귀 사이로 넓은 개찰구까지 곧장 간다.
            assert!(hall.mouths[0] + 1.9 < lane && lane < hall.mouths[1] - 1.9, "{code} {dir}: {lane}");
            let exits = platform_exits(c, st);
            // 이쪽 끝과 반대쪽 끝에서 찾은 계단의 수.
            let mut found = [0; 2];
            // 이쪽 끝과 반대쪽 끝에서 대합실로 드는 계단의 발치.
            let feet = hall.flights.iter().flat_map(|f| [Some((f.d, f.x, false)), hall.back.map(|[_, end]| (hall.a + end - f.d, f.x, true))]).flatten();
            for (foot, x, far) in feet {
                let p = hall.place(c, foot, x, 0.);
                let at = |e: &&PlatformExit| {
                    let q = c.place(e.d, e.x, 0.);
                    (p.x - q.x).hypot(p.z - q.z) < 1.5
                };
                let Some(e) = exits.iter().find(at) else { continue };
                found[usize::from(far)] += 1;
                // 계단 앞, 개찰구의 안과 밖.
                let gates = match hall.back.filter(|_| far) {
                    Some([row, end]) => vec![[end - 2.55, x], [end - 2.55, lane], [row + 1.1, lane], [row - 1.1, lane]],
                    None => vec![[hall.a + 2.55, x], [hall.a + 2.55, lane], [hall.gate - 1.1, lane], [hall.gate + 1.1, lane]],
                };
                let ahead = (e.end_d - e.d).signum();
                let [low, high] = [(e.d - ahead * 1.2, e.x, e.y), (e.end_d, e.end_x, e.end_y)].map(|(d, x, y)| {
                    let p = c.place(d, x, y);
                    v3(p.x, p.y, p.z)
                });
                for mouth in hall.mouths {
                    let floor = gates.iter().copied().chain([[hall.z - 3.15, lane], [hall.z - 3.15, mouth], [hall.z - 0.8, mouth]]);
                    let inside: Vec<_> = [low, high].into_iter().chain(floor.map(|p| spot(&hall, c, p))).collect();
                    let street = spot(&hall, c, [hall.z + hall.mouth_run(), mouth]);
                    let out: Vec<_> = inside.iter().copied().chain([street]).collect();
                    let back: Vec<_> = inside.iter().rev().copied().collect();
                    for (how, path) in [("나감", out), ("들어옴", back)] {
                        let name = format!("{code} {dir} 계단 {found:?} 어귀 {mouth:.1} {how}");
                        world.arrive(Arrival { feet: v3(path[0].x, path[0].y + 0.1, path[0].z), yaw: facing(path[0], path[1]), d: st.d, way: None });
                        for _ in 0..2 {
                            draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                        }
                        for (k, &q) in path.iter().enumerate().skip(1) {
                            let last = how == "나감" && k + 1 == path.len();
                            let (mut there, mut left) = (false, f64::INFINITY);
                            for _ in 0..30 * 40 {
                                // 앱은 그릴 때마다 걷는 사람 둘레의 거리와 건물을 미리 불러오고, 다 오지 않은 자리에서는 사람을
                                // 세운다. 중동은 발치에서 어귀까지 66 m라 한 번 불러온 것으로는 모자란다.
                                if !world.surrounded() {
                                    draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                                }
                                let eye = world.view.flight.person.eye;
                                left = (eye.x - q.x).hypot(eye.z - q.z).max((world.view.flight.person.feet - q.y).abs());
                                if !last && left < 0.3 {
                                    there = true;
                                    break;
                                }
                                world.view.flight.person.yaw = facing(eye, q);
                                world.step_flight(&sim, 1. / 30., Controls { forward: true, ..Controls::default() });
                                let next = world.view.flight.person.eye;
                                if (next.x - eye.x).hypot(next.z - eye.z) > 3. {
                                    there = last;
                                    break;
                                }
                            }
                            if !there {
                                println!("{name}: {k}번째 자리 앞 {left:.1} m. {}", blockers(&world, &stage));
                                failed.push(format!("{name} {k}"));
                                break;
                            }
                        }
                    }
                }
            }
            assert!(found[0] > 0 && found[0] == found[1], "{code} {dir}: 두 끝에서 대합실로 드는 계단이 {found:?}곳");
        }
    }
    assert!(failed.is_empty(), "이어지지 않은 길: {failed:#?}");
}
/// 한 역만 늘 걷는다. 대합실의 물건을 옮기다 길을 막으면 여기서 드러난다.
#[test]
fn the_hall_ways_of_bongeunsa_are_free() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let mut failed = vec![];
    for dir in [1., -1.] {
        walk_halls(&db, &net, "K9", dir, Some("봉은사"), false, &mut failed);
    }
    assert!(failed.is_empty(), "막힌 길과 자리: {failed:#?}");
}

/// 옥수역 3호선 승강장과 경의중앙선 승강장 사이를 통로로 오간다. 두 노선의 장면에서, 양방향 열차로 모두 걷는다.
/// 통로는 앱의 모습에서만 열려 있다. 걷다가 거리로 자리가 바뀌어도 실패다.
#[cfg(feature = "app-look")]
#[test]
fn the_transfer_at_oksu_is_free() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    // `p`에서 `q` 쪽으로 `t`, 그 왼쪽으로 `u` 떨어진 자리.
    let on = |p: [f64; 2], q: [f64; 2], t: f64, u: f64, y: f64| {
        let (dx, dz) = (q[0] - p[0], q[1] - p[1]);
        let len = dx.hypot(dz);
        v3(p[0] + (t * dx + u * dz) / len, y, p[1] + (t * dz - u * dx) / len)
    };
    // 대합실 가운데, 나가는 곳 사이, 통로 앞, 꺾이는 곳, 경의중앙선 대합실 앞과 안.
    let middle = [
        v3(3488., 23.75, 2718.),
        v3(3490.7, 23.75, 2723.4),
        v3(3520., 23.75, 2779.2),
        v3(3548., 23.76, 2766.),
        v3(3592.1, 23.76, 2820.4),
        v3(3596.3, 23.77, 2825.9),
    ];
    let mut failed = vec![];
    for (key, code) in [("K3", "335"), ("Kc", "K114")] {
        for dir in [1., -1.] {
            let mut sim = local(&db, &net, key, dir);
            let course = sim.course.clone();
            let c = &*course;
            let st = c.stations.iter().find(|st| st.stop.code == code).unwrap();
            place(&mut sim, st.d);
            let (mut world, mut stage) = open(&sim, &net);
            world.switch_to(&sim, Mode::Free, &mut stage);
            let mut now = 1e6;
            draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
            // 달리는 노선의 계단은 등록된 자리에서, 다른 노선의 계단은 모형의 자리에서 잡는다. 승강장이 먼저다.
            let own: Vec<[Vector3; 2]> = platform_exits(c, st).iter().map(|e| {
                let ahead = (e.end_d - e.d).signum();
                let (beyond, y) = if key == "K3" { (3.3, 23.75) } else { (0.8, 23.76) };
                let (p, q) = (c.place(e.d - ahead, e.x, e.y), c.place(e.end_d + ahead * beyond, e.end_x, 0.));
                [v3(p.x, p.y, p.z), v3(q.x, y, q.z)]
            }).collect();
            assert!(!own.is_empty(), "{key} {dir}: 승강장 계단이 없다");
            let other: Vec<[Vector3; 2]> = if key == "K3" {
                let (p, q) = ([3586.9, 2841.7], [3618.2, 2816.7]);
                [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)].map(|(s, e)| [(19.1, 17.245), (4.2, 23.79)].map(|(t, y)| on(p, q, 20.03 + e * t, s * 8.29, y))).to_vec()
            } else {
                let (p, q) = ([3480.4, 2700.8], [3488.4, 2718.9]);
                [-1., 1.].map(|s| [(1., 28.935), (17.2, 23.75)].map(|(t, y)| on(p, q, t, s * 5.74, y))).to_vec()
            };
            let (upper, lower) = if key == "K3" { (&own, &other) } else { (&other, &own) };
            for (i, low) in lower.iter().enumerate() {
                let high = &upper[i % upper.len()];
                let there: Vec<Vector3> = high.iter().chain(&middle).chain(low.iter().rev()).copied().collect();
                let back: Vec<Vector3> = there.iter().rev().copied().collect();
                for (how, line) in [("경의중앙선으로", &there), ("3호선으로", &back)] {
                    let (p, q) = (line[0], line[1]);
                    let mut d = st.d;
                    for _ in 0..20 {
                        let at = c.frame(d);
                        d += (p.x - at.x) * at.dx + (p.z - at.z) * at.dz;
                    }
                    world.arrive(Arrival { feet: v3(p.x, p.y + 0.1, p.z), yaw: facing(p, q), d, way: None });
                    draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                    draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                    for (n, &q) in line.iter().enumerate().skip(1) {
                        let left = |world: &RailWorld| {
                            let person = &world.view.flight.person;
                            (person.eye.x - q.x).hypot(person.eye.z - q.z).max((person.feet - q.y).abs())
                        };
                        let mut moved = false;
                        for i in 0..30 * 40 {
                            if left(&world) < 0.35 || moved {
                                break;
                            }
                            // 앱처럼 걷는 동안에도 앞의 거리와 다리를 불러온다. 다 오지 않은 자리에서는 사람이 멈춘다.
                            if i % 90 == 89 {
                                draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                            }
                            let eye = world.view.flight.person.eye;
                            world.view.flight.person.yaw = facing(eye, q);
                            world.step_flight(&sim, 1. / 30., Controls { forward: true, ..Controls::default() });
                            let next = world.view.flight.person.eye;
                            moved = (next.x - eye.x).hypot(next.z - eye.z) > 3.;
                        }
                        if moved || left(&world) >= 0.35 {
                            let why = if moved { "거리로 나감".to_string() } else { blockers(&world, &stage) };
                            println!("{key} {dir} 계단 {i} {how}: {n}번째 자리 앞 {:.1} m에서 멈춤. {why}", left(&world));
                            failed.push(format!("{key} {dir} 계단 {i} {how} {n}번째"));
                            break;
                        }
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "막힌 자리: {failed:#?}");
}

/// 회기역 1호선 승강장과 경의중앙·경춘선 승강장 사이를 선로 위 대합실로 오간다. 세 노선의 장면에서, 양방향 열차로
/// 양쪽을 걷는다. 개찰구 안쪽만 지난다. 걷다가 거리로 자리가 바뀌어도 실패다.
#[cfg(feature = "app-look")]
#[test]
fn the_transfer_at_hoegi_is_free() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let mut failed = vec![];
    for (key, code) in [("Kc", "K118"), ("Kf", "K118"), ("K1", "123")] {
        for dir in [1., -1.] {
            let mut sim = local(&db, &net, key, dir);
            let course = sim.course.clone();
            let c = &*course;
            let st = c.stations.iter().find(|st| st.stop.code == code).unwrap();
            place(&mut sim, st.d);
            let (mut world, mut stage) = open(&sim, &net);
            world.switch_to(&sim, Mode::Free, &mut stage);
            let mut now = 1e6;
            draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
            let hall = station_hall(c, st).expect("회기의 대합실");
            // 아직 새 지도로 옮기지 않은 노선의 장면에는 옆 노선이 없다. 제 승강장의 계단만 있어야 한다.
            if !c.line.shared {
                assert_eq!(hall.flights.len(), 1, "{key} {dir}");
                println!("{key} {dir}: 새 지도가 아니라 건너편 승강장이 없음. 걷지 않음");
                continue;
            }
            assert_eq!(hall.flights.len(), 2, "{key} {dir}: 두 승강장의 계단이 대합실에 닿지 않는다");
            // 승강장 끝 계단 앞과, 계단을 다 오른 대합실 안. 두 자리 모두 개찰구 안쪽이다.
            let floor = c.line.train.floor - 0.026;
            let [p, q] = [0, 1].map(|i| {
                let flight = &hall.flights[i];
                let head = hall.well[1] + 1.4;
                assert!(head < hall.gate - 1.);
                [(flight.d - 1.4, floor), (head, hall.y)].map(|(d, y)| hall.place(c, d, flight.x, y))
            });
            let there = [p[0], p[1], q[1], q[0]];
            let back = [q[0], q[1], p[1], p[0]];
            for (how, line) in [("첫 승강장에서", there), ("둘째 승강장에서", back)] {
                let mut d = st.d;
                for _ in 0..20 {
                    let at = c.frame(d);
                    d += (line[0].x - at.x) * at.dx + (line[0].z - at.z) * at.dz;
                }
                let feet = v3(line[0].x, line[0].y + 0.1, line[0].z);
                world.arrive(Arrival { feet, yaw: facing(line[0], line[1]), d, way: None });
                draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                for (n, &goal) in line.iter().enumerate().skip(1) {
                    let left = |world: &RailWorld| {
                        let person = &world.view.flight.person;
                        (person.eye.x - goal.x).hypot(person.eye.z - goal.z).max((person.feet - goal.y).abs())
                    };
                    let mut moved = false;
                    for _ in 0..30 * 40 {
                        if left(&world) < 0.35 || moved {
                            break;
                        }
                        let eye = world.view.flight.person.eye;
                        world.view.flight.person.yaw = facing(eye, goal);
                        world.step_flight(&sim, 1. / 30., Controls { forward: true, ..Controls::default() });
                        let next = world.view.flight.person.eye;
                        moved = (next.x - eye.x).hypot(next.z - eye.z) > 3.;
                    }
                    if moved || left(&world) >= 0.35 {
                        let why = if moved { "거리로 나감".to_string() } else { blockers(&world, &stage) };
                        println!("{key} {dir} {how}: {n}번째 자리 앞 {:.1} m에서 멈춤. {why}", left(&world));
                        failed.push(format!("{key} {dir} {how} {n}번째"));
                        break;
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "막힌 자리: {failed:#?}");
}

/// 능곡역 경의중앙선 승강장과 서해선 승강장 사이를 한 대합실로 오간다. 두 노선의 장면에서, 양방향 열차로 두 노선의
/// 승강장을 짝지어 모두 걷는다. 개찰구 안쪽만 지난다. 걷다가 거리로 자리가 바뀌어도 실패다.
#[cfg(feature = "app-look")]
#[test]
fn the_transfer_at_neunggok_is_free() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let mut failed = vec![];
    for (key, code) in [("Kc", "K321"), ("KcS", "K321"), ("Ki", "S12")] {
        for dir in [1., -1.] {
            let mut sim = local(&db, &net, key, dir);
            let course = sim.course.clone();
            let c = &*course;
            let st = c.stations.iter().find(|st| st.stop.code == code).unwrap();
            place(&mut sim, st.d);
            let (mut world, mut stage) = open(&sim, &net);
            world.switch_to(&sim, Mode::Free, &mut stage);
            let mut now = 1e6;
            draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
            let hall = station_hall(c, st).expect("능곡의 대합실");
            assert_eq!(hall.flights.len(), 4, "{key} {dir}: 네 승강장의 계단이 대합실에 닿지 않는다");
            // 승강장 끝 계단 앞과, 계단을 다 오른 대합실 안. 두 자리 모두 개찰구 안쪽이다.
            let floor = c.line.train.floor - 0.026;
            let head = hall.well[1] + 1.4;
            assert!(head < hall.gate - 1.);
            let ends = |i: usize| {
                let flight = &hall.flights[i];
                [(flight.d - 1.4, floor), (head, hall.y)].map(|(d, y)| hall.place(c, d, flight.x, y))
            };
            // 계단은 왼쪽부터 경의중앙선, 서해선 둘, 경의중앙선이다.
            for (from, to) in [(0, 1), (0, 2), (3, 1), (3, 2), (1, 0), (2, 0), (1, 3), (2, 3)] {
                let ([a, b], [z, y]) = (ends(from), ends(to));
                let line = [a, b, y, z];
                let mut d = st.d;
                for _ in 0..20 {
                    let at = c.frame(d);
                    d += (line[0].x - at.x) * at.dx + (line[0].z - at.z) * at.dz;
                }
                let feet = v3(line[0].x, line[0].y + 0.1, line[0].z);
                world.arrive(Arrival { feet, yaw: facing(line[0], line[1]), d, way: None });
                draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                for (n, &goal) in line.iter().enumerate().skip(1) {
                    let left = |world: &RailWorld| {
                        let person = &world.view.flight.person;
                        (person.eye.x - goal.x).hypot(person.eye.z - goal.z).max((person.feet - goal.y).abs())
                    };
                    let mut moved = false;
                    for _ in 0..30 * 60 {
                        if left(&world) < 0.35 || moved {
                            break;
                        }
                        let eye = world.view.flight.person.eye;
                        world.view.flight.person.yaw = facing(eye, goal);
                        world.step_flight(&sim, 1. / 30., Controls { forward: true, ..Controls::default() });
                        let next = world.view.flight.person.eye;
                        moved = (next.x - eye.x).hypot(next.z - eye.z) > 3.;
                    }
                    if moved || left(&world) >= 0.35 {
                        let why = if moved { "거리로 나감".to_string() } else { blockers(&world, &stage) };
                        println!("{key} {dir} 계단 {from}에서 {to}: {n}번째 자리 앞 {:.1} m에서 멈춤. {why}", left(&world));
                        blocked(&world, c, st.d, goal.y);
                        failed.push(format!("{key} {dir} 계단 {from}에서 {to} {n}번째"));
                        break;
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "막힌 자리: {failed:#?}");
}

/// 도봉산역의 7호선 승강장에서 1호선 두 승강장까지 걸어갔다가 돌아온다. 자리는
/// `dobongsan_transfer.rs`의 s(남쪽), u(동쪽)로 적고, 높이는 두 노선의 레일에서 읽는다. 걷다가 거리로 자리가
/// 바뀌어도 실패다.
#[cfg(feature = "app-look")]
#[test]
fn the_transfer_at_dobongsan_is_free() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let spot = |[s, u, y]: [f64; 3]| {
        let (sin, cos) = 0.0653_f64.sin_cos();
        v3(6025. + s * sin + u * cos, y, -13634. + s * cos - u * sin)
    };
    // 7호선 승강장, 통로 끝, 계단 밑, 대합실, 1호선 승강장으로 내려가는 계단.
    let way = |u: f64, [seven, one, hall]: [f64; 3]| {
        [
            [-47.4, 28.2, seven],
            [-45., 18.3, seven],
            // 계단은 문의 자리에서 정해져 -42.7쯤에서 오르기 시작한다. 그 앞의 평평한 디딤판에 선다.
            [-43.6, 18.3, seven],
            [-25.6, 18.3, hall],
            [-25.6, u, hall],
            [-43.2, u, one],
            [-50., u, one],
        ]
        .map(spot)
    };
    let mut failed = vec![];
    for dir in [1., -1.] {
        let mut sim = local(&db, &net, "K7", dir);
        let course = sim.course.clone();
        let c = &*course;
        let d = c.stations.iter().find(|s| s.stop.code == "710").unwrap().d;
        let rail = stop_level(c, "K1", "113").expect("1호선의 레일");
        let levels = [c.frame(d).y + c.line.train.floor - 0.026, rail + 1.12, rail + 8.02];
        let slope = ((levels[2] - levels[0]) / 13.5).atan().to_degrees();
        println!("{dir}: 7호선 {:.2}, 1호선 {:.2}, 대합실 {:.2}, 통로 계단 {slope:.1}도", levels[0], levels[1], levels[2]);
        assert!((0. ..=35.).contains(&slope), "통로 계단이 {slope:.1}도다");
        place(&mut sim, d);
        let (mut world, mut stage) = open(&sim, &net);
        world.switch_to(&sim, Mode::Free, &mut stage);
        let mut now = 1e6;
        draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
        for u in [7.6, -7.6] {
            let out = way(u, levels);
            let mut back = out;
            back.reverse();
            for (how, line) in [("1호선으로", out), ("7호선으로", back)] {
                let (p, q) = (line[0], line[1]);
                world.arrive(Arrival { feet: v3(p.x, p.y + 0.1, p.z), yaw: facing(p, q), d, way: None });
                draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
                for (i, &q) in line.iter().enumerate().skip(1) {
                    let left = |world: &RailWorld| {
                        let person = &world.view.flight.person;
                        (person.eye.x - q.x).hypot(person.eye.z - q.z).max((person.feet - q.y).abs())
                    };
                    let mut moved = false;
                    for _ in 0..30 * 40 {
                        if left(&world) < 0.35 || moved {
                            break;
                        }
                        let eye = world.view.flight.person.eye;
                        world.view.flight.person.yaw = facing(eye, q);
                        world.step_flight(&sim, 1. / 30., Controls { forward: true, ..Controls::default() });
                        let next = world.view.flight.person.eye;
                        moved = (next.x - eye.x).hypot(next.z - eye.z) > 3.;
                    }
                    if moved || left(&world) >= 0.35 {
                        let why = if moved { "거리로 나감".to_string() } else { blockers(&world, &stage) };
                        println!("{dir} {u} {how} {i}: {:.1} m 앞에서 멈춤. {why}", left(&world));
                        failed.push(format!("{dir} {u} {how} {i}"));
                        break;
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "막힌 자리: {failed:#?}");
}

/// `x`, `z`에서 `reach` 안에 있어 사람을 막을 수 있는 것. 재질과 닿은 자리(세계 좌표), 발에서 잰 높이를 적는다.
fn around(world: &RailWorld, stage: &Stage, (x, z): (f64, f64), reach: f64) -> Vec<String> {
    let person = &world.view.flight.person;
    let (mut whole, mut out) = (stage.whole(), vec![]);
    for draw in std::mem::take(&mut whole.draws) {
        let name = world.kit.material(draw.material).name.to_string();
        whole.draws = vec![draw];
        let mut solids = Solids::default();
        solids.clear(x, person.feet, z, 0);
        shells(&whole).iter().for_each(|s| solids.add(s));
        // 넘어설 수 있는 0.6 m 위로 키 1.8 m까지 20 cm씩 본다.
        let hits: Vec<_> = (3..9).filter_map(|i| {
            let low = f64::from(i) * 0.2;
            solids.touch(x, z, person.feet + low, person.feet + low + 0.2, reach).map(|t| (low, t))
        }).collect();
        if let (Some((low, (_, a, b))), Some((high, _))) = (hits.first(), hits.last()) {
            out.push(format!("{name} (x {a:.2}, z {b:.2}, 발에서 {low:.1}~{:.1} m)", high + 0.2));
        }
    }
    out
}
/// `x`, `z`의 발이 닿는 둘레에서 두 높이 사이에 있는 것. 출구 앞의 무언가에 올라선 사람은 그것을 이미 밟고 있어 `around`에는
/// 나오지 않는다. 재질과, 닿은 삼각형들의 자리와 높이(세계 좌표)를 적는다.
fn underfoot(world: &RailWorld, stage: &Stage, (x, z): (f64, f64), [low, high]: [f64; 2]) -> Vec<String> {
    // 사람의 발은 0.28 m까지 닿는다.
    const REACH: f64 = 0.3;
    let (mut whole, mut out) = (stage.whole(), vec![]);
    for draw in std::mem::take(&mut whole.draws) {
        let name = world.kit.material(draw.material).name.to_string();
        whole.draws = vec![draw];
        let mut solids = Solids::default();
        solids.clear(x, low, z, 0);
        shells(&whole).iter().for_each(|s| solids.add(s));
        if solids.touch(x, z, low, high, REACH).is_none() {
            continue;
        }
        let found = solids.touching(x, z, low, high, REACH);
        let span = |k: usize| {
            let all = || found.iter().flat_map(move |t| [t[k], t[k + 3], t[k + 6]]);
            format!("{:.2}~{:.2}", all().fold(f64::INFINITY, f64::min), all().fold(f64::NEG_INFINITY, f64::max))
        };
        out.push(format!("{name} (x {}, 높이 {}, z {}, 삼각형 {}개)", span(0), span(1), span(2), found.len()));
    }
    out
}
/// 멈춰 선 사람의 바로 앞에 있는 것.
fn blockers(world: &RailWorld, stage: &Stage) -> String {
    let person = &world.view.flight.person;
    around(world, stage, (person.eye.x - person.yaw.sin() * 0.25, person.eye.z - person.yaw.cos() * 0.25), 0.3).join(", ")
}
/// 멈춰 선 자리와 앞을 막은 삼각형을 역 가운데와 그 자리의 레일에서 잰 값으로 적는다.
fn blocked(world: &RailWorld, c: &Course, middle: f64, goal: f64) {
    let person = &world.view.flight.person;
    let local = |x: f64, y: f64, z: f64| {
        let mut d = middle;
        for _ in 0..20 {
            let p = c.frame(d);
            d += (x - p.x) * p.dx + (z - p.z) * p.dz;
        }
        let p = c.frame(d);
        format!("({:+.2}, {:.2}, {:.2})", d - middle, (z - p.z) * p.dx - (x - p.x) * p.dz, y - p.y)
    };
    let eye = person.eye;
    println!("  멈춘 자리 {}, 목표 높이까지 {:.2} m", local(eye.x, person.feet, eye.z), goal - person.feet);
    for t in person.obstacles(0.3).iter().take(6) {
        println!("    막은 면 {} {} {}", local(t[0], t[1], t[2]), local(t[3], t[4], t[5]), local(t[6], t[7], t[8]));
    }
}

/// 거리의 출구 앞에서 안쪽을 보고 3초, 역 안에서 다시 바깥쪽을 보고 8초 걷는다. 웹의
/// `scripts/seoul/audit-walk.mjs`와 같은 규칙이다. 걷는 도중에 자리가 바뀌어야 지나간 것이다.
/// 보도 높이로 올린 출구는 먼저 둘레의 보도에서 출구 앞까지 걸어 올라간다. `STREET=1`이면 올리지 않은 출구도 그렇게 한다.
/// 승강장에서 그 자리까지 걸을 수 있는지는 `every_stair_can_be_walked`가 본다.
#[test]
#[ignore = "takes minutes for each line"]
fn every_exit_can_be_entered() {
    let wanted = std::env::var("STOPS").ok();
    street_walks(wanted.as_deref(), None);
}

#[test]
#[ignore = "거리 출구를 양방향으로 오간다"]
fn station_access_exits() {
    street_walks(None, Some(&["Kh", "K9", "K9X"]));
}

/// 자료에는 있지만 모형을 짓지 못하는 출구와 그 까닭. 여기에 없는 출구를 건너뛰면 실패로 친다.
const UNBUILT: [(&str, &str, &str); 5] = [
    ("두정", "1", "지도의 자리가 구내 선로에서 0.93 m다. 다리 높이의 바닥이 있어야 할 것으로 본다(추정)"),
    ("성균관대", "1", "지도의 자리가 구내 선로에서 1.41 m다. 다리 높이의 바닥이 있어야 할 것으로 본다(추정)"),
    ("구리", "3", "지도의 자리가 구내 선로에서 0.35 m다"),
    ("초월", "2", "지도의 자리가 구내 선로에서 1.85 m다"),
    ("한양대", "1", "까닭을 가리지 못했다. 구내 선로는 가까이 없고, 같은 역의 이름 없는 문은 걷는다"),
];

fn street_walks(wanted: Option<&str>, routes: Option<&[&str]>) {
    static LAND: OnceLock<Arc<LandData>> = OnceLock::new();
    for_lines(routes, |db, net, key, dir, failed| {
        let mut sim = local(db, net, key, dir);
        let course = sim.course.clone();
        let c = &*course;
        let land = SeoulLand::new(&course.map(), LAND.get_or_init(|| LandData::load().unwrap()), &Arc::new(Clearance::new(&course.map())));
        let (station, exits): (_, &[&str]) = match key {
            "Kh" => ("신둔도예촌", &["1", "2"]),
            _ => ("당산", &["5", "6", "7", "8", "9", "10", "11", "12", "13"]),
        };
        let mut attempted = BTreeMap::new();
        let mut skipped = vec![];
        for (i, st) in c.stations.iter().enumerate() {
            if routes.is_some() && st.stop.name != station {
                continue;
            }
            if wanted.as_ref().is_some_and(|w| !w.split(',').any(|w| w == st.stop.name)) {
                continue;
            }
            place(&mut sim, st.d.clamp(0., c.length));
            let (mut world, mut stage) = open(&sim, net);
            world.switch_to(&sim, Mode::Free, &mut stage);
            let mut now = 1e6;
            draw(&mut world, &mut stage, &sim, &noon(), &mut now, 0.);
            let now = std::cell::Cell::new(now);
            // `ways`는 출구마다 거리와 안쪽 자리를 이 차례로 낸다.
            let p = c.frame(st.d);
            let mine: Vec<&Entry> = entrances().filter(|e| e.station == st.stop.name && (p.x - e.x).hypot(p.z - e.z) < 500.).collect();
            let ways = world.ways(i);
            if mine.is_empty() {
                println!("{key} {dir} {} 출구 자료 없음", st.stop.name);
                continue;
            }
            for (e, way) in mine.iter().zip(ways.chunks_exact(2)) {
                let name = if e.exit.is_empty() { e.node } else { e.exit };
                // 선로 위나 벼랑이라 모형을 만들지 않는 출구다.
                if entrance_levels(&*land, e).is_none() {
                    let known = UNBUILT.iter().find(|(at, exit, _)| *at == st.stop.name && *exit == name);
                    println!("{key} {dir} {} 출구 {name} 짓지 않음: {}", st.stop.name, known.map_or("까닭이 적히지 않음", |k| k.2));
                    skipped.push(format!("{} {name}", st.stop.name));
                    if known.is_none() {
                        failed.push(format!("{key} {dir} {} 출구 {name} 짓지 않아 걷지 못함", st.stop.name));
                    }
                    continue;
                }
                let load = |world: &mut RailWorld, stage: &mut Stage| {
                    let mut at = now.get();
                    draw(world, stage, &sim, &noon(), &mut at, 0.);
                    now.set(at);
                };
                let settle = |world: &mut RailWorld, stage: &mut Stage| {
                    load(world, stage);
                    load(world, stage);
                    for _ in 0..45 {
                        world.step_flight(&sim, 1. / 60., Controls::default());
                        // 순환의 이음매를 넘어 선 출구에서는 거리가 반대쪽 끝에서 이어져, 그 둘레를 다시 만든다.
                        if !world.surrounded() {
                            load(world, stage);
                        }
                    }
                };
                // 목표를 보며 걷는다. 다른 곳으로 이어지면 0, 아니면 남은 거리.
                let trail = std::cell::RefCell::new(vec![]);
                let toward = |world: &mut RailWorld, stage: &mut Stage, x: f64, z: f64, seconds: usize| {
                    trail.borrow_mut().clear();
                    for frame in 0..seconds * 60 {
                        // 앱은 걷는 동안에도 둘레를 불러온다. 불러오지 않으면 사람이 그 자리에 멈춘다.
                        if !world.surrounded() {
                            load(world, stage);
                        }
                        let (eye, feet) = (world.view.flight.person.eye, world.view.flight.person.feet);
                        if frame % 12 == 0 {
                            trail.borrow_mut().push(format!("({:.2}, {feet:.2}, {:.2})", eye.x, eye.z));
                        }
                        world.view.flight.person.yaw = (eye.x - x).atan2(eye.z - z);
                        world.step_flight(&sim, 1. / 60., Controls { forward: true, ..Controls::default() });
                        let next = world.view.flight.person.eye;
                        // 계단이 출구 바로 아래면 높이만 바뀐다. 떨어질 때는 한 번에 1 m를 넘지 않는다.
                        if (next.x - eye.x).hypot(next.z - eye.z) > 3. || (world.view.flight.person.feet - feet).abs() > 2. {
                            return 0.;
                        }
                    }
                    let eye = world.view.flight.person.eye;
                    (eye.x - x).hypot(eye.z - z).max(0.1)
                };
                let mut say = |what: &str, left: f64| {
                    println!("{key} {dir} {} 출구 {name} {what}: {}", st.stop.name, if left == 0. { "지나감".into() } else { format!("남은 거리 {left:.1} m") });
                    if routes.is_some() {
                        let record = attempted.entry(name.to_string()).or_insert([None; 2]);
                        match what {
                            "들어가기" => record[0] = Some(left == 0.),
                            "나오기" => record[1] = Some(left == 0.),
                            _ => {}
                        }
                    }
                    if left > 0. {
                        failed.push(format!("{key} {dir} {} 출구 {name} {what} {left:.1} m", st.stop.name));
                    }
                    left == 0.
                };
                // `from`에서 `yaw` 쪽을 보고 섰을 때의 앞과 옆, 높이.
                let seen = |world: &RailWorld, from: (f64, f64, f64), (s, k): (f64, f64)| {
                    let person = &world.view.flight.person;
                    let (x, z) = (person.eye.x - from.0, person.eye.z - from.2);
                    format!("앞 {:.1} 옆 {:.1} 높이 {:.1}", x * s + z * k, x * k - z * s, person.feet - from.1)
                };
                // 보도 높이로 올린 출구는 보도에서 걸어 올라갈 수 있어야 한다. 가로등이나
                // 정류장이 막는 자리가 있으므로 둘레의 보도 스물네 곳까지 차례로 본다.
                let (s, k) = e.yaw.sin_cos();
                let at = |u: f64, v: f64| (e.x + k * u + s * v, e.z - s * u + k * v);
                let door = at(0., -e.length / 2. - 1.);
                let step = doorstep(&*land, e, door.0, door.1);
                if step > land.ground(door.0, door.1) + 0.01 || std::env::var_os("STREET").is_some() {
                    println!("  출구 {name} 올림 {:.2} m, 바닥 {step:.2}", step - land.ground(door.0, door.1));
                    let mut from: Vec<_> = [7., 10., 5., 13.].into_iter().flat_map(|far| (0..32).map(move |i| (far, f64::from(i) * std::f64::consts::PI / 16.)))
                        .map(|(far, turn)| (door.0 + turn.sin() * far, door.1 + turn.cos() * far))
                        .filter(|(x, z)| !at_entrance(*x, *z, 0.5) && land.paving(*x, *z).is_finite())
                        .collect();
                    // 건물이 보도를 덮은 자리에는 설 수 없다. 거기서 떠나면 건물 안에서 벽에 막힌다.
                    let paved = from.len();
                    from.retain(|(x, z)| !beside_building(*x, *z, 0.4));
                    // 똑바로 걷기만 하므로 출구의 뒤나 옆에서 떠나면 제 벽에 막힌다. 앞쪽부터 본다.
                    let ahead = |&(x, z): &(f64, f64)| ((x - door.0) * s + (z - door.1) * k) / (x - door.0).hypot(z - door.1);
                    from.sort_by(|a, b| ahead(a).total_cmp(&ahead(b)));
                    from.truncate(24);
                    let mut left = f64::INFINITY;
                    let mut tried = vec![];
                    for (x, z) in &from {
                        let feet = v3(*x, land.paving(*x, *z).max(land.ground(*x, *z)) + 0.2, *z);
                        world.arrive(Arrival { feet, yaw: 0., d: way[0].d, way: None });
                        settle(&mut world, &mut stage);
                        // 출구의 뒤나 옆에서는 사람도 옆벽을 돌아 앞으로 간다.
                        if ahead(&(*x, *z)) > -0.2 {
                            let across = (*x - e.x) * k - (*z - e.z) * s;
                            let round = |v: f64| at((e.width / 2. + 1.1) * if across < 0. { -1. } else { 1. }, v);
                            for v in [e.length / 2. + 0.6, -e.length / 2. - 2.] {
                                let corner = round(v);
                                toward(&mut world, &mut stage, corner.0, corner.1, 4);
                            }
                        }
                        let near = toward(&mut world, &mut stage, door.0, door.1, 7);
                        let v = 2.6 - e.length / 2.;
                        let inside = at(0., v);
                        // 출구에서 본 자리(옆, 안쪽)와 높이.
                        let own = |x: f64, z: f64| format!("({:.1}, {:.1})", (x - e.x) * k - (z - e.z) * s, (x - e.x) * s + (z - e.z) * k);
                        let stood = |world: &RailWorld, stage: &Stage| {
                            let person = &world.view.flight.person;
                            format!("{} 높이 {:.2} [{}]", own(person.eye.x, person.eye.z), person.feet, blockers(world, stage))
                        };
                        let first = stood(&world, &stage);
                        let rest = if near == 0. { 0. } else { toward(&mut world, &mut stage, inside.0, inside.1, 4) };
                        left = left.min(rest);
                        if left == 0. {
                            break;
                        }
                        tried.push(format!("  {}에서 떠나 문 앞까지 {near:.1} m: {first}, 안까지 {rest:.1} m: {}", own(*x, *z), stood(&world, &stage)));
                    }
                    if from.is_empty() && paved > 0 {
                        say("거리에서, 보도가 모두 건물 안", 1.);
                    } else if from.is_empty() {
                        println!("{key} {dir} {} 출구 {name} 거리에서: 둘레에 보도 없음", st.stop.name);
                    } else {
                        if !say("거리에서", left) {
                            println!("  막은 것: {}", blockers(&world, &stage));
                            tried.iter().for_each(|line| println!("{line}"));
                        }
                    }
                }
                world.arrive(way[0].clone());
                settle(&mut world, &mut stage);
                let mouth = (e.x - e.yaw.sin() * e.length / 2., way[0].feet.y, e.z - e.yaw.cos() * e.length / 2.);
                let began = seen(&world, mouth, e.yaw.sin_cos());
                let start = world.view.flight.person.eye;
                let raised = world.view.flight.person.feet;
                // 지나가더라도 출구 앞 끝에서 이만큼(m) 안에 있는 것을 적는다. 두 방향을 견줄 때 쓴다.
                if let Some(reach) = std::env::var("LOOK").ok().and_then(|v| v.parse().ok()) {
                    println!("  둘레 {}", around(&world, &stage, (mouth.0, mouth.2), reach).join(", "));
                }
                let (s, k, v) = (e.yaw.sin(), e.yaw.cos(), 2.6 - e.length / 2.);
                let left = toward(&mut world, &mut stage, e.x + s * v, e.z + k * v, 3);
                if !say("들어가기", left) {
                    println!("  선 자리 {began}, 멈춘 자리 {}, 출구 (x {:.2}, z {:.2}, 방향 {:.4})", seen(&world, mouth, e.yaw.sin_cos()), e.x, e.z, e.yaw);
                    println!("  막은 것: {}", blockers(&world, &stage));
                    println!("  걸은 길(0.2초마다): {}", trail.borrow().join(" "));
                    println!("  출구 둘레 1.5 m: {}", around(&world, &stage, (mouth.0, mouth.2), 1.5).join(", "));
                    // 한 걸음(0.6 m)보다 높은 곳에서 떠났으면 무엇을 밟고 섰는지 적는다. 바닥은 `mouth.1`보다 0.2 m 낮다.
                    if raised > mouth.1 + 0.4 {
                        let under = underfoot(&world, &stage, (start.x, start.z), [mouth.1 - 0.1, raised + 0.05]);
                        println!("  밟고 선 것: {}", under.join(", "));
                    }
                    continue;
                }
                settle(&mut world, &mut stage);
                let Some(path) = &way[1].way else { continue };
                let (dx, dz) = (path[1].x - path[0].x, path[1].z - path[0].z);
                let run = dx.hypot(dz);
                let (s, k, end) = (dx / run, dz / run, (path[1].x, path[1].y, path[1].z));
                let began = seen(&world, end, (s, k));
                // 대합실이 길면 끝 벽에 닿아야 나간다. 벽보다 먼 곳을 보고 걷는다.
                let mut left = toward(&mut world, &mut stage, end.0 + s * 60., end.2 + k * 60., 14);
                let stop = seen(&world, end, (s, k));
                let eye = world.view.flight.person.eye;
                // 들어온 출구 앞으로 나와야 한다.
                let off = (eye.x - e.x).hypot(eye.z - e.z);
                if left == 0. && off > 14. {
                    println!("  다른 곳으로 나옴: 출구에서 {off:.1} m");
                    left = off;
                } else if left > 0. {
                    println!("  선 자리 {began}, 멈춘 자리 {stop}, 끝 (x {:.2}, z {:.2})", end.0, end.2);
                    println!("  막은 것: {}", blockers(&world, &stage));
                }
                say("나오기", left);
            }
        }
        println!("{key} {dir} 짓지 않아 건너뛴 출구 {}곳: {}", skipped.len(), skipped.join(", "));
        if routes.is_some() {
            let tested = attempted.values().flatten().flatten().count();
            let stuck = attempted.values().flatten().filter(|v| **v == Some(false)).count();
            println!("{key} {dir} {station} 거리 출구 {tested}회 실패 {stuck}");
            for &name in exits {
                match attempted.get(name) {
                    Some([Some(_), Some(_)]) => {}
                    // 들어가기가 막힌 경우에는 실패를 한 번만 집계한다.
                    Some([Some(false), None]) => println!("{key} {dir} {station} 출구 {name} 나오기 미시도"),
                    Some([Some(true), None]) => failed.push(format!("{key} {dir} {station} 출구 {name} 복귀 경로 누락")),
                    _ => failed.push(format!("{key} {dir} {station} 출구 {name} 진입 경로 누락")),
                }
            }
        }
    });
}

/// 열차를 달리는 채로 `d`에 옮긴다.
fn place(sim: &mut Simulation, d: f64) {
    let course = sim.course.clone();
    sim.position = d;
    sim.elapsed += 3.;
    (sim.speed, sim.accel, sim.notch, sim.buzzer, sim.stage) = (12., 0., 0, 0., 1.);
    let here = sim.calls.iter().rposition(|i| course.stations[*i].berth <= d + 1.25).unwrap_or(0);
    sim.current = sim.calls[here];
    sim.target = sim.calls.get(here + 1).copied().unwrap_or(sim.last);
    (sim.phase, sim.doors) = (Phase::Driving, 0.);
    if let Some(changeover) = &mut sim.changeover {
        changeover.update(d, true);
    }
    sim.update_brakes(0.);
}
