use super::*;
use crate::{
    core::style::Position,
    edit::{Go, Reach},
    report::Kind,
    sheet::diagram::{Call, Run},
    start::catalog::{Route, Stop},
};

fn route(code: &str, name: &str, title: &str, stops: &[&str]) -> Route {
    let stops: Vec<Stop> = stops
        .iter()
        .enumerate()
        .map(|(i, n)| Stop { name: n.to_string(), en: format!("Stop {i}"), code: format!("{}", 100 + i), x: i as f64 * 1000., y: 0., d: i as f64 * 1000., boardable: true })
        .collect();
    Route {
        code: code.into(),
        name: name.into(),
        title: title.into(),
        color: "#1654ab".into(),
        operator: "서울지하철".into(),
        model: "3000호대".into(),
        cars: 10,
        length: 1000. * stops.len() as f64,
        home: 1,
        path: stops.iter().map(|s| [s.x, s.y]).collect(),
        stops,
    }
}
fn interface() -> Interface {
    let catalog = Catalog::new(vec![
        route("K1", "1호선", "연천  ↔  인천", &["연천", "시청", "구로", "인천"]),
        route("K1S", "1호선", "연천 ↔ 신창", &["연천", "시청", "구로", "신창"]),
        route("K2", "2호선", "을지로순환선", &["시청", "강남", "신도림", "시청"]),
        route("K3", "3호선", "대화 ↔ 오금", &["대화", "옥수", "오금"]),
        route("Ka", "인천 1호선", "검단 ↔ 송도", &["검단", "계양", "송도"]),
    ]);
    let window = Window { width: 1200., height: 800., scale: 1. };
    let mut ui = Interface::new(catalog, &[], PathBuf::new(), Prefs::default(), window);
    ui.still(true);
    ui.patient(true);
    ui.frame(0., 43200., None);
    ui
}
/// Middle of a control in the last frame.
fn middle(ui: &Interface, act: Act) -> (f32, f32) {
    let n = ui.tree.nodes.iter().rfind(|n| n.action == Some(act)).unwrap_or_else(|| panic!("{act:?} is not shown"));
    let [x, y, w, h] = n.area();
    (x + w / 2., y + h / 2.)
}
fn click(ui: &mut Interface, act: Act) {
    let (x, y) = middle(ui, act);
    let at = |phase| Event::Point { phase, id: 1, x, y, touch: false };
    assert!(ui.event(at(Phase::Move)));
    assert_eq!(ui.hands.over, Some(act));
    ui.event(at(Phase::Down));
    ui.event(at(Phase::Up));
    frame(ui);
}
fn frame(ui: &mut Interface) {
    let now = ui.now + 16.;
    ui.frame(now, 43200., None);
}
fn shows(ui: &Interface, act: Act) -> bool {
    ui.tree.nodes.iter().any(|n| n.action == Some(act))
}

#[test]
fn paused_train_map_keeps_the_departure_and_uses_one_selection_across_tabs() {
    use crate::train_map::{Tab, data::{Call as Visit, Role, Train}};
    let calls = vec![
        Visit { stop: 0, dep: Some(43160.), ..Default::default() },
        Visit { stop: 1, d: 1000., dep: Some(43220.), pass: true, ..Default::default() },
        Visit { stop: 2, d: 2000., arr: Some(43280.), ..Default::default() },
    ];
    let player = Train { number: "T1".into(), kind: "급행".into(), role: Role::Player, dir: 1, next: Some(1), pos: Some([680., 0.]), d: 680., calls, ..Default::default() };
    let other = Train { number: "T2".into(), role: Role::Ahead, pos: Some([1500., 0.]), d: 1500., ..player.clone() };
    let data = Snapshot { routes: vec![0, 1], trains: vec![player, other], now: 43200., ..Default::default() };
    for (w, h, touch, insets) in [
        (320., 568., true, [20., 0., 0., 0.]), (568., 320., true, [0.; 4]),
        (430., 932., true, [59., 0., 34., 0.]), (932., 430., true, [0., 59., 21., 59.]),
        (744., 1133., true, [24., 0., 20., 0.]), (1440., 900., false, [0.; 4]),
    ] {
        let mut ui = interface();
        ui.resize(Window { width: w, height: h, scale: 2. }, touch, insets);
        ui.trip();
        let before = (ui.pick(), ui.map_look());
        ui.train_map(data.clone());
        frame(&mut ui);
        assert_eq!(ui.sheet_name(), "열차 위치");
        let action = Act::Traffic;
        let tab = |t| action(Traffic::Tab(t));
        for act in [Act::CloseSheet, tab(Tab::Map), tab(Tab::Plan), tab(Tab::Graph), action(Traffic::Language)] {
            let [x, y, width, height] = ui.tree.nodes[ui.place(act).unwrap()].area();
            assert!(x >= insets[3] && x + width <= w - insets[1] + 0.5, "{w}×{h} {act:?} {x} {width}");
            assert!(y >= insets[0] && y + height <= h - insets[2] + 0.5, "{w}×{h} {act:?} {y} {height}");
            assert!(height >= 43.5 && width >= 43.5);
        }
        let (x, y) = middle(&ui, action(Traffic::Canvas));
        assert!(ui.event(Event::Wheel { x, y, dx: 0., dy: -12. }));
        frame(&mut ui);
        click(&mut ui, action(Traffic::List));
        click(&mut ui, action(Traffic::Select(1)));
        let contains = |ui: &Interface, s: &str| ui.all_elements().iter().any(|e| e.label.contains(s));
        assert!(contains(&ui, "T2") && contains(&ui, "▷ 통과"));
        click(&mut ui, action(Traffic::Branch));
        assert!(shows(&ui, action(Traffic::Route(1))));
        ui.event(Event::Key(Key::Escape));
        frame(&mut ui);
        assert!(contains(&ui, "T2") && contains(&ui, "▷ 통과"));
        click(&mut ui, action(Traffic::Branch));
        click(&mut ui, action(Traffic::Route(1)));
        assert!(contains(&ui, "비교할 운행 계획이 없습니다"));
        click(&mut ui, action(Traffic::Kinds));
        assert!(contains(&ui, "T2") && contains(&ui, "▷ 통과"));
        click(&mut ui, action(Traffic::Stops));
        assert!(!contains(&ui, "▷ 통과"));
        click(&mut ui, action(Traffic::Language));
        click(&mut ui, tab(Tab::Graph));
        assert!(contains(&ui, "T2") && contains(&ui, "Train graph"));
        click(&mut ui, action(Traffic::Day));
        click(&mut ui, action(Traffic::Mine));
        assert!(contains(&ui, "T1"));
        ui.event(Event::Key(Key::Escape));
        assert!(!ui.takes_keys());
        assert_eq!(ui.ring, Some(Act::TrainMap));
        assert_eq!((ui.pick(), ui.map_look()), before);
        assert!(ui.booking.is_none());
        assert!(!ui.requests.iter().any(|r| matches!(r, Request::Depart { .. } | Request::Return | Request::Tap(Act::Resume))));
    }
}

#[test]
fn train_map_long_heading_leaves_space_for_the_plan_in_both_languages() {
    use crate::train_map::{Tab, data::{Call as Visit, Role, Train}};
    let long_name = "인천공항2터미널";
    for (width, height, safe) in [(320., 568., [20., 0., 0., 0.]), (568., 320., [0.; 4])] {
        let mut ui = interface();
        ui.resize(Window { width, height, scale: 2. }, true, safe);
        ui.trip();
        let t = Train {
            role: Role::Player, number: "K123456".into(), kind: "특급".into(), dest: long_name.into(),
            calls: vec![Visit { stop: 1, arr: Some(86_540.), dep: Some(86_570.), ..Default::default() }],
            ..Default::default()
        };
        ui.train_map(Snapshot {
            routes: vec![0, 1], trains: vec![t], now: 86_420., timetable_missing: true,
            partial_history: true, ..Default::default()
        });
        frame(&mut ui);
        assert!(ui.elements().iter().any(|e| e.kind == "image" && e.label.contains("열차 위치 지도")));
        click(&mut ui, Act::Traffic(Traffic::Tab(Tab::Plan)));
        for en in [false, true] {
            if en { click(&mut ui, Act::Traffic(Traffic::Language)); }
            let all = ui.elements();
            let find = |s: &str| all.iter().find(|e| e.label.contains(s)).unwrap_or_else(|| panic!("{s} {all:#?}")).rect;
            let [_, top, _, h] = find("K123456");
            let [_, note, _, n] = find(if en { "Only part" } else { "주행 기록은 일부" });
            let [_, list, _, space] = ui.tree.nodes[ui.place(Act::Traffic(Traffic::Rows)).unwrap()].area();
            assert!(top + h <= note + 0.5 && note + n <= list + 0.5, "{width} {en}");
            assert!(space > 44. && list + space <= height + 0.5, "{width} {en} {list} {space}");
            assert!(all.iter().any(|e| e.label.contains(if en { "Line timetable" } else { "전체 시간표" })));
        }
    }
}

#[test]
fn train_map_graph_selection_opens_the_plan_for_the_tapped_train() {
    use crate::train_map::{Tab, data::{Call as Visit, Role, Train}};
    let mut ui = interface();
    ui.trip();
    // A dwell at half the route distance crosses the centre of the chart.
    let calls = vec![Visit { stop: 2, d: 2000., arr: Some(42_600.), dep: Some(43_800.), ..Default::default() }];
    let player = Train { role: Role::Player, number: "T1".into(), ..Default::default() };
    let service = Train { number: "T2".into(), dir: 1, calls, ..Default::default() };
    ui.train_map(Snapshot { routes: vec![0], trains: vec![player, service], now: 43_200., ..Default::default() });
    frame(&mut ui);
    click(&mut ui, Act::Traffic(Traffic::Tab(Tab::Graph)));
    click(&mut ui, Act::Traffic(Traffic::Canvas));
    assert!(shows(&ui, Act::Traffic(Traffic::Stops)));
    assert!(ui.all_elements().iter().any(|e| e.label.contains("T2")));
}

#[test]
fn a_trip_is_chosen_and_started() {
    let mut ui = interface();
    let (x, y) = middle(&ui, Act::Group(0));
    assert!(x > 0. && y > 72.);
    click(&mut ui, Act::Group(3));
    assert_eq!(ui.pick, Pick { route: 3, stop: 1, way: 1 });
    click(&mut ui, Act::Way(-1));
    click(&mut ui, Act::Choose(Choice::Station));
    assert!(ui.takes_keys());
    click(&mut ui, Act::Option(0));
    // Trains turn at the terminus.
    assert_eq!(ui.pick, Pick { route: 3, stop: 0, way: 1 });
    assert!(!shows(&ui, Act::Option(0)));
    click(&mut ui, Act::Drive);
    let Some(Request::Depart { ride: false, pick, booking: None, .. }) = ui.requests.pop() else { panic!() };
    assert_eq!(pick, ui.pick);
}

#[test]
fn routes_of_a_line_keep_the_station() {
    let mut ui = interface();
    click(&mut ui, Act::Choose(Choice::Station));
    click(&mut ui, Act::Option(2));
    click(&mut ui, Act::Choose(Choice::Route));
    ui.event(Event::Key(Key::Down));
    ui.event(Event::Key(Key::Enter));
    frame(&mut ui);
    assert_eq!(ui.pick, Pick { route: 1, stop: 2, way: 1 });
    click(&mut ui, Act::Choose(Choice::Region));
    click(&mut ui, Act::Option(1));
    assert_eq!(ui.pick.route, 4);
    assert_eq!(ui.catalog.routes[0].title, "연천 ↔ 인천");
}

#[test]
fn stations_are_found_while_a_syllable_is_composed() {
    let mut ui = interface();
    click(&mut ui, Act::Find);
    let typing = ui.typing().unwrap();
    assert!(typing.kind == TypingKind::Query && typing.value.is_empty() && typing.rect[2] > 300.);
    for s in ["ㅇ", "오", "옥"] {
        assert!(ui.event(Event::Compose(s.into())));
    }
    frame(&mut ui);
    let Some(Open::Search { found, .. }) = &ui.open else { panic!() };
    assert_eq!(found, &[(3, 1)]);
    click(&mut ui, Act::Result(0));
    assert_eq!(ui.pick, Pick { route: 3, stop: 1, way: 1 });
    assert!(ui.open.is_none() && !ui.event(Event::Text("a".into())));
}

#[test]
fn text_is_marked_with_the_pointer_and_the_keyboard() {
    let mut ui = interface();
    click(&mut ui, Act::Find);
    ui.event(Event::Text("서울역 133".into()));
    frame(&mut ui);
    let [left, top, _, h] = ui.typing().unwrap().rect;
    let point = |ui: &mut Interface, phase, x| {
        ui.event(Event::Point { phase, id: 1, x: left + x, y: top + h / 2., touch: false });
    };
    // A drag from before the first letter over all of them.
    point(&mut ui, Phase::Down, 1.);
    point(&mut ui, Phase::Move, 300.);
    point(&mut ui, Phase::Up, 300.);
    assert_eq!(ui.marked().as_deref(), Some("서울역 133"));
    // With the shift key a click moves the end of what is marked.
    for (shift, x) in [(false, 300.), (true, 1.)] {
        ui.now += 1000.;
        ui.shift(shift);
        point(&mut ui, Phase::Down, x);
        point(&mut ui, Phase::Up, x);
        assert_eq!(ui.marked().is_some(), shift);
    }
    assert_eq!(ui.marked().as_deref(), Some("서울역 133"));
    ui.shift(false);
    frame(&mut ui);
    // Two quick clicks at the right edge of a letter choose its word.
    let end = (0..200).find(|&x| {
        ui.now += 1000.;
        for phase in [Phase::Down, Phase::Up] {
            point(&mut ui, phase, x as f32);
        }
        ui.event(Event::Edit(Edit::Go(true, Reach::End, Go::Extend)));
        ui.marked().as_deref() == Some("서울역")
    });
    let end = end.unwrap() as f32;
    ui.now += 1000.;
    for _ in 0..2 {
        ui.now += 100.;
        for phase in [Phase::Down, Phase::Up] {
            point(&mut ui, phase, end);
        }
    }
    assert_eq!(ui.marked().as_deref(), Some("서울역"));
    ui.event(Event::Edit(Edit::Cut));
    assert_eq!((ui.query().as_str(), ui.marked()), (" 133", None));
    ui.event(Event::Edit(Edit::All));
    ui.event(Event::Text("강남".into()));
    assert_eq!(ui.query(), "강남");
    ui.event(Event::Key(Key::Escape));
    assert_eq!(ui.marked(), None);
}

