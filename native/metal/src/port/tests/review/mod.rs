//! 선로 모듈을 모든 노선과 방향에서 웹의 결과와 비트 단위로 비교한다.
//! 자료는 `scripts/port/review/track.mjs`가 만들고 폴더를 `PORT_REVIEW_DIR`로 준다.
//! 자료가 있어야 하므로 평소에는 건너뛴 시험(ignored)으로 센다.
//! `PORT_REVIEW_DIR=<폴더> cargo test -p seoul-port --test 'review_*' -- --ignored`
pub mod shapes;
use seoul_port::course::{Course, HanCrossing, Track, TrackStop, Tracks};
use seoul_port::lines::{Line, Stop};
use seoul_port::seoul::seongsu::Roads;
use seoul_port::seoul::track_spacing::RunningSection;
use seoul_port::train::fleet::TrainSpec;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;

pub fn folder() -> PathBuf {
    std::env::var_os("PORT_REVIEW_DIR").expect("PORT_REVIEW_DIR=<track.mjs가 만든 폴더>").into()
}
pub fn read(dir: &std::path::Path, name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(dir.join(name).with_extension("json")).unwrap()).unwrap()
}
/// `-0`, `NaN`, `Infinity`는 `#`을 붙인 글자로 적혀 있다.
pub fn num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.strip_prefix('#').map(|s| s.replace("Infinity", "inf").parse().unwrap()),
        Value::Bool(b) => Some(*b as u8 as f64),
        _ => None,
    }
}
pub fn text(v: &Value) -> String {
    v.as_str().unwrap_or_default().into()
}
pub fn some_text(v: &Value) -> Option<String> {
    v.as_str().map(String::from)
}
pub fn list<T>(v: &Value, f: impl Fn(&Value) -> T) -> Vec<T> {
    v.as_array().map_or(vec![], |l| l.iter().map(f).collect())
}
pub fn nums<const N: usize>(v: &Value) -> [f64; N] {
    std::array::from_fn(|i| num(&v[i]).unwrap())
}
/// 2호선과 성수 지선의 네 방향.
fn seongsu() -> [Arc<Course>; 4] {
    let all = read(&folder(), "seongsu");
    std::array::from_fn(|i| course(&all[i]))
}
pub fn course(v: &Value) -> Arc<Course> {
    let (l, t) = (&v["line"], &v["track"]);
    let n = |v: &Value| num(v).unwrap_or_default();
    let s = &l["train"];
    let train = TrainSpec {
        code: text(&s["code"]),
        series: text(&s["series"]),
        count: n(&s["count"]),
        length: n(&s["length"]),
        width: n(&s["width"]),
        height: n(&s["height"]),
        floor: n(&s["floor"]),
        gauge: n(&s["gauge"]),
        wire: n(&s["wire"]),
        doors: list(&s["doors"], n),
        ..TrainSpec::default()
    };
    let line = Line {
        code: text(&l["code"]),
        name: text(&l["name"]),
        max: n(&l["max"]),
        accel: n(&l["accel"]),
        brake: n(&l["brake"]),
        train,
        home: n(&l["home"]) as usize,
        stops: list(&l["stops"], |s| Stop {
            name: text(&s["name"]),
            en: text(&s["en"]),
            code: text(&s["code"]),
            d: n(&s["d"]),
            x: n(&s["x"]),
            y: n(&s["y"]),
            ..Stop::default()
        }),
        path: list(&l["path"], nums),
        length: n(&l["length"]),
        ..Line::default()
    };
    let track = Track {
        sections: t["sections"].is_array().then(|| {
            list(&t["sections"], |s| RunningSection { metres: n(&s["metres"]), single: s["single"].is_array().then(|| nums(&s["single"])) })
        }),
        han: t["han"].is_object().then(|| {
            let h = &t["han"];
            HanCrossing { north: n(&h["north"]), south: n(&h["south"]), yongsan: n(&h["yongsan"]), noryangjin: n(&h["noryangjin"]), road: text(&h["road"]) }
        }),
        service: None,
        lane: None,
        trunks: vec![],
        others: None,
        fork: None,
        guests: vec![],
        rise: None,
        beside_run: None,
        spread: None,
        facing: None,
        opposite: num(&t["opposite"]),
        change_at: num(&t["changeAt"]),
        surface: list(&t["surface"], |leg| list(leg, nums)),
        path: list(&t["path"], nums),
        stops: list(&t["stops"], |s| TrackStop {
            d: n(&s["d"]),
            i: n(&s["i"]) as usize,
            side: n(&s["side"]),
            src: n(&s["src"]),
            span: num(&s["span"]),
            platform_length: num(&s["platformLength"]),
            width: num(&s["width"]),
            level: some_text(&s["level"]),
            layout: some_text(&s["layout"]),
            platform: some_text(&s["platform"]),
            siding: some_text(&s["siding"]),
            isle: None,
            parallel: s["parallel"].as_bool().unwrap_or(false),
            reach: s["reach"].is_array().then(|| nums(&s["reach"])),
            absent: s["absent"].as_bool().unwrap_or(false),
            ground: num(&s["ground"]),
            rail_z: num(&s["railZ"]),
            platform_depth: num(&s["platformDepth"]),
            elevation_source: some_text(&s["elevationSource"]),
            edge: None,
        }),
        rails: t["rails"].is_object().then(|| seoul_port::seoul::rail_map::Rails {
            from: n(&t["rails"]["from"]),
            to: n(&t["rails"]["to"]),
            level: list(&t["rails"]["level"], nums),
        }),
        zones: list(&t["zones"], nums),
        profile: list(&t["profile"], nums),
        seongsu: matches!(line.code.as_str(), "K2" | "K2S").then(|| Roads::new(seongsu)),
        water: t["water"].is_array().then(|| list(&t["water"], nums)),
        ground: t["ground"].is_array().then(|| list(&t["ground"], nums)),
    };
    let (dir, code, track) = (n(&v["dir"]), line.code.clone(), Arc::new(track));
    let tracks = Tracks::from([(code, [track.clone(), track])]);
    Arc::new(Course::new(&Arc::new(line), dir, &tracks))
}

