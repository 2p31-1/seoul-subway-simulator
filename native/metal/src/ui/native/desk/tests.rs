//! Against the pictures and boxes which scripts/desk-reference.mjs saved
//! from Chromium.
//!
//!     DESK_REFERENCE=<folder> cargo test -p seoul-ui -- --ignored --nocapture desk
//!
//! DESK_STATES narrows the states, DESK_OUTPUT receives pictures.
use super::*;
use crate::core::{check, paint::Painter};
use serde_json::Value;

/// Choosing a camera: the letters go from grey to white within 0.16 s, the
/// icon is orange at once. Letting go of it the icon has the colour of the
/// letters again and follows them.
#[test]
fn the_icon_of_a_camera_does_not_lag_behind() {
    use crate::canvas::color::Color;
    use crate::core::{Picture, layout::Content};
    let all: Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    let window = Window { width: 1440., height: 810., scale: 1. };
    let mut hands = Hands::default();
    hands.animate(true);
    let mut look = |view: View, act: Act| {
        hands.step(1. / 60.);
        let scene = Scene { view, ..scene.clone() };
        let show = Show { journey: &journey, trip: &trip, scene: &scene, bare: false, layer: None, scroll: None, board: 0., touch: false, insets: [0.; 4], message: 0., mute_radio: false, sample: false, talk: None, lever: None };
        let mut tree = frame(window, &show, &mut hands);
        hands.tint(&mut tree);
        let n = tree.nodes.iter().find(|n| n.action == Some(act)).unwrap();
        let (mut icon, mut text) = (Color::BLACK, Color::BLACK);
        for &c in &n.children {
            match &tree.nodes[c].content {
                Content::Picture(Picture::Drawing { shapes, .. }) => icon = shapes[0].stroke.as_ref().unwrap().color,
                Content::Text(items) => text = items[0].style.color,
                _ => (),
            }
        }
        (icon, text)
    };
    let (amber, grey) = (css("#ffbd59"), css("#b0becc"));
    let drone = Act::View(View::Drone);
    assert_eq!(look(View::Cab, drone), (grey, grey));
    look(View::Drone, drone);
    let (icon, text) = look(View::Drone, drone);
    assert_eq!(icon, amber);
    assert!(text != grey && text != WHITE);
    for _ in 0..12 {
        look(View::Drone, drone);
    }
    assert_eq!(look(View::Drone, drone), (amber, WHITE));
    look(View::Cab, drone);
    let (icon, text) = look(View::Cab, drone);
    assert!(icon == text && text != grey && text != WHITE, "{icon:?} {text:?}");
}

/// The panel behind an announcement is as tall as its lines, also when the
/// text is only a little too long for one.
#[test]
fn an_announcement_stays_on_its_panel() {
    use crate::core::layout::Content;
    let all: Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    let window = Window { width: 393., height: 852., scale: 2. };
    let mut most = 0;
    for letters in 1..80 {
        let caption = "This train is bound for Ogeum, Ogeum. Thank you. The doors are on your right. Mind".chars().take(letters).collect();
        let scene = Scene { caption, ..scene.clone() };
        let show = Show { journey: &journey, trip: &trip, scene: &scene, bare: false, layer: None, scroll: None, board: 0., touch: true, insets: [59., 0., 34., 0.], message: 0., mute_radio: false, sample: false, talk: None, lever: None };
        let tree = frame(window, &show, &mut Hands::default());
        let said = |n: &&crate::core::layout::Node<Act>| matches!(&n.content, Content::Text(items) if items.iter().flat_map(|i| &i.chars).collect::<String>() == scene.caption);
        let n = tree.nodes.iter().filter(said).last().unwrap();
        let tall: f32 = n.lines.iter().map(|l| l.height).sum();
        assert!((n.size().1 - tall - 16.).abs() < 3., "{}: {} {tall}", scene.caption, n.size().1);
        most = most.max(n.lines.len());
    }
    assert_eq!(most, 2);
}