#[test]
fn times_settings_and_volume() {
    let mut ui = interface();
    click(&mut ui, Act::StartLive);
    assert_eq!(ui.prefs.time, "12:00");
    click(&mut ui, Act::StartTime);
    ui.event(Event::Text("0930".into()));
    assert!(ui.prefs.time.ends_with("30"), "{}", ui.prefs.time);
    ui.event(Event::Key(Key::Enter));
    click(&mut ui, Act::StartLive);
    assert_eq!(ui.prefs.time, "");
    click(&mut ui, Act::Settings);
    click(&mut ui, Act::Weather(3));
    click(&mut ui, Act::Toggle(Toggle::Roads));
    assert!(ui.prefs.weather == "snow" && !ui.prefs.roads);
    let n = ui.tree.nodes.iter().find(|n| n.action == Some(Act::Slide(Bar::Volume))).unwrap();
    let [x, y, w, h] = n.area();
    for (phase, x) in [(Phase::Down, x + w / 2.), (Phase::Move, x + w + 50.), (Phase::Up, x + w + 50.)] {
        ui.event(Event::Point { phase, id: 1, x, y: y + h / 2., touch: false });
    }
    assert_eq!(ui.prefs.volume, 1.);
    ui.event(Event::Key(Key::Escape));
    assert!(ui.open.is_none());
    assert!(ui.requests.iter().all(|r| matches!(r, Request::Prefs | Request::StartTime)));
}
use crate::act::{Bar, Toggle};

#[test]
fn a_train_is_booked() {
    let mut ui = interface();
    click(&mut ui, Act::Group(3));
    click(&mut ui, Act::Timetable);
    let Some(Request::Trains { pick, holiday: false }) = ui.requests.pop() else { panic!() };
    let run = |n: u32| {
        let t = 25200. + 600. * f64::from(n);
        let call = |stop, arrive, depart| Call { stop, arrive, depart, other: None };
        Run {
            number: format!("30{n:02}"),
            kind: if n % 2 == 0 { "일반" } else { "급행" }.into(),
            corridor: "K3".into(),
            way: 1,
            calls: vec![call(0, 0., t), call(1, t + 100., t + 130.), call(2, t + 260., 0.)],
            round: false,
        }
    };
    let day = Day { runs: Arc::new((0..30).map(run).collect()), departures: (0..30).map(|i| (i, 1)).collect() };
    ui.timetable(pick, false, Some(Arc::new(day)));
    ui.set_time(Act::TrainTime, "07:00".into());
    frame(&mut ui);
    // The Tab key goes through all trains, also those which are not drawn.
    // Without an hour they are listed from the start of the day.
    ui.focus_on(Act::TrainTime, [0.; 2], false);
    ui.event(Event::Key(Key::Right));
    ui.event(Event::Key(Key::Delete));
    let Some(Open::Trains(t)) = &ui.open else { panic!() };
    assert_eq!((&*t.time, t.active), ("오전 --:00", 0));
    ui.event(Event::Text("7".into()));
    let Some(Open::Trains(t)) = &ui.open else { panic!() };
    assert_eq!(&*t.time, "07:00");
    frame(&mut ui);
    (ui.focus, ui.ring, ui.from) = (None, Some(Act::CloseSheet), None);
    let mut tab = |key, act| {
        ui.event(Event::Key(key));
        frame(&mut ui);
        frame(&mut ui);
        assert_eq!(ui.ring, Some(act));
        let place = |act| ui.tree.nodes[ui.place(act).unwrap()].area();
        if let Act::Train(_) = act {
            let ([_, y, _, h], [_, top, _, seen]) = (place(act), place(Act::Trains));
            assert!(y > top - 1. && y + h < top + seen + 1., "{act:?} is not seen");
        }
    };
    tab(Key::BackTab, Act::Train(29));
    tab(Key::BackTab, Act::Train(28));
    tab(Key::Tab, Act::Train(29));
    tab(Key::Tab, Act::CloseSheet);
    for i in (0..30).rev() {
        tab(Key::BackTab, Act::Train(i));
    }
    tab(Key::BackTab, Act::Free);
    tab(Key::Tab, Act::Train(0));
    for i in 1..30 {
        tab(Key::Tab, Act::Train(i));
    }
    click(&mut ui, Act::Choose(Choice::Kind));
    // No train is overtaken.
    let closed = ui.list.as_ref().unwrap().closed.clone();
    assert_eq!(closed, [false, false, false, true]);
    click(&mut ui, Act::Option(2));
    let Some(Open::Trains(t)) = &ui.open else { panic!() };
    assert_eq!((t.rows.len(), &*t.rows[0].number), (15, "3001"));
    // Pointing at a train moves the diagram, the wheel moves the list.
    let (x, y) = middle(&ui, Act::Train(2));
    ui.event(Event::Point { phase: Phase::Move, id: 1, x, y, touch: false });
    frame(&mut ui);
    assert_eq!(ui.marked_train(), Some((2, 27600.)));
    // Another one which gets the keyboard stays while the pointer rests, or
    // moves within its own train.
    ui.go_to_row(1);
    ui.event(Event::Point { phase: Phase::Move, id: 1, x: x + 1., y, touch: false });
    frame(&mut ui);
    assert_eq!(ui.marked_train(), Some((1, 26400.)));
    // The list anew begins with its first train, also under a pointer which
    // rests.
    ui.set_time(Act::TrainTime, "08:00".into());
    frame(&mut ui);
    assert_eq!(ui.marked_train().map(|m| m.0), Some(0));
    ui.set_time(Act::TrainTime, "07:00".into());
    frame(&mut ui);
    ui.event(Event::Wheel { x, y, dx: 0., dy: 60. });
    frame(&mut ui);
    // The next train came under the pointer.
    assert_eq!(ui.marked_train(), Some((3, 28800.)));
    assert!((ui.scrolls[&Act::Trains] - 60.).abs() < 0.1);
    click(&mut ui, Act::Train(2));
    let b = ui.booking.as_ref().unwrap().describe(&ui.catalog, 3);
    assert_eq!((&*b.label, &*b.summary), ("07:52:10 · 3005 급행 · 오금행", "1개 구간 · 07:54:20 도착 예정"));
    assert!(!shows(&ui, Act::StartTime));
    // The station which is chosen already keeps the train.
    ui.offer(Choice::Station);
    let at = ui.list.as_ref().unwrap().at;
    ui.pick_from_list(at);
    assert!(ui.booked());
    frame(&mut ui);
    click(&mut ui, Act::Ride);
    assert!(matches!(&ui.requests[..], [.., Request::Depart { ride: true, booking: Some(_), .. }]));
}

#[test]
fn the_map_moves_and_picks_stations() {
    let mut ui = interface();
    let [l, t, w, h] = ui.place;
    let (x, y) = (l + w / 2., t + h / 2.);
    let before = ui.map.center();
    for (phase, x) in [(Phase::Down, x), (Phase::Move, x + 80.), (Phase::Up, x + 80.)] {
        ui.event(Event::Point { phase, id: 1, x, y, touch: false });
    }
    let moved = before[0] - ui.map.center()[0];
    assert!((moved - 80. / ui.map.zoom()).abs() < 1., "{moved}");
    ui.event(Event::Wheel { x, y, dx: 0., dy: -100. });
    frame(&mut ui);
    let hit = *ui.map.hits().iter().find(|h| h.route != ui.pick.route || h.stop != ui.pick.stop).unwrap();
    let at = (l + hit.x as f32, t + hit.y as f32);
    for phase in [Phase::Down, Phase::Up] {
        ui.event(Event::Point { phase, id: 1, x: at.0, y: at.1, touch: false });
    }
    assert_eq!((ui.pick.route, ui.pick.stop), (hit.route, hit.stop));
    // Two fingers zoom and never pick.
    let (pick, zoom) = (ui.pick, ui.map.zoom());
    let mut finger = |phase, id, x| ui.event(Event::Point { phase, id, x, y, touch: true });
    finger(Phase::Down, 1, x - 50.);
    finger(Phase::Down, 2, x + 50.);
    finger(Phase::Move, 2, x + 150.);
    finger(Phase::Up, 1, x - 50.);
    finger(Phase::Up, 2, x + 150.);
    assert!((ui.map.zoom() / zoom - 2.).abs() < 1e-6 && ui.pick == pick);
}

#[test]
fn only_changes_are_sent() {
    let mut ui = interface();
    frame(&mut ui);
    assert!(ui.frame(100., 43200., None).is_empty());
    let patches = ui.frame(116., 43201., None);
    let [patch] = &patches[..] else { panic!("only the clock has changed") };
    let [l, t, r, b] = patch.rect;
    assert!((r - l) * (b - t) < 200 * 40, "{:?}", patch.rect);
    assert_eq!(patch.pixels.len(), ((r - l) * (b - t) * 4) as usize);
}

#[test]
fn assistive_technology_sees_names_and_states() {
    let mut ui = interface();
    click(&mut ui, Act::Group(3));
    let all = ui.elements();
    let find = |label: &str| all.iter().find(|e| e.label == label).unwrap_or_else(|| panic!("{label}: {all:?}"));
    assert!(find("3호선").on && !find("2호선").on);
    assert_eq!((find("출발역").value.as_str(), find("출발역").kind), ("101　옥수", "select"));
    assert_eq!(find("자유 운행 출발 시각").kind, "time");
    assert_eq!(find("설정").kind, "button");
    assert!(all.iter().all(|e| !e.label.is_empty()), "{all:?}");
    let mut ids: Vec<u32> = all.iter().filter(|e| e.kind != "text").map(|e| e.id).collect();
    let n = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), n);
    // A sheet covers the rest.
    let settings = find("설정").id;
    ui.activate(settings);
    frame(&mut ui);
    let all = ui.elements();
    assert!(all.iter().all(|e| e.id != settings));
    let roads = all.iter().find(|e| e.label == "도로").unwrap();
    assert!(roads.on && roads.kind == "toggle");
    ui.activate(roads.id);
    assert!(!ui.prefs.roads);
    assert_eq!(all.iter().find(|e| e.kind == "range").unwrap().value, "74%");
}

#[test]
fn a_thrown_list_slows_down() {
    let mut ui = interface();
    let window = Window { width: 393., height: 600., scale: 1. };
    ui.resize(window, true, [0.; 4]);
    click(&mut ui, Act::Help);
    let mut at = |phase, y: f32| {
        ui.event(Event::Point { phase, id: 1, x: 200., y, touch: true });
        frame(&mut ui);
    };
    at(Phase::Down, 500.);
    for i in 1..=10 {
        at(Phase::Move, 500. - 20. * i as f32);
    }
    at(Phase::Up, 300.);
    let offset = |ui: &Interface| ui.scrolls[&Act::Sheet];
    let first = offset(&ui);
    let mut last = first;
    let mut steps = Vec::new();
    while ui.pan.is_some() {
        frame(&mut ui);
        steps.push(offset(&ui) - last);
        last = offset(&ui);
    }
    assert!(first > 100. && last > first + 200., "{first} {last}");
    // To whole pixels.
    assert!(steps.windows(2).all(|s| s[1] <= s[0] + 1.01), "{steps:?}");
}

#[test]
fn a_list_gives_at_its_end_and_a_touch_only_stops_it() {
    let mut ui = interface();
    ui.resize(Window { width: 393., height: 600., scale: 1. }, true, [0.; 4]);
    click(&mut ui, Act::Help);
    let at = |ui: &mut Interface, phase, x: f32, y: f32| {
        ui.event(Event::Point { phase, id: 1, x, y, touch: true });
        frame(ui);
    };
    let over = |ui: &Interface| ui.tree.nodes.iter().map(|n| n.over).sum::<f32>();
    let head = |ui: &Interface| ui.tree.nodes.iter().find(|n| n.action == Some(Act::CloseSheet)).unwrap().area();
    let before = head(&ui);
    at(&mut ui, Phase::Down, 200., 200.);
    for i in 1..=10 {
        at(&mut ui, Phase::Move, 200., 200. + 10. * i as f32);
    }
    assert!((-50. ..-25.).contains(&over(&ui)) && ui.scrolled() == [0.], "{}", over(&ui));
    // The title scrolls, too.
    assert_eq!(head(&ui)[1], before[1] - over(&ui));
    for _ in 0..10 {
        at(&mut ui, Phase::Move, 200., 300.);
    }
    at(&mut ui, Phase::Up, 200., 300.);
    for _ in 0..80 {
        frame(&mut ui);
    }
    assert!(over(&ui) == 0. && ui.pan.is_none());
    // Its bar stays for a second.
    let bar = |ui: &Interface| ui.tree.nodes.iter().any(|n| n.style.size[0] == crate::core::style::Px(3.) && n.style.z == 100);
    assert!(bar(&ui));
    for _ in 0..100 {
        frame(&mut ui);
    }
    assert!(!bar(&ui) && ui.bar.is_none());
    // Across is no way to move it.
    at(&mut ui, Phase::Down, 100., 400.);
    for i in 1..=10 {
        at(&mut ui, Phase::Move, 100. + 10. * i as f32, 400. - 4. * i as f32);
    }
    at(&mut ui, Phase::Up, 200., 360.);
    assert!(ui.pan.is_none() && ui.scrolled() == [0.]);
    // Thrown, then stopped: the touch presses nothing under it.
    let throw = |ui: &mut Interface| {
        at(ui, Phase::Down, 200., 500.);
        for i in 1..=10 {
            at(ui, Phase::Move, 200., 500. - 20. * i as f32);
        }
        at(ui, Phase::Up, 200., 300.);
    };
    throw(&mut ui);
    frame(&mut ui);
    assert!(ui.pan.is_some());
    at(&mut ui, Phase::Down, 200., 400.);
    assert!(ui.held[0].far && ui.hands.held.is_none());
    let stopped = ui.scrolled();
    at(&mut ui, Phase::Up, 200., 400.);
    frame(&mut ui);
    assert!(ui.pan.is_none() && ui.scrolled() == stopped);
    // A key takes it from the finger.
    throw(&mut ui);
    ui.event(Event::Key(Key::Home));
    frame(&mut ui);
    frame(&mut ui);
    assert!(ui.pan.is_none() && ui.scrolled() == [0.], "{:?}", ui.scrolled());
}

#[test]
fn the_keyboard_reaches_every_control() {
    let mut ui = interface();
    ui.event(Event::Key(Key::Tab));
    assert_eq!(ui.ring, Some(Act::Sound));
    ui.event(Event::Key(Key::Tab));
    frame(&mut ui);
    assert!(ui.tree.nodes.iter().any(|n| n.action == Some(Act::Settings) && n.style.outline.is_some()));
    ui.event(Event::Key(Key::Enter));
    frame(&mut ui);
    assert!(shows(&ui, Act::Weather(0)));
    // Round the sheet once, with three stops in the field of the time.
    let n = ui.reachable().len() + 2;
    let mut typed = 0;
    for _ in 0..n {
        ui.event(Event::Key(Key::Tab));
        typed += usize::from(ui.focus.is_some());
        frame(&mut ui);
    }
    assert_eq!(typed, 3);
    ui.event(Event::Key(Key::Escape));
    frame(&mut ui);
    assert!(ui.open.is_none() && ui.ring == Some(Act::Settings));
    // Controls below the edge of the panel come into sight.
    ui.resize(Window { width: 1000., height: 600., scale: 1. }, false, [0.; 4]);
    frame(&mut ui);
    let seen = |ui: &Interface| ui.elements().iter().any(|e| e.label.starts_with("시간표"));
    assert!(!seen(&ui));
    while ui.ring != Some(Act::Timetable) {
        ui.event(Event::Key(Key::Tab));
    }
    frame(&mut ui);
    // Above the buttons which stay at the lower end.
    assert!(seen(&ui));
    let area = |act| ui.tree.nodes[ui.place(act).unwrap()].area();
    let ([_, y, _, h], [_, foot, _, _]) = (area(Act::Timetable), area(Act::Foot));
    assert!(y + h <= foot + 1., "{y} {h} {foot}");
}