#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    N(f64),
    S(String),
}
impl From<f64> for Cell {
    fn from(v: f64) -> Self {
        Cell::N(v)
    }
}
impl From<bool> for Cell {
    fn from(v: bool) -> Self {
        Cell::N(v as u8 as f64)
    }
}
impl From<&str> for Cell {
    fn from(v: &str) -> Self {
        Cell::S(v.into())
    }
}
/// 한 노선의 결과를 순서대로 편 값.
pub fn flat(v: &Value, out: &mut Vec<Cell>) {
    match v {
        Value::Array(l) => l.iter().for_each(|v| flat(v, out)),
        Value::Object(o) => o.values().for_each(|v| flat(v, out)),
        Value::String(s) if !s.starts_with('#') => out.push(Cell::S(s.clone())),
        v => out.push(Cell::N(num(v).unwrap_or(f64::NAN))),
    }
}
pub fn same(a: &Cell, b: &Cell) -> bool {
    match (a, b) {
        (Cell::N(a), Cell::N(b)) => a.to_bits() == b.to_bits() || a.is_nan() && b.is_nan(),
        _ => a == b,
    }
}
/// 웹과 일부러 달라진 자료와 노선. 광명역 구내를 지도에서 새로 만들어 금천구청~광명의
/// 선로 간격, 노반, 터널 안쪽이 웹과 다르다(docs/web-port-list.md).
const AHEAD: [(&str, &str); 5] = [
    ("way", "K1G"),
    ("shapes-tunnel", "K1G"),
    ("shapes-track", "K1G"),
    ("shapes-land", "K1G"),
    ("shapes-edges", "K1G"),
];
/// 목록에 적은 노선의 다른 값은 빼고 센다. 적어 둔 노선이 웹과 같으면 목록이 낡은 것이다.
pub fn set_aside(name: &str, bad: &mut Vec<String>) {
    for (_, line) in AHEAD.iter().filter(|(n, _)| *n == name) {
        let before = bad.len();
        bad.retain(|b| b.trim_end().split([' ', ':']).next().unwrap().trim_end_matches(['+', '-']) != *line);
        println!("{name}: {line}은 웹보다 앞섬, 다른 곳 {}개", before - bad.len());
        if before == bad.len() {
            bad.push(format!("{line}: 앞선 목록에 있으나 웹과 같음"));
        }
    }
}
/// `port`의 값은 자료의 열과 같은 순서여야 한다. 객체의 열은 이름순이다.
pub fn compare(name: &str, port: impl Fn(&Arc<Course>, &Value) -> Vec<Cell>) {
    let dir = folder();
    let (courses, web) = (read(&dir, "courses"), read(&dir, name));
    let (mut total, mut bad) = (0, vec![]);
    for v in courses.as_array().unwrap() {
        let id = v["id"].as_str().unwrap();
        let c = course(v);
        let mut want = vec![];
        flat(&web[id], &mut want);
        let got = port(&c, &web[id]);
        total += want.len();
        let wrong: Vec<usize> = (0..want.len().min(got.len())).filter(|i| !same(&want[*i], &got[*i])).collect();
        if want.len() != got.len() || !wrong.is_empty() {
            let first = wrong.first().map(|i| format!("#{i} 웹 {:?} 이식 {:?}", want[*i], got[*i]));
            bad.push(format!("{id}: 웹 {}개 이식 {}개, 다른 값 {}개 {}", want.len(), got.len(), wrong.len(), first.unwrap_or_default()));
        }
    }
    assert!(total > 0, "{name}: 비교한 값이 없음");
    set_aside(name, &mut bad);
    println!("{name}: 값 {total}개, 다른 노선 {}개", bad.len());
    assert!(bad.is_empty(), "{name}\n{}", bad.join("\n"));
}
pub fn rows(v: &Value) -> impl Iterator<Item = f64> + '_ {
    v.as_array().unwrap().iter().map(|r| num(&r[0]).unwrap())
}
pub fn cells<const N: usize>(list: [f64; N]) -> impl Iterator<Item = Cell> {
    list.into_iter().map(Cell::N)
}

