//! 셰이더를 쓰기 전에 미리 컴파일한다. Metal은 소스로 만든 셰이더를 처음 한 번만 길게 컴파일하고
//! 다음부터는 시스템의 캐시에서 꺼낸다. 메뉴와 로딩 화면 동안 다른 스레드에서 그 처음을 치른다.
//!
//! 무엇을 만들지는 `warm.json`에 있다. `examples/world.rs --warm`이 대표 장면들에서 모은다.
use super::{
    filled::{self, Mark},
    film::HDR,
    gate::Gate,
    glsl,
    gpu::{Shader, State, build},
    program::{Params, Source, hash},
    ready::translate,
};
use seoul_shaders::named;
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet, VecDeque, hash_map::Entry as Slot},
    sync::{
        Arc, Condvar, Mutex,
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

/// 미리 만들어 둔 셰이더와 파이프라인. 처음 쓰는 프레임이 꺼내 간다.
pub type Store = Arc<Mutex<HashMap<Name, Compiled>>>;

type Name = (Params, u64);

/// 먼저 만든 쪽이 넣고 다른 쪽이 꺼낸다. 파이프라인은 자기를 만든 모듈을 놓지 않으므로, 따로 만들면
/// 같은 모듈이 끝까지 두 벌씩 남는다.
type Twin<T = Shader> = Arc<Mutex<Option<T>>>;

struct Task {
    name: Name,
    entry: Entry,
    /// 본 화면과 역 반사의 작업이 나눠 쓰는 셰이더.
    twin: Option<Twin>,
    /// 역 반사의 것. 첫 화면은 기다리지 않는다.
    probe: bool,
    /// 지금 화질의 것. [`Warmer::left`]가 세고, 만든 것을 남겨 둔다.
    now: bool,
    /// 다른 화질의 것을 다 만들면 적어 둘 자리.
    mark: Option<Arc<Mark>>,
}

/// 글이 같은 셰이더의 모듈. 재질이 달라도 정점이나 조각의 글은 같은 것이 많고, 모듈을 만드는 시간은
/// 거의 모두 글을 읽는 데 든다. 목록을 만드는 동안에만 두고 버린다.
struct Texts<T = g::ShaderModule>(Mutex<HashMap<u64, Twin<T>>>);

/// 만들 것의 줄.
#[derive(Default)]
struct Board {
    /// 줄을 채우는 중이다.
    filling: usize,
    queue: VecDeque<Task>,
    /// 역 반사의 것은 넣지 않는다.
    making: HashSet<Name>,
    /// 첫 화면을 그리는 중이다.
    held: usize,
}

#[derive(Default)]
pub struct Warmer {
    left: Arc<AtomicUsize>,
    board: Arc<(Mutex<Board>, Condvar)>,
    pub store: Store,
}

/// [`Warmer::hold`]가 준 것. 놓으면 다른 화질의 것을 이어서 만든다.
pub struct Hold(Arc<(Mutex<Board>, Condvar)>);

impl Drop for Hold {
    fn drop(&mut self) {
        self.0.0.lock().unwrap_or_else(|e| e.into_inner()).held -= 1;
        self.0.1.notify_all();
    }
}

/// 장면이 어디서 오는가. 정점 배치가 달라 파이프라인도 다르다.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    /// 이식한 Rust 장면.
    Native,
    /// 웹 장면 묶음.
    Packets,
}