#[test]
fn a_resting_pointer_explains_the_control() {
    let mut ui = interface();
    let (x, y) = middle(&ui, Act::Fit);
    ui.event(Event::Point { phase: Phase::Move, id: 1, x, y, touch: false });
    let explains = |ui: &Interface| ui.elements().iter().any(|e| e.kind == "text" && e.label == "선택 노선 전체 보기");
    frame(&mut ui);
    assert!(!explains(&ui));
    let now = ui.now + 800.;
    ui.frame(now, 43200., None);
    assert!(explains(&ui));
    ui.event(Event::Leave);
    frame(&mut ui);
    assert!(!explains(&ui));
}

#[test]
fn repairs_give_the_same_picture_as_a_new_one() {
    let mut ui = interface();
    let same = |ui: &mut Interface, what: &str| {
        let mut new = Surface::new(ui.surface.width, ui.surface.height);
        Painter::default().paint(&ui.tree, 1., &mut new);
        let wide = ui.surface.width * 4;
        let pairs = new.pixels().iter().zip(ui.surface.pixels()).enumerate();
        let far: Vec<_> = pairs.filter(|(_, (a, b))| a.abs_diff(**b) > 2).map(|(i, (a, b))| (i % wide / 4, i / wide, *a, *b)).collect();
        assert!(far.is_empty(), "{what}: {} {:?} {:?}", far.len(), &far[..far.len().min(6)], far.last());
    };
    same(&mut ui, "start");
    // Frosted panels lie over what changes, and contain what changes.
    click(&mut ui, Act::Settings);
    same(&mut ui, "settings");
    click(&mut ui, Act::Weather(2));
    same(&mut ui, "weather");
    let now = ui.now + 16.;
    ui.frame(now, 45296., None);
    same(&mut ui, "clock below the sheet");
    click(&mut ui, Act::Choose(Choice::Quality));
    same(&mut ui, "list");
    ui.event(Event::Key(Key::Escape));
    frame(&mut ui);
    ui.event(Event::Key(Key::Escape));
    frame(&mut ui);
    same(&mut ui, "closed");
    ui.toast("알림", 100.);
    frame(&mut ui);
    same(&mut ui, "toast");
    let now = ui.now + 200.;
    ui.frame(now, 45296., None);
    same(&mut ui, "toast gone");
}

/// A button takes the colours of a new state within 0.16 s, like
/// `transition` in the style sheet, and again from where it is.
#[test]
fn buttons_change_their_state_softly() {
    let mut ui = interface();
    ui.still(false);
    frame(&mut ui);
    let look = |ui: &Interface, act: Act| ui.tree.nodes.iter().rfind(|n| n.action == Some(act)).unwrap().style.background;
    let (on, off) = (look(&ui, Act::Way(1)), look(&ui, Act::Way(-1)));
    assert_ne!(on, off);
    ui.event(Event::Key(Key::Tab));
    while ui.ring != Some(Act::Way(-1)) {
        ui.event(Event::Key(Key::Tab));
    }
    ui.event(Event::Key(Key::Enter));
    let mut steps = Vec::new();
    for _ in 0..12 {
        frame(&mut ui);
        steps.push(look(&ui, Act::Way(-1)).0[0]);
    }
    assert!(steps[0] == off.0[0] || (steps[0] - off.0[0]).abs() < 0.05, "{steps:?}");
    assert!(steps[4] != off.0[0] && steps[4] != on.0[0], "{steps:?}");
    assert_eq!(look(&ui, Act::Way(-1)), on);
    assert_eq!(look(&ui, Act::Way(1)), off);
}

fn key(ui: &mut Interface, key: Key) -> bool {
    let used = ui.event(Event::Key(key));
    frame(ui);
    used
}
/// The control with the keyboard, and whether that is shown.
fn has(ui: &Interface) -> Option<(Act, bool)> {
    ui.ring.map(|act| (act, !ui.unseen))
}

/// As Chrome does it, see scripts/parity/keys.mjs.
#[test]
fn the_keyboard_comes_back_from_a_sheet() {
    let mut ui = interface();
    click(&mut ui, Act::Help);
    assert_eq!(has(&ui), Some((Act::CloseSheet, false)));
    key(&mut ui, Key::Escape);
    assert_eq!(has(&ui), Some((Act::Help, true)));
    key(&mut ui, Key::BackTab);
    assert_eq!(has(&ui), Some((Act::Settings, true)));
    key(&mut ui, Key::Enter);
    assert_eq!(has(&ui), Some((Act::CloseSheet, true)));
    key(&mut ui, Key::Enter);
    assert!(ui.open.is_none());
    assert_eq!(has(&ui), Some((Act::Settings, true)));
    // A click takes the keyboard along, unseen until the next key.
    click(&mut ui, Act::Group(3));
    assert_eq!(has(&ui), Some((Act::Group(3), false)));
    key(&mut ui, Key::Tab);
    assert_eq!(has(&ui), Some((Act::Choose(Choice::Region), true)));
    // From the map on to what follows it.
    let (x, y) = middle(&ui, Act::Plan);
    ui.event(Event::Point { phase: Phase::Down, id: 1, x, y, touch: false });
    ui.event(Event::Point { phase: Phase::Cancel, id: 1, x, y, touch: false });
    assert_eq!(has(&ui), None);
    key(&mut ui, Key::Tab);
    assert_eq!(has(&ui), Some((Act::Find, true)));
}

#[test]
fn every_kind_of_control_has_its_keys() {
    let mut ui = interface();
    click(&mut ui, Act::Find);
    // The space bar is a letter here.
    assert!(!key(&mut ui, Key::Space));
    key(&mut ui, Key::Enter);
    assert!(ui.focus == Some(Focus::Query));
    key(&mut ui, Key::Escape);
    click(&mut ui, Act::Settings);
    while has(&ui).is_none_or(|r| r.0 != Act::Slide(Bar::Volume)) {
        key(&mut ui, Key::Tab);
    }
    let volume = |ui: &mut Interface, k| {
        key(ui, k);
        (ui.prefs.volume * 100.).round()
    };
    ui.prefs.volume = 0.75;
    assert_eq!([Key::Right, Key::Up, Key::Left, Key::PageDown, Key::End, Key::Home].map(|k| volume(&mut ui, k)), [76., 77., 76., 66., 100., 0.]);
    while has(&ui).is_none_or(|r| !matches!(r.0, Act::Toggle(_))) {
        key(&mut ui, Key::Tab);
    }
    let before = ui.prefs.write();
    key(&mut ui, Key::Enter);
    assert_eq!(ui.prefs.write(), before);
    key(&mut ui, Key::Space);
    assert_ne!(ui.prefs.write(), before);
    // Noon, hours and minutes one after the other, and back.
    while ui.focus.is_none() {
        key(&mut ui, Key::Tab);
    }
    let part = |ui: &Interface| match ui.focus {
        Some(Focus::Clock(_, c)) => Some(c.part),
        _ => None,
    };
    let mut seen = vec![part(&ui)];
    for k in [Key::Tab, Key::Tab, Key::Tab, Key::BackTab, Key::BackTab, Key::BackTab, Key::BackTab] {
        key(&mut ui, k);
        seen.push(part(&ui));
    }
    let [n, h, m] = [Part::Noon, Part::Hour, Part::Minute].map(Some);
    assert_eq!(seen, [n, h, m, None, m, h, n, None]);
}

/// The system keyboard of a phone lies over the lower part of the window.
#[test]
fn what_is_typed_in_stays_above_the_keyboard() {
    for (width, height, keyboard, insets) in [(402., 874., 336., [62., 0., 34., 0.]), (874., 402., 209., [0., 62., 20., 62.])] {
        let mut ui = interface();
        ui.resize(Window { width, height, scale: 3. }, true, insets);
        frame(&mut ui);
        let area = |ui: &Interface, act| ui.tree.nodes.iter().find(|n| n.action == Some(act)).unwrap().area();
        let edge = height - keyboard;

        click(&mut ui, Act::Find);
        let before = area(&ui, Act::Sheet);
        ui.cover(keyboard);
        frame(&mut ui);
        // A finger on a button closes the keyboard, but finds the button.
        let (x, y) = middle(&ui, Act::Result(0));
        let finger = |phase, x, y| Event::Point { phase, id: 2, x, y, touch: true };
        ui.event(finger(Phase::Down, x, y));
        ui.cover(0.);
        frame(&mut ui);
        assert_eq!(middle(&ui, Act::Result(0)), (x, y));
        ui.event(finger(Phase::Cancel, x, y));
        ui.cover(keyboard);
        ui.focus = Some(Focus::Query);
        frame(&mut ui);
        for act in [Act::Query, Act::Sheet, Act::Result(0)] {
            let [_, y, _, h] = area(&ui, act);
            assert!(y >= insets[0] && y + h <= edge, "{width}: {act:?} {y} {h}");
        }
        ui.cover(0.);
        frame(&mut ui);
        assert_eq!(area(&ui, Act::Sheet), before);
        click(&mut ui, Act::CloseSheet);

        // On its side the panel has to be scrolled first.
        ui.show(Act::StartTime.id());
        frame(&mut ui);
        click(&mut ui, Act::StartTime);
        ui.cover(keyboard);
        frame(&mut ui);
        let [_, y, _, h] = area(&ui, Act::StartTime);
        assert!(y >= 0. && y + h <= edge, "{width}: {y} {h}");
        // Nor does the button which stays at the lower end hide it.
        let bar = |ui: &Interface| ui.tree.nodes.iter().find(|n| n.style.position == Position::Sticky).map_or(edge, |n| n.area()[1]);
        assert!(y + h <= bar(&ui), "{width}: {y} {h}");
        ui.cover(0.);
        frame(&mut ui);
        // The page is back. The panel stays where it was scrolled to.
        assert_eq!(ui.lift, 0.);

        click(&mut ui, Act::Settings);
        click(&mut ui, Act::SceneTime);
        ui.cover(keyboard);
        frame(&mut ui);
        let [_, y, _, h] = area(&ui, Act::SceneTime);
        assert!(y >= area(&ui, Act::Sheet)[1] && y + h <= bar(&ui), "{width}: {y} {h}");
    }
}

/// VoiceOver goes through all of a list, and a finger on what it says can be
/// seen never presses the buttons which lie over the list.
#[test]
fn a_reader_reaches_all_of_the_lists() {
    for (width, height) in [(375., 667.), (667., 375.), (402., 874.)] {
        let mut ui = interface();
        ui.resize(Window { width, height, scale: 2. }, true, [0.; 4]);
        frame(&mut ui);
        let all: Vec<_> = ui.all_elements().into_iter().filter(|e| e.kind != "text").collect();
        assert!(all.iter().any(|e| e.label.contains("출발 시각")), "{width}: {all:#?}");
        assert_eq!(all.iter().filter(|e| e.kind == "image" && e.label == "수도권 전철 지도").count(), 1);
        for e in all {
            ui.show(e.id);
            frame(&mut ui);
            let now = ui.elements().into_iter().find(|n| n.id == e.id).unwrap_or_else(|| panic!("{width}: {} 안 보임", e.label));
            let [x, y, w, h] = now.rect;
            ui.event(Event::Point { phase: Phase::Move, id: 1, x: x + w / 2., y: y + h / 2., touch: false });
            assert_eq!(ui.hands.over.map(|a| a.id()), Some(e.id), "{width}: {}", e.label);
        }
    }
}

/// As in Chrome: letters choose at a control with a list, the space bar is
/// one of them, and they are forgotten when the keyboard goes elsewhere.
#[test]
fn letters_choose_at_a_list() {
    let mut ui = interface();
    // Their numbers are 100 to 103.
    ui.choose(ui.catalog.choose(0, Some(1), 1), true);
    frame(&mut ui);
    let press = |ui: &mut Interface, text: &str| {
        ui.event(Event::Text(text.into()));
        frame(ui);
        ui.pick.stop
    };
    ui.ring = Some(Act::Choose(Choice::Station));
    assert!(ui.looks_up());
    assert_eq!([press(&mut ui, "1"), press(&mut ui, "0"), press(&mut ui, "3")], [2, 2, 3]);
    // The letters are not over yet.
    assert!(!key(&mut ui, Key::Space) && ui.list.is_none());
    for k in [Key::Tab, Key::BackTab] {
        key(&mut ui, k);
    }
    assert_eq!(press(&mut ui, "3"), 3);
    for k in [Key::Tab, Key::BackTab] {
        key(&mut ui, k);
    }
    assert_eq!(press(&mut ui, "1"), 0);
    // In the open list they only move the mark.
    key(&mut ui, Key::Tab);
    key(&mut ui, Key::BackTab);
    key(&mut ui, Key::Space);
    assert_eq!((press(&mut ui, "1"), ui.list.as_ref().map(|l| l.at)), (0, Some(1)));
    key(&mut ui, Key::Enter);
    assert_eq!(ui.pick.stop, 1);
}

