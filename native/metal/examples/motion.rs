//! Make the ported scene drive the same steps as the web edition and compare
//! every picture. No window, no sound, no JavaScript.
//!
//!     motion drive.json <web folder> <output folder> [--paced]
//!
//! The web folder holds `<step>.jpg` from scripts/parity/motion-run.mjs. The
//! result is one line of JSON for each of these pictures in `native.jsonl`.
//! Normally every frame waits for all that comes into view. With `--paced`
//! the steps take as long as in the game and pieces arrive when they are
//! ready, as in the window. `motion --pictures <web folder> <folder>` only
//! compares pictures of the whole game which are there already.
#[allow(dead_code)]
#[path = "../src/host/pose.rs"]
mod pose;

use pose::{Pose, Posed};
use seoul_port::scene::person::Controls;
use seoul_port::seoul::city::set_source_dir;
use seoul_render::scene::Renderer;
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[derive(Deserialize)]
struct Drive {
    size: [u32; 2],
    /// Steps per second, their number, and how many lie between two pictures.
    fps: f64,
    steps: usize,
    every: usize,
    #[serde(default)]
    shake: bool,
    /// Flight keys held down all the time.
    #[serde(default)]
    hold: Vec<String>,
    #[serde(default)]
    acts: Vec<Act>,
}
/// What the driver does before a step.
#[derive(Deserialize)]
struct Act {
    step: usize,
    #[serde(rename = "do")]
    what: String,
    #[serde(default)]
    value: i32,
}

