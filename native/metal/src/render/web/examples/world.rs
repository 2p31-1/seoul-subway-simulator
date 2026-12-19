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
};
use std::{path::Path, time::Instant};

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
    let start = Instant::now();
    let mut world = RailWorld::open(&game.sim, &railway.network, mode, size[0] as f64 / size[1] as f64, &mut renderer)?;
    lap("장면 열기", start);
    let mut shoot = |world: &mut RailWorld, now: f64| -> Stats {
        world.render(&game.sim, &prefs, now, 0., true, &mut renderer);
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
        renderer.settle();
        let stats = renderer.frame(&frame, size);
        renderer.wait();
        stats
    };
    let start = Instant::now();
    let mut stats = shoot(&mut world, 0.);
    lap("첫 화면", start);
    for k in 1..=(seconds * 60.) as usize {
        stats = shoot(&mut world, k as f64 * 1000. / 60.);
    }
    println!("그리기 {}  삼각형 {}", stats.draws, stats.triangles);
    for (reason, count) in &stats.skipped {
        println!("빠진 것 {count}: {reason}");
    }
    save(Path::new(out), size, &renderer.pixels())
}
