//! 장면의 모든 그리기를 넣은 순서대로 해시와 함께 적는다. 실행마다 화소가 달라질 때
//! 두 번 실행한 결과를 `diff`로 견줘 범인을 고른다.
//!
//! ```sh
//! cargo run --release -p seoul-port --features oracle --example repeat -- K7 자양 1 drone > 1.txt
//! ```
use seoul_port::{
    model::{Draw, Model, Shape},
    scene::world::{RailWorld, stage::Stage, view::Mode as View},
    seoul::environment::{Preferences, Quality},
    session::{Pick, Railway},
    simulation::Mode,
};
use std::hash::{DefaultHasher, Hash, Hasher};

fn main() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [key, station, dir, view] = &args[..] else {
        return Err("repeat <계통> <역> <1|-1> <cab|passenger|exterior|front|drone>".into());
    };
    let mode = match view.as_str() {
        "passenger" => View::Passenger,
        "exterior" => View::Exterior,
        "front" => View::Front,
        "drone" => View::Drone,
        _ => View::Cab,
    };
    seoul_port::seoul::city::set_source_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../public"));
    let railway = Railway::open()?;
    let line = railway.line(key).ok_or("계통 없음")?;
    let index = line.stops.iter().position(|s| s.name == *station).ok_or("역 없음")?;
    let pick = Pick { key: key.clone(), index, dir: dir.parse().map_err(|_| "방향")?, booking: None, vehicle: line.train.number.clone() };
    let prefs = Preferences { quality: Quality::High, time: "12:00".into(), shake: false, ..Preferences::default() };
    let game = railway.depart(&pick, Mode::Drive, prefs.clone(), 1_773_975_600_000., None).map_err(|_| "종점에서 출발")?;
    let mut stage = Stage::default();
    let mut world = RailWorld::open(&game.sim, &railway.network, mode, 16. / 9., &mut stage)?;
    world.render(&game.sim, &prefs, 0., 0., true, &mut stage);
    println!("재질이 처음 쓰인 순서");
    for (material, vertex) in &stage.materials {
        println!("  {} {vertex}", world.kit.material(*material).name);
    }
    let all = stage.whole();
    println!("그리기 {}", all.draws.len());
    for d in &all.draws {
        println!("{:016x} {}", hash(&all, d), describe(&world, d));
    }
    Ok(())
}

fn hash(model: &Model, d: &Draw) -> u64 {
    let mut h = DefaultHasher::new();
    (d.material, d.vertex_colors, d.depth, d.layers, d.visible, d.order.to_bits()).hash(&mut h);
    model.world(d.node).elements.map(f64::to_bits).hash(&mut h);
    format!("{:?}{:?}", d.instances, d.instance_extra).hash(&mut h);
    match &d.shape {
        Shape::Standard(g) => {
            format!("{:?}{:?}", g.vertices, g.extra).hash(&mut h);
            g.indices.hash(&mut h);
        }
        Shape::Coach(g) => Shape::Coach(g.clone()).bounding_box().min.x.to_bits().hash(&mut h),
    }
    h.finish()
}

fn describe(world: &RailWorld, d: &Draw) -> String {
    let b = d.shape.bounding_box();
    let size = match &d.shape {
        Shape::Standard(g) => [g.vertices.len(), g.indices.len()],
        Shape::Coach(_) => [0, 0],
    };
    let name = world.kit.material(d.material).name.clone();
    format!("{name}  정점 {size:?} 인스턴스 {}  ({:.1} {:.1} {:.1})..({:.1} {:.1} {:.1})", d.instances.len(), b.min.x, b.min.y, b.min.z, b.max.x, b.max.y, b.max.z)
}
