//! 개발용. 웹 장면의 지형을 이식한 지형으로 바꿔 그리고 화소를 견준다. 강물은 웹의 것을 그대로 둔다.
//!
//! ```sh
//! node scripts/port/land-base.mjs front-hangang <폴더>
//! cargo run --release -p seoul-render --features oracle --example land-swap -- <폴더>/front-hangang
//! ```
//!
//! `<포즈>.web.png`는 웹 묶음 그대로, `.bare.png`는 지형을 뺀 것, `.port.png`는 이식한 지형을 넣은 것,
//! `.diff.png`는 앞뒤 차이를 여덟 배로 키운 것이다.
use seoul_port::{
    material::Surfaces,
    oracle::{Value, course, read},
    scene::{
        clearance::Clearance,
        materials::LightMode,
        seoul_land::SeoulLand,
        street_finish::{SignSheet, street_lighting, street_materials},
        world::{
            build::Builder,
            ground::{GroundStream, GroundView, Grounds},
            work::{Job, Key, Piece},
        },
    },
    scn::Packet,
    seoul::environment::{Preferences, Weather},
};
use seoul_render::{scene::Renderer, tool::save};
use std::{collections::HashSet, path::Path, sync::Arc, time::Instant};

fn main() -> Result<(), String> {
    let public = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../assets"));
    seoul_port::seoul::city::set_source_dir(public);
    let (data, hills, power) = Grounds::load_files()?;
    let mut renderer = Renderer::headless(public.to_path_buf())?;
    for base in std::env::args().skip(1) {
        println!("{base}");
        let file = |end: &str| std::fs::read(format!("{base}{end}")).map_err(|e| format!("{base}{end}: {e}"));
        let (packet, input) = (file(".scn")?, read(&mut file(".land")?.as_slice()));
        let course = course(&input);
        let kit = Surfaces::open();
        street_materials(&kit);
        let signs = SignSheet::of(&kit);
        let start = Instant::now();
        let land = SeoulLand::new(&course, &data, &Arc::new(Clearance::new(&course)));
        land.attach_verges();
        let grounds = Grounds::new(&land, &kit, hills.clone(), power.clone());
        println!("노선 지형 준비 {:.0} ms", start.elapsed().as_secs_f64() * 1e3);
        let mode = match input["mode"].text() {
            "night" => LightMode::Night,
            "dusk" => LightMode::Dusk,
            _ => LightMode::Day,
        };
        let weather = Weather::parse(input["prefs"].text()).unwrap_or(Weather::Clear);
        street_lighting(&kit, mode, f64::from(u8::from(weather == Weather::Rain)));
        // 차는 웹의 것이 남아 있다.
        let prefs = Preferences { weather, cars: false, ..Preferences::default() };
        let view = GroundView {
            x: input["x"].num(),
            z: input["z"].num(),
            active: input["active"].bool(),
            time: input["time"].num(),
            mode,
            extent: input["extent"].nums().try_into().map_err(|_| "extent")?,
            distance: input["distance"].num(),
        };

        let size = [1440, 810];
        let shoot = |renderer: &mut Renderer, name: &str| {
            let stats = renderer.render(size);
            renderer.wait();
            let pixels = renderer.pixels();
            println!("{name}: 그리기 {}  삼각형 {}  빠짐 {:?}", stats.draws, stats.triangles, stats.skipped);
            save(Path::new(&format!("{base}.{name}.png")), size, &pixels).map(|()| pixels)
        };
        renderer.apply(&packet)?;
        let web = shoot(&mut renderer, "web")?;
        let groups = input["objects"].entries().iter().filter(|g| g.0 != "water");
        let objects: HashSet<u64> = groups.flat_map(|g: &(String, Value)| g.1.nums()).map(|v| v as u64).collect();
        let mut bare = Packet::read(&packet);
        bare.swap(&objects, &[], &kit);
        let bare = bare.write();
        renderer.apply(&bare)?;
        renderer.surfaces(kit.clone());
        let without = shoot(&mut renderer, "bare")?;

        let shared = grounds.clone();
        let mut work: Builder<Key, Job, Piece> = Builder::new(4, move |key, job| match (key, job) {
            (Key::Plot(plot), Job::Plot(order)) => Piece::Plot(shared.build(plot, order)),
            _ => unreachable!(),
        });
        let mut ground = GroundStream::new(&grounds);
        let start = Instant::now();
        // 자세한 지형이 온 뒤 그 자리의 먼 지형을 빼므로 두 번 부른다.
        for _ in 0..2 {
            ground.update(&view, &prefs, &mut work, &mut renderer);
            while let Some((Key::Plot(plot), Piece::Plot(built))) = work.wait() {
                ground.accept(plot, built, &mut renderer);
            }
        }
        println!("지형 만들기와 넣기 {:.0} ms", start.elapsed().as_secs_f64() * 1e3);
        signs.upload(&mut renderer);
        renderer.settle();
        renderer.apply(&bare)?;
        let ported = shoot(&mut renderer, "port")?;
        let gaps = |a: &[u8], b: &[u8]| -> Vec<u8> {
            let pairs = a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0);
            pairs.map(|(a, b)| (0..3).map(|k| a[k].abs_diff(b[k])).max().unwrap()).collect()
        };
        let count = |gaps: &[u8], least: u8| gaps.iter().filter(|g| **g >= least).count();
        println!("지형이 차지하는 화소 {}", count(&gaps(&web, &without), 1));
        let gaps = gaps(&web, &ported);
        println!(
            "웹과 다른 화소 {}, 4 이상 {}, 16 이상 {}, 가장 큰 차이 {}",
            count(&gaps, 1),
            count(&gaps, 4),
            count(&gaps, 16),
            gaps.iter().max().unwrap()
        );
        let picture: Vec<u8> = gaps.iter().flat_map(|g| [g.saturating_mul(8), g.saturating_mul(8), g.saturating_mul(8), 255]).collect();
        save(Path::new(&format!("{base}.diff.png")), size, &picture)?;
        ground.dispose(&mut renderer);
    }
    Ok(())
}
