//! JavaScript 없는 경로의 성능을 화면 밖에서 잰다. 창과 소리를 쓰지 않는다.
//!
//! ```sh
//! cargo run --release -p seoul-render --features oracle --example perf-native -- frame K3 옥수 1 600     # 옥수에서 출발해 600프레임
//! cargo run --release -p seoul-render --features oracle --example perf-native -- pieces K3 옥수 1 3000  # 앞 3 km의 조각마다 만드는 시간
//! cargo run --release -p seoul-render --features oracle --example perf-native -- open K3 옥수 1          # 첫 화면까지
//! cargo run --release -p seoul-render --features oracle --example perf-native -- ride K1 서울역 1 500    # 갱구 앞뒤의 프레임 시계열
//! cargo run --release -p seoul-render --features oracle --example perf-native -- ride K1 남영 -1 1500 --passes  # 패스별 GPU도
//! cargo run --release -p seoul-render --features oracle --example perf-native -- ride K3 금호 1 400 --passes --hz 0  # 쉬지 않고 그려 클럭의 영향을 본다
//! cargo run --release -p seoul-render --features oracle --example perf-native -- overlap K3 옥수 1 600   # 두 프레임을 겹쳐 돌린 간격
//! cargo run --release -p seoul-render --features oracle --example perf-native -- pace K1 서울역 1 5000     # 60 Hz로 보내고 완료 간격
//! ```
//! `frame --passes`는 프레임마다 성능 코어와 효율 코어에서 쓴 명령어와 사이클도 적는다. `--thread`로
//! 그리는 스레드의 스케줄링을 바꿔 코어 배치의 영향을 본다.
//!
//! 결과는 한 줄에 하나씩 JSON으로 표준 출력에 낸다. `scripts/perf/native.mjs`가 표로 모은다.
//!
//! 다른 일로 바쁜 기계에서도 견줄 수 있게 벽시계와 함께 이 스레드가 쓴 CPU 시간, 명령어, 사이클을
//! 적는다. 명령어 수는 부하에 거의 흔들리지 않는다.
use seoul_port::{
    game::{Game, Key, KeyPress},
    geom::Matrix4,
    material::Surfaces,
    model::{Instance, LateTextures, Model, ModelId, SceneSink, Shape},
    scene::{
        bridges::spans,
        cityscape::{self, Blocks, City},
        clearance::Clearance,
        materials::LightMode,
        road_traffic::park,
        seoul_land::SeoulLand,
        street_finish::street_materials,
        world::{
            RailWorld,
            controls::Stagehand,
            ground::{Grounds, Order, Plot},
            lighting::probe_position,
            stream::SECTION,
            view::Mode as View,
            work::{Job, Key as Part, Workshop},
        },
    },
    seoul::environment::{Preferences, Quality, Weather},
    session::{Pick, Railway},
    simulation::{Mode, Phase},
};
use seoul_render::{
    frame::Frame,
    scene::{Renderer, Stats},
    tool::save,
};
use std::{
    alloc::{GlobalAlloc, Layout, System},
    collections::HashSet,
    path::Path,
    sync::Arc,
    time::{Duration, Instant},
};

/// 할당 횟수를 스레드마다 센다.
struct Counting;
thread_local!(static ALLOCATIONS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) });
// SAFETY: 모든 일을 System에 그대로 넘긴다.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.alloc(l) }
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.alloc_zeroed(l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|n| n.set(n.get() + 1));
        unsafe { System.realloc(p, l, n) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static HEAP: Counting = Counting;

#[repr(C)]
#[derive(Default)]
struct Time {
    seconds: i64,
    nanos: i64,
}
unsafe extern "C" {
    fn clock_gettime(clock: u32, out: *mut Time) -> i32;
    fn thread_selfcounts(kind: i32, out: *mut u64, size: usize) -> i32;
    fn getloadavg(out: *mut f64, n: i32) -> i32;
    fn pthread_set_qos_class_self_np(class: u32, relative: i32) -> i32;
    fn pthread_self() -> *mut std::ffi::c_void;
    fn pthread_setschedparam(thread: *mut std::ffi::c_void, policy: i32, param: *const [i32; 2]) -> i32;
    fn pthread_mach_thread_np(thread: *mut std::ffi::c_void) -> u32;
    fn thread_policy_set(thread: u32, flavor: u32, info: *const u32, count: u32) -> i32;
    fn mach_timebase_info(out: *mut [u32; 2]) -> i32;
}
const PROCESS: u32 = 12;
const THREAD: u32 = 16;
fn clock(kind: u32) -> f64 {
    let mut now = Time::default();
    // SAFETY: 64비트 macOS에서 `Time`은 `timespec`이다.
    assert_eq!(unsafe { clock_gettime(kind, &mut now) }, 0);
    now.seconds as f64 * 1e3 + now.nanos as f64 * 1e-6
}
/// 이 스레드가 지금까지 쓴 명령어와 사이클.
fn counts() -> [u64; 2] {
    let mut out = [0; 2];
    // SAFETY: 종류 1(THSC_CPI)은 u64 두 개를 쓴다.
    unsafe { thread_selfcounts(1, out.as_mut_ptr(), size_of_val(&out)) };
    out
}
/// 이 스레드가 성능 코어와 효율 코어에서 쓴 명령어와 사이클. [성능 명령어, 성능 사이클, 효율 명령어, 효율 사이클]
fn cores() -> [u64; 4] {
    let mut out = [0; 4];
    // SAFETY: 종류 2(THSC_CPI_PER_PERF_LEVEL)는 코어 종류마다 u64 두 개를 쓴다. 애플 실리콘의 코어는 두 종류다.
    unsafe { thread_selfcounts(2, out.as_mut_ptr(), size_of_val(&out)) };
    out
}
/// 그리는 스레드를 어떻게 돌릴지 정한다.
/// - `window`: 창을 가진 앱의 주 스레드와 같은 등급
/// - `fixed`: 등급에서 빠져 고정된 우선순위 47
/// - `deadline`: 16.7 ms마다 5 ms를 10 ms 안에 쓰는 시간 제약
fn rank(kind: &str) -> Result<(), String> {
    const USER_INTERACTIVE: u32 = 0x21;
    const SCHED_RR: i32 = 2;
    const TIME_CONSTRAINT: u32 = 2;
    // SAFETY: 부르는 스레드의 스케줄링만 바꾼다. 구조체의 크기는 macOS의 머리 파일과 같다.
    let done = unsafe {
        match kind {
            "window" => pthread_set_qos_class_self_np(USER_INTERACTIVE, 0),
            "fixed" => pthread_setschedparam(pthread_self(), SCHED_RR, &[47, 0]),
            // 시험할 값은 `deadline:계산,제약`으로 준다.
            _ if kind.starts_with("deadline") => {
                let own = kind.strip_prefix("deadline:").and_then(|v| v.split_once(','));
                let (work, limit) = own.and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).unwrap_or((5., 10.));
                let mut base = [1; 2];
                mach_timebase_info(&mut base);
                let ticks = |ms: f64| (ms * 1e6 * base[1] as f64 / base[0] as f64) as u32;
                let info = [ticks(1e3 / 60.), ticks(work), ticks(limit), 1];
                thread_policy_set(pthread_mach_thread_np(pthread_self()), TIME_CONSTRAINT, info.as_ptr(), 4)
            }
            _ => return Err(format!("--thread {kind}")),
        }
    };
    if done == 0 { Ok(()) } else { Err(format!("--thread {kind}: {done}")) }
}
fn load() -> f64 {
    let mut out = [0.; 1];
    // SAFETY: 값 하나를 쓸 자리를 준다.
    unsafe { getloadavg(out.as_mut_ptr(), 1) };
    out[0]
}

