//! Against the pictures and boxes which scripts/touch-reference.mjs saved
//! from Chromium.
//!
//!     TOUCH_REFERENCE=<folder> cargo test --release -- --ignored --nocapture touch
//!
//! TOUCH_STATES narrows the states, TOUCH_OUTPUT receives pictures.
use super::{
    Command, Kind, Part, Pointer, Press, Screen, Sheet, TouchHud, Way,
    draw::{Area, Draw, rgba},
    frame::{Cue, Frame, Pose, build},
    reading, visible_share,
    trip::{Journey, Phase, Scene, Trip, View},
};
use crate::canvas::surface::Surface;
use serde_json::Value;
use std::path::{Path, PathBuf};

fn number(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.) as f32
}
struct Case {
    journey: Journey,
    trip: Trip,
    scene: Scene,
    screen: Screen,
    pose: Pose,
    boxes: Value,
}
fn load(file: &Path) -> Case {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
    let show = &v["show"];
    let trip: Trip = serde_json::from_value(v["trip"].clone()).unwrap();
    let insets = std::array::from_fn(|i| number(&v["insets"][i]));
    let mut screen = Screen::new(number(&v["size"][0]), number(&v["size"][1]), v["scale"].as_f64().unwrap_or(2.) as f32, insets);
    screen.whole_points = true;
    screen.contrast = v["contrast"] == true;
    let sheet = match show["sheet"].as_str() {
        Some("views") => Some(Sheet::Views),
        Some("cab") => Some(Sheet::Cab),
        Some("menu") => Some(Sheet::Menu),
        _ => None,
    };
    // The web adds them as they come up.
    let scene: Scene = serde_json::from_value(show.clone()).unwrap();
    let mut cues: Vec<Cue> = Cue::ALL.into_iter().filter(|c| sheet != Some(Sheet::Cab) && c.due(&trip, &scene)).collect();
    let place = |c: &Cue| {
        let id = ["#reverser", "#changeover", "#door", "#ato", "#answer", "#wiper"][Cue::ALL.iter().position(|a| a == c).unwrap()];
        v["boxes"].as_array().unwrap().iter().position(|e| e["n"].as_str().unwrap().contains(id))
    };
    cues.sort_by_key(place);
    let pose = Pose {
        awake: show["awake"] == true,
        sheet,
        cues,
        gripped: show["gripped"] == true,
        knob: if trip.notch == -9 { -10. } else { trip.notch as f32 },
        ..Pose::default()
    };
    let journey: Journey = serde_json::from_value(v["journey"].clone()).unwrap();
    Case { journey, trip, scene, screen, pose, boxes: v["boxes"].clone() }
}
impl Case {
    fn frame(&self) -> Frame {
        let read = reading::read(&self.journey, &self.trip, &self.scene);
        build(&self.screen, &self.journey, &self.trip, &self.scene, &read, &self.pose)
    }
    fn surface(&self) -> Surface {
        let s = &self.screen;
        Surface::new((s.width * s.scale) as usize, (s.height * s.scale) as usize)
    }
}

/// Texts with their boxes, in both cases from the first font of the list.
fn web_texts(v: &Value) -> Vec<(String, [f32; 4])> {
    let mut hidden = None;
    let mut out = Vec::new();
    for e in v.as_array().unwrap() {
        let (d, name) = (e["d"].as_u64().unwrap(), e["n"].as_str().unwrap());
        if hidden.is_some_and(|h| d <= h) {
            hidden = None;
        }
        // Text only for screen readers, and the toast outside.
        if name.contains(".unseen") || name.contains("#toast") || name.contains("#capture-credit") {
            hidden = Some(d);
        }
        if hidden.is_none() && name.starts_with('"') {
            let b = e["b"].as_array().unwrap();
            out.push((name.trim_matches('"').replace(' ', ""), std::array::from_fn(|i| number(&b[i]))));
        }
    }
    out
}
fn own_texts(f: &Frame) -> Vec<(String, [f32; 4])> {
    f.draws
        .iter()
        .filter_map(|d| match d {
            Draw::Text { label, x, y, .. } => {
                let (ascent, height) = label.face;
                let text: String = label.text.replace(' ', "");
                Some((text, [*x, y - ascent, label.width, height]))
            }
            _ => None,
        })
        .collect()
}
const LABELS: [&str; 22] = [
    "운전실", "객실", "창가", "외부", "전방", "열차위치", "드론", "걷기", "날기", "자동문", "전조등", "안개등",
    "제동보조", "일시정지", "배속", "소리", "지도", "정차역", "설정", "도움말", "전체화면", "계기숨김",
];
/// Positions of texts which differ, and texts on one side only.
fn differences(case: &Case, f: &Frame) -> Vec<String> {
    let mut own = own_texts(f);
    let mut out = Vec::new();
    // A sheet hides these without removing them.
    let covered = matches!(case.pose.sheet, Some(Sheet::Views | Sheet::Cab));
    // Labels of tiles are generated content there, without a box.
    own.retain(|o| !LABELS.contains(&&*o.0) || o.1[3] != 14.);
    // The mark of the neutral zone hides behind the knob.
    let mut coast = case.trip.notch == 0;
    for (text, b) in web_texts(&case.boxes) {
        if b[3] == 0. || text == "N" && std::mem::take(&mut coast) {
            continue;
        }
        let cut: String = text.clone();
        let near = own
            .iter()
            .enumerate()
            .filter(|(_, o)| o.0 == cut || o.0.chars().count() > 20 && o.0.starts_with(&cut))
            .min_by(|p, q| {
                let far = |o: &[f32; 4]| (o[0] - b[0]).abs() + (o[1] - b[1]).abs();
                far(&p.1.1).total_cmp(&far(&q.1.1))
            })
            .map(|(i, _)| i);
        match near {
            Some(i) => {
                let o = own.remove(i).1;
                // Trailing spaces and wrapped lines measure differently.
                if (o[0] - b[0]).abs() > 0.06 || (o[1] - b[1]).abs() > 0.06 {
                    out.push(format!("{text}: 웹 {b:?} 앱 {o:?}"));
                }
            }
            // A wrapped text has one box there and a label per line here.
            None if own.iter().any(|o| text.starts_with(&o.0)) => {
                let part = |o: &(String, [f32; 4])| {
                    // The record there ends after 24 letters.
                    (text.contains(&o.0) || text.chars().count() > 16) && (b[1] - 1. ..b[1] + b[3]).contains(&o.1[1])
                };
                let lines: Vec<_> = own.iter().filter(|o| part(o)).map(|o| o.1).collect();
                own.retain(|o| !part(o));
                let Some(top) = lines.first() else {
                    if covered {
                        continue;
                    }
                    out.push(format!("{text}: 앱에 없음 {b:?}"));
                    continue;
                };
                let (x, y) = (lines.iter().map(|l| l[0]).fold(f32::MAX, f32::min), top[1]);
                if (x - b[0]).abs() > 0.06 || (y - b[1]).abs() > 0.06 {
                    out.push(format!("{text}: 웹 {b:?} 앱 {lines:?}"));
                }
            }
            None if covered => (),
            None => out.push(format!("{text}: 앱에 없음 {b:?}")),
        }
    }
    // Drawings, but not the bar below the speed.
    let icons: Vec<[f32; 4]> = f
        .draws
        .iter()
        .filter_map(|d| match d {
            Draw::Icon { area: a, .. } => Some([a.x, a.y, a.w, a.h]),
            _ => None,
        })
        .collect();
    for e in case.boxes.as_array().unwrap().iter().filter(|e| e["n"].as_str().unwrap().starts_with("svg")) {
        let b: [f32; 4] = std::array::from_fn(|i| number(&e["b"][i]));
        if b[3] > 4. && !covered && !icons.iter().any(|o| (0..4).all(|i| (o[i] - b[i]).abs() < 0.06)) {
            let near = icons.iter().min_by(|p, q| {
                let far = |o: &[f32; 4]| (o[0] - b[0]).abs() + (o[1] - b[1]).abs();
                far(p).total_cmp(&far(q))
            });
            out.push(format!("그림: 웹 {b:?} 앱 {near:?}"));
        }
    }
    out.extend(own.into_iter().map(|(t, b)| format!("{t}: 웹에 없음 {b:?}")));
    out
}
fn picture(path: &Path) -> (usize, usize, Vec<u8>) {
    let file = std::io::BufReader::new(std::fs::File::open(path).unwrap());
    let mut reader = png::Decoder::new(file).read_info().unwrap();
    let mut data = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut data).unwrap();
    assert_eq!(info.color_type, png::ColorType::Rgba);
    (info.width as usize, info.height as usize, data)
}
/// Both over a mid tone, as a scene is.
const SCENE: [f32; 3] = [96., 112., 128.];
fn over(p: &[u8], straight: bool) -> [f32; 3] {
    let a = f32::from(p[3]) / 255.;
    std::array::from_fn(|i| f32::from(p[i]) * if straight { a } else { 1. } + SCENE[i] * (1. - a))
}
fn save(path: &Path, w: usize, h: usize, rgb: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut png = png::Encoder::new(file, w as u32, h as u32);
    png.set_color(png::ColorType::Rgb);
    png.set_compression(png::Compression::Fast);
    png.write_header().unwrap().write_image_data(rgb).unwrap();
}

