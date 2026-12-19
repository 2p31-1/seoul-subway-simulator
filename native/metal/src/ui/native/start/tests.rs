//! Start screen and sheets against the pictures and boxes which
//! scripts/start-reference.mjs saved from Chromium.
//!
//!     START_REFERENCE=<folder> cargo test -p seoul-ui -- --ignored --nocapture start
//!
//! START_STATES narrows the states, START_OUTPUT receives pictures.
use super::{map::Map, *};
use crate::{
    act::Toggle,
    core::{Hands, check, paint::Painter},
    sheet::{
        self, Row, Search, Settings, Sheet, Table, chart_size,
        diagram::{self, Call, Run},
    },
};
use serde::Deserialize;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> T {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).unwrap()
}
fn public() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../../public")
}
#[derive(Deserialize)]
struct Place {
    zoom: f64,
    x: f64,
    y: f64,
}
#[derive(Deserialize)]
struct Chosen {
    label: String,
    summary: String,
    kind: String,
}
#[derive(Deserialize)]
struct Train {
    time: String,
    kind: String,
    local: bool,
    text: String,
    number: String,
}
#[derive(Deserialize)]
struct Trains {
    title: String,
    kind: String,
    time: String,
    active: usize,
    rows: Vec<Train>,
}
#[derive(Deserialize)]
struct Scenery {
    light: String,
    time: String,
    quality: String,
    volume: f32,
    weather: usize,
    on: Vec<String>,
}
#[derive(Deserialize)]
struct Case {
    size: [f32; 3],
    #[serde(default)]
    touch: bool,
    #[serde(default)]
    insets: [f32; 4],
    route: String,
    stop: usize,
    way: i8,
    car: usize,
    time: String,
    #[serde(default)]
    typing: bool,
    /// The browser scrolls to a field which takes the keyboard.
    #[serde(default)]
    aside: f32,
    fixed: bool,
    clock: String,
    booked: Option<Chosen>,
    sheet: Option<String>,
    query: String,
    table: Option<Trains>,
    settings: Option<Scenery>,
    map: Place,
    art: String,
    boxes: Value,
}
#[derive(Deserialize)]
struct RawCall {
    stop: usize,
    arrive: f64,
    depart: f64,
    other: Option<String>,
}
#[derive(Deserialize)]
struct RawRun {
    number: String,
    kind: String,
    corridor: String,
    way: i8,
    calls: Vec<RawCall>,
}
fn runs(file: &Path, code: &str) -> Vec<Run> {
    let all: Vec<RawRun> = read(file);
    all.into_iter()
        .filter(|r| r.corridor == code)
        .map(|r| Run {
            number: r.number,
            kind: r.kind,
            corridor: r.corridor,
            way: r.way,
            calls: r.calls.into_iter().map(|c| Call { stop: c.stop, arrive: c.arrive, depart: c.depart, other: c.other }).collect(),
        })
        .collect()
}
fn toggle(id: &str) -> Toggle {
    match id {
        "terrain" => Toggle::Terrain,
        "roads" => Toggle::Roads,
        "cars" => Toggle::Cars,
        "passengers" => Toggle::Passengers,
        "env-fps" => Toggle::Fps,
        "env-mouseLook" => Toggle::MouseLook,
        "env-assist" => Toggle::Assist,
        "env-lefty" => Toggle::Lefty,
        _ => panic!("{id}"),
    }
}