/// Time of the frames in which the report of an accident comes up over the
/// buttons of the replay, the first of all with everything still to be made.
#[test]
#[ignore = "시간 측정"]
fn report_cost() {
    use crate::touch::trip::{Cause, Fault};
    let all: Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let mut trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    trip.fault = Some(Fault { cause: Cause::Overspeed, position: 1000., speed: 93., limit: 60. });
    for (width, height, scale, touch) in [(402., 874., 3., true), (874., 402., 3., true), (1440., 810., 2., false)] {
        let window = Window { width, height, scale };
        let mut all = [const { Vec::new() }; 3];
        for _ in 0..7 {
            let (mut hands, mut painter) = (Hands::default(), Painter::default());
            let mut surface = check::surface(width, height, scale);
            for (times, layer) in all.iter_mut().zip([None, Some(Layer::Incident), Some(Layer::Incident)]) {
                let show = Show { journey: &journey, trip: &trip, scene: &scene, bare: touch, layer, scroll: None, board: 0., touch, insets: [0.; 4], message: 0., mute_radio: false, sample: false, talk: None, lever: None };
                hands.focus = layer.map(|_| Act::Rewind);
                if layer.is_none() {
                    let show = Show { layer: Some(Layer::Incident), ..show };
                    painter.prepare(&frame(window, &show, &mut Hands::default()), f64::from(scale), [surface.width as i32, surface.height as i32]);
                    std::thread::sleep(std::time::Duration::from_millis(80));
                }
                let start = check::spent();
                let tree = frame(window, &show, &mut hands);
                painter.paint(&tree, f64::from(scale), &mut surface);
                times.push(check::spent() - start);
            }
        }
        let line = all.map(|mut t| {
            t.sort_by(f64::total_cmp);
            format!("{:.1} / {:.1}", t[0], t[3])
        });
        println!("{width}x{height}@{scale} 최소 / 중앙: 연출 {} · 결과 창 {} · 다음 {} ms (CPU)", line[0], line[1], line[2]);
    }
}

/// Shadows made ahead by another thread change nothing.
#[test]
fn a_report_prepared_ahead_looks_the_same() {
    use crate::touch::trip::{Cause, Fault};
    let all: Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let mut trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    trip.fault = Some(Fault { cause: Cause::Overspeed, position: 1000., speed: 93., limit: 60. });
    for (width, height, scale, touch) in [(402., 874., 3., true), (1440., 810., 2., false)] {
        let window = Window { width, height, scale };
        let draw = |ahead: bool| {
            let (mut painter, mut surface) = (Painter::default(), check::surface(width, height, scale));
            for layer in [None, Some(Layer::Incident)] {
                let show = Show { journey: &journey, trip: &trip, scene: &scene, bare: touch, layer, scroll: None, board: 0., touch, insets: [0.; 4], message: 0., mute_radio: false, sample: false, talk: None, lever: None };
                if ahead && layer.is_none() {
                    let show = Show { layer: Some(Layer::Incident), ..show };
                    painter.prepare(&frame(window, &show, &mut Hands::default()), f64::from(scale), [surface.width as i32, surface.height as i32]);
                }
                painter.paint(&frame(window, &show, &mut Hands::default()), f64::from(scale), &mut surface);
            }
            surface
        };
        assert!(draw(true).pixels() == draw(false).pixels(), "{width}x{height}");
    }
}