/// 앱에 든 목록.
pub fn list(from: Origin) -> Vec<Entry> {
    let text = match from {
        Origin::Native => include_str!("warm.json"),
        Origin::Packets => include_str!("warm-web.json"),
    };
    serde_json::from_str(text).expect("warm list")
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
        e.params = e.params.without_shadows();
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

/// 본 화면의 재질은 역 반사를 찍는 여섯 면에도 나온다. 그 면은 다중 표본을 쓰지 않아 파이프라인이
/// 따로 필요한데, 목록을 모을 때 모든 재질이 역에서 보이지는 않으므로 여기서 채운다.
fn probed(e: &mut Entry) {
    let main = |s: &&State| s.color == Some(HDR) && s.samples > 1;
    let made: Vec<State> = e.states.iter().filter(main).map(|s| State { samples: 1, ..s.clone() }).collect();
    for state in made {
        if !e.states.contains(&state) {
            e.states.push(state);
        }
    }
}

/// 먼저 만들 것과 나중에 만들 것. 지금 화질을 앞에 두고 다른 화질은 뒤에서 이어 만든다.
pub fn order(from: Origin, low_quality: bool) -> [Vec<Entry>; 2] {
    let [high, low] = expand(list(from));
    if low_quality { [low, high] } else { [high, low] }
}

/// 목록에서 높은 화질과 낮은 화질에 만들 것을 이끌어 낸다.
fn expand(mut high: Vec<Entry>) -> [Vec<Entry>; 2] {
    high.iter_mut().for_each(probed);
    let low = low(&high);
    [high, low]
}

impl<T: Clone> Texts<T> {
    /// 같은 글을 두 스레드가 함께 청하면 하나만 만든다. `add`가 아니면 있는 것만 나눠 쓴다. 다른 화질의
    /// 모듈은 만들고 바로 버리는 것이라 여기 두면 그동안 메모리가 는다.
    fn share(&self, text: &str, add: bool, make: impl FnOnce() -> T) -> T {
        let name = hash(&[text]);
        let place = {
            let mut all = self.0.lock().unwrap();
            if add { Some(all.entry(name).or_default().clone()) } else { all.get(&name).cloned() }
        };
        let Some(place) = place else {
            return make();
        };
        // 앞의 것이 만들다 패닉했으면 비어 있으므로 다시 만든다.
        let mut place = place.lock().unwrap_or_else(|e| e.into_inner());
        place.get_or_insert_with(make).clone()
    }
}

impl Warmer {
    /// 아직 남은 셰이더의 수.
    pub fn left(&self) -> usize {
        self.left.load(Ordering::Relaxed)
    }

    /// 첫 화면을 그리는 동안 다른 화질의 것을 새로 시작하지 않는다. 그 화면을 기다리게 하는 컴파일에 자리를 내준다.
    pub fn hold(&self) -> Hold {
        self.board.0.lock().unwrap().held += 1;
        Hold(self.board.clone())
    }

    /// 줄에 있거나 만드는 중인 것을 먼저 만들어 달라고 하고 다 될 때까지 기다린다. 첫 화면은
    /// 목록 전체가 아니라 이것만 기다린다. 줄에 없는 것은 부르는 쪽이 만든다. 역 반사의 파이프라인도
    /// 기다리지 않는다. 지하역에서 시작하면 그리는 쪽이 만들며, 그때는 같은 셰이더의 소스가 이미
    /// 컴파일되어 있어 짧다.
    pub fn fetch(&self, names: &HashSet<Name>) {
        let (board, changed) = &*self.board;
        let mut b = changed.wait_while(board.lock().unwrap(), |b| b.filling > 0).unwrap();
        let ready = |name: &Name| self.store.lock().unwrap().contains_key(name);
        let Board { queue, making, .. } = &mut *b;
        let raised = raise(queue, names, |name| making.contains(name) || ready(name));
        self.left.fetch_add(raised, Ordering::Relaxed);
        // 쉬던 일꾼이 급해진 것을 가져가게 한다.
        changed.notify_all();
        let waiting = |b: &mut Board| b.making.iter().chain(b.queue.iter().filter(|t| t.now && !t.probe).map(|t| &t.name)).any(|n| names.contains(n));
        drop(changed.wait_while(b, waiting).unwrap());
    }

    /// `later`는 세지 않으므로 로딩 화면이 기다리지 않는다.
    pub fn start(&self, device: &g::Device, gate: &Arc<Gate>, [entries, later]: [Vec<Entry>; 2]) {
        let (entries, probes): (Vec<_>, Vec<_>) = entries
            .into_iter()
            .map(|e| {
                let (entry, probe) = apart(e);
                let twin = probe.is_some().then(Twin::default);
                ((entry, twin.clone()), probe.map(|p| (p, twin)))
            })
            .unzip();
        let probes: Vec<_> = probes.into_iter().flatten().collect();
        self.left.fetch_add(entries.len() + probes.len(), Ordering::Relaxed);
        let of = |list: Vec<(Entry, Option<Twin>)>, now, probe| list.into_iter().map(move |(entry, twin)| (entry, twin, now, probe));
        let all = of(entries, true, false).chain(of(probes, true, true));
        self.board.0.lock().unwrap().filling += 1;
        let (board, left) = (self.board.clone(), self.left.clone());
        let (store, device, gate) = (self.store.clone(), device.clone(), gate.clone());
        // 이름을 매기려면 원문을 모두 읽어야 해서 이것도 부르는 스레드 밖에서 한다.
        let fill = move || {
            // 전에 켰을 때 시스템의 캐시에 넣은 것은 다시 만들지 않는다.
            let (later, mark) = filled::rest(&device, later);
            let later = later.into_iter().map(|e| (e, None)).collect();
            for (entry, twin, now, probe) in all.chain(of(later, false, false)) {
                let task = named(&entry.params, &entry.key).map(|(origin, _)| Task {
                    name: (entry.params.clone(), origin),
                    entry,
                    twin,
                    now,
                    probe,
                    mark: mark.clone().filter(|_| !now),
                });
                match task {
                    Some(task) => {
                        let again = add(&mut board.0.lock().unwrap().queue, task);
                        if again {
                            left.fetch_sub(1, Ordering::Relaxed);
                        }
                    }
                    None if now => drop(left.fetch_sub(1, Ordering::Relaxed)),
                    None => {}
                }
            }
            board.0.lock().unwrap().filling -= 1;
            board.1.notify_all();
            // 화면과 장면을 만드는 스레드에 자리를 남긴다.
            let texts = Arc::new(Texts(Default::default()));
            let workers = std::thread::available_parallelism().map_or(4, |n| n.get()).saturating_sub(2).max(2);
            for k in 0..workers {
                let (board, left, store, device, gate, texts) =
                    (board.clone(), left.clone(), store.clone(), device.clone(), gate.clone(), texts.clone());
                let work = move || {
                    let mut back = false;
                    while let Some(task) = take(&board) {
                        // 앞의 것은 로딩 화면이 기다리므로 물리지 않는다.
                        if !task.now && !back {
                            behind();
                            back = true;
                        }
                        let made = survive(|| compile(&device, &gate, &texts, &task));
                        if let (Ok(_), Some(mark)) = (&made, &task.mark) {
                            mark.one();
                        }
                        match made {
                            // 다른 화질의 것은 시스템의 캐시에만 남긴다.
                            Ok(made) if task.now => keep(&mut store.lock().unwrap(), task.name.clone(), made),
                            Ok(_) => {}
                            Err(e) => eprintln!("미리 만들지 못한 셰이더: {e}"),
                        }
                        if !task.probe {
                            board.0.lock().unwrap().making.remove(&task.name);
                        }
                        board.1.notify_all();
                        if task.now {
                            left.fetch_sub(1, Ordering::Relaxed);
                        }
                    }
                };
                std::thread::Builder::new().name(format!("shader {k}")).spawn(work).expect("shader compiler");
            }
        };
        std::thread::Builder::new().name("shader list".into()).spawn(fill).expect("shader list");
    }
}

/// 본 화면에 쓰는 것과 역 반사에만 쓰는 것을 나눈다.
fn apart(mut e: Entry) -> (Entry, Option<Entry>) {
    let all = std::mem::take(&mut e.states);
    let main = |s: &State| State { samples: 4, ..s.clone() };
    let (probe, states) = all.iter().cloned().partition(|s| s.samples == 1 && s.color == Some(HDR) && all.contains(&main(s)));
    e.states = states;
    let probe = Entry { states: probe, ..e.clone() };
    (e, (!probe.states.is_empty()).then_some(probe))
}

/// 다음에 만들 것. 첫 화면을 그리는 동안 다른 화질의 것만 남았으면 기다린다.
fn take((board, changed): &(Mutex<Board>, Condvar)) -> Option<Task> {
    let rests = |b: &mut Board| b.held > 0 && b.queue.front().is_some_and(|t| !t.now);
    let mut b = changed.wait_while(board.lock().unwrap(), rests).unwrap();
    let task = b.queue.pop_front()?;
    if !task.probe {
        b.making.insert(task.name.clone());
    }
    Some(task)
}

/// 급한 것은 급하지 않은 것 앞에 둔다. 주행 중에 화질을 바꾸면 뒤에서 기다리던 같은 셰이더를
/// 앞으로 옮기는 셈이다. 이미 급한 것으로 줄에 있었으면 참이다.
fn add(queue: &mut VecDeque<Task>, task: Task) -> bool {
    if !task.now {
        queue.push_back(task);
        return false;
    }
    let old = queue.iter().position(|t| (&t.name, t.probe) == (&task.name, task.probe)).and_then(|k| queue.remove(k));
    let end = queue.iter().position(|t| !t.now || t.probe && !task.probe).unwrap_or(queue.len());
    queue.insert(end, task);
    old.is_some_and(|t| t.now)
}

/// 두 화질에 이름이 같은 셰이더가 있다. 아직 꺼내 가지 않은 것이 있으면 파이프라인만 더한다.
fn keep(store: &mut HashMap<Name, Compiled>, name: Name, made: Compiled) {
    match store.entry(name) {
        Slot::Occupied(mut old) => {
            let old = &mut old.get_mut().1;
            for (state, pipeline) in made.1 {
                if old.iter().all(|o| o.0 != state) {
                    old.push((state, pipeline));
                }
            }
        }
        Slot::Vacant(place) => drop(place.insert(made)),
    }
}

/// 이름이 `names`에 있는 것을 줄의 앞으로 옮긴다. 급해진 것의 수를 돌려준다. 그림자가 없는 재질은
/// 두 화질의 이름이 같다. 지금 화질의 것이 줄에 있거나 만들어졌으면 다른 화질의 것은 그대로 둔다.
/// 함께 옮기면 뒤에 끝난 것이 앞의 것을 덮어써, 지금 화질의 파이프라인을 다시 만들게 된다.
fn raise(queue: &mut VecDeque<Task>, names: &HashSet<Name>, made: impl Fn(&Name) -> bool) -> usize {
    let now: HashSet<Name> = queue.iter().filter(|t| t.now && !t.probe).map(|t| t.name.clone()).collect();
    let first = |t: &Task| !t.probe && names.contains(&t.name) && (t.now || !now.contains(&t.name) && !made(&t.name));
    let (mut wanted, rest): (VecDeque<_>, VecDeque<_>) = queue.drain(..).partition(first);
    let raised = wanted.iter_mut().map(|t| std::mem::replace(&mut t.now, true)).filter(|now| !now).count();
    wanted.extend(rest);
    *queue = wanted;
    raised
}

/// 만들다 패닉해도 일꾼이 남아 로딩 화면이 끝나게 한다.
pub(super) fn survive<T>(work: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(work)).unwrap_or_else(|_| Err("만들다 멈췄습니다.".into()))
}

