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
use crate::canvas::{ffi::Rect, surface::Surface};
use serde::Deserialize;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> T {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).unwrap()
}
fn public() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../../assets")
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
struct Kept {
    place: String,
    when: String,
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
    #[serde(default)]
    saved: Option<Kept>,
    sheet: Option<String>,
    /// Offset of the sheet.
    #[serde(default)]
    scrolled: f32,
    query: String,
    /// First and last marked character, when the field has the focus.
    #[serde(default)]
    marked: Option<[usize; 2]>,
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
        "env-oldChime" => Toggle::OldChime,
        "env-captions" => Toggle::Captions,
        "env-quietDerail" => Toggle::QuietDerail,
        _ => panic!("{id}"),
    }
}

/// Two lines and a road, far larger than the window.
fn little_map() -> (Catalog, Map) {
    let route = |code: &str, name: &str, down: f64| {
        let stops: Vec<Value> = (0..40)
            .map(|i| serde_json::json!({ "name": format!("{name}{i}"), "en": "", "code": "", "x": f64::from(i) * 900., "y": down + f64::from(i % 5) * 700., "d": 0., "boardable": true }))
            .collect();
        let path: Vec<[f64; 2]> = (0..40).map(|i| [f64::from(i) * 900., down + f64::from(i % 5) * 700.]).collect();
        serde_json::json!({ "code": code, "name": name, "title": name, "color": "#1654ab", "operator": "", "model": "", "cars": 10, "length": 1., "home": 0, "stops": stops, "path": path })
    };
    let catalog = Catalog::new(serde_json::from_value(serde_json::json!([route("K1", "가", 0.), route("K2", "나", 4000.)])).unwrap());
    let road: Vec<[f64; 2]> = (0..200).map(|i| [f64::from(i) * 200., f64::from(i % 7) * 900.]).collect();
    let map = Map::new(&catalog, &[vec![road.clone()], vec![], vec![road], vec![]], Pick { route: 0, stop: 9, way: 1 });
    (catalog, map)
}
fn pixels(image: &Image) -> Vec<u8> {
    let mut s = Surface::new(image.width(), image.height());
    s.image_in(image, Rect { x: 0., y: 0., w: image.width() as f64, h: image.height() as f64 }, 0);
    s.pixels().to_vec()
}
/// Where nothing but the colour below everything is.
fn empty(pixels: &[u8]) -> usize {
    pixels.chunks_exact(4).filter(|p| p[..3] == [0x10, 0x1b, 0x28]).count()
}

