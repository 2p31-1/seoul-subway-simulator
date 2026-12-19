//! The interface in JavaScriptCore against the boxes and pictures which
//! scripts/ui-reference.mjs saved from Chromium.
//!
//!     UI_REFERENCE=<folder> cargo test --release -- --ignored ui::reference
//!
//! UI_STATES narrows the states, UI_OUTPUT receives side by side pictures.
use super::view::{self, View};
use crate::sim::page::{Page, Setup};
use serde_json::Value;
use std::path::{Path, PathBuf};

const STATES: &str = include_str!("../../js/ui/states.js");
/// Noon in Seoul on the day of the reference.
const WALL: f64 = 1_773_975_600_000.;

fn public() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../public")
}

struct Shown {
    boxes: Value,
    pixels: Vec<u8>,
    size: (usize, usize),
    visible: f64,
}

/// "1440x900@2" or "844x390-touch", as the script names its folders.
fn parse(folder: &str) -> Option<(f64, f64, f64, bool)> {
    let (size, scale) = folder.split_once('@').unwrap_or((folder, "1"));
    let (size, touch) = size.strip_suffix("-touch").map_or((size, false), |s| (s, true));
    let (w, h) = size.split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?, scale.parse().ok()?, touch))
}

fn show(folder: &str, state: &str) -> Result<Shown, String> {
    let (w, h, scale, touch) = parse(folder).ok_or("폴더 이름")?;
    let (width, height) = ((w * scale) as u32, (h * scale) as u32);
    view::open(View::new(width, height, scale, touch, public()));
    let mut setup = Setup::new(&public(), None)
        .prefer(r#"{"muted":true,"quality":"high","light":"real","time":"12:00","weather":"clear"}"#);
    setup.wall = WALL;
    let mut page = Page::with_scene(setup, super::script::install)?;
    // The boxes do not depend on the scene. Its cameras are enough.
    page.run("game.useWorld()")?;
    page.run(&format!("game.resize({w},{h},{scale})"))?;
    page.run("Object.defineProperty(globalThis,'__metalGame',{get:()=>game.current,configurable:true})")?;
    page.run(STATES)?;
    page.run(&format!(
        "globalThis.__done='';__states['{state}']().then(()=>__done='ok',e=>__done=String(e)+e.stack)"
    ))?;
    for _ in 0..8000 {
        page.tick(0.005, WALL)?;
        if page.eval("__done")? != "" {
            break;
        }
    }
    let done = page.eval("__done")?;
    if done != "ok" {
        return Err(done);
    }
    for _ in 0..200 {
        page.tick(0.005, WALL)?;
    }
    for _ in 0..3 {
        page.run("ui.flush()")?;
        let resized: Vec<_> = view::with(View::resized).iter().map(|i| i + 1).collect();
        page.run(&format!("game.notifyResized({resized:?})"))?;
    }
    page.run("ui.flush()")?;
    Ok(view::with(|v| Shown {
        visible: v.visible_share(),
        boxes: v.page.measure(),
        pixels: v.surface.pixels().to_vec(),
        size: (v.surface.width, v.surface.height),
    }))
}

/// Differences of more than 0.06 px, and elements on one side only. The
/// application has no install button and no link to the Tokyo page.
fn differences(want: &Value, got: &Value) -> Vec<String> {
    let list = |v: &Value| -> Vec<(String, Vec<f64>)> {
        let all = v.as_array().into_iter().flatten();
        all.filter(|e| e["n"] != "br")
            .map(|e| {
                let b = e["b"].as_array().into_iter().flatten().filter_map(Value::as_f64);
                (format!("{} {}", e["d"], e["n"].as_str().unwrap_or("")), b.collect())
            })
            .collect()
    };
    let (want, got) = (list(want), list(got));
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    while i < want.len() || j < got.len() {
        if let (Some(a), Some(b)) = (want.get(i), got.get(j))
            && a.0 == b.0
        {
            if a.1.iter().zip(&b.1).any(|(a, b)| (a - b).abs() > 0.06) {
                out.push(format!("{}: 웹 {:?} 앱 {:?}", a.0, a.1, b.1));
            }
            (i, j) = (i + 1, j + 1);
            continue;
        }
        let ahead = want[i.min(want.len())..].iter().position(|a| got.get(j).is_some_and(|b| a.0 == b.0));
        if let Some(n) = ahead {
            out.extend(want[i..i + n].iter().map(|a| format!("{}: 앱에 없음", a.0)));
            i += n;
        } else if let Some(b) = got.get(j) {
            out.push(format!("{}: 웹에 없음", b.0));
            j += 1;
        } else {
            out.extend(want[i..].iter().map(|a| format!("{}: 앱에 없음", a.0)));
            i = want.len();
        }
    }
    out
}

fn picture(path: &Path) -> Option<(usize, usize, Vec<u8>)> {
    let file = std::io::BufReader::new(std::fs::File::open(path).ok()?);
    let mut reader = png::Decoder::new(file).read_info().ok()?;
    let mut data = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut data).ok()?;
    let n = info.color_type.samples();
    let rgb = data[..info.buffer_size()].chunks_exact(n).flat_map(|p| [p[0], p[1], p[2]]).collect();
    Some((info.width as usize, info.height as usize, rgb))
}
/// Web, application and four times their difference.
fn sheet(path: &Path, (w, h): (usize, usize), web: &[u8], app: &[u8]) {
    let mut out = Vec::with_capacity(w * h * 9);
    for y in 0..h {
        let row = y * w * 3..(y + 1) * w * 3;
        out.extend_from_slice(&web[row.clone()]);
        out.extend_from_slice(&app[row.clone()]);
        out.extend(web[row.clone()].iter().zip(&app[row]).map(|(a, b)| a.abs_diff(*b).saturating_mul(4)));
    }
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut png = png::Encoder::new(file, w as u32 * 3, h as u32);
    png.set_color(png::ColorType::Rgb);
    png.write_header().unwrap().write_image_data(&out).unwrap();
}

