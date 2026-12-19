//! 셰이더를 쓰기 전에 미리 컴파일한다. Metal은 소스로 만든 셰이더를 처음 한 번만 길게 컴파일하고
//! 다음부터는 시스템의 캐시에서 꺼낸다. 메뉴와 로딩 화면 동안 다른 스레드에서 그 처음을 치른다.
//!
//! 무엇을 만들지는 `warm.json`에 있다. `examples/world.rs --warm`이 대표 장면들에서 모은다.
use super::{
    glsl,
    gpu::{Shader, State, build, translate},
    program::{Params, origin, source},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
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

impl Warmer {
    /// 아직 남은 셰이더의 수.
    pub fn left(&self) -> usize {
        self.left.load(Ordering::Relaxed)
    }

    pub fn start(&self, device: &g::Device, memo: &Memo, entries: Vec<Entry>) {
        self.left.fetch_add(entries.len(), Ordering::Relaxed);
        // 장면을 만드는 스레드에 자리를 남긴다.
        let workers = std::thread::available_parallelism().map_or(4, |n| n.get()).div_ceil(2);
        let queue = Arc::new(Mutex::new(entries.into_iter()));
        for k in 0..workers {
            let (queue, device, memo, left) = (queue.clone(), device.clone(), memo.clone(), self.left.clone());
            let work = move || {
                loop {
                    let next = queue.lock().unwrap().next();
                    let Some(entry) = next else {
                        return;
                    };
                    if let Err(e) = compile(&device, &memo, &entry) {
                        eprintln!("미리 만들지 못한 셰이더: {e}");
                    }
                    left.fetch_sub(1, Ordering::Relaxed);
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
}