#[test]
#[ignore = "Chromium 기준 폴더가 필요함"]
fn matches_chromium() {
    let root = PathBuf::from(std::env::var_os("TOUCH_REFERENCE").expect("TOUCH_REFERENCE 기준 폴더"));
    let only = std::env::var("TOUCH_STATES").unwrap_or_default();
    let only: Vec<&str> = only.split(',').filter(|s| !s.is_empty()).collect();
    let mut folders: Vec<_> = std::fs::read_dir(&root).unwrap().map(|f| f.unwrap().path()).filter(|p| p.is_dir()).collect();
    folders.sort();
    let (mut cases, mut bad) = (0u32, 0);
    // The scene must keep 90% of the screen; 95% while driving is the aim.
    let (mut low, mut short) = (Vec::new(), Vec::new());
    let mut least = std::collections::BTreeMap::<String, [(f64, String); 3]>::new();
    let mut worst: Vec<(f32, String)> = Vec::new();
    let (mut gap, mut spent) = (0f64, 0f64);
    for folder in folders {
        let device = folder.file_name().unwrap().to_string_lossy().into_owned();
        let mut files: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|f| f.unwrap().path()).collect();
        files.retain(|f| {
            let n = f.file_name().unwrap().to_string_lossy().into_owned();
            n.ends_with(".json") && !n.ends_with(".styles.json")
        });
        files.sort();
        for file in files {
            let state = file.file_stem().unwrap().to_string_lossy().into_owned();
            if !only.is_empty() && !only.iter().any(|o| state == *o || format!("{device}/{state}") == *o) {
                continue;
            }
            let case = load(&file);
            let frame = case.frame();
            let mut surface = case.surface();
            let start = std::time::Instant::now();
            super::draw::Painter::default().paint(&frame.draws, (case.screen.scale, case.screen.grid()), &mut surface);
            spent += start.elapsed().as_secs_f64() * 1000.;
            let (w, h, web) = picture(&file.with_extension("png"));
            let own = surface.pixels();
            assert_eq!(own.len(), web.len(), "{device} {state}");
            let mut far = 0;
            let mut sum = [0f64; 2];
            let mut sheet = Vec::new();
            for (a, b) in web.chunks_exact(4).zip(own.chunks_exact(4)) {
                let (p, q) = (over(a, true), over(b, false));
                let d = (0..3).map(|i| (p[i] - q[i]).abs()).fold(0., f32::max);
                far += usize::from(d > 48.);
                sum[0] += f64::from(a[3]);
                sum[1] += f64::from(b[3]);
                sheet.push((p, q));
            }
            if let Some(out) = std::env::var_os("TOUCH_OUTPUT") {
                let mut rgb = Vec::with_capacity(w * h * 9);
                for row in sheet.chunks_exact(w) {
                    rgb.extend(row.iter().flat_map(|p| p.0.map(|v| v as u8)));
                    rgb.extend(row.iter().flat_map(|p| p.1.map(|v| v as u8)));
                    rgb.extend(row.iter().flat_map(|p| [0, 1, 2].map(|i| ((p.0[i] - p.1[i]).abs() * 4.).min(255.) as u8)));
                }
                save(&Path::new(&out).join(&device).join(format!("{state}.png")), w * 3, h, &rgb);
            }
            let sheet_open = case.pose.sheet == Some(Sheet::Cab);
            let share = |v: f64| 100. - v / 255. / (w * h) as f64 * 100.;
            gap = gap.max((share(sum[0]) - share(sum[1])).abs());
            let list = differences(&case, &frame);
            cases += 1;
            bad += usize::from(!list.is_empty());
            let part = far as f32 / (w * h) as f32 * 100.;
            // The web squeezes the pill which ends the automatic operation
            // to less than its text. Here the text keeps its padding.
            if !case.trip.ato || sheet_open {
                worst.push((part, format!("{device} {state}")));
            }
            if !list.is_empty() {
                println!("{device} {state}: 글자 차이 {}, 크게 다른 화소 {part:.3}%", list.len());
                list.iter().take(8).for_each(|d| println!("    {d}"));
            }
            // Warnings and choices may take more.
            let cue = |c| case.pose.cues.contains(&c);
            let calm = !case.screen.contrast && !case.trip.over_limit && !cue(Cue::Changeover) && case.scene.branches.is_empty();
            if calm && case.pose.sheet.is_none() {
                let driving = case.trip.phase == Phase::Driving;
                let seen = share(sum[1]);
                if seen < 90. {
                    low.push(format!("{device} {state} {seen:.2}"));
                } else if driving && !case.pose.awake && seen < 95. {
                    short.push(format!("{device} {state} {seen:.2}"));
                }
                let of = least.entry(device.clone()).or_insert_with(|| std::array::from_fn(|_| (100., String::new())));
                let of = &mut of[if case.pose.awake { 2 } else { usize::from(!driving) }];
                if seen < of.0 {
                    *of = (seen, state.clone());
                }
            }
        }
    }
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("{cases}개 화면, 글자 위치가 다른 화면 {bad}개, 가시 비율 최대 차이 {gap:.3}%p");
    println!("처음 그리기 평균 {:.2} ms", spent / f64::from(cases));
    worst.iter().take(12).for_each(|(p, n)| println!("  크게 다른 화소 {p:.3}% {n}"));
    for (device, [driving, other, awake]) in &least {
        println!("  가시 비율 최소 {device}: 주행 {:.2}% {}, 그 밖 {:.2}% {}, 보조 표시 {:.2}% {}", driving.0, driving.1, other.0, other.1, awake.0, awake.1);
    }
    println!("경고, 주행 중 목표 95% 미만: {short:?}");
    println!("가시 비율 미달(90%): {low:?}");
    assert_eq!(bad, 0);
    assert!(low.is_empty(), "{low:?}");
    assert!(worst[0].0 < 0.15, "{:?}", worst[0]);
}

