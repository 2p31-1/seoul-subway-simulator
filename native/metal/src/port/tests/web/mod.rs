//! Reads what scripts/port/operations.mjs recorded from the web.
#![allow(dead_code)]
use seoul_port::{
    course::{HanCrossing, Track, TrackStop},
    lines::{Line, Stop},
    seoul::{changeover::Signal, track_spacing::RunningSection},
    train::fleet::TrainSpec,
};
use serde_json::Value;
use std::path::PathBuf;

pub fn folder() -> Option<PathBuf> {
    let dir = std::env::var_os("PORT_OPERATIONS").map(PathBuf::from);
    if dir.is_none() {
        eprintln!("skipped: PORT_OPERATIONS is not set");
    }
    dir
}
pub fn load(path: PathBuf) -> Value {
    serde_json::from_slice(&std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).unwrap()
}

pub fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| panic!("not a number: {v}"))
}
pub fn maybe(v: &Value) -> Option<f64> {
    v.as_f64()
}
pub fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().into()
}
pub fn word(v: &Value) -> Option<String> {
    v.as_str().map(String::from)
}
pub fn list<T>(v: &Value, f: impl Fn(&Value) -> T) -> Vec<T> {
    v.as_array().map_or(vec![], |a| a.iter().map(f).collect())
}
pub fn index(v: &Value) -> usize {
    num(v) as usize
}
pub fn nums<const N: usize>(v: &Value) -> [f64; N] {
    std::array::from_fn(|i| num(&v[i]))
}
pub fn signal(v: &Value) -> Option<Signal> {
    match v.as_str()? {
        "ATS" => Some(Signal::Ats),
        _ => Some(Signal::Atc),
    }
}
pub fn train(v: &Value) -> TrainSpec {
    TrainSpec {
        code: text(&v["code"]),
        series: text(&v["series"]),
        count: num(&v["count"]),
        length: num(&v["length"]),
        width: num(&v["width"]),
        height: num(&v["height"]),
        gauge: num(&v["gauge"]),
        number: text(&v["number"]),
        ..Default::default()
    }
}
pub fn line(v: &Value) -> Line {
    Line {
        code: text(&v["code"]),
        max: num(&v["max"]),
        accel: num(&v["accel"]),
        brake: num(&v["brake"]),
        train: train(&v["train"]),
        stops: list(&v["stops"], |s| Stop { name: text(&s["name"]), code: text(&s["code"]), d: num(&s["d"]), ..Default::default() }),
        ..Default::default()
    }
}
pub fn track(v: &Value) -> Track {
    let stop = |s: &Value| TrackStop {
        d: num(&s["d"]),
        i: index(&s["i"]),
        side: num(&s["side"]),
        src: num(&s["src"]),
        span: maybe(&s["span"]),
        platform_length: maybe(&s["platformLength"]),
        width: maybe(&s["width"]),
        level: word(&s["level"]),
        layout: word(&s["layout"]),
        platform: word(&s["platform"]),
        siding: word(&s["siding"]),
        parallel: s["parallel"].as_bool().unwrap_or(false),
        ground: maybe(&s["ground"]),
        rail_z: maybe(&s["railZ"]),
        platform_depth: maybe(&s["platformDepth"]),
        elevation_source: word(&s["elevationSource"]),
    };
    let han = |h: &Value| HanCrossing {
        north: num(&h["north"]),
        south: num(&h["south"]),
        yongsan: num(&h["yongsan"]),
        noryangjin: num(&h["noryangjin"]),
        road: text(&h["road"]),
    };
    let section = |s: &Value| RunningSection { metres: num(&s["metres"]), single: s["single"].is_array().then(|| nums(&s["single"])) };
    Track {
        sections: v["sections"].is_array().then(|| list(&v["sections"], section)),
        han: v["han"].is_object().then(|| han(&v["han"])),
        service: None,
        opposite: maybe(&v["opposite"]),
        change_at: maybe(&v["changeAt"]),
        path: list(&v["path"], nums),
        stops: list(&v["stops"], stop),
        zones: list(&v["zones"], nums),
        profile: list(&v["profile"], nums),
        water: v["water"].is_array().then(|| list(&v["water"], nums)),
    }
}
pub fn data(file: &str) -> Vec<u8> {
    std::fs::read(format!("{}/../../../../public/data/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}
/// Bits, not closeness. JSON writes -0 as 0.
#[track_caller]
pub fn same(a: f64, b: &Value, what: &str) {
    assert_eq!((a + 0.).to_bits(), (num(b) + 0.).to_bits(), "{what}: {a} but the web has {b}");
}
