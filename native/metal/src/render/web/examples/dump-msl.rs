//! Metal에 넘어가는 셰이더 소스를 파일로 적는다. 컴파일 시간을 재거나 다른 기기용으로 컴파일해 보는 자료다.
//!
//! `cargo run --release -p seoul-render --example dump-msl -- a.scn <폴더>`: 장면 하나를 그릴 때의 것.
//! `... -- all <폴더> [a.wgsl ...]`: 미리 만들 목록 전부와 후처리 패스, 그리고 적어 준 WGSL 파일.
//! `... -- old <폴더>`: 같은 목록을 무게중심 좌표가 없는 GPU(A13 이하와 시뮬레이터)에서 쓰는 변형으로.
//! `scripts/check-msl.py`가 이것을 iOS용으로도 컴파일한다.
//!
//! 파이프라인마다 `<번호>.vertex.metal`, `<번호>.fragment.metal`이 생긴다. 깊이만 쓰면 뒤의 것이 없다.
//! `all`과 `old`는 색 형식과 혼합 같은 파이프라인의 상태도 `<번호>.json`에 적는다.
use seoul_render::{glsl, gpu, warm};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock},
    thread::ThreadId,
};

static DUMP: OnceLock<Dump> = OnceLock::new();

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
            // 정점 셰이더가 앞에 없는 것은 wgpu가 기기를 열 때 만드는 계산 셰이더다.
            match state.1.get(&me) {
                Some(n) if head.contains("Fragment") => (*n, "fragment"),
                _ => {
                    state.0 += 1;
                    (state.0, "compute")
                }
            }
        };
        std::fs::write(self.folder.join(format!("{n:03}.{stage}.metal")), source).unwrap();
    }
    fn flush(&self) {}
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let folder = PathBuf::from(&args[2]);
    std::fs::create_dir_all(&folder).unwrap();
    log::set_logger(DUMP.get_or_init(|| Dump { folder, state: Default::default() })).unwrap();
    log::set_max_level(log::LevelFilter::Debug);
    let public = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../public"));
    let mut renderer = seoul_render::scene::Renderer::headless(public.to_path_buf()).unwrap();
    if args[1] == "all" {
        all(&renderer.gpu.device, &args[2]);
        return rest(&args[2], &args[3..]);
    }
    if args[1] == "old" {
        glsl::SEPARATE.store(false, std::sync::atomic::Ordering::Relaxed);
        return all(&renderer.gpu.device, &args[2]);
    }
    renderer.apply(&std::fs::read(&args[1]).unwrap()).unwrap();
    renderer.render([1440, 810]);
    renderer.wait();
    println!("파이프라인 {}", renderer.gpu.pipelines());
}

/// 미리 만들 목록 전부. 그릴 때처럼 파이프라인을 만들어 기록에서 받는다.
fn all(device: &wgpu::Device, folder: &str) {
    assert!(device.features().contains(wgpu::Features::SHADER_BARYCENTRICS), "무게중심 좌표를 쓰는 셰이더가 빠진다");
    let mut made = 0;
    for from in [warm::Origin::Native, warm::Origin::Packets] {
        for entry in warm::order(from, false).into_iter().flatten() {
            let shader = gpu::Shader::new(device, &entry.key, warm::program(&entry).unwrap());
            for state in &entry.states {
                gpu::build(device, &Default::default(), &shader, state);
                // 셰이더는 부른 스레드에서 옮기므로 마지막 번호가 이 파이프라인의 것이다.
                let n = DUMP.get().unwrap().state.lock().unwrap().0;
                let text = serde_json::to_string(state).unwrap();
                std::fs::write(Path::new(folder).join(format!("{n:03}.json")), text).unwrap();
            }
            made += entry.states.len();
        }
    }
    println!("파이프라인 {made}");
}

/// 파이프라인의 상태가 목록에 없는 것은 같은 번역기(naga)로 직접 옮긴다.
fn rest(folder: &str, files: &[String]) {
    let mut texts = vec![];
    for (params, source) in seoul_shaders::passes() {
        let p = seoul_shaders::translate(&params, "", source).unwrap();
        let name = format!("pass-{}-{}", params.kind, params.name);
        texts.extend([(format!("{name}.vertex"), p.vertex), (format!("{name}.fragment"), p.fragment)]);
    }
    for file in files {
        let name = Path::new(file).file_stem().unwrap().to_string_lossy().into_owned();
        texts.push((name, std::fs::read_to_string(file).unwrap()));
    }
    for (name, text) in &texts {
        std::fs::write(Path::new(folder).join(format!("{name}.metal")), metal(text)).unwrap();
    }
    println!("그 밖의 모듈 {}", texts.len());
}

fn metal(text: &str) -> String {
    use wgpu::naga::{back::msl, front::wgsl, valid};
    let module = wgsl::parse_str(text).unwrap();
    let info = valid::Validator::new(valid::ValidationFlags::all(), valid::Capabilities::all()).validate(&module).unwrap();
    let options = msl::Options { lang_version: (4, 0), fake_missing_bindings: true, ..Default::default() };
    msl::write_string(&module, &info, &options, &Default::default()).unwrap().0
}