/// The timetable opens at the time and with the trains of the day, and a
/// mouse which has not moved since does not choose one.
#[test]
fn the_timetable_opens_with_the_next_train() {
    let mut ui = interface();
    click(&mut ui, Act::Group(3));
    let day = |shift: f64| {
        let call = |stop, arrive, depart| Call { stop, arrive, depart, other: None };
        let run = |n: u32| {
            let t = 25200. + shift + 600. * f64::from(n);
            Run { number: n.to_string(), kind: "일반".into(), corridor: "K3".into(), way: 1, calls: vec![call(0, 0., t), call(1, t + 100., t + 130.), call(2, t + 260., 0.)], round: false }
        };
        Some(Arc::new(Day { runs: Arc::new((0..30).map(run).collect()), departures: (0..30).map(|i| (i, 1)).collect() }))
    };
    let open = |ui: &mut Interface| {
        click(ui, Act::Timetable);
        let Some(Request::Trains { pick, holiday }) = ui.requests.pop() else { panic!() };
        let Some(Open::Trains(t)) = &ui.open else { panic!() };
        assert_eq!((&*t.time, t.holiday, holiday), ("12:00", ui.holiday, ui.holiday));
        ui.set_time(Act::TrainTime, "07:00".into());
        pick
    };
    ui.holiday = true;
    open(&mut ui);
    ui.event(Event::Key(Key::Escape));
    frame(&mut ui);
    ui.holiday = false;
    let pick = open(&mut ui);
    ui.timetable(pick, false, day(0.));
    frame(&mut ui);
    let (x, y) = middle(&ui, Act::Train(2));
    ui.event(Event::Key(Key::Escape));
    frame(&mut ui);
    let pick = open(&mut ui);
    ui.event(Event::Point { phase: Phase::Move, id: 1, x, y, touch: false });
    frame(&mut ui);
    // The trains are found later.
    ui.timetable(pick, false, day(0.));
    frame(&mut ui);
    let marked = |ui: &Interface| (ui.marked_train().map(|m| m.0), ui.hands.over);
    assert_eq!(marked(&ui), (Some(0), Some(Act::Train(2))));
    ui.event(Event::Point { phase: Phase::Move, id: 1, x, y, touch: false });
    frame(&mut ui);
    assert_eq!(marked(&ui).0, Some(0));
    ui.event(Event::Point { phase: Phase::Move, id: 1, x: x + 1., y, touch: false });
    frame(&mut ui);
    assert_eq!(marked(&ui).0, Some(2));
    ui.event(Event::Leave);
    ui.timetable(pick, false, day(60.));
    frame(&mut ui);
    assert_eq!(ui.marked_train().map(|m| m.0), Some(0));
}

#[test]
fn a_click_beside_the_parts_of_a_time_shows_one() {
    let mut ui = interface();
    ui.resize(Window { width: 1024., height: 400., scale: 1. }, false, [0.; 4]);
    click(&mut ui, Act::Settings);
    let area = |ui: &Interface, act| ui.tree.nodes[ui.place(act).unwrap()].area();
    let first = area(&ui, Act::SceneTime)[1] - area(&ui, Act::Sheet)[1] - 1.;
    ui.scrolls.insert(Act::Sheet, first + 21.);
    frame(&mut ui);
    // Below the line of its parts, and then on one of them.
    let [x, y, ..] = area(&ui, Act::SceneTime);
    let press = |ui: &mut Interface, x, y| {
        for phase in [Phase::Move, Phase::Down, Phase::Up] {
            ui.event(Event::Point { phase, id: 1, x, y, touch: false });
        }
        frame(ui);
    };
    press(&mut ui, x + 61., y + 34.75);
    // As Chromium does it at 1024x700.
    assert_eq!(ui.scrolls[&Act::Sheet] - first, 12.);
    ui.scrolls.insert(Act::Sheet, first + 21.);
    frame(&mut ui);
    press(&mut ui, x + 25., y + 26.);
    assert_eq!(ui.scrolls[&Act::Sheet] - first, 21.);
}

/// Measured in Chromium at 1024x700.
#[test]
fn only_another_part_of_a_time_is_brought_into_view() {
    let mut ui = interface();
    ui.resize(Window { width: 1024., height: 400., scale: 1. }, false, [0.; 4]);
    click(&mut ui, Act::Settings);
    let top = |ui: &Interface, act| ui.tree.nodes[ui.place(act).unwrap()].area()[1];
    let first = top(&ui, Act::SceneTime) - top(&ui, Act::Sheet) - 1.;
    let hide = |ui: &mut Interface| {
        ui.scrolls.insert(Act::Sheet, first + 20.);
        frame(ui);
    };
    let moved = |ui: &Interface| ui.scrolls[&Act::Sheet] - first - 20.;
    click(&mut ui, Act::SceneTime);
    key(&mut ui, Key::Left);
    key(&mut ui, Key::Left);
    // Nothing goes to another part.
    for k in [Key::Back, Key::Up, Key::Left] {
        hide(&mut ui);
        key(&mut ui, k);
        assert_eq!(moved(&ui), 0., "{k:?}");
    }
    for k in [Key::Right, Key::Tab, Key::Left] {
        hide(&mut ui);
        key(&mut ui, k);
        assert_eq!(moved(&ui), -8., "{k:?}");
    }
    // The first digit of an hour may have a second one.
    hide(&mut ui);
    ui.event(Event::Text("1".into()));
    assert_eq!(moved(&ui), 0.);
    ui.event(Event::Text("2".into()));
    assert_eq!(moved(&ui), -8.);
    // The minute takes both digits, also with a click on it between them, but
    // not beside it.
    for (spot, minute) in [(72., ":59"), (150., ":02")] {
        ui.scrolls.insert(Act::Sheet, 0.);
        frame(&mut ui);
        let [x, y, _, h] = ui.tree.nodes[ui.place(Act::SceneTime).unwrap()].area();
        let press = |ui: &mut Interface, spot| {
            for phase in [Phase::Move, Phase::Down, Phase::Up] {
                ui.event(Event::Point { phase, id: 1, x: x + spot, y: y + h / 2., touch: false });
            }
        };
        press(&mut ui, 24.);
        press(&mut ui, 72.);
        ui.event(Event::Text("7".into()));
        frame(&mut ui);
        press(&mut ui, spot);
        ui.event(Event::Text("2".into()));
        assert!(ui.scenery().unwrap().1.ends_with(minute), "{:?}", ui.scenery());
    }
    // Forwards the field gets the keyboard, backwards its last part.
    for (from, k, by) in [(Act::Choose(Choice::Light), Key::Tab, -20.), (Act::Weather(0), Key::BackTab, -8.)] {
        ui.blur();
        ui.ring = Some(from);
        hide(&mut ui);
        key(&mut ui, k);
        assert_eq!((moved(&ui), ui.focus.is_some()), (by, true), "{k:?}");
    }
}

#[test]
fn the_name_of_a_switch_shows_all_of_it() {
    let mut ui = interface();
    ui.resize(Window { width: 1024., height: 400., scale: 1. }, false, [0.; 4]);
    click(&mut ui, Act::Settings);
    let row = |ui: &Interface| ui.tree.nodes[ui.place(Act::Toggle(Toggle::Roads)).unwrap()].area();
    let sheet = ui.tree.nodes[ui.place(Act::Sheet).unwrap()].area()[1] + 1.;
    // Ten points of the switch are above the edge of the sheet.
    let knob = |[_, y, _, h]: [f32; 4]| y + (h - 19.) / 2.;
    let at = knob(row(&ui)) - sheet + 10.;
    let press = |ui: &mut Interface, right: bool| {
        ui.scrolls.insert(Act::Sheet, at);
        frame(ui);
        let [x, _, w, _] = row(ui);
        for phase in [Phase::Move, Phase::Down, Phase::Up] {
            ui.event(Event::Point { phase, id: 1, x: if right { x + w - 24. } else { x + 20. }, y: sheet + 4., touch: false });
        }
        frame(ui);
        assert_eq!(ui.ring, Some(Act::Toggle(Toggle::Roads)));
        ui.scrolls[&Act::Sheet] - at
    };
    assert_eq!(press(&mut ui, true), 0.);
    // Also if it has the keyboard already.
    for _ in 0..2 {
        let whole = 10. + (row(&ui)[3] - 19.) / 2.;
        assert!((press(&mut ui, false) + whole).abs() <= 1.);
    }
}

/// Rays need a GPU made for them, and the shade which they add to.
#[test]
fn rays_wait_for_what_they_need() {
    let mut ui = interface();
    click(&mut ui, Act::Settings);
    let rays = Act::Toggle(Toggle::Rays);
    let can = |ui: &mut Interface| {
        frame(ui);
        ui.tree.nodes[ui.place(rays).unwrap()].enabled
    };
    assert!(!can(&mut ui));
    ui.no_rays = "";
    assert!(can(&mut ui) && !ui.prefs.rays);
    ui.prefs.shade = Some(false);
    assert!(!can(&mut ui));
    ui.prefs.shade = None;
    ui.prefs.quality = "low".into();
    assert!(!can(&mut ui));
}

/// Chromium finds a box one point before its left and upper edge.
#[test]
fn the_pointer_is_one_point_wide() {
    let mut ui = interface();
    click(&mut ui, Act::Settings);
    let area = |act| ui.tree.nodes[ui.place(act).unwrap()].area();
    let (hdr, fps, times) = (area(Act::Toggle(Toggle::Hdr)), area(Act::Toggle(Toggle::Fps)), area(Act::Toggle(Toggle::Times)));
    // The switches stand in one table, without a gap in it.
    assert!(fps[1] == times[1] && times[0] > fps[0] + fps[2] && times[1] == hdr[1] + hdr[3] + 10.);
    let at = |y| ui.at(times[0] + 9., y).map(|u| u.0);
    assert_ne!(at(times[1] - 1.), Some(Act::Toggle(Toggle::Times)));
    assert_eq!(at(times[1] - 0.75), Some(Act::Toggle(Toggle::Times)));
    // Round corners do not belong to it: 0.29 of their radius on the diagonal.
    let [l, t, w, h] = area(Act::Weather(0));
    let sunny = |d: f32, e: f32| ui.at(if d < 0. { l + w + d } else { l + d }, if e < 0. { t + h + e } else { t + e }).map(|u| u.0) == Some(Act::Weather(0));
    for (d, e, on) in [(2.25, 2.25, false), (2.625, 2.625, true), (-3., 3., false), (-3.75, 3.75, true), (-3.25, -3.25, false), (-3.75, -3.75, true), (-0.5, 30., true)] {
        assert_eq!(sunny(d, e), on, "{d} {e}");
    }
    let [x, y, w, h] = area(Act::Slide(Bar::Volume));
    let middle = y + h / 2.;
    let knob = x + 1. + (w - 18.) * ui.prefs.volume;
    for (x, y, on) in [(knob - 1., 0., false), (knob - 0.75, 0., true), (knob + 15.75, 0., true), (knob + 16., 0., false), (knob + 5., -9., false), (knob + 5., -8.75, true), (knob + 5., 8., false)] {
        assert_eq!(ui.on_knob(Bar::Volume, x, middle + y), on, "{x} {y}");
    }
}

/// The page makes the round buttons of the lines easier to press there.
#[test]
fn lines_are_found_around_their_buttons_in_a_small_window() {
    for (width, height, small) in [(640., 400., true), (1440., 810., false)] {
        let mut ui = interface();
        ui.resize(Window { width, height, scale: 1. }, false, [0.; 4]);
        frame(&mut ui);
        let [x, y, w, h] = ui.tree.nodes[ui.place(Act::Group(3)).unwrap()].area();
        let found = |x, y| ui.at(x, y).map(|u| u.0) == Some(Act::Group(3));
        assert!(found(x + w / 2., y + h / 2.));
        for (x, y) in [(x + w / 2., y - 6.5), (x + w / 2., y + h + 5.5), (x + w + 0.5, y + 1.), (x, y)] {
            assert_eq!(found(x, y), small, "{width} {x} {y}");
        }
    }
}

#[test]
fn the_settings_keep_what_their_fields_show() {
    let mut ui = interface();
    let scenery = |ui: &Interface| ui.scenery().unwrap();
    let saved = |ui: &Interface| (ui.prefs.light.clone(), ui.prefs.time.clone());
    let light = |ui: &mut Interface, i| {
        ui.offer(Choice::Light);
        ui.pick_from_list(i);
        frame(ui);
    };
    click(&mut ui, Act::Settings);
    // The time stands still while the clock goes on.
    ui.frame(ui.now + 16., 43200. + 600., None);
    assert_eq!(scenery(&ui), (0, "12:00".into()));
    // A blank time shows as one, and changes nothing.
    click(&mut ui, Act::SceneTime);
    key(&mut ui, Key::Back);
    assert_eq!((scenery(&ui), saved(&ui)), ((0, String::new()), ("real".into(), String::new())));
    key(&mut ui, Key::Tab);
    frame(&mut ui);
    assert!(ui.shown_time(Act::SceneTime).contains("--"));
    light(&mut ui, MANUAL);
    assert_eq!((scenery(&ui), saved(&ui)), ((MANUAL, String::new()), ("real".into(), String::new())));
    light(&mut ui, 3);
    assert_eq!((scenery(&ui), saved(&ui)), ((3, "22:00".into()), ("night".into(), String::new())));
    // The first part takes the keys, as in Chrome.
    light(&mut ui, MANUAL);
    assert_eq!(saved(&ui), ("real".into(), "22:00".into()));
    key(&mut ui, Key::Up);
    assert_eq!((scenery(&ui), saved(&ui)), ((MANUAL, "10:00".into()), ("real".into(), "10:00".into())));
    key(&mut ui, Key::Back);
    ui.shut();
    frame(&mut ui);
    click(&mut ui, Act::Settings);
    assert_eq!(scenery(&ui), (MANUAL, "10:00".into()));
    // The same entry again does not take the keyboard.
    light(&mut ui, MANUAL);
    assert!(ui.focus.is_none());
}

fn click_at(ui: &mut Interface, x: f32, y: f32) {
    for phase in [Phase::Move, Phase::Down, Phase::Up] {
        ui.event(Event::Point { phase, id: 1, x, y, touch: false });
    }
    frame(ui);
}
fn sized(width: f32, height: f32) -> Interface {
    let mut ui = interface();
    ui.resize(Window { width, height, scale: 1. }, false, [0.; 4]);
    frame(&mut ui);
    frame(&mut ui);
    ui
}
fn scroll(ui: &Interface, act: Act) -> f32 {
    ui.tree.nodes.iter().find(|n| n.action == Some(act)).unwrap().scroll
}

/// As Chrome does it, see scripts/parity/keys.mjs --mouse.
#[test]
fn a_finger_beside_the_small_cross_closes_the_sheet() {
    let mut ui = interface();
    for (away, touch, closes) in [(20., true, true), (30., true, false), (20., false, false)] {
        click(&mut ui, Act::Settings);
        let (x, y) = middle(&ui, Act::CloseSheet);
        for phase in [Phase::Down, Phase::Up] {
            ui.event(Event::Point { phase, id: 1, x: x - away, y, touch });
        }
        frame(&mut ui);
        assert_eq!(ui.open.is_none(), closes, "{away} {touch}");
        if !closes {
            click(&mut ui, Act::CloseSheet);
        }
    }
}

