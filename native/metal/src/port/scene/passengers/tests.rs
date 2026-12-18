//! Comparison with the web by `scripts/port/cases/passengers.mjs`.
use super::super::boarding::*;
use super::super::platform_access::{PlatformExit, set_platform_exits};
use super::*;
use crate::course::{Course, HanCrossing, Track, TrackStop};
use crate::lines::{Line, Stop};
use crate::seoul::track_spacing::RunningSection;
use crate::train::fleet::TrainSpec;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

/// The recorded rows.
fn rows(name: &str) -> Vec<Value> {
    let dir = std::env::var_os("PORT_ORACLE").expect("PORT_ORACLE names the folder of recordings");
    let path = std::path::Path::new(&dir).join(format!("passengers.{name}.json"));
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("{v} is not a number"))
}
fn nums(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(num).collect()
}
fn list(v: &Value) -> &[Value] {
    v.as_array().unwrap()
}
fn id(v: &Value) -> usize {
    v.as_u64().unwrap() as usize
}
/// Same numbers; only the sign of a zero may differ.
fn same(what: &str, got: impl IntoIterator<Item = f64>, web: &Value) {
    let (got, web): (Vec<f64>, _) = (got.into_iter().collect(), nums(web));
    assert_eq!(got.len(), web.len(), "{what}: length");
    let bad: Vec<usize> = (0..got.len()).filter(|i| got[*i] != web[*i]).collect();
    if let Some(i) = bad.first() {
        panic!("{what}: {} of {} differ, first at {i}: {} for {}", bad.len(), got.len(), got[*i], web[*i]);
    }
}
fn flat<'a>(list: impl IntoIterator<Item = &'a [f32; 3]>) -> Vec<f64> {
    list.into_iter().flatten().map(|v| *v as f64).collect()
}

#[test]
#[ignore = "needs the recordings of the web in PORT_ORACLE"]
fn models_are_the_same() {
    for row in rows("models") {
        let g = commuter(id(&row["id"]), row["sitting"] == true);
        let at = |part: &str| format!("{} {} {part}", row["id"], row["sitting"]);
        same(&at("index"), g.indices.iter().map(|i| *i as f64), &row["index"]);
        same(&at("position"), flat(g.vertices.iter().map(|v| &v.position)), &row["position"]);
        same(&at("normal"), flat(g.vertices.iter().map(|v| &v.normal)), &row["normal"]);
        same(&at("color"), flat(g.vertices.iter().map(|v| &v.color)), &row["color"]);
        assert_eq!(g.morphs.len(), list(&row["morph"]).len());
        for (k, morph) in g.morphs.iter().enumerate() {
            same(&at("morph"), flat(morph), &row["morph"][k]);
        }
        let s = g.sphere.unwrap();
        same(&at("sphere"), [s.center.x, s.center.y, s.center.z, s.radius], &row["sphere"]);
    }
}

fn exit(v: &Value) -> PlatformExit {
    let [d, x, y, end_d, end_x, end_y, width, steps] = nums(v).try_into().unwrap();
    PlatformExit { d, x, y, end_d, end_x, end_y, width, steps }
}
#[test]
#[ignore = "needs the recordings of the web in PORT_ORACLE"]
fn walks_to_the_exits_are_the_same() {
    for (n, row) in rows("exits").iter().enumerate() {
        let exits: Vec<_> = list(&row["list"]).iter().map(exit).collect();
        let (d, who) = (num(&row["d"]), id(&row["id"]));
        let x = (if n % 2 == 1 { -1. } else { 1. }) * platform_lane(&exits, num(&row["edge"]), who);
        assert_eq!(x, num(&row["x"]), "{n}");
        for (k, web) in list(&row["poses"]).iter().enumerate() {
            let pose = exit_walk(&exits, d, x, who, (k * k) as f64 * 0.21 - 0.1);
            assert_eq!(pose.is_none(), web.is_null(), "{n}/{k}");
            if let Some(p) = pose {
                same(&format!("{n}/{k}"), [p.d, p.x, p.y, p.yaw, p.stride, p.lift], web);
            }
        }
    }
}
#[test]
#[ignore = "needs the recordings of the web in PORT_ORACLE"]
fn terminal_queues_are_the_same() {
    for (n, row) in rows("queues").iter().enumerate() {
        let seats: Vec<_> = list(&row["seats"])
            .iter()
            .map(|s| SeatedRider { rider: Rider { id: id(&s[0]), height: num(&s[1]) }, side: num(&s[2]), z: num(&s[3]) })
            .collect();
        let queue = terminal_queue(&seats, &nums(&row["doors"]));
        assert_eq!(queue.len(), list(&row["queue"]).len());
        for (q, web) in queue.iter().zip(list(&row["queue"])) {
            let who = q.rider.rider.id as f64;
            same(
                &format!("queue {n}"),
                [who, q.rider.z, q.door as f64, q.rise, q.aisle, q.walk, q.at_door, q.start, q.pace],
                web,
            );
        }
    }
}