/// A hurried map shows an older ground for a moment, and ends with the same
/// picture as one which waits.
#[test]
fn ground_from_the_other_thread() {
    let (catalog, mut hurried) = little_map();
    let (_, mut patient) = little_map();
    patient.patient = true;
    let mut last = 0;
    for step in 0..6 {
        for map in [&mut hurried, &mut patient] {
            match step {
                // The second window is on another display.
                0 => _ = map.resize(400., 300., 1., 1., &[]),
                1 => (0..30).for_each(|_| map.pan(-9., 4.)),
                2 => map.scale_at(1.7, 90., 40.),
                3 => _ = map.resize(460., 333., 1., 1., &[]),
                4 => _ = map.resize(460., 333., 2., 1., &[]),
                _ => map.select(&catalog, Pick { route: 1, stop: 12, way: 1 }, true, None),
            }
            map.image(&catalog);
            map.settle();
        }
        let wanted = pixels(&patient.image(&catalog).unwrap().0);
        let start = std::time::Instant::now();
        while pixels(&hurried.image(&catalog).unwrap().0) != wanted {
            assert!(start.elapsed().as_secs() < 60, "{step}: 그림이 다름");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        // Then it rests.
        let version = hurried.image(&catalog).unwrap().1;
        std::thread::sleep(std::time::Duration::from_millis(30));
        assert_eq!(hurried.image(&catalog).unwrap().1, version, "{step}: 계속 다시 그림");
        assert!(version > last);
        last = version;
    }
}
/// The edge of the ground never comes into sight, however far a drag goes.
#[test]
fn dragging_shows_no_edge() {
    let (catalog, mut map) = little_map();
    map.patient = true;
    map.resize(300., 200., 1., 1., &[]);
    map.look([17000., 2000.], 0.05);
    for _ in 0..40 {
        map.pan(13., 0.);
        let dragged = pixels(&map.image(&catalog).unwrap().0);
        let (_, mut fresh) = little_map();
        fresh.resize(300., 200., 1., 1., &[]);
        fresh.look(map.center(), 0.05);
        assert_eq!(empty(&dragged), empty(&pixels(&fresh.image(&catalog).unwrap().0)));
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
        let space = Space { width, height, touch: case.touch, insets: case.insets, keyboard: 0. };
        let image = std::fs::read(public().join("art/seoul").join(&case.art)).unwrap();
        let booked = case.booked.as_ref().map(|b| Booked { label: b.label.clone(), summary: b.summary.clone(), kind: b.kind.clone() });
        assert_eq!(catalog::art(&catalog.routes[route], LINE_ONE_CARS[case.car], booked.as_ref().map(|b| &*b.kind)) + ".webp", case.art);

        let saved = case.saved.as_ref().map(|s| Saved { place: s.place.clone(), when: s.when.clone() });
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
            saved: saved.as_ref(),
            map: None,
            moving: false,
            art: image,
            scroll: case.aside,
        };
        let mut hands = Hands::default();
        hands.focus = case.typing.then_some(Act::StartTime);
        // First without the map, whose size follows from the rest.
        let whole = BLOCK.width(width).height(height);
        let mut ui = Ui::new(whole, &mut hands, scale);
        ui.tree.grid = if case.touch { 1. } else { scale };
        screen(&mut ui, &show, &space);
        let mut tree = ui.tree;
        tree.place(width, height);
        let ([_, _, w, h], controls) = map_place(&tree).unwrap();
        let (w, h) = (f64::from(w).round(), f64::from(h).round());
        map.resize(w, h, f64::from(scale), f64::from(tree.grid), &controls);
        map.look([(w / 2. - case.map.x) / case.map.zoom, (h / 2. - case.map.y) / case.map.zoom], case.map.zoom);
        show.map = map.image(&catalog);
        hands.seen = 0;
        let mut ui = Ui::new(whole, &mut hands, scale);
        ui.tree.grid = if case.touch { 1. } else { scale };
        screen(&mut ui, &show, &space);

        let found = catalog.search(&case.query);
        let on: Vec<Toggle> = case.settings.iter().flat_map(|s| s.on.iter().map(|id| toggle(id))).collect();
        let settings = case.settings.as_ref().map(|s| Settings { light: &s.light, time: &s.time, typed: None, weather: s.weather, on: &on, quality: &s.quality, volume: s.volume, fall: None, radio: None, lift: 0., touch: case.touch });
        let table = case.table.as_ref().map(|t| {
            let rows: Vec<Row> = t.rows.iter().map(|r| Row { time: r.time.clone(), kind: r.kind.clone(), local: r.local, text: r.text.clone(), number: r.number.clone() }).collect();
            let seconds = |s: &str| s.split(':').map(|p| p.parse::<f64>().unwrap()).fold(0., |a, b| a * 60. + b);
            let chosen = trains.iter().position(|r| r.number == rows[t.active].number);
            let size = chart_size(&space).map(f64::from);
            let d = diagram::draw(size, &catalog.routes[route], case.stop, case.way, &trains, seconds(&rows[t.active].time), chosen, ui.tree.grid);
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
            Some("search") => Some(Sheet::Search(Search { catalog: &catalog, text: &case.query, caret, marked: case.marked.map(|[a, b]| a..b), focus: case.marked.is_some(), found: &found, scroll: 0. })),
            Some("settings") => settings.as_ref().map(Sheet::Settings),
            Some("timetable") => table.map(|t| Sheet::Timetable(Box::leak(Box::new(t)))),
            Some(_) => Some(Sheet::Help { touch: case.touch }),
            None => None,
        };
        if let Some(open) = &open {
            sheet::sheet(&mut ui, open, &space, case.scrolled);
        }
        let mut tree = ui.tree;
        tree.place(width, height);
        let built = start.elapsed();
        let mut surface = check::surface(width, height, scale);
        Painter::default().paint(&tree, f64::from(scale), &mut surface);
        check::Shown { texts: check::texts(&tree), boxes: case.boxes, surface, width, fine: scale > 1. && case.touch, built, drawn: start.elapsed() - built }
    });
    assert_eq!(report.wrong, 0, "글자 위치가 다른 화면 {}개", report.wrong);
    // Phones are compared with lines which the browser rounds differently.
    // In the smallest windows two lines of the timetable are a pixel off.
    let phones = root.join("15-p").is_dir();
    assert!(report.worst < if phones { 0.7 } else { 0.24 }, "크게 다른 화소 {}%", report.worst);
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
        map.resize(1022., 828., 2., 1., &[]);
        map.look([900., 2850.], zoom);
        let mut times: Vec<f64> = (0..40)
            .map(|_| {
                // A frame of the screen.
                std::thread::sleep(std::time::Duration::from_millis(16));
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
