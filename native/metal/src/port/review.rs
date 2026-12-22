//! Edge cases across modules: missing ground, cell and clock borders,
//! negative times, both directions. Cases: scripts/port/cases/review.
use crate::geom::*;
use crate::material::Surfaces;
use crate::oracle::{self, Value};
use crate::scene::adaptive::ResolutionPolicy;
use crate::scene::buffer_stop::{buffer_site, buffer_stop};
use crate::scene::buffer_stop_model::end_of_track;
use crate::scene::bus_routes::{get_bus_route, nearby_bus_stops};
use crate::scene::flight::{Flight, FlightMode};
use crate::scene::geometry::Batch;
use crate::scene::person::{Controls, Terrain};
use crate::scene::solids::Shell;
use crate::scene::materials::{LightMode, lighting_mode};
use crate::scene::riverbus_route::river_sailings;
use crate::scene::riverside::SeoulWater;
use crate::scene::road_junction::marking_range;
use crate::scene::road_network::{Cell, Road, RoadMap, RoadNetwork};
use crate::scene::road_survey::survey;
use crate::seoul::cover::{Cover, tile_key};
use crate::seoul::environment::{Preferences, environmental_start, kst_minutes, valid_time};
use crate::train::fleet::{get_train_spec, line_two_reverse, metro_car, rear_number};
use crate::js;
use std::collections::BTreeMap;
use std::io::Read;
use std::sync::Arc;