/// Against the engine of iPhones, which rounds other lengths than Chromium:
/// how far the lines of text stand apart, in points.
///
///     node scripts/touch-reference.mjs OUT --webkit --scale 3
#[test]
#[ignore = "WebKit 기준 폴더가 필요함"]
fn stands_like_webkit() {
    let root = PathBuf::from(std::env::var_os("WEBKIT_REFERENCE").expect("WEBKIT_REFERENCE 기준 폴더"));
    let files = std::fs::read_dir(&root).unwrap().flat_map(|d| std::fs::read_dir(d.unwrap().path()).unwrap());
    let mut files: Vec<_> = files.map(|f| f.unwrap().path()).filter(|f| f.extension().is_some_and(|e| e == "json")).collect();
    files.sort();
    let mut apart: Vec<([f32; 2], String)> = Vec::new();
    let mut lone = 0;
    for file in &files {
        let mut case = load(file);
        case.screen.whole_points = false;
        let mut own: Vec<_> = case.frame().draws.iter().filter_map(|d| match d {
            Draw::Text { label, x, y, .. } => Some((label.text.replace(' ', ""), [*x, *y], label.width)),
            _ => None,
        }).collect();
        for (text, b) in web_texts(&case.boxes) {
            // The mark of the lever and the letter on its knob are both an N,
            // which the width tells apart.
            // The boxes there end at the ascent of the first font, not rounded:
            // Barlow Condensed for the speed, else Inter.
            let up = b[3] * if b[3] > 40. { 1. / 1.2 } else { 0.8007 };
            let at = [b[0], b[1] + up];
            let far = |o: &(String, [f32; 2], f32)| (o.1[0] - at[0]).abs() + (o.1[1] - at[1]).abs();
            let near = (0..own.len()).filter(|&i| own[i].0 == text && (own[i].2 - b[2]).abs() < 1.).min_by(|&i, &j| far(&own[i]).total_cmp(&far(&own[j])));
            if b[3] == 0. {
                continue;
            }
            let Some(i) = near else {
                lone += 1;
                continue;
            };
            let o = own.remove(i);
            let name = file.strip_prefix(&root).unwrap().with_extension("");
            apart.push(([o.1[0] - at[0], o.1[1] - at[1]], format!("{} {text} 폭 {:.2}/{:.2}", name.display(), b[2], o.2)));
        }
    }
    assert!(!apart.is_empty());
    for (k, (way, limit)) in [("가로", 0.5), ("세로", 1.)].into_iter().enumerate() {
        apart.sort_by(|a, b| b.0[k].abs().total_cmp(&a.0[k].abs()));
        let n = apart.len();
        let within = |v: f32| 100. * apart.iter().filter(|a| a.0[k].abs() <= v).count() as f32 / n as f32;
        println!("{way}: 글 {n}개, 1/3pt 안 {:.1}%, 2/3pt 안 {:.1}%, 1pt 안 {:.1}%", within(0.34), within(0.67), within(1.));
        let mut seen = std::collections::HashSet::new();
        for (d, what) in apart.iter().filter(|a| seen.insert(a.1.split(' ').nth(1).unwrap().to_owned())).take(14) {
            println!("  {:+.2} {what}", d[k]);
        }
        assert!(apart[0].0[k].abs() < limit, "{way} {:?}", apart[0]);
    }
    println!("{}개 화면, 짝이 없는 글 {lone}개", files.len());
}

/// The same fingers as on the web controls: scripts/touch-reference.mjs
/// recorded its requests and its state after every event.
#[test]
fn gestures_match_the_web() {
    let all: Value = serde_json::from_str(include_str!("gestures.json")).unwrap();
    let journey: Journey = serde_json::from_value(all["journey"].clone()).unwrap();
    let first: Trip = serde_json::from_value(all["trip"].clone()).unwrap();
    let scene: Scene = serde_json::from_value(all["show"].clone()).unwrap();
    let mut checked = 0;
    for (n, run) in all["runs"].as_array().unwrap().iter().enumerate() {
        let mut trip = first.clone();
        let mut hud = TouchHud::new(Screen::new(393., 852., 2., [0.; 4]), 0.);
        hud.still = true;
        hud.follow(trip.phase);
        hud.update(&journey, &trip, &scene, 0.);
        let calls = std::cell::RefCell::new(Vec::<String>::new());
        let apply = |hud: &mut TouchHud, trip: &mut Trip| {
            for c in std::mem::take(&mut hud.commands) {
                let way = |w| if w == Way::Power { ("power", 1) } else { ("brake", -1) };
                let notch = |trip: &mut Trip, n: i32| {
                    trip.notch = n.clamp(-9, 5);
                    trip.ato = false;
                };
                match c {
                    Command::Notch(v) => {
                        calls.borrow_mut().push(format!("notch {v}"));
                        notch(trip, v);
                    }
                    Command::Hold(w) | Command::Step(w) => {
                        let (name, by) = way(w);
                        let from = if trip.ato { 0 } else { trip.notch };
                        calls.borrow_mut().push(format!("{} {name}", if c == Command::Hold(w) { "press" } else { "step" }));
                        notch(trip, from + by);
                    }
                    Command::Release => calls.borrow_mut().push("release".into()),
                    Command::EmergencyHint => calls.borrow_mut().push("hint".into()),
                    Command::Tap(_) | Command::Fly(..) | Command::Steer { .. } => (),
                }
            }
        };
        for (i, e) in run.as_array().unwrap().iter().enumerate() {
            let time = e["t"].as_f64().unwrap();
            while let Some(at) = hud.due(time).filter(|&at| at <= time) {
                hud.update(&journey, &trip, &scene, at);
                apply(&mut hud, &mut trip);
                hud.update(&journey, &trip, &scene, at);
            }
            let part = match e["on"].as_str().unwrap_or("") {
                "power" => Some(Part::Handle(Press::Power)),
                "neutral" => Some(Part::Handle(Press::Neutral)),
                "brake" => Some(Part::Handle(Press::Brake)),
                "emergency" => Some(Part::Handle(Press::Emergency)),
                "views" => Some(Part::Toggle(Sheet::Views)),
                "cab" => Some(Part::Toggle(Sheet::Cab)),
                "menu" => Some(Part::Toggle(Sheet::Menu)),
                "drone" => Some(Part::View(View::Drone)),
                "door-auto" => Some(Part::AutoDoors),
                "sound" => Some(Part::Sound),
                "settings" => Some(Part::Settings),
                _ => None,
            };
            let (x, y) = match part {
                // An empty place in the scene.
                None => (150., 330.),
                Some(p) => {
                    // A disabled part is the bare lever.
                    let own = |s: &&super::Spot| s.part == p || p == Part::Handle(Press::Power) && s.name.starts_with("역행");
                    let spot = hud.spots().iter().find(own);
                    let a = spot.unwrap_or_else(|| panic!("{n}.{i} {p:?}")).area;
                    (a.x + a.w / 2., a.y + a.h / 2.)
                }
            };
            let id = e["id"].as_u64().unwrap_or(0);
            let dy = number(&e["dy"]);
            let mut send = |kind, y| {
                hud.pointer(&Pointer { kind, id, x, y, time }, &trip);
                apply(&mut hud, &mut trip);
            };
            match e["do"].as_str().unwrap() {
                "down" => send(Kind::Down, y),
                "move" => send(Kind::Move, y + dy),
                "up" => send(Kind::Up, y + dy),
                "lost" => send(Kind::Cancel, y + dy),
                "tap" => {
                    send(Kind::Down, y);
                    send(Kind::Up, y);
                }
                "cancel" => {
                    hud.cancel();
                    apply(&mut hud, &mut trip);
                }
                "set" => {
                    let set = &e["set"];
                    trip.phase = serde_json::from_value(set["phase"].clone()).unwrap();
                    trip.ato = set["ato"] == true;
                    trip.ato_available = set["atoAvailable"] == true;
                    trip.reverser = number(&set["reverser"]) as i32;
                    hud.follow(trip.phase);
                }
                _ => (),
            }
            hud.update(&journey, &trip, &scene, time);
            apply(&mut hud, &mut trip);
            let cues: Vec<_> = hud.pose.cues.iter().map(|c| format!("{c:?}").to_lowercase()).collect();
            let sheet = hud.sheet().map_or(String::new(), |s| format!("{s:?}").to_lowercase());
            let state = format!(
                "{}|{}|{}|{}|{}|{sheet}|{}",
                calls.borrow().join(","),
                trip.notch,
                i32::from(hud.pose.awake),
                i32::from(hud.pose.gripped),
                i32::from(hud.pose.arming.is_some()),
                cues.join(",")
            );
            assert_eq!(state, e["want"].as_str().unwrap(), "{n}번 동작 {i}: {e}");
            calls.borrow_mut().clear();
            checked += 1;
        }
    }
    println!("동작 {checked}개");
}

