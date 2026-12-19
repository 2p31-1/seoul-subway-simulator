//! 개발용. 웹 장면의 선로를 이식한 선로로 바꿔 그리고 화소를 견준다. 배포본에는 들어가지 않는다.
//!
//! ```sh
//! node scripts/port/scene-base.mjs cab-k3-oksu <폴더>
//! cargo run --release -p seoul-render --features oracle -- --scene-port <폴더>/cab-k3-oksu
//! ```
//!
//! `<포즈>.png`는 웹 묶음 그대로, `.bare.png`는 선로를 뺀 것, `.port.png`는 이식한 선로를 넣은 것이다.
use crate::{scene::Renderer, tool::save};
use seoul_port::{
    material::Surfaces,
    model::SceneSink,
    oracle::{course, read},
    scene::way::track_section,
    scn::Packet,
};
use std::{collections::HashSet, time::Instant};

pub fn compare(base: &str, public: &std::path::Path) -> Result<(), String> {
    let file = |end: &str| std::fs::read(format!("{base}{end}")).map_err(|e| format!("{base}{end}: {e}"));
    let packet = file(".scn")?;
    let input = read(&mut file(".port")?.as_slice());
    let course = course(&input);
    let kit = Surfaces::open();
    let chunks = input["chunks"].list();
    let objects: HashSet<u64> = chunks.iter().flat_map(|c| c["objects"].nums()).map(|v| v as u64).collect();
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
/// 다른 화소의 수와 가장 큰 차이.
pub(crate) fn differ(a: &[u8], b: &[u8]) -> (usize, u8) {
    let pairs = a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0);
    let gaps: Vec<u8> = pairs.map(|(a, b)| (0..3).map(|k| a[k].abs_diff(b[k])).max().unwrap()).collect();
    (gaps.iter().filter(|g| **g > 0).count(), gaps.iter().max().copied().unwrap_or(0))
}
