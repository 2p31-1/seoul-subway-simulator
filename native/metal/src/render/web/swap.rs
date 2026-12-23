//! 개발용. 웹 장면의 선로와 역을 이식한 것으로 바꿔 그리고 화소를 견준다. 배포본에는 들어가지 않는다.
//!
//! ```sh
//! node scripts/port/scene-base.mjs cab-k3-oksu <폴더>
//! cargo run --release -p seoul-render --features oracle -- --scene-port <폴더>/cab-k3-oksu
//! ```
//!
//! `<포즈>.png`는 웹 묶음 그대로, `.bare.png`는 선로와 역을 뺀 것, `.port.png`는 이식한 것을 넣은 것이다.
use crate::{scene::Renderer, tool::save};
use seoul_port::{
    lines::Network,
    material::{Surfaces, mat},
    model::SceneSink,
    oracle::{Value, course, line, read},
    scene::{
        board::{BoardInput, BoardPhase},
        seoul_facades::load_seoul_trees,
        station::Station,
        verge::{VergeLand, set_verge_land},
        way::track_section,
    },
    scn::Packet,
};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::Instant,
};

pub fn compare(base: &str, public: &std::path::Path) -> Result<(), String> {
    let file = |end: &str| std::fs::read(format!("{base}{end}")).map_err(|e| format!("{base}{end}: {e}"));
    let packet = file(".scn")?;
    let input = read(&mut file(".port")?.as_slice());
    let course = course(&input);
    let kit = Surfaces::open();
    // 도시가 심는 나무의 재질. 선로 칸의 나무도 같은 이름을 쓴다.
    load_seoul_trees(&kit);
    if input["asked"]["ground"].some().is_some() {
        let ground = answers(&input["asked"]["ground"]);
        let [planting, piers] = ["plantingClear", "railPierClear"].map(|k| answers(&input["asked"][k]));
        set_verge_land(
            &course,
            VergeLand {
                roof_at: None,
                street: None,
                yard: None,
                ground: Some(Box::new(move |x, z| ground(x, z, 0.))),
                planting_clear: Box::new(move |x, z, w| planting(x, z, w) != 0.),
                rail_pier_clear: Some(Box::new(move |x, z, r| piers(x, z, r) != 0.)),
                water: None,
                joins: None,
            },
        );
    }
    // 한 평면에 겹친 면은 재질이 생긴 순서로 위아래가 정해진다. 일부만 넣으면 정점색 사본이
    // 처음 쓰이는 순서가 달라지므로 웹의 순서대로 먼저 만든다.
    for name in input["copies"].some().map_or(&[][..], Value::list) {
        let key = mat(name.text());
        if kit.has(key) {
            kit.vertex_material(key);
        }
    }
    let chunks = input["chunks"].list();
    let stations = input["stations"].some().map_or(&[][..], Value::list);
    let objects: HashSet<u64> = chunks.iter().chain(stations).flat_map(|c| c["objects"].nums()).map(|v| v as u64).collect();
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
    let mut bare = Packet::read(&packet);
    bare.swap(&objects, &[], &kit);
    let bare = bare.write();
    renderer.apply(&bare)?;
    renderer.surfaces(kit.clone());
    renderer.settle();
    let without = shoot(&mut renderer, ".bare")?;
    let mut ids = vec![];
    for chunk in chunks {
        let at = chunk["index"].num() * 60.;
        let start = Instant::now();
        let model = track_section(&course, &kit, at, at + 60.).model;
        let built = start.elapsed();
        let (draws, start) = (model.draws.len(), Instant::now());
        ids.push(renderer.insert(model));
        println!(
            "{at:.0} m: 그리기 {draws}  만들기 {:.2} ms  넣기 {:.2} ms",
            built.as_secs_f64() * 1000.,
            start.elapsed().as_secs_f64() * 1000.
        );
    }
    let network: Network = input["net"].some().map_or(vec![], |n| n.list().iter().map(|l| Arc::new(line(l))).collect());
    for entry in stations {
        let st = &course.stations[entry["index"].num() as usize];
        let start = Instant::now();
        let mut s = Station::new(&course, &kit, st, &network);
        let built = start.elapsed();
        let [open, elapsed, guide] = entry["state"].list() else { return Err("역의 상태가 없습니다".into()) };
        let (open, elapsed) = (open.num(), elapsed.num());
        s.update(open, elapsed);
        s.labels.update_guide(guide.some().map_or(f64::INFINITY, Value::num), open, elapsed);
        let sim = &input["board"];
        let at = |k: &str| sim[k].num();
        let calls: Vec<usize> = sim["calls"].nums().into_iter().map(|v| v as usize).collect();
        let picture = s.board_picture(&BoardInput {
            elapsed: at("elapsed"),
            position: at("position"),
            stopped: sim["stopped"].bool(),
            phase: match sim["phase"].text() {
                "open" => BoardPhase::Open,
                "closing" => BoardPhase::Closing,
                "closed" => BoardPhase::Closed,
                "stopped" => BoardPhase::Stopped,
                "opening" => BoardPhase::Opening,
                _ => BoardPhase::Other,
            },
            current: at("current") as usize,
            target: at("target") as usize,
            last: at("last") as usize,
            calls: &calls,
            service: None,
            service_time: at("serviceTime"),
            environment_start: at("environmentStart"),
            train: None,
        });
        if let Some(picture) = picture {
            let map = Arc::new(picture());
            kit.edit(s.labels.led, false, |m| m.map = Some(map));
        }
        let draws = s.model.draws.len();
        if let Some(passing) = &s.passing {
            ids.extend(passing.leaves.iter().map(|l| renderer.insert(l.model.clone())));
        }
        ids.extend(s.shaft.take().map(|m| renderer.insert(m)));
        ids.push(renderer.insert(std::mem::take(&mut s.model)));
        ids.extend([&s.slide_a, &s.slide_b, &s.steps].map(|l| renderer.insert(l.model.clone())));
        println!("{}: 그리기 {draws}  만들기 {:.1} ms", st.stop.name, built.as_secs_f64() * 1000.);
    }
    let start = Instant::now();
    renderer.settle();
    println!("사진 기다리기 {:.0} ms", start.elapsed().as_secs_f64() * 1000.);
    // CCTV와 강 반사는 묶음이 올 때만 다시 그린다.
    renderer.apply(&bare)?;
    let ported = shoot(&mut renderer, ".port")?;
    let (n, most) = differ(&web, &without);
    println!("선로가 차지하는 화소 {n}, 가장 큰 차이 {most}");
    let (n, most) = differ(&web, &ported);
    println!("웹과 다른 화소 {n}, 가장 큰 차이 {most}");
    ids.into_iter().for_each(|id| renderer.remove(id));
    renderer.apply(&bare)?;
    let (n, _) = differ(&without, &shoot(&mut renderer, ".bare")?);
    println!("지운 뒤 남은 흔적 {n}화소");
    Ok(())
}

/// 같은 질문에 웹 지형이 준 답. 웹이 묻지 않은 것을 물으면 이식 코드가 다른 길로 간 것이다.
fn answers(list: &Value) -> impl Fn(f64, f64, f64) -> f64 + Send + Sync + use<> {
    let key = |q: [f64; 3]| q.map(|v| (v + 0.).to_bits());
    let known: HashMap<[u64; 3], f64> = list.nums().chunks(4).map(|q| (key([q[0], q[1], q[2]]), q[3])).collect();
    move |x, z, w| *known.get(&key([x, z, w])).unwrap_or_else(|| panic!("웹이 묻지 않은 자리 {x}, {z}, {w}"))
}
/// 다른 화소의 수와 가장 큰 차이.
pub(crate) fn differ(a: &[u8], b: &[u8]) -> (usize, u8) {
    let pairs = a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0);
    let gaps: Vec<u8> = pairs.map(|(a, b)| (0..3).map(|k| a[k].abs_diff(b[k])).max().unwrap()).collect();
    (gaps.iter().filter(|g| **g > 0).count(), gaps.iter().max().copied().unwrap_or(0))
}
