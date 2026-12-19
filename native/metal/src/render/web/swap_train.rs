//! 개발용. 웹 장면의 열차를 이식한 열차로 바꿔 그리고 화소를 견준다. 배포본에는 들어가지 않는다.
//!
//! ```sh
//! node scripts/port/scene-base.mjs ext-k3-oksu <폴더>
//! cargo run --release -p seoul-render --features oracle -- --train-port <폴더>/ext-k3-oksu
//! ```
//!
//! `<포즈>.png`는 웹 묶음 그대로, `.bare.png`는 열차를 뺀 것, `.train.png`는 이식한 열차를 넣은 것이다.
//! 정점, 재질, 인쇄물, 화면이 모두 이식한 코드에서 온다. 달리며 쌓인 값(이동 거리, 흔들림)만 웹에서 읽는다.
use crate::{scene::Renderer, swap::differ, tool::save};
use seoul_port::{
    geom::Matrix4,
    material::Surfaces,
    model::SceneSink,
    oracle::{Value, course, read},
    scn::Packet,
    seoul::network::{Database, seoul_network},
    train::{
        coatings::{Canvases, Motion},
        index::{Train, make_train, train_spec},
        player::{PlayerTrain, Run},
        printing::{PrintState, RunLabels, printing},
    },
};
use std::{collections::HashSet, sync::Arc, time::Instant};