/// Milliseconds of the clock at step 0, as in motion-run.mjs.
const START: f64 = 1e7;

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let paced = args.iter().position(|a| a == "--paced").map(|i| args.remove(i)).is_some();
    if let [flag, web, out] = &args[..]
        && flag == "--pictures"
    {
        return pictures(Path::new(web), Path::new(out));
    }
    let [file, web, out] = &args[..] else { return Err("motion drive.json <웹 폴더> <결과 폴더> [--paced]".into()) };
    let (web, out) = (Path::new(web), Path::new(out));
    let text = std::fs::read_to_string(file).map_err(|e| format!("{file}: {e}"))?;
    let drive: Drive = serde_json::from_str(&text).map_err(|e| format!("{file}: {e}"))?;
    let pose: Pose = serde_json::from_str(&text).map_err(|e| format!("{file}: {e}"))?;
    let public = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../public");
    set_source_dir(public.to_str().ok_or("public 경로")?);
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;

    let size = drive.size;
    let mut renderer = Renderer::headless(public)?;
    // As the app does while the start screen is shown.
    renderer.warm();
    let mut posed = Posed::open(&pose, size[0] as f64 / size[1] as f64, &mut renderer)?;
    renderer.settle();
    posed.draw(&mut renderer, size);
    posed.arrange(&pose, &mut renderer)?;
    posed.prefs.shake = drive.shake;
    renderer.settle();
    for _ in 0..4 {
        posed.draw(&mut renderer, size);
        posed.refresh(&mut renderer);
    }
    while renderer.loading() > 0 {
        std::thread::sleep(Duration::from_millis(5));
        renderer.settle();
    }
    renderer.wait();
    // The window leaves out what still waits for its shader.
    renderer.patient(!paced);

    // Compared on another thread, so that a paced run keeps its pace.
    let (send, pictures) = std::sync::mpsc::sync_channel::<(usize, Value, Vec<u8>)>(64);
    let (web, folder) = (web.to_path_buf(), out.to_path_buf());
    let judge = std::thread::spawn(move || judge(pictures, &web, &folder, size));
    let key = |name: &str| drive.hold.iter().any(|k| k == name);
    let [forward, back, left, right] = ["forward", "back", "left", "right"].map(key);
    let [up, down, fast, crouch] = ["up", "down", "fast", "crouch"].map(key);
    let held = Controls { forward, back, left, right, up, down, fast, crouch };
    // Milliseconds of every step, pieces still missing, new pipelines, the wait
    // for the screens of the cab and whether some of them missed the frame.
    let mut times = std::fs::File::create(out.join("steps.tsv")).map(std::io::BufWriter::new).map_err(|e| e.to_string())?;
    writeln!(times, "step\tscene\trecord\tgpu\tpending\tpipelines\tposition\tawaited\tbehind").map_err(|e| e.to_string())?;
    let mut known = renderer.gpu.late();
    let mut ended = 0.;
    let dt = 1. / drive.fps;
    for i in 1..=drive.steps {
        for act in drive.acts.iter().filter(|a| a.step == i) {
            let sim = &mut posed.sim;
            match act.what.as_str() {
                "ride" => sim.switch_mode(),
                "door" => sim.use_door(),
                "notch" => sim.set_notch(act.value),
                other => return Err(format!("알 수 없는 조작 {other}")),
            }
        }
        let start = Instant::now();
        if posed.world.view.flying() {
            posed.world.move_flight(dt, held);
        }
        posed.sim.step(dt);
        if format!("{:?}", posed.sim.phase) == "End" {
            ended += dt;
        }
        let now = START + i as f64 * 1000. / drive.fps;
        posed.world.render(&posed.sim, &posed.prefs, now, ended, !paced, &mut renderer);
        let pending = posed.world.pending();
        if !paced {
            renderer.settle();
        }
        let built = start.elapsed().as_secs_f64() * 1e3;
        let stats = posed.draw(&mut renderer, size);
        let recorded = start.elapsed().as_secs_f64() * 1e3;
        renderer.wait();
        let spent = start.elapsed().as_secs_f64() * 1e3;
        let pipelines = renderer.gpu.late();
        writeln!(times, "{i}\t{built:.2}\t{:.2}\t{:.2}\t{pending}\t{}\t{:.1}\t{:.2}\t{}", recorded - built, spent - recorded, pipelines - known, posed.sim.position, stats.awaited, u8::from(stats.behind))
            .map_err(|e| e.to_string())?;
        known = pipelines;
        if i % drive.every == 0 {
            let rgba = renderer.pixels();
            let mut row = state(&posed);
            let more = json!({"step": i, "ms": spent, "pending": pending, "draws": stats.draws, "triangles": stats.triangles, "skipped": stats.skipped.len()});
            merge(&mut row, more);
            if send.send((i, row, rgba)).is_err() {
                break;
            }
        }
        if paced {
            std::thread::sleep(Duration::from_secs_f64(dt).saturating_sub(start.elapsed()));
        }
    }
    drop(send);
    judge.join().map_err(|_| "비교 중단")?
}

/// `<step>.png` of a folder in place of a drive.
fn pictures(web: &Path, out: &Path) -> Result<(), String> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(out).map_err(|e| e.to_string())?.flatten().map(|f| f.path()).collect();
    files.retain(|f| f.extension().is_some_and(|e| e == "png"));
    files.sort();
    let Some(first) = files.first() else { return Err("비교할 화면이 없습니다".into()) };
    let (width, height) = image::image_dimensions(first).map_err(|e| e.to_string())?;
    let (send, list) = std::sync::mpsc::sync_channel(8);
    let (web, folder) = (web.to_path_buf(), out.to_path_buf());
    let judge = std::thread::spawn(move || judge(list, &web, &folder, [width, height]));
    for file in files {
        let step = file.file_stem().and_then(|s| s.to_str()?.parse::<usize>().ok());
        let step = step.ok_or_else(|| format!("{}: 걸음 번호가 아님", file.display()))?;
        let picture = image::open(&file).map_err(|e| format!("{}: {e}", file.display()))?.to_rgba8();
        if send.send((step, json!({"step": step}), picture.into_raw())).is_err() {
            break;
        }
    }
    drop(send);
    judge.join().map_err(|_| "비교 중단")?
}