fn at(hud: &TouchHud, part: Part) -> (f32, f32) {
    let a = hud.spots().iter().find(|s| s.part == part).unwrap().area;
    (a.x + a.w / 2., a.y + a.h / 2.)
}
fn example() -> (Journey, Trip, Scene) {
    let all: Value = serde_json::from_str(include_str!("gestures.json")).unwrap();
    let part = |k: &str| all[k].clone();
    (
        serde_json::from_value(part("journey")).unwrap(),
        serde_json::from_value(part("trip")).unwrap(),
        serde_json::from_value(part("show")).unwrap(),
    )
}

#[test]
fn one_thumb_brakes_while_the_other_looks_around() {
    let (j, t, scene) = example();
    let mut hud = TouchHud::new(Screen::new(393., 852., 3., [59., 0., 34., 0.]), 0.);
    hud.update(&j, &t, &scene, 0.);
    let (x, y) = at(&hud, Part::Handle(Press::Brake));
    let p = |kind, id, x, y, time| Pointer { kind, id, x, y, time };
    assert!(hud.pointer(&p(Kind::Down, 1, x, y, 10.), &t));
    assert!(!hud.pointer(&p(Kind::Down, 2, 100., 300., 20.), &t), "장면은 카메라 몫");
    // The finger leaves the lever sideways and keeps it.
    assert!(hud.pointer(&p(Kind::Move, 1, 100., y + 39., 30.), &t));
    assert!(!hud.pointer(&p(Kind::Move, 2, 200., 300., 40.), &t));
    assert!(!hud.pointer(&p(Kind::Up, 2, x, y, 50.), &t), "레버 위에서 떼도 카메라 몫");
    assert_eq!(hud.commands, [Command::Notch(-3)]);
}

/// As in the page, where one place is kept for all fingers on the scene.
#[test]
fn the_last_finger_on_the_scene_tells_a_tap() {
    let (j, t, scene) = example();
    for (moved, awake) in [(0., true), (60., false)] {
        let mut hud = TouchHud::new(Screen::new(393., 852., 3., [59., 0., 34., 0.]), 0.);
        hud.update(&j, &t, &scene, 9000.);
        assert!(!hud.awake());
        let mut p = |kind, id, y, time| hud.pointer(&Pointer { kind, id, x: 200., y, time }, &t);
        p(Kind::Down, 1, 300., 9010.);
        p(Kind::Down, 2, 400., 9020.);
        p(Kind::Move, 2, 400. + moved, 9030.);
        p(Kind::Up, 2, 400. + moved, 9040.);
        p(Kind::Up, 1, 300., 9050.);
        assert_eq!(hud.awake(), awake);
    }
}

/// Everything within reach of a thumb, on every device and in every state.
#[test]
fn buttons_are_large_and_the_lever_stays_free() {
    let (j, mut t, mut scene) = example();
    t.phase = Phase::Closed;
    t.ato_available = true;
    let branches = vec!["구로 분기 · 신창행".to_string(), "구로 분기 · 서동탄행".to_string()];
    for (w, h, insets) in [
        (320., 568., [0.; 4]),
        (568., 320., [0.; 4]),
        (375., 667., [20., 0., 0., 0.]),
        (393., 852., [59., 0., 34., 0.]),
        (852., 393., [0., 59., 21., 59.]),
        (667., 375., [0.; 4]),
        (932., 430., [0., 59., 21., 59.]),
        (744., 1133., [24., 0., 20., 0.]),
        (1366., 1024., [24., 0., 20., 0.]),
        // Small windows of the Mac.
        (640., 480., [0.; 4]),
        (899., 700., [0.; 4]),
        (1280., 540., [0.; 4]),
    ] {
        for (lefty, view) in [false, true].into_iter().flat_map(|l| [View::Cab, View::Drone, View::Free, View::Glide].map(|v| (l, v))) {
            (scene.lefty, scene.view) = (lefty, view);
            for sheet in [None, Some(Sheet::Views), Some(Sheet::Cab), Some(Sheet::Menu)] {
                let mut hud = TouchHud::new(Screen::new(w, h, 2., insets), 0.);
                hud.pose.sheet = sheet;
                scene.branches = if sheet.is_none() { branches.clone() } else { vec![] };
                hud.update(&j, &t, &scene, 0.);
                for a in hud.spots().iter().filter(|s| matches!(s.part, Part::Branch(_))) {
                    for b in hud.spots().iter().filter(|s| s.part != Part::Panel && s.part != a.part) {
                        // Their margins may touch.
                        let (p, q) = (a.area.grow(0., -4.), b.area);
                        let clear = p.right() <= q.x || p.x >= q.right() || p.bottom() <= q.y || p.y >= q.bottom();
                        assert!(clear, "{w}x{h} {view:?} 왼손 {lefty}: 분기 {p:?}와 {:?} {q:?}", b.part);
                    }
                }
                let mut numbers: Vec<_> = hud.spots().iter().filter(|s| s.part != Part::Panel).map(super::Spot::number).collect();
                numbers.sort_unstable();
                assert!(numbers.windows(2).all(|n| n[0] != n[1]), "{w}x{h} {sheet:?}: 같은 번호");
                let lever = hud.spots().iter().find(|s| s.part == Part::Lever).unwrap().area;
                for s in hud.spots().iter().filter(|s| s.part != Part::Lever && !matches!(s.part, Part::Handle(_))) {
                    let a = s.area;
                    let name = format!("{w}x{h} {view:?} {sheet:?} {:?} {a:?}", s.part);
                    let clear = a.right() <= lever.x || a.x >= lever.right() || a.bottom() <= lever.y || a.y >= lever.bottom();
                    assert!(clear, "레버와 겹침: {name}");
                    assert!(a.x >= 0. && a.right() <= w && a.y >= 0. && a.bottom() <= h, "화면 밖: {name}");
                    // Scrolling reveals the rest of a button that is cut.
                    if hud.frame.overflow == 0. && s.enabled {
                        // The narrowest phone has five tiles in a row.
                        assert!(a.w >= if w < 350. { 40. } else { 44. } && a.h >= 44., "작음: {name}");
                    }
                }
            }
        }
    }
}

