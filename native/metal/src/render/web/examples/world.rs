//! 웹 장면도 JavaScript도 없이, 이식한 장면 전체를 만들어 한 장면을 그린다.
//!
//! `cargo run --release -p seoul-render --example world -- <계통> <역> <1|-1> <시점> <결과.png> [초] [시각] [날씨]`
use seoul_port::{
    scene::world::{RailWorld, lighting::probe_position, view::Mode as View},
    seoul::environment::{Preferences, Quality, Weather},
    session::{Pick, Railway},
    simulation::Mode,
};
use seoul_render::{
    frame::Frame,
    scene::{Renderer, Stats},
    tool::save,
    warm,
};
use std::{path::Path, time::Instant};

const WARM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/warm.json");

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [key, station, dir, view, out, rest @ ..] = &args[..] else {
        return Err("world <계통> <역> <1|-1> <cab|front|passenger|exterior|drone> <결과.png> [초] [시각] [날씨]".into());
    };
    let seconds: f64 = rest.first().map_or(Ok(0.), |s| s.parse()).map_err(|_| "초")?;
    let weather = match rest.get(2).map(String::as_str) {
        Some("cloudy") => Weather::Cloudy,
        Some("rain") => Weather::Rain,
        Some("snow") => Weather::Snow,
        Some("fog") => Weather::Fog,
        _ => Weather::Clear,
    };
    let mode = match view.as_str() {
        "passenger" => View::Passenger,
        "exterior" => View::Exterior,
        "front" => View::Front,
        "drone" => View::Drone,
        _ => View::Cab,
    };
    let public = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../public"));
    seoul_port::seoul::city::set_source_dir(public.to_str().unwrap());
    let lap = |name: &str, start: Instant| println!("{name} {:.0} ms", start.elapsed().as_secs_f64() * 1e3);

    let start = Instant::now();
    let railway = Railway::open()?;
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
        time: rest.get(1).cloned().unwrap_or("12:00".into()),
        weather,
        shake: false,
        ..Preferences::default()
    };
    // 2026-03-20 12:00 KST. 비교 포즈와 같은 날이다.
    let game = railway.depart(&pick, Mode::Drive, prefs.clone(), 1_773_975_600_000., None).map_err(|_| "종점에서 출발")?;
    lap("운행 준비", start);

    let size = [1440, 810];
    let mut renderer = Renderer::headless(public.to_path_buf())?;
    // `--warm`이면 이 장면에서 쓴 셰이더를 앱에 든 목록에 더한다.
    let collect = args.iter().any(|a| a == "--warm");
    if !collect && std::env::var_os("COLD").is_none() {
        let start = Instant::now();
        renderer.warm();
        while renderer.loading() > 0 {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        lap("셰이더 미리 만들기", start);
    }
    let start = Instant::now();
    let mut world = RailWorld::open(&game.sim, &railway.network, mode, size[0] as f64 / size[1] as f64, &mut renderer)?;
    lap("장면 열기", start);
    let (mut building, mut drawing, mut done): (Vec<f64>, Vec<f64>, Vec<f64>) = (vec![], vec![], vec![]);
    let mut shoot = |world: &mut RailWorld, now: f64| -> Stats {
        let spent = |start: Instant| start.elapsed().as_secs_f64() * 1e3;
        let start = Instant::now();
        world.render(&game.sim, &prefs, now, 0., now == 0., &mut renderer);
        building.push(spent(start));
        let hidden = world.hidden_from_probe();
        let course = &world.course;
        let frame = Frame {
            eye: &world.view.eye,
            lighting: &world.lighting,
            weather: &world.weather,
            seconds: game.sim.elapsed,
            mirror: world.reflection.mirror.as_ref(),
            feed: world.feed.as_ref(),
            probe: probe_position(course, course.nearest(world.view.eye_distance).index),
            hidden_from_probe: &hidden,
            size,
            low: false,
        };
        if now == 0. {
            let start = Instant::now();
            renderer.settle();
            println!("사진 {:.0} ms", spent(start));
        }
        let start = Instant::now();
        let stats = renderer.frame(&frame, size);
        drawing.push(spent(start));
        renderer.wait();
        done.push(spent(start));
        if now == 0. {
            let gpu = &renderer.gpu;
            println!(
                "장면 {:.0} ms  그리기 {:.0} ms(번역 {:.0}, 컴파일 {:.0})  파이프라인 {}",
                building[0],
                done[0],
                gpu.translating.as_secs_f64() * 1e3,
                gpu.compiling.as_secs_f64() * 1e3,
                gpu.pipelines()
            );
            renderer.profile(true);
        }
        let gpu = &mut renderer.gpu;
        if let Some(p) = &mut gpu.profiler {
            p.collect(&gpu.device, &gpu.queue);
        }
        stats
    };
    let start = Instant::now();
    let mut stats = shoot(&mut world, 0.);
    lap("첫 화면", start);
    for k in 1..=(seconds * 60.) as usize {
        stats = shoot(&mut world, k as f64 * 1000. / 60.);
    }
    for (name, list) in [("장면 갱신", &mut building), ("CPU 기록", &mut drawing), ("GPU 완료까지", &mut done)] {
        list.sort_by(f64::total_cmp);
        println!("{name} 중앙값 {:.2} ms  95% {:.2} ms", list[list.len() / 2], list[list.len() * 95 / 100]);
    }
    if let Some(p) = &mut renderer.gpu.profiler {
        for (name, list) in &mut p.times {
            list.sort_by(f64::total_cmp);
            println!("  GPU {name} 중앙값 {:.2} ms  ({}프레임)", list[list.len() / 2], list.len());
        }
    }
    println!("그리기 {}  삼각형 {}", stats.draws, stats.triangles);
    for (reason, count) in &stats.skipped {
        println!("빠진 것 {count}: {reason}");
    }
    if collect {
        let mut list = warm::list_at(Path::new(WARM))?;
        for e in renderer.gpu.manifest() {
            match list.iter_mut().find(|o| (&o.params, &o.key) == (&e.params, &e.key)) {
                Some(old) => {
                    let fresh: Vec<_> = e.states.into_iter().filter(|s| !old.states.contains(s)).collect();
                    old.states.extend(fresh);
                }
                None => list.push(e),
            }
        }
        // 한 줄에 하나씩 적어 무엇이 늘었는지 보이게 한다.
        let lines: Vec<String> = list.iter().map(|e| serde_json::to_string(e).unwrap()).collect();
        std::fs::write(WARM, format!("[\n{}\n]\n", lines.join(",\n"))).map_err(|e| e.to_string())?;
        println!("셰이더 {}  파이프라인 {}", list.len(), list.iter().map(|e| e.states.len()).sum::<usize>());
    }
    save(Path::new(out), size, &renderer.pixels())
}
