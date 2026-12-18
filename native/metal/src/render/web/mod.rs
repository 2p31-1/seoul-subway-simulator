//! 웹 장면 묶음을 그리는 렌더러. 형상과 배치는 웹 코드가 만들고, 여기서는
//! three.js의 WebGL 렌더러와 같은 규칙으로 그린다.
mod environment;
mod film;
pub mod glsl;
mod gpu;
pub mod program;
pub mod scene;
pub mod scn;
pub mod texture;

use std::{path::Path, time::Instant};

fn open() -> Result<scene::Renderer, String> {
    let data = crate::data_path("");
    let public = data
        .ancestors()
        .find(|d| d.join("materials").is_dir())
        .ok_or("public/materials 폴더를 찾을 수 없습니다.")?;
    scene::Renderer::headless(public.to_path_buf())
}

/// 재질 대조용. 묶음마다 렌더 타깃 패스의 선형 화소를 `<이름>.<순번>.metal.f16`에 쓴다.
pub fn targets(folder: &Path, files: &[std::path::PathBuf]) -> Result<(), String> {
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let mut renderer = open()?;
    for file in files {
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
pub fn capture(scene: &Path, output: Option<&Path>, size: Option<[u32; 2]>, frames: u64) -> Result<(), String> {
    let data = std::fs::read(scene).map_err(|e| format!("{}: {e}", scene.display()))?;
    let mut renderer = open()?;
    let start = Instant::now();
    renderer.apply(&data)?;
    println!("장면 올리기 {:.0} ms", start.elapsed().as_secs_f64() * 1000.);
    let size = size.unwrap_or([1440, 810]);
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
    if frames > 1 {
        let mut cpu = vec![];
        let mut total = vec![];
        for _ in 1..frames {
            let start = Instant::now();
            renderer.render(size);
            cpu.push(start.elapsed().as_secs_f64() * 1000.);
            renderer.wait();
            total.push(start.elapsed().as_secs_f64() * 1000.);
        }
        for (name, list) in [("CPU 기록", &mut cpu), ("GPU 완료까지", &mut total)] {
            list.sort_by(f64::total_cmp);
            println!(
                "{name} 중앙값 {:.2} ms  95% {:.2} ms",
                list[list.len() / 2],
                list[list.len() * 95 / 100]
            );
        }
    }
    for (reason, count) in &stats.skipped {
        println!("빠진 그리기 {count}: {reason}");
    }
    if let Some(path) = output {
        let rgba = renderer.pixels();
        let file = std::fs::File::create(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut png = png::Encoder::new(std::io::BufWriter::new(file), size[0], size[1]);
        png.set_color(png::ColorType::Rgba);
        png.set_depth(png::BitDepth::Eight);
        png.write_header()
            .and_then(|mut w| w.write_image_data(&rgba))
            .map_err(|e| e.to_string())?;
        println!("Saved {}", path.display());
    }
    Ok(())
}
