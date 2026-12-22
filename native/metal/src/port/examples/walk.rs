//! 웹에서 걸은 기록(`scripts/seoul/walk-trace.mjs`)을 이식한 코드로 다시 걷는다. 역, 거리와 건물은
//! 실제 형상이고, 발의 자리가 걸음마다 같은지 본다.
//!
//! ```sh
//! cargo run --release -p seoul-port --features oracle --example walk -- walk.json
//! ```
use seoul_port::game::Game;
use seoul_port::geom::v3;
use seoul_port::scene::passages::Arrival;
use seoul_port::scene::person::Controls;
use seoul_port::scene::world::RailWorld;
use seoul_port::scene::world::stage::Stage;
use seoul_port::scene::world::view::Mode as View;
use seoul_port::seoul::environment::{Preferences, Quality};
use seoul_port::session::{Pick, Railway};
use seoul_port::simulation::Mode;
use serde_json::Value;

/// Metres. The shapes are the same, up to the last bits of a sine.
const NEAR: f64 = 1e-6;

fn main() {
    let file = std::env::args().nth(1).expect("walk <기록>");
    let text = std::fs::read_to_string(file).unwrap();
    let trace: Value = serde_json::from_str(&text[text.find("{\"route\"").expect("기록이 없습니다")..]).unwrap();
    let (route, first) = (trace["route"].as_str().unwrap(), trace["first"].as_str().unwrap());
    seoul_port::seoul::city::set_source_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../public"));
    let railway = Railway::open().unwrap();
    let index = railway.line(route).unwrap().stops.iter().position(|s| s.name == first).unwrap();
    let pick = Pick { key: route.into(), index, dir: 1., booking: None, vehicle: "312025".into() };
    let prefs = Preferences { quality: Quality::High, time: "12:00".into(), ..Preferences::default() };
    let mut game = railway.depart(&pick, Mode::Drive, prefs.clone(), 1_797_562_800_000., None).unwrap();
    let mut stage = Stage::default();
    let mut world = RailWorld::open(&game.sim, &railway.network, Game::first_view(Mode::Drive), 16. / 9., &mut stage).unwrap();
    let mut now = 0.;
    let mut failed = false;
    let n = |v: &Value| v.as_f64().unwrap();
    for trip in trace["stations"].as_array().unwrap() {
        game.sim.position = n(&trip["position"]);
        world.view.mode = View::Cab;
        world.switch_to(&game.sim, View::Free, &mut stage);
        let mut settle = |world: &mut RailWorld, sim: &_| {
            for _ in 0..2 {
                now += 16.;
                world.render(sim, &prefs, now, 0., true, &mut stage);
            }
            assert!(world.surrounded(), "주변이 다 지어지지 않았습니다");
        };
        settle(&mut world, &game.sim);
        let mut marks = trip["marks"].as_array().unwrap().iter().peekable();
        let (mut worst, mut said) = (0f64, vec![]);
        let steps = trip["steps"].as_array().unwrap();
        for (i, s) in steps.iter().enumerate() {
            while let Some(m) = marks.next_if(|m| n(&m[0]) as usize == i) {
                if m[1] == "put" {
                    let (to, p) = (&m[2], |v: &Value| v3(n(&v["x"]), n(&v["y"]), n(&v["z"])));
                    let way = to["way"].as_array().map(|w| [p(&w[0]), p(&w[1]), p(&w[2])]);
                    world.arrive(Arrival { feet: p(to), yaw: n(&to["yaw"]), d: n(&to["d"]), way });
                    settle(&mut world, &game.sim);
                } else {
                    said.push(m[1].as_str().unwrap());
                }
            }
            if i % 10 == 0 || !world.surrounded() {
                settle(&mut world, &game.sim);
            }
            let person = &mut world.view.flight.person;
            (person.yaw, person.pitch) = (n(&s[0]), n(&s[1]));
            let bits = n(&s[2]) as u32;
            let [forward, back, left, right, up, down, fast, crouch] = std::array::from_fn(|k| bits >> k & 1 == 1);
            world.step_flight(&game.sim, 1. / 60., Controls { forward, back, left, right, up, down, fast, crouch });
            let person = &world.view.flight.person;
            let (ours, web) = (v3(person.eye.x, person.feet, person.eye.z), v3(n(&s[3]), n(&s[4]), n(&s[5])));
            let apart = (ours - web).length();
            worst = worst.max(apart);
            let states = [person.flying, person.grounded] == [n(&s[6]) != 0., n(&s[7]) != 0.];
            if apart > NEAR || !states {
                failed = true;
                println!("{route} {} {i}/{}걸음: {apart:.2e} m, 웹 {web:?} {}, 앱 {ours:?} {:?}", trip["name"], steps.len(), s, [person.flying, person.grounded]);
                break;
            }
        }
        said.extend(marks.filter_map(|m| m[1].as_str()));
        println!("{route} {} {}걸음, 가장 큰 차이 {worst:.1e} m, {}", trip["name"], steps.len(), said.join(" "));
    }
    std::process::exit(i32::from(failed));
}
