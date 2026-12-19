//! 장면 하나를 그릴 때 Metal에 넘어가는 셰이더 소스를 파일로 적는다. 컴파일 시간을 재는 자료다.
//!
//! `cargo run --release -p seoul-render --example dump-msl -- a.scn <폴더>`
//! 파이프라인마다 `<번호>.vertex.metal`, `<번호>.fragment.metal`이 생긴다. 깊이만 쓰면 뒤의 것이 없다.
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
    thread::ThreadId,
};

struct Dump {
    folder: PathBuf,
    /// 다음 번호와 스레드마다 마지막 정점 셰이더의 번호.
    state: Mutex<(usize, HashMap<ThreadId, usize>)>,
}

impl log::Log for Dump {
    fn enabled(&self, m: &log::Metadata) -> bool {
        m.target().contains("metal")
    }
    fn log(&self, r: &log::Record) {
        let text = r.args().to_string();
        let Some(rest) = text.strip_prefix("Naga generated shader for entry point") else {
            return;
        };
        let (head, source) = rest.split_once('\n').unwrap();
        let mut state = self.state.lock().unwrap();
        let me = std::thread::current().id();
        let (n, stage) = if head.contains("Vertex") {
            state.0 += 1;
            let n = state.0;
            state.1.insert(me, n);
            (n, "vertex")
        } else {
            let Some(n) = state.1.get(&me) else {
                eprintln!("{head}");
                return;
            };
            (*n, "fragment")
        };
        std::fs::write(self.folder.join(format!("{n:03}.{stage}.metal")), source).unwrap();
    }
    fn flush(&self) {}
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let folder = PathBuf::from(&args[2]);
    std::fs::create_dir_all(&folder).unwrap();
    static DUMP: OnceLock<Dump> = OnceLock::new();
    log::set_logger(DUMP.get_or_init(|| Dump { folder, state: Default::default() })).unwrap();
    log::set_max_level(log::LevelFilter::Debug);
    let public = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../public"));
    let mut renderer = seoul_render::scene::Renderer::headless(public.to_path_buf()).unwrap();
    renderer.apply(&std::fs::read(&args[1]).unwrap()).unwrap();
    renderer.render([1440, 810]);
    renderer.wait();
    println!("파이프라인 {}", renderer.gpu.pipelines());
}