fn phase(v: &Value) -> Phase {
    match v.as_str().unwrap() {
        "open" => Phase::Open,
        "closing" => Phase::Closing,
        "closed" => Phase::Closed,
        "driving" => Phase::Driving,
        "end" => Phase::End,
        _ => Phase::Stopped,
    }
}
fn person(r: Option<Rider>) -> Value {
    r.map_or(Value::Null, |r| serde_json::json!([r.id, r.height]))
}
fn equal(what: &str, got: Value, web: &Value) {
    match (&got, web) {
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{what}: {got} for {web}");
            a.iter().zip(b).for_each(|(a, b)| equal(what, a.clone(), b));
        }
        (Value::Number(a), Value::Number(b)) => assert_eq!(a.as_f64(), b.as_f64(), "{what}"),
        _ => assert_eq!(got, *web, "{what}"),
    }
}
#[test]
#[ignore = "needs the recordings of the web in PORT_ORACLE"]
fn exchanges_at_the_doors_are_the_same() {
    for (n, row) in rows("doors").iter().enumerate() {
        let stations = list(&row["stations"])
            .iter()
            .map(|s| TrackStop { i: id(&s[0]), d: num(&s[1]), ..TrackStop::default() })
            .collect::<Vec<_>>();
        let platform = |k: usize| {
            let transfers = (row["stations"][k][2] == true).then(|| vec!["x".to_owned()]);
            let stop = Stop { transfers, ..Stop::default() };
            crate::course::Platform { track: stations[k].clone(), stop, index: k, edge: 1.7, half: 99., outside: false }
        };
        let platforms = [platform(0), platform(1), platform(2)];
        let mut flow = Boarding::default();
        for (k, step) in list(&row["steps"]).iter().enumerate() {
            let at = |name: &str| num(&step[name]);
            let s = Doorway {
                elapsed: at("elapsed"),
                stage: at("stage"),
                phase: phase(&step["phase"]),
                doors: at("doors"),
                speed: at("speed"),
                position: at("position"),
                current: id(&step["current"]),
                last: 2,
            };
            let st = &platforms[id(&step["at"])];
            let revision = flow.update(&s, st, id(&step["count"]), at("density"), at("end"));
            let what = format!("exchange {n}/{k}");
            assert_eq!(revision as f64, at("revision"), "{what}");
            let state = flow.doors.iter().map(|d| {
                let people = [person(d.entering), person(d.waiting)];
                serde_json::json!([person(d.aboard), d.leaving, people[0], people[1], d.lane, d.delay, d.out, d.into])
            });
            equal(&what, state.collect(), &step["state"]);
            let walkers = flow.walkers.iter().map(|w| {
                serde_json::json!([w.rider.id, w.rider.height, w.station, w.offset, w.door, w.start])
            });
            equal(&what, walkers.collect(), &step["walkers"]);
        }
    }
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().into()
}
fn course(v: &Value) -> Course {
    let t = &v["train"];
    let train = TrainSpec {
        code: text(&t["code"]),
        number: text(&t["number"]),
        count: num(&t["count"]),
        length: num(&t["length"]),
        width: num(&t["width"]),
        floor: num(&t["floor"]),
        gauge: num(&t["gauge"]),
        doors: nums(&t["doors"]),
        door_width: num(&t["doorWidth"]),
        ..TrainSpec::default()
    };
    let stops = list(&v["names"]).iter().map(|s| Stop {
        name: text(&s["name"]),
        code: text(&s["code"]),
        d: num(&s["d"]),
        transfers: s["transfers"].as_array().map(|t| t.iter().map(text).collect()),
        ..Stop::default()
    });
    let line = Line { code: text(&v["code"]), max: num(&v["max"]), train, stops: stops.collect(), ..Line::default() };
    let triples = |v: &Value| list(v).iter().map(|p| nums(p).try_into().unwrap()).collect();
    let sections = v["sections"].as_array().map(|s| {
        s.iter()
            .map(|s| RunningSection {
                metres: num(&s["metres"]),
                single: s["single"].as_array().map(|r| [num(&r[0]), num(&r[1])]),
            })
            .collect()
    });
    let track = Track {
        sections,
        opposite: v["opposite"].as_f64(),
        change_at: v["changeAt"].as_f64(),
        han: v["road"].as_str().map(|r| HanCrossing { road: r.into(), ..HanCrossing::default() }),
        path: triples(&v["path"]),
        zones: triples(&v["zones"]),
        profile: triples(&v["profile"]),
        stops: list(&v["stops"])
            .iter()
            .map(|s| TrackStop {
                d: num(&s["d"]),
                i: id(&s["i"]),
                side: num(&s["side"]),
                span: s["span"].as_f64(),
                platform_length: s["platformLength"].as_f64(),
                ..TrackStop::default()
            })
            .collect(),
        ..Track::default()
    };
    let (code, dir, track) = (line.code.clone(), num(&v["dir"]), Arc::new(track));
    Course::new(&Arc::new(line), dir, &HashMap::from([(code, [track.clone(), track])]))
}

