//! 웹 장면 묶음을 그리는 렌더러. 형상과 배치는 웹 코드가 만들고, 여기서는
//! three.js의 WebGL 렌더러와 같은 규칙으로 그린다.
mod canvas;
mod environment;
mod film;
pub mod glsl;
mod gpu;
mod material;
mod native;
mod profile;
pub mod program;
pub mod scene;
pub mod scn;
#[cfg(feature = "oracle")]
mod swap;
pub mod texture;

use std::{path::Path, time::Instant};

/// 재질 사진과 자료가 든 웹의 `public` 폴더.
fn public() -> Result<std::path::PathBuf, String> {
    let data = crate::data_path("");
    let found = data.ancestors().find(|d| d.join("materials").is_dir());
    Ok(found.ok_or("public/materials 폴더를 찾을 수 없습니다.")?.to_path_buf())
}

fn open() -> Result<scene::Renderer, String> {
    scene::Renderer::headless(public()?)
}

/// 웹 장면 묶음 전용 옵션이면 실행하고 결과를 돌려준다.
///
/// `--scene a.scn [--capture a.png] [--scene b.scn --capture b.png ...] [--frames N] [--size WxH]`
/// `--scene-targets 폴더 a.scn ...`
///
/// `--ported track`: 포즈 JSON의 선로 칸을 이식한 코드로 그린다(docs/metal-parity/host.md).
///
/// `.scn` 대신 포즈 JSON을 주면 앱 안의 JavaScriptCore가 만든 장면을 그린다.
pub fn command(args: &[String]) -> Option<Result<(), String>> {
    // 비교 도구는 다른 캡처와 같이 --headless --mute를 앞에 붙인다. 여기서는 늘 그렇다.
    let flags = args.iter().take_while(|a| matches!(a.as_str(), "--headless" | "--mute"));
    let args = &args[flags.count()..];
    match args.first().map(String::as_str) {
        Some("--scene") => Some(scenes(args)),
        Some("--scene-targets") => Some(match args.get(1) {
            Some(folder) => targets(Path::new(folder), &args[2..]),
            None => Err("--scene-targets 폴더 file.scn...".into()),
        }),
        #[cfg(feature = "oracle")]
        Some("--scene-port") => Some(args.get(1).ok_or("--scene-port 경로".into()).and_then(|base| swap::compare(base))),
        _ => None,
    }
}

fn scenes(args: &[String]) -> Result<(), String> {
    let mut jobs: Vec<(&str, Option<&str>)> = vec![];
    let (mut frames, mut size, mut ported) = (1, [1440, 810], None);
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if matches!(arg.as_str(), "--mute" | "--headless") {
            continue;
        }
        let value = rest.next().ok_or_else(|| format!("{arg} 값이 필요합니다."))?;
        match arg.as_str() {
            "--scene" => jobs.push((value, None)),
            "--capture" => jobs.last_mut().unwrap().1 = Some(value),
            "--frames" => frames = value.parse().map_err(|_| "--frames 정수")?,
            "--ported" => ported = Some(value.as_str()),
            "--size" => {
                let pair = value.split_once('x').and_then(|(w, h)| Some([w.parse().ok()?, h.parse().ok()?]));
                size = pair.filter(|s| s.iter().all(|v| (1..=8192).contains(v))).ok_or("--size WxH")?;
            }
            _ => return Err(format!("--scene과 함께 쓸 수 없는 옵션 {arg}")),
        }
    }
    let mut renderer = open()?;
    for (scene, output) in jobs {
        println!("{scene}");
        capture(&mut renderer, Path::new(scene), output.map(Path::new), size, frames, ported)?;
    }
    Ok(())
}

/// 재질 대조용. 묶음마다 렌더 타깃 패스의 선형 화소를 `<이름>.<순번>.metal.f16`에 쓴다.
fn targets(folder: &Path, files: &[String]) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let mut renderer = open()?;
    for file in files.iter().map(Path::new) {
        let data = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
        renderer.apply(&data)?;
        let stats = renderer.render([16, 16]);
        let name = file.file_stem().unwrap_or_default().to_string_lossy();
        let images = renderer.target_images();
        for (k, image) in images.iter().enumerate() {
            let path = folder.join(format!("{name}.{k}.metal.f16"));
            std::fs::write(&path, image).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        println!("{name} 화면 {} 빠짐 {}", images.len(), stats.skipped.values().sum::<usize>());
    }
    Ok(())
}

