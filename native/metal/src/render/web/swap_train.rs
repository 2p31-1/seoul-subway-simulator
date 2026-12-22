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
    model::{Instance, Model, ModelId, SceneSink},
    oracle::{Value, course, read},
    scn::Packet,
    texture::Image,
    seoul::{
        brake_blend::BrakeBlend,
        dispatch::{CabDisplay, DisplayCall, Neighbour},
        network::{Database, seoul_network},
        service,
    },
    train::{
        coatings::{Canvases, Motion},
        index::{Train, make_train, train_spec},
        player::{PlayerTrain, Run, SALOON_FEED},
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
    let json = bare.json().clone();
    let ranks: Vec<_> = trains.iter().map(|t| ranks(bare.json(), &ids(&t["objects"]))).collect();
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
    let mut feed = None;
    for ((web, state), ranks) in trains.iter().zip(states).zip(ranks) {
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
            let again = Surfaces::default();
            let mut sheets = Sheets::default();
            let mut twin = PlayerTrain::new(&again, "own", &course.line, &run);
            drive(&mut twin, &again, &mut sheets, web, &input["run"], run.clock);
            sheets.compare(&renderer, &twin.train, &again, &json, ranks, base)?;
            let mut player = PlayerTrain::new(&kit, "own", &course.line, &run);
            inherit(&mut renderer, &player.train, ranks);
            drive(&mut player, &kit, &mut renderer, web, &input["run"], run.clock);
            stand(&mut player.train, &kit, state);
            hidden.extend(player.models());
            feed = player.feed(0., false).map(|f| (f.hidden, f.size));
        } else {
            let calls: Arc<[_]> = course.stations.iter().rev().map(|s| s.stop.clone()).collect();
            let destination = calls.last().unwrap().name.clone();
            let labels = RunLabels { calls: Some(calls), type_: Some("일반".into()), low_detail: true, ..RunLabels::default() };
            let (code, stops) = (&*course.line.code, &course.line.stops);
            let spec = train_spec(code, &destination, stops, &labels);
            let prints = printing(&spec, &destination, "34", stops, &labels, code);
            let canvases = Canvases { atlas: prints.atlas.clone(), display: prints.display.clone(), route: None };
            let mut train = make_train(&kit, "other", code, spec, &canvases, true);
            inherit(&mut renderer, &train, ranks);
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
    // 객실 감시 화면은 묶음의 CCTV 패스가 그린 것을 읽는다. 화면 자신은 거기서 뺀다.
    if let Some((screen, [width, height])) = feed {
        let fits = |t: &serde_json::Value| t["width"] == width && t["height"] == height;
        let targets = Packet::read(&bare).json()["target"].clone();
        match targets.as_array().unwrap().iter().find(|t| fits(t)) {
            None => println!("묶음에 객실 감시 화면이 없음"),
            Some(target) => {
                let id = target["id"].as_u64().unwrap() as u32;
                renderer.show_target(id, SALOON_FEED);
                for pass in renderer.passes.iter_mut().filter(|p| p.target.as_ref().is_some_and(|t| t.id == id)) {
                    pass.hidden = vec![screen.0];
                }
            }
        }
    }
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
/// 편성을 세우고 웹이 준 값을 차례로 준다.
fn drive(player: &mut PlayerTrain, kit: &Surfaces, sink: &mut dyn SceneSink, web: &Value, run: &Value, clock: Option<f64>) {
    player.show(kit, sink);
    player.open_car(kit, sink, web["car"].num());
    each(web, |i, at, _| player.place(sink, i, at));
    let Some(last) = run["told"].some() else { return };
    let display = last["display"].some().map(display);
    // 열차 위치는 웹에서도 한 물체를 고쳐 쓴다. 빼면 다음 역의 안내가 처음부터 다시 시작한다.
    for before in run["before"].list() {
        player.update(kit, sink, &PrintState { clock, display: display.as_ref(), ..told(before) });
        player.settle(sink);
    }
    let brakes = last["brakes"].some().map(|b| {
        let mut out = BrakeBlend::new(&player.train.spec);
        (out.cut_out, out.regen, out.air) = (b["cutOut"].bool(), b["regen"].num(), b["air"].num());
        for (car, web) in out.cars.iter_mut().zip(b["cars"].list()) {
            (car.bc, car.mr, car.regen) = (web["bc"].num(), web["mr"].num(), web["regen"].num());
        }
        out
    });
    if last["changeover"].bool() {
        println!("절연구간 전환 상태는 옮기지 않았다");
    }
    player.update(kit, sink, &PrintState { clock, display: display.as_ref(), brakes: brakes.as_ref(), ..told(last) });
    player.settle(sink);
}
/// 텍스처에 쓴 것만 모은다.
#[derive(Default)]
struct Sheets(Vec<(u64, [u32; 4], Vec<u8>)>);
impl SceneSink for Sheets {
    fn insert(&mut self, _: Model) -> ModelId {
        ModelId(0)
    }
    fn remove(&mut self, _: ModelId) {}
    fn set_transform(&mut self, _: ModelId, _: usize, _: &Matrix4) {}
    fn set_node_visible(&mut self, _: ModelId, _: usize, _: bool) {}
    fn set_draw_visible(&mut self, _: ModelId, _: usize, _: bool) {}
    fn set_draw_shadow(&mut self, _: ModelId, _: usize, _: bool, _: bool) {}
    fn write_instances(&mut self, _: ModelId, _: usize, _: usize, _: &[Instance]) {}
    fn set_instance_count(&mut self, _: ModelId, _: usize, _: usize) {}
    fn write_morph_weights(&mut self, _: ModelId, _: usize, _: &[f32]) {}
    fn write_texture(&mut self, texture: u64, rect: [u32; 4], pixels: &[u8]) {
        self.0.push((texture, rect, pixels.to_vec()));
    }
}
impl Sheets {
    /// 인쇄물과 화면을 웹 캔버스와 화소로 견주고, 다르면 두 그림을 남긴다.
    fn compare(&self, renderer: &Renderer, train: &Train, kit: &Surfaces, json: &serde_json::Value, ranks: [Option<u64>; 4], base: &str) -> Result<(), String> {
        let find = |kind: &str, id: u64| json[kind].as_array().unwrap().iter().find(|r| r["id"] == id).cloned();
        for (slot, name) in [(2, "atlas"), (3, "screen")] {
            let map = kit.material(train.coatings.keys[slot]).map.clone().unwrap();
            let Image::Canvas(canvas) = &map.image else { continue };
            let (width, height) = (canvas.width as usize, canvas.height as usize);
            let mut mine = canvas.pixels().expect("이 기능에서는 화소를 놓지 않는다").to_vec();
            for (_, [x, y, w, h], pixels) in self.0.iter().filter(|w| w.0 == map.id) {
                for row in 0..*h as usize {
                    let to = ((*y as usize + row) * width + *x as usize) * 4;
                    let n = *w as usize * 4;
                    mine[to..to + n].copy_from_slice(&pixels[row * n..][..n]);
                }
            }
            let web = ranks[slot].and_then(|id| find("material", id)).and_then(|m| m["maps"]["map"].as_u64().or(m["maps"]["map"]["texture"].as_u64()));
            let web = web.and_then(|id| find("texture", id)).and_then(|t| t["image"].as_u64());
            let Some(web) = web.and_then(|id| renderer.pixels.get(&(id as u32))) else {
                println!("{name}: 웹 캔버스를 찾지 못함");
                continue;
            };
            if [web.width as usize, web.height as usize] != [width, height] {
                println!("{name}: 크기 {width}x{height}, 웹 {}x{}", web.width, web.height);
                continue;
            }
            let wrong: Vec<usize> = (0..width * height).filter(|i| mine[i * 4..][..4] != web.data[i * 4..][..4]).collect();
            let span = |v: &mut dyn Iterator<Item = usize>| v.fold((usize::MAX, 0), |(a, b), n| (a.min(n), b.max(n)));
            println!("{name} {width}x{height}: 다른 화소 {}", wrong.len());
            if !wrong.is_empty() {
                println!("  x {:?} y {:?}", span(&mut wrong.iter().map(|i| i % width)), span(&mut wrong.iter().map(|i| i / width)));
                for (end, data) in [("web", &web.data[..]), ("port", &mine)] {
                    save(std::path::Path::new(&format!("{base}.{name}.{end}.png")), [width as u32, height as u32], data)?;
                }
            }
        }
        Ok(())
    }
}
/// 차체, 유리, 인쇄물, 화면 재질의 웹 번호.
fn ranks(json: &serde_json::Value, objects: &HashSet<u64>) -> [Option<u64>; 4] {
    let list = |kind: &str| json[kind].as_array().unwrap().iter();
    let used: HashSet<u64> =
        list("draw").filter(|d| objects.contains(&d["object"].as_u64().unwrap())).map(|d| d["material"].as_u64().unwrap()).collect();
    ["rail-v3-body", "rail-v3-glass", "rail-v3-atlas", "rail-v3-screen"]
        .map(|key| list("material").filter(|m| m["key"] == key).map(|m| m["id"].as_u64().unwrap()).find(|id| used.contains(id)))
}
fn inherit(renderer: &mut Renderer, train: &Train, ranks: [Option<u64>; 4]) {
    for (key, web) in train.coatings.keys.into_iter().zip(ranks) {
        if let Some(web) = web {
            renderer.rank_as(key, web);
        }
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
        power: [n("railPower", 0), n("railPower", 1)],
    }
}
/// `Train.update`가 받은 값.
fn told(v: &Value) -> PrintState<'_> {
    let n = |k: &str| v[k].num();
    PrintState {
        speed: n("speed"),
        notch: n("notch"),
        left: n("left"),
        right: n("right"),
        at_station: v["atStation"].bool(),
        line_speed: n("limit"),
        time: n("time"),
        door_side: n("side"),
        remaining: v["remaining"].some().map_or(f64::INFINITY, Value::num),
        ..PrintState::standing(v["next"].text())
    }
}
fn display(v: &Value) -> CabDisplay {
    let names = |k: &str| v[k].some().map_or(vec![], |l| l.list().iter().map(|s| s.text().to_owned()).collect::<Vec<_>>());
    let number = |k: &str| v[k].some().map(Value::num);
    let run = |o: &Value| service::Run {
        number: o["number"].text().into(),
        type_: String::new(),
        key: String::new(),
        dir: o["dir"].num(),
        calls: vec![],
    };
    let stopped = |o: &Value| o["stopped"].some().is_some_and(Value::bool);
    let other = |o: &Value| Neighbour { run: Arc::new(run(o)), position: o["position"].num(), stopped: stopped(o) };
    let call = |c: &Value| DisplayCall { name: c["name"].text().into(), arrival: c["arrival"].num(), departure: c["departure"].num() };
    CabDisplay {
        stations: names("stations"),
        position: v["position"].num(),
        dir: v["dir"].num(),
        others: v["others"].list().iter().map(other).collect(),
        calls: v["calls"].list().iter().map(call).collect(),
        number: v["number"].text().into(),
        now: v["now"].num(),
        ato: v["ato"].bool(),
        call_index: number("callIndex").map(|n| n as usize),
        itinerary: names("itinerary"),
        marker_dir: number("markerDir").unwrap_or(v["dir"].num()),
        stopped: stopped(v),
        delay_seconds: number("delaySeconds"),
    }
}