/// The words of the control room lie below those of the station, inside the
/// window, with one button to answer.
#[test]
fn an_order_has_its_panel_and_its_button() {
    use crate::{core::layout::Content, touch::trip::Radio};
    let all: Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let mut trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let mut scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    trip.mode = Mode::Drive;
    let text = "여기는 관제, 앞 열차가 늦어져 다음 역에서 삼십 초 동안 기다린 뒤 신호를 확인하고 출발해 주세요.";
    trip.radio = Some(Radio { text: text.into(), driver: false, since: 1., open: true, count: 1, score: None });
    for (width, height, small) in [(1440., 900., false), (700., 480., false), (393., 852., true), (320., 568., true), (568., 320., true)] {
        for caption in ["", "이번 역은 종로3가, 종로3가역입니다."] {
            for (branches, message, lefty) in [(0, 0., false), (2, 0., false), (2, 0., true), (0, 130., false)] {
                scene.lefty = lefty;
                scene.caption = caption.into();
                scene.branches = vec!["구로 분기 · 신창행".into(); branches];
                let lever = small.then(|| crate::touch::Lever::new(&crate::touch::Screen::new(width, height, 2., [0.; 4]), lefty).area);
                let window = Window { width, height, scale: 2. };
                let show = Show { journey: &journey, trip: &trip, scene: &scene, bare: small, layer: None, scroll: None, board: 0., touch: small, insets: [0.; 4], message, mute_radio: false, sample: false, talk: None, lever };
                let tree = frame(window, &show, &mut Hands::default());
                let find = |words: &str| {
                    let said = |n: &&crate::core::layout::Node<Act>| matches!(&n.content, Content::Text(items) if items.iter().flat_map(|i| &i.chars).collect::<String>().contains(words));
                    tree.nodes.iter().filter(said).last().map(|n| (n.area(), n.lines.iter().map(|l| l.height).sum::<f32>()))
                };
                let name = format!("{width}x{height} {caption} {branches}");
                let ([x, y, w, h], tall) = find("여기는 관제").unwrap();
                assert!(x >= 0. && x + w <= width && y + h <= height, "{name}: {x} {y} {w} {h}");
                assert!((h - tall - 16.).abs() < 3., "{name}: 글이 판을 넘친다 {h} {tall}");
                if small && height == 568. {
                    // No room above the lever, which is 60 wide and 6 from the edge.
                    assert!(if lefty { x >= 66. } else { x + w <= width - 66. }, "{name}: 주간제어기를 덮는다 {x} {w}");
                } else {
                    let beside = lever.is_some_and(|l| if lefty { x >= l.right() } else { x + w <= l.x });
                    assert!(beside || (x + w / 2. - width / 2.).abs() < 1., "{name}: 가운데도 주간제어기 옆도 아니다");
                }
                assert!(y >= message, "{name}: 알림에 가린다");
                if small && height == 568. && branches > 0 {
                    assert!(caption.is_empty() || find(caption).is_none(), "{name}: 둘을 놓을 자리가 없다");
                } else if !caption.is_empty() {
                    let ([_, top, _, high], _) = find(caption).unwrap();
                    assert!(top + high <= y, "{name}: 안내방송과 겹친다");
                }
                let button = tree.nodes.iter().find(|n| n.action == Some(Act::Answer));
                assert_eq!(button.is_some(), !small, "{name}");
                assert!(button.is_none_or(|b| b.area()[1] >= y + h), "{name}");
            }
        }
    }
}

/// The card with the times stays inside its corner in every window.
#[test]
fn the_card_has_room_for_the_timetable() {
    use crate::{core::layout::Content, touch::trip::Timing};
    let all: Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let mut trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let mut scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    scene.times = true;
    let stop = Timing { station: "디지털미디어시티".into(), stops: true, arrive: Some(43400.), dwell: Some(30.), close: Some(43425.), depart: Some(43430.), late: Some(72.), estimated: true };
    for mode in [Mode::Drive, Mode::Ride] {
        trip.mode = mode;
        for timing in [stop.clone(), Timing { stops: false, ..stop.clone() }] {
            trip.timing = Some(timing);
            for (width, height) in [(1440., 900.), (1024., 700.), (800., 600.), (640., 400.), (640., 1000.)] {
                let show = Show { journey: &journey, trip: &trip, scene: &scene, bare: false, layer: None, scroll: None, board: 0., touch: false, insets: [0.; 4], message: 0., mute_radio: false, sample: false, talk: None, lever: None };
                let tree = frame(Window { width, height, scale: 1. }, &show, &mut Hands::default());
                let card = tree.nodes.iter().find(|n| n.action == Some(Act::Line)).unwrap().area();
                let written = |n: &crate::core::layout::Node<Act>| match &n.content {
                    Content::Text(items) => items.iter().flat_map(|i| &i.chars).collect::<String>(),
                    _ => String::new(),
                };
                let name = format!("{width}x{height} {mode:?}");
                let late = tree.nodes.iter().find(|n| written(n) == "1분 12초 늦음").unwrap_or_else(|| panic!("{name}")).area();
                println!("{name}: {card:?} {late:?}");
                assert!(late[0] >= card[0] && late[0] + late[2] <= card[0] + card[2] && late[1] + late[3] <= card[1] + card[3], "{name}: {card:?} {late:?}");
                assert!(card[1] + card[3] <= 0.5 * height, "{name}: {card:?}");
                if height > 500. {
                    assert!(card[1] + card[3] < 0.3 * height, "{name}: {card:?}");
                }
            }
        }
    }
}

