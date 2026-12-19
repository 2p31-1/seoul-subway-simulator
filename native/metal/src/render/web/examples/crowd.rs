//! 개발용. 웹 장면의 승객과 보행자를 이식한 것으로 바꿔 그리고 화소를 견준다. 프레임마다의 변경은
//! 앱과 같이 `SceneSink`로 렌더러에 바로 넘긴다.
//!
//! ```sh
//! node scripts/port/crowd-base.mjs poses.json <폴더>
//! cargo run --release -p seoul-port --features oracle --example crowd-swap -- <폴더>/<포즈>
//! cargo run --release -p seoul-render --features oracle --example crowd -- <폴더>/<포즈>...
//! ```
//!
//! `crowd-swap`이 쓴 `.bare.scn`(사람을 뺀 웹 장면)을 바탕으로 쓴다.
#[path = "../../../port/examples/crowd/shared.rs"]
#[allow(dead_code)]
mod shared;

use seoul_port::{
    material::{Mat, Surfaces, mat},
    model::SceneSink,
    oracle::{course, read},
    scene::{passengers::Passengers, street_walkers::Parade},
};
use seoul_render::{scene::Renderer, tool::save};
use std::path::Path;

type Failure = Result<(), String>;
const SIZE: [u32; 2] = [1440, 810];

fn main() -> Failure {
    let public = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../public"));
    std::env::args().skip(1).try_for_each(|base| compare(&base, public))
}

fn shoot(renderer: &mut Renderer, path: String) -> Result<Vec<u8>, String> {
    let stats = renderer.render(SIZE);
    renderer.wait();
    if !stats.skipped.is_empty() {
        println!("  빠진 그리기 {:?}", stats.skipped);
    }
    let pixels = renderer.pixels();
    save(Path::new(&path), SIZE, &pixels)?;
    Ok(pixels)
}
/// 다른 화소의 수, 8단계 넘게 다른 화소의 수, 가장 큰 차이.
fn differ(a: &[u8], b: &[u8]) -> [usize; 3] {
    let pairs = a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0);
    pairs.map(|(a, b)| (0..3).map(|k| a[k].abs_diff(b[k]) as usize).max().unwrap()).fold([0; 3], |[n, far, most], d| {
        [n + usize::from(d > 0), far + usize::from(d > 8), most.max(d)]
    })
}

fn compare(base: &str, public: &Path) -> Failure {
    println!("{base}");
    let file = |end: &str| std::fs::read(format!("{base}{end}")).map_err(|e| format!("{base}{end}: {e}"));
    let input = read(&mut file(".port")?.as_slice());
    let course = course(&input);
    let kit = Surfaces::open();
    Passengers::set_material(&kit);
    // 웹의 승객 재질에는 이름이 없다.
    const RIDERS: Mat = mat("riders");
    kit.edit(RIDERS, false, |m| m.name.clear());

    let mut renderer = Renderer::headless(public.to_path_buf())?;
    renderer.apply(&file(".scn")?)?;
    let web = shoot(&mut renderer, format!("{base}.web.png"))?;
    let bare = file(".bare.scn")?;
    renderer.apply(&bare)?;
    renderer.surfaces(kit.clone());
    let empty = shoot(&mut renderer, format!("{base}.bare.png"))?;

    let (mut people, mut parade) = (Passengers::default(), Parade::default());
    shared::ride(&input, &course, &mut people, &mut renderer);
    shared::stroll(&input, &mut parade, &mut renderer);
    renderer.settle();
    // 반사는 묶음이 올 때만 다시 그린다. 웹처럼 차 안 승객을 빼고 찍은 뒤 다시 보인다.
    let aboard: Vec<_> = people.aboard().collect();
    aboard.iter().for_each(|id| renderer.set_node_visible(*id, 0, false));
    renderer.apply(&bare)?;
    renderer.render(SIZE);
    aboard.iter().for_each(|id| renderer.set_node_visible(*id, 0, true));
    let ported = shoot(&mut renderer, format!("{base}.port.png"))?;
    let [_, far, _] = differ(&web, &empty);
    let [n, _, most] = differ(&web, &ported);
    println!("  사람이 차지하는 화소(8단계 초과) {far}, 이식과 웹의 다른 화소 {n}, 가장 큰 차이 {most}");

    people.dispose(&mut renderer);
    parade.dispose(&mut renderer);
    renderer.apply(&bare)?;
    let [n, ..] = differ(&empty, &shoot(&mut renderer, format!("{base}.after.png"))?);
    println!("  지운 뒤 남은 흔적 {n}화소");
    Ok(())
}