#[test]
#[ignore = "Chromium 기준 폴더가 필요함"]
fn matches_chromium() {
    let root = PathBuf::from(std::env::var_os("START_REFERENCE").expect("START_REFERENCE 기준 폴더"));
    let catalog = Catalog::new(read(&root.join("catalog.json")));
    let ground: Vec<Vec<Vec<[f64; 2]>>> = read(&public().join("data/seoul-map.json"));
    let trains = runs(&root.join("service-K3-0.json"), "K3");
    let report = check::run(&root, "START", |file| {
        let case: Case = read(file);
        let [width, height, scale] = case.size;
        let route = catalog.find(&case.route).unwrap();
        let pick = Pick { route, stop: case.stop, way: case.way };
        assert_eq!(catalog.choose(route, Some(case.stop), case.way), pick);
        let mut map = Map::new(&catalog, &ground, pick);
        let space = Space { width, height, touch: case.touch, insets: case.insets };
        let image = std::fs::read(public().join("art/seoul").join(&case.art)).unwrap();
        let booked = case.booked.as_ref().map(|b| Booked { label: b.label.clone(), summary: b.summary.clone(), kind: b.kind.clone() });
        assert_eq!(catalog::art(&catalog.routes[route], LINE_ONE_CARS[case.car], booked.as_ref().map(|b| &*b.kind)) + ".webp", case.art);

        let start = std::time::Instant::now();
        let image = Image::decode(&image).map(|i| (i, 1));
        let mut show = Start {
            catalog: &catalog,
            pick,
            car: case.car,
            booked: booked.as_ref(),
            time: &case.time,
            typed: case.typing.then_some(0),
            fixed: case.fixed,
            clock: &case.clock,
            muted: true,
            waiting: false,
            map: None,
            art: image,
            scroll: case.aside,
        };
        let mut hands = Hands::default();
        hands.focus = case.typing.then_some(Act::StartTime);
        // First without the map, whose size follows from the rest.
        let root = BLOCK.width(width).height(height);
        let mut ui = Ui::new(root, &mut hands, scale);
        screen(&mut ui, &show, &space);
        let mut tree = ui.tree;
        tree.place(width, height);
        let ([_, _, w, h], controls) = map_place(&tree).unwrap();
        let (w, h) = (f64::from(w).round(), f64::from(h).round());
        map.resize(w, h, f64::from(scale), &controls);
        map.look([(w / 2. - case.map.x) / case.map.zoom, (h / 2. - case.map.y) / case.map.zoom], case.map.zoom);
        show.map = map.image(&catalog);
        let mut ui = Ui::new(root, &mut hands, scale);
        screen(&mut ui, &show, &space);

        let found = catalog.search(&case.query);
        let on: Vec<Toggle> = case.settings.iter().flat_map(|s| s.on.iter().map(|id| toggle(id))).collect();
        let settings = case.settings.as_ref().map(|s| Settings { light: &s.light, time: &s.time, typed: None, weather: s.weather, on: &on, quality: &s.quality, volume: s.volume, touch: case.touch });
        let table = case.table.as_ref().map(|t| {
            let rows: Vec<Row> = t.rows.iter().map(|r| Row { time: r.time.clone(), kind: r.kind.clone(), local: r.local, text: r.text.clone(), number: r.number.clone() }).collect();
            let seconds = |s: &str| s.split(':').map(|p| p.parse::<f64>().unwrap()).fold(0., |a, b| a * 60. + b);
            let chosen = trains.iter().position(|r| r.number == rows[t.active].number);
            let size = chart_size(&space).map(f64::from);
            let d = diagram::draw(size, &catalog.routes[route], case.stop, case.way, &trains, seconds(&rows[t.active].time), chosen);
            (rows, d.image)
        });
        let table = case.table.as_ref().zip(table.as_ref()).map(|(t, (rows, chart))| {
            let mut title = t.title.split(" · ").skip(1);
            Table {
                station: title.next().unwrap(),
                way: title.next().unwrap(),
                holiday: false,
                kind: &t.kind,
                time: &t.time,
                typed: None,
                other: None,
                chart: Some((chart.clone(), 1)),
                rows,
                active: t.active,
                over: false,
                message: None,
                touch: case.touch,
                scroll: 0.,
            }
        });
        let caret = None;
        let open = match case.sheet.as_deref() {
            Some("search") => Some(Sheet::Search(Search { catalog: &catalog, text: &case.query, caret, focus: false, found: &found, scroll: 0. })),
            Some("settings") => settings.as_ref().map(Sheet::Settings),
            Some("timetable") => table.map(|t| Sheet::Timetable(Box::leak(Box::new(t)))),
            Some(_) => Some(Sheet::Help { touch: case.touch }),
            None => None,
        };
        if let Some(open) = &open {
            sheet::sheet(&mut ui, open, &space, 0.);
        }
        let mut tree = ui.tree;
        tree.place(width, height);
        let built = start.elapsed();
        let mut surface = check::surface(width, height, scale);
        Painter::default().paint(&tree, f64::from(scale), &mut surface);
        check::Shown { texts: check::texts(&tree), boxes: case.boxes, surface, fine: scale > 1., built, drawn: start.elapsed() - built }
    });
    assert_eq!(report.wrong, 0, "글자 위치가 다른 화면 {}개", report.wrong);
    assert!(report.worst < 0.7, "크게 다른 화소 {}%", report.worst);
}

/// Time to draw the map while it is dragged.
#[test]
#[ignore = "시간 측정"]
fn map_cost() {
    let root = PathBuf::from(std::env::var_os("START_REFERENCE").expect("START_REFERENCE 기준 폴더"));
    let catalog = Catalog::new(read(&root.join("catalog.json")));
    let ground: Vec<Vec<Vec<[f64; 2]>>> = read(&public().join("data/seoul-map.json"));
    let pick = catalog.choose(catalog.find("K3").unwrap(), None, 1);
    let mut map = Map::new(&catalog, &ground, pick);
    for (zoom, name) in [(0.049, "가까이"), (0.012, "멀리")] {
        map.resize(1022., 828., 2., &[]);
        map.look([900., 2850.], zoom);
        let mut times: Vec<f64> = (0..40)
            .map(|_| {
                map.pan(7., 3.);
                let start = check::spent();
                map.image(&catalog);
                check::spent() - start
            })
            .collect();
        times.sort_by(f64::total_cmp);
        println!("지도 끌기 {name}: 중앙 {:.2} ms, 최대 {:.2} ms (CPU)", times[20], times[39]);
    }
}