/// 한 구간의 비용: 벽시계 ms, CPU ms, 백만 명령어, 백만 사이클, 할당 횟수.
type Cost = [f64; 5];
struct Meter(Instant, f64, [u64; 2], u64);
impl Meter {
    fn start() -> Self {
        Self(Instant::now(), clock(THREAD), counts(), ALLOCATIONS.get())
    }
    fn stop(&self) -> Cost {
        let (n, c) = (ALLOCATIONS.get(), counts());
        let cpu = clock(THREAD) - self.1;
        let million = |k: usize| (c[k] - self.2[k]) as f64 * 1e-6;
        [self.0.elapsed().as_secs_f64() * 1e3, cpu, million(0), million(1), (n - self.3) as f64]
    }
}
const COLUMNS: [&str; 5] = ["wall", "cpu", "minstr", "mcycles", "allocs"];

fn quantiles(list: &mut [f64]) -> String {
    list.sort_by(f64::total_cmp);
    let at = |q: f64| list.get(((list.len() as f64 - 1.) * q).round() as usize).copied().unwrap_or(0.);
    format!(r#"{{"p10":{:.3},"p50":{:.3},"p95":{:.3},"p99":{:.3},"max":{:.3}}}"#, at(0.1), at(0.5), at(0.95), at(0.99), at(1.))
}
fn series(name: &str, costs: &[Cost]) {
    let cells: Vec<String> = COLUMNS
        .iter()
        .enumerate()
        .map(|(k, c)| format!(r#""{c}":{}"#, quantiles(&mut costs.iter().map(|v| v[k]).collect::<Vec<_>>())))
        .collect();
    println!(r#"{{"series":"{name}","n":{},{}}}"#, costs.len(), cells.join(","));
}
fn single(name: &str, wall: f64, cpu: f64) {
    println!(r#"{{"step":"{name}","wall":{wall:.1},"cpu":{cpu:.1}}}"#);
}
/// 단계 하나. CPU는 모든 스레드의 합이다.
fn step<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let (start, cpu) = (Instant::now(), clock(PROCESS));
    let out = f();
    single(name, start.elapsed().as_secs_f64() * 1e3, clock(PROCESS) - cpu);
    out
}

struct Setup {
    railway: Railway,
    pick: Pick,
    prefs: Preferences,
}
impl Setup {
    fn depart(&self, mode: Mode) -> Game {
        // 2026-03-20 12:00 KST. 비교 포즈와 같은 날이다.
        self.railway.depart(&self.pick, mode, self.prefs.clone(), 1_773_975_600_000., None).ok().expect("종점")
    }
}

struct Trip {
    game: Game,
    world: RailWorld,
    renderer: Renderer,
    size: [u32; 2],
    /// 운행의 시계(ms). 되돌아가지 않는다.
    now: f64,
}
impl Trip {
    fn press(&mut self, key: Key) {
        let mut scene = Stagehand { world: &mut self.world, sink: &mut self.renderer, complete: false };
        self.game.key(&mut scene, KeyPress { key, repeat: false, shift: false, control: false, command: false });
        self.game.key_up(key);
    }
    /// 조심스러운 기관사가 1초에 두 번쯤 하는 일.
    fn drive(&mut self) {
        let sim = &self.game.sim;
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
            let mut scene = Stagehand { world: &mut self.world, sink: &mut self.renderer, complete: false };
            self.game.set_handle(&mut scene, notch);
        }
    }
    /// 문을 닫고 떠나 40 km/h가 될 때까지 그리지 않고 달린다.
    fn leave(&mut self) -> Result<(), String> {
        // 2초 넘게 비면 게임이 스스로 멈추므로 여기서 시작한다.
        let mut hand = Stagehand { world: &mut self.world, sink: &mut self.renderer, complete: false };
        self.game.begin(&mut hand, self.now);
        for k in 0..180 * 60 {
            if self.game.sim.speed > 40. / 3.6 {
                return Ok(());
            }
            self.advance(k);
            // 고쳐 쓴 버퍼가 쌓이지 않게 가끔 그린다.
            if k % 60 == 0 {
                self.draw();
            }
        }
        Err(format!("3분 안에 떠나지 못했습니다: {:?}", self.game.sim.phase))
    }
    fn advance(&mut self, k: usize) {
        if k % 30 == 1 {
            self.drive();
        }
        self.now += 1e3 / 60.;
        let mut hand = Stagehand { world: &mut self.world, sink: &mut self.renderer, complete: false };
        self.game.tick(&mut hand, self.now);
        self.game.frame(&mut hand, self.now);
    }
    fn draw(&mut self) -> Stats {
        let (world, course) = (&self.world, &self.world.course);
        let hidden = world.hidden_from_probe();
        let frame = Frame {
            eye: &world.view.eye,
            lighting: &world.lighting,
            weather: &world.weather,
            glass: world.drops(),
            seconds: self.game.sim.elapsed,
            mirror: world.reflection.mirror.as_ref(),
            feed: world.feed.as_ref(),
            probe: probe_position(course, course.nearest(world.view.eye_distance).index),
            settings: world.settings,
            hidden_from_probe: &hidden,
            size: self.size,
            low: self.game.preferences.quality == Quality::Low,
            grade: Default::default(),
        };
        self.renderer.frame(&frame, self.size)
    }
}

/// 앱이 노선을 고른 뒤 첫 그림까지 하는 일을 같은 순서로 한다. 첫 그림은 거기에 필요한 셰이더만
/// 기다리고 나머지는 뒤에서 만든다.
fn open(s: &Setup, public: &Path, view: View, size: [u32; 2], cold: bool) -> Result<Trip, String> {
    let mut renderer = step("렌더러", || Renderer::headless(public.to_path_buf()))?;
    if !cold {
        renderer.warm_for(seoul_render::warm::Origin::Native, false);
    }
    let game = step("운행", || s.depart(Mode::Drive));
    let aspect = size[0] as f64 / size[1] as f64;
    let (start, cpu) = (Instant::now(), clock(PROCESS));
    let mut world = step("장면 열기", || RailWorld::open(&game.sim, &s.railway.network, view, aspect, &mut renderer))?;
    step("둘레 만들기", || world.render(&game.sim, &s.prefs, 0., 0., false, &mut renderer));
    step("사진", || renderer.settle());
    let mut trip = Trip { game, world, renderer, size, now: 0. };
    let stats = step("첫 기록", || trip.draw());
    step("첫 GPU", || trip.renderer.wait());
    single("첫 화면까지", start.elapsed().as_secs_f64() * 1e3, clock(PROCESS) - cpu);
    println!(r#"{{"first":{{"draws":{},"triangles":{},"pipelines":{}}}}}"#, stats.draws, stats.triangles, trip.renderer.gpu.pipelines());
    Ok(trip)
}

fn frames(s: &Setup, public: &Path, view: View, size: [u32; 2], count: usize, passes: bool, out: Option<&str>) -> Result<(), String> {
    let mut t = open(s, public, view, size, false)?;
    // 멈춘 화면과 달리는 화면을 따로 잰다. 멈춘 동안 남은 칸과 늦은 셰이더가 마저 들어온다.
    for (name, count, moving) in [("준비", 240, false), ("정지", count / 2, false), ("주행", count, true)] {
        if moving {
            t.leave()?;
        }
        t.renderer.profile(name != "준비");
        let (mut scene, mut record, mut total) = (vec![], vec![], vec![]);
        // 운전대 화면을 기다린 시간과, 그 프레임에 나오지 못한 횟수.
        let (mut awaited, mut behind) = (vec![], 0);
        let before = load();
        let known = t.renderer.gpu.late();
        let mut stats = None;
        for k in 1..=count {
            let pace = Instant::now();
            let before = cores();
            let m = Meter::start();
            if moving {
                t.advance(k);
            } else {
                t.now += 1e3 / 60.;
                t.world.render(&t.game.sim, &s.prefs, t.now, 0., false, &mut t.renderer);
            }
            let a = m.stop();
            let m = Meter::start();
            let made = t.draw();
            let b = m.stop();
            let after = cores();
            let million: [f64; 4] = std::array::from_fn(|i| (after[i] - before[i]) as f64 * 1e-6);
            awaited.push([made.awaited, 0., 0., 0., 0.]);
            behind += usize::from(made.behind);
            stats = Some(made);
            t.renderer.wait();
            let wall = pace.elapsed().as_secs_f64() * 1e3;
            total.push([wall, a[1] + b[1], a[2] + b[2], a[3] + b[3], a[4] + b[4]]);
            // 명령어가 많은 프레임과, 일은 적은데 멈춘 프레임.
            if name != "준비" && (a[2] + b[2] > 45. || a[0] + b[0] > 33.) {
                println!(r#"{{"spike":"{name}","frame":{k},"scene":{a:.2?},"record":{b:.2?}}}"#);
            }
            scene.push(a);
            record.push(b);
            let gpu = &mut t.renderer.gpu;
            if let Some(p) = &mut gpu.profiler {
                let known: Vec<usize> = p.times.values().map(Vec::len).collect();
                let names: Vec<String> = p.times.keys().cloned().collect();
                p.collect(&gpu.device, &gpu.queue);
                if passes && name != "준비" {
                    // 이번 프레임에 늘어난 값만 적는다.
                    let before = |n: &String| names.iter().position(|m| m == n).map_or(0, |i| known[i]);
                    let cells: Vec<_> = p.times.iter().filter(|(n, v)| v.len() > before(n)).map(|(n, v)| format!(r#""{n}":{:.3}"#, v[v.len() - 1])).collect();
                    println!(
                        r#"{{"frame":"{name}","k":{k},"d":{:.1},"cpu":{:.2},"thread":{:.2},"wait":{:.2},"cores":{million:.2?},"draws":{},"triangles":{},"gpu":{{{}}}}}"#,
                        t.game.sim.position,
                        a[0] + b[0],
                        a[1] + b[1],
                        stats.as_ref().unwrap().awaited,
                        stats.as_ref().unwrap().draws,
                        stats.as_ref().unwrap().triangles,
                        cells.join(",")
                    );
                }
            }
            // 창과 같은 속도로 달려 작업 스레드가 같은 시간을 얻게 한다.
            if moving && std::env::var_os("PERF_FAST").is_none() {
                std::thread::sleep(Duration::from_secs_f64(1. / 60.).saturating_sub(pace.elapsed()));
            }
        }
        if name == "준비" {
            continue;
        }
        series(&format!("{name} 장면"), &scene);
        series(&format!("{name} 기록"), &record);
        series(&format!("{name} 합"), &total);
        series(&format!("{name} 화면 기다림"), &awaited);
        if let Some(p) = &mut t.renderer.gpu.profiler {
            for (pass, list) in &mut p.times {
                println!(r#"{{"gpu":"{name} {pass}","n":{},"ms":{}}}"#, list.len(), quantiles(list));
            }
        }
        t.renderer.profile(false);
        let stats = stats.unwrap();
        println!(
            r#"{{"state":"{name}","load":[{before:.0},{:.0}],"draws":{},"triangles":{},"position":{:.1},"speed":{:.1},"new_pipelines":{},"pending":{},"late_screens":{behind}}}"#,
            load(),
            stats.draws,
            stats.triangles,
            t.game.sim.position,
            t.game.sim.speed * 3.6,
            t.renderer.gpu.late() - known,
            t.world.pending(),
        );
    }
    for (name, v) in std::env::vars().filter(|v| v.0 == "PERF_HOLD") {
        // 표본 추출기를 붙일 시간을 준다.
        let until = Instant::now() + Duration::from_secs_f64(v.parse().map_err(|_| name)?);
        for k in 1.. {
            if Instant::now() > until {
                break;
            }
            t.advance(k);
            t.draw();
            t.renderer.wait();
        }
    }
    if let Some(out) = out {
        save(Path::new(out), size, &t.renderer.pixels())?;
    }
    Ok(())
}

/// 창처럼 앞 프레임의 GPU를 기다리지 않고 다음 프레임을 만든다. GPU에 두 프레임까지 쌓고, 쉬지 않고
/// 그려 프레임의 간격을 잰다. 운행의 시계는 프레임마다 1/60초라 실제보다 빨리 달린다.
fn overlap(s: &Setup, public: &Path, view: View, size: [u32; 2], count: usize) -> Result<(), String> {
    let mut t = open(s, public, view, size, false)?;
    for k in 0..240 {
        t.now += 1e3 / 60.;
        t.world.render(&t.game.sim, &s.prefs, t.now, 0., false, &mut t.renderer);
        t.draw();
        if k % 2 == 0 {
            t.renderer.wait();
        }
    }
    for (name, moving) in [("정지", false), ("주행", true)] {
        if moving {
            t.leave()?;
        }
        let begin = load();
        let (mut work, mut gaps) = (vec![], vec![]);
        let mut flying = std::collections::VecDeque::new();
        let mut last = Instant::now();
        for k in 1..=count {
            let m = Meter::start();
            if moving {
                t.advance(k);
            } else {
                t.now += 1e3 / 60.;
                t.world.render(&t.game.sim, &s.prefs, t.now, 0., false, &mut t.renderer);
            }
            t.draw();
            work.push(m.stop());
            let gpu = &t.renderer.gpu;
            flying.push_back(gpu.queue.submit([]));
            if flying.len() > 2 {
                let poll = wgpu::PollType::Wait { submission_index: flying.pop_front(), timeout: None };
                gpu.device.poll(poll).map_err(|e| e.to_string())?;
            }
            let now = Instant::now();
            gaps.push([(now - last).as_secs_f64() * 1e3, 0., 0., 0., 0.]);
            last = now;
        }
        t.renderer.wait();
        series(&format!("겹침 {name} CPU"), &work);
        series(&format!("겹침 {name} 간격"), &gaps);
        println!(r#"{{"overlap":"{name}","load":[{begin:.0},{:.0}],"pending":{}}}"#, load(), t.world.pending());
    }
    Ok(())
}

/// 창처럼 60 Hz로 보내고 GPU를 기다리지 않는다. 다른 스레드가 프레임마다 GPU가 끝난 시각을 적는다.
/// GPU의 클럭이 쉬는 동안 내려가도 화면을 놓치는지를 본다.
fn pace(s: &Setup, public: &Path, view: View, size: [u32; 2], count: usize) -> Result<(), String> {
    const TICK: f64 = 1e3 / 60.;
    let mut t = open(s, public, view, size, false)?;
    for _ in 0..240 {
        t.now += TICK;
        t.world.render(&t.game.sim, &s.prefs, t.now, 0., false, &mut t.renderer);
        t.draw();
        t.renderer.wait();
    }
    t.renderer.patient(false);
    t.leave()?;
    let begin = load();
    let device = t.renderer.gpu.device.clone();
    let (send, sent) = std::sync::mpsc::channel::<(f64, wgpu::SubmissionIndex)>();
    let start = Instant::now();
    let clock = move || start.elapsed().as_secs_f64() * 1e3;
    let done = std::thread::spawn(move || {
        let wait = |(at, index)| {
            let poll = wgpu::PollType::Wait { submission_index: Some(index), timeout: None };
            device.poll(poll).expect("poll");
            (at, clock())
        };
        sent.into_iter().map(wait).collect::<Vec<(f64, f64)>>()
    });
    let (mut work, mut late) = (vec![], 0);
    for k in 1..=count {
        let due = k as f64 * TICK;
        let now = clock();
        if now > due + TICK {
            late += 1;
        }
        std::thread::sleep(Duration::from_secs_f64((due - now).max(0.) * 1e-3));
        let m = Meter::start();
        t.advance(k);
        t.draw();
        work.push(m.stop());
        send.send((clock(), t.renderer.gpu.queue.submit([]))).map_err(|e| e.to_string())?;
        if t.game.sim.speed == 0. {
            break;
        }
    }
    drop(send);
    let done = done.join().map_err(|_| "완료를 적는 스레드")?;
    // 프레임마다 보낸 시각과 끝난 시각. 시작할 시각은 k번째 프레임이 k/60초다.
    println!(r#"{{"columns":["sent","done"],"tick":{TICK}}}"#);
    done.iter().for_each(|(sent, done)| println!(r#"{{"p":[{sent:.2},{done:.2}]}}"#));
    let cost = |v: f64| [v, 0., 0., 0., 0.];
    let gaps: Vec<Cost> = done.windows(2).map(|w| cost(w[1].1 - w[0].1)).collect();
    series("60 Hz CPU", &work);
    series("60 Hz 보내고 끝날 때까지", &done.iter().map(|d| cost(d.1 - d.0)).collect::<Vec<_>>());
    series("60 Hz 완료 간격", &gaps);
    let over = |v: f64| gaps.iter().filter(|g| g[0] > v).count();
    println!(
        r#"{{"pace":{},"load":[{begin:.0},{:.0}],"late_starts":{late},"gaps_over_25ms":{},"gaps_over_33ms":{},"position":{:.0}}}"#,
        work.len(),
        load(),
        over(25.),
        over(33.4),
        t.game.sim.position
    );
    Ok(())
}

/// 렌더러로 가는 호출을 종류마다 세고 잰다.
#[derive(Clone, Copy, Default)]
struct Calls {
    /// 넣기, 빼기, 텍스처, 인스턴스의 ms.
    spent: [f64; 4],
    count: [u32; 4],
    /// 넣은 정점·인스턴스와 텍스처의 바이트.
    bytes: [usize; 2],
}
struct Tally<'a>(&'a mut Renderer, &'a mut Calls);
impl Tally<'_> {
    fn time<T>(&mut self, k: usize, f: impl FnOnce(&mut Renderer) -> T) -> T {
        let start = Instant::now();
        let out = f(self.0);
        self.1.spent[k] += start.elapsed().as_secs_f64() * 1e3;
        self.1.count[k] += 1;
        out
    }
}
impl SceneSink for Tally<'_> {
    fn begin(&mut self, kit: &Arc<Surfaces>) {
        self.0.begin(kit);
    }
    fn insert(&mut self, model: Model) -> ModelId {
        self.1.bytes[0] += model.draws.iter().map(|d| d.instances.len() * 60 + if let Shape::Standard(s) = &d.shape { s.vertices.len() * 44 } else { 0 }).sum::<usize>();
        self.time(0, |r| r.insert(model))
    }
    fn remove(&mut self, id: ModelId) {
        self.time(1, |r| r.remove(id));
    }
    fn set_transform(&mut self, id: ModelId, node: usize, local: &Matrix4) {
        self.0.set_transform(id, node, local);
    }
    fn set_node_visible(&mut self, id: ModelId, node: usize, visible: bool) {
        self.0.set_node_visible(id, node, visible);
    }
    fn set_draw_visible(&mut self, id: ModelId, draw: usize, visible: bool) {
        self.0.set_draw_visible(id, draw, visible);
    }
    fn set_draw_shadow(&mut self, id: ModelId, draw: usize, cast: bool, receive: bool) {
        self.0.set_draw_shadow(id, draw, cast, receive);
    }
    fn write_instances(&mut self, id: ModelId, draw: usize, first: usize, instances: &[Instance]) {
        self.time(3, |r| r.write_instances(id, draw, first, instances));
    }
    fn follows(&self) -> bool {
        self.0.follows()
    }
    fn name_instances(&mut self, id: ModelId, draw: usize, who: &[u64]) {
        self.0.name_instances(id, draw, who);
    }
    fn set_instance_count(&mut self, id: ModelId, draw: usize, count: usize) {
        self.0.set_instance_count(id, draw, count);
    }
    fn write_morph_weights(&mut self, id: ModelId, draw: usize, weights: &[f32]) {
        self.0.write_morph_weights(id, draw, weights);
    }
    fn write_poses(&mut self, id: ModelId, draw: usize, poses: &[[f32; 4]]) {
        self.time(3, |r| r.write_poses(id, draw, poses));
    }
    fn set_parts(&mut self, id: ModelId, draw: usize, seen: &[Part], thrown: &[Part]) {
        self.0.set_parts(id, draw, seen, thrown);
    }
    fn write_texture(&mut self, texture: u64, rect: [u32; 4], pixels: &[u8]) {
        self.1.bytes[1] += pixels.len();
        self.time(2, |r| r.write_texture(texture, rect, pixels));
    }
    fn write_late(&mut self, late: Arc<dyn LateTextures>) {
        self.0.write_late(late);
    }
}

/// 지하와 지상이 바뀌는 첫 갱구의 앞뒤를 창과 같은 속도로 지나며 프레임마다 잰다. 셰이더는 창처럼
/// 기다리지 않는다. 갱구 400 m 앞까지는 드문드문 그리며 빨리 간다.
fn ride(s: &Setup, public: &Path, view: View, size: [u32; 2], after: f64, passes: bool, hz: f64, out: Option<&str>) -> Result<(), String> {
    let mut t = open(s, public, view, size, false)?;
    let course = t.world.course.clone();
    let from = t.game.sim.position;
    let under = course.tunnel(from);
    let gate = (1..).map(|k| from + k as f64 * 5.).take_while(|d| *d < course.length).find(|d| course.tunnel(*d) != under);
    let gate = gate.ok_or("갱구가 없습니다.")?;
    println!(r#"{{"gate":{gate:.0},"from":{from:.0},"underground":{under}}}"#);
    t.renderer.patient(false);
    t.leave()?;
    let mut k = 0;
    while t.game.sim.position < gate - 400. {
        k += 1;
        t.advance(k);
        if k % 20 == 0 {
            t.draw();
            t.renderer.wait();
        }
        if k > 60 * 900 {
            return Err(format!("갱구에 닿지 못했습니다: {:?} {:.0} m", t.game.sim.phase, t.game.sim.position));
        }
    }
    // 빨리 온 동안 밀린 칸을 마저 받는다.
    for _ in 0..240 {
        k += 1;
        t.advance(k);
        t.draw();
        t.renderer.wait();
        std::thread::sleep(Duration::from_millis(8));
    }
    println!(r#"{{"columns":["d","km/h","wall","scene","scene_cpu","insert","remove","texture","instances","record","record_cpu","wait","new_pipelines","waiting","pending","inserts","model_kb","texture_kb","texture_writes"]}}"#);
    let begin = load();
    let mut shot = false;
    t.renderer.profile(passes);
    // 다음 역에 서면 끝낸다.
    while t.game.sim.position < gate + after && t.game.sim.speed > 0. && k < 60 * 1800 {
        k += 1;
        let known = t.renderer.gpu.late();
        let pace = Instant::now();
        let mut calls = Calls::default();
        if k % 30 == 1 {
            t.drive();
        }
        t.now += 1e3 / 60.;
        let m = Meter::start();
        let mut sink = Tally(&mut t.renderer, &mut calls);
        let mut hand = Stagehand { world: &mut t.world, sink: &mut sink, complete: false };
        t.game.tick(&mut hand, t.now);
        t.game.frame(&mut hand, t.now);
        let a = m.stop();
        let m = Meter::start();
        let stats = t.draw();
        let b = m.stop();
        let w = Instant::now();
        t.renderer.wait();
        let waited = w.elapsed().as_secs_f64() * 1e3;
        let wall = pace.elapsed().as_secs_f64() * 1e3;
        // 눈금을 읽는 시간은 프레임에 넣지 않는다.
        let gpu = &mut t.renderer.gpu;
        let times = gpu.profiler.as_mut().map(|p| {
            p.collect(&gpu.device, &gpu.queue);
            let cells: Vec<_> = std::mem::take(&mut p.times).iter().map(|(name, ms)| format!(r#""{name}":{:.2}"#, ms.iter().sum::<f64>())).collect();
            format!(r#","gpu":{{{}}}"#, cells.join(","))
        });
        let [insert, remove, texture, instances] = calls.spent;
        println!(
            r#"{{"f":[{:.1},{:.0},{wall:.2},{:.2},{:.2},{insert:.2},{remove:.2},{texture:.2},{instances:.2},{:.2},{:.2},{waited:.2},{},{},{},{},{},{},{}]{}}}"#,
            t.game.sim.position - gate,
            t.game.sim.speed * 3.6,
            a[0],
            a[1],
            b[0],
            b[1],
            t.renderer.gpu.late() - known,
            stats.waiting,
            t.world.pending(),
            calls.count[0],
            calls.bytes[0] >> 10,
            calls.bytes[1] >> 10,
            calls.count[2],
            times.unwrap_or_default(),
        );
        if let Some(out) = out
            && !shot
            && t.game.sim.position > gate + after / 2.
        {
            shot = true;
            save(Path::new(out), size, &t.renderer.pixels())?;
        }
        if hz > 0. {
            std::thread::sleep(Duration::from_secs_f64(1. / hz).saturating_sub(pace.elapsed()));
        }
    }
    // PERF_WARM=파일이면 이 구간에서 쓴 셰이더를 미리 만들 목록에 더한다.
    if let Some(list) = std::env::var_os("PERF_WARM") {
        println!(r#"{{"warm":{:?}}}"#, seoul_render::warm::collect(&t.renderer, Path::new(&list))?);
    }
    println!(r#"{{"ride":"끝","load":[{begin:.0},{:.0}],"pipelines":{}}}"#, load(), t.renderer.gpu.pipelines());
    Ok(())
}

/// 작업 스레드가 만드는 조각을 하나씩 다시 만들며 잰다. 조각마다 처음 값과 되풀이한 최솟값을 낸다.
fn pieces(s: &Setup, length: f64) -> Result<(), String> {
    let game = s.depart(Mode::Drive);
    let sim = &game.sim;
    let course = sim.course.clone();
    let mut quiet = seoul_port::scene::world::stage::Stage::default();
    // 재질과 역 자료가 모두 있도록 장면을 한 번 연다.
    let world = RailWorld::open(sim, &s.railway.network, View::Cab, 16. / 9., &mut quiet)?;
    let kit = world.kit.clone();
    quiet.begin(&kit);
    street_materials(&kit);
    let (data, hills, power) = Grounds::load_files()?;
    let land = SeoulLand::new(&course, &data, &Arc::new(Clearance::new(&course)));
    land.attach_verges();
    let grounds = Grounds::new(&land, &kit, hills, power);
    let (floor, sky) = (grounds.clearance(), grounds.clone());
    let clear = Box::new(move |x, z, w, l, yaw| floor(x, z, w, l, yaw));
    let background: cityscape::Background = Box::new(move |b, x, z, tower| sky.skyline(b, x, z, tower));
    let blocks = Blocks::load()?;
    let city = City::new(course.clone(), kit.clone(), land.clone(), clear, land.roads.clone(), blocks, background, park);
    let shop = Workshop { course: course.clone(), kit, net: s.railway.network.clone(), grounds, city: Arc::new(city) };

    let (from, to) = (sim.position, (sim.position + length).min(course.length));
    let mut jobs: Vec<(&str, String, Box<dyn Fn() -> (Part, Job)>)> = vec![];
    for i in (from / SECTION).floor() as i64..=(to / SECTION).floor() as i64 {
        let streets = shop.grounds.streets_now();
        jobs.push(("선로 칸", i.to_string(), Box::new(move || (Part::Section(i), Job::Beside(streets.clone())))));
    }
    for (i, st) in course.stations.iter().enumerate().filter(|(_, st)| (from - 50. ..=to).contains(&st.d)) {
        let streets = shop.grounds.streets_now();
        jobs.push(("역", st.stop.name.clone(), Box::new(move || (Part::Station(i), Job::Beside(streets.clone())))));
    }
    for (i, _) in spans(&course).iter().enumerate().filter(|(_, q)| q.a < to && q.b > from) {
        let streets = shop.grounds.streets_now();
        jobs.push(("교량", i.to_string(), Box::new(move || (Part::Bridge(i), Job::Beside(streets.clone())))));
    }
    let (mut streets, mut terrain, mut towns) = (vec![], vec![], vec![]);
    let mut horizons: Vec<((i32, i32), f64, f64)> = vec![];
    let mut d = from;
    while d <= to {
        let f = course.frame(d);
        let near = |size: f64| ((f.x / size).floor() as i32, (f.z / size).floor() as i32);
        let (u, v) = near(250.);
        let cells: Vec<_> = (-2..=2).flat_map(|i| (-2..=2).map(move |j| (u + i, v + j))).collect();
        let around: Arc<HashSet<_>> = Arc::new(cells.iter().copied().collect());
        for cell in cells {
            if !streets.iter().any(|(c, _)| *c == cell) {
                streets.push((cell, around.clone()));
            }
        }
        if !terrain.contains(&near(4096.)) {
            terrain.push(near(4096.));
        }
        if horizons.last().is_none_or(|(c, ..)| *c != (u, v)) {
            horizons.push(((u, v), f.x, f.z));
        }
        towns.push((f.x, f.z));
        d += 50.;
    }
    for (cell, around) in streets {
        jobs.push(("도로 칸", format!("{cell:?}"), Box::new(move || (Part::Plot(Plot::Street(cell)), Job::Plot(Order::Street(around.clone()))))));
    }
    for cell in terrain {
        jobs.push(("지형", format!("{cell:?}"), Box::new(move || (Part::Plot(Plot::Terrain(cell)), Job::Plot(Order::Plain)))));
    }
    let mut tiles: Vec<(i32, i32)> = vec![];
    for (x, z) in &towns {
        let (u, v) = ((x / 176.).floor() as i32, (z / 176.).floor() as i32);
        let around = (-4..=4).flat_map(|i| (-4..=4).map(move |j| (u + i, v + j)));
        for k in around {
            if !tiles.contains(&k) {
                tiles.push(k);
            }
        }
    }
    for k in tiles {
        let close = |(x, z): &(f64, f64)| {
            let [a, b] = [k.0, k.1].map(|v| (v as f64 + 0.5) * 176.);
            (a - x).hypot(b - z) < 700.
        };
        if let Some((x, z)) = towns.iter().find(|p| close(p)) {
            let near = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
            jobs.push(("건물 칸", format!("{k:?}"), Box::new(move || (Part::Town(cityscape::Job::Tile(k, LightMode::Day, near, None)), Job::Plain))));
        }
    }
    for (cell, x, z) in horizons {
        let at = [x.to_bits(), z.to_bits()];
        jobs.push(("원경", format!("{cell:?}"), Box::new(move || (Part::Town(cityscape::Job::Horizon(at, LightMode::Day)), Job::Plain))));
    }

    // 앱처럼 처음 한 번씩 만든 뒤, 같은 것을 되풀이해 계산만의 시간을 얻는다.
    let mut table: Vec<(&str, String, Cost, Cost)> = vec![];
    // PERF_ONLY="선로 칸"이면 그 종류만, "선로 칸 1198"이면 그 칸만, PERF_REPEAT=n이면 n번씩. 표본 추출기를 붙일 때 쓴다.
    let only = std::env::var("PERF_ONLY").unwrap_or_default();
    let repeat = std::env::var("PERF_REPEAT").ok().and_then(|n| n.parse().ok()).unwrap_or(4).max(2);
    for (kind, name, job) in jobs.iter().filter(|j| format!("{} {}", j.0, j.1).contains(&only)) {
        let mut costs = vec![];
        for _ in 0..repeat {
            let (key, job) = job();
            let m = Meter::start();
            let made = shop.make(key, job);
            costs.push(m.stop());
            made.discard(&shop.kit);
        }
        let best = costs[1..].iter().copied().min_by(|a, b| a[3].total_cmp(&b[3])).unwrap();
        table.push((kind, name.clone(), costs[0], best));
    }
    let mut kinds: Vec<&str> = vec![];
    for (kind, ..) in &table {
        if !kinds.contains(kind) {
            kinds.push(kind);
        }
    }
    for kind in kinds {
        let mut mine: Vec<_> = table.iter().filter(|t| t.0 == kind).collect();
        series(&format!("{kind} 처음"), &mine.iter().map(|t| t.2).collect::<Vec<_>>());
        series(&format!("{kind} 다시"), &mine.iter().map(|t| t.3).collect::<Vec<_>>());
        // 처음 값에는 한 번만 드는 일이 섞인다. 어느 조각이 치렀는지 보인다.
        mine.sort_by(|a, b| b.2[0].total_cmp(&a.2[0]));
        for (_, name, first, best) in mine.iter().take(3) {
            println!(r#"{{"once":"{kind} {name}","first":{first:.3?},"best":{best:.3?}}}"#);
        }
        mine.sort_by(|a, b| b.3[3].total_cmp(&a.3[3]));
        for (_, name, first, best) in mine.iter().take(5) {
            println!(r#"{{"slow":"{kind} {name}","first":{first:.3?},"best":{best:.3?}}}"#);
        }
    }
    drop(world);
    Ok(())
}

fn main() -> Result<(), String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let passes = args.iter().position(|a| a == "--passes").map(|k| args.remove(k)).is_some();
    let mut option = |name: &str| {
        let at = args.iter().position(|a| a == name)?;
        args.remove(at);
        (at < args.len()).then(|| args.remove(at))
    };
    let size = option("--size").unwrap_or("1440x810".into());
    let size = size.split_once('x').and_then(|(w, h)| Some([w.parse().ok()?, h.parse().ok()?])).ok_or("--size WxH")?;
    let out = option("--out");
    if let Some(kind) = option("--thread") {
        rank(&kind)?;
    }
    // 갱구를 지나는 동안 프레임을 보내는 속도. 0이면 쉬지 않는다.
    let hz: f64 = option("--hz").map_or(Ok(60.), |v| v.parse()).map_err(|_| "--hz 수")?;
    let view = match option("--view").as_deref() {
        None | Some("cab") => View::Cab,
        Some("front") => View::Front,
        Some("exterior") => View::Exterior,
        Some("drone") => View::Drone,
        Some("passenger") => View::Passenger,
        Some(v) => return Err(format!("시점 {v}")),
    };
    let weather = option("--weather").unwrap_or("clear".into());
    let time = option("--time").unwrap_or("12:00".into());
    let [what, key, station, dir, rest @ ..] = &args[..] else {
        return Err("perf-native <frame|pieces|open|ride|overlap|pace> <계통> <역> <1|-1> [수]".into());
    };
    let number: f64 = rest.first().map_or(Ok(600.), |n| n.parse()).map_err(|_| "수")?;
    let public = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets"));
    seoul_port::seoul::city::set_source_dir(public);
    let railway = step("노선 자료", Railway::open)?;
    let line = railway.line(key).ok_or("계통 없음")?;
    let index = line.stops.iter().position(|s| s.name == *station).ok_or("역 없음")?;
    let pick = Pick {
        key: key.clone(),
        index,
        dir: dir.parse().map_err(|_| "방향")?,
        booking: None,
        vehicle: line.train.number.clone(),
    };
    let prefs = Preferences {
        quality: Quality::High,
        time,
        weather: Weather::parse(&weather).ok_or("날씨")?,
        shake: false,
        ..Preferences::default()
    };
    let setup = Setup { railway, pick, prefs };
    println!(r#"{{"run":"{what} {key} {station} {dir}","load":{:.0},"size":{size:?}}}"#, load());
    match what.as_str() {
        "frame" => frames(&setup, public, view, size, number as usize, passes, out.as_deref()),
        "pieces" => pieces(&setup, number),
        "ride" => ride(&setup, public, view, size, number, passes, hz, out.as_deref()),
        "pace" => pace(&setup, public, view, size, number as usize),
        "overlap" => overlap(&setup, public, view, size, number as usize),
        "open" => open(&setup, public, view, size, rest.first().is_some_and(|r| r == "cold")).map(|_| ()),
        _ => Err(format!("할 일 {what}")),
    }
}