#[test]
#[ignore = "needs the recordings of the web in PORT_ORACLE"]
fn riders_are_in_the_same_places() {
    for row in rows("stops") {
        let c = course(&row["course"]);
        let st = &c.stations[id(&row["station"])];
        let exits: Vec<_> = list(&row["exits"]).iter().map(exit).collect();
        if !exits.is_empty() {
            set_platform_exits(&c, st, exits);
        }
        let spec = &c.line.train;
        let car = id(&row["car"]);
        let mut people = Passengers::default();
        for (k, f) in list(&row["frames"]).iter().enumerate() {
            let at = |name: &str| num(&f[name]);
            let cars: Vec<Carriage> = list(&f["worlds"])
                .iter()
                .map(|w| {
                    let w = nums(w);
                    Carriage { world: Matrix4 { elements: w[..16].try_into().unwrap() }, yaw: w[16] }
                })
                .collect();
            let coaches =
                Coaches { cars: &cars, doors: &spec.doors, width: spec.width, floor: spec.floor, length: spec.length };
            let motion = Motion {
                doorway: Doorway {
                    elapsed: at("elapsed"),
                    stage: at("stage"),
                    phase: phase(&f["phase"]),
                    doors: at("doors"),
                    speed: at("speed"),
                    position: at("position"),
                    current: id(&f["current"]),
                    last: c.stations.len() - 1,
                },
                target: id(&f["target"]),
                course: &c,
                clock: at("clock"),
            };
            let eye = nums(&f["eye"]);
            people.update(&coaches, &motion, car, v3(eye[0], eye[1], eye[2]), f["enabled"] == true, at("unloading"));
            let got: Vec<&Group> = people.groups().collect();
            let what = format!("{} {} frame {k}", row["key"], row["course"]["dir"]);
            let key = |g: &Group| g.outfit + [0, 10, 24][g.place as usize];
            let keys: Vec<usize> = got.iter().map(|g| key(g)).collect();
            let web: Vec<usize> = list(&f["groups"]).iter().map(|g| id(&g["id"])).collect();
            assert_eq!(keys, web, "{what}");
            for (g, web) in got.iter().zip(list(&f["groups"])) {
                let matrices = g.instances.iter().flat_map(|i| i.matrix().elements);
                same(&format!("{what} group {} matrix", key(g)), matrices, &web["matrix"]);
                same(&format!("{what} group {} weights", key(g)), g.weights.iter().map(|w| *w as f64), &web["weights"]);
            }
        }
    }
}

/// Timings, with `--nocapture`.
#[test]
#[ignore = "measures time"]
fn speed() {
    let start = std::time::Instant::now();
    let models: Vec<_> = (0..20).map(|i| commuter(i % 10, i >= 10)).collect();
    let vertices: usize = models.iter().map(|g| g.vertices.len()).sum();
    println!("20 models, {vertices} vertices: {:?}", start.elapsed());
}
