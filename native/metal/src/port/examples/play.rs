//! 이식한 코드만으로 운행한다. 화면 없이 창과 같은 속도로 프레임을 돌리며 사람처럼 몰고, 프레임마다
//! 걸린 CPU 시간과 렌더러에 넘긴 양을 적는다.
//!
//! ```sh
//! cargo run --release -p seoul-port --features oracle --example play -- K3 옥수 1 60 [drive|ride]
//! cargo run --release -p seoul-port --features oracle --example play -- all 20    # 모든 계통 양방향, 기다리지 않음
//! cargo run --release -p seoul-port --features oracle --example play -- again 6   # 두 노선을 오가며 힙이 느는지
//! ```
use seoul_port::game::{Action, Effect, Game, Key, KeyPress, Stage as GameStage};
use seoul_port::scene::world::RailWorld;
use seoul_port::scene::world::controls::Stagehand;
use seoul_port::scene::world::stage::{Calls, Stage};
use seoul_port::session::{Pick, Railway};
use seoul_port::seoul::environment::{Preferences, Quality};
use seoul_port::simulation::{Mode, Phase};
use std::sync::Arc;
use std::time::{Duration, Instant};

const FRAME: f64 = 1000. / 60.;

/// 이 스레드가 실제로 쓴 CPU 시간(ms). 다른 일로 바쁜 기계에서도 순서를 빼앗긴 동안은 세지 않는다.
fn cpu() -> f64 {
    #[repr(C)]
    struct Time {
        seconds: i64,
        nanos: i64,
    }
    unsafe extern "C" {
        fn clock_gettime(clock: u32, out: *mut Time) -> i32;
    }
    const THREAD: u32 = 16;
    let mut now = Time { seconds: 0, nanos: 0 };
    // SAFETY: `Time` is `timespec` on 64-bit macOS.
    assert_eq!(unsafe { clock_gettime(THREAD, &mut now) }, 0);
    now.seconds as f64 * 1e3 + now.nanos as f64 * 1e-6
}

struct Player {
    game: Game,
    world: RailWorld,
    stage: Stage,
}
impl Player {
    fn with<T>(&mut self, call: impl FnOnce(&mut Game, &mut Stagehand) -> T) -> T {
        call(&mut self.game, &mut Stagehand { world: &mut self.world, sink: &mut self.stage, complete: false })
    }
    fn press(&mut self, key: Key) {
        self.with(|game, scene| {
            game.key(scene, KeyPress { key, repeat: false, shift: false, control: false, command: false });
            game.key_up(key);
        });
    }
    /// What a careful driver does about twice a second.
    fn drive(&mut self) {
        let sim = &self.game.sim;
        let change = sim.changeover.as_ref();
        if change.is_some_and(|c| c.neutral && c.can_switch_power()) {
            return self.press(Key::Letter(b'J'));
        }
        if change.is_some_and(|c| !c.neutral && c.can_switch_signal()) {
            return self.press(Key::Letter(b'K'));
        }
        let gap = sim.reference() - sim.velocity();
        let notch = match sim.phase {
            Phase::Stopped => return self.press(Key::Space),
            Phase::Open if sim.stage > 12. => return self.press(Key::Space),
            Phase::Closed if sim.buzzer == 0. => 4,
            Phase::Driving if sim.remaining() < 1.2 => -5,
            Phase::Driving if gap > 6. => 4,
            Phase::Driving if gap > 2. => 1,
            Phase::Driving if gap < -3. => -6,
            Phase::Driving if gap < 0. => -3,
            _ => 0,
        };
        if notch != sim.notch {
            self.with(|game, scene| game.set_handle(scene, notch));
        }
    }
}
/// Bytes of the heap in use, in MB. What was freed does not count, even if
/// the system has not got it back, so a leak shows here.
fn heap() -> f64 {
    #[repr(C)]
    #[derive(Default)]
    struct Statistics {
        blocks: u32,
        size: usize,
        most: usize,
        reserved: usize,
    }
    unsafe extern "C" {
        fn malloc_zone_statistics(zone: *mut std::ffi::c_void, out: *mut Statistics);
    }
    let mut out = Statistics::default();
    // SAFETY: the structure is malloc_statistics_t, and null means all zones.
    unsafe { malloc_zone_statistics(std::ptr::null_mut(), &mut out) };
    out.size as f64 / 1048576.
}
fn report(name: &str, times: &mut [f64]) {
    times.sort_by(f64::total_cmp);
    let at = |q: f64| times.get(((times.len() as f64 - 1.) * q) as usize).copied().unwrap_or(0.);
    let slow = times.iter().filter(|t| **t > 8.).count();
    println!(
        "{name}: 중앙 {:.2} ms, 95% {:.2}, 99% {:.2}, 최대 {:.2}, 8 ms 넘음 {slow}/{}",
        at(0.5),
        at(0.95),
        at(0.99),
        at(1.),
        times.len()
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    seoul_port::seoul::city::set_source_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../public"));
    let begin = Instant::now();
    let railway = Railway::open().unwrap();
    println!("노선 자료 {:.0} ms", begin.elapsed().as_secs_f64() * 1e3);
    let pick = |key: &str, index: usize, dir: f64| Pick { key: key.into(), index, dir, booking: None, vehicle: "312025".into() };
    if let [all, seconds] = &args[..]
        && all == "all"
    {
        let mut failed = vec![];
        for line in railway.network.iter() {
            for dir in [1., -1.] {
                let n = line.stops.len();
                let mode = if dir == 1. { Mode::Drive } else { Mode::Ride };
                let from = pick(&line.code, if dir == 1. { n / 3 } else { n - 1 - n / 3 }, dir);
                println!("== {} {} {dir}", line.code, line.stops[from.index].name);
                let run = || trip(&railway, &from, mode, seconds.parse().unwrap(), false);
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)).is_err() {
                    failed.push(format!("{} {dir}", line.code));
                }
            }
        }
        println!("실패 {}: {}", failed.len(), failed.join(", "));
        std::process::exit(i32::from(!failed.is_empty()));
    }
    if let [again, times] = &args[..]
        && again == "again"
    {
        // The heap has to stay the same once the files are read.
        for k in 0..times.parse().unwrap() {
            for (key, station) in [("K3", "옥수"), ("K7", "자양")] {
                let line = railway.line(key).unwrap();
                let index = line.stops.iter().position(|s| s.name == station).unwrap();
                trip(&railway, &pick(key, index, 1.), Mode::Ride, 4., false);
                println!("{k} {key} 뒤 힙에서 쓰는 중 {:.1} MB", heap());
            }
        }
        return;
    }
    let [key, station, dir, seconds, rest @ ..] = &args[..] else { panic!("play <계통> <역> <1|-1> <초> [drive|ride]") };
    let mode = if rest.first().is_some_and(|m| m == "ride") { Mode::Ride } else { Mode::Drive };
    let line = railway.line(key).expect("계통 없음");
    let index = line.stops.iter().position(|s| s.name == *station).expect("역 없음");
    trip(&railway, &pick(key, index, dir.parse().unwrap()), mode, seconds.parse().unwrap(), true);
}

