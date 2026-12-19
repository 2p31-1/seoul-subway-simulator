//! 셰이더를 쓰기 전에 미리 컴파일한다. Metal은 소스로 만든 셰이더를 처음 한 번만 길게 컴파일하고
//! 다음부터는 시스템의 캐시에서 꺼낸다. 메뉴와 로딩 화면 동안 다른 스레드에서 그 처음을 치른다.
//!
//! 무엇을 만들지는 `warm.json`에 있다. `examples/world.rs --warm`이 대표 장면들에서 모은다.
use super::{
    glsl,
    gpu::{Shader, State, build, translate},
    program::{Params, Source, origin, source},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
};
use wgpu as g;

/// 셰이더 변형 하나와 그것을 쓰는 파이프라인들.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Entry {
    pub params: Params,
    /// 고친 셰이더의 이름. 비어 있으면 three.js의 원문이다.
    pub key: String,
    pub states: Vec<State>,
}

/// 번역을 끝낸 셰이더. 그리는 쪽이 같은 변형을 다시 번역하지 않게 남겨 둔다.
pub type Memo = Arc<Mutex<HashMap<(Params, u64), glsl::Program>>>;

#[derive(Default)]
pub struct Warmer {
    left: Arc<AtomicUsize>,
}

/// 앱에 든 목록.
pub fn list() -> Vec<Entry> {
    serde_json::from_str(include_str!("warm.json")).expect("warm list")
}

/// 파일에서 읽은 목록. 모으는 도구가 쓴다.
pub fn list_at(path: &std::path::Path) -> Result<Vec<Entry>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

/// 낮은 화질의 변형. 그림자가 없고 표본이 하나라 셰이더부터 다르다.
fn low(list: &[Entry]) -> Vec<Entry> {
    let mut out: Vec<Entry> = vec![];
    for e in list.iter().filter(|e| e.states.iter().any(|s| s.color.is_some())) {
        let mut e = e.clone();
        e.params.shadows = false;
        (e.params.lights.directional_shadows, e.params.lights.spot_shadows) = (0, 0);
        e.states.retain(|s| s.color.is_some());
        e.states.iter_mut().for_each(|s| s.samples = 1);
        let old = out.iter_mut().find(|o| (&o.params, &o.key) == (&e.params, &e.key));
        let states = std::mem::take(&mut e.states);
        let entry = match old {
            Some(old) => old,
            None => {
                out.push(e);
                out.last_mut().unwrap()
            }
        };
        for state in states {
            if !entry.states.contains(&state) {
                entry.states.push(state);
            }
        }
    }
    out
}

/// 먼저 만들 것과 나중에 만들 것. 지금 화질을 앞에 두고 다른 화질은 뒤에서 이어 만든다.
pub fn order(low_quality: bool) -> [Vec<Entry>; 2] {
    let high = list();
    let low = low(&high);
    if low_quality { [low, high] } else { [high, low] }
}

impl Warmer {
    /// 아직 남은 셰이더의 수.
    pub fn left(&self) -> usize {
        self.left.load(Ordering::Relaxed)
    }

    /// `later`는 세지 않으므로 로딩 화면이 기다리지 않는다.
    pub fn start(&self, device: &g::Device, memo: &Memo, [entries, later]: [Vec<Entry>; 2]) {
        let first = entries.len();
        self.left.fetch_add(first, Ordering::Relaxed);
        // 장면을 만드는 스레드에 자리를 남긴다.
        let workers = std::thread::available_parallelism().map_or(4, |n| n.get()).div_ceil(2);
        let queue = Arc::new(Mutex::new(entries.into_iter().chain(later).enumerate()));
        for k in 0..workers {
            let (queue, device, memo, left) = (queue.clone(), device.clone(), memo.clone(), self.left.clone());
            let work = move || {
                loop {
                    let next = queue.lock().unwrap().next();
                    let Some((k, entry)) = next else {
                        return;
                    };
                    if let Err(e) = compile(&device, &memo, &entry) {
                        eprintln!("미리 만들지 못한 셰이더: {e}");
                    }
                    if k < first {
                        left.fetch_sub(1, Ordering::Relaxed);
                    }
                }
            };
            std::thread::Builder::new().name(format!("shader {k}")).spawn(work).expect("shader compiler");
        }
    }
}

fn compile(device: &g::Device, memo: &Memo, entry: &Entry) -> Result<(), String> {
    let Entry { params, key, states } = entry;
    let (from, source) = source(&params.kind, key).ok_or_else(|| format!("{} {key}의 원문이 없습니다.", params.kind))?;
    let program = translate(params, key, &source)?;
    memo.lock().unwrap().insert((params.clone(), origin(from, &source)), program.clone());
    let shader = Shader::new(device, key, program);
    for state in states {
        build(device, &shader, state);
    }
    Ok(())
}