#[test]
fn clicks_around_the_controls_do_what_they_do_in_a_browser() {
    let mut ui = interface();
    // A sheet stays open when its surroundings are clicked, and has the
    // keyboard then.
    click(&mut ui, Act::Settings);
    click_at(&mut ui, 5., 400.);
    assert!(matches!(ui.open, Some(Open::Settings(_))));
    assert_eq!(has(&ui), None);
    key(&mut ui, Key::Tab);
    assert_eq!(has(&ui), Some((Act::CloseSheet, true)));
    click_at(&mut ui, 5., 400.);
    key(&mut ui, Key::BackTab);
    assert_eq!(has(&ui), Some((Act::Done, true)));
    key(&mut ui, Key::Escape);

    // A click does not take the ring from a control which shows it already.
    key(&mut ui, Key::Tab);
    assert_eq!(has(&ui), Some((Act::Help, true)));
    key(&mut ui, Key::BackTab);
    click(&mut ui, Act::Settings);
    assert_eq!(has(&ui), Some((Act::CloseSheet, true)));
    key(&mut ui, Key::Escape);

    // Back from the map to the last control before it.
    let (x, y) = middle(&ui, Act::Plan);
    click_at(&mut ui, x, y);
    key(&mut ui, Key::BackTab);
    assert_eq!(has(&ui), Some((Act::Drive, true)));

    // The name of a list leads to the list, but does not open it.
    let [x, y, ..] = ui.tree.nodes.iter().find(|n| n.action == Some(Act::NameOf(Named::List(Choice::Station)))).unwrap().area();
    click_at(&mut ui, x + 4., y + 4.);
    assert_eq!(has(&ui), Some((Act::Choose(Choice::Station), true)));
    assert!(ui.list.is_none());

    // Beside the parts of a time: the first, or the one in use.
    let field = ui.tree.nodes.iter().find(|n| n.action == Some(Act::StartTime)).unwrap().area();
    let part = |ui: &Interface| match ui.focus {
        Some(Focus::Clock(Act::StartTime, c)) => c.part,
        _ => panic!("the field has not the keyboard"),
    };
    let y = field[1] + field[3] / 2.;
    click_at(&mut ui, field[0] + 100., y);
    assert!(part(&ui) == Part::Noon);
    let minute = (0..139).map(|x| field[0] + x as f32).rfind(|&x| {
        click_at(&mut ui, x, y);
        part(&ui) == Part::Minute
    });
    click_at(&mut ui, minute.unwrap() - 4., y);
    assert!(part(&ui) == Part::Minute);
    click_at(&mut ui, field[0] + 100., y);
    assert!(part(&ui) == Part::Minute);
}

#[test]
fn the_knob_of_the_volume_stays_under_a_click() {
    let mut ui = interface();
    click(&mut ui, Act::Settings);
    let [l, t, w, h] = ui.tree.nodes.iter().find(|n| n.action == Some(Act::Slide(Bar::Volume))).unwrap().area();
    let place = |v: f32| l + 8. + (w - 16.) * v;
    let (before, y) = (ui.prefs.volume, t + h / 2.);
    click_at(&mut ui, place(before) + 6., y);
    assert_eq!(ui.prefs.volume, before);
    // Beside it the volume follows, also above and below the bar.
    click_at(&mut ui, place(0.3), y);
    assert_eq!(ui.prefs.volume, 0.3);
    click_at(&mut ui, place(0.3) + 6., y - 12.);
    assert!(ui.prefs.volume > 0.3);
}

/// A bar is as wide as the sheet, so that a finger often comes down on one
/// when it only wants to go on in the list.
#[test]
fn a_finger_on_a_bar_still_pulls_the_sheet() {
    let mut ui = interface();
    ui.resize(Window { width: 667., height: 375., scale: 1. }, true, [0.; 4]);
    click(&mut ui, Act::Settings);
    let area = |ui: &Interface| ui.tree.nodes.iter().find(|n| n.action == Some(Act::Slide(Bar::Volume))).unwrap().area();
    let send = |ui: &mut Interface, phase, x: f32, y: f32| {
        ui.event(Event::Point { phase, id: 1, x, y, touch: true });
        frame(ui);
    };
    // Its middle comes to the middle of the window.
    for _ in 0..20 {
        let [l, t, _, h] = area(&ui);
        let by = (187. - t - h / 2.).clamp(-100., 100.);
        if by.abs() < 40. {
            break;
        }
        send(&mut ui, Phase::Down, 20. + l, 187.);
        for i in 1..=10 {
            send(&mut ui, Phase::Move, 20. + l, 187. + by * i as f32 / 10.);
        }
        for _ in 0..20 {
            send(&mut ui, Phase::Move, 20. + l, 187. + by);
        }
        send(&mut ui, Phase::Up, 20. + l, 187. + by);
        for _ in 0..80 {
            frame(&mut ui);
        }
    }
    let [l, t, w, h] = area(&ui);
    let (y, place) = (t + h / 2., |v: f32| l + 8. + (w - 16.) * v);
    assert!((60. ..315.).contains(&y), "{y}");
    let before = ui.prefs.volume;
    let beside = if before > 0.5 { 0.2 } else { 0.8 };
    // Along: the sheet moves, and the volume does not.
    send(&mut ui, Phase::Down, place(beside), y);
    for i in 1..=6 {
        send(&mut ui, Phase::Move, place(beside) + i as f32, y - 10. * i as f32);
    }
    for _ in 0..20 {
        send(&mut ui, Phase::Move, place(beside) + 6., y - 60.);
    }
    send(&mut ui, Phase::Up, place(beside) + 6., y - 60.);
    assert_eq!(ui.prefs.volume, before);
    assert!(area(&ui)[1] < t - 30., "{} {t}", area(&ui)[1]);
    for _ in 0..80 {
        frame(&mut ui);
    }
    // A tap brings the knob there, and across it follows, also when the
    // finger then leaves the bar.
    let [_, t, _, h] = area(&ui);
    let y = t + h / 2.;
    send(&mut ui, Phase::Down, place(beside), y);
    assert_eq!(ui.prefs.volume, before);
    send(&mut ui, Phase::Up, place(beside), y);
    assert!((ui.prefs.volume - beside).abs() < 0.02, "{}", ui.prefs.volume);
    send(&mut ui, Phase::Down, place(beside), y);
    for i in 1..=10 {
        send(&mut ui, Phase::Move, place(beside + (0.5 - beside) * i as f32 / 10.), y - 5. * i as f32);
    }
    send(&mut ui, Phase::Up, place(0.5), y - 50.);
    assert!((ui.prefs.volume - 0.5).abs() < 0.02, "{}", ui.prefs.volume);
    assert_eq!(area(&ui)[1], t);
}

#[test]
fn lists_follow_the_keyboard_as_in_a_browser() {
    let mut ui = sized(1000., 500.);
    click(&mut ui, Act::Help);
    let tall = {
        let n = ui.tree.nodes.iter().find(|n| n.action == Some(Act::Sheet)).unwrap();
        n.size().1 - 2.
    };
    for (k, at) in [(Key::Down, 40.), (Key::Down, 80.), (Key::Up, 40.), (Key::PageDown, tall), (Key::PageUp, 40.), (Key::Home, 0.)] {
        key(&mut ui, k);
        assert!((scroll(&ui, Act::Sheet) - at).abs() < 0.01, "{k:?} {}", scroll(&ui, Act::Sheet));
    }
    key(&mut ui, Key::Escape);

    // A row of which nothing can be seen comes to the middle, and others no
    // further than needed.
    click(&mut ui, Act::Find);
    ui.event(Event::Text("ㅇ".into()));
    key(&mut ui, Key::Back);
    let seen = ui.tree.nodes.iter().find(|n| n.action == Some(Act::Results)).unwrap().size().1;
    let Some(Open::Search { found, .. }) = &ui.open else { panic!() };
    let (found, small, grid) = (found.clone(), ui.space.small(), ui.tree.grid);
    let place = |ui: &Interface, row| sheet::result_place(&ui.catalog, &found, row, small, grid);
    for row in 0..found.len() {
        let (before, (top, tall)) = (scroll(&ui, Act::Results), place(&ui, row));
        key(&mut ui, Key::Tab);
        assert_eq!(ui.ringed_row(), Some(row));
        let now = scroll(&ui, Act::Results);
        let (last, end) = (place(&ui, found.len() - 1), before + seen);
        let wanted = if top >= end { top - (seen - tall) / 2. } else { (top + tall - seen).max(before) };
        let most = last.0 + last.1 - seen;
        assert!((now - wanted.min(most)).abs() <= 1., "{row}: {before} {now} {wanted}");
    }
    // Two syllables do not fit the badge of a route.
    let tall = |i| place(&ui, i).1;
    let of = |code: &str| found.iter().position(|f| ui.catalog.routes[f.0].code == code).unwrap();
    assert!(small || (tall(of("K1")), tall(of("Ka"))) == (49., 73.));
}

/// What was scrolled under the buttons at the lower end is not pressed
/// between them.
#[test]
fn the_room_around_the_last_buttons_covers_the_list() {
    let mut ui = sized(640., 400.);
    let [_, top, _, _] = ui.tree.nodes.iter().find(|n| n.action == Some(Act::Foot)).unwrap().area();
    for x in 0..34 {
        click_at(&mut ui, x as f32 * 10., top + 4.);
        assert!(ui.open.is_none() && ui.list.is_none() && ui.focus.is_none(), "{x}");
    }
}

/// The way to the timetable is not hidden below the two buttons.
#[test]
fn the_timetable_is_in_sight_on_a_low_tablet() {
    let mut ui = interface();
    ui.resize(Window { width: 1133., height: 744., scale: 2. }, true, [24., 0., 20., 0.]);
    frame(&mut ui);
    let area = |a| ui.tree.nodes.iter().find(|n| n.action == Some(a)).unwrap().area();
    let ([_, y, _, h], foot) = (area(Act::Timetable), area(Act::Foot));
    assert!(y + h <= foot[1], "{y} {h} {foot:?}");
}

/// Both ways to start stay in sight, and nothing shows below them.
#[test]
fn a_trip_can_be_started_without_scrolling() {
    for (width, height, touch, insets) in [
        (1133., 744., true, [24., 0., 20., 0.]),
        (900., 640., false, [0.; 4]),
        (1440., 900., false, [0.; 4]),
        (852., 393., true, [0., 59., 21., 59.]),
        (568., 320., true, [0.; 4]),
        (393., 852., true, [59., 0., 34., 0.]),
    ] {
        let mut ui = interface();
        ui.resize(Window { width, height, scale: 2. }, touch, insets);
        frame(&mut ui);
        let area = |act| ui.tree.nodes[ui.place(act).unwrap()].area();
        for act in [Act::Ride, Act::Drive] {
            let [_, y, _, h] = area(act);
            assert!(y > 72. && y + h <= height - insets[2], "{width}x{height} {act:?}: {y} {h}");
        }
        let ([_, y, _, h], [_, top, _, tall]) = (area(Act::Foot), area(Act::Aside));
        assert!((y + h - top - tall).abs() < 1., "{width}x{height}: {} {}", y + h, top + tall);
    }
}

/// A phone on its side has several trains beside the diagram, and the sheet
/// itself does not scroll.
#[test]
fn trains_are_seen_beside_the_diagram() {
    for (width, height, insets) in [(852., 393., [0., 59., 21., 59.]), (667., 375., [0.; 4]), (568., 320., [0.; 4]), (320., 568., [20., 0., 0., 0.])] {
        let mut ui = interface();
        ui.resize(Window { width, height, scale: 2. }, true, insets);
        ui.frame(ui.now + 16., 25200., None);
        ui.choose(Pick { route: 3, stop: 1, way: 1 }, false);
        frame(&mut ui);
        let id = Act::Timetable.id();
        ui.show(id);
        frame(&mut ui);
        click(&mut ui, Act::Timetable);
        let run = |n: u32| {
            let t = 25200. + 600. * f64::from(n);
            let call = |stop, arrive, depart, other: Option<&str>| Call { stop, arrive, depart, other: other.map(Into::into) };
            Run { number: format!("S30{n:02}"), kind: "일반".into(), corridor: "K3".into(), way: 1, calls: vec![call(0, 0., t, None), call(1, t + 100., t + 130., Some("급행")), call(2, t + 260., 0., None)], round: false }
        };
        let day = Day { runs: Arc::new((0..30).map(run).collect()), departures: (0..30).map(|i| (i, 1)).collect() };
        ui.timetable(ui.pick, false, Some(Arc::new(day)));
        frame(&mut ui);
        ui.set_time(Act::TrainTime, "07:00".into());
        frame(&mut ui);
        let list = ui.tree.nodes[ui.place(Act::Trains).unwrap()].area();
        let sheet = &ui.tree.nodes[ui.place(Act::Sheet).unwrap()];
        assert!(list[1] + list[3] <= sheet.area()[1] + sheet.area()[3] - 12., "{width}x{height}: {list:?} {:?}", sheet.area());
        let least = if width > height { 3 } else { 2 };
        let rows: Vec<_> = (0..30).filter_map(|i| ui.place(Act::Train(i))).map(|i| ui.tree.nodes[i].area()).collect();
        assert!(rows.iter().filter(|r| r[1] + r[3] <= list[1] + list[3]).count() >= least, "{width}x{height}: {list:?} {rows:?}");
        // Also with two lines all rows are as tall as the list expects.
        assert!(rows.iter().all(|r| (r[3] - sheet::train_row_height(true, ui.tree.grid)).abs() < 0.6), "{width}x{height}: {rows:?}");
    }
}

/// The lowest rows of the settings come out from under the buttons at the end.
#[test]
fn a_problem_can_be_told_in_a_low_window() {
    for (width, height, insets) in [(667., 375., [0.; 4]), (852., 393., [0., 59., 21., 59.]), (320., 568., [0.; 4]), (1200., 800., [0.; 4])] {
        for (kind, name) in Kind::ALL.into_iter().zip(["문제 신고", "개선 요청"]) {
            let report = Act::Report(kind);
            let mut ui = interface();
            ui.resize(Window { width, height, scale: 2. }, width != 1200., insets);
            ui.settings();
            frame(&mut ui);
            for _ in 0..20 {
                ui.event(Event::Wheel { x: width / 2., y: height / 2., dx: 0., dy: 100. });
                frame(&mut ui);
            }
            // On a low phone the end of the sheet is below the first of them.
            // One which is seen in part stays where it is.
            ui.scrolls.insert(Act::Sheet, 0.);
            frame(&mut ui);
            ui.show(report.id());
            frame(&mut ui);
            let area = |a| ui.tree.nodes.iter().find(|n| n.action == Some(a)).unwrap().area();
            let ([x, y, w, h], done) = (area(report), area(Act::Done));
            assert!(x >= 0. && x + w <= width && h >= 43. && y > 0. && y + h < done[1], "{width} {kind:?}: {y} {h} {done:?}");
            // What all can read is told inside the button, also to a screen reader.
            let told = ui.tree.nodes.iter().position(|n| n.action == Some(report)).unwrap();
            let text = ui.tree.nodes.iter().enumerate().filter(|(i, n)| *i > told && matches!(n.content, Content::Text(_))).nth(1).unwrap().1.area();
            assert!(text[0] >= x && text[0] + text[2] <= x + w && text[1] > y && text[1] + text[3] <= y + h, "{width} {kind:?}: {text:?}");
            let button = ui.elements().into_iter().find(|e| e.id == report.id()).unwrap();
            assert!(button.label.starts_with(name) && button.label.contains("GitHub 계정") && button.label.contains("누구나 볼 수 있습니다"), "{}", button.label);
            click(&mut ui, report);
            assert!(matches!(std::mem::take(&mut ui.requests)[..], [Request::Report(k)] if k == kind));
            // As a link: only the return key follows it.
            ui.ring = Some(report);
            key(&mut ui, Key::Space);
            assert!(ui.requests.is_empty());
            key(&mut ui, Key::Enter);
            assert!(matches!(ui.requests[..], [Request::Report(k)] if k == kind));
        }
    }
}