pub fn compare(base: &str, public: &std::path::Path) -> Result<(), String> {
    let file = |end: &str| std::fs::read(format!("{base}{end}")).map_err(|e| format!("{base}{end}: {e}"));
    let packet = file(".scn")?;
    let input = read(&mut file(".port")?.as_slice());
    let db = std::fs::read(public.join("data/seoul.json")).map_err(|e| e.to_string())?;
    let network = Arc::new(seoul_network(&*Database::read(&db).map_err(|e| e.to_string())?));
    let course = course(&input);
    let kit = Surfaces::open();
    let trains = input["trains"].list();
    let ids = |v: &Value| v.nums().into_iter().map(|v| v as u64).collect::<HashSet<u64>>();
    let objects: HashSet<u64> = trains.iter().flat_map(|t| ids(&t["all"])).collect();
    let mut bare = Packet::read(&packet);
    // 달리며 쌓인 값.
    let states: Vec<Motion> = trains.iter().map(|t| motion(bare.json(), &ids(&t["objects"]))).collect();
    let mut renderer = Renderer::headless(public.to_path_buf())?;
    let size = [1440, 810];
    let shoot = |renderer: &mut Renderer, name: &str| {
        let stats = renderer.render(size);
        renderer.wait();
        let pixels = renderer.pixels();
        println!("{name}: 그리기 {}  삼각형 {}  빠짐 {:?}", stats.draws, stats.triangles, stats.skipped);
        save(std::path::Path::new(&format!("{base}{name}.png")), size, &pixels).map(|()| pixels)
    };
    renderer.apply(&packet)?;
    let web = shoot(&mut renderer, "")?;
    let again = shoot(&mut renderer, "")?;
    bare.swap(&objects, &[], &kit);
    let bare = bare.write();
    renderer.apply(&bare)?;
    renderer.surfaces(kit.clone());
    let without = shoot(&mut renderer, ".bare")?;
    let mut hidden = vec![];
    for (web, state) in trains.iter().zip(states) {
        let start = Instant::now();
        let run = &input["run"];
        let word = |v: &Value| v.some().map(|v| v.text().to_owned());
        let named = |v: &Value| course.line.stops.iter().find(|s| s.name == v.text()).unwrap().clone();
        if web["own"].bool() {
            let run = Run {
                destination: run["destination"].text().into(),
                number: word(&run["number"]),
                type_: word(&run["type"]),
                calls: run["calls"].list().iter().map(named).collect(),
                network: Some(network.clone()),
                clock: Some(run["clock"].num()),
            };
            let mut player = PlayerTrain::new(&kit, "own", &course.line, &run);
            player.show(&kit, &mut renderer);
            player.open_car(&kit, &mut renderer, web["car"].num());
            each(web, |i, at, _| player.place(&mut renderer, i, at));
            if let Some(s) = input["run"]["told"].some() {
                let n = |k: &str| s[k].num();
                let state = PrintState {
                    speed: n("speed"),
                    notch: n("notch"),
                    left: n("left"),
                    right: n("right"),
                    next: s["next"].text(),
                    at_station: s["atStation"].bool(),
                    line_speed: n("limit"),
                    time: n("time"),
                    door_side: n("side"),
                    remaining: s["remaining"].some().map_or(f64::INFINITY, Value::num),
                    clock: run.clock,
                    display: None,
                    changeover: None,
                    brakes: None,
                };
                player.update(&kit, &mut renderer, &state);
                if s["display"].bool() {
                    println!("운전실의 열차 위치 화면은 옮기지 않았다");
                }
            }
            player.settle(&mut renderer);
            stand(&mut player.train, &kit, state);
            hidden.extend(player.models());
        } else {
            let calls: Arc<[_]> = course.stations.iter().rev().map(|s| s.stop.clone()).collect();
            let destination = calls.last().unwrap().name.clone();
            let labels = RunLabels { calls: Some(calls), type_: Some("일반".into()), low_detail: true, ..RunLabels::default() };
            let (code, stops) = (&*course.line.code, &course.line.stops);
            let spec = train_spec(code, &destination, stops, &labels);
            let prints = printing(&spec, &destination, "34", stops, &labels, code);
            let canvases = Canvases { atlas: prints.atlas.clone(), display: prints.display.clone(), route: None };
            let mut train = make_train(&kit, "other", code, spec, &canvases, true);
            train.show(&mut renderer);
            each(web, |i, at, visible| {
                train.set_car_visible(&mut renderer, i, visible);
                train.place(&mut renderer, i, at)
            });
            stand(&mut train, &kit, state);
            hidden.extend(train.models());
        }
        println!("{} 만들고 넣기 {:.1} ms", web["code"].text(), start.elapsed().as_secs_f64() * 1000.);
    }
    renderer.settle();
    // CCTV와 강 반사는 묶음이 올 때만 다시 그린다.
    renderer.apply(&bare)?;
    renderer.hide_from_probes(&hidden);
    let ported = shoot(&mut renderer, ".train")?;
    let (n, most) = differ(&web, &again);
    println!("같은 웹 묶음을 두 번 그린 차이 {n}화소, 가장 큰 차이 {most}");
    let (n, most) = differ(&web, &without);
    println!("열차가 차지하는 화소 {n}, 가장 큰 차이 {most}");
    let (n, most) = differ(&web, &ported);
    println!("웹과 다른 화소 {n}, 가장 큰 차이 {most}");
    Ok(())
}
fn each(web: &Value, mut place: impl FnMut(usize, Matrix4, bool)) {
    for (i, (car, visible)) in web["cars"].list().iter().zip(web["visible"].list()).enumerate() {
        let mut at = Matrix4::new();
        at.elements = car.nums().try_into().unwrap();
        place(i, at, visible.bool());
    }
}
fn stand(train: &mut Train, kit: &Surfaces, state: Motion) {
    train.coatings.state = state;
    train.coatings.apply(kit);
}
fn motion(json: &serde_json::Value, objects: &HashSet<u64>) -> Motion {
    let list = |kind: &str| json[kind].as_array().unwrap().iter();
    let used: HashSet<u64> =
        list("draw").filter(|d| objects.contains(&d["object"].as_u64().unwrap())).map(|d| d["material"].as_u64().unwrap()).collect();
    let body = list("material").find(|m| m["key"] == "rail-v3-body" && used.contains(&m["id"].as_u64().unwrap())).expect("차체 재질이 없음");
    let n = |name: &str, i: usize| body["uniforms"][name][i].as_f64().unwrap();
    Motion {
        doors: [n("railDoors", 0), n("railDoors", 1)],
        headlamps: [n("railHeadlamps", 0), n("railHeadlamps", 1)],
        travel: n("railBays", 3),
        motion: std::array::from_fn(|i| n("railMotion", i)),
    }
}
