//! Compare the embedded scene host with a Node packet, without a window or sound.
//!
//!     scene-host pose.json [packet.scn] [--frames n] [--write out.scn]
// The host reads canvas pixels through this module.
#[allow(dead_code)]
#[path = "../src/canvas/mod.rs"]
mod canvas;
#[path = "../src/host/mod.rs"]
mod host;

use serde_json::Value;
use std::time::Instant;

fn header(bytes: &[u8]) -> Result<Value, String> {
    let n = bytes.get(4..8).ok_or("짧은 묶음")?;
    let n = u32::from_le_bytes(n.try_into().unwrap()) as usize;
    let json = bytes.get(16..16 + n).filter(|_| bytes.starts_with(b"SCN1"));
    serde_json::from_slice(json.ok_or("SCN1 묶음이 아님")?).map_err(|e| e.to_string())
}

/// Sums which do not depend on the order in which files arrived.
fn digest(bytes: &[u8]) -> Result<Vec<(&'static str, String)>, String> {
    let json = header(bytes)?;
    let start = (16 + u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize + 15) & !15;
    let slice = |a: &Value| {
        let at = start + a["at"].as_u64().unwrap_or(0) as usize;
        &bytes[at..at + a["bytes"].as_u64().unwrap_or(0) as usize]
    };
    let hash = |list: &[&[u8]]| {
        list.iter().flat_map(|b| b.iter()).fold(0xcbf29ce484222325u64, |h, &b| {
            (h ^ b as u64).wrapping_mul(0x100000001b3)
        })
    };
    let list = |name: &str| json[name].as_array().cloned().unwrap_or_default();
    let geometry = list("geometry");
    let instances = list("instances");
    let count: u64 = instances.iter().map(|i| i["count"].as_u64().unwrap_or(0)).sum();
    let mut shapes = 0u64;
    for g in &geometry {
        let mut parts: Vec<_> = g["attributes"].as_object().unwrap().iter().collect();
        parts.sort_by_key(|p| p.0.clone());
        let mut data: Vec<_> = parts.iter().map(|p| slice(p.1)).collect();
        data.push(slice(&g["index"]));
        shapes = shapes.wrapping_add(hash(&data));
    }
    Ok(vec![
        ("draw 수", list("draw").len().to_string()),
        ("지오메트리 수", geometry.len().to_string()),
        ("인스턴스 묶음 수", instances.len().to_string()),
        ("인스턴스 수", count.to_string()),
        ("재질 수", list("material").len().to_string()),
        ("텍스처 수", list("texture").len().to_string()),
        ("정점 해시", format!("{shapes:016x}")),
    ])
}