/// `paced`: as fast as a window shows it, else as fast as it goes.
fn trip(railway: &Railway, pick: &Pick, mode: Mode, seconds: f64, paced: bool) {
    let begin = Instant::now();
    let preferences = Preferences { quality: Quality::High, time: "12:00".into(), ..Preferences::default() };
    let game = railway.depart(pick, mode, preferences, 1_797_562_800_000., None).unwrap();
    println!("운행 준비 {:.0} ms", begin.elapsed().as_secs_f64() * 1e3);

    let start = Instant::now();
    let mut stage = Stage::default();
    let world = RailWorld::open(&game.sim, &railway.network, Game::first_view(mode), 16. / 9., &mut stage).unwrap();
    println!("장면 열기 {:.0} ms", start.elapsed().as_secs_f64() * 1e3);
    let mut p = Player { game, world, stage };
    let start = Instant::now();
    p.with(|game, scene| game.begin(scene, 0.));
    println!("첫 프레임 {:.0} ms", start.elapsed().as_secs_f64() * 1e3);

    let (mut times, mut work, mut heavy) = (vec![], vec![], Calls::default());
    let mut events = vec![];
    // The clock starts here, so the first frame is not taken for a hitch.
    let clock = Instant::now();
    let frames = (seconds * 1000. / FRAME) as usize;
    p.stage.take();
    for k in 1..=frames {
        let now = k as f64 * FRAME;
        p.with(|game, scene| game.tick(scene, now));
        if mode == Mode::Drive && k % 30 == 0 {
            p.drive();
        }
        match k % 1800 {
            // Look around now and then, and back at the line.
            900 => p.press(Key::Digit(5)),
            1080 => p.press(Key::Digit(8)),
            1260 => p.press(Key::Digit(3)),
            1440 => p.press(Key::Digit(2)),
            _ => (),
        }
        let (frame, before) = (Instant::now(), cpu());
        p.with(|game, scene| game.frame(scene, now));
        let (used, spent) = (cpu() - before, frame.elapsed().as_secs_f64() * 1e3);
        work.push(used);
        times.push(spent);
        let calls = p.stage.take();
        if calls.inserted > heavy.inserted {
            heavy = calls;
        }
        if paced && used > 4. {
            println!("  느린 프레임 {:.1}초 CPU {used:.1} ms, 벽시계 {spent:.0} ms, 시점 {:?}, 남은 일 {}, {calls:?}", now / 1e3, p.world.view.mode, p.world.pending());
        }
        for effect in p.game.effects() {
            if let Effect::Event(name, at) = effect {
                events.push(format!("{name:?} {at:.1}"));
            }
        }
        if p.game.stage != GameStage::On {
            break;
        }
        // Other threads build meanwhile, as they do behind a window.
        if paced {
            std::thread::sleep(Duration::from_secs_f64((now / 1e3 - clock.elapsed().as_secs_f64()).max(0.)));
        }
    }
    report("프레임 CPU", &mut work);
    report("프레임 벽시계", &mut times);
    let s = &p.game.sim;
    println!("가장 많이 넣은 프레임 {heavy:?}");
    println!("{:.0} m 주행, {}역 정차, 평균 {}점, 상태 {:?}, 단계 {:?}", s.distance_travelled, s.results.len(), s.score(), s.phase, p.game.stage);
    println!("사건: {}", events.join(", "));
    p.with(|game, scene| game.act(scene, Action::Pause));
    let (kit, course) = (Arc::downgrade(&p.world.kit), Arc::downgrade(&p.world.course));
    p.world.dispose(&mut p.stage);
    assert!(p.stage.is_empty(), "남은 모델이 있습니다");
    drop(p.game);
    // Building threads may still finish what they were at.
    for _ in 0..100 {
        if kit.strong_count() + course.strong_count() == 0 {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let left = [kit.strong_count(), course.strong_count()];
    if left != [0, 0] {
        println!("풀리지 않은 참조: 재질표 {}, 노선 {}", left[0], left[1]);
    }
}