/// Passengers read the control room only where they would hear it.
#[test]
fn passengers_follow_the_radio_in_the_cab() {
    use crate::{core::layout::Content, touch::trip::Radio};
    let all: Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let mut trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let mut scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    trip.radio = Some(Radio { text: "여기는 관제".into(), driver: false, since: 1., open: false, count: 1, score: None });
    for (mode, view, shown) in [(Mode::Ride, View::Cab, true), (Mode::Ride, View::Passenger, false), (Mode::Drive, View::Exterior, true)] {
        (trip.mode, scene.view) = (mode, view);
        let show = Show { journey: &journey, trip: &trip, scene: &scene, bare: false, layer: None, scroll: None, board: 0., touch: false, insets: [0.; 4], message: 0., mute_radio: false, sample: false, talk: None, lever: None };
        let tree = frame(Window { width: 1440., height: 900., scale: 1. }, &show, &mut Hands::default());
        let said = |n: &crate::core::layout::Node<Act>| matches!(&n.content, Content::Text(items) if items.iter().flat_map(|i| &i.chars).collect::<String>().contains("여기는 관제"));
        assert_eq!(tree.nodes.iter().any(said), shown, "{mode:?} {view:?}");
    }
}

/// The list for the control room lies inside every window, with a digit for
/// each of its rows.
#[test]
fn the_list_for_the_control_room_fits() {
    use crate::touch::trip::{Talk, Topic};
    let all: Value = serde_json::from_str(include_str!("../../touch/gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let mut trip: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    trip.mode = Mode::Drive;
    let topics = (0..12).map(|id| Topic { id, label: "통과 승인 요청".into(), report: id >= 8 }).collect();
    trip.talk = Some(Talk { busy: false, topics });
    for (width, height) in [(1440., 900.), (1024., 700.), (640., 400.), (640., 1000.)] {
        for (reports, first, count) in [(false, 0, 8), (true, 8, 4)] {
            let show = Show { journey: &journey, trip: &trip, scene: &scene, bare: false, layer: None, scroll: None, board: 0., touch: false, insets: [0.; 4], message: 0., mute_radio: false, sample: false, talk: Some(reports), lever: None };
            let tree = frame(Window { width, height, scale: 1. }, &show, &mut Hands::default());
            let rows: Vec<_> = tree.nodes.iter().filter(|n| matches!(n.action, Some(Act::Topic(_) | Act::TopicPage))).collect();
            assert_eq!((rows.len(), rows[0].action), (count + 1, Some(Act::Topic(first))));
            for n in rows {
                let [x, y, w, h] = n.area();
                assert!(x >= 0. && x + w <= width && y >= 0. && y + h <= height, "{width}x{height}: {x} {y} {w} {h}");
            }
        }
    }
}

/// Lines which follow each other push the subtitles below the last one. What
/// is beside them, or reaches too far down, does not.
#[test]
fn subtitles_go_below_every_line_they_would_cover() {
    let words = [100., 62., 300., 34.];
    let lines = [[10., 58., 180., 14.], [10., 75., 180., 14.], [10., 92., 180., 14.]];
    assert_eq!(shift(words, &lines, 0., 6., 100.), 50.);
    assert_eq!(shift(words, &lines, 1., 6., 100.), 50.);
    // The end of a line at the edge counts, one further away does not.
    assert_eq!(shift(words, &[[10., 75., 60., 14.]], 0., 6., 100.), 0.);
    // Under a sheet they stay, and half way up there is nothing in between.
    assert_eq!(shift(words, &[[0., 0., 500., 400.]], 1., 6., 100.), 0.);
    assert_eq!(shift(words, &[[10., 0., 180., 16.]], 0.5, 6., 100.), -20.);
    assert_eq!(shift(words, &[], 1., 6., 100.), -56.);
    // Rows of branches on a small phone reach further down. Without a free
    // place above that they cover the first a little, not all of the next.
    let rows = [[10., 70., 200., 44.], [10., 120., 200., 44.]];
    assert_eq!(shift(words, &rows, 0., 6., 100.), 0.);
    assert_eq!(shift(words, &rows, 0., 6., 200.), 108.);
}

/// Without a free place subtitles leave the button and cover a short note.
#[test]
fn subtitles_do_not_hide_a_button() {
    let (times, note, button) = ([10., 100., 180., 40.], [80., 168., 105., 23.], [90., 197., 85., 35.]);
    let by = super::shift([46., 98., 150., 35.], &[times, note, button], 0., 6., 100.);
    let y = 98. + by;
    assert!(y >= times[1] + times[3] && y + 35. <= button[1], "{y}");
}
