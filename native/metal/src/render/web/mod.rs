//! 앱에서 렌더러를 쓰는 자리. 렌더러 자체는 `seoul-render` 크레이트다.
pub use seoul_render::*;
use std::path::PathBuf;

/// 재질 사진과 자료가 든 웹의 `public` 폴더.
fn public() -> Result<PathBuf, String> {
    let data = crate::data_path("");
    let found = data.ancestors().find(|d| d.join("materials").is_dir());
    Ok(found.ok_or("native/assets/materials 폴더를 찾을 수 없습니다.")?.to_path_buf())
}

/// 웹 장면 묶음 전용 옵션이면 실행하고 결과를 돌려준다. 쓰는 법은 [`tool::command`]에 있다.
///
/// `.scn` 대신 포즈 JSON을 주면 앱 안의 JavaScriptCore가 만든 장면을 그린다
/// (기능 web-oracle).
/// `--native`를 더하면 JavaScript 없이 이식한 장면만으로 그린다.
pub fn command(args: &[String]) -> Option<Result<(), String>> {
    let public = match public() {
        Ok(p) => p,
        Err(e) => return Some(Err(e)),
    };
    if let Some(done) = crate::host::pose::command(args, &public) {
        return Some(done);
    }
    #[cfg(feature = "web-oracle")]
    let mut open = |scene: &std::path::Path| {
        let json = scene.extension().is_some_and(|e| e == "json");
        json.then(|| live(scene, &public))
    };
    #[cfg(not(feature = "web-oracle"))]
    let mut open = |scene: &std::path::Path| {
        let json = scene.extension().is_some_and(|e| e == "json");
        json.then(|| Err("포즈를 웹 코드로 그리려면 --features web-oracle로 빌드하세요. 이식한 장면은 --native입니다.".into()))
    };
    tool::command(args, &public, &mut open)
}

/// 앱 안에서 장면을 만들고, 다음 프레임의 변경을 만드는 함수를 함께 준다.
#[cfg(feature = "web-oracle")]
fn live(pose: &std::path::Path, public: &std::path::Path) -> Result<tool::Live, String> {
    let start = std::time::Instant::now();
    let pose = std::fs::read_to_string(pose).map_err(|e| format!("{}: {e}", pose.display()))?;
    let world = crate::host::Scene::load(public)?;
    world.open(&pose, |_| ())?;
    world.settle()?;
    let first = world.take()?;
    println!("장면 만들기 {:.0} ms", start.elapsed().as_secs_f64() * 1000.);
    Ok(tool::Live {
        first,
        next: Box::new(move |_| world.frame(1. / 60.)),
    })
}
