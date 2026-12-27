//! 앱에서 렌더러를 쓰는 자리. 렌더러 자체는 `seoul-render` 크레이트다.
pub use seoul_render::*;
use std::path::PathBuf;

/// 재질 사진과 자료가 든 `native/assets` 폴더.
fn public() -> Result<PathBuf, String> {
    let data = crate::data_path("");
    let found = data.ancestors().find(|d| d.join("materials").is_dir());
    Ok(found.ok_or("native/assets/materials 폴더를 찾을 수 없습니다.")?.to_path_buf())
}

/// 웹 장면 묶음 전용 옵션이면 실행하고 결과를 돌려준다. 쓰는 법은 [`tool::command`]에 있다.
///
/// 포즈 JSON과 `--native`를 주면 앱의 장면을 그린다.
pub fn command(args: &[String]) -> Option<Result<(), String>> {
    let public = match public() {
        Ok(p) => p,
        Err(e) => return Some(Err(e)),
    };
    if let Some(done) = crate::host::pose::command(args, &public) {
        return Some(done);
    }
    let mut open = |scene: &std::path::Path| {
        let json = scene.extension().is_some_and(|e| e == "json");
        json.then(|| Err("포즈 JSON을 그리려면 --native를 더하세요.".into()))
    };
    tool::command(args, &public, &mut open)
}