type Compiled = (Shader, Vec<(State, g::RenderPipeline)>);

/// 목록의 셰이더를 WGSL로. 시간을 재는 도구가 부른다.
pub fn program(entry: &Entry) -> Result<glsl::Program, String> {
    let Entry { params, key, .. } = entry;
    let (origin, source) = named(params, key).ok_or_else(|| format!("{} {key}의 원문이 없습니다.", params.kind))?;
    translate(params, key, origin, &source)
}

fn compile(device: &g::Device, gate: &Gate, texts: &Texts, Task { entry, twin, now, .. }: &Task) -> Result<Compiled, String> {
    let make = || program(entry).map(|program| Shader::with(device, &entry.key, program, |text, make| texts.share(text, *now, make)));
    let shader = match twin {
        Some(twin) => once(twin, make)?,
        None => make()?,
    };
    let made = entry.states.iter().map(|s| (s.clone(), build(device, gate, &shader, s))).collect();
    Ok((shader, made))
}

/// 둘 가운데 먼저 온 쪽만 만든다. 파이프라인을 만드는 동안에는 잡고 있지 않는다. 먼저 온 쪽이
/// 실패하거나 패닉하면 다른 쪽이 만든다.
fn once<T: Clone>(twin: &Twin<T>, make: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    let mut twin = twin.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(made) = twin.take() {
        return Ok(made);
    }
    let made = make()?;
    *twin = Some(made.clone());
    Ok(made)
}