fn file(name: &str) -> Vec<u8> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../public/data/");
    let packed = std::fs::read(format!("{path}{name}")).unwrap();
    let mut out = vec![];
    flate2::read::MultiGzDecoder::new(&packed[..]).read_to_end(&mut out).unwrap();
    out
}
struct Patchy;
impl Terrain for Patchy {
    fn ground(&self, x: f64, z: f64) -> f64 {
        if ((x / 97.).floor() + (z / 83.).floor()) % 7. == 0. {
            f64::NAN
        } else {
            40. * js::sin(x * 0.01) + 30. * js::cos(z * 0.013)
        }
    }
    fn open(&self, x: f64, z: f64) -> bool {
        (x / 60.).floor() % 3. == 0. && (z / 50.).floor() % 2. == 0.
    }
    fn ready(&self, _: f64, _: f64, _: f64) -> bool {
        true
    }
    fn stamp(&self) -> u64 {
        0
    }
    fn shells(&self, _: f64, _: f64, _: f64, _: &mut dyn FnMut(&Shell)) {}
}
fn fly(input: &Value) -> Value {
    let c = oracle::course(input);
    let (mut f, mut out) = (Flight::default(), vec![]);
    let mut at = input["at"].num();
    let mut steps = input["steps"].list().iter().map(Value::nums);
    let mut eye = (Vector3::default(), Quaternion::default());
    for (k, mode) in input["modes"].list().iter().enumerate() {
        let mut mode = match mode.text() {
            "drone" => FlightMode::Drone,
            "free" => FlightMode::Free,
            _ => FlightMode::Glide,
        };
        f.reset(&c, &Patchy, mode, at, (k % 2 == 1).then_some(eye));
        for _ in 0..90 {
            let s = steps.next().unwrap();
            at = s[1];
            f.look(mode, s[2], s[3]);
            if s[4] != 0. {
                f.zoom(s[4]);
            }
            let [forward, back, left, right, up, down, fast, crouch] = std::array::from_fn(|i| s[5 + i] != 0.);
            let held = Controls { forward, back, left, right, up, down, fast, crouch };
            mode = f.advance(&c, &Patchy, mode, s[0], held);
            f.update(&c, &Patchy, mode, at);
            let (p, q, g) = (f.position, f.rotation(mode), &f.person);
            eye = (p, q);
            out.extend([p.x, p.y, p.z, f.distance, f.sky as u8 as f64, g.speed(), if mode == FlightMode::Drone { 0. } else { g.height(&Patchy) }, g.stuck]);
            out.extend([g.grounded as u8 as f64, g.flying as u8 as f64]);
            out.extend([q.x, q.y, q.z, q.w]);
        }
    }
    Value::F64(out)
}
fn water(input: &Value) -> Value {
    let c = oracle::course(input);
    let w = SeoulWater::decode(&file("seoul-han-water.bin")).unwrap();
    let mut out = vec![];
    for p in input["points"].nums().chunks_exact(2) {
        let (x, z) = (p[0], p[1]);
        out.extend([w.han_shore(x, z), w.han_water(x, z) as u8 as f64, w.tidal_shore(x, z), w.river_surface(x, z)]);
        out.extend([w.river_bed(&c, x, z, 23.7), w.tidal_grove(x, z, 3.) as u8 as f64]);
    }
    Value::F64(out)
}
fn hash(bytes: &[u8]) -> Value {
    (bytes.iter().fold(0x811c9dc5u32, |a, b| (a ^ *b as u32).wrapping_mul(0x01000193)) as f64).into()
}
fn sums(c: &Cover) -> Value {
    Value::Object(c.keys().map(|k| (format!("{},{}", k.0, k.1), hash(&c.tile(k).unwrap()[..]))).collect())
}
/// A row of `seoul-streets.bin`, whose columns scripts/seoul/roads.py lists.
fn road(row: &[serde_json::Value]) -> Road {
    let n = |i: usize| row.get(i).and_then(|v| v.as_f64()).unwrap_or(0.);
    let s = |i: usize| row.get(i).and_then(|v| v.as_str()).filter(|s| !s.is_empty()).map(Into::into);
    Road {
        x: n(0), z: n(1), u: n(2), v: n(3), width: n(4), bridge: n(5) != 0., forward: n(6), back: n(7), freeway: n(8) != 0.,
        chained: row.len() > 9, salt: n(9), chain: n(10), crossing: n(11), begin: n(12), end: n(13), lift: [n(14), n(15)],
        start: n(16), stop: n(17), centre: n(18), speed: n(19), turns: n(20), bus_lane: n(21), name: s(22), english: s(23),
        divided: n(24) != 0., ..Road::default()
    }
}
fn roads() -> BTreeMap<Cell, Vec<Road>> {
    let (cells, _): (BTreeMap<String, Vec<Vec<serde_json::Value>>>, serde::de::IgnoredAny) =
        serde_json::from_slice(&file("seoul-streets.bin")).unwrap();
    cells.iter().map(|(k, rows)| (tile_key(k).unwrap(), rows.iter().map(|r| road(r)).collect())).collect()
}
fn surveyed() -> Value {
    let mut out = vec![];
    for ((i, j), rows) in roads() {
        for (n, r) in rows.iter().enumerate() {
            if let Some(r) = survey(r) {
                let row = [r.x, r.z, r.u, r.v, r.width, r.forward, r.back, r.chain, r.crossing, r.start, r.stop, r.centre, r.bus_lane];
                out.push((format!("{i},{j}/{n}"), Value::F64(row.to_vec())));
            }
        }
    }
    Value::Object(out)
}
fn junctions(web: &Value) -> Value {
    let net = RoadNetwork::new(RoadMap::new(roads()).into()).finish();
    let of = |key: &str| {
        let ids = net.cell(tile_key(key).unwrap());
        Value::F64(ids.map(|id| marking_range(&net, &net[id])).flat_map(|r| [r.from, r.to]).collect())
    };
    Value::Object(web.entries().iter().map(|(k, _)| (k.clone(), of(k))).collect())
}
fn boats(input: &Value) -> Value {
    let one = |t: f64| -> Value {
        let row = |s: crate::scene::riverbus_route::Sailing| {
            [s.line as f64, s.trip as f64, s.section as f64, s.x, s.z, s.heading, s.speed, s.boarding, s.at.map_or(-1., |a| a as f64)]
        };
        let mut list = vec![];
        river_sailings(t, &mut list);
        list.into_iter().map(row).collect::<Vec<_>>().into()
    };
    input["clocks"].nums().into_iter().map(one).collect::<Vec<_>>().into()
}
fn buses(input: &Value) -> Value {
    let mut routes = vec![];
    for p in input["points"].nums().chunks_exact(3) {
        for blue in [true, false] {
            routes.push(get_bus_route(p[0], p[1], blue, p[2]).unwrap_or(""));
        }
    }
    let near = [[0., 0., 240.], [250., 250., 0.], [-250., 500., 500.], [100., 100., -1.], [0., 0., 2001.], [f64::NAN, 0., 5.]];
    let near = near.map(|[x, z, r]| nearby_bus_stops(x, z, r).into_iter().map(|s| &s.id).collect::<Vec<_>>());
    Value::object([("routes", routes.into()), ("near", Value::List(near.into_iter().map(|l| Value::List(l.into_iter().map(Into::into).collect())).collect()))])
}
fn clocks(input: &Value) -> Value {
    let times = input["times"].nums();
    let light = |t: f64| match lighting_mode(None, t) {
        LightMode::Day => "day",
        LightMode::Dusk => "dusk",
        LightMode::Night => "night",
    };
    let start = |s: &Value| {
        let light = match s[1].text() {
            "day" => Some(LightMode::Day),
            "dusk" => Some(LightMode::Dusk),
            "night" => Some(LightMode::Night),
            _ => None,
        };
        let p = Preferences { time: s[0].text().into(), light, ..Preferences::default() };
        environmental_start(&p, 77.25, s[2].num(), s[3].some().map(Value::num))
    };
    Value::object([
        ("light", times.iter().map(|t| light(*t)).collect::<Vec<_>>().into()),
        ("clock", times.iter().map(|t| kst_minutes(*t)).collect::<Vec<_>>().into()),
        ("start", input["starts"].list().iter().map(start).collect::<Vec<_>>().into()),
        ("valid", ["00:00", "29:00", "20:60", " 1:00", "12:30\n"].map(valid_time).into()),
    ])
}
fn trains(input: &Value) -> Value {
    let mut specs = vec![];
    for code in input["codes"].list() {
        for v in input["vehicles"].list() {
            let s = get_train_spec(code.text(), v.some().map(Value::text));
            let name = format!("{}/{}", code.text(), v.some().map_or("null", Value::text));
            let cars = (0..s.count as usize).map(|i| metro_car(&s, i as f64)).collect::<Vec<_>>();
            let spec = Value::object([
                ("code", (&s.code).into()), ("series", (&s.series).into()), ("number", (&s.number).into()), ("count", s.count.into()),
                ("length", s.length.into()), ("width", s.width.into()), ("height", s.height.into()), ("floor", s.floor.into()),
                ("gauge", s.gauge.into()), ("wire", s.wire.into()), ("doors", Value::F64(s.doors.clone())), ("doorWidth", s.door_width.into()),
                ("body", s.body.into()), ("band", s.band.into()), ("accent", s.accent.into()), ("seat", s.seat.into()), ("back", s.back.into()),
                ("deck", s.deck.into()), ("grip", s.grip.into()), ("rear", rear_number(&s).into()), ("cars", cars.into()),
            ]);
            specs.push((name, spec));
        }
    }
    let mut reverse = vec![];
    for code in ["K2", "K2S", "K2D"] {
        for calls in input["calls"].list() {
            let calls: Vec<&str> = calls.list().iter().map(Value::text).collect();
            reverse.extend(["성수", "신도림", "까치산"].map(|to| line_two_reverse(code, &calls, to)));
        }
    }
    Value::object([("spec", Value::Object(specs)), ("reverse", reverse.into())])
}
fn policy(input: &Value) -> Value {
    let mut p = ResolutionPolicy::new();
    let mut out = vec![];
    for (i, t) in input["times"].nums().into_iter().enumerate() {
        out.extend([p.sample(t) as u8 as f64, p.scale]);
        if i == 6000 {
            p.reset();
        }
    }
    Value::F64(out)
}
fn steady(input: &Value) -> Value {
    let mut p = ResolutionPolicy::new();
    let resets = input["resets"].list().iter().map(|v| v.num() as usize).collect::<Vec<_>>();
    let mut out = vec![];
    for (i, t) in input["times"].nums().into_iter().enumerate() {
        if resets.contains(&i) {
            p.reset();
        }
        out.extend([p.sample(t) as u8 as f64, p.scale]);
    }
    Value::F64(out)
}
fn end(input: &Value) -> Value {
    let mut c = oracle::course(input);
    let own = c.half_train;
    let at = |h: f64| {
        Arc::get_mut(&mut c).unwrap().half_train = h;
        let site = buffer_site(&c);
        Value::List(vec![buffer_stop(&c).into(), site.map(|s| s.face).into(), site.map(|s| s.dir).into()])
    };
    let at: Vec<Value> = input["halves"].nums().into_iter().map(at).collect();
    Arc::get_mut(&mut c).unwrap().half_train = own;
    let kit = Surfaces::open();
    let b = Batch::new(&c, &kit, "");
    if let Some(site) = buffer_site(&c) {
        end_of_track(&b, site, 4.2);
    }
    Value::object([("at", at.into()), ("model", oracle::model(&b.finish(), &kit))])
}

#[test]
fn edges_equal_the_web() {
    let keys = oracle::web("review/edges");
    oracle::check("review/edges", |case, input| match case {
        "cover" => {
            let source = Cover::decode(&file("seoul-cover.bin")).unwrap();
            let r = SeoulWater::decode(&file("seoul-han-water.bin")).unwrap().river_cover(&source);
            Value::object([("out", sums(&r.cover)), ("shore", sums(&r.shore)), ("source", sums(&source))])
        }
        "survey" => surveyed(),
        "junctions" => junctions(&keys["junctions"]["output"]),
        "boats" => boats(input),
        "buses" => buses(input),
        "clocks" => clocks(input),
        "trains" => trains(input),
        "policy" => policy(input),
        "steady" => steady(input),
        _ if case.starts_with("end ") => end(input),
        _ if case.starts_with("fly") => fly(input),
        _ => water(input),
    });
}