/// The settings lead to what the app keeps and sends.
#[test]
fn the_privacy_policy_opens_from_the_settings() {
    for (width, height, touch) in [(320., 568., true), (568., 320., true), (393., 852., true), (1440., 900., false)] {
        let mut ui = interface();
        ui.resize(Window { width, height, scale: 2. }, touch, [0.; 4]);
        ui.settings();
        frame(&mut ui);
        ui.show(Act::Privacy.id());
        frame(&mut ui);
        frame(&mut ui);
        let area = |a| ui.tree.nodes.iter().find(|n| n.action == Some(a)).unwrap().area();
        let ([_, y, _, h], done) = (area(Act::Privacy), area(Act::Done));
        assert!(y > 0. && h >= 43.5 && y + h <= done[1], "{width}x{height}: {y} {h} {done:?}");
        click(&mut ui, Act::Privacy);
        assert!(matches!(std::mem::take(&mut ui.requests)[..], [Request::Privacy]), "{width}x{height}");
        ui.ring = Some(Act::Privacy);
        key(&mut ui, Key::Enter);
        assert!(matches!(ui.requests[..], [Request::Privacy]));
    }
}

/// Only after a run which ran out of memory, whole and above the policy.
#[test]
fn the_settings_tell_where_memory_ran_out() {
    let line = "12-27 20:05 · 0.1.0 (50.1) · 1호선 서울역 · 3300 MB · 남음 120 MB";
    for (width, height, touch) in [(320., 568., true), (568., 320., true), (393., 852., true), (1440., 900., false)] {
        for kept in ["", line] {
            let mut ui = interface();
            ui.resize(Window { width, height, scale: 2. }, touch, [0.; 4]);
            ui.low_memory = kept.into();
            ui.settings();
            frame(&mut ui);
            ui.show(Act::Privacy.id());
            frame(&mut ui);
            frame(&mut ui);
            let told = ui.all_elements().into_iter().filter(|e| e.label.contains("메모리 부족 기록")).map(|e| e.label).collect::<Vec<_>>();
            if kept.is_empty() {
                assert!(told.is_empty(), "{width}x{height}: {told:?}");
            } else {
                assert!(matches!(&told[..], [t] if t.contains(line)), "{width}x{height}: {told:?}");
            }
            let area = |a| ui.tree.nodes.iter().find(|n| n.action == Some(a)).unwrap().area();
            let ([_, y, _, h], done) = (area(Act::Privacy), area(Act::Done));
            assert!(y > 0. && y + h <= done[1], "{width}x{height}: {y} {h} {done:?}");
        }
    }
}

/// Both are in the pause as well, below the line which says that all can read
/// it.
#[test]
fn a_problem_can_be_told_from_the_pause() {
    use crate::touch::trip::{Journey, Scene, Trip};
    let all: serde_json::Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let mut scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    for (width, height, touch, insets) in
        [(393., 852., true, [59., 0., 34., 0.]), (852., 393., true, [0., 59., 21., 59.]), (320., 568., true, [20., 0., 0., 0.]), (667., 375., true, [0.; 4]), (568., 320., true, [0.; 4]), (1440., 900., false, [0.; 4]), (900., 440., false, [0.; 4])]
    {
        for (moves, kind) in [false, true].into_iter().flat_map(|m| Kind::ALL.map(|k| (m, k))) {
            scene.moves = moves;
            let view = View { journey: &journey, trip: &trip, scene: &scene, layer: Some(crate::desk::Layer::Pause) };
            let mut ui = interface();
            ui.resize(Window { width, height, scale: 2. }, touch, insets);
            ui.trip();
            let next = |ui: &mut Interface| {
                let now = ui.now + 16.;
                ui.frame(now, 43200., Some(&view));
            };
            next(&mut ui);
            // On a phone held sideways all is in sight at once, for the driver
            // as well.
            if height <= 440. {
                let all = ui.elements();
                for act in [Act::Resume, Act::Restart, Act::Exit, Act::Settings, Act::Tell(kind)] {
                    let button = all.iter().find(|e| e.id == act.id()).unwrap_or_else(|| panic!("{width}x{height} {moves} {act:?}"));
                    let [_, y, _, h] = button.rect;
                    assert!(!button.hidden && y >= 0. && y + h <= height, "{width}x{height} {moves} {act:?}: {:?}", button.rect);
                }
            }
            ui.show(Act::Tell(kind).id());
            next(&mut ui);
            next(&mut ui);
            let all = ui.elements();
            let button = all.iter().find(|e| e.id == Act::Tell(kind).id()).unwrap();
            let note = all.iter().find(|e| e.label.contains(crate::report::public())).unwrap_or_else(|| panic!("{width} {moves}: {all:#?}"));
            assert!(!button.hidden && !note.hidden, "{width}x{height} {moves} {kind:?}");
            let ([x, y, w, h], [_, top, _, tall]) = (button.rect, note.rect);
            assert!(top + tall <= y && y + h <= height && h >= 35. && w >= 70., "{width}x{height} {moves}: {:?} {:?}", button.rect, note.rect);
            for phase in [Phase::Down, Phase::Up] {
                ui.event(Event::Point { phase, id: 1, x: x + w / 2., y: y + h / 2., touch });
            }
            assert!(ui.requests.iter().any(|r| matches!(r, Request::Tap(Act::Tell(k)) if *k == kind)), "{width}x{height} {kind:?}");
            // The settings above it have their own button. Half covered, it
            // first comes into sight, whatever is behind it.
            if height < 600. {
                ui.settings();
                next(&mut ui);
                let area = |ui: &Interface, a| ui.tree.nodes.iter().rfind(|n| n.action == Some(a)).unwrap().area();
                let report = Act::Report(kind);
                let ([_, y, _, h], foot) = (area(&ui, report), area(&ui, Act::Foot)[1]);
                ui.scroll(Act::Sheet, y + h / 2. - foot);
                next(&mut ui);
                ui.requests.clear();
                for told in [false, true] {
                    let ([x, y, _, h], foot) = (area(&ui, report), area(&ui, Act::Foot)[1]);
                    assert_eq!(y + h <= foot, told, "{width}x{height} {kind:?}: {y} {h} {foot}");
                    for phase in [Phase::Down, Phase::Up] {
                        ui.event(Event::Point { phase, id: 1, x: x + 20., y: y + 15., touch });
                    }
                    next(&mut ui);
                    assert_eq!(ui.requests.iter().any(|r| matches!(r, Request::Report(_))), told, "{width}x{height} {kind:?}");
                }
            }
        }
    }
}

/// The GPU may know some ways to enlarge pictures and not the last one.
#[test]
fn a_way_to_enlarge_pictures_is_closed_where_it_is_missing() {
    let mut ui = interface();
    ui.settings();
    ui.no_upscale = "";
    let missing = ui.no_temporal;
    assert!(!missing.is_empty());
    for why in [missing, ""] {
        ui.no_temporal = why;
        let (names, closed, at) = ui.entries(Choice::Upscale).unwrap();
        assert_eq!((names.len(), at), (4, 0));
        assert_eq!(closed, [false, false, false, !why.is_empty()]);
    }
}

#[test]
fn nearby_detail_warning_is_next_to_both_switches() {
    for (width, height) in [(320., 568.), (667., 375.), (1200., 800.)] {
        let mut ui = interface();
        ui.resize(Window { width, height, scale: 2. }, width < 1000., [0.; 4]);
        ui.prefs.quality = "high".into();
        ui.prefs.near_detail_off_by_default = true;
        ui.settings();
        frame(&mut ui);
        let all = ui.all_elements();
        let warning = all.iter().position(|e| e.kind == "text" && e.label.contains("함께 켜면 화면 표시가 느려질 수 있습니다")).unwrap();
        for key in [Toggle::Ballast3d, Toggle::DetailedTrains] {
            let switch = all[..warning].iter().find(|e| e.id == Act::Toggle(key).id()).unwrap();
            assert!(!switch.on && !switch.disabled);
        }
        ui.show(all[warning].id);
        frame(&mut ui);
        assert!(ui.elements().iter().any(|e| e.id == all[warning].id));
    }
}

#[test]
fn nearby_detail_switches_are_independent_even_at_low_quality() {
    for (width, height, touch, quality) in [(320., 568., true, "low"), (667., 375., true, "auto"), (1200., 800., false, "high")] {
        let mut ui = interface();
        ui.resize(Window { width, height, scale: 2. }, touch, [0.; 4]);
        ui.prefs.quality = quality.into();
        ui.settings();
        frame(&mut ui);
        for (t, label) in [(Toggle::Ballast3d, "자갈 입체"), (Toggle::DetailedTrains, "주변 열차 자세히")] {
            let act = Act::Toggle(t);
            ui.bring_control(act, 0);
            frame(&mut ui);
            let element = |ui: &Interface| ui.elements().into_iter().find(|e| e.id == act.id()).unwrap();
            let before = element(&ui);
            assert_eq!((before.kind, before.label.as_str()), ("toggle", label));
            assert!(!before.disabled && !before.hidden);
            assert!(act.tip(false).is_some());
            let mut expected = ui.prefs.clone();
            expected.toggle(t, true);
            ui.requests.clear();
            if touch {
                assert!(ui.activate(act.id()));
                frame(&mut ui);
            } else {
                click(&mut ui, act);
            }
            assert!(matches!(ui.requests[..], [Request::Prefs]));
            assert_eq!(ui.prefs, expected);
            assert_eq!(element(&ui).on, !before.on);
        }
    }
}

/// Where the system or the GPU has no way to make them, the switch does nothing.
#[test]
fn pictures_between_are_closed_where_they_are_missing() {
    let act = Act::Toggle(Toggle::Interpolate);
    let missing = interface().no_interpolation;
    assert!(!missing.is_empty());
    for why in [missing, ""] {
        let mut ui = interface();
        ui.no_interpolation = why;
        ui.settings();
        frame(&mut ui);
        let element = ui.all_elements().into_iter().find(|e| e.id == act.id()).unwrap();
        assert_eq!(element.disabled, !why.is_empty());
        assert!(ui.tree.nodes.iter().any(|n| n.action == Some(act)));
    }
}

/// Also above the wheels of a time on a tablet, and where the settings are
/// higher than the window. What gets the keyboard is not behind it.
#[test]
fn the_settings_can_be_closed_without_scrolling() {
    for (width, height, touch, keyboard) in [(1133., 744., true, 0.), (1133., 744., true, 320.), (744., 1133., true, 320.), (874., 402., true, 0.), (1440., 810., false, 0.), (1000., 560., false, 0.)] {
        let mut ui = interface();
        ui.resize(Window { width, height, scale: 2. }, touch, [0.; 4]);
        ui.settings();
        ui.covered = keyboard;
        frame(&mut ui);
        frame(&mut ui);
        let area = |ui: &Interface, a| ui.tree.nodes.iter().find(|n| n.action == Some(a)).unwrap().area();
        let ([_, y, _, h], [_, top, _, tall]) = (area(&ui, Act::Done), area(&ui, Act::Sheet));
        assert!(y >= top && y + h <= top + tall && y + h <= height - keyboard, "{width}x{height} {keyboard}: {y} {h}, {top} {tall}");
        // It stays there to the very end.
        ui.scroll(Act::Sheet, 5000.);
        frame(&mut ui);
        frame(&mut ui);
        let end = area(&ui, Act::Done);
        assert!((end[1] - y).abs() < 1., "{width}x{height} {keyboard}: {y} {end:?}");
        let debug = area(&ui, Act::Toggle(Toggle::Debug));
        assert!(debug[1] + debug[3] <= area(&ui, Act::Foot)[1], "{width}x{height}: {debug:?}");
        if !touch {
            ui.scrolls.remove(&Act::Sheet);
            frame(&mut ui);
            let mut seen = Vec::new();
            for _ in 0..50 {
                key(&mut ui, Key::Tab);
                frame(&mut ui);
                // Behind the last one it leaves the window for a moment.
                let Some(at) = ui.ring else { continue };
                let ([_, y, _, h], foot) = (area(&ui, at), area(&ui, Act::Foot)[1]);
                assert!(at == Act::Done || y + h <= foot + 1., "{at:?} {y} {h} {foot}");
                seen.push(at);
            }
            assert!([Act::Toggle(Toggle::Debug), Act::Report(Kind::Problem), Act::Report(Kind::Improvement), Act::Done].iter().all(|a| seen.contains(a)), "{seen:?}");
        }
        click(&mut ui, Act::Done);
        assert!(ui.open.is_none());
    }
}

/// The button which stays at the lower end can hide who will read it. A press
/// then only shows that, and the next one goes on.
#[test]
fn a_problem_is_not_told_before_the_note_is_seen() {
    for (width, height) in [(667., 375.), (320., 568.)] {
        let mut ui = interface();
        ui.resize(Window { width, height, scale: 2. }, true, [0.; 4]);
        ui.settings();
        frame(&mut ui);
        let area = |ui: &Interface, a| ui.tree.nodes.iter().find(|n| n.action == Some(a)).unwrap().area();
        // Its name can be seen, but not the lower half.
        let ([_, y, _, h], foot) = (area(&ui, Act::Report(Kind::Problem)), area(&ui, Act::Foot)[1]);
        ui.scroll(Act::Sheet, y + h / 2. - foot);
        frame(&mut ui);
        let ([x, y, _, h], foot) = (area(&ui, Act::Report(Kind::Problem)), area(&ui, Act::Foot)[1]);
        assert!(y + 20. < foot && y + h > foot + 10., "{width}: {y} {h} {foot}");
        click_at(&mut ui, x + 20., y + 15.);
        frame(&mut ui);
        assert!(ui.requests.is_empty(), "{width}");
        let ([x, y, _, h], foot) = (area(&ui, Act::Report(Kind::Problem)), area(&ui, Act::Foot)[1]);
        assert!(y + h <= foot, "{width}: {y} {h} {foot}");
        click_at(&mut ui, x + 20., y + 15.);
        assert!(matches!(ui.requests[..], [Request::Report(Kind::Problem)]), "{width}");
    }
}

