//! 휴대전화 화면 크기로 장면마다 드는 비용을 화면 밖에서 잰다. 창과 소리를 쓰지 않는다.
//!
//!     perf-budget poses.json [--only 이름,이름] [--size 956x440@3] [--frames 600] [--ladder]
//!                 [--rush] [--step n] [--quality auto|high|low] [--out 폴더]
//!
//! 자세마다 60 Hz의 속도로 달리며 CPU(장면 갱신과 기록), GPU(타임스탬프), 그리기와 삼각형의 수,
//! 메모리를 한 줄의 JSON으로 낸다. 60 Hz로 쉬며 그리면 GPU가 클럭을 낮춰 시간이 길게 나온다. `--rush`는
//! 쉬지 않고 그려 클럭을 올린 값을 잰다. `--ladder`는 한 자리에 서서 화질 단계마다 GPU 시간을 번갈아 잰다.
#[allow(dead_code)]
#[path = "../src/host/pose.rs"]
mod pose;

use pose::{Pose, Posed};
use seoul_port::{
    scene::world::{
        lighting::{Reflection, probe_position},
        view::buffer_size,
    },
    seoul::{city::set_source_dir, environment::Quality},
};
use seoul_render::{
    frame::Frame,
    grade::{LADDER, Step},
    profile::memory,
    scene::{Renderer, Stats},
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

unsafe extern "C" {
    fn clock_gettime(clock: i32, out: *mut [i64; 2]) -> i32;
    fn getloadavg(out: *mut f64, n: i32) -> i32;
}
/// 이 스레드가 쓴 CPU 시간(ms).
fn worked() -> f64 {
    let mut t = [0; 2];
    // SAFETY: 64비트 애플 시스템의 `timespec`은 정수 둘이고 16은 CLOCK_THREAD_CPUTIME_ID다.
    unsafe { clock_gettime(16, &mut t) };
    t[0] as f64 * 1e3 + t[1] as f64 / 1e6
}
fn load() -> f64 {
    let mut out = [0.];
    // SAFETY: 값 하나를 쓸 자리를 준다.
    unsafe { getloadavg(out.as_mut_ptr(), 1) };
    out[0]
}
/// 중앙값, 95%, 99%, 최대.
fn spread(list: &mut [f64]) -> Value {
    list.sort_by(f64::total_cmp);
    let at = |q: f64| list.get(((list.len().max(1) - 1) as f64 * q).round() as usize).map_or(0., |v| (v * 100.).round() / 100.);
    json!([at(0.5), at(0.95), at(0.99), at(1.)])
}

struct Screen {
    points: [f64; 2],
    scale: f64,
}
impl Screen {
    fn read(text: &str) -> Option<Self> {
        let (size, scale) = text.split_once('@')?;
        let (w, h) = size.split_once('x')?;
        Some(Self { points: [w.parse().ok()?, h.parse().ok()?], scale: scale.parse().ok()? })
    }
    fn shown(&self) -> [u32; 2] {
        self.points.map(|v| (v * self.scale).round() as u32)
    }
}

fn draw(posed: &Posed, renderer: &mut Renderer, screen: &Screen, quality: Quality, step: Step) -> Stats {
    let world = &posed.world;
    let hidden = world.hidden_from_probe();
    let [w, h] = screen.points;
    let (width, height) = buffer_size(w, h, screen.scale, quality, step.scale);
    let probe = match world.lighting.reflection {
        Reflection::Probe { index, .. } => probe_position(&world.course, index),
        _ => Default::default(),
    };
    let frame = Frame {
        eye: &world.view.eye,
        lighting: &world.lighting,
        weather: &world.weather,
        glass: world.drops(),
        seconds: posed.sim.elapsed,
        mirror: world.reflection.mirror.as_ref(),
        feed: world.feed.as_ref(),
        probe,
        settings: world.settings,
        hidden_from_probe: &hidden,
        size: [width, height],
        low: quality == Quality::Low,
        grade: step.grade,
    };
    renderer.frame(&frame, screen.shown())
}
/// 방금 보낸 프레임의 패스별 GPU 시간.
fn passes(renderer: &mut Renderer) -> BTreeMap<String, f64> {
    renderer.wait();
    let gpu = &mut renderer.gpu;
    let Some(p) = &mut gpu.profiler else { return BTreeMap::new() };
    p.collect(&gpu.device, &gpu.queue);
    std::mem::take(&mut p.times).into_iter().map(|(name, ms)| (name, ms.iter().sum())).collect()
}
fn save(renderer: &Renderer, size: [u32; 2], file: &Path) -> Result<(), String> {
    let rgb: Vec<u8> = renderer.pixels().chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    let out = std::io::BufWriter::new(std::fs::File::create(file).map_err(|e| e.to_string())?);
    let mut jpeg = image::codecs::jpeg::JpegEncoder::new_with_quality(out, 92);
    jpeg.encode(&rgb, size[0], size[1], image::ExtendedColorType::Rgb8).map_err(|e| e.to_string())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
fn run() -> Result<(), String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let ladder = args.iter().position(|a| a == "--ladder").map(|i| args.remove(i)).is_some();
    let rush = args.iter().position(|a| a == "--rush").map(|i| args.remove(i)).is_some();
    let mut option = |name: &str| {
        let at = args.iter().position(|a| a == name)?;
        args.remove(at);
        (at < args.len()).then(|| args.remove(at))
    };
    let only = option("--only");
    let screen = Screen::read(&option("--size").unwrap_or("956x440@3".into())).ok_or("--size WxH@배율")?;
    let count: usize = option("--frames").map_or(Ok(600), |v| v.parse()).map_err(|_| "--frames 수")?;
    let step = option("--step").map_or(Ok(0), |v| v.parse::<usize>()).ok().and_then(|k| LADDER.get(k)).ok_or("--step 단계")?;
    let quality = match option("--quality").as_deref() {
        None | Some("auto") => Quality::Auto,
        Some("high") => Quality::High,
        Some("low") => Quality::Low,
        Some(other) => return Err(format!("화질 {other}")),
    };
    let out = option("--out").map(PathBuf::from);
    let [file] = &args[..] else { return Err("perf-budget poses.json [--only 이름] [--size 956x440@3] [--ladder]".into()) };
    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let list: Vec<Value> = serde_json::from_str(&text).map_err(|e| format!("{file}: {e}"))?;
    let public = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../assets");
    set_source_dir(public.to_str().ok_or("public 경로")?);
    let mut done = 0;
    for entry in &list {
        let id = entry["id"].as_str().ok_or("id 없는 자세")?;
        if only.as_ref().is_some_and(|o| !o.split(',').any(|o| o == id)) {
            continue;
        }
        done += 1;
        let mut pose: Pose = serde_json::from_value(entry.clone()).map_err(|e| format!("{id}: {e}"))?;
        if quality == Quality::Low {
            pose = serde_json::from_value({
                let mut low = entry.clone();
                low["prefs"]["quality"] = "low".into();
                low
            })
            .map_err(|e| format!("{id}: {e}"))?;
        }
        measure(id, &pose, &public, &screen, quality, *step, count, ladder, rush, out.as_deref()).map_err(|e| format!("{id}: {e}"))?;
    }
    if done == 0 { Err("잰 자세가 없습니다.".into()) } else { Ok(()) }
}

#[allow(clippy::too_many_arguments)]
fn measure(id: &str, pose: &Pose, public: &Path, screen: &Screen, quality: Quality, step: Step, count: usize, ladder: bool, rush: bool, out: Option<&Path>) -> Result<(), String> {
    let begin = load();
    let mut renderer = Renderer::headless(public.into())?;
    renderer.warm_for(seoul_render::warm::Origin::Native, quality == Quality::Low);
    let mut posed = Posed::open(pose, screen.points[0] / screen.points[1], &mut renderer)?;
    renderer.settle();
    draw(&posed, &mut renderer, screen, quality, step);
    posed.arrange(pose, &mut renderer)?;
    renderer.settle();
    // 늦은 셰이더와 사진이 다 들어올 때까지.
    for _ in 0..8 {
        posed.refresh(&mut renderer);
        renderer.settle();
        draw(&posed, &mut renderer, screen, quality, step);
        renderer.wait();
    }
    if let Some(folder) = out {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        save(&renderer, screen.shown(), &folder.join(format!("{id}.jpg")))?;
    }
    renderer.profile(true);
    if ladder {
        // 클럭과 다른 작업의 영향이 단계마다 고르게 섞이도록 번갈아 그린다.
        let mut table: Vec<BTreeMap<String, Vec<f64>>> = vec![BTreeMap::new(); LADDER.len()];
        let mut counts = vec![(0, 0); LADDER.len()];
        for round in 0..count.div_ceil(LADDER.len()) {
            for (k, step) in LADDER.iter().enumerate() {
                // 크기를 바꾼 첫 프레임은 새 버퍼를 만들므로 세지 않는다.
                for turn in 0..4 {
                    let stats = draw(&posed, &mut renderer, screen, quality, *step);
                    let times = passes(&mut renderer);
                    if turn > 0 && round > 0 {
                        counts[k] = (stats.draws, stats.triangles);
                        times.into_iter().for_each(|(name, ms)| table[k].entry(name).or_default().push(ms));
                    }
                }
                if round == 0
                    && let Some(folder) = out
                {
                    save(&renderer, screen.shown(), &folder.join(format!("{id}-{k}.jpg")))?;
                }
            }
        }
        for (k, (times, (draws, triangles))) in table.iter_mut().zip(counts).enumerate() {
            let gpu: BTreeMap<_, _> = times.iter_mut().map(|(name, list)| (name, spread(list))).collect();
            println!("{}", json!({"id": id, "step": k, "scale": LADDER[k].scale, "draws": draws, "triangles": triangles, "gpu": gpu, "load": [begin, load()]}));
        }
        return Ok(());
    }
    renderer.patient(false);
    let (mut scene, mut record, mut cpu, mut wall) = (vec![], vec![], vec![], vec![]);
    let mut gpu: BTreeMap<String, Vec<f64>> = BTreeMap::new();
    let (mut draws, mut triangles) = (vec![], vec![]);
    // 프레임마다 CPU 벽시계와 GPU. 드문 끊김을 세는 데 쓴다.
    let mut each: Vec<[f64; 2]> = vec![];
    let mut memories = 0;
    let mut ended = 0.;
    let dt = 1. / 60.;
    let mut now = 1e7;
    posed.world.sparing = step.grade.reflections > 0;
    for k in 0..count {
        let start = Instant::now();
        let before = worked();
        posed.sim.step(dt);
        if format!("{:?}", posed.sim.phase) == "End" {
            ended += dt;
        }
        now += dt * 1e3;
        posed.world.render(&posed.sim, &posed.prefs, now, ended, false, &mut renderer);
        let moved = worked();
        let stats = draw(&posed, &mut renderer, screen, quality, step);
        let after = worked();
        wall.push(start.elapsed().as_secs_f64() * 1e3);
        scene.push(moved - before);
        record.push(after - moved);
        cpu.push(after - before);
        draws.push(stats.draws as f64);
        triangles.push(stats.triangles as f64);
        let times = passes(&mut renderer);
        let short = |v: f64| (v * 100.).round() / 100.;
        each.push([short(wall[k]), short(times.get("전체").copied().unwrap_or(0.))]);
        times.into_iter().for_each(|(name, ms)| gpu.entry(name).or_default().push(ms));
        if k % 60 == 0 {
            memories = memories.max(memory(&renderer.gpu.device));
        }
        if !rush {
            std::thread::sleep(Duration::from_secs_f64(dt).saturating_sub(start.elapsed()));
        }
    }
    let [w, h] = screen.points;
    let gpu: BTreeMap<_, _> = gpu.iter_mut().map(|(name, list)| (name, spread(list))).collect();
    println!(
        "{}",
        json!({
            "id": id, "rush": rush, "frames": count, "size": buffer_size(w, h, screen.scale, quality, step.scale), "load": [begin, load()],
            "scene": spread(&mut scene), "record": spread(&mut record), "cpu": spread(&mut cpu), "wall": spread(&mut wall),
            "gpu": gpu, "draws": spread(&mut draws), "triangles": spread(&mut triangles), "gpu_mb": memories >> 20,
            "each": each, "moved": posed.sim.position, "pending": posed.world.pending(),
        })
    );
    Ok(())
}
