//! 일반열차와 고속열차의 모형을 선로에 세워 놓고 여러 자리에서 찍는다. 개발용이며 창을 열지 않는다.
//!
//! `cargo run --release -p seoul-render --example stock-studio -- 자리.txt <폴더>`
//!
//! 한 줄에 `이름 차종 시각 날씨 차 눈x 눈y 눈z 표적x 표적y 표적z 화각`. 좌표는 그 차의 것(m, 앞이 -z, 레일면이 0)이다.
//! `DOORS=1`이면 왼쪽 문을 열고, `LEVEL=near|middle|far`로 거리 단계를 정한다(없으면 거리대로).
//! `MARKS=파일`이면 이름과 마크의 프리셋(.railmarks)을 불러온다.
//! `WARM=1`이면 쓴 셰이더를 앱에 든 목록 warm.json에 더한다.
//! `차`는 앞에서부터 0. 열차는 `PLACE=계통,역,방향,앞으로,옆으로`(기본 K1S,안양,1,260,-9)에 선다.
use seoul_port::{
    geom::{Euler, Matrix4, Order, Quaternion, Vector3, v3},
    model::{ModelId, SceneSink},
    operators,
    scene::{
        flight::Stand,
        wide_yards,
        world::{RailWorld, lighting::probe_position, view::Mode as View},
    },
    seoul::environment::{Preferences, Quality, Weather, environmental_start},
    session::{Pick, Railway},
    simulation::Mode,
    train::{
        express::{Car, Circuits, Level, make_detail, make_lit},
        intercity::{IntercityKind, make_intercity},
    },
};
use seoul_render::{frame::Frame, scene::Renderer, tool::save, warm};
use std::path::Path;