/// 이 스레드를 화면을 그리는 스레드 뒤로 물린다. iPhone에서는 효율 코어로 간다.
pub(super) fn behind() {
    #[cfg(target_vendor = "apple")]
    {
        unsafe extern "C" {
            fn pthread_set_qos_class_self_np(class: u32, relative: i32) -> i32;
        }
        const UTILITY: u32 = 0x11;
        // SAFETY: 부르는 스레드의 우선순위만 바꾼다.
        unsafe { pthread_set_qos_class_self_np(UTILITY, 0) };
    }
}

/// 이 렌더러가 지금까지 쓴 변형을 목록 파일에 더한다. 목록을 모으는 도구가 부른다.
pub fn collect(renderer: &super::scene::Renderer, path: &std::path::Path) -> Result<(usize, usize), String> {
    add_to(path, renderer.gpu.manifest())
}

/// 이 렌더러가 썼지만 목록 파일로는 미리 만들어지지 않는 것. 앱이 목록에서 이끌어 내는 낮은 화질과
/// 역 반사의 것은 있는 것으로 친다.
pub fn missing(renderer: &super::scene::Renderer, path: &std::path::Path) -> Result<Vec<Entry>, String> {
    let made = expand(list_at(path)?);
    Ok(absent(renderer.gpu.manifest(), &made.concat()))
}