/// `.scn` 파일 하나를 화면 밖에서 그려 PNG로 저장한다.
fn capture(renderer: &mut scene::Renderer, scene: &Path, output: Option<&Path>, size: [u32; 2], frames: u64, ported: Option<&str>) -> Result<(), String> {
    let mut data = std::fs::read(scene).map_err(|e| format!("{}: {e}", scene.display()))?;
    #[cfg(target_os = "macos")]
    let mut host = None;
    #[cfg(target_os = "macos")]
    if scene.extension().is_some_and(|e| e == "json") {
        let start = Instant::now();
        let pose = String::from_utf8(data).map_err(|e| e.to_string())?;
        let world = crate::host::Scene::load(&public()?)?;
        world.open(&pose, |_| ())?;
        if let Some(parts) = ported {
            world.replace(parts)?;
        }
        world.settle()?;
        data = world.take()?;
        println!("장면 만들기 {:.0} ms", start.elapsed().as_secs_f64() * 1000.);
        host = Some(world);
    }
    let start = Instant::now();
    renderer.apply(&data)?;
    #[cfg(target_os = "macos")]
    let mut swap = crate::host::swap::Swap::new(&public()?);
    #[cfg(target_os = "macos")]
    swap.follow(&data, renderer, scene::Renderer::surfaces, true)?;
    println!("장면 올리기 {:.0} ms", start.elapsed().as_secs_f64() * 1000.);
    let start = Instant::now();
    let stats = renderer.render(size);
    renderer.wait();
    println!(
        "첫 화면 {:.0} ms  그리기 {}  삼각형 {}  프로그램 {}",
        start.elapsed().as_secs_f64() * 1000.,
        stats.draws,
        stats.triangles,
        renderer.gpu.shaders.len()
    );
    println!(
        "  번역 {:.0} ms  컴파일 {:.0} ms  파이프라인 {}",
        renderer.gpu.translating.as_secs_f64() * 1000.,
        renderer.gpu.compiling.as_secs_f64() * 1000.,
        renderer.gpu.pipelines()
    );
    if frames > 1 {
        let (mut built, mut applied): (Vec<f64>, Vec<f64>) = (vec![], vec![]);
        renderer.profile(true);
        let mut cpu = vec![];
        let mut total = vec![];
        for _ in 1..frames {
            #[cfg(target_os = "macos")]
            if let Some(host) = &host {
                let start = Instant::now();
                let change = host.frame(1. / 60.)?;
                built.push(start.elapsed().as_secs_f64() * 1000.);
                let start = Instant::now();
                renderer.apply(&change)?;
                swap.follow(&change, renderer, scene::Renderer::surfaces, true)?;
                applied.push(start.elapsed().as_secs_f64() * 1000.);
            }
            let start = Instant::now();
            renderer.render(size);
            cpu.push(start.elapsed().as_secs_f64() * 1000.);
            renderer.wait();
            total.push(start.elapsed().as_secs_f64() * 1000.);
            let gpu = &mut renderer.gpu;
            if let Some(profiler) = &mut gpu.profiler {
                profiler.collect(&gpu.device, &gpu.queue);
            }
        }
        for (name, list) in [
            ("장면 갱신", &mut built),
            ("변경 올리기", &mut applied),
            ("CPU 기록", &mut cpu),
            ("GPU 완료까지", &mut total),
        ] {
            if list.is_empty() {
                continue;
            }
            list.sort_by(f64::total_cmp);
            println!(
                "{name} 중앙값 {:.2} ms  95% {:.2} ms",
                list[list.len() / 2],
                list[list.len() * 95 / 100]
            );
        }
    }
    if let Some(profiler) = &mut renderer.gpu.profiler {
        for (name, list) in &mut profiler.times {
            list.sort_by(f64::total_cmp);
            println!("  GPU {name} 중앙값 {:.2} ms  ({}프레임)", list[list.len() / 2], list.len());
        }
    }
    renderer.profile(false);
    for (reason, count) in &stats.skipped {
        println!("빠진 그리기 {count}: {reason}");
    }
    if let Some(path) = output {
        save(path, size, &renderer.pixels())?;
        println!("Saved {}", path.display());
    }
    Ok(())
}

fn save(path: &Path, size: [u32; 2], rgba: &[u8]) -> Result<(), String> {
    let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut png = png::Encoder::new(std::io::BufWriter::new(file), size[0], size[1]);
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    png.write_header()
        .and_then(|mut w| w.write_image_data(rgba))
        .map_err(|e| e.to_string())
}