const SIZE: [u32; 2] = [1440, 810];

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [list, out, ..] = &args[..] else { return Err("stock-studio 자리.txt <폴더>".into()) };
    let list = std::fs::read_to_string(list).map_err(|e| e.to_string())?;
    if let Ok(file) = std::env::var("MARKS") {
        operators::install(operators::Book::read(&std::fs::read(file).map_err(|e| e.to_string())?)?);
    }
    let place = std::env::var("PLACE").unwrap_or("K1S,안양,1,260,-9".into());
    let [key, station, dir, ahead, lateral] = place.split(',').collect::<Vec<_>>()[..] else { return Err("PLACE".into()) };
    let number = |s: &str| s.parse::<f64>().map_err(|_| format!("숫자 {s}"));
    // 수원에서 옆 자리를 `본선`으로 적으면 간선 열차가 실제로 다니는 선로의 가운데에 세운다.
    let ahead = number(ahead)?;
    let lateral = if lateral == "본선" { None } else { Some(number(lateral)?) };
    let public = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets"));
    seoul_port::seoul::city::set_source_dir(public.to_str().unwrap());
    let railway = Railway::open()?;
    let line = railway.line(key).ok_or("계통 없음")?;
    let index = line.stops.iter().position(|s| s.name == station).ok_or("역 없음")?;
    let pick = Pick { key: key.into(), index, dir: dir.parse().map_err(|_| "방향")?, booking: None, vehicle: line.train.number.clone() };
    let mut prefs = Preferences { quality: Quality::High, time: "12:00".into(), shake: false, ..Preferences::default() };
    let mut game = railway.depart(&pick, Mode::Drive, prefs.clone(), 1_773_975_600_000., None).map_err(|_| "종점에서 출발")?;
    let mut renderer = Renderer::headless(public.to_path_buf())?;
    renderer.warm_for(warm::Origin::Native, false);
    while renderer.loading() > 0 {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let mut world = RailWorld::open(&game.sim, &railway.network, View::Free, 16. / 9., &mut renderer)?;
    let c = world.course.clone();
    let mut standing: Option<(String, ModelId, Vec<Matrix4>, Option<(ModelId, Vec<Car>)>)> = None;
    for shot in list.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let [name, kind, time, weather, car, view @ ..] = &shot.split_whitespace().collect::<Vec<_>>()[..] else { return Err(shot.into()) };
        let view: Vec<f64> = view.iter().map(|v| number(v)).collect::<Result<_, _>>()?;
        let [ex, ey, ez, tx, ty, tz, fov] = view[..] else { return Err(shot.into()) };
        prefs.time = (*time).into();
        game.sim.environment_start = environmental_start(&prefs, game.sim.elapsed, 1_773_975_600_000., None);
        prefs.weather = match *weather {
            "cloudy" => Weather::Cloudy,
            "rain" => Weather::Rain,
            "snow" => Weather::Snow,
            _ => Weather::Clear,
        };
        if standing.as_ref().is_none_or(|(k, ..)| k != kind) {
            if let Some((_, id, _, detail)) = standing.take() {
                renderer.remove(id);
                if let Some((id, _)) = detail {
                    renderer.remove(id);
                }
            }
            let stock = match *kind {
                "ktx" => IntercityKind::Ktx,
                "sancheon" => IntercityKind::Sancheon,
                "eum" => IntercityKind::Eum,
                "cheongryong" => IntercityKind::Cheongryong,
                "itx" => IntercityKind::Itx,
                "srt" => IntercityKind::Srt,
                "cheongchun" => IntercityKind::Cheongchun,
                "maeum" => IntercityKind::Maeum,
                _ => IntercityKind::Mugunghwa,
            };
            let start = std::time::Instant::now();
            let (model, lengths) = make_intercity(&world.kit, stock);
            let vertices: usize = model.draws.iter().map(|d| d.shape.bounding_box()).count();
            println!("{kind} 만들기 {:.0} ms, 그리기 {vertices}", start.elapsed().as_secs_f64() * 1e3);
            let id = renderer.insert(model);
            let start = std::time::Instant::now();
            let lamps: Option<Vec<bool>> = std::env::var("LIGHTS").ok().map(|v| v.chars().map(|c| c == '1').collect());
            // LIGHTS=1101011: 전조등, 후미등, 표지등, 표시기, 객실, 운전실, 운전대
            let detail = match &lamps {
                Some(b) if matches!(stock, IntercityKind::Ktx) => Some(make_lit(&world.kit, Circuits { front: b[0], tail: b[1], board: b[3], saloon: b[4], cab: b[5], desk: b[6] })),
                _ => make_detail(&world.kit, stock),
            };
            // NOTICE=141,22500,180: 객실 화면에 띄울 열차 번호, 시각(초), km/h
            if let Ok(v) = std::env::var("NOTICE") {
                let [train, time, kmh] = v.split(',').collect::<Vec<_>>()[..] else { return Err("NOTICE".into()) };
                seoul_port::train::express::guide::preview(&world.kit, train, number(time)?, number(kmh)? as i32);
            }
            println!("{kind} 가까운 단계 {:.0} ms", start.elapsed().as_secs_f64() * 1e3);
            if let Some(b) = lamps {
                for rear in [false, true] {
                    seoul_port::train::express::switch(&world.kit, rear, seoul_port::train::express::Lights { head: b[0], tail: b[1], marker: b[2], sign: b[3], saloon: b[4], cab: b[5], desk: b[6] });
                }
            }
            let detail = detail.map(|d| (renderer.insert(d.model), d.cars));
            let mut front = game.sim.position + ahead;
            let mut poses = vec![];
            for (i, length) in lengths.iter().enumerate() {
                let (center, span) = (front - length / 2., length * 0.35);
                front -= length;
                let side = |d: f64| lateral.unwrap_or_else(|| wide_yards::suwon_main(&c, c.nearest(d), d, true).expect("본선은 수원에만 있음"));
                let at = |d: f64| c.place(d, side(d) * c.layout_sign(d), 0.);
                let (p, q) = (at(center - span), at(center + span));
                let turn = Euler::ordered((q.y - p.y).atan2((q.x - p.x).hypot(q.z - p.z)), (p.x - q.x).atan2(p.z - q.z), (p.roll + q.roll) / 2., Order::YXZ);
                let turn = *Quaternion::default().set_from_euler(turn);
                let pose = *Matrix4::new().compose(v3((p.x + q.x) / 2., (p.y + q.y) / 2., (p.z + q.z) / 2.), turn, v3(1., 1., 1.));
                renderer.set_transform(id, i + 1, &pose);
                if let Some((id, cars)) = &detail {
                    renderer.set_transform(*id, i + 1, &pose);
                    let open = std::env::var("DOORS").is_ok() as u8 as f64;
                    for (node, local) in cars[i].opened([open, 0.]) {
                        renderer.set_transform(*id, node, &local);
                    }
                }
                poses.push(pose);
            }
            standing = Some((kind.to_string(), id, poses, detail));
        }
        let (_, far, poses, detail) = standing.as_ref().unwrap();
        let pose = &poses[number(car)? as usize];
        let at = |x, y, z| -> Vector3 {
            let e = &pose.elements;
            v3(e[0] * x + e[4] * y + e[8] * z + e[12], e[1] * x + e[5] * y + e[9] * z + e[13], e[2] * x + e[6] * y + e[10] * z + e[14])
        };
        let eye = at(ex, ey, ez);
        for (i, pose) in poses.iter().enumerate() {
            let Some((id, cars)) = detail else { break };
            let e = &pose.elements;
            let distance = v3(e[12], e[13], e[14]).distance_to(eye) - 9.;
            let level = match std::env::var("LEVEL").as_deref() {
                Ok("near") => Level::Near,
                Ok("middle") => Level::Middle,
                Ok("far") => Level::Far,
                _ => Level::at(distance, Level::Far),
            };
            cars[i].show(&mut renderer, *id, level, std::env::var("DOORS").is_ok());
            renderer.set_node_visible(*far, i + 1, level == Level::Far);
        }
        world.stand(&game.sim, Some(Stand::World { eye, target: at(tx, ty, tz) }), 0., 0., Some(fov));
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
                seconds: game.sim.elapsed,
                mirror: world.reflection.mirror.as_ref(),
                feed: world.feed.as_ref(),
                glass: world.drops(),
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
    if std::env::var("WARM").is_ok() {
        let (shaders, pipelines) = warm::collect(&renderer, Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/warm.json")))?;
        println!("셰이더 {shaders}  파이프라인 {pipelines}");
    }
    Ok(())
}