/// As Chrome does it: a press on the name beside a switch gives the keyboard
/// to the sheet, and only the click gives it to the switch. A sheet shows the
/// ring of the button which opened it, also if that has lost it by then.
#[test]
fn names_of_switches_and_openers_keep_the_rules_of_the_ring() {
    let mut ui = interface();
    let point = |ui: &mut Interface, phase, x, y| {
        ui.event(Event::Point { phase, id: 1, x, y, touch: false });
    };
    click(&mut ui, Act::Settings);
    let act = Act::Toggle(crate::act::Toggle::Roads);
    let [l, t, w, h] = ui.tree.nodes[ui.place(act).unwrap()].area();
    let middle = t + h / 2.;
    point(&mut ui, Phase::Down, l + 40., middle);
    assert_eq!(has(&ui), None);
    point(&mut ui, Phase::Up, 2., 2.);
    frame(&mut ui);
    assert_eq!(has(&ui), None);
    key(&mut ui, Key::Tab);
    assert_eq!(has(&ui), Some((Act::CloseSheet, true)));
    click_at(&mut ui, l + 40., middle);
    assert_eq!(has(&ui), Some((act, false)));
    key(&mut ui, Key::Escape);
    // The switch itself takes it at once.
    click(&mut ui, Act::Settings);
    point(&mut ui, Phase::Down, l + w - 25., middle);
    assert_eq!(has(&ui), Some((act, false)));
    point(&mut ui, Phase::Up, 2., 2.);
    key(&mut ui, Key::Escape);

    for (shown, keyed) in [(true, false), (false, false), (true, true)] {
        (ui.ring, ui.unseen, ui.keyed) = (None, !shown, keyed);
        ui.help();
        assert_eq!(has(&ui), Some((Act::CloseSheet, shown)));
        ui.shut();
    }
}

/// As in the page: a second finger makes it a gesture, whichever leaves first.
#[test]
fn two_fingers_on_the_map_pick_no_station() {
    let mut ui = interface();
    let at = |phase, id, x, y| Event::Point { phase, id, x, y, touch: true };
    let hits = |ui: &Interface, x: f32, y: f32| ui.map_at(x, y) && {
        let [l, t, ..] = ui.place;
        ui.map.at(f64::from(x - l), f64::from(y - t), true).is_some_and(|h| (h.route, h.stop) != (ui.pick.route, ui.pick.stop))
    };
    let spots = (0..60).flat_map(|i| (0..40).map(move |j| (i as f32 * 20., j as f32 * 20.)));
    let (x, y) = spots.into_iter().find(|&(x, y)| hits(&ui, x, y)).expect("another station");
    let free = (0..40).map(|j| (x, j as f32 * 20.)).find(|&(x, b)| ui.map_at(x, b) && (b - y).abs() > 60.).unwrap();
    let before = (ui.pick.route, ui.pick.stop);
    for first in [1, 2] {
        ui.event(at(Phase::Down, 1, free.0, free.1));
        ui.event(at(Phase::Down, 2, x, y));
        for id in [first, 3 - first] {
            let (x, y) = if id == 2 { (x, y) } else { free };
            ui.event(at(Phase::Up, id, x, y));
        }
        assert_eq!((ui.pick.route, ui.pick.stop), before);
    }
    ui.event(at(Phase::Down, 1, x, y));
    ui.event(at(Phase::Up, 1, x, y));
    assert_ne!((ui.pick.route, ui.pick.stop), before);
}

#[test]
fn rain_and_snow_have_an_amount() {
    let mut ui = interface();
    ui.falling = |weather, percent| format!("{weather} {percent}");
    click(&mut ui, Act::Settings);
    let bar = |ui: &Interface| ui.tree.nodes.iter().find(|n| n.action == Some(Act::Slide(Bar::Fall))).map(|n| n.area());
    for (weather, falls) in [(0, false), (2, true), (1, false), (3, true), (4, false)] {
        click(&mut ui, Act::Weather(weather));
        assert_eq!(bar(&ui).is_some(), falls, "{weather}");
    }
    click(&mut ui, Act::Weather(3));
    let [x, y, w, h] = bar(&ui).unwrap();
    click_at(&mut ui, x + w - 9., y + h / 2.);
    assert_eq!((ui.prefs.fall, ui.prefs.volume), (100., Prefs::default().volume));
    let told = ui.elements().into_iter().find(|e| e.label == "비와 눈의 양").unwrap();
    assert_eq!((told.kind, &*told.value), ("range", "snow 100"));
    // Kept while another weather hides it.
    click(&mut ui, Act::Weather(0));
    click(&mut ui, Act::Weather(2));
    assert_eq!(ui.prefs.fall, 100.);
}

#[test]
fn a_radio_that_is_off_has_no_volume() {
    let mut ui = interface();
    click(&mut ui, Act::Settings);
    let bar = |ui: &Interface| ui.tree.nodes.iter().any(|n| n.action == Some(Act::Slide(Bar::Radio)));
    assert!(bar(&ui) && ui.prefs.trains);
    let radio = ui.all_elements().into_iter().find(|e| e.label == "열차 무전").unwrap().id;
    ui.show(radio);
    frame(&mut ui);
    click(&mut ui, Act::Toggle(Toggle::Radio));
    assert!(!bar(&ui) && !ui.prefs.radio && ui.prefs.trains);
    ui.show(radio);
    frame(&mut ui);
    click(&mut ui, Act::Toggle(Toggle::Radio));
    assert!(bar(&ui) && ui.prefs.ordered());
    // The voice has the slider. Without both nothing is ordered.
    let mut press = |label: &str| {
        let id = ui.all_elements().into_iter().find(|e| e.label == label).unwrap().id;
        ui.show(id);
        frame(&mut ui);
        let act = if label == "관제 음성" { Toggle::RadioVoice } else { Toggle::RadioCaptions };
        click(&mut ui, Act::Toggle(act));
        (bar(&ui), ui.prefs.ordered())
    };
    assert_eq!(press("관제 음성"), (false, true));
    assert_eq!(press("관제 자막"), (false, false));
    assert_eq!(press("관제 음성"), (true, true));
}

/// The bars for the lever show it at once in its size and its place, also
/// before a trip, and one button takes both back.
#[test]
fn the_lever_is_shown_while_its_size_changes() {
    for (width, height) in [(393., 852.), (852., 393.), (320., 568.)] {
        let mut ui = interface();
        ui.resize(Window { width, height, scale: 2. }, true, [0.; 4]);
        click(&mut ui, Act::Settings);
        let words = |ui: &Interface| {
            let says = |n: &&crate::core::layout::Node<Act>| matches!(&n.content, Content::Text(items) if items.iter().flat_map(|i| &i.chars).collect::<String>() == "비상");
            ui.tree.nodes.iter().filter(says).count()
        };
        let area = |ui: &Interface, act| ui.tree.nodes.iter().find(|n| n.action == Some(act)).unwrap().area();
        let slide = |ui: &mut Interface, bar, v: f32| {
            let id = ui.all_elements().into_iter().find(|e| e.kind == "range" && e.label == match bar { Bar::Lever => "마스콘 크기", Bar::Pad => "이동 단추 크기", _ => "마스콘 위치" }).unwrap().id;
            ui.show(id);
            frame(ui);
            let [l, t, w, h] = area(ui, Act::Slide(bar));
            for phase in [Phase::Down, Phase::Up] {
                ui.event(Event::Point { phase, id: 1, x: l + 8. + (w - 16.) * v, y: t + h / 2., touch: true });
                frame(ui);
            }
        };
        assert_eq!((ui.prefs.lever_size, words(&ui)), (140., 0));
        slide(&mut ui, Bar::Lever, 1.);
        assert_eq!((ui.prefs.lever_size, words(&ui)), (220., 1), "{width}x{height}");
        assert!(ui.requests.iter().any(|r| matches!(r, Request::Prefs)));
        // The picture lies over the end of the bar and does not take it away.
        slide(&mut ui, Bar::Lever, 0.95);
        assert_eq!(ui.prefs.lever_size, 213.);
        slide(&mut ui, Bar::LeverPlace, 0.5);
        assert_eq!(ui.prefs.lever_place, 0.5);
        assert_eq!(crate::prefs::Prefs::read(&ui.prefs.write()), ui.prefs);
        assert!(ui.prefs.plain_sizes() && !ui.prefs.plain_sizes());
        assert_eq!((ui.prefs.lever_size, ui.prefs.lever_place), (140., 0.));
        // The buttons to walk show in the same way, and not with the lever.
        let runs = |ui: &Interface| usize::from(ui.tree.nodes.iter().filter(|n| n.style.z == 110).count() == 7);
        assert_eq!((ui.prefs.pad_size, runs(&ui)), (100., 0));
        slide(&mut ui, Bar::Lever, 0.5);
        slide(&mut ui, Bar::Pad, 1.);
        assert_eq!((ui.prefs.pad_size, runs(&ui), words(&ui)), (200., 1, 0), "{width}x{height}");
        assert_eq!(crate::prefs::Prefs::read(&ui.prefs.write()), ui.prefs);
        assert!(ui.prefs.plain_sizes() && ui.prefs.pad_size == 100.);
        for _ in 0..200 {
            frame(&mut ui);
        }
        assert_eq!((words(&ui), runs(&ui)), (0, 0));
    }
    // With a mouse there is no such lever.
    let mut ui = interface();
    click(&mut ui, Act::Settings);
    assert!(ui.tree.nodes.iter().all(|n| n.action != Some(Act::Slide(Bar::Lever))));
}

/// A tablet has to be turned by hand, a phone turns by itself.
#[test]
fn a_tablet_asks_to_be_turned() {
    for (width, height, asks) in [(744., 1133., [true, false]), (1133., 744., [false, true]), (393., 852., [false; 2]), (852., 393., [false; 2])] {
        let mut ui = interface();
        ui.resize(Window { width, height, scale: 2. }, true, [0.; 4]);
        for (turn, asks) in ["landscape", "portrait"].into_iter().zip(asks) {
            ui.prefs.turn = turn.into();
            assert_eq!(ui.ask_to_turn(), asks, "{width}x{height} {turn}");
        }
        ui.prefs.turn = "auto".into();
        assert!(!ui.ask_to_turn());
    }
}

/// The way of the lever is chosen from a list, is stored, and shows on the
/// lever and in the instructions.
#[test]
fn the_way_of_the_lever_can_be_chosen() {
    for (width, height, touch) in [(393., 852., true), (852., 393., true), (320., 568., true), (1280., 800., false)] {
        let mut ui = interface();
        ui.resize(Window { width, height, scale: 2. }, touch, [0.; 4]);
        click(&mut ui, Act::Settings);
        assert!(!ui.prefs.pull_power);
        let list = Act::Choose(Choice::Notch);
        ui.show(list.id());
        frame(&mut ui);
        let shown = |ui: &Interface| ui.all_elements().into_iter().find(|e| e.id == list.id()).unwrap();
        assert!(shown(&ui).label.contains("노치 방향"), "{:?}", shown(&ui));
        click(&mut ui, list);
        click(&mut ui, Act::Option(1));
        assert!(ui.prefs.pull_power && ui.requests.iter().any(|r| matches!(r, Request::Prefs)), "{width}x{height}");
        assert!(crate::prefs::Prefs::read(&ui.prefs.write()).pull_power);
        // Nothing sticks out of the sheet.
        let area = |act| ui.tree.nodes.iter().find(|n| n.action == Some(act)).unwrap().area();
        let (sheet, field) = (area(Act::Sheet), area(list));
        assert!(field[0] >= sheet[0] && field[0] + field[2] <= sheet[0] + sheet[2], "{width}x{height}: {field:?} {sheet:?}");
        if let Some((lever, _)) = ui.thumbs() {
            assert!(lever.at(5.) > lever.at(-8.));
        }
        // Beside it, where a device is turned, how the screen turns.
        assert_eq!(shows(&ui, Act::Choose(Choice::Turn)), touch);
        for (i, turn) in [(1, "landscape"), (2, "portrait"), (0, "auto")].into_iter().filter(|_| touch) {
            click(&mut ui, Act::Choose(Choice::Turn));
            click(&mut ui, Act::Option(i));
            assert_eq!(crate::prefs::Prefs::read(&ui.prefs.write()).turn, turn, "{width}x{height}");
        }
    }
    assert!(!crate::prefs::Prefs::read("{}").pull_power);
}

/// The longest names and all four figures, after more than two hours.
fn long_trip() -> (crate::touch::trip::Journey, crate::touch::trip::Trip, crate::touch::trip::Scene) {
    use crate::touch::trip::{Radio, Score};
    let all: serde_json::Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let mut journey: crate::touch::trip::Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let mut trip: crate::touch::trip::Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    (journey.line.name, journey.origin) = ("경의·중앙선".into(), "디지털미디어시티".into());
    let last = journey.last();
    journey.stations[last].name = "동대문역사문화공원".into();
    (trip.distance, trip.elapsed) = (123_456., 7_530.);
    trip.results = vec![Score { name: "회기".into(), error: 0., score: 100., automatic: false }];
    trip.radio = Some(Radio { text: String::new(), driver: false, since: 99., open: false, count: 1, score: Some(100.) });
    (journey, trip, serde_json::from_value(all["show"].clone()).unwrap())
}

/// Beside its name or below it, no figure of the pause covers another text,
/// and the last button stays in sight.
#[test]
fn long_names_leave_the_figures_of_the_pause() {
    use crate::desk::Layer;
    let (journey, trip, scene) = long_trip();
    for (width, height, insets) in [(568., 320., [0.; 4]), (640., 360., [0.; 4]), (667., 375., [0.; 4]), (852., 393., [0., 59., 21., 59.]), (320., 568., [20., 0., 0., 0.])] {
        for layer in [Layer::Pause, Layer::Finish] {
            let mut ui = interface();
            ui.resize(Window { width, height, scale: 2. }, true, insets);
            ui.trip();
            let view = View { journey: &journey, trip: &trip, scene: &scene, layer: Some(layer) };
            for _ in 0..2 {
                let now = ui.now + 16.;
                ui.frame(now, 43200., Some(&view));
            }
            let all = ui.elements();
            let find = |label: &str| all.iter().find(|e| e.label.contains(label)).unwrap_or_else(|| panic!("{width}x{height} {layer:?} {label}: {all:#?}")).rect;
            let texts = [if layer == Layer::Pause { "일시 정지" } else { "동대문역사문화공원 도착" }, "디지털미디어시티", "123.46", "125:30", "정차 점수", "무전"].map(find);
            // No unit falls below its number.
            assert!((texts[2][3] - texts[3][3]).abs() < 1. && (texts[2][1] - texts[3][1]).abs() < 1., "{width}x{height} {layer:?}: {:?} {:?}", texts[2], texts[3]);
            for (i, a) in texts.iter().enumerate() {
                assert!(a[0] >= 0. && a[0] + a[2] <= width, "{width}x{height} {layer:?}: {a:?}");
                for b in &texts[i + 1..] {
                    let apart = a[0] + a[2] <= b[0] + 0.5 || b[0] + b[2] <= a[0] + 0.5 || a[1] + a[3] <= b[1] + 0.5 || b[1] + b[3] <= a[1] + 0.5;
                    assert!(apart, "{width}x{height} {layer:?}: {a:?} {b:?}");
                }
            }
            if height <= 440. {
                let tell = all.iter().find(|e| e.id == Act::Tell(Kind::Improvement).id()).unwrap();
                assert!(!tell.hidden && tell.rect[1] + tell.rect[3] <= height, "{width}x{height} {layer:?}: {:?}", tell.rect);
            }
            // The whole board, down to its last line, without scrolling.
            let last = find("비공식");
            let board = all.iter().find(|e| e.id == Act::Board.id()).map_or(height, |b| b.rect[1] + b.rect[3]);
            assert!(last[1] + last[3] <= board.min(height), "{width}x{height} {layer:?}: {last:?} {board}");
        }
    }
}