fn run() {
    let root = PathBuf::from(std::env::var_os("UI_REFERENCE").expect("UI_REFERENCE 기준 폴더"));
    let only = std::env::var("UI_STATES").unwrap_or_default();
    let only: Vec<&str> = only.split(',').filter(|s| !s.is_empty()).collect();
    let (mut failed, mut seen) = (0, 0);
    let mut folders: Vec<_> = std::fs::read_dir(&root).unwrap().map(|f| f.unwrap().path()).collect();
    folders.sort();
    for folder in folders {
        let name = folder.file_name().unwrap().to_string_lossy().into_owned();
        if parse(&name).is_none() {
            continue;
        }
        let mut files: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|f| f.unwrap().path()).collect();
        files.retain(|f| f.extension().is_some_and(|e| e == "json"));
        files.sort();
        for file in files {
            let state = file.file_stem().unwrap().to_string_lossy().into_owned();
            if !only.is_empty() && !only.contains(&&*state) {
                continue;
            }
            seen += 1;
            let want: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
            let got = match show(&name, &state) {
                Ok(got) => got,
                Err(e) => {
                    println!("{name} {state}: 실행 실패 {e}");
                    failed += 1;
                    continue;
                }
            };
            let list = differences(&want, &got.boxes);
            let missing = ["install-help", "\"홈 화면에 추가\"", "도쿄 시뮬레이터", "4 a:"];
            let real: Vec<_> = list.iter().filter(|d| !missing.iter().any(|m| d.contains(m))).collect();
            let mut line = format!("{name} {state}: 상자 차이 {}", real.len());
            if state.starts_with("hud") {
                line += &format!(", 장면 가시 비율 {:.1}%", got.visible * 100.);
            }
            if let Some((w, h, web)) = picture(&file.with_extension("png")).filter(|p| (p.0, p.1) == got.size) {
                // The web page keeps a colour of its own behind the scene.
                let app: Vec<u8> = got
                    .pixels
                    .chunks_exact(4)
                    .flat_map(|p| {
                        let rest = 255 - u32::from(p[3]);
                        [(p[0], 6u32), (p[1], 9), (p[2], 16)].map(|(v, b)| (u32::from(v) + b * rest / 255).min(255) as u8)
                    })
                    .collect();
                let far = web.iter().zip(&app).filter(|(a, b)| a.abs_diff(**b) > 64).count();
                line += &format!(", 크게 다른 화소 {:.2}%", far as f64 / web.len() as f64 * 100.);
                if let Some(out) = std::env::var_os("UI_OUTPUT") {
                    sheet(&Path::new(&out).join(&name).join(format!("{state}.png")), (w, h), &web, &app);
                }
            }
            println!("{line}");
            for d in real.iter().take(12) {
                println!("    {d}");
            }
            failed += usize::from(!real.is_empty());
        }
    }
    assert!(seen > 0, "비교한 화면이 없음: UI_REFERENCE는 크기 폴더의 위 폴더");
    assert_eq!(failed, 0, "웹과 다른 화면 {failed}개");
}

#[test]
#[ignore = "Chromium 기준 폴더가 필요함"]
fn matches_chromium() {
    // The web code recurses deeper than a test thread's default stack.
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(run)
        .unwrap()
        .join()
        .unwrap();
}