/// 이 렌더러가 지금까지 쓴 변형을 목록 파일에 더한다. 목록을 모으는 도구가 부른다.
pub fn collect(renderer: &super::scene::Renderer, path: &std::path::Path) -> Result<(usize, usize), String> {
    let mut list = list_at(path)?;
    for e in renderer.gpu.manifest() {
        match list.iter_mut().find(|o| (&o.params, &o.key) == (&e.params, &e.key)) {
            Some(old) => {
                let fresh: Vec<_> = e.states.into_iter().filter(|s| !old.states.contains(s)).collect();
                old.states.extend(fresh);
            }
            None => list.push(e),
        }
    }
    // 한 줄에 하나씩 적어 무엇이 늘었는지 보이게 한다.
    let lines: Vec<String> = list.iter().map(|e| serde_json::to_string(e).unwrap()).collect();
    std::fs::write(path, format!("[\n{}\n]\n", lines.join(",\n"))).map_err(|e| e.to_string())?;
    Ok((list.len(), list.iter().map(|e| e.states.len()).sum()))
}

enum Job {
    Shader(Params, String, u64, Source),
    Pipeline(usize, Arc<Shader>, State),
}

pub enum Made {
    Shader(Params, String, u64, Result<Box<Shader>, String>),
    Pipeline(usize, g::RenderPipeline),
}

/// 주행 중에 처음 나온 셰이더와 파이프라인을 그리는 스레드 밖에서 만든다.
pub struct Builder {
    ask: mpsc::Sender<Job>,
    got: mpsc::Receiver<Made>,
    asked: HashSet<(Params, u64)>,
    left: usize,
}

impl Builder {
    pub fn new(device: g::Device, memo: Memo) -> Self {
        let (ask, jobs) = mpsc::channel::<Job>();
        let (give, got) = mpsc::channel();
        let jobs = Arc::new(Mutex::new(jobs));
        for k in 0..4 {
            let (jobs, give, device, memo) = (jobs.clone(), give.clone(), device.clone(), memo.clone());
            let work = move || {
                loop {
                    let next = jobs.lock().unwrap().recv();
                    let made = match next {
                        Ok(Job::Shader(params, key, origin, source)) => {
                            let ready = memo.lock().unwrap().remove(&(params.clone(), origin));
                            let program = ready.map_or_else(|| translate(&params, &key, &source), Ok);
                            let shader = program.map(|p| Box::new(Shader::new(&device, &key, p)));
                            Made::Shader(params, key, origin, shader)
                        }
                        Ok(Job::Pipeline(id, shader, state)) => Made::Pipeline(id, build(&device, &shader, &state)),
                        Err(_) => return,
                    };
                    if give.send(made).is_err() {
                        return;
                    }
                }
            };
            std::thread::Builder::new().name(format!("pipeline {k}")).spawn(work).expect("shader compiler");
        }
        Self {
            ask,
            got,
            asked: HashSet::new(),
            left: 0,
        }
    }

    pub fn shader(&mut self, params: Params, key: &str, origin: u64, source: Source) {
        if self.asked.insert((params.clone(), origin)) {
            self.send(Job::Shader(params, key.into(), origin, source));
        }
    }

    pub fn pipeline(&mut self, id: usize, shader: Arc<Shader>, state: State) {
        self.send(Job::Pipeline(id, shader, state));
    }

    fn send(&mut self, job: Job) {
        self.left += 1;
        self.ask.send(job).expect("shader compiler");
    }

    pub fn collect(&mut self, wait: bool) -> Vec<Made> {
        let mut out = vec![];
        while self.left > 0 {
            let next = if wait { self.got.recv().ok() } else { self.got.try_recv().ok() };
            let Some(made) = next else {
                break;
            };
            self.left -= 1;
            out.push(made);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_shader_translates_and_is_listed_once() {
        let list = list();
        assert!(list.len() > 90);
        for (i, e) in list.iter().enumerate() {
            let (_, source) = source(&e.params.kind, &e.key).unwrap_or_else(|| panic!("{} {}", e.params.kind, e.key));
            let program = translate(&e.params, &e.key, &source).unwrap();
            for state in &e.states {
                // 목록을 모은 뒤 셰이더의 입력이 바뀌면 어긋난다.
                assert_eq!(state.inputs.len(), program.attributes.len(), "{} {}", e.params.kind, e.key);
            }
            assert!(list[..i].iter().all(|o| (&o.params, &o.key) != (&e.params, &e.key)));
        }
    }

    #[test]
    fn low_quality_has_its_own_shaders_without_shadows() {
        let [first, later] = order(true);
        assert_eq!(later, list());
        assert!(!first.is_empty() && first.len() < later.len());
        for e in &first {
            assert!(!e.params.shadows && e.params.lights.spot_shadows == 0);
            assert!(e.states.iter().all(|s| s.samples == 1 && s.color.is_some()));
            let (_, source) = source(&e.params.kind, &e.key).unwrap();
            assert_eq!(translate(&e.params, &e.key, &source).unwrap().attributes.len(), e.states[0].inputs.len());
        }
    }
}
