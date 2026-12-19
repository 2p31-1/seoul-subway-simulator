//! 앱에서 렌더러를 쓰는 자리. 렌더러 자체는 `seoul-render` 크레이트다.
pub use seoul_render::*;
use std::path::PathBuf;

/// 재질 사진과 자료가 든 웹의 `public` 폴더.
fn public() -> Result<PathBuf, String> {
    let data = crate::data_path("");
    let found = data.ancestors().find(|d| d.join("materials").is_dir());
    Ok(found.ok_or("public/materials 폴더를 찾을 수 없습니다.")?.to_path_buf())
}

/// 웹 장면 묶음 전용 옵션이면 실행하고 결과를 돌려준다. 쓰는 법은 [`tool::command`]에 있다.
///
/// `.scn` 대신 포즈 JSON을 주면 앱 안의 JavaScriptCore가 만든 장면을 그린다.
/// `--native`를 더하면 JavaScript 없이 이식한 장면만으로 그린다.
/// `--ported track`이면 선로 칸을 이식한 코드로 그린다(docs/metal-parity/host.md).
pub fn command(args: &[String]) -> Option<Result<(), String>> {
    let public = match public() {
        Ok(p) => p,
        Err(e) => return Some(Err(e)),
    };
    if let Some(done) = crate::host::pose::command(args, &public) {
        return Some(done);
    }
    let mut args = args.to_vec();
    let ported = args.iter().position(|a| a == "--ported").filter(|i| i + 1 < args.len());
    let ported = ported.map(|i| args.drain(i..i + 2).nth(1).unwrap());
    #[cfg(target_os = "macos")]
    let mut open = |scene: &std::path::Path| {
        let json = scene.extension().is_some_and(|e| e == "json");
        json.then(|| live(scene, &public, ported.as_deref()))
    };
    #[cfg(not(target_os = "macos"))]
    let mut open = |_: &std::path::Path| ported.as_ref().map(|_| Err("--ported는 macOS에서만 쓴다.".into()));
    tool::command(&args, &public, &mut open)
}

/// 앱 안에서 장면을 만들고, 다음 프레임의 변경을 만드는 함수를 함께 준다.
#[cfg(target_os = "macos")]
fn live(pose: &std::path::Path, public: &std::path::Path, ported: Option<&str>) -> Result<tool::Live, String> {
    let start = std::time::Instant::now();
    let pose = std::fs::read_to_string(pose).map_err(|e| format!("{}: {e}", pose.display()))?;
    let world = crate::host::Scene::load(public)?;
    world.open(&pose, |_| ())?;
    if let Some(parts) = ported {
        world.replace(parts)?;
    }
    world.settle()?;
    let first = world.take()?;
    println!("장면 만들기 {:.0} ms", start.elapsed().as_secs_f64() * 1000.);
    let mut swap = crate::host::swap::Swap::new(public);
    Ok(tool::Live {
        first,
        after: Box::new(move |renderer, packet| {
            swap.follow(packet, renderer, scene::Renderer::surfaces, true).map(drop)
        }),
        next: Box::new(move |_| world.frame(1. / 60.)),
    })
}