fn absent(used: Vec<Entry>, made: &[Entry]) -> Vec<Entry> {
    let left = used.into_iter().filter_map(|mut e| {
        let same = |o: &&Entry| (&o.params, &o.key) == (&e.params, &e.key);
        let have: Vec<&State> = made.iter().filter(same).flat_map(|o| &o.states).collect();
        e.states.retain(|s| !have.contains(&s));
        (!e.states.is_empty()).then_some(e)
    });
    left.collect()
}

/// 목록 파일에 더하고 셰이더와 파이프라인의 수를 돌려준다.
pub fn add_to(path: &std::path::Path, more: Vec<Entry>) -> Result<(usize, usize), String> {
    let mut list = list_at(path)?;
    for e in more {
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
    pub fn new(device: g::Device, gate: Arc<Gate>, memo: Memo) -> Self {
        let (ask, jobs) = mpsc::channel::<Job>();
        let (give, got) = mpsc::channel();
        let jobs = Arc::new(Mutex::new(jobs));
        for k in 0..4 {
            let (jobs, give, device, gate, memo) = (jobs.clone(), give.clone(), device.clone(), gate.clone(), memo.clone());
            let work = move || {
                loop {
                    let next = jobs.lock().unwrap().recv();
                    let made = match next {
                        Ok(Job::Shader(params, key, origin, source)) => {
                            let ready = memo.lock().unwrap().remove(&(params.clone(), origin));
                            let shader = survive(|| {
                                let program = ready.map_or_else(|| translate(&params, &key, origin, &source), Ok);
                                program.map(|p| Box::new(Shader::new(&device, &key, p)))
                            });
                            Made::Shader(params, key, origin, shader)
                        }
                        Ok(Job::Pipeline(id, shader, state)) => Made::Pipeline(id, build(&device, &gate, &shader, &state)),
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

    pub fn busy(&self) -> bool {
        self.left > 0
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
        for list in [Origin::Native, Origin::Packets].map(list) {
        assert!(list.len() > 60);
        for (i, e) in list.iter().enumerate() {
            let (_, source) = named(&e.params, &e.key).unwrap_or_else(|| panic!("{} {}", e.params.kind, e.key));
            let program = seoul_shaders::translate(&e.params, &e.key, &source).unwrap();
            for state in &e.states {
                // 목록을 모은 뒤 셰이더의 입력이 바뀌면 어긋난다.
                assert_eq!(state.inputs.len(), program.attributes.len(), "{} {}", e.params.kind, e.key);
            }
            assert!(list[..i].iter().all(|o| (&o.params, &o.key) != (&e.params, &e.key)));
        }
        }
    }

    /// 끈 때의 글과 이름에는 치우침이 없고, 켠 때의 짝은 정점 셰이더와 자리가 같다.
    #[test]
    fn every_listed_shader_has_a_sharper_twin() {
        for e in [Origin::Native, Origin::Packets].into_iter().flat_map(|from| order(from, false)).flatten() {
            assert!(!serde_json::to_string(&e.params).unwrap().contains("sharp"));
            let (_, source) = named(&e.params, &e.key).unwrap();
            let make = |sharp| seoul_shaders::translate(&Params { sharp, ..e.params.clone() }, &e.key, &source).unwrap_or_else(|e| panic!("{e}"));
            let (plain, twin) = (make(false), make(true));
            for text in [&plain.vertex, &plain.fragment] {
                assert!(!text.contains(glsl::SHARP) && !text.contains("textureSampleBias"), "{} {}", e.params.kind, e.key);
            }
            assert_eq!(plain.vertex, twin.vertex);
            let places = |p: &glsl::Program| format!("{:?} {:?}", p.attributes, p.textures);
            assert_eq!(places(&plain), places(&twin));
            for (old, new) in plain.blocks.iter().zip(&twin.blocks) {
                assert!(old.slots.iter().all(|(name, slot)| new.slots[name].offset == slot.offset));
            }
            let sharper = twin.fragment.contains("textureSampleBias(") || twin.fragment.contains("exp2(");
            // 이름표가 없는 `ShaderMaterial`은 화면을 거르는 필터라 짝을 부탁하지 않는다.
            let filter = e.params.kind == "ShaderMaterial" && e.key.is_empty();
            assert!(sharper || filter || !plain.textures.iter().any(glsl::pictured), "{} {}", e.params.kind, e.key);
        }
    }

    #[test]
    fn an_urgent_shader_overtakes_and_is_queued_once() {
        let [high, low] = order(Origin::Native, false);
        let task = |entry: &Entry, now| Task { name: (entry.params.clone(), 0), entry: entry.clone(), twin: None, now, probe: false, mark: None };
        let mut queue = VecDeque::new();
        assert!(!add(&mut queue, task(&high[0], true)));
        for e in &low[..3] {
            assert!(!add(&mut queue, task(e, false)));
        }
        assert!(!add(&mut queue, task(&low[2], true)));
        assert!(add(&mut queue, task(&high[0], true)));
        let names: Vec<_> = queue.iter().map(|t| (t.name.0.clone(), t.now)).collect();
        let want = [(&low[2], true), (&high[0], true), (&low[0], false), (&low[1], false)];
        assert_eq!(names, want.map(|(e, now)| (e.params.clone(), now)));
    }

    #[test]
    fn the_other_quality_does_not_replace_what_the_first_picture_waits_for() {
        let [high, _] = order(Origin::Native, false);
        let task = |k: usize, now| Task { name: (high[k].params.clone(), 0), entry: high[k].clone(), twin: None, now, probe: false, mark: None };
        let names: HashSet<Name> = [task(0, true).name, task(1, true).name, task(2, true).name].into();
        // 0은 두 화질이 모두 줄에 있고, 1은 이미 만들어졌고, 2는 다른 화질의 줄에만 있다.
        let mut queue: VecDeque<Task> = [task(3, true), task(0, true), task(0, false), task(1, false), task(2, false)].into();
        assert_eq!(raise(&mut queue, &names, |n| *n == task(1, true).name), 1);
        let left: Vec<_> = queue.iter().map(|t| (t.name.clone(), t.now)).collect();
        let want = [(0, true), (2, true), (3, true), (0, false), (1, false)];
        assert_eq!(left, want.map(|(k, now)| (task(k, now).name, now)));
    }

    #[test]
    fn the_other_quality_waits_while_the_first_picture_is_drawn() {
        let [high, _] = order(Origin::Native, false);
        let task = |k: usize, now, probe| Task { name: (high[k].params.clone(), 0), entry: high[k].clone(), twin: None, now, probe, mark: None };
        let name = |k: usize| task(k, true, false).name;
        let warmer = Warmer::default();
        for t in [task(0, false, false), task(1, false, false), task(2, true, true)] {
            add(&mut warmer.board.0.lock().unwrap().queue, t);
        }
        let (send, got) = mpsc::channel();
        std::thread::scope(|s| {
            // 안에 두어야 단언이 실패해도 풀려 일꾼이 끝난다.
            let hold = warmer.hold();
            let board = &*warmer.board;
            s.spawn(move || {
                while let Some(t) = take(board) {
                    board.0.lock().unwrap().making.remove(&t.name);
                    board.1.notify_all();
                    send.send(t.name).unwrap();
                }
            });
            let wait = |ms| got.recv_timeout(std::time::Duration::from_millis(ms));
            // 역 반사의 것은 지금 화질의 것이라 이어서 만든다.
            assert_eq!(wait(5000).unwrap(), name(2));
            assert!(wait(50).is_err());
            // 그리는 화면이 부른 것은 만들고, 나머지는 그대로 기다린다.
            warmer.fetch(&[name(1)].into());
            assert_eq!(wait(5000).unwrap(), name(1));
            assert!(wait(50).is_err());
            drop(hold);
            assert_eq!(wait(5000).unwrap(), name(0));
        });
    }

    /// 배경은 하늘 둘을 겹치는 파이프라인도 첫 하늘과 함께 만든다. 목록에 없으면 첫 화면이 그것을 기다린다.
    #[test]
    fn a_sky_over_another_is_ready() {
        for (list, samples) in order(Origin::Native, false).iter().zip([4, 1]) {
            let sky = list.iter().find(|e| e.params == Params::background()).unwrap();
            assert!(sky.states.iter().any(|s| s.samples == samples));
            for s in sky.states.iter().filter(|s| s.blend.is_none()) {
                assert!(sky.states.contains(&State { blend: Some(super::super::scene::ADDED), ..s.clone() }), "{s:?}");
            }
        }
    }

    #[test]
    fn only_what_is_not_made_ahead_is_missing() {
        let all = list(Origin::Native);
        let made = expand(all.clone()).concat();
        assert!(absent(made.clone(), &made).is_empty());
        let without = expand(all[1..].to_vec()).concat();
        let gone = absent(vec![all[0].clone(), all[1].clone()], &without);
        assert_eq!(gone, [all[0].clone()]);
    }

    #[test]
    fn the_probe_shares_the_module_of_its_shader() {
        let twin = Twin::<Arc<()>>::default();
        assert!(once(&twin, || Err("원문이 없다".into())).is_err());
        let first = once(&twin, || Ok(Arc::new(()))).unwrap();
        let second = once(&twin, || panic!("두 번 만들면 안 된다")).unwrap();
        assert!(Arc::ptr_eq(&first, &second));
        // 둘 다 받은 뒤에는 남는 것이 없다.
        assert!(twin.lock().unwrap().is_none());
    }

    #[test]
    fn shaders_of_one_text_share_a_module() {
        let texts = Texts::<Arc<()>>(Default::default());
        let never = || -> Arc<()> { panic!("두 번 만들면 안 된다") };
        let first = texts.share("가", true, Default::default);
        assert!(Arc::ptr_eq(&first, &texts.share("가", true, never)));
        assert!(Arc::ptr_eq(&first, &texts.share("가", false, never)));
        assert!(!Arc::ptr_eq(&first, &texts.share("나", true, Default::default)));
        // 다른 화질의 것은 남기지 않는다.
        assert_eq!(Arc::strong_count(&texts.share("다", false, Default::default)), 1);
        // 만들다 패닉한 글은 다음에 온 쪽이 만든다.
        assert!(survive(|| Ok(texts.share("라", true, || panic!("일부러 낸 패닉")))).is_err());
        assert_eq!(Arc::strong_count(&texts.share("라", true, Default::default)), 2);
    }

    #[test]
    fn many_listed_shaders_have_the_same_text() {
        let [high, _] = order(Origin::Native, false);
        let made: Vec<_> = high.iter().map(|e| program(e).unwrap()).collect();
        let count = |text: fn(&glsl::Program) -> &String| made.iter().map(text).collect::<HashSet<_>>().len();
        assert!(count(|p| &p.vertex) < made.len() && count(|p| &p.fragment) < made.len());
    }

    #[test]
    fn a_panic_while_compiling_is_an_error() {
        assert!(survive(|| -> Result<(), String> { panic!("일부러 낸 패닉") }).is_err());
        assert_eq!(survive(|| Ok(1)), Ok(1));
    }

    #[test]
    fn every_material_is_ready_for_the_station_probe() {
        for from in [Origin::Native, Origin::Packets] {
            let [high, _] = order(from, false);
            let states = || high.iter().flat_map(|e| e.states.iter().map(move |s| (e, s)));
            assert!(states().any(|(_, s)| s.samples == 4));
            for (e, s) in states().filter(|(_, s)| s.samples == 4 && s.color == Some(HDR)) {
                assert!(e.states.contains(&State { samples: 1, ..s.clone() }));
            }
        }
    }

    #[test]
    fn the_first_picture_does_not_wait_for_the_probe() {
        let [high, low] = order(Origin::Native, false);
        let count = |list: &[Entry]| list.iter().map(|e| e.states.len()).sum::<usize>();
        let (main, probes): (Vec<_>, Vec<_>) = high.iter().cloned().map(apart).unzip();
        let probes: Vec<Entry> = probes.into_iter().flatten().collect();
        assert_eq!(count(&main) + count(&probes), count(&high));
        assert!(main.iter().all(|e| !e.states.is_empty()));
        assert!(probes.len() > 60 && probes.iter().flat_map(|e| &e.states).all(|s| s.samples == 1 && s.color == Some(HDR)));
        // 낮은 화질은 본 화면도 표본이 하나라 나눌 것이 없다.
        assert!(low.into_iter().all(|e| apart(e).1.is_none()));

        let task = |e: &Entry, probe| Task { name: (e.params.clone(), 0), entry: e.clone(), twin: None, now: true, probe, mark: None };
        let mut queue = VecDeque::new();
        add(&mut queue, task(&probes[0], true));
        // 본 화면의 것이 앞지르고, 이름이 같아도 서로 바꿔치지 않는다.
        let same = main.iter().find(|e| e.params == probes[0].params).unwrap();
        assert!(!add(&mut queue, task(same, false)));
        assert_eq!(queue.iter().map(|t| t.probe).collect::<Vec<_>>(), [false, true]);
        let names = [task(same, false).name].into();
        raise(&mut queue, &names, |_| false);
        assert_eq!(queue.iter().map(|t| t.probe).collect::<Vec<_>>(), [false, true]);
    }

    #[test]
    fn low_quality_has_its_own_shaders_without_shadows() {
        let [first, later] = order(Origin::Native, true);
        assert_eq!(later, order(Origin::Native, false)[0]);
        assert!(!first.is_empty() && first.len() < later.len());
        for e in &first {
            assert!(!e.params.shadows && e.params.lights.spot_shadows == 0);
            assert!(e.states.iter().all(|s| s.samples == 1 && s.color.is_some()));
            let (_, source) = named(&e.params, &e.key).unwrap();
            assert_eq!(seoul_shaders::translate(&e.params, &e.key, &source).unwrap().attributes.len(), e.states[0].inputs.len());
        }
    }
}
