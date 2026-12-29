//! src/lines.ts
use crate::js;
use crate::seoul::dynamics::Ratings;
use crate::seoul::service::Service;
use crate::train::fleet::TrainSpec;
use std::sync::Arc;

/// 1 or -1.
pub type Dir = f64;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stop {
    pub name: String,
    pub en: String,
    pub code: String,
    pub d: f64,
    pub x: f64,
    pub y: f64,
    pub id: Option<String>,
    pub transfers: Option<Vec<String>>,
}
/// x, y and the distance along the path.
pub type Point = [f64; 3];
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line {
    pub code: String,
    /// Built with the data of the shared map (seoul/map). The scene of a line on that map
    /// builds every line beside it so, even one whose own trains still keep the old layout.
    pub shared: bool,
    pub name: String,
    pub en: String,
    pub color: String,
    pub ink: String,
    pub operator: String,
    pub max: f64,
    pub drive: Ratings,
    pub train: TrainSpec,
    pub model: String,
    pub home: usize,
    pub stops: Vec<Stop>,
    pub path: Vec<Point>,
    pub length: f64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vehicle {
    pub id: String,
    pub number: String,
    pub line: String,
    pub from: usize,
    pub to: Option<usize>,
    pub dir: Dir,
    pub destination: String,
    pub type_: String,
    pub delay: Option<f64>,
    pub updated_at: f64,
    pub progress: f64,
    pub segment_seconds: f64,
    pub destination_index: usize,
    pub basis: String,
    pub stop_indices: Vec<usize>,
}
#[derive(Clone, Debug)]
pub struct Journey {
    pub service: Option<Arc<Service>>,
    pub line: Arc<Line>,
    pub start: usize,
    pub dir: Dir,
    pub stop_indices: Option<Vec<usize>>,
    pub train: Option<Vehicle>,
}
/// Routes in the order of the source.
pub type Network = Vec<Arc<Line>>;

pub use crate::geom::clamp;
pub fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
/// 가장 가까운 것과 그 거리. `off`는 거기까지의 두 좌표 차다. 거리를 모두 셈해 `min_by`로 고른 것과 같고, 같은 거리에서는
/// 먼저 온 것이다. `js::hypot`은 큰 쪽의 차보다 작아지지 않으므로, 한 좌표만으로 이미 먼 것은 셈하지 않는다.
pub fn nearest<T>(list: impl Iterator<Item = T>, off: impl Fn(&T) -> [f64; 2]) -> Option<(f64, T)> {
    let mut best: Option<(f64, T)> = None;
    for item in list {
        let [x, z] = off(&item);
        let least = best.as_ref().map_or(f64::INFINITY, |b| b.0);
        if js::abs(x) >= least || js::abs(z) >= least {
            continue;
        }
        let r = js::hypot(&[x, z]);
        if r < least {
            best = Some((r, item));
        }
    }
    best
}
pub fn smoothstep(a: f64, b: f64, x: f64) -> f64 {
    let t = clamp((x - a) / (b - a), 0., 1.);
    t * t * (3. - 2. * t)
}
/// `mod(a, m)`. Not called `mod`, which Rust reserves.
pub fn modulo(a: f64, m: f64) -> f64 {
    (a % m + m) % m
}
pub fn sign(v: f64) -> Dir {
    if v < 0. { -1. } else { 1. }
}
pub fn km(m: f64) -> String {
    if m >= 1000. { js::to_fixed(m / 1000., 1) + " km" } else { js::string(js::round(m)) + " m" }
}
pub fn main_code(code: &str) -> String {
    if code.starts_with('K') {
        code.chars().take(2).collect()
    } else if code == "Mb" {
        "M".into()
    } else {
        code.into()
    }
}
pub fn terminal(line: &Line, dir: Dir) -> usize {
    if dir > 0. { line.stops.len() - 1 } else { 0 }
}
pub fn home(line: &Arc<Line>) -> Journey {
    Journey {
        service: None,
        line: line.clone(),
        start: line.home,
        dir: if line.home == line.stops.len() - 1 { -1. } else { 1. },
        stop_indices: None,
        train: None,
    }
}
impl Journey {
    /// A train on Line 2 that goes on after a lap of the circle.
    pub fn goes_round(&self) -> bool {
        let circle = matches!(&self.line.stops[..], [a, .., z] if self.line.code == "K2" && a.code == z.code);
        circle && dest_index(self) == terminal(&self.line, self.dir) && self.service.as_ref().is_none_or(|s| s.next.is_some())
    }
    /// Count the service time from another moment than the train's own start.
    pub fn set_start(&mut self, start: f64) {
        if let Some(service) = self.service.as_ref().filter(|s| s.start != start) {
            self.service = Some(Arc::new(Service { start, ..(**service).clone() }));
        }
    }
    /// What the train says about where it goes: "순환" for one that has no end.
    pub fn bound(&self) -> &str {
        if self.goes_round() { "순환" } else { dest_name(self) }
    }
}
pub fn dest_index(plan: &Journey) -> usize {
    plan.train.as_ref().map_or_else(|| terminal(&plan.line, plan.dir), |t| t.destination_index)
}
pub fn dest_name(plan: &Journey) -> &str {
    let stops = &plan.line.stops;
    &stops.get(dest_index(plan)).unwrap_or(&stops[terminal(&plan.line, plan.dir)]).name
}
/// The last item at or before `d`, but never the final one.
pub fn segment<T>(path: &[T], d: f64, station: impl Fn(&T) -> f64) -> usize {
    match path {
        [_, inner @ .., _] => inner.partition_point(|p| station(p) <= d),
        _ => 0,
    }
}
pub struct PathPoint {
    pub x: f64,
    pub y: f64,
    pub angle: f64,
}
pub fn point_at(path: &[Point], d: f64) -> PathPoint {
    let n = segment(path, d, |p| p[2]);
    let (a, b) = (path[n], path[n + 1]);
    let t = clamp((d - a[2]) / (b[2] - a[2]), 0., 1.);
    PathPoint { x: mix(a[0], b[0], t), y: mix(a[1], b[1], t), angle: js::atan2(b[1] - a[1], b[0] - a[0]) }
}
pub fn progress_at(v: &Vehicle, since: f64) -> f64 {
    if v.to.is_none() {
        return 0.;
    }
    clamp(v.progress + js::min(30., js::max(0., since)) / js::max(1., v.segment_seconds), 0., 0.982)
}
pub fn position(v: &Vehicle, line: &Line, since: f64) -> f64 {
    let origin = line.stops[v.from].d;
    match v.to {
        None => origin,
        Some(to) => mix(origin, line.stops[to].d, progress_at(v, since)),
    }
}
