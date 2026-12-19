//! What the comparisons of riders and walkers share.
use seoul_port::course::Course;
use seoul_port::geom::Matrix4;
use seoul_port::model::{Draw, Model, SceneSink, Shape};
use seoul_port::oracle::Value;
use seoul_port::scene::boarding::{Doorway, Motion, Phase};
use seoul_port::scene::passengers::{Carriage, Coaches, Passengers};
use seoul_port::scene::platform_access::{PlatformExit, set_platform_exits};
use seoul_port::scene::street_walkers::{Parade, Walker};
use std::time::{Duration, Instant};

pub fn exit(v: &Value) -> PlatformExit {
    let [d, x, y, end_d, end_x, end_y, width, steps] = v.nums().try_into().unwrap();
    PlatformExit { d, x, y, end_d, end_x, end_y, width, steps }
}
fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|f| f.to_bits()).collect()
}
/// What differs between a draw of the web and a ported one.
pub fn difference(web: &Value, model: &Model, d: &Draw) -> Vec<&'static str> {
    let list = |name: &str| match &web[name] {
        Value::F32(v) => bits(v),
        _ => panic!("{name}"),
    };
    let Shape::Standard(g) = &d.shape else { panic!("people are no coaches") };
    let positions: Vec<f32> = g.vertices.iter().flat_map(|v| v.position).collect();
    let world: Vec<u64> = web["world"].nums().iter().map(|v| v.to_bits()).collect();
    [
        ("shape", list("position") == bits(&positions)),
        ("instances", list("instances") == bits(bytemuck::cast_slice(&d.instances))),
        ("weights", list("weights") == bits(&d.morph_weights)),
        ("world", world == model.world(d.node).elements.map(f64::to_bits)),
        ("shadows", web["cast"].bool() == d.cast_shadow && web["receive"].bool() == d.receive_shadow),
        ("order", web["order"].num() == d.order && web["layers"].num() == d.layers as f64),
    ]
    .into_iter()
    .filter_map(|(name, same)| (!same).then_some(name))
    .collect()
}


fn phase(v: &Value) -> Phase {
    match v.text() {
        "open" => Phase::Open,
        "closing" => Phase::Closing,
        "closed" => Phase::Closed,
        "driving" => Phase::Driving,
        "end" => Phase::End,
        _ => Phase::Stopped,
    }
}
/// Give the riders every update the web has had. Returns the longest time one
/// has taken.
pub fn ride(input: &Value, c: &Course, people: &mut Passengers, sink: &mut dyn SceneSink) -> Duration {
    let spec = &c.line.train;
    let mut slowest = Duration::ZERO;
    for f in input["frames"].list() {
        let at = |name: &str| f[name].num();
        for e in f["exits"].list() {
            let [index, list] = e.list() else { panic!("exits") };
            set_platform_exits(c, &c.stations[index.num() as usize], list.list().iter().map(exit).collect());
        }
        let carriage = |w: &Value| {
            let w = w.nums();
            Carriage { world: Matrix4 { elements: w[..16].try_into().unwrap() }, yaw: w[16] }
        };
        let cars: Vec<Carriage> = f["worlds"].list().iter().map(carriage).collect();
        let coaches =
            Coaches { cars: &cars, doors: &spec.doors, width: spec.width, floor: spec.floor, length: spec.length };
        let doorway = Doorway {
            elapsed: at("elapsed"),
            stage: at("stage"),
            phase: phase(&f["phase"]),
            doors: at("doors"),
            speed: at("speed"),
            position: at("position"),
            current: at("current") as usize,
            last: at("last") as usize,
        };
        let motion = Motion { doorway, target: at("target") as usize, course: c, clock: at("clock") };
        let car = at("car") as usize;
        let start = Instant::now();
        people.update(&coaches, &motion, car, f["eye"].vec3(), f["enabled"].bool(), at("unloading"));
        people.sync(&coaches, car, sink);
        slowest = slowest.max(start.elapsed());
    }
    slowest
}
/// The walkers of the last frame, on the sidewalks the web has recorded.
pub fn stroll(input: &Value, parade: &mut Parade, sink: &mut dyn SceneSink) {
    let tiles: Vec<Vec<Walker>> =
        input["tiles"].list().iter().map(|t| t.list().iter().map(Walker::read).collect()).collect();
    let s = &input["street"];
    let (elapsed, clock) = (s["elapsed"].num(), s["clock"].num());
    let shown = tiles.iter().map(Vec::as_slice);
    parade.update(shown, s["eye"].vec3(), elapsed, clock, s["enabled"].bool(), s["low"].bool(), sink);
}