/// The readings for developers keep clear of the frame counter and of all
/// that is drawn or pressed.
#[test]
fn the_debug_readings_have_their_own_place() {
    let (j, mut t, mut scene) = example();
    t.phase = Phase::Closed;
    t.ato_available = true;
    let readings = [
        "프레임 95% 16.9 · 99% 21.4 · 최대 104 ms",
        "20 ms 넘음 12/600 · GPU 95% 14.2 · CPU 99% 11.8 ms",
        "화질 자동 3/6+CPU · 1320×2868",
        "발열 매우 높음 · 메모리 1480 MB (남음 1900 MB)",
        "앱 1.0 (45)",
        "수도권 전철 1호선 · 신창행 · 동대문역사문화공원 → 신길온천",
        "위치 123456 m · 시속 110.0 km",
    ];
    let plates = |hud: &TouchHud| -> Vec<(usize, Area)> {
        let fill = |(i, d): (usize, &Draw)| match d {
            Draw::Fill(a, _, c) if *c == rgba(0x08111cb8) => Some((i, *a)),
            _ => None,
        };
        hud.frame.draws.iter().enumerate().filter_map(fill).collect()
    };
    let mut wrong = Vec::new();
    for (w, h, insets) in [
        (320., 568., [0.; 4]),
        (568., 320., [0.; 4]),
        (375., 667., [20., 0., 0., 0.]),
        (393., 852., [59., 0., 34., 0.]),
        (852., 393., [0., 59., 21., 59.]),
        (667., 375., [0.; 4]),
        (440., 956., [62., 0., 34., 0.]),
        (956., 440., [0., 62., 21., 62.]),
        (744., 1133., [24., 0., 20., 0.]),
        (1366., 1024., [24., 0., 20., 0.]),
    ] {
        for (lefty, view) in [false, true].into_iter().flat_map(|l| [View::Cab, View::Passenger, View::Drone, View::Free, View::Glide].map(|v| (l, v))) {
            (scene.lefty, scene.view) = (lefty, view);
            for (branches, now) in [(0, 0.), (0, 9000.), (2, 0.), (2, 9000.)] {
                scene.fps = Some("60 FPS".into());
                scene.branches = ["구로 분기 · 신창행", "구로 분기 · 서동탄행"][..branches].iter().map(ToString::to_string).collect();
                let mut hud = TouchHud::new(Screen::new(w, h, 2., insets), 0.);
                scene.debug = vec![];
                hud.update(&j, &t, &scene, now);
                assert!(plates(&hud).is_empty());
                let (plain, spots) = (hud.frame.draws.len(), hud.spots().len());
                scene.debug = readings.map(Into::into).to_vec();
                hud.update(&j, &t, &scene, now);
                let name = format!("{w}x{h} {view:?} 왼손 {lefty} 분기 {branches} {now}");
                let &[(at, plate)] = &plates(&hud)[..] else {
                    if branches == 0 || w.min(h) > 375. {
                        wrong.push(format!("{name}: 판이 없다"));
                    }
                    continue;
                };
                assert_eq!((at, hud.spots().len()), (plain, spots), "{name}: 다른 것은 그대로");
                assert!(plate.x >= insets[3] && plate.right() <= w - insets[1] && plate.bottom() <= h - insets[2], "{name}: 화면 밖 {plate:?}");
                let mut said = String::new();
                for d in &hud.frame.draws[at + 1..] {
                    let (Some(line), Draw::Text { label, .. }) = (d.line(), d) else { panic!("{name}: 글자뿐이다") };
                    assert!(line.x >= plate.x && line.right() <= plate.right() + 0.01 && line.y >= plate.y && line.bottom() <= plate.bottom(), "{name}: 판 밖 {}", label.text);
                    said += &label.text;
                }
                // Only small phones lose some, and only below two branches.
                let bare = |s: &str| s.replace(' ', "");
                let shown = readings.iter().filter(|r| bare(&said).contains(&bare(r))).count();
                if shown < readings.len() && (branches == 0 || w.min(h) > 375.) {
                    wrong.push(format!("{name}: {shown}줄만 보인다"));
                }
                for line in hud.frame.draws[..at].iter().filter_map(Draw::line).filter(|l| l.meets(plate)) {
                    wrong.push(format!("{name}: {plate:?} 글자 {line:?}"));
                }
                for s in hud.spots().iter().filter(|s| s.area.meets(plate)) {
                    wrong.push(format!("{name}: {plate:?} {:?} {:?}", s.part, s.area));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} 곳\n{}", wrong.len(), wrong.join("\n"));
    // Also without the instruments and in an accident, not over a sheet.
    let mut hud = TouchHud::new(Screen::new(393., 852., 3., [59., 0., 34., 0.]), 0.);
    hud.pose.sheet = Some(Sheet::Menu);
    hud.update(&j, &t, &scene, 0.);
    let sheet = hud.spots().iter().find(|s| s.part == Part::Panel).unwrap().area;
    assert!(plates(&hud).iter().all(|p| !p.1.meets(sheet)));
    hud.pose.sheet = None;
    scene.hidden = true;
    hud.update(&j, &t, &scene, 0.);
    assert_eq!(plates(&hud).len(), 1);
    assert!(hud.spots().iter().all(|s| !s.area.meets(plates(&hud)[0].1)));
    scene.hidden = false;
    t.phase = Phase::Derailed;
    hud.update(&j, &t, &scene, 0.);
    assert_eq!(plates(&hud).len(), 1);
}

#[test]
fn a_tall_sheet_scrolls_under_the_finger() {
    let (j, t, scene) = example();
    let mut hud = TouchHud::new(Screen::new(320., 440., 2., [0.; 4]), 0.);
    hud.pose.sheet = Some(Sheet::Cab);
    hud.update(&j, &t, &scene, 0.);
    assert!(hud.frame.overflow > 0.);
    let (x, y) = at(&hud, Part::SwapMode);
    let p = |kind, y, time| Pointer { kind, id: 1, x, y, time };
    hud.pointer(&p(Kind::Down, y, 1.), &t);
    hud.pointer(&p(Kind::Move, y - 20., 2.), &t);
    hud.pointer(&p(Kind::Up, y - 20., 3.), &t);
    // Ten points tell it from a tap.
    assert_eq!((hud.pose.scroll, hud.commands.len()), (10., 0));
    // Beyond its end it follows less, and comes back.
    hud.pointer(&p(Kind::Down, y, 1000.), &t);
    for i in 1..=10 {
        hud.pointer(&p(Kind::Move, y + 10. * i as f32, 1000. + 16. * f64::from(i)), &t);
    }
    assert!((-50. ..-20.).contains(&hud.pose.scroll), "{}", hud.pose.scroll);
    hud.pointer(&p(Kind::Up, y + 100., 1500.), &t);
    for i in 0..120 {
        hud.update(&j, &t, &scene, 1500. + 16. * f64::from(i));
    }
    assert!(hud.pose.scroll == 0. && hud.pan.is_none() && hud.commands.is_empty());
}

#[test]
fn only_the_changed_part_is_painted() {
    let (j, mut t, scene) = example();
    let mut hud = TouchHud::new(Screen::new(393., 852., 2., [59., 0., 34., 0.]), 0.);
    let mut s = Surface::new(786, 1704);
    hud.update(&j, &t, &scene, 0.);
    assert_eq!(hud.paint(&mut s), [[0, 0, 786, 1704]]);
    assert!(hud.paint(&mut s).is_empty());
    t.speed = 12.;
    hud.update(&j, &t, &scene, 10.);
    let parts = hud.paint(&mut s);
    assert!(parts.iter().all(|p| p[1] > 1200 && p[2] < 400), "{parts:?}");
    // The same picture as one painted at once.
    let mut whole = Surface::new(786, 1704);
    hud.painter.reset();
    hud.paint(&mut whole);
    let far = s.pixels().iter().zip(whole.pixels()).filter(|(a, b)| a.abs_diff(**b) > 2).count();
    assert_eq!(far, 0);
    assert!(visible_share(&whole) > 0.9);
}

/// Milliseconds this thread has computed, whatever else the machine does.
fn spent() -> f64 {
    unsafe extern "C" {
        fn clock_gettime_nsec_np(clock: i32) -> u64;
    }
    const CLOCK_THREAD_CPUTIME_ID: i32 = 16;
    unsafe { clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID) as f64 / 1e6 }
}
/// Cost of one frame, for the figures in the documentation.
#[test]
#[ignore = "시간 측정"]
fn frame_cost() {
    let (j, mut t, scene) = example();
    t.phase = Phase::Driving;
    t.position -= 400.;
    t.speed = 15.;
    let mut hud = TouchHud::new(Screen::new(393., 852., 3., [59., 0., 34., 0.]), -1e6);
    let mut s = Surface::new(1179, 2556);
    let (mut plan, mut paint) = (Vec::new(), Vec::new());
    for i in 0..300 {
        t.position += 0.25;
        t.elapsed += 1. / 60.;
        t.speed += 0.01;
        let start = spent();
        hud.update(&j, &t, &scene, f64::from(i) * 16.7);
        plan.push(spent() - start);
        let start = spent();
        hud.paint(&mut s);
        paint.push(spent() - start);
    }
    let first = paint[0];
    for list in [&mut plan, &mut paint] {
        list.sort_by(f64::total_cmp);
    }
    println!("배치 중앙값 {:.3} ms, 그리기 중앙값 {:.3} ms, 95% {:.3} ms, 처음 {first:.2} ms (CPU)", plan[150], paint[150], paint[285]);
}

/// Like the web the buttons take 0.16 s for the colours of a new state.
#[test]
fn buttons_change_their_state_softly() {
    let (journey, mut trip, scene) = example();
    (trip.phase, trip.speed, trip.reverser) = (Phase::Closed, 0., 0);
    let mut hud = TouchHud::new(Screen::new(393., 852., 2., [59., 0., 34., 0.]), 0.);
    let back = |hud: &TouchHud, way| {
        let (x, y) = at(hud, Part::Reverser(way));
        let inside = |a: &Area| a.contains(x, y) && a.w < 100.;
        hud.frame.draws.iter().rev().find_map(|d| match d {
            Draw::Fill(a, _, c) if inside(a) => Some(*c),
            _ => None,
        })
    };
    hud.update(&journey, &trip, &scene, 0.);
    let (on, off) = (back(&hud, 0), back(&hud, -1));
    assert_ne!(on, off);
    trip.reverser = -1;
    hud.update(&journey, &trip, &scene, 16.);
    assert_eq!(back(&hud, -1), off);
    hud.update(&journey, &trip, &scene, 96.);
    let half = back(&hud, -1);
    assert!(half != off && half != on, "{half:?}");
    for now in [176., 256.] {
        hud.update(&journey, &trip, &scene, now);
    }
    assert_eq!((back(&hud, -1), back(&hud, 0)), (on, off));
}

/// With a sheet open a part may be on the screen twice. The sign and the bar
/// of the line keep their colour in every frame, and all others are those of
/// a still picture once the button of the sheet has changed its own.
#[test]
fn colours_settle_with_every_sheet() {
    let (journey, trip, scene) = example();
    let colours = |hud: &TouchHud| -> Vec<(Area, crate::canvas::color::Color)> {
        let fills = hud.frame.draws.iter().filter_map(|d| match d {
            Draw::Fill(a, _, c) | Draw::Ring(a, _, _, c) => Some((*a, *c)),
            Draw::Icon { area, color, .. } => Some((*area, *color)),
            Draw::Text { label, x, y, color, .. } => Some((Area::new(*x, *y, label.width, label.height), *color)),
            _ => None,
        });
        fills.collect()
    };
    let line = |hud: &TouchHud| {
        let all = hud.spots().iter().find(|s| s.part == Part::Stops).unwrap().area;
        let mut list = colours(hud);
        list.retain(|(a, _)| all.contains(a.x + a.w / 2., a.y + a.h / 2.));
        list
    };
    for (wide, high, insets) in [(402., 874., [62., 0., 34., 0.]), (874., 402., [0., 62., 21., 62.]), (1180., 820., [24., 0., 20., 0.])] {
        for sheet in [Sheet::Menu, Sheet::Views, Sheet::Cab] {
            let screen = Screen::new(wide, high, 3., insets);
            let (mut moving, mut still) = (TouchHud::new(screen, 0.), TouchHud::new(screen, 0.));
            still.still = true;
            for hud in [&mut moving, &mut still] {
                hud.update(&journey, &trip, &scene, 0.);
            }
            assert_eq!(colours(&moving), colours(&still));
            for step in 1..40 {
                let now = f64::from(step) * 16.;
                for hud in [&mut moving, &mut still] {
                    if step == 2 {
                        hud.open(Some(sheet), now, super::SHEET_IDLE);
                    }
                    hud.update(&journey, &trip, &scene, now);
                }
                assert!(line(&still).len() > 4);
                assert_eq!(line(&moving), line(&still), "{wide} {sheet:?} {step}");
                // 0.16 s after the sheet has opened.
                if !(2..14).contains(&step) {
                    assert_eq!(colours(&moving), colours(&still), "{wide} {sheet:?} {step}");
                }
            }
            let stops = moving.spots().iter().filter(|s| s.part == Part::Stops).count();
            assert!(sheet != Sheet::Menu || stops == 2, "{stops}");
        }
    }
}

/// The readings fold up and come back at once, in their own colours.
#[test]
fn the_next_stop_folds_without_changing_colours() {
    let (journey, trip, scene) = example();
    for (wide, high, insets) in [(402., 874., [62., 0., 34., 0.]), (874., 402., [0., 62., 21., 62.])] {
        let screen = Screen::new(wide, high, 3., insets);
        let (mut moving, mut still) = (TouchHud::new(screen, 0.), TouchHud::new(screen, 0.));
        still.still = true;
        let mut sizes = std::collections::HashSet::new();
        for step in 0..90 {
            let now = f64::from(step) * 16.;
            for hud in [&mut moving, &mut still] {
                // By hand, for a timer does it after some seconds.
                hud.pose.awake = !(20..50).contains(&step);
                hud.update(&journey, &trip, &scene, now);
            }
            let top = |hud: &TouchHud| -> Vec<String> {
                let all = hud.spots().iter().find(|s| s.part == Part::Stops).unwrap().area;
                let inside = |d: &&Draw| matches!(d, Draw::Fill(a, ..) if all.contains(a.x + a.w / 2., a.y + a.h / 2.)) || matches!(d, Draw::Text { x, y, .. } if all.contains(*x + 1., *y - 2.));
                hud.frame.draws.iter().filter(inside).map(|d| format!("{d:?}")).collect()
            };
            sizes.insert(top(&still).len());
            assert!(top(&moving) == top(&still), "{wide} {step}");
        }
        assert!(sizes.len() > 1, "nothing was folded");
    }
}

/// What the signals, the wheels and the control room ask for.
#[test]
fn the_signals_and_the_wheels_are_told_in_words() {
    use super::{orders::{self, Ask}, trip::{Mode, Radio, Signal}};
    let (j, mut t, scene) = example();
    (t.mode, t.phase, t.notch, t.speed, t.reverser) = (Mode::Drive, Phase::Driving, 2, 15., 1);
    (t.terminal, t.changeover, t.line_speed, t.buzzer, t.derail_risk) = (None, None, 80., 0., 0.);
    let plain = reading::read(&j, &t, &scene);
    assert!(!plain.notable && !plain.slip && plain.ask.is_none());
    let free = Signal { limit: None, alarm: false, braking: false, emergency: false, special: false, lamps: false, ahead: None };
    let mut with = |s: Option<Signal>, slipping, speed| {
        (t.signal, t.slipping, t.speed) = (s, slipping, speed);
        reading::read(&j, &t, &scene)
    };
    // A free way changes nothing.
    assert_eq!(with(Some(free), [0.; 2], 15.), plain);
    let r = with(Some(Signal { limit: Some(45.8), ahead: Some(347.), ..free }), [0.; 2], 10.);
    assert_eq!((&*r.limit, &*r.state, r.alarm, r.notable), ("45", "차내 신호 45 km/h · 앞차 350 m", false, true));
    let r = with(Some(Signal { limit: Some(45.), alarm: true, ..free }), [0.; 2], 15.);
    assert_eq!((&*r.state, &*r.hint, r.ask, r.alarm && r.overspeed), ("신호 경보", "제동하세요 · 신호 허용 45 km/h", Some(Ask::Brake), true));
    let hold = Signal { limit: Some(0.), braking: true, emergency: true, ..free };
    let r = with(Some(hold), [0.; 2], 15.);
    assert_eq!((&*r.hint, r.ask, r.alarm), ("정차 후 비상 위치로 해제", Some(Ask::Heed), true));
    let r = with(Some(hold), [0.; 2], 0.);
    assert_eq!((r.ask, r.alarm, r.overspeed), (Some(Ask::Confirm), true, false));
    let r = with(Some(Signal { limit: Some(0.), special: true, ..free }), [0.; 2], 3.);
    assert_eq!((&*r.limit, &*r.state), ("15", "특수 운전 15 km/h"));
    let r = with(None, [0.4, 0.], 5.);
    assert_eq!((&*r.state, r.slip, r.alarm), ("공전", true, false));
    let r = with(None, [0.1, 0.4], 5.);
    assert_eq!((&*r.state, r.hint.contains("늦추세요")), ("활주", false));

    // The words go when they were read, unless an answer is due.
    let said = |since, open| Some(Radio { text: "여기는 관제, 통화 시험입니다.".into(), driver: false, since, open, count: 1, score: None });
    t.radio = said(2., false);
    assert!(orders::call(&t, 1).is_some_and(|c| c.who == "관제" && !c.open));
    t.radio = said(20., false);
    assert!(orders::call(&t, 1).is_none() && orders::call(&t, 10).is_some());
    t.radio = said(20., true);
    assert!(orders::call(&t, 1).is_some_and(|c| c.open));
    t.mode = Mode::Ride;
    assert!(orders::call(&t, 1).is_some_and(|c| !c.open), "승객 모드에서는 기관사가 답한다");
}

/// The button to answer is there on every screen, clear of the others and of
/// the lever.
#[test]
fn an_order_can_be_answered_by_the_thumb() {
    use super::trip::{Mode, Radio};
    let (j, mut t, mut scene) = example();
    (t.mode, t.phase, t.ato_available) = (Mode::Drive, Phase::Closed, true);
    t.radio = Some(Radio { text: "앞차가 늦습니다.".into(), driver: false, since: 1., open: true, count: 1, score: None });
    for (w, h) in [(320., 568.), (568., 320.), (393., 852.), (852., 393.), (744., 1133.), (1366., 1024.)] {
        for (lefty, view) in [false, true].into_iter().flat_map(|l| [View::Cab, View::Drone, View::Free].map(|v| (l, v))) {
            (scene.lefty, scene.view) = (lefty, view);
            let mut hud = TouchHud::new(Screen::new(w, h, 2., [0.; 4]), 0.);
            hud.update(&j, &t, &scene, 0.);
            let own = hud.spots().iter().find(|s| s.part == Part::Answer).expect("복창 단추").area;
            assert!(own.w >= 44. && own.h >= 44. && own.x >= 0. && own.right() <= w && own.bottom() <= h, "{w}x{h} {own:?}");
            for s in hud.spots().iter().filter(|s| !matches!(s.part, Part::Answer | Part::Panel)) {
                assert!(!s.area.grow(-0.1, -0.1).meets(own), "{w}x{h} {view:?} 왼손 {lefty}: {own:?} {:?} {:?}", s.part, s.area);
            }
        }
    }
    t.mode = Mode::Ride;
    let mut hud = TouchHud::new(Screen::new(393., 852., 2., [0.; 4]), 0.);
    hud.update(&j, &t, &scene, 0.);
    assert!(hud.spots().iter().all(|s| s.part != Part::Answer));
}

/// The times stay inside the screen and clear of everything else, and say
/// what matters at the time.
#[test]
fn the_timetable_is_written_below_the_next_stop() {
    use super::{reading::Punctual, trip::Timing};
    let (j, mut t, mut scene) = example();
    scene.times = true;
    (t.phase, t.speed) = (Phase::Driving, 20.);
    let next = j.stations[t.target].name.clone();
    let stop = Timing { station: next.clone(), stops: true, arrive: Some(43400.), dwell: Some(30.), close: Some(43425.), depart: Some(43430.), late: Some(72.), estimated: false };
    let words = |t: &Trip| super::reading::read(&j, t, &scene).times.unwrap();
    t.timing = Some(stop.clone());
    let w = words(&t);
    assert_eq!(w.first, [("도착", "12:03:20".to_string())]);
    assert_eq!(w.second, [("정차", "30초".to_string()), ("문 닫기", "12:03:45".to_string()), ("출발", "12:03:50".to_string())]);
    assert_eq!(w.late, Some(("1분 12초 늦음".to_string(), Punctual::Late)));
    t.timing = Some(Timing { station: "가온".to_string(), stops: false, late: Some(-8.), estimated: true, ..stop.clone() });
    let w = words(&t);
    assert_eq!(w.first, [("", "추정".to_string()), ("통과", "가온".to_string()), ("", "12:03:20".to_string())]);
    assert_eq!((w.second.len(), w.late), (0, Some(("8초 이름".to_string(), Punctual::Early))));
    scene.times = false;
    assert!(super::reading::read(&j, &t, &scene).times.is_none());
    scene.times = true;
    for timing in [t.timing.clone().unwrap(), stop.clone(), Timing { station: "디지털미디어시티".to_string(), late: Some(0.3), ..stop }] {
        t.timing = Some(timing);
        for (w, h) in [(320., 568.), (393., 852.), (667., 375.), (852., 393.), (820., 1180.)] {
            for (lefty, fps) in [(false, false), (true, true)] {
                (scene.lefty, scene.fps) = (lefty, fps.then(|| "60 FPS".to_string()));
                let mut areas = |times| -> Vec<Area> {
                    scene.times = times;
                    let mut hud = TouchHud::new(Screen::new(w, h, 2., [0.; 4]), 0.);
                    hud.update(&j, &t, &scene, 0.);
                    hud.frame.draws.iter().filter_map(|d| d.line()).collect()
                };
                let (others, all) = (areas(false), areas(true));
                let name = format!("{w}x{h} {lefty}");
                assert!(all.len() > others.len() + 2, "{name}");
                for (i, a) in all.iter().enumerate().filter(|(_, a)| !others.contains(a)) {
                    assert!(a.x >= 0. && a.x + a.w <= w && a.y + a.h <= h, "{name}: {a:?}");
                    for b in all.iter().enumerate().filter(|b| b.0 != i).map(|b| b.1) {
                        let apart = a.x + a.w <= b.x + 0.5 || b.x + b.w <= a.x + 0.5 || a.y + a.h <= b.y + 3. || b.y + b.h <= a.y + 3.;
                        assert!(apart, "{name}: {a:?} {b:?}");
                    }
                }
            }
        }
    }
}

/// The radio opens a small list beside its button, whose choices are sent and
/// close it.
#[test]
fn the_control_room_is_asked_from_a_small_list() {
    use super::trip::{Mode, Talk, Topic};
    let (j, mut t, mut scene) = example();
    t.mode = Mode::Drive;
    let mut hud = TouchHud::new(Screen::new(393., 852., 2., [0.; 4]), 0.);
    hud.update(&j, &t, &scene, 0.);
    assert!(!hud.spots().iter().any(|s| s.part == Part::Toggle(Sheet::Radio)));
    let ask = ["앞 열차 위치", "신호 정지 까닭", "대피 여부", "제한속도 까닭", "다음 역 선로", "통과 승인 요청"];
    let tell = ["정위치 벗어남", "출입문 고장", "승객 구호", "선로 이상"];
    let topic = |(i, l): (usize, &&str)| Topic { id: i as u8, label: l.to_string(), report: i >= 6 };
    let topics = ask.iter().chain(&tell).enumerate().map(topic).collect();
    t.talk = Some(Talk { busy: false, topics });
    for (w, h) in [(320., 568.), (393., 852.), (568., 320.), (667., 375.), (852., 393.), (820., 1180.)] {
        for lefty in [false, true] {
            scene.lefty = lefty;
            let name = format!("{w}x{h} {lefty}");
            let mut hud = TouchHud::new(Screen::new(w, h, 2., [0.; 4]), 0.);
            hud.update(&j, &t, &scene, 0.);
            hud.tap(Part::Toggle(Sheet::Radio), 10.);
            hud.update(&j, &t, &scene, 20.);
            let find = |hud: &TouchHud, part| hud.spots().iter().find(|s| s.part == part).cloned();
            let button = find(&hud, Part::Toggle(Sheet::Radio)).unwrap().area;
            let sheet = hud.spots().iter().find(|s| s.part == Part::Panel).unwrap().area;
            assert!(!sheet.meets(button), "{name}: {sheet:?} {button:?}");
            println!("{name}: 화면의 {:.0}%", sheet.w * sheet.h / w / h * 100.);
            for i in 0..6 {
                let a = find(&hud, Part::Topic(i)).unwrap().area;
                assert!(a.h >= 40. && a.w >= 80. && a.x >= sheet.x && a.x + a.w <= sheet.x + sheet.w && a.y >= sheet.y && a.y + a.h <= sheet.y + sheet.h, "{name}: {a:?} {sheet:?}");
            }
            for l in hud.frame.draws.iter().filter_map(|d| d.line()).filter(|l| sheet.contains(l.x + l.w / 2., l.y + l.h / 2.)) {
                assert!(l.x >= sheet.x && l.x + l.w <= sheet.x + sheet.w, "{name}: {l:?}");
            }
            assert!(find(&hud, Part::Topic(6)).is_none());
            hud.tap(Part::TopicPage, 30.);
            hud.update(&j, &t, &scene, 40.);
            assert!(find(&hud, Part::Topic(6)).is_some() && find(&hud, Part::Topic(0)).is_none());
            hud.commands.clear();
            hud.tap(Part::Topic(7), 50.);
            assert_eq!((hud.commands.as_slice(), hud.sheet()), (&[Command::Tap(Part::Topic(7))][..], None));
        }
    }
    t.talk.as_mut().unwrap().busy = true;
    let mut hud = TouchHud::new(Screen::new(393., 852., 2., [0.; 4]), 0.);
    hud.tap(Part::Toggle(Sheet::Radio), 10.);
    hud.update(&j, &t, &scene, 20.);
    assert!(hud.spots().iter().filter(|s| matches!(s.part, Part::Topic(_))).all(|s| !s.enabled));
    t.talk = None;
    hud.update(&j, &t, &scene, 30.);
    assert_eq!(hud.sheet(), None);
}
