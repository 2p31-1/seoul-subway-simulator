//! 소품과 도로 차량 하나하나를 앱과 같은 재질과 빛으로 찍는다. 개발용이며 창을 열지 않는다.
//!
//! `cargo run --release -p seoul-render --features captures --example prop-studio -- 자리.txt <폴더>`
//!
//! 한 줄에 `이름 묶음 시각 날씨 눈x 눈y 눈z 표적x 표적y 표적z 화각`. 묶음은 scene/props/studio.rs에 있고
//! 좌표는 그 묶음의 것(m, 바닥이 0)이다. 소품마다 삼각형 수와 크기를 `costs.tsv`에 적는다. 묶음은 역에서 떨어진 공중의 판 위에 선다.
use seoul_port::{
    geom::{Matrix4, Quaternion, Vector3, v3},
    model::SceneSink,
    scene::{
        flight::Stand,
        props::studio::{arrangement, costs},
        world::{RailWorld, lighting::probe_position, view::Mode as View},
    },
    seoul::environment::{Preferences, Quality, Weather, environmental_start},
    session::{Pick, Railway},
    simulation::Mode,
};
use seoul_render::{frame::Frame, scene::Renderer, tool::save, warm};
use std::path::Path;

const SIZE: [u32; 2] = [1440, 810];
const START: f64 = 1_773_975_600_000.;

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [list, out] = &args[..] else { return Err("prop-studio 자리.txt <폴더>".into()) };
    let list = std::fs::read_to_string(list).map_err(|e| e.to_string())?;
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    std::fs::write(Path::new(out).join("costs.tsv"), costs().join("\n")).map_err(|e| e.to_string())?;
    let public = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets"));
    seoul_port::seoul::city::set_source_dir(public.to_str().unwrap());
    let railway = Railway::open()?;
    let line = railway.line("K1S").ok_or("계통 없음")?;
    let index = line.stops.iter().position(|s| s.name == "안양").ok_or("역 없음")?;
    let pick = Pick { key: "K1S".into(), index, dir: 1., booking: None, vehicle: line.train.number.clone() };
    let mut prefs = Preferences { quality: Quality::High, time: "12:00".into(), shake: false, ..Preferences::default() };
    let mut game = railway.depart(&pick, Mode::Drive, prefs.clone(), START, None).map_err(|_| "종점에서 출발")?;
    let mut renderer = Renderer::headless(public.to_path_buf())?;
    renderer.warm_for(warm::Origin::Native, false);
    let mut world = RailWorld::open(&game.sim, &railway.network, View::Free, 16. / 9., &mut renderer)?;
    let c = world.course.clone();
    let at = c.place(game.sim.position, 70., 45.);
    let origin = v3(at.x, at.y, at.z);
    let pose = *Matrix4::new().compose(origin, Quaternion::default(), v3(1., 1., 1.));
    let mut shown = None;
    for shot in list.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let [name, group, time, weather, view @ ..] = &shot.split_whitespace().collect::<Vec<_>>()[..] else { return Err(shot.into()) };
        let view: Vec<f64> = view.iter().map(|v| v.parse()).collect::<Result<_, _>>().map_err(|_| shot)?;
        let [ex, ey, ez, tx, ty, tz, fov] = view[..] else { return Err(shot.into()) };
        prefs.time = (*time).into();
        prefs.weather = match *weather {
            "cloudy" => Weather::Cloudy,
            "rain" => Weather::Rain,
            "snow" => Weather::Snow,
            _ => Weather::Clear,
        };
        game.sim.environment_start = environmental_start(&prefs, game.sim.elapsed, START, None);
        if shown.as_ref().is_none_or(|(g, _)| g != group) {
            if let Some((_, id)) = shown.take() {
                renderer.remove(id);
            }
            let id = renderer.insert(arrangement(&c, &world.kit, group).ok_or(format!("묶음 {group}"))?);
            renderer.set_transform(id, 0, &pose);
            shown = Some((group.to_string(), id));
        }
        let to = |x, y, z| -> Vector3 { v3(origin.x + x, origin.y + y, origin.z + z) };
        world.stand(&game.sim, Some(Stand::World { eye: to(ex, ey, ez), target: to(tx, ty, tz) }), 0., 0., Some(fov));
        for now in [0., 16.] {
            world.render(&game.sim, &prefs, now, 0., true, &mut renderer);
        }
        let hidden = world.hidden_from_probe();
        renderer.settle();
        renderer.patient(true);
        let stats = renderer.frame(
            &Frame {
                eye: &world.view.eye,
                lighting: &world.lighting,
                weather: &world.weather,
                glass: None,
                seconds: game.sim.elapsed,
                mirror: world.reflection.mirror.as_ref(),
                feed: world.feed.as_ref(),
                probe: probe_position(&c, c.nearest(world.view.eye_distance).index),
                settings: world.settings,
                hidden_from_probe: &hidden,
                size: SIZE,
                low: false,
                grade: Default::default(),
            },
            SIZE,
        );
        renderer.wait();
        println!("{name} 그리기 {} 삼각형 {} 빠짐 {:?}", stats.draws, stats.triangles, stats.skipped);
        save(&Path::new(out).join(format!("{name}.png")), SIZE, &renderer.pixels())?;
    }
    // 앱이 미리 만들어 두지 않는 셰이더. `WARM=1`이면 목록에 더한다.
    let list = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/warm.json"));
    for entry in warm::missing(&renderer, list)? {
        println!("목록에 없음 {:?} 파이프라인 {}", entry.key, entry.states.len());
    }
    if std::env::var_os("WARM").is_some() {
        println!("목록 {:?}", warm::collect(&renderer, list)?);
    }
    Ok(())
}
