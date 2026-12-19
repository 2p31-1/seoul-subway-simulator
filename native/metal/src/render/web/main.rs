//! 장면 묶음만 그리는 작은 실행 파일. 앱 전체를 빌드하지 않고 렌더러를 시험한다.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let public = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../public"));
    let result = seoul_render::tool::command(&args, public, &mut |_| None);
    if let Err(e) = result.unwrap_or_else(|| Err("--scene a.scn [--capture a.png] [--frames N] [--size WxH]".into())) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
