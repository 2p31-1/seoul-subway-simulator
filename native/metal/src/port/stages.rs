//! 첫 화면을 여는 단계마다 걸린 시간. `SEOUL_STAGES`가 있을 때만 재고, 없으면 바로 부른다.
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Read,
    Track,
    Terrain,
    Station,
    Town,
    Train,
    Upload,
    Draw,
}
const NAMES: [(Stage, &str); 8] = [
    (Stage::Read, "자료 읽기"),
    (Stage::Track, "선로"),
    (Stage::Terrain, "땅"),
    (Stage::Station, "역"),
    (Stage::Town, "건물"),
    (Stage::Train, "열차"),
    (Stage::Upload, "GPU 올리기"),
    (Stage::Draw, "첫 그림"),
];
/// 단계와, 시작부터 센 앞뒤의 때(ms).
type Lap = (Stage, [f64; 2]);
struct Log {
    start: Instant,
    spans: Vec<Lap>,
}
static LOG: Mutex<Option<Log>> = Mutex::new(None);

fn wanted() -> bool {
    static WANTED: OnceLock<bool> = OnceLock::new();
    *WANTED.get_or_init(|| std::env::var_os("SEOUL_STAGES").is_some())
}
/// 여기서부터 잰다.
pub fn begin() {
    if wanted() {
        *LOG.lock().unwrap() = Some(Log { start: Instant::now(), spans: vec![] });
    }
}
/// `make`가 걸린 시간을 그 단계에 더한다. 여러 스레드에서 불러도 된다.
pub fn time<T>(stage: Stage, make: impl FnOnce() -> T) -> T {
    let _span = during(stage);
    make()
}
/// 돌려준 것이 사라질 때까지를 그 단계로 잰다.
pub fn during(stage: Stage) -> Span {
    Span(wanted().then(|| (stage, Instant::now())))
}
pub struct Span(Option<(Stage, Instant)>);
impl Drop for Span {
    fn drop(&mut self) {
        let Some((stage, from)) = self.0 else { return };
        let to = Instant::now();
        if let Some(log) = &mut *LOG.lock().unwrap_or_else(|e| e.into_inner()) {
            let at = |t: Instant| t.saturating_duration_since(log.start).as_secs_f64() * 1e3;
            log.spans.push((stage, [at(from), at(to)]));
        }
    }
}
/// 단계마다 처음과 끝, 하나라도 돌던 시간, 스레드마다의 시간을 더한 것(기다림도 든다). 재기를 끝낸다.
pub fn report() -> Option<String> {
    if !wanted() {
        return None;
    }
    let log = LOG.lock().unwrap().take()?;
    Some(table(&log.spans))
}
fn table(spans: &[Lap]) -> String {
    let mut out = String::from("단계\t처음\t끝\t걸친 시간\t더한 시간\t횟수 (ms)");
    for (stage, name) in NAMES {
        let mut own: Vec<[f64; 2]> = spans.iter().filter(|s| s.0 == stage).map(|s| s.1).collect();
        if own.is_empty() {
            continue;
        }
        own.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let (mut covered, mut end) = (0., f64::NEG_INFINITY);
        for [a, z] in &own {
            covered += (z - a.max(end)).max(0.);
            end = end.max(*z);
        }
        let sum: f64 = own.iter().map(|[a, z]| z - a).sum();
        out += &format!("\n{name}\t{:.0}\t{end:.0}\t{covered:.0}\t{sum:.0}\t{}", own[0][0], own.len());
    }
    out
}

#[test]
fn overlapping_spans_are_counted_once() {
    let spans = [(Stage::Track, [10., 30.]), (Stage::Track, [20., 50.]), (Stage::Track, [22., 24.]), (Stage::Town, [60., 61.])];
    let table = table(&spans);
    let rows: Vec<&str> = table.lines().skip(1).collect();
    assert_eq!(rows, ["선로\t10\t50\t40\t52\t3", "건물\t60\t61\t1\t1\t1"]);
}