fn judge(pictures: std::sync::mpsc::Receiver<(usize, Value, Vec<u8>)>, web: &Path, out: &Path, size: [u32; 2]) -> Result<(), String> {
    let mut log = std::fs::File::create(out.join("native.jsonl")).map_err(|e| e.to_string())?;
    let mut before = None::<Vec<f32>>;
    for (i, mut row, rgba) in pictures {
        let name = format!("{i:05}.jpg");
        let exact = web.join(format!("{i:05}.png"));
        let picture = image::open(if exact.exists() { exact } else { web.join(&name) }).map_err(|e| format!("{name}: {e}"))?.to_rgb8();
        if picture.dimensions() != (size[0], size[1]) {
            return Err(format!("{name}: 크기가 {:?}", picture.dimensions()));
        }
        let rgb: Vec<u8> = rgba.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
        let (metrics, errors) = compare(&picture, &rgb, size, before.as_deref());
        before = Some(errors);
        merge(&mut row, metrics);
        writeln!(log, "{row}").map_err(|e| e.to_string())?;
        let file = std::fs::File::create(out.join(&name)).map_err(|e| e.to_string())?;
        let mut jpeg = image::codecs::jpeg::JpegEncoder::new_with_quality(std::io::BufWriter::new(file), 95);
        jpeg.encode(&rgb, size[0], size[1], image::ExtendedColorType::Rgb8).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn merge(a: &mut Value, b: Value) {
    if let (Value::Object(a), Value::Object(b)) = (a, b) {
        a.extend(b);
    }
}

fn state(p: &Posed) -> Value {
    let (s, e) = (&p.sim, &p.world.view.eye);
    let f = e.direction();
    let frame = &p.world.lighting;
    json!({"position": s.position, "speed": s.speed, "accel": s.accel, "doors": s.doors, "notch": s.notch, "elapsed": s.elapsed,
        "phase": format!("{:?}", s.phase).to_lowercase(), "station": s.current_platform().stop.name,
        "eye": [e.position.x, e.position.y, e.position.z], "forward": [f.x, f.y, f.z], "fov": e.fov, "near": e.near,
        "fog": frame.fog.density})
}

const BLOCK: usize = 16;

/// The figures of scripts/parity/compare.mjs, and where and how much the
/// error moved since the last picture. Returns the mean error of each block.
fn compare(web: &[u8], own: &[u8], [w, h]: [u32; 2], before: Option<&[f32]>) -> (Value, Vec<f32>) {
    let (w, h) = (w as usize, h as usize);
    let luma = |p: &[u8]| -> Vec<f64> { p.chunks_exact(3).map(|c| 0.2126 * c[0] as f64 + 0.7152 * c[1] as f64 + 0.0722 * c[2] as f64).collect() };
    let (a, b) = (luma(web), luma(own));
    let small = |p: &[u8]| -> Vec<u8> {
        let (sw, sh) = (w / 4, h / 4);
        let mut out = Vec::with_capacity(sw * sh * 3);
        for y in 0..sh {
            for x in 0..sw {
                for c in 0..3 {
                    let sum: u32 = (0..16).map(|k| p[((y * 4 + k / 4) * w + x * 4 + k % 4) * 3 + c] as u32).sum();
                    out.push(((sum + 8) / 16) as u8);
                }
            }
        }
        out
    };
    let (sa, sb) = (small(web), small(own));
    let delta = sa.chunks_exact(3).zip(sb.chunks_exact(3)).map(|(p, q)| {
        let (u, v) = (lab(p), lab(q));
        ((u[0] - v[0]).powi(2) + (u[1] - v[1]).powi(2) + (u[2] - v[2]).powi(2)).sqrt()
    });
    let delta = delta.sum::<f64>() / (sa.len() / 3) as f64;
    let over = web.chunks_exact(3).zip(own.chunks_exact(3)).filter(|(p, q)| (0..3).any(|c| p[c].abs_diff(q[c]) > 16)).count();

    let (bw, bh) = (w / BLOCK, h / BLOCK);
    let mut errors = vec![0f32; bw * bh];
    for (y, row) in errors.chunks_exact_mut(bw).enumerate() {
        for (x, e) in row.iter_mut().enumerate() {
            let mut sum = 0.;
            for v in y * BLOCK..(y + 1) * BLOCK {
                for u in x * BLOCK..(x + 1) * BLOCK {
                    sum += b[v * w + u] - a[v * w + u];
                }
            }
            *e = (sum / (BLOCK * BLOCK) as f64) as f32;
        }
    }
    let worst = |list: &mut dyn Iterator<Item = f32>| {
        let (i, v) = list.enumerate().fold((0, 0f32), |m, (i, v)| if v.abs() > m.1.abs() { (i, v) } else { m });
        json!([v, (i % bw) * BLOCK + BLOCK / 2, (i / bw) * BLOCK + BLOCK / 2])
    };
    let block = worst(&mut errors.iter().copied());
    let wrong = errors.iter().enumerate().filter(|(_, v)| v.abs() > 8.).take(60);
    let wrong: Vec<_> = wrong.map(|(i, v)| [*v, ((i % bw) * BLOCK + BLOCK / 2) as f32, ((i / bw) * BLOCK + BLOCK / 2) as f32]).collect();
    let (mut jump, mut jumped) = (Value::Null, 0);
    if let Some(old) = before {
        jump = worst(&mut errors.iter().zip(old).map(|(a, b)| a - b));
        jumped = errors.iter().zip(old).filter(|(a, b)| (*a - *b).abs() > 6.).count();
    }
    let mean = |p: &[f64]| p.iter().sum::<f64>() / p.len() as f64;
    let out = json!({"ssim": ssim(&a, &b, w, h), "layout": ssim(&luma(&sa), &luma(&sb), w / 4, h / 4), "deltaE": delta,
        "over": over as f64 / (w * h) as f64, "block": block, "wrong": wrong, "jump": jump, "jumped": jumped, "light": [mean(&a), mean(&b)]});
    (out, errors)
}

fn lab(p: &[u8]) -> [f64; 3] {
    let f = |v: u8| {
        let v = v as f64 / 255.;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    let (r, g, b) = (f(p[0]), f(p[1]), f(p[2]));
    let k = |t: f64| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16. / 116. };
    let x = k((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505);
    let y = k(0.2126 * r + 0.7152 * g + 0.0722 * b);
    let z = k((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089);
    [116. * y - 16., 500. * (x - y), 200. * (y - z)]
}

/// Mean structural similarity over 8 px windows, every 4 px.
fn ssim(p: &[f64], q: &[f64], w: usize, h: usize) -> f64 {
    let table = |f: &dyn Fn(usize) -> f64| {
        let mut s = vec![0.; (w + 1) * (h + 1)];
        for y in 0..h {
            let mut row = 0.;
            for x in 0..w {
                row += f(y * w + x);
                s[(y + 1) * (w + 1) + x + 1] = s[y * (w + 1) + x + 1] + row;
            }
        }
        s
    };
    let tables = [table(&|i| p[i]), table(&|i| q[i]), table(&|i| p[i] * p[i]), table(&|i| q[i] * q[i]), table(&|i| p[i] * q[i])];
    let (mut total, mut n) = (0., 0);
    for y in (0..=h - 8).step_by(4) {
        for x in (0..=w - 8).step_by(4) {
            let at = |s: &Vec<f64>| (s[(y + 8) * (w + 1) + x + 8] - s[y * (w + 1) + x + 8] - s[(y + 8) * (w + 1) + x] + s[y * (w + 1) + x]) / 64.;
            let [u, v, uu, vv, uv] = [0, 1, 2, 3, 4].map(|i| at(&tables[i]));
            let (s, t, c) = (uu - u * u, vv - v * v, uv - u * v);
            total += (2. * u * v + 6.5025) * (2. * c + 58.5225) / ((u * u + v * v + 6.5025) * (s + t + 58.5225));
            n += 1;
        }
    }
    total / n as f64
}