fn plain_scene(folder: PathBuf) -> impl Fn(&mut Interface, Option<&View>, String) {
    move |ui: &mut Interface, view: Option<&View>, name: String| {
        let (w, h) = (ui.surface.width, ui.surface.height);
        // The whole picture anew, as the host puts it together.
        ui.painter.reset();
        if let Some(s) = &mut ui.small {
            s.hud.resize(s.hud.screen());
        }
        let now = ui.now + 16.;
        let mut rgb = vec![0u8; w * h * 3];
        for p in ui.frame(now, 43200., view) {
            let [l, t, r, b] = p.rect.map(|v| v as usize);
            for (row, y) in p.pixels.chunks_exact(((r - l) * 4).max(1)).zip(t..b) {
                for (q, x) in row.chunks_exact(4).zip(l..r) {
                    for c in 0..3 {
                        let ground = if y * 2 < h { [150., 175., 200.] } else { [96., 100., 98.] }[c];
                        rgb[(y * w + x) * 3 + c] = (f32::from(q[c]) + ground * (1. - f32::from(q[3]) / 255.)).min(255.) as u8;
                    }
                }
            }
        }
        std::fs::create_dir_all(&folder).unwrap();
        let file = std::io::BufWriter::new(std::fs::File::create(folder.join(name + ".png")).unwrap());
        let mut png = png::Encoder::new(file, w as u32, h as u32);
        png.set_color(png::ColorType::Rgb);
        png.write_header().unwrap().write_image_data(&rgb).unwrap();
    }
}

/// Pictures of the lever over a plain scene: LEVER_OUTPUT=<folder>. The name
/// tells the window, the size and the place in percent, and the hand.
#[test]
#[ignore = "그림"]
fn pictures_of_the_lever() {
    use crate::touch::trip::{Journey, Mode, Phase as Stage, Scene, Timing, Trip, View as Seen};
    let save = plain_scene(PathBuf::from(std::env::var_os("LEVER_OUTPUT").expect("LEVER_OUTPUT")));
    let all: serde_json::Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let mut trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let mut scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    (trip.phase, trip.notch, scene.view) = (Stage::Driving, -5, Seen::Cab);
    for (width, height, insets) in [(393., 852., [59., 0., 34., 0.]), (852., 393., [0., 59., 21., 59.]), (320., 568., [20., 0., 0., 0.]), (667., 375., [0.; 4])] {
        for (size, place, lefty) in [(80., 0., false), (100., 0., false), (140., 0., false), (220., 0., false), (140., 1., false), (220., 0., true)] {
            let mut ui = interface();
            ui.resize(Window { width, height, scale: 2. }, true, insets);
            (ui.prefs.lever_size, ui.prefs.lever_place, ui.prefs.lefty) = (size, place, lefty);
            scene.lefty = lefty;
            ui.trip();
            let view = View { journey: &journey, trip: &trip, scene: &scene, layer: None };
            for _ in 0..3 {
                let now = ui.now + 16.;
                ui.frame(now, 43200., Some(&view));
            }
            let name = format!("{width}x{height}-{size}-{}{}", place * 100., if lefty { "-왼손" } else { "" });
            save(&mut ui, Some(&view), name.clone());
            if size == 140. && place == 0. {
                let hud = ui.small().unwrap();
                let a = hud.spots().iter().find(|s| s.part == touch::Part::Handle(touch::Press::Brake)).unwrap().area;
                ui.event(Event::Point { phase: Phase::Down, id: 1, x: a.x + a.w / 2., y: a.y + a.h / 2., touch: true });
                save(&mut ui, Some(&view), name + "-잡음");
            }
        }
        for (size, seen) in [80., 100., 130., 200.].into_iter().flat_map(|size| [(size, Seen::Free), (size, Seen::Glide), (size, Seen::Passenger)]) {
            let mut ui = interface();
            ui.resize(Window { width, height, scale: 2. }, true, insets);
            ui.prefs.pad_size = size;
            (scene.lefty, scene.view) = (false, seen);
            (scene.glide.speed, scene.glide.height, scene.pace) = (10.9, 42., 40.);
            // With the longest times beside the buttons to walk.
            (scene.times, trip.mode, trip.phase) = (true, Mode::Ride, Stage::Open);
            let station = journey.stations[trip.target].name.clone();
            trip.timing = Some(Timing { station, stops: true, arrive: Some(43400.), dwell: Some(40.), close: Some(43425.), depart: Some(43430.), late: Some(72.), estimated: true });
            ui.trip();
            for _ in 0..3 {
                let now = ui.now + 16.;
                ui.frame(now, 43200., Some(&View { journey: &journey, trip: &trip, scene: &scene, layer: None }));
            }
            if size == 100. && seen == Seen::Free {
                let a = ui.small().unwrap().spots().iter().find(|s| s.part == touch::Part::Fly(touch::Fly::Run)).unwrap().area;
                ui.event(Event::Point { phase: Phase::Down, id: 1, x: a.x + a.w / 2., y: a.y + a.h / 2., touch: true });
            }
            save(&mut ui, Some(&View { journey: &journey, trip: &trip, scene: &scene, layer: None }), format!("이동-{width}x{height}-{size}-{seen:?}"));
        }
        (scene.times, trip.mode, trip.phase, trip.timing) = (false, Mode::Drive, Stage::Driving, None);
        for chosen in [None, Some(9)] {
            let mut ui = interface();
            ui.resize(Window { width, height, scale: 2. }, true, insets);
            ui.trip();
            ui.stations(line_three(), "3호선 · 오금행".into(), "#ef7c1c".into(), chosen);
            frame(&mut ui);
            frame(&mut ui);
            save(&mut ui, None, format!("역으로-{width}x{height}-{}", if chosen.is_some() { "고름" } else { "처음" }));
        }
        for layer in [crate::desk::Layer::Stops, crate::desk::Layer::Pause] {
            let mut ui = interface();
            ui.resize(Window { width, height, scale: 2. }, true, insets);
            scene.moves = true;
            ui.trip();
            save(&mut ui, Some(&View { journey: &journey, trip: &trip, scene: &scene, layer: Some(layer) }), format!("역으로-{width}x{height}-{layer:?}"));
            scene.moves = false;
        }
        for layer in [crate::desk::Layer::Pause, crate::desk::Layer::Finish] {
            let mut ui = interface();
            ui.resize(Window { width, height, scale: 2. }, true, insets);
            ui.trip();
            save(&mut ui, Some(&View { journey: &journey, trip: &trip, scene: &scene, layer: Some(layer) }), format!("운전-{width}x{height}-{layer:?}"));
        }
        {
            let mut ui = interface();
            ui.resize(Window { width, height, scale: 2. }, true, insets);
            ui.app = "0.1.0 (50)".into();
            ui.settings();
            frame(&mut ui);
            ui.show(Act::Report(Kind::Improvement).id());
            frame(&mut ui);
            save(&mut ui, None, format!("신고-{width}x{height}"));
            let id = ui.all_elements().into_iter().rfind(|e| e.label.contains("비공식")).unwrap().id;
            ui.show(id);
            frame(&mut ui);
            save(&mut ui, None, format!("앱정보-{width}x{height}"));
        }
        for (bar, name) in [(Bar::Lever, "마스콘 크기"), (Bar::Pad, "이동 단추 크기")] {
            let mut ui = interface();
            ui.resize(Window { width, height, scale: 2. }, true, insets);
            click(&mut ui, Act::Settings);
            let id = ui.all_elements().into_iter().find(|e| e.kind == "range" && e.label == name).unwrap().id;
            ui.show(id);
            frame(&mut ui);
            ui.slide_to(bar, 70.);
            frame(&mut ui);
            save(&mut ui, None, format!("{width}x{height}-설정-{name}"));
        }
    }
    let (far, done, plain) = long_trip();
    for (width, height) in [(568., 320.), (640., 360.), (667., 375.), (320., 568.)] {
        for layer in [crate::desk::Layer::Pause, crate::desk::Layer::Finish] {
            let mut ui = interface();
            ui.resize(Window { width, height, scale: 2. }, true, [0.; 4]);
            ui.trip();
            save(&mut ui, Some(&View { journey: &far, trip: &done, scene: &plain, layer: Some(layer) }), format!("긴이름-{width}x{height}-{layer:?}"));
        }
    }
    for (width, height) in [(1440., 900.), (900., 640.)] {
        let mut ui = interface();
        ui.resize(Window { width, height, scale: 1. }, false, [0.; 4]);
        (scene.view, scene.pace) = (Seen::Glide, 120.);
        ui.trip();
        save(&mut ui, Some(&View { journey: &journey, trip: &trip, scene: &scene, layer: None }), format!("맥-{width}x{height}-날기"));
        ui.stations(line_three(), "3호선 · 오금행".into(), "#ef7c1c".into(), Some(9));
        frame(&mut ui);
        save(&mut ui, None, format!("맥-{width}x{height}-역으로"));
        let mut ui = interface();
        ui.resize(Window { width, height, scale: 1. }, false, [0.; 4]);
        ui.app = "0.1.0 (50)".into();
        ui.settings();
        frame(&mut ui);
        ui.show(Act::Report(Kind::Improvement).id());
        frame(&mut ui);
        save(&mut ui, None, format!("맥-{width}x{height}-신고"));
        let id = ui.all_elements().into_iter().rfind(|e| e.label.contains("비공식")).unwrap().id;
        ui.show(id);
        frame(&mut ui);
        save(&mut ui, None, format!("맥-{width}x{height}-앱정보"));
        let mut ui = interface();
        ui.resize(Window { width, height, scale: 1. }, false, [0.; 4]);
        ui.trip();
        save(&mut ui, Some(&View { journey: &journey, trip: &trip, scene: &scene, layer: Some(crate::desk::Layer::Pause) }), format!("맥-{width}x{height}-Pause"));
    }
}
fn line_three() -> Vec<Place> {
    let names = ["대화", "주엽", "정발산", "마두", "백석", "대곡", "화정", "원당", "원흥", "삼송", "지축", "구파발", "연신내", "불광", "녹번", "홍제", "무악재", "독립문", "경복궁", "안국", "종로3가"];
    let by = |i| match i {
        3 => stations::By::Local,
        20 => stations::By::Next,
        _ => stations::By::Same,
    };
    names.into_iter().enumerate().map(|(index, name)| Place { index, name: name.into(), code: format!("{}", 309 + index), here: index == 6, by: by(index) }).collect()
}

/// The radio rang over the last row of the menu at Oksu. Check the very
/// first layout on opening, rotating each way and closing, for either hand.
#[test]
fn the_menu_leaves_the_radio_and_the_lever_clear() {
    use crate::touch::{Part as Key, Sheet as Panel, trip::{Mode, Phase as Stage, Radio, View as Seen}};
    let all: serde_json::Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let mut trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let mut scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    let call = "옥수역 무선 감도 점검입니다. 감도 어떻습니까? 이상.";
    trip.radio = Some(Radio { text: call.into(), driver: false, since: 0., open: true, count: 1, score: None });
    (trip.mode, trip.phase, scene.view) = (Mode::Drive, Stage::Driving, Seen::Cab);
    let picture = std::env::var_os("LEVER_OUTPUT").filter(|p| !p.is_empty()).map(|p| plain_scene(PathBuf::from(p)));
    let toggle = Key::Toggle(Panel::Menu);
    for (width, height, insets) in [(402., 874., [62., 0., 34., 0.]), (320., 568., [20., 0., 0., 0.])] {
        for lefty in [false, true] {
            let mut ui = interface();
            ui.prefs.radio_captions = true;
            (ui.prefs.lefty, scene.lefty) = (lefty, lefty);
            (scene.fullscreen, scene.turns) = (true, lefty);
            let view = View { journey: &journey, trip: &trip, scene: &scene, layer: None };
            let portrait = Window { width, height, scale: 2. };
            ui.resize(portrait, true, insets);
            ui.trip();
            let frame = |ui: &mut Interface, open: bool| {
                ui.frame(ui.now + 16., 43200., Some(&view));
                let hud = ui.fingers().unwrap();
                assert_eq!(hud.sheet(), open.then_some(Panel::Menu));
                let text = |n: &&crate::core::layout::Node<Act>| matches!(&n.content, Content::Text(items) if items.iter().flat_map(|i| &i.chars).collect::<String>().contains(call));
                let [x, y, w, h] = ui.tree.nodes.iter().rfind(text).expect("관제 자막").area();
                let tag = format!("{:?} left={lefty} open={open}: {x} {y} {w} {h}", (ui.window.width, ui.window.height));
                assert!(w > 0. && h > 0. && x >= 0. && y >= 0. && x + w <= ui.window.width && y + h <= ui.window.height, "{tag}");
                for s in hud.spots().iter().filter(|s| s.sheet || matches!(s.part, Key::Lever | Key::Answer | Key::Handle(_))) {
                    let a = s.area;
                    assert!(x + w <= a.x || x >= a.right() || y + h <= a.y || y >= a.bottom(), "{tag} {:?}", s.part);
                }
                let can_tap = |part| {
                    let a = hud.spots().iter().find(|s| s.part == part && s.enabled).unwrap_or_else(|| panic!("{tag} {part:?}")).area;
                    assert_eq!(hud.at(a.x + a.w / 2., a.y + a.h / 2.).map(|s| s.part), Some(part), "{tag}");
                };
                can_tap(Key::Answer);
                can_tap(toggle);
                can_tap(Key::Handle(touch::Press::Brake));
                if open {
                    for part in [Key::Settings, Key::Help, Key::Fullscreen, Key::HideInstruments] {
                        can_tap(part);
                    }
                }
                y
            };
            ui.frame(ui.now + 16., 43200., Some(&view));
            let closed = frame(&mut ui, false);
            ui.small.as_mut().unwrap().hud.tap(toggle, ui.now);
            assert!(frame(&mut ui, true) > closed);
            if let Some(save) = &picture {
                save(&mut ui, Some(&view), format!("menu-61-{width}x{height}-{}", if lefty { "left" } else { "right" }));
            }
            ui.resize(Window { width: height, height: width, scale: 2. }, true, [0., insets[0], 0., insets[0]]);
            frame(&mut ui, true);
            ui.resize(portrait, true, insets);
            assert!(frame(&mut ui, true) > closed);
            ui.small.as_mut().unwrap().hud.tap(toggle, ui.now);
            assert_eq!(frame(&mut ui, false), closed);
        }
    }
}