/// Largest difference in instance data and draw transforms, in packet order.
/// The two engines round sin and cos differently in the last bit, so these
/// cannot be compared byte by byte. The second value counts differences above
/// both 1e-9 and one unit in the last place of the stored f32.
fn distance(a: &[u8], b: &[u8]) -> Result<(f64, usize), String> {
    let (ja, jb) = (header(a)?, header(b)?);
    let floats = |bytes: &[u8], r: &Value| -> Vec<f64> {
        let start = (16 + u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize + 15) & !15;
        let at = start + r["at"].as_u64().unwrap_or(0) as usize;
        let data = &bytes[at..at + r["bytes"].as_u64().unwrap_or(0) as usize];
        data.chunks_exact(4).map(|x| f32::from_le_bytes(x.try_into().unwrap()) as f64).collect()
    };
    let (mut worst, mut beyond) = (0f64, 0);
    let mut compare = |x: Vec<f64>, y: Vec<f64>| {
        if x.len() != y.len() {
            worst = f64::INFINITY;
            beyond += 1;
        }
        for (x, y) in x.iter().zip(&y) {
            let d = (x - y).abs();
            let ulp = x.abs().max(y.abs()) * f32::EPSILON as f64;
            beyond += !(d <= 1e-9 || d <= ulp) as usize;
            worst = worst.max(if d.is_nan() { f64::INFINITY } else { d });
        }
    };
    let pairs = |name: &str| {
        let list = |j: &Value| j[name].as_array().cloned().unwrap_or_default();
        list(&ja).into_iter().zip(list(&jb))
    };
    for (x, y) in pairs("instances") {
        compare(floats(a, &x["matrix"]), floats(b, &y["matrix"]));
        compare(floats(a, &x["color"]), floats(b, &y["color"]));
    }
    for (x, y) in pairs("draw") {
        let world = |d: &Value| -> Vec<f64> {
            d["world"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect()
        };
        compare(world(&x), world(&y));
        for key in ["name", "kind", "order", "cast", "receive", "group", "layers"] {
            if x[key] != y[key] {
                compare(vec![1.], vec![]);
            }
        }
    }
    Ok((worst, beyond))
}

/// Open many scenes one after another in the same context. A pose array
/// reports failures and the memory which earlier scenes left behind.
fn tour(scene: &host::Scene, poses: &[Value]) -> Result<bool, String> {
    let memory = || -> f64 {
        let pid = std::process::id().to_string();
        let out = std::process::Command::new("ps").args(["-o", "rss=", "-p", &pid]).output();
        let text = out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
        text.trim().parse::<f64>().unwrap_or(0.) / 1024.
    };
    let mut failed = 0;
    for pose in poses {
        let name = format!("{} {} {}", pose["route"], pose["dir"], pose["station"]);
        let t = Instant::now();
        let result = scene.open(&pose.to_string(), |_| ()).and_then(|()| {
            let first = scene.take()?.len() as f64 / 1e6;
            for _ in 0..30 {
                scene.frame(1. / 60.)?;
            }
            scene.engine().eval_text("host.errors.splice(0).join()").map(|e| (first, e))
        });
        match result {
            Ok((mb, e)) if e.is_empty() => {
                println!("통과 {name}: {mb:.0} MB, {:.1?}, 메모리 {:.0} MB", t.elapsed(), memory())
            }
            Ok((_, e)) | Err(e) => {
                failed += 1;
                println!("실패 {name}: {e}");
            }
        }
    }
    scene.engine().run("host.close()", "host")?;
    scene.engine().collect();
    println!("{}개 중 실패 {failed}, 닫은 뒤 메모리 {:.0} MB", poses.len(), memory());
    Ok(failed == 0)
}

fn run() -> Result<bool, String> {
    let mut files = Vec::new();
    let (mut frames, mut write) = (0usize, None);
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--frames" => frames = args.next().and_then(|n| n.parse().ok()).ok_or("--frames 수")?,
            "--write" => write = Some(args.next().ok_or("--write 파일")?),
            _ => files.push(a),
        }
    }
    let pose = std::fs::read_to_string(files.first().ok_or("포즈 JSON 파일이 필요합니다.")?)
        .map_err(|e| e.to_string())?;
    let public = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../public");
    let t = Instant::now();
    let scene = host::Scene::load(&public)?;
    println!("JIT {}  묶음 실행 {:?}", if scene.jit { "켜짐" } else { "꺼짐" }, t.elapsed());
    if let Ok(Value::Array(poses)) = serde_json::from_str(&pose) {
        return tour(&scene, &poses);
    }
    let t = Instant::now();
    scene.open(&pose, |_| ())?;
    println!("장면 준비 {:?}", t.elapsed());
    scene.settle()?;
    println!("{}", scene.tally()?);
    let t = Instant::now();
    let packet = scene.take()?;
    println!("첫 묶음 {:.1} MB {:?}", packet.len() as f64 / 1e6, t.elapsed());
    if let Some(file) = write {
        std::fs::write(file, &packet).map_err(|e| e.to_string())?;
    }
    let mut same = true;
    if let Some(file) = files.get(1) {
        let dump = std::fs::read(file).map_err(|e| e.to_string())?;
        let expected = digest(&dump)?;
        for ((name, a), (_, b)) in digest(&packet)?.into_iter().zip(expected) {
            same &= a == b;
            println!("{} {name}: 앱 {a}  덤프 {b}", if a == b { "일치" } else { "다름" });
        }
        let (worst, beyond) = distance(&packet, &dump)?;
        same &= beyond == 0;
        let word = if beyond == 0 { "일치" } else { "다름" };
        println!("{word} 인스턴스·draw 값: 최대 차이 {worst:.2e}, f32 끝자리를 넘는 값 {beyond}개");
    }
    if frames > 0 {
        let (mut times, mut sizes) = (Vec::new(), Vec::new());
        for _ in 0..frames {
            let t = Instant::now();
            let bytes = scene.frame(1. / 60.)?;
            times.push(t.elapsed().as_secs_f64() * 1e3);
            sizes.push(bytes.len() as f64 / 1e6);
        }
        for (name, list) in [("갱신 ms", &mut times), ("묶음 MB", &mut sizes)] {
            list.sort_by(f64::total_cmp);
            let at = |q: f64| list[((list.len() - 1) as f64 * q) as usize];
            println!("{name}: p50 {:.2}  p95 {:.2}  최대 {:.2}", at(0.5), at(0.95), at(1.));
        }
    }
    Ok(same)
}

fn main() {
    // The scene code recurses deeper than the default stack of a test thread.
    let thread = std::thread::Builder::new().stack_size(16 << 20).spawn(run).unwrap();
    match thread.join().expect("장면 스레드") {
        Ok(true) => {}
        Ok(false) => std::process::exit(1),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    }
}
