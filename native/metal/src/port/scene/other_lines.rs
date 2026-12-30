//! 옆을 나란히 달리는 다른 계통의 선로. 그 계통의 기준 선형에서 자리와 높이를 읽으므로
//! 어느 계통의 열차에서 보아도 같은 곳에 있다. 기준 선형으로 옮긴 계통에만 있다.
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::{Line, mix, nearest};
use crate::material::{KeyMap, WEB_LOOK};
use crate::scene::han::{YARD_ROADS, yard_road};
use crate::scene::turnout::{far_turnout_end, lone_road, platform_end, turnout_end};
use crate::scene::way::{far_siding_at, gap_at, siding_at};
use crate::scene::wayside::{has_axis, road_axes};
use crate::seoul::map::l1::{PORTAL, crossovers, gyeongbu_mains, passing_mains, seoul_bay};
use crate::seoul::map::{outer_end, party_ends};
use crate::seoul::trunk::{keeps_loop, roads_over, shares};
use std::sync::{Arc, Mutex, OnceLock};

type Build = Box<dyn FnOnce() -> Vec<Arc<Course>> + Send>;
/// 다른 계통의 기준 선형. 장면이 처음 물을 때 만든다. 노선 자료를 먼저 버리는 곳도 있어서,
/// 만들 때까지 자료를 쥐고 있다가 만든 뒤에 놓는다.
pub struct Others {
    build: Mutex<Option<Build>>,
    courses: OnceLock<Vec<Arc<Course>>>,
}
impl Others {
    pub fn new(build: impl FnOnce() -> Vec<Arc<Course>> + Send + 'static) -> Arc<Self> {
        Arc::new(Self { build: Mutex::new(Some(Box::new(build))), courses: OnceLock::new() })
    }
    pub fn courses(&self) -> &[Arc<Course>] {
        self.courses.get_or_init(|| {
            let build = self.build.lock().unwrap().take();
            build.expect("the courses are built once")()
        })
    }
}
impl std::fmt::Debug for Others {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("Others")
    }
}

const STEP: f64 = 4.;
/// 이보다 먼 선로는 지도의 배경에 맡긴다.
const REACH: f64 = 46.;
/// 용산의 남쪽에서 경의중앙선은 1호선 구내의 동쪽 끝을 달려, 경부 본선이 하행에서 45~61 m 떨어져 있다(OSM). 상행
/// 열차에서는 그보다 4 m 가까이 보이므로 구내의 선로는 여기까지 그린다.
const YARD_REACH: f64 = 80.;
/// 두 선로가 한 노반에 나란한 간격.
const ONE_BED: f64 = 6.;
/// 경의중앙선과 경춘선은 상봉과 망우 사이에서 92 m까지 벌어졌다가 다시 나란해진다.
/// 경춘선이 3 m 높아 배경의 선로와는 이어지지 않으므로 끝까지 그린다. 광운대로 가는
/// 선로도 상봉 서쪽에서 80 m까지 벌어진다. 금정의 남쪽에서 4호선 상행은 하행에서 35 m 떨어져 있어
/// 그 열차 옆의 1호선이 하행에서는 60 m 밖이다.
fn reach(c: &Course, o: &Course) -> f64 {
    let east = |c: &Course| c.line.code == "Kc" || c.line.code.starts_with("Kf");
    if crossing(c, o) {
        130.
    } else if east(c) && east(o) {
        100.
    } else if together(c, &c.line.code, &o.line.code) {
        90.
    } else if parting(c, &c.line.code, &o.line.code) {
        100.
    } else {
        REACH
    }
}
/// 한대앞의 상록수 쪽에서 4호선 고가는 수인분당선 위를 비스듬히 넘어간다. 가까이서 고가가
/// 끊겨 보이지 않도록 더 벌어질 때까지 잇는다.
fn crossing(c: &Course, o: &Course) -> bool {
    crate::seoul::map::carries(&c.line.code, &o.line.code)
}
/// 이미 있는 선로로 보는 거리. 분기기에서 막 갈라지는 선로는 따로 그린다.
const SAME: f64 = 0.05;
/// 두 선로가 나란하다고 보는 각의 코사인. 약 20도까지다.
const ALONG: f64 = 0.94;
/// 종점의 정차 지점을 지나 승강장 끝과 그 앞까지 이어지는 선로의 길이.
const LEAD: f64 = 150.;
/// 기준 선형의 거리, 배치 좌표의 좌우 거리, 레일 높이의 차, 축대의 왼쪽 폭.
type Point = [f64; 4];
/// 승강장을 지나 이어지는 옆 선로. 두 노선의 장면이 이 표 하나로 그린다.
struct Spur {
    line: &'static str,
    station: &'static str,
    /// 정차 지점에서 하행 쪽으로의 거리, 하행 선로에서 오른쪽으로의 거리,
    /// 선로 중심에서 축대 왼쪽 끝까지의 거리. 축대가 없으면 0이다.
    points: &'static [[f64; 3]],
    /// 서쪽 끝에서 이 노선의 상행에 분기기로 붙는다. 표는 만나는 자리를 지나서까지 적는다.
    joins: Option<&'static str>,
}
/// 축대의 오른쪽 폭.
pub const SHOULDER: f64 = 2.6;
/// 상봉 3번 승강장의 대피선(OSM 404546100, 634883998, 1574049364). 승강장을 지나면
/// 망우 기지의 어귀까지 축대 위로 간다. 축대는 135 m에서 유치선의 막힌 끝
/// (634883972)까지 넓어진다. 축대의 폭과 높이는 추정이다.
/// 서쪽 끝은 지도의 마디(상봉 앞 67 m)에서 경춘선 상행과 엇갈리고, 승강장 옆은 그 승강장의 가장자리(12.2 m)를 따른다.
/// 동쪽 끝은 지도의 조각이 351 m에서 이어받는다. 선로는 `STEP`마다 재어 마지막 표본인 352 m에서 끝난다.
const SPURS: &[Spur] = &[Spur {
    line: "Kc",
    station: "상봉",
    points: &[
        [-84., -13.8, 0.],
        [-74., -13.35, 0.],
        [-64., -12.95, 0.],
        [-54., -12.65, 0.],
        [-44., -12.42, 0.],
        [-34., -12.27, 0.],
        [-24., -12.2, 0.],
        [-15., -12.2, 0.],
        [0., -12.2, 0.],
        [30., -12.1, 0.],
        [60., -12.1, 0.],
        [90., -12.6, 0.],
        [108., -13., 0.],
        [110., -13.05, SHOULDER],
        [122., -13.35, SHOULDER],
        [132., -13.7, 6.4],
        [150., -14.4, 6.4],
        [180., -15.3, 6.4],
        [210., -16.2, SHOULDER],
        [240., -16.6, SHOULDER],
        [300., -16.6, SHOULDER],
        [354., -16.2, SHOULDER],
    ],
    joins: Some("Kf"),
}, Spur {
    // 용산의 이촌 쪽에서 하행에서 갈라져 막힌 끝까지 가는 유치선(OSM 507937916, 405664843). 축대의
    // 폭은 추정이다.
    line: "Kc",
    station: "용산",
    points: &[
        [196., 0., 0.],
        [212., -0.4, 0.],
        [234., -1.4, 0.],
        [257., -2.8, 0.],
        [279., -4., SHOULDER],
        [301., -4.9, SHOULDER],
        [365., -4.9, SHOULDER],
        [414., -4.7, SHOULDER],
        [441., -4.7, SHOULDER],
        [465., -5.3, SHOULDER],
        [488., -5.6, SHOULDER],
    ],
    joins: None,
}];
impl Spur {
    /// 매끄럽게 이은 좌우 거리와 축대의 폭.
    fn at(&self, t: f64) -> [f64; 2] {
        let p = self.points;
        let i = p.partition_point(|q| q[0] <= t).clamp(1, p.len() - 1);
        let slope = |i: usize| {
            let (a, b) = (p[i.max(1) - 1], p[(i + 1).min(p.len() - 1)]);
            if i == 0 { 0. } else { (b[1] - a[1]) / (b[0] - a[0]) }
        };
        let (a, b) = (p[i - 1], p[i]);
        let h = b[0] - a[0];
        let u = js::max(0., js::min(1., (t - a[0]) / h));
        let v = 1. - u;
        let x = v * v * (1. + 2. * u) * a[1] + u * u * (1. + 2. * v) * b[1] + u * v * h * (v * slope(i - 1) - u * slope(i));
        [x, mix(a[2], b[2], u)]
    }
}
/// 끊기지 않고 이어진 한 선로. 셋째는 두 선로를 잇는 건넘선인가이다.
pub struct Road(Vec<Point>, Option<Arc<Line>>, bool);
impl Road {
    pub fn ends(&self) -> [f64; 2] {
        [self.0[0][0], self.0[self.0.len() - 1][0]]
    }
    fn at(&self, d: f64, k: usize) -> f64 {
        let i = self.0.partition_point(|p| p[0] <= d).clamp(1, self.0.len() - 1);
        let (a, b) = (&self.0[i - 1], &self.0[i]);
        mix(a[k], b[k], js::max(0., js::min(1., (d - a[0]) / (b[0] - a[0]))))
    }
}
struct Roads(Vec<Road>);
fn of(c: &Course) -> &[Road] {
    let Some(others) = &c.track.others else { return &[] };
    // 한 지도로 옮기지 않은 노선은 방향마다 자리가 다르므로 배경에 맡긴다.
    let lines = || others.courses().iter().filter(|o| o.line.shared);
    let all = || {
        let mut out = spurs(c, c);
        for o in lines() {
            // 앞의 계통과 함께 쓰는 선로는 한 번만 그린다.
            let more = beside(c, o, &out);
            out.extend(more.into_iter().map(|road| Road(road.0, Some(o.line.clone()), road.2)));
            out.extend(spurs(c, o));
        }
        Roads(out)
    };
    &c.memo.peek(all).0
}
/// 1호선의 기준 선형. 용산 구내를 두 노선의 장면이 같은 모형으로 그릴 때 쓴다.
pub fn line_one(c: &Course) -> Option<&Arc<Course>> {
    if c.line.code != "Kc" {
        return None;
    }
    home(c).track.others.as_ref()?.courses().iter().find(|o| o.line.code == "K1")
}
/// 기준 선형과, 상행이면 거기서의 거리.
fn home(c: &Course) -> &Course {
    c.track.lane.as_ref().map_or(c, |lane| &lane.course)
}
/// 이 열차가 보는 선로의 양 끝. 번호는 `axis`와 `rise`에 쓴다.
pub fn other_roads(c: &Course) -> impl Iterator<Item = (usize, [f64; 2])> + '_ {
    let length = c.track.lane.as_ref().map(|lane| lane.course.length);
    of(home(c)).iter().enumerate().map(move |(i, road)| {
        let [a, z] = road.ends();
        (i, length.map_or([a, z], |length| [length - z, length - a]))
    })
}
/// 옆 노선의 선로를 이 노선의 끝 너머에서 그만 그리는 자리에 걸친 지도의 조각을 거기서 자른 것. 자르지 않으면 조각의 가운데가 끝에
/// 가까울 때 통째로 숨어, 오이도에서는 수인분당선의 한 선로가 11 m쯤 끊긴다(셈). `terminal_yards::cut`과 같은 일을 옆 선로에서 한다. 다른
/// 노선은 살펴보지 않았다.
pub fn cut_past_end(c: &Course, [x, z, u, v]: [f64; 4]) -> Option<[f64; 4]> {
    /// 마디가 이만큼 앞이면 자르지 않아도 이어진다.
    const NODE: f64 = 0.5;
    /// 한 선로로 볼 옆 거리.
    const ON: f64 = 0.5;
    /// 선로의 끝과 거기서 바깥으로 나가는 방향.
    struct Faces(Vec<[f64; 4]>);
    if WEB_LOOK || c.line.code != "K4" {
        return None;
    }
    let find = || {
        let ends = other_roads(c).flat_map(|(i, [a, z])| [(i, a, -1.), (i, z, 1.)]);
        let past = ends.filter(|(_, d, out)| if *out < 0. { *d < 0. } else { *d > c.length });
        let face = |(i, d, out): (usize, f64, f64)| {
            let (f, p) = (c.frame(d), c.place(d, axis(c, i, d) * c.layout_sign(d), 0.));
            [p.x, p.z, f.dx * out, f.dz * out]
        };
        Faces(past.map(face).collect())
    };
    c.memo.peek(find).0.iter().find_map(|&[a, b, dx, dz]| {
        let to = |p: f64, q: f64| [(p - a) * dx + (q - b) * dz, (q - b) * dx - (p - a) * dz];
        let ([t, p], [s, q]) = (to(x, z), to(u, v));
        if js::min(t, s) > -NODE || js::max(t, s) < NODE || js::abs(mix(p, q, t / (t - s))) > ON {
            return None;
        }
        Some(if t < s { [a, b, u, v] } else { [x, z, a, b] })
    })
}
/// 그 선로를 내준 노선.
pub fn line_code(c: &Course, i: usize) -> Option<&str> {
    of(home(c))[i].1.as_ref().map(|line| &*line.code)
}
/// 그 노선의 두 선로를 잇는 건넘선인가. 달리는 열차가 없어 전선도 문형의 팔도 없다.
pub fn crosses(c: &Course, i: usize) -> bool {
    of(home(c))[i].2
}
/// `x`를 지나는 선로가 그 건넘선인가.
pub fn crossover_at(c: &Course, d: f64, x: f64) -> bool {
    other_roads(c).any(|(i, [a, z])| crosses(c, i) && (a..=z).contains(&d) && js::abs(axis(c, i, d) - x) < 1e-6)
}
/// 배치 좌표의 좌우 거리.
pub fn axis(c: &Course, i: usize, d: f64) -> f64 {
    match &c.track.lane {
        Some(lane) => gap_at(c, d) - of(&lane.course)[i].at(lane.reference(d), 1),
        None => of(c)[i].at(d, 1),
    }
}
/// 이 열차의 레일보다 얼마나 높은가.
pub fn rise(c: &Course, i: usize, d: f64) -> f64 {
    match &c.track.lane {
        Some(lane) => {
            let d = lane.reference(d);
            of(&lane.course)[i].at(d, 2) - lane.course.beside(d)
        }
        None => of(c)[i].at(d, 2),
    }
}

/// 선로를 받치는 축대의 왼쪽 폭. 없으면 0이다. 상행에서는 오른쪽 폭이 된다.
pub fn bank(c: &Course, i: usize, d: f64) -> f64 {
    match &c.track.lane {
        Some(lane) => of(&lane.course)[i].at(lane.reference(d), 3),
        None => of(c)[i].at(d, 3),
    }
}

/// 건너편 승강장이 닿는 선로.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Track {
    Down,
    Up,
    Siding,
    Far,
}
/// 다른 노선이 같은 이름의 역에 둔 승강장. 왼쪽 끝은 그 노선 하행에서 볼 때 `left`의
/// 오른쪽에, 오른쪽 끝은 `right`의 왼쪽에 닿는다. 하나만 적으면 그 노선의 승강장 폭이다.
#[derive(Clone, Copy, Debug)]
pub struct Beyond {
    pub line: &'static str,
    pub left: Option<Track>,
    pub right: Option<Track>,
}
/// 그 승강장의 거리마다 양 끝의 좌우 거리. 이 열차의 배치 좌표이고 거리 순서다.
pub struct Slab(pub Vec<[f64; 3]>);
impl Slab {
    pub fn at(&self, d: f64) -> [f64; 2] {
        let p = &self.0;
        let i = p.partition_point(|q| q[0] <= d).clamp(1, p.len() - 1);
        let (a, b) = (p[i - 1], p[i]);
        let t = js::max(0., js::min(1., (d - a[0]) / (b[0] - a[0])));
        [mix(a[1], b[1], t), mix(a[2], b[2], t)]
    }
    pub fn ends(&self) -> [f64; 2] {
        [self.0[0][0], self.0[self.0.len() - 1][0]]
    }
}
/// 벽을 등진 승강장의 폭(scene/station.rs). 상봉의 중앙선 승강장은 `row`의 폭이다.
fn depth(t: &Platform, row: f64) -> f64 {
    if t.stop.name == "상봉" {
        return row;
    }
    if t.layout.as_deref() == Some("stacked") {
        return t.width.unwrap_or(5.3);
    }
    js::max(4.1, js::min(7.7, js::or(t.width.unwrap_or(0.), 5.3)))
}
/// 건너편 승강장을 그 노선의 기준 선형에서 읽는다. 옆에 그 노선이 없으면 None이다.
pub fn beyond(c: &Course, name: &str, row: &Beyond, width: f64) -> Option<Slab> {
    let h = home(c);
    let o = h.track.others.as_ref()?.courses().iter().find(|o| o.line.code == row.line)?;
    let t = o.stations.iter().find(|s| s.stop.name == name)?;
    let start = h.stations.iter().find(|s| s.stop.name == name)?.d;
    let gap = gap_at(o, t.d);
    let x = |track: Track| match track {
        Track::Down => 0.,
        Track::Up => gap,
        Track::Siding => siding_at(o, t.d),
        Track::Far => far_siding_at(o, t.d),
    };
    let (left, right) = (row.left.map(|k| x(k) + t.edge), row.right.map(|k| x(k) - t.edge));
    let wide = depth(t, width);
    let (left, right) = (left.or(right.map(|r| r - wide))?, right.or(left.map(|l| l + wide))?);
    let (a, z) = (platform_end(o, t, -1.), platform_end(o, t, 1.));
    let point = |u: f64| {
        let side = |x: f64| {
            let p = o.place(u, x * o.layout_sign(u), 0.);
            let d = settle(h, start, p.x, p.z);
            let q = h.frame(d);
            [d, q.flat((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * h.layout_sign(d)]
        };
        let ([d, l], [_, r]) = (side(left), side(right));
        [d, js::min(l, r), js::max(l, r)]
    };
    let mut out: Vec<[f64; 3]> = js::through(a, z, 10.).into_iter().filter(|u| *u < z - 0.1).chain([z]).map(point).collect();
    if let Some(lane) = &c.track.lane {
        for p in &mut out {
            let d = lane.reference(p[0]);
            let gap = gap_at(c, d);
            *p = [d, gap - p[2], gap - p[1]];
        }
    }
    out.sort_by(|a, b| a[0].total_cmp(&b[0]));
    Some(Slab(out))
}
/// 옆 노선이 자기 연선을 통째로 그리는 구간. 앞은 `c`의 거리, 뒤는 그 노선의 거리다. 마주
/// 달리는 노선이면 뒤의 거리는 줄어든다.
pub struct Along {
    pub course: Arc<Course>,
    pub spans: Vec<[[f64; 2]; 2]>,
}
struct Alongs(Vec<Along>);
/// `along`이 견주는 두 노선. `q`의 자리를 `p`의 거리마다 찾는다.
struct Pair<'a> {
    p: &'a Course,
    q: &'a Course,
    grid: Cells,
    /// 1호선은 용산의 남쪽에서만 나란하다. 북쪽은 육교의 모형이 두 노선을 함께 그린다.
    hub: Option<f64>,
    far: f64,
    /// 금정의 남쪽에서는 4호선이 고가로 1호선 위를 비스듬히 넘어간다.
    over: bool,
}
impl<'a> Pair<'a> {
    const CLEAR: f64 = 3.5;
    fn new(p: &'a Course, q: &'a Course, over: bool) -> Self {
        let hub = p.stations.iter().find(|s| s.stop.name == "용산" && q.line.code == "K1").map(|s| s.d);
        Self { p, q, grid: grid(q), hub, far: if hub.is_some() { 100. } else { reach(p, q) }, over }
    }
    fn least(&self) -> f64 {
        if self.over { 0.67 } else { ALONG }
    }
    /// 나란하면 `q`에서의 거리와, 마주 달리면 -1. 노선의 거의 모든 자리가 나란하지 않으므로 싼 것부터 보고, 선로의
    /// 간격은 나머지가 모두 맞는 곳에서만 잰다.
    fn at(&self, u: f64) -> Option<(f64, f64)> {
        let Self { p, q, .. } = *self;
        let near = self.hub.is_none_or(|s| (YONGSAN_FAN..900.).contains(&((u - s) * p.dir)));
        if !near || p.tunnel(u) || shares(p, u) {
            return None;
        }
        let f = p.frame(u);
        let d = foot(q, &self.grid, f.x, f.z)?;
        let g = q.frame(d);
        let x = f.flat((g.z - f.z) * f.dx - (g.x - f.x) * f.dz) * p.layout_sign(u);
        let same = f.dx * g.dx + f.dz * g.dz;
        let along = js::abs(same) > self.least() && js::abs(x) < self.far;
        if !along || q.tunnel(d) || shares(q, d) {
            return None;
        }
        let clear = self.over && js::abs(f.y - g.y) > 5. || {
            let own = [0., gap_at(p, u)];
            // 하행끼리 마주 달리는 노선(왕십리의 수인분당선)은 상행이 반대쪽에 있다.
            let theirs = [x, x + gap_at(q, d) * same.signum()];
            own.iter().all(|a| theirs.iter().all(|b| js::abs(a - b) > Self::CLEAR))
        };
        clear.then_some((d, same.signum()))
    }
}
/// 옆 노선의 기준 선형.
pub fn lines_beside(c: &Course) -> &[Arc<Course>] {
    home(c).track.others.as_ref().map_or(&[], |others| others.courses())
}
/// `x`, `z`에서 가장 가까운 `o`의 거리. 격자는 한 번만 만든다.
pub fn nearest_on(o: &Course, x: f64, z: f64) -> Option<f64> {
    struct Grid(Cells);
    foot(o, &o.memo.peek(|| Grid(grid(o))).0, x, z)
}
/// 두 노선이 나란한 구간. 어느 쪽의 장면에서도 두 노선의 연선(자갈, 비탈, 전주, 울타리)을 모두
/// 짓는다. 줄기를 함께 쓰는 곳, 터널, 두 노선의 선로가 `Pair::CLEAR`보다 가까운 곳은 뺀다. 기준
/// 선형에만 있다.
pub fn along(c: &Course) -> &[Along] {
    const PITCH: f64 = 10.;
    let Some(others) = c.track.others.as_ref().filter(|_| c.track.lane.is_none()) else { return &[] };
    // 두 장면이 같은 구간을 얻도록 언제나 쌍의 앞 노선에서 잰다.
    const FIRST: [&str; 2] = ["Kc", "K1S"];
    let pair = |o: &&Arc<Course>| {
        let (a, b) = (&*c.line.code, &*o.line.code);
        // 광운대에서는 역만 함께 짓고, 곧 갈라지는 망우선은 옆 선로로 그린다.
        // 신도림의 2호선과 신정지선은 둘 다 굴속이라 함께 지을 연선이 없다.
        if [a, b].iter().any(|k| matches!(*k, "KfG" | "K2D")) {
            return false;
        }
        together(c, a, b) || parting(c, a, b) || PARTNERS.iter().any(|(pair, stops)| pair.contains(&a) && pair.contains(&b) && apart(c, a, b, stops[0]))
    };
    let spans = |o: &Arc<Course>| {
        if parting(c, &c.line.code, &o.line.code) {
            return parted(c, o).into_iter().collect();
        }
        let turned = !FIRST.contains(&&*c.line.code);
        let (p, q) = if turned { (&**o, c) } else { (c, &**o) };
        let over = together(c, &p.line.code, &q.line.code);
        let two = Pair::new(p, q, over);
        // 왕십리 남쪽의 수인분당선, 능곡 남쪽의 서해선, 가좌 남쪽의 경의중앙선은 두 노선이 나란한 채로 굴에 든다.
        let pair = [&*p.line.code, &*q.line.code];
        let exact = over || pair.iter().any(|k| matches!(*k, "Kd" | "Ki")) || pair.contains(&"Kc") && pair.contains(&"KcS");
        let other = |u: f64| two.at(u);
        let mut out: Vec<[[f64; 2]; 2]> = vec![];
        let mut open: Option<[f64; 5]> = None;
        // 굴 어귀에서 끝나는 구간은 어귀까지 잇는다.
        let mouth = |mut seen: f64, mut gone: f64| {
            for _ in 0..14 {
                let mid = (seen + gone) / 2.;
                if other(mid).is_some() { seen = mid } else { gone = mid }
            }
            let (d, _) = other(seen)?;
            let near = q.track.zones.iter().map(|z| z[0]).find(|at| js::abs(at - d) < 0.5);
            Some([seen, near.unwrap_or(d)])
        };
        for u in js::upto(0., p.length, PITCH) {
            open = match (open, other(u)) {
                (Some([a, _, from, to, way]), Some((d, same))) if same == way && (d - to) * way > 0. => Some([a, u, from, d, way]),
                (last, next) => {
                    let ends = |[a, z, from, to, _]: [f64; 5]| match (exact && next.is_none()).then(|| mouth(z, u)).flatten() {
                        Some([z, to]) => [[a, z], [from, to]],
                        None => [[a, z], [from, to]],
                    };
                    let first = (exact && last.is_none() && u > 0.).then(|| mouth(u, u - PITCH)).flatten();
                    out.extend(last.map(ends));
                    next.map(|(d, same)| first.map_or([u, u, d, d, same], |[a, from]| [a, u, from, d, same]))
                }
            };
        }
        out.extend(open.map(|[a, z, from, to, _]| [[a, z], [from, to]]));
        out.retain(|s| s[0][1] - s[0][0] > 3. * PITCH);
        if turned {
            out.iter_mut().for_each(|s| s.reverse());
            // 앞의 구간은 언제나 거리가 느는 차례로 둔다.
            for s in out.iter_mut().filter(|s| s[0][0] > s[0][1]) {
                s.iter_mut().for_each(|ends| ends.reverse());
            }
        }
        out
    };
    let all = || Alongs(others.courses().iter().filter(pair).map(|o| Along { course: o.clone(), spans: spans(o) }).collect());
    &c.memo.peek(all).0
}
/// `c`의 `a`~`z`에서 옆 노선이 스스로 그리는 구간. 이어진 조각은 틈 없이 맞닿는다.
pub fn along_within(c: &Course, a: f64, z: f64) -> Vec<(Arc<Course>, [f64; 2])> {
    if let Some(lane) = &c.track.lane {
        return along_within(&lane.course, lane.reference(z), lane.reference(a));
    }
    let mut out = vec![];
    for row in along(c) {
        for [own, theirs] in &row.spans {
            let (from, to) = (js::max(a, own[0]), js::min(z, own[1]));
            if to - from < 0.01 {
                continue;
            }
            let there = |u: f64| {
                if u == own[0] || u == own[1] {
                    return theirs[(u == own[1]) as usize];
                }
                let f = c.frame(u);
                let guess = theirs[0] + (u - own[0]) / (own[1] - own[0]) * (theirs[1] - theirs[0]);
                // 크게 벌어지는 두 노선은 길이의 비율로 나눈다.
                if parting(c, &c.line.code, &row.course.line.code) {
                    return guess;
                }
                settle(&row.course, guess, f.x, f.z).clamp(js::min(theirs[0], theirs[1]), js::max(theirs[0], theirs[1]))
            };
            let ends = [there(from), there(to)];
            out.push((row.course.clone(), if ends[0] > ends[1] { [ends[1], ends[0]] } else { ends }));
        }
    }
    out
}
/// 옹벽을 세울 자리 바로 옆을 다른 노선이 지나는가. 왕십리 북쪽에서 두 노선은 한 노반 위에서
/// 만나므로(OSM) 사이에 벽이 없다.
pub fn line_beside(c: &Course, d: f64, x: f64) -> bool {
    const NEAR: f64 = 9.;
    if super::sunk_beside::over_sunk(c, d, x) {
        return true;
    }
    let h = home(c);
    let pair = matches!(&*h.line.code, "Kc" | "Kd") && apart(h, "Kc", "Kd", "왕십리");
    pair && other_roads(c).any(|(i, [from, to])| {
        let line = of(h)[i].1.as_ref().map(|line| &*line.code);
        let here = matches!(line, Some("Kc" | "Kd")) && (from..=to).contains(&d);
        here && js::abs(axis(c, i, d) - x) < NEAR && js::abs(rise(c, i, d)) < 1.
    })
}
/// 같은 쪽 바깥에 경의선의 다른 두 선로가 나란한가. 그 연선은 그 노선이 짓는다.
pub fn pair_beyond(c: &Course, d: f64, side: f64) -> bool {
    const FAR: f64 = 50.;
    let h = home(c);
    if !matches!(&*h.line.code, "Kc" | "KcS") || !h.line.shared {
        return false;
    }
    let edge = if side < 0. { 0. } else { gap_at(c, d) };
    other_roads(c).any(|(i, [from, to])| {
        let line = of(h)[i].1.as_ref().map(|line| &*line.code);
        matches!(line, Some("Kc" | "KcS")) && (from..=to).contains(&d) && (3. ..FAR).contains(&(side * (axis(c, i, d) - edge)))
    })
}
/// `line`의 선로가 `d`에서 이 열차의 레일보다 얼마나 높은가. 옆에 없으면 None이다.
pub fn rise_of(c: &Course, line: &str, d: f64) -> Option<f64> {
    let h = home(c);
    let theirs = |i: usize| of(h)[i].1.as_ref().is_some_and(|o| *o.code == *line);
    other_roads(c).find(|(i, [from, to])| theirs(*i) && (from..=to).contains(&&d)).map(|(i, _)| rise(c, i, d))
}
/// 옆을 달리는 `line`의 `code` 역에서 그 하행 레일의 높이. 장면에 그 노선이 없으면 None이다.
pub fn stop_level(c: &Course, line: &str, code: &str) -> Option<f64> {
    let o = home(c).track.others.as_ref()?.courses().iter().find(|o| o.line.code == line)?;
    let d = o.stations.iter().find(|s| s.stop.code == code)?.d;
    Some(o.frame(d).y)
}
/// 이 선로를 `d`에서 그 노선이 스스로 그리는가.
pub fn self_drawn(c: &Course, i: usize, d: f64) -> bool {
    let Some(line) = &of(home(c))[i].1 else { return false };
    let (h, d) = (home(c), c.track.lane.as_ref().map_or(d, |lane| lane.reference(d)));
    along(h).iter().filter(|row| row.course.line.code == line.code).any(|row| {
        // 비스듬히 갈라지는 선로는 선로마다 그 노선에서 잰 자리에서 넘긴다.
        if parting(h, &h.line.code, &line.code) {
            let p = h.place(d, of(h)[i].at(d, 1) * h.layout_sign(d), 0.);
            return row.spans.iter().any(|[_, [from, to]]| (*from..=*to).contains(&settle(&row.course, *from, p.x, p.z)));
        }
        row.spans.iter().any(|[own, _]| own[0] <= d && d <= own[1])
    })
}
/// 신창 계통과 서동탄 가지. 병점의 남쪽에서 가지의 상행이 경부선 밑을 지나 하행과 만난 뒤에는
/// 어느 쪽의 장면에서도 옆 노선이 제 연선을 스스로 짓는다.
fn parting(c: &Course, a: &str, b: &str) -> bool {
    c.line.shared && a != b && [a, b].iter().all(|k| matches!(*k, "K1S" | "K1D"))
}
/// 옆 노선이 스스로 짓기 시작하는 곳: 병점에서 서동탄 하행을 따라 잰 거리. 상행이 굴 안에서 경부선의
/// 노반을 벗어난 자리다.
const PARTED: f64 = 671.5;
fn at_byeongjeom(c: &Course) -> Option<f64> {
    c.stations.iter().find(|s| s.stop.code == "P157").map(|s| s.d)
}
/// 서동탄 가지가 경부선의 줄기를 떠나는 거리. 그 뒤로 줄기의 네 선로는 모두 옆 노선의 것이다.
pub fn leaves_gyeongbu(c: &Course) -> Option<f64> {
    if c.line.code != "K1D" {
        return None;
    }
    let at = at_byeongjeom(c)?;
    let ends = c.track.trunks.iter().filter(|on| on.course.line.code == "K1S").map(|on| on.end());
    ends.into_iter().find(|d| (0. ..PARTED).contains(&(d - at)))
}
/// 그 구간의 양 끝. 가지는 상행이 땅 위로 다 올라온 뒤까지, 경부선은 가지에서 멀리 보이는 데까지 짓는다.
fn parted(c: &Course, o: &Course) -> Option<[[f64; 2]; 2]> {
    let branch = |k: &Course| k.line.code == "K1D";
    let (k, main) = if branch(c) { (c, o) } else { (o, c) };
    let (at, there) = (at_byeongjeom(k)? + PARTED, at_byeongjeom(main)? + PARTED);
    let foot = |d: f64| {
        let p = k.frame(d);
        settle(main, there, p.x, p.z)
    };
    let from = foot(at);
    Some(if branch(c) { [[at, at + 500.], [from, from + 800.]] } else { [[from, foot(at + 300.)], [at, at + 300.]] })
}
/// 서동탄 가지가 줄기를 떠난 뒤 그 옆에 남는 경부 본선 하나: 레일을 지나는 점들과, 열차가 그 위를 달릴 수 있는 두 끝.
pub type Beside = (Vec<[f64; 3]>, [f64; 2]);
/// 그 하행과 상행. 레일(`beside`)과 같은 줄기의 자리에서 적으므로 열차가 그려진 레일 위에 있고, 두 끝은 이 열차의 거리다.
/// 앞 끝은 갈림보다 조금 앞이고, 뒤 끝은 그린 레일이 끝나기 전이다.
pub fn mains_past_byeongjeom(c: &Course) -> Option<[Beside; 2]> {
    /// 갈림 앞에서 함께 적는 거리, 레일의 끝에서 물러나는 거리, 그 너머로 더 적는 거리.
    const BEFORE: f64 = 30.;
    const SHORT: f64 = 10.;
    const MORE: f64 = 40.;
    const EACH: f64 = 2.;
    /// 레일은 갈림을 지나 몇 m 안에서 시작한다.
    const FIRST: f64 = 10.;
    let map = home(c);
    let left = leaves_gyeongbu(map)?;
    let o = map.track.others.as_ref()?.courses().iter().find(|o| o.line.code == "K1S")?;
    let (at, fork) = (at_byeongjeom(o)?, at_byeongjeom(o)? + left - at_byeongjeom(map)?);
    let road = |k: usize| -> Option<Beside> {
        let place = |u: f64| passing_mains(o, u).map(|m| o.place(u, m[k] * o.layout_sign(u), 0.));
        let drawn = |d: f64, x: f64| {
            of(map).iter().any(|road| {
                let [a, z] = road.ends();
                !road.2 && (a..=z).contains(&d) && js::abs(road.at(d, 1) - x) < 0.1
            })
        };
        let (mut end, mut last) = (left, fork);
        for u in js::upto(fork + FIRST, at + PARTED + 800., EACH) {
            let Some(p) = place(u) else { break };
            let d = settle(map, end, p.x, p.z);
            let q = map.frame(d);
            if !drawn(d, q.flat((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * map.layout_sign(d)) {
                break;
            }
            (end, last) = (d, u);
        }
        if end - left < 100. {
            return None;
        }
        let points = js::upto(fork - BEFORE - MORE, last + MORE, EACH).map(|u| place(u).map(|p| [p.x, p.y, p.z])).collect::<Option<Vec<_>>>()?;
        let ends = [left - BEFORE, end - SHORT];
        Some((points, c.track.lane.as_ref().map_or(ends, |lane| [lane.reference(ends[1]), lane.reference(ends[0])])))
    };
    Some([road(0)?, road(1)?])
}
/// 비스듬히 갈라지는 옆 노선의 선로를 넘기는 자리들. 선로마다 조금씩 다르다.
pub fn handovers(c: &Course) -> Vec<f64> {
    let rows = along(c).iter().filter(|row| parting(c, &c.line.code, &row.course.line.code));
    let ends = |row: &Along| {
        let (o, [own, theirs]) = (row.course.clone(), row.spans[0]);
        let roads = [0., gap_at(&o, theirs[0])].into_iter().chain(passing_mains(&o, theirs[0]).into_iter().flatten());
        let at = |x: f64| {
            let p = o.place(theirs[0], x * o.layout_sign(theirs[0]), 0.);
            settle(c, own[0], p.x, p.z)
        };
        roads.map(at).collect::<Vec<_>>()
    };
    rows.filter(|row| !row.spans.is_empty()).flat_map(ends).collect()
}
/// 지도의 배경 선로가 그 노선의 선로인가. 배경의 선로는 굽은 곳을 곧은 토막으로 이어 제자리에서 몇 m 벗어난다.
pub fn parted_mapped(c: &Course, [x, z, u, v]: [f64; 4]) -> bool {
    /// 위치와 방향, 너비.
    struct Roads(Vec<[f64; 5]>);
    let h = home(c);
    let build = || {
        let mut out = vec![];
        for row in along(h).iter().filter(|row| parting(h, &h.line.code, &row.course.line.code)) {
            let o = &*row.course;
            for &[_, [from, to]] in &row.spans {
                let branch = o.line.code == "K1D";
                for d in js::upto(if branch { from - 350. } else { from }, to + 20., 5.) {
                    let mains = passing_mains(o, d).into_iter().flatten().map(|x| (x, 2.5));
                    let roads = [(0., 2.5), (gap_at(o, d), if branch { 5. } else { 2.5 })];
                    for (x, wide) in roads.into_iter().chain(mains) {
                        let [p, q] = [d - 1., d + 1.].map(|d| o.place(d, x * o.layout_sign(d), 0.));
                        let length = js::hypot(&[q.x - p.x, q.z - p.z]);
                        out.push([(p.x + q.x) / 2., (p.z + q.z) / 2., (q.x - p.x) / length, (q.z - p.z) / length, wide]);
                    }
                }
            }
        }
        Roads(out)
    };
    let roads = &c.memo.peek(build).0;
    let (dx, dz, x, z) = (u - x, v - z, (x + u) / 2., (z + v) / 2.);
    let length = js::hypot(&[dx, dz]);
    roads.iter().any(|[p, q, s, t, wide]| {
        let (off, ahead) = (js::abs((x - p) * t - (z - q) * s), js::abs((x - p) * s + (z - q) * t));
        ahead < 3. && off < *wide && js::abs(dx * t - dz * s) < 0.3 * length
    })
}
/// 금정의 범계 쪽에서 1호선 하행의 레일이 4호선의 레일보다 높은 만큼.
pub fn between_level(c: &Course, d: f64) -> Option<f64> {
    let at = c.track.lane.as_ref().map_or(d, |lane| lane.reference(d));
    if c.line.code == "K4" { Some(mate_roads(home(c), at)?[0][1]) } else { None }
}
/// 역은 한 모형으로 짓고 연선은 저마다 짓는 두 노선. 금정의 1호선과 4호선이다.
fn together(c: &Course, a: &str, b: &str) -> bool {
    c.line.shared && a != b && [a, b].iter().all(|k| matches!(*k, "K1S" | "K4"))
}
/// 옆 노선의 땅도 함께 깎는 곳: 장면의 노선, 옆 노선과 역, 그 역에서 잰 옆 노선의 구간. 금정의
/// 범계 쪽에서 4호선은 1호선의 양쪽에서 옹벽 사이로 내려가고, 용산의 이촌 쪽에서 경의중앙선은
/// 1호선 구내보다 낮게 달린다.
const DUG: [(&[&str], &str, &str, [f64; 2]); 4] = [
    (&["K4"], "K1S", "금정", [-1200., 1300.]),
    (&["K1S", "K1D"], "K4", "금정", [-1200., 1300.]),
    (&["K1", "K1S", "K1D"], "Kc", "용산", [YONGSAN_FAN, 640.]),
    (&["Kc"], "K1", "용산", [YONGSAN_FAN, 600.]),
];
/// 이 장면의 땅을 함께 깎는 다른 노선과, 그 노선에서의 구간. 어느 노선에서 보아도 같은 땅이 파여
/// 있어야 한다.
pub fn dug(c: &Course) -> Vec<(Arc<Course>, [f64; 2])> {
    let code = &*c.line.code;
    if !c.line.shared {
        return vec![];
    }
    let others = home(c).track.others.as_ref();
    let rows = DUG.iter().filter(|(own, line, ..)| own.contains(&code));
    let find = |(_, line, name, [from, to]): &(&[&str], &str, &str, [f64; 2])| {
        let o = others?.courses().iter().find(|o| o.line.code == *line)?;
        let d = o.stations.iter().find(|s| s.stop.name == *name)?.d;
        Some((o.clone(), [d + from, d + to]))
    };
    rows.filter_map(find).chain(low_at_guro(home(c))).collect()
}
/// 경춘선의 장면에서 상봉과 망우 사이의 구내의 높이를 함께 재는 경의중앙선과, 그 노선에서의 구간. 두 노선은 92 m까지 벌어진다.
/// 경춘선에서만 재면 간선 승강장과 그 옆 선로가 23 m 밖이라 땅까지 꺼진다. 상봉의 전철 승강장까지는 두 노선이 가까우므로 그
/// 동쪽 끝에서 시작하고, 뒤의 끝은 양원 쪽 분기기를 지나 두 노선이 다시 가까워진 자리다.
pub fn rails_beside_mangu(c: &Course) -> Option<(Arc<Course>, [f64; 2])> {
    /// 상봉과 망우의 정차점에서 잰 두 끝.
    const SPAN: [f64; 2] = [105., 500.];
    if WEB_LOOK || !c.line.shared || !matches!(&*c.line.code, "Kf" | "KfG") {
        return None;
    }
    let o = lines_beside(c).iter().find(|o| o.line.code == "Kc" && o.line.shared)?;
    let at = |name: &str| o.stations.iter().find(|s| s.stop.name == name).map(|s| s.d);
    let (from, to) = (at("상봉")? + SPAN[0], at("망우")? + SPAN[1]);
    let to = js::upto(from, to, 3.).find(|d| o.tunnel(*d)).unwrap_or(to);
    Some((o.clone(), [from, to]))
}
/// 경의중앙선의 장면에서 행당지하보차도의 깊이를 함께 정하는 수인분당선과, 그 노선에서의 구간. 수인분당선의 두 선로는 보차도
/// 위를 경의중앙선보다 1.5 m쯤 낮게 지나므로, 경의중앙선에만 맞춘 굴은 천장이 그 레일보다 높다. 다른 굴의 깊이는 바꾸지 않는다.
pub fn rails_over_haengdang(c: &Course) -> Option<(Arc<Course>, [f64; 2])> {
    /// 왕십리의 정차점에서 잰 두 끝. 두 선로는 299 m쯤에서 보차도를 건넌다.
    const SPAN: [f64; 2] = [270., 330.];
    if WEB_LOOK || !c.line.shared || c.line.code != "Kc" {
        return None;
    }
    let o = lines_beside(c).iter().find(|o| o.line.code == "Kd" && o.line.shared)?;
    let d = o.stations.iter().find(|s| s.stop.name == "왕십리")?.d;
    Some((o.clone(), SPAN.map(|t| d + t)))
}
/// 구로를 지난 경인선은 경부선의 밑으로 내려간다. 경부선과 셔틀의 장면에서도 그만큼 땅이 파여 있어야, 역 앞의
/// 건물이 어느 열차에서 보아도 같은 높이에 선다.
fn low_at_guro(c: &Course) -> Option<(Arc<Course>, [f64; 2])> {
    /// 두 노선의 땅이 갈리기 시작하는 역의 북쪽과, 경부선이 옆으로 벗어난 자리. 승강장 북쪽 끝의 옆에서도
    /// 땅이 0.8 m 달랐다. 북쪽으로 파는 거리는 땅의 격자(64 m)와 파는 너비(130 m)보다 넉넉히 둔 추정이다.
    const LOW: [f64; 2] = [-400., 1300.];
    let o = trunk_of_line_one(c).filter(|_| matches!(&*c.line.code, "K1S" | "K1D" | "K1G"))?;
    let d = o.stations.iter().find(|s| s.stop.code == "141")?.d;
    Some((o.clone(), LOW.map(|t| d + t)))
}
/// `c`가 따라가는 1호선의 줄기. 줄기 자신에게는 없다.
fn trunk_of_line_one(c: &Course) -> Option<&Arc<Course>> {
    let mut own = c.track.trunks.iter().map(|on| &on.course);
    own.clone().find(|o| o.line.code == "K1").or_else(|| own.find_map(|o| trunk_of_line_one(o)))
}
/// 서울역(지상)의 승강장에 드나드는 서울 급행. 1호선은 그 밑의 굴에 있어 구내를 파지 않는데, 배경 선로와 섬은
/// 급행의 높이에 놓이므로 땅도 급행의 장면에서처럼 파여 있어야 한다. 파지 않으면 선로의 북쪽 끝이 땅에 묻힌다.
/// 이 장면에서 급행의 선로는 배경이므로, 장면이 짓는 선로로 세는 `dug`에는 넣지 않는다.
pub fn bay_of_seoul(c: &Course) -> Option<(Arc<Course>, [f64; 2])> {
    /// 승강장의 가운데에서 선로 끝 너머까지와, 남쪽 끝을 지난 데까지. 굴의 어귀는 그보다 남쪽이다.
    const YARD: [f64; 2] = [-120., 160.];
    if !matches!(&*c.line.code, "K1" | "K1S" | "K1D") || seoul_bay(c).is_some() {
        return None;
    }
    let c = home(c);
    let line_one = trunk_of_line_one(c).map_or(c, |o| &**o);
    let express = line_one.track.fork.as_ref()?.courses().iter().find(|o| seoul_bay(o).is_some())?;
    let d = seoul_bay(express)?.d;
    let [a, z] = YARD.map(|t| d + t * express.dir);
    Some((express.clone(), [js::min(a, z), js::max(a, z)]))
}
/// 연선을 함께 그리는 옆 노선이 있을 때, `d`에서 `x`만큼 옆이 다른 노선의 레일 위인가.
pub fn on_other_rails(c: &Course, d: f64, x: f64) -> bool {
    !along(home(c)).is_empty() && other_roads(c).any(|(i, [a, z])| (a..=z).contains(&d) && js::abs(axis(c, i, d) - x) < 1.)
}
/// 다른 노선의 고가가 지상 선로 위를 넘는 곳. 그 아래 선로의 계통, 가까운 역, 역에서 하행 쪽으로 잰 거리.
/// 강매 남쪽은 경의중앙선 하행, 한대앞의 사리 쪽은 4호선이다.
const FLYOVERS: &[(&str, &str, f64)] = &[("KcS", "강매", 900.), ("Kd", "한대앞", -670.)];
/// 그런 고가의 상판 밑인가. 그 아래 옆 선로의 전주가 상판을 뚫고 올라오지 않게 한다.
pub fn under_flyover(c: &Course, x: f64, z: f64) -> bool {
    c.line.shared && FLYOVERS.iter().filter(|f| *f.0 == *c.line.code).any(|&(_, name, along)| {
        let Some(st) = c.stations.iter().find(|s| s.stop.name == name) else { return false };
        let from = st.d + along * c.dir;
        let p = c.frame(from);
        if js::hypot(&[x - p.x, z - p.z]) > 700. {
            return false;
        }
        let (d, at) = super::wayside::cross_section(c, x, z, from);
        // 전주와 그 팔, 상판의 반 너비.
        let over = |i: usize| (4. ..9.).contains(&rise(c, i, d)) && js::abs(axis(c, i, d) - at) < 5.5;
        other_roads(c).any(|(i, [a, z])| (a..=z).contains(&d) && over(i))
    })
}
/// 역을 저마다의 모형으로 함께 그리는 두 노선과 그 역. 어느 노선의 장면에서도 두 모형을 모두
/// 지으므로 승강장, 지붕, 역사, 스크린도어가 같은 곳에 같은 모습으로 선다.
pub const PARTNERS: &[([&str; 2], &[&str])] =
    &[(["Kc", "KcS"], &["수색", "디지털미디어시티", "한국항공대"]), (["Kc", "Kf"], &["상봉", "청량리"]), (["Kc", "KfG"], &["상봉"]), (["Kc", "Ki"], &["능곡"]), (["Kc", "Kd"], &["왕십리"]), (["Kc", "K1"], &["용산"]), (["KfG", "K1"], &["광운대"]), (["K2", "K2D"], &["신도림"])];
/// 두 노선이 이 역에 저마다의 모형을 두는가. `c`는 장면의 노선이나 그 옆 노선이다. 옆 노선은 켜지
/// 않았어도 새 자료로 짓는다.
pub fn apart(c: &Course, a: &str, b: &str, name: &str) -> bool {
    c.line.shared && a != b && PARTNERS.iter().any(|(pair, stops)| pair.contains(&a) && pair.contains(&b) && stops.contains(&name))
}
/// 경의중앙선과 서울역 계통의 승강장 위에 역사 하나가 걸쳐 있는 역. 타는 노선이 모두 그린다.
pub fn one_hall(c: &Course, name: &str) -> bool {
    matches!(&*c.line.code, "Kc" | "KcS") && apart(c, "Kc", "KcS", name)
}
/// 신도림 3번 승강장이 2호선의 승강장과 한 장면에 서는가. 승강장은 신정지선의 모형이, 네 선로가 지나는
/// 방은 2호선의 모형이 짓는다. 둘은 `THIRD_HALL`에서 맞닿는다.
pub fn third_platform(c: &Course, name: &str) -> bool {
    matches!(&*c.line.code, "K2" | "K2D") && apart(c, "K2", "K2D", name)
}
/// 3번 승강장 선로의 중심에서 두 모형이 맞닿는 면까지. 2호선의 방에서 벽이 서던 자리다.
pub const THIRD_HALL: f64 = 2.48;
/// 2호선에서 본 3번 승강장의 양 끝.
pub fn third_ends(c: &Course, st: &Platform) -> Option<[f64; 2]> {
    if c.line.code != "K2" || !third_platform(c, &st.stop.name) {
        return None;
    }
    let (o, t) = partners(c, &st.stop.name).into_iter().find(|(o, _)| o.line.code == "K2D")?;
    let ends = [-1., 1.].map(|side| (platform_end(o, t, side) - t.d) * o.dir * c.dir + st.d);
    Some([js::min(ends[0], ends[1]), js::max(ends[0], ends[1])])
}
/// 이 역에서 선로와 승강장 아래의 바닥, 역사를 상대 노선이 그리는가. 능곡의 네 승강장은
/// 경의중앙선의 땅 위에 함께 선다.
pub fn yields_ground(c: &Course, name: &str) -> bool {
    c.line.code == "Ki" && apart(c, "Kc", "Ki", name)
}
pub fn yields_hall(c: &Course, name: &str, part: bool) -> bool {
    // 용산과 광운대의 역사는 1호선의 모형이 짓는다.
    let line_one = c.line.code != "K1" && apart(c, "K1", &c.line.code, name);
    line_one || yields_ground(c, name) || part && one_hall(c, name)
}
pub fn partners<'a>(c: &'a Course, name: &str) -> Vec<(&'a Arc<Course>, &'a Platform)> {
    let h = home(c);
    let Some(others) = &h.track.others else { return vec![] };
    let own = &*h.line.code;
    // 광운대에서 온 열차도 상봉의 경춘선 승강장에 선다. 경의중앙선 장면에는 경춘선의 모형 하나면 된다.
    let twice = |o: &Course| own == "Kc" && o.line.code == "KfG";
    let beside = |o: &&Arc<Course>| apart(h, own, &o.line.code, name) && !twice(o);
    let station = |o: &'a Arc<Course>| Some((o, o.stations.iter().find(|s| s.stop.name == name)?));
    others.courses().iter().filter(beside).filter_map(station).collect()
}
/// 신도림에서 3번 선로가 2호선의 방을 나온 뒤, 두 노선이 저마다의 굴로 나란히 가는 구간. 방에서 어귀
/// 너머로 보이는 데까지 상대 노선의 굴과 선로도 함께 짓는다. 상대 노선과 그 거리를 낸다.
pub fn past_third(c: &Course, a: f64, z: f64) -> Vec<(Arc<Course>, [f64; 2])> {
    let name = "신도림";
    if c.track.lane.is_some() || !third_platform(c, name) {
        return vec![];
    }
    let Some(st) = c.stations.iter().find(|s| s.stop.name == name) else { return vec![] };
    let Some(end) = outer_end(c, st).or_else(|| party_ends(c).map(|ends| ends[0])) else { return vec![] };
    let seen = st.d + c.dir * THIRD_SEEN;
    let (from, to) = (js::max(a, js::min(end, seen)), js::min(z, js::max(end, seen)));
    if to - from < 0.01 {
        return vec![];
    }
    let there = |o: &Course, t: &Platform| {
        let [p, q] = [from, to].map(|d| t.d + (d - st.d) * c.dir * o.dir);
        [js::min(p, q), js::max(p, q)]
    };
    partners(c, name).into_iter().filter(|(o, _)| matches!(&*o.line.code, "K2" | "K2D")).map(|(o, t)| (o.clone(), there(o, t))).collect()
}
/// 신도림의 정차점에서 잰 거리. 240 m부터는 지선이 2호선 밑으로 건너간다.
const THIRD_SEEN: f64 = 200.;
/// 2호선의 장면에 함께 짓는 지선의 굴이 끝나는 거리. 그 너머가 비어 보이지 않게 가린다.
pub fn third_dark(branch: &Course) -> Option<f64> {
    let st = branch.stations.iter().find(|s| s.stop.name == "신도림").filter(|_| branch.line.code == "K2D")?;
    Some(st.d + branch.dir * THIRD_SEEN)
}
/// `d`에서 시작해 `x`, `z`에 가장 가까운 거리를 찾는다.
pub fn settle(c: &Course, mut d: f64, x: f64, z: f64) -> f64 {
    for _ in 0..12 {
        let p = c.frame(d);
        let along = (x - p.x) * p.dx + (z - p.z) * p.dz;
        d += along;
        if js::abs(along) < 0.001 {
            break;
        }
    }
    d
}

const CELL: f64 = 60.;
fn cell(x: f64, z: f64) -> (i32, i32) {
    ((x / CELL).floor() as i32, (z / CELL).floor() as i32)
}
/// `foot`이 둘러보는 칸의 수.
const AROUND: i32 = 2;
#[derive(Default)]
struct Cells {
    /// 칸마다 그 안을 지나는 선형의 `[거리, x, z]`.
    at: KeyMap<(i32, i32), Vec<[f64; 3]>>,
    /// 선형에서 `AROUND`칸 안인 칸이 하나라도 든 네 칸 묶음. 여기에 없으면 둘러볼 것이 없다.
    near: KeyMap<(i32, i32), ()>,
}
/// 네 칸씩 묶은 번호. 음수에서도 내림한다.
fn block((i, j): (i32, i32)) -> (i32, i32) {
    (i >> 2, j >> 2)
}
fn grid(c: &Course) -> Cells {
    let mut out = Cells::default();
    for d in js::upto(0., c.length, 20.) {
        let p = c.frame(d);
        let (i, j) = cell(p.x, p.z);
        let points = out.at.entry((i, j)).or_default();
        if points.is_empty() {
            // 둘러보는 너비(다섯 칸)는 많아야 두 묶음에 걸치므로 네 귀만 적으면 된다.
            for (u, v) in [(-AROUND, -AROUND), (-AROUND, AROUND), (AROUND, -AROUND), (AROUND, AROUND)] {
                out.near.insert(block((i + u, j + v)), ());
            }
        }
        points.push([d, p.x, p.z]);
    }
    out
}
/// `x`, `z`에서 가장 가까운 거리. 종점의 정차 지점을 지나 승강장 앞까지 이어지는 선로에서도 찾는다.
fn foot(c: &Course, grid: &Cells, x: f64, z: f64) -> Option<f64> {
    let (u, v) = cell(x, z);
    if !grid.near.contains_key(&block((u, v))) {
        return None;
    }
    let near = (u - AROUND..=u + AROUND).flat_map(|i| (v - AROUND..=v + AROUND).map(move |j| (i, j))).filter_map(|k| grid.at.get(&k)).flatten();
    let (_, p) = nearest(near, |p| [p[1] - x, p[2] - z])?;
    let d = settle(c, p[0], x, z);
    (-LEAD..=c.length + LEAD).contains(&d).then_some(d)
}
/// `o`만의 대피선이 있는 역. 수색에서는 두 계통의 선로가 모두 따로고, 광운대의 셋째 선로에서는
/// 서동탄으로 가는 열차가 떠난다.
fn loops_apart(o: &Course, name: &str) -> bool {
    keeps_loop(o, name) || matches!((o.line.code.as_str(), name), ("Kc", "수색") | ("K1", "광운대"))
}
/// `o`의 두 선로와, `o`만의 대피선 가운데 `c` 옆을 땅 위로 나란히
/// 달리는 구간. `c`가 이미 그리는 선로와 `before`에 있는 선로는 뺀다.
fn beside(c: &Course, o: &Course, before: &[Road]) -> Vec<Road> {
    let ground = |u: f64| !o.tunnel(u);
    // `c`가 `o`의 줄기로서 그리는 선로.
    let laid = |u: f64, k: usize| {
        roads_over(o, u, &c.line.code).is_some_and(|(trunk, at, roads)| has_axis(trunk, at, roads[k], same_road(c)))
    };
    // 두 노선의 거리는 곡선에서 1 m 남짓 어긋난다. 겹치게 찾아 두면 `own`이 `c`의 선로가
    // 끝나는 자리에서 자른다.
    let laid = |u: f64, k: usize| laid(u, k) && (!matches!(&*c.line.code, "Kc" | "K4") || laid(u - 3., k) && laid(u + 3., k));
    let down = |u: f64| (ground(u) && !laid(u, 0)).then_some([0., 0., 0.]);
    let up = |u: f64| (ground(u) && !laid(u, 1)).then(|| [gap_at(o, u) * o.layout_sign(u), o.beside(u), 0.]);
    // 대피선은 분기기 사이에만 있다. 그런 역은 몇 곳뿐이라, 노선의 모든 표본에서 간격을 재기 전에 역부터 본다.
    type At = fn(&Course, f64) -> f64;
    let refuge = |u: f64, road: At, main: At, end: fn(&Course, &Platform, f64) -> f64| {
        let s = o.nearest(u);
        if s.siding.is_none() || !loops_apart(o, &s.stop.name) || !ground(u) || !(u > end(o, s, -1.) && u < end(o, s, 1.)) {
            return None;
        }
        let road = road(o, u);
        (js::abs(road - main(o, u)) > SAME).then(|| [road * o.layout_sign(u), 0., 0.])
    };
    let near = |u: f64| refuge(u, siding_at, |_, _| 0., turnout_end);
    // 셋째 선로 하나뿐인 역에는 건너편 대피선이 없다.
    let far = |u: f64| if lone_road(o.nearest(u)).is_some() { None } else { refuge(u, far_siding_at, gap_at, far_turnout_end) };
    let grid = grid(c);
    let known = |[d, x, up, _]: &Point| {
        let same = |r: &Road| {
            let [a, z] = r.ends();
            (a..=z).contains(d) && js::abs(r.at(*d, 1) - x) < SAME && js::abs(r.at(*d, 2) - up) < 1.
        };
        before.iter().any(same)
    };
    let keep = |p: &Point| !drawn(c, o, p[0]) && !own(c, p[0], p[1], p[2]) && !known(p);
    // 용산과 노량진 사이에는 1호선의 완행 말고도 급행과 본선, 고속철도 승강장의 선로가 있다.
    let yard = |k: usize| move |u: f64| yard_road(o, u, k).map(|x| [x * o.layout_sign(u), 0., 0.]);
    let yards: [_; YARD_ROADS] = std::array::from_fn(yard);
    // 금정의 4호선 장면에서는 완행 두 선로 사이의 경부 본선도 그린다.
    let main = |k: usize| move |u: f64| gyeongbu_mains(o, u).map(|m| [m[k] * o.layout_sign(u), 0., 0.]);
    let mains = [main(0), main(1)];
    // 그런 선로가 없는 쌍에서는 노선 전체를 훑지 않는다.
    let mut sides = vec![&down as Side, &up as Side];
    if o.stations.iter().any(|s| s.siding.is_some() && loops_apart(o, &s.stop.name)) {
        sides.extend([&near as Side, &far as Side]);
    }
    let pair = (&*c.line.code, &*o.line.code);
    if pair == ("K4", "K1S") {
        sides.extend(mains.iter().map(|m| m as Side));
    }
    let yards = yards.iter().filter(|_| pair == ("Kc", "K1"));
    let all = sides.into_iter().map(|side| (side, reach(c, o))).chain(yards.map(|y| (y as Side, YARD_REACH)));
    let mut out: Vec<Road> = all.flat_map(|(side, far)| trace(c, o, &grid, [-LEAD, o.length + LEAD], far, side, &keep)).collect();
    // 가지가 줄기를 떠나면 완행 두 선로 사이의 경부 본선도 옆 노선의 선로다. 지도의 조각은 줄기가 그리는 것으로 보아
    // 숨긴다(loop_rows.rs).
    if let Some((left, at)) = leaves_gyeongbu(c).filter(|_| o.line.code == "K1S").zip(at_byeongjeom(o)) {
        for k in [0, 1] {
            let main = |u: f64| passing_mains(o, u).map(|m| [m[k] * o.layout_sign(u), 0., 0.]);
            out.extend(trace(c, o, &grid, [at, at + PARTED + 800.], reach(c, o), &main, &|p| p[0] > left));
        }
        // 네 선로를 잇는 건넘선도 신창 계통의 장면과 같은 자리에 놓는다. 지도의 조각은 가운데가 본선에 가까운 칸이 숨어 15 m쯤의
        // 동강만 남는다.
        for i in 0..crossovers(o, at).len() {
            let cross = |u: f64| crossovers(o, u)[i].map(|x| [x * o.layout_sign(u), 0., 0.]);
            let roads = trace(c, o, &grid, [at, at + PARTED], reach(c, o), &cross, &|p| p[0] > left);
            out.extend(roads.into_iter().map(|road| Road(road.0, None, true)));
        }
    }
    out.iter_mut().for_each(|road| doubled(c, &mut road.0));
    out.retain(|road| road.0.len() > 1);
    if crossing(c, o) {
        for p in out.iter_mut().flat_map(|road| &mut road.0).filter(|p| p[2] > 0.6) {
            p[3] = SHOULDER;
        }
    }
    out
}
/// 두 노선의 점열을 따로 다듬어 같은 선로가 몇 cm에서 두 뼘까지 어긋난 채 나란히 가면, 레일이
/// 네 줄로 보인다. 분기기라면 20 m 안에 벌어진다. 벌어지지 않는 끝을 잘라 낸다.
fn doubled(c: &Course, road: &mut Vec<Point>) {
    const NEAR: f64 = 0.25;
    const RUN: f64 = 20.;
    let level = |p: &Point| js::abs(p[2]).min(js::abs(p[2] - c.beside(p[0]))) < 1.;
    let off = |p: &Point| road_axes(c, p[0], false).iter().map(|x| js::abs(p[1] - x)).fold(f64::INFINITY, js::min);
    let near: Vec<bool> = road.iter().map(|p| level(p) && off(p) < NEAR).collect();
    // 이 점에서 `RUN` 뒤까지 줄곧 붙어 있는가.
    let along = |i: usize, back: bool| {
        let ahead = |p: &Point| js::abs(p[0] - road[i][0]) <= RUN;
        let mut rest: Box<dyn Iterator<Item = usize>> = if back { Box::new((0..=i).rev()) } else { Box::new(i..road.len()) };
        rest.by_ref().take_while(|j| ahead(&road[*j])).all(|j| near[j])
    };
    let from = (0..road.len()).take_while(|i| along(*i, false)).count();
    let to = (from..road.len()).rev().take_while(|i| along(*i, true)).count();
    *road = road[from..road.len() - to].to_vec();
}
/// 역의 모형을 함께 쓰는 옆 노선과 그 역.
fn mate(line: &str) -> Option<(&'static str, &'static str)> {
    match line {
        "K1" => Some(("Kc", "용산")),
        "K1S" => Some(("K4", "금정")),
        "K4" => Some(("K1S", "금정")),
        _ => None,
    }
}
/// 기준 선형 `c`의 `d`에서 본 그 노선의 하행과 상행. 용산에서는 1호선이 본 경의중앙선, 금정에서는
/// 1호선과 4호선이 서로 본 것이다. 좌우 거리이고, 역에서 700 m까지 있다.
pub fn mate_pair(c: &Course, d: f64) -> Option<[f64; 2]> {
    Some(mate_roads(c, d)?.map(|r| r[0]))
}
/// 그 두 선로의 좌우 거리와, `c`의 레일에서 잰 높이.
pub fn mate_roads(c: &Course, d: f64) -> Option<[[f64; 2]; 2]> {
    struct Pair(Option<[Vec<Road>; 2]>);
    let (line, name) = mate(&c.line.code).filter(|_| c.track.lane.is_none())?;
    let build = || {
        let o = c.track.others.as_ref()?.courses().iter().find(|o| o.line.code == line)?;
        let at = o.stations.iter().find(|s| s.stop.name == name)?.d;
        let grid = grid(c);
        let road = |side: Side| trace(c, o, &grid, [at - 700., at + 700.], reach(c, o), side, &|_| true);
        Some([road(&|_| Some([0.; 3])), road(&|u| Some([gap_at(o, u) * o.layout_sign(u), o.beside(u), 0.]))])
    };
    let roads = c.memo.peek(|| Pair(build())).0.as_ref()?;
    let at = |k: usize| roads[k].iter().find(|r| (r.ends()[0]..=r.ends()[1]).contains(&d)).map(|r| [r.at(d, 1), r.at(d, 2)]);
    Some([at(0)?, at(1)?])
}
/// 이 열차의 레일보다 `level`만큼 높은 상판의 기둥이 `x`에 설 때, 그 밑을 지나는 선로에
/// 닿는가. 3 m 넘게 낮은 선로만 본다. 나란한 상판의 선로는 기둥 옆이 아니라 위에 있다.
pub fn blocks(c: &Course, d: f64, x: f64, level: f64) -> bool {
    let own = [(0., 0.), (gap_at(c, d), c.beside(d))];
    let others = other_roads(c).filter(|(_, [a, z])| (*a..=*z).contains(&d)).map(|(i, _)| (axis(c, i, d), rise(c, i, d)));
    own.into_iter().chain(others).any(|(road, up)| up < level - 3. && js::abs(road - x) < CLEAR)
}
/// 선로 중심에서 기둥 중심까지의 가장 짧은 거리. 차량 한계 1.9 m에 기둥의 반 폭과 여유를 더했다.
pub const CLEAR: f64 = 3.4;
/// 옆 선로의 서쪽 끝이 다른 노선의 상행에 붙는 분기기. 두 선로는 거의 곧게 엇갈리므로, 엇갈리는
/// 자리 앞뒤를 상행에 접하는 호로 바꾸고 텅레일에서 끝낸다.
struct Blade {
    /// 텅레일의 자리. `o`의 거리다.
    tip: f64,
    /// 거기서 `STEP`마다 잰 상행의 좌우 거리.
    road: Vec<f64>,
}
impl Blade {
    /// 12번 분기기의 반지름과, 상봉에서 두 선로가 엇갈리는 기울기. 기울기는 지도의 두 선로가 갈라진 뒤 30 m에서 잰 것이고,
    /// 번수는 추정이다.
    const CURVE: f64 = 350.;
    const SLOPE: f64 = 0.06;
    const LONG: f64 = Self::CURVE * Self::SLOPE;
    fn find(c: &Course, o: &Course, line: &str, spur: &Spur, stop: f64) -> Option<Self> {
        let h = home(c);
        let main: &Course = if h.line.code == line { h } else { h.track.others.as_ref()?.courses().iter().find(|k| k.line.code == line)? };
        let grid = grid(main);
        // `o`에서 `x`만큼 옆인 점이 상행에서 오른쪽으로 얼마나 떨어졌는가.
        let off = |u: f64, x: f64| {
            let p = o.place(u, x * o.layout_sign(u), 0.);
            let d = foot(main, &grid, p.x, p.z)?;
            let q = main.frame(d);
            Some(q.flat((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * main.layout_sign(d) - gap_at(main, d))
        };
        let apart = |u: f64| off(u, spur.at(u - stop)[0]);
        let (mut a, mut z) = (stop + spur.points[0][0], stop);
        if apart(a)? >= 0. || apart(z)? <= 0. {
            return None;
        }
        for _ in 0..20 {
            let mid = (a + z) / 2.;
            if apart(mid)? < 0. { a = mid } else { z = mid }
        }
        let tip = a - Self::LONG / 2.;
        let place = |i: usize| {
            let u = tip + i as f64 * STEP;
            let x = spur.at(u - stop)[0];
            Some(x - off(u, x)?)
        };
        let road = (0..=(Self::LONG / STEP) as usize + 1).map(place).collect::<Option<Vec<f64>>>()?;
        Some(Self { tip, road })
    }
    /// `u`에서의 좌우 거리. `x`는 표의 값이다. 텅레일의 앞에는 선로가 없다.
    fn offset(&self, u: f64, x: f64) -> Option<f64> {
        let v = u - self.tip;
        if v < 0. {
            return None;
        }
        if v >= Self::LONG {
            return Some(x);
        }
        let i = (v / STEP) as usize;
        let road = mix(self.road[i], self.road[i + 1], v / STEP - i as f64);
        let arc = road + v * v / 2. / Self::CURVE;
        // 상행이 조금 굽어 호의 끝이 표와 몇 cm 다르므로, 끝의 3분의 1에서 표로 옮긴다.
        Some(mix(arc, x, crate::lines::smoothstep(Self::LONG * 0.67, Self::LONG, v)))
    }
}
/// `o`의 표에 적힌 옆 선로 가운데 `c`의 장면에 보이는 구간.
fn spurs(c: &Course, o: &Course) -> Vec<Road> {
    let rows = SPURS.iter().filter(|spur| spur.line == o.line.code);
    let stops = rows.filter_map(|spur| Some((spur, o.stations.iter().find(|s| s.stop.name == spur.station)?.d)));
    let draw = |(spur, stop): (&Spur, f64)| {
        let ends = [spur.points[0][0], spur.points[spur.points.len() - 1][0]].map(|t| stop + t);
        let blade = spur.joins.and_then(|line| Blade::find(c, o, line, spur, stop));
        let side = |u: f64| {
            let [x, bank] = spur.at(u - stop);
            let x = match &blade {
                Some(blade) => blade.offset(u, x)?,
                None => x,
            };
            Some([x, 0., bank])
        };
        trace(c, o, &grid(c), ends, reach(c, o), &side, &|_| true)
    };
    stops.flat_map(draw).collect()
}
/// `o`의 한 거리에서 선로의 좌우 거리와 높이, 축대의 폭.
type Side<'a> = &'a (dyn Fn(f64) -> Option<[f64; 3]> + Sync);
/// `x`만큼 옆인 선로가 `far`보다 가까운가. 한 노반의 두 선로 가운데 가까운 쪽에서 잰다. 하행에서만 재면, 상행의 옆
/// 45 m에 있는 선로가 빠진다(계양). 간격은 답을 바꿀 수 있는 곳에서만 묻는다.
fn in_reach(x: f64, far: f64, gap: impl FnOnce() -> f64) -> bool {
    let off = js::abs(x);
    if off < far || off >= far + ONE_BED {
        return off < far;
    }
    let gap = gap();
    js::abs(gap) < ONE_BED && js::min(off, js::abs(x - gap)) < far
}
/// `o`의 옆을 `side`만큼 떨어져 달리는 선로를 `c`의 거리로 옮긴다. `far`보다 먼 곳은 뺀다.
fn trace(c: &Course, o: &Course, grid: &Cells, [from, to]: [f64; 2], far: f64, side: Side, keep: &(dyn Fn(&Point) -> bool + Sync)) -> Vec<Road> {
    // 약 48도까지. 망우를 지나 굴로 드는 경춘선에서 경의중앙선은 어귀 앞에서 20도 넘게 벌어진다.
    let mangu = matches!((&*c.line.code, &*o.line.code), ("Kf" | "KfG", "Kc"));
    // 도봉산 남쪽의 7호선과 석계 북쪽의 망우선은 1호선에서 28~38 m 떨어진 데서 벌써 20도 넘게 꺾인다. 거기서 끊지
    // 않고 배경에 맡기는 거리까지 그린다.
    let one = |c: &Course| c.line.code.starts_with("K1");
    let bends = |c: &Course| matches!(&*c.line.code, "K7" | "KfG");
    // 계양의 동쪽에서 인천 1호선은 공항철도에서 44 m 떨어진 데서 20도 넘게 꺾인다. OSM으로 260 m에 22도다.
    let gyeyang = matches!((&*c.line.code, &*o.line.code), ("Ka", "Ke") | ("Ke", "Ka"));
    let wide = c.line.shared && (mangu || gyeyang || one(c) && bends(o) || bends(c) && one(o));
    let (least, jump) = if wide || crossing(c, o) || parting(c, &c.line.code, &o.line.code) { (0.67, 5.) } else { (ALONG, 2.) };
    let heading = |u: f64| {
        let at = |u: f64| side(u).filter(|_| crossing(c, o)).map(|[x, ..]| o.place(u, x, 0.));
        let (p, q) = (at(u - 1.)?, at(u + 1.)?);
        let run = js::hypot(&[q.x - p.x, q.z - p.z]);
        Some([(q.x - p.x) / run, (q.z - p.z) / run])
    };
    let probe = |u: f64| {
        let [x, y, bank] = side(u)?;
        let p = o.place(u, x, y);
        let d = foot(c, grid, p.x, p.z)?;
        let q = c.frame(d);
        let x = q.flat((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * c.layout_sign(d);
        // 비스듬히 넘어가는 두 선로의 간격이 벌어지는 곳에서는 옆 선로의 방향이 기준 선형과 다르다.
        let [dx, dz] = heading(u).unwrap_or([p.dx, p.dz]);
        let along = js::abs(dx * q.dx + dz * q.dz) > least;
        let point = [d, x, p.y - q.y, bank];
        (along && !c.tunnel(d) && in_reach(x, far, || gap_at(c, d)) && keep(&point)).then_some(point)
    };
    // 터널 어귀나 분기기에서 끝나는 자리를 표본 사이에서 찾는다.
    let edge = |mut seen: f64, mut gone: f64| {
        for _ in 0..9 {
            let mid = (seen + gone) / 2.;
            if probe(mid).is_some() { seen = mid } else { gone = mid }
        }
        probe(seen)
    };
    let (mut out, mut run): (Vec<Road>, Vec<Point>) = (vec![], vec![]);
    let mut before = None;
    let at: Vec<f64> = js::upto(from, to, STEP).collect();
    let points = crate::spread::map(at.len(), |i| probe(at[i]));
    for (u, point) in at.into_iter().zip(points) {
        // 같은 쪽으로 이어지는 점만 한 선로다.
        let joins = |p: &Point, q: &Point| js::abs(p[0] - q[0]) < 3. * STEP && js::abs(p[1] - q[1]) < jump;
        match (&point, before) {
            (None, Some(last)) => {
                run.extend(edge(last, u).filter(|p| run.last().is_some_and(|q| joins(p, q))));
                close(&mut run, &mut out);
            }
            (Some(_), None) if u > from => run.extend(edge(u, u - STEP)),
            _ => {}
        }
        if let (Some(p), Some(q)) = (&point, run.last())
            && !joins(p, q)
        {
            close(&mut run, &mut out);
        }
        run.extend(point);
        before = point.map(|_| u);
    }
    close(&mut run, &mut out);
    out
}
/// 용산의 북쪽에서 육교의 모형이 끝나고 두 노선이 저마다의 선로를 짓기 시작하는 곳.
pub const YONGSAN_FAN: f64 = -260.;
/// 다른 모형이 이미 그리는 선로. 용산 북쪽의 육교(yongsan_flyover.rs)와 1호선의 용산
/// 구내(han.rs)는 경의중앙선의 선로를 1호선의 장면에 그리고, 왕십리 구내(gyeongwon_yard.rs)는 수인분당선의 선로를 경의중앙선의 장면에 그린다.
fn drawn(c: &Course, o: &Course, d: f64) -> bool {
    let (code, other) = (&*c.line.code, &*o.line.code);
    // 서울 급행은 남영의 북쪽에서 1호선을 떠나 서울역(지상)으로 오른다. 거기서만 굴로 내려가는 1호선이 옆에 있고,
    // 나머지는 줄기가 그린다.
    if (code, other) == ("K1S", "K1") {
        let beyond = |s: &Platform| (-1500. ..-PORTAL).contains(&((d - s.d) * c.dir));
        return !c.stations.iter().find(|s| s.stop.name == "남영").is_some_and(beyond);
    }
    let (name, [from, to]) = match (code, other) {
        (k1, "Kc") if k1.starts_with("K1") => ("용산", [-1008., YONGSAN_FAN]),
        ("Kc", "K1") => ("용산", [-1008., YONGSAN_FAN]),
        ("Kc", "Kd") if !apart(c, "Kc", "Kd", "왕십리") => ("왕십리", [-620., 286.]),
        // 구로 남쪽의 갈림(guro_junction.rs).
        ("K1" | "K1S" | "K1D", "K1G") | ("K1G", "K1S") => ("구로", [-1700., 1100.]),
        _ => return false,
    };
    c.stations.iter().find(|s| s.stop.name == name).is_some_and(|s| (from..to).contains(&((d - s.d) * c.dir)))
}
/// `c`의 선로에서 이만큼 안이면 같은 선로로 본다. 1호선 옆에서 광명셔틀이 비스듬히 갈라질 때, 새 선로가
/// 시작되기 전까지 열차가 옛 레일에서 벗어나는 거리이기도 하다. 경춘선과 수인분당선의 상행은 경의중앙선을 비스듬히
/// 떠나거나 엇갈린다.
fn same_road(c: &Course) -> f64 {
    if matches!(&*c.line.code, "K1" | "K1S" | "K1D" | "Kf" | "Kd") { 0.03 } else { SAME }
}
fn own(c: &Course, d: f64, x: f64, up: f64) -> bool {
    let (gap, siding) = (gap_at(c, d), siding_at(c, d));
    let same = |road: f64, level: f64| js::abs(x - road) < same_road(c) && js::abs(up - level) < 1.;
    // 줄기를 떠난 가지의 대피선 자리는 40 m에 걸쳐 0으로 돌아가는 셈일 뿐, 거기에 그리는 레일은 없다.
    let left = leaves_gyeongbu(c).is_some_and(|at| d > at);
    same(0., 0.) || same(gap, c.beside(d)) || !left && (same(siding, 0.) || same(far_siding_at(c, d), 0.))
}
fn close(run: &mut Vec<Point>, out: &mut Vec<Road>) {
    let mut points = std::mem::take(run);
    points.sort_by(|a, b| a[0].total_cmp(&b[0]));
    // 끝은 남기고 겹친 점을 뺀다.
    if points.len() > 1 && points[1][0] - points[0][0] < 0.5 {
        points.remove(1);
    }
    let end = points.pop();
    points.dedup_by(|b, a| b[0] - a[0] < 0.5);
    if let Some(end) = end {
        points.retain(|p| end[0] - p[0] >= 0.5);
        points.push(end);
    }
    if points.len() > 5 {
        out.push(Road(points, None, false));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::{Database, departure_of};
    /// 언제나 스물다섯 칸을 모두 둘러보던 `foot`.
    fn plain_foot(c: &Course, grid: &Cells, x: f64, z: f64) -> Option<f64> {
        let (u, v) = cell(x, z);
        let near = (u - 2..=u + 2).flat_map(|i| (v - 2..=v + 2).map(move |j| (i, j))).filter_map(|k| grid.at.get(&k)).flatten();
        let (_, p) = nearest(near, |p| [p[1] - x, p[2] - z])?;
        let d = settle(c, p[0], x, z);
        (-LEAD..=c.length + LEAD).contains(&d).then_some(d)
    }
    /// 모든 자리에서 가까운 점과 간격까지 셈한 뒤에 가리던 `Pair::at`.
    fn plain_at(two: &Pair, u: f64) -> Option<(f64, f64)> {
        let (p, q) = (two.p, two.q);
        let f = p.frame(u);
        let d = plain_foot(q, &two.grid, f.x, f.z)?;
        let g = q.frame(d);
        let x = f.flat((g.z - f.z) * f.dx - (g.x - f.x) * f.dz) * p.layout_sign(u);
        let own = [0., gap_at(p, u)];
        let same = f.dx * g.dx + f.dz * g.dz;
        let theirs = [x, x + gap_at(q, d) * same.signum()];
        let clear = two.over && js::abs(f.y - g.y) > 5. || own.iter().all(|a| theirs.iter().all(|b| js::abs(a - b) > 3.5));
        let along = js::abs(same) > two.least() && two.hub.is_none_or(|s| (YONGSAN_FAN..900.).contains(&((u - s) * p.dir)));
        let ground = !p.tunnel(u) && !q.tunnel(d);
        (along && ground && clear && js::abs(x) < two.far && !shares(q, d) && !shares(p, u)).then_some((d, same.signum()))
    }
    /// 싼 것부터 가려도, 모두 셈한 뒤에 가린 것과 비트까지 같다.
    #[test]
    fn early_answers_are_those_of_the_whole_sum() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let bits = |v: Option<(f64, f64)>| v.map(|(d, way)| [d.to_bits(), way.to_bits()]);
        // 나란한 자리, 용산만 보는 쌍에서 나란한 자리, 가까운 점이 있는 자리와 없는 자리.
        let mut seen = [0; 4];
        for key in ["K1", "Kc", "K1S", "K4"] {
            let c = db.trunk(key)[0].clone();
            for o in c.track.others.iter().flat_map(|others| others.courses()) {
                for (p, q) in [(&*c, &**o), (&**o, &*c)] {
                    let two = Pair::new(p, q, together(&c, &p.line.code, &q.line.code));
                    for u in js::upto(0., p.length, 10.) {
                        let found = two.at(u);
                        assert_eq!(bits(found), bits(plain_at(&two, u)), "{} {} {u}", p.line.code, q.line.code);
                        seen[0] += usize::from(found.is_some());
                        seen[1] += usize::from(found.is_some() && two.hub.is_some());
                    }
                }
            }
            // 선로에서 옆으로 벗어나며, 둘러보는 칸의 끝을 지난다.
            let grid = grid(&c);
            for u in js::upto(0., c.length, 70.) {
                let f = c.frame(u);
                for k in -14..=14 {
                    let by = f64::from(k) * 31.;
                    let (x, z) = (f.x - f.dz * by, f.z + f.dx * by);
                    let found = foot(&c, &grid, x, z);
                    assert_eq!(found.map(f64::to_bits), plain_foot(&c, &grid, x, z).map(f64::to_bits), "{key} {u} {by}");
                    seen[if found.is_some() { 2 } else { 3 }] += 1;
                }
            }
        }
        assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
    }
    /// 어느 쌍에서나 열여섯 선로를 모두 훑던 `beside`.
    fn plain_beside(c: &Course, o: &Course, before: &[Road]) -> Vec<Road> {
        use crate::seoul::trunk::trunk_roads;
        let ground = |u: f64| !o.tunnel(u);
        let laid = |u: f64, k: usize| {
            let there = trunk_roads(o, u).filter(|(trunk, ..)| trunk.line.code == c.line.code);
            there.is_some_and(|(trunk, at, roads)| has_axis(trunk, at, roads[k], same_road(c)))
        };
        let laid = |u: f64, k: usize| laid(u, k) && (!matches!(&*c.line.code, "Kc" | "K4") || laid(u - 3., k) && laid(u + 3., k));
        let down = |u: f64| (ground(u) && !laid(u, 0)).then_some([0., 0., 0.]);
        let up = |u: f64| (ground(u) && !laid(u, 1)).then(|| [gap_at(o, u) * o.layout_sign(u), o.beside(u), 0.]);
        type At = fn(&Course, f64) -> f64;
        let refuge = |u: f64, road: At, main: At, end: fn(&Course, &Platform, f64) -> f64| {
            let s = o.nearest(u);
            if s.siding.is_none() || !loops_apart(o, &s.stop.name) || !ground(u) || !(u > end(o, s, -1.) && u < end(o, s, 1.)) {
                return None;
            }
            let road = road(o, u);
            (js::abs(road - main(o, u)) > SAME).then(|| [road * o.layout_sign(u), 0., 0.])
        };
        let near = |u: f64| refuge(u, siding_at, |_, _| 0., turnout_end);
        let far = |u: f64| if lone_road(o.nearest(u)).is_some() { None } else { refuge(u, far_siding_at, gap_at, far_turnout_end) };
        let grid = grid(c);
        let known = |[d, x, up, _]: &Point| {
            let same = |r: &Road| {
                let [a, z] = r.ends();
                (a..=z).contains(d) && js::abs(r.at(*d, 1) - x) < SAME && js::abs(r.at(*d, 2) - up) < 1.
            };
            before.iter().any(same)
        };
        let keep = |p: &Point| !drawn(c, o, p[0]) && !own(c, p[0], p[1], p[2]) && !known(p);
        let yard = |k: usize| move |u: f64| yard_road(o, u, k).filter(|_| c.line.code == "Kc").map(|x| [x * o.layout_sign(u), 0., 0.]);
        let yards: [_; YARD_ROADS] = std::array::from_fn(yard);
        let main = |k: usize| move |u: f64| gyeongbu_mains(o, u).filter(|_| c.line.code == "K4").map(|m| [m[k] * o.layout_sign(u), 0., 0.]);
        let mains = [main(0), main(1)];
        let sides = [&down as Side, &up, &near, &far, &mains[0], &mains[1]];
        let all = sides.into_iter().map(|side| (side, reach(c, o))).chain(yards.iter().map(|y| (y as Side, YARD_REACH)));
        let mut out: Vec<Road> = all.flat_map(|(side, far)| trace(c, o, &grid, [-LEAD, o.length + LEAD], far, side, &keep)).collect();
        // 가지가 줄기를 떠난 뒤의 본선과 건넘선은 `beside`에서도 가려 묻는 것이 아니라 그대로 더한다.
        if let Some((left, at)) = leaves_gyeongbu(c).filter(|_| o.line.code == "K1S").zip(at_byeongjeom(o)) {
            for k in [0, 1] {
                let main = |u: f64| passing_mains(o, u).map(|m| [m[k] * o.layout_sign(u), 0., 0.]);
                out.extend(trace(c, o, &grid, [at, at + PARTED + 800.], reach(c, o), &main, &|p| p[0] > left));
            }
            for i in 0..crossovers(o, at).len() {
                let cross = |u: f64| crossovers(o, u)[i].map(|x| [x * o.layout_sign(u), 0., 0.]);
                let roads = trace(c, o, &grid, [at, at + PARTED], reach(c, o), &cross, &|p| p[0] > left);
                out.extend(roads.into_iter().map(|road| Road(road.0, None, true)));
            }
        }
        out.iter_mut().for_each(|road| doubled(c, &mut road.0));
        out.retain(|road| road.0.len() > 1);
        if crossing(c, o) {
            for p in out.iter_mut().flat_map(|road| &mut road.0).filter(|p| p[2] > 0.6) {
                p[3] = SHOULDER;
            }
        }
        out
    }
    /// 없는 선로를 훑지 않아도, 모두 훑은 것과 수와 차례와 비트까지 같다.
    #[test]
    fn roads_beside_are_those_of_every_side() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let bits = |roads: &[Road]| roads.iter().map(|r| r.0.iter().map(|p| p.map(f64::to_bits)).collect::<Vec<_>>()).collect::<Vec<_>>();
        // 이어진 선로와, 구내, 본선, 대피선이 있는 쌍.
        let mut seen = [0; 4];
        for key in ["K1", "K1S", "K1D", "K1G", "K2", "K2D", "K4", "K7", "Ka", "Kc", "KcS", "Kd", "Ke", "Kf", "KfG", "Ki"] {
            let c = db.trunk(key)[0].clone();
            let mut out = spurs(&c, &c);
            for o in c.track.others.iter().flat_map(|others| others.courses()).filter(|o| o.line.shared) {
                let found = beside(&c, o, &out);
                assert!(bits(&found) == bits(&plain_beside(&c, o, &out)), "{key} {}", o.line.code);
                let any = |has: &dyn Fn(f64) -> bool| usize::from(js::upto(0., o.length, 50.).any(has));
                seen[0] += found.len();
                seen[1] += any(&|u| key == "Kc" && yard_road(o, u, 0).is_some());
                seen[2] += any(&|u| key == "K4" && gyeongbu_mains(o, u).is_some());
                seen[3] += usize::from(o.stations.iter().any(|s| s.siding.is_some() && loops_apart(o, &s.stop.name)));
                out.extend(found);
                out.extend(spurs(&c, o));
            }
        }
        assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
    }
    /// 간격을 묻지 않고 답한 곳에서도 물은 것과 같다.
    #[test]
    fn the_reach_is_that_of_the_nearer_road() {
        let plain = |x: f64, far: f64, gap: f64| {
            let off = if js::abs(gap) < ONE_BED { js::min(js::abs(x), js::abs(x - gap)) } else { js::abs(x) };
            off < far
        };
        for far in [REACH, YARD_REACH, 90., 100., 130.] {
            let edges = [far, far + ONE_BED].into_iter().flat_map(|v| [v, f64::from_bits(v.to_bits() - 1), f64::from_bits(v.to_bits() + 1)]);
            for x in js::through(0., 150., 0.37).chain(edges).flat_map(|x| [x, -x]).chain([f64::NAN]) {
                for gap in js::through(-7., 7., 0.31).chain([0., -6., 6., f64::from_bits(6f64.to_bits() - 1), 40., f64::NAN]) {
                    assert_eq!(in_reach(x, far, || gap), plain(x, far, gap), "{x} {far} {gap}");
                }
            }
        }
    }
    /// 노선 자료를 버린 뒤에 물어도, 능곡의 경의중앙선 옆에는 서해선의 본선 둘과 대피선
    /// 둘이 있다. OSM에서 경의중앙선 하행부터 4.7, 16.3, 20.6, 31.0 m다(1184994232,
    /// 896567006, 896567005, 623896874).
    #[test]
    fn the_roads_outlive_the_network() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure_of(&db, "Kc");
        let c = Course::new(&plan.line, 1., &tracks);
        drop(db);
        let d = c.stations.iter().find(|s| s.stop.name == "능곡").unwrap().d;
        let mut near = other_roads(&c).filter(|(_, [a, z])| *a < d && d < *z).map(|(i, _)| axis(&c, i, d)).collect::<Vec<_>>();
        let osm = [4.7, 16.3, 20.6, 31.];
        near.sort_by(f64::total_cmp);
        assert_eq!(near.len(), osm.len(), "{near:?}");
        // 대피선의 간격은 두 방향의 평균이라 0.6 m까지 벗어난다.
        assert!(near.iter().zip(osm).all(|(x, y)| (x - y).abs() < 0.8), "{near:?}");
    }
    /// 계양 동쪽에서 인천 1호선 상행의 옆 45 m 안에 있는 공항철도의 두 선로를, 두 방향의 장면이 모두 그린다.
    /// 상행 선로는 인천 1호선 하행에서는 46 m 밖이다.
    #[test]
    fn both_airport_roads_are_laid_beside_gyeyang() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let ([down, up], [ke, _]) = (db.trunk("Ka"), db.trunk("Ke"));
        let st = ke.stations.iter().find(|s| s.stop.name == "계양").unwrap();
        let mut seen = 0;
        for t in (150..300).map(f64::from) {
            for road in [0., gap_at(&ke, st.d - ke.dir * t)] {
                let at = st.d - ke.dir * t;
                let p = ke.place(at, road * ke.layout_sign(at), 0.);
                let off = |c: &Course| {
                    let d = settle(c, c.stations.iter().find(|s| s.stop.name == "계양").unwrap().d, p.x, p.z);
                    let q = c.frame(d);
                    (d, q.flat((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * c.layout_sign(d))
                };
                if js::abs(off(&up).1) > 45. || up.tunnel(off(&up).0) {
                    continue;
                }
                for c in [&down, &up] {
                    let (d, x) = off(c);
                    let near = other_roads(c).filter(|(_, [a, z])| (*a..=*z).contains(&d)).map(|(i, _)| js::abs(axis(c, i, d) - x)).fold(f64::INFINITY, js::min);
                    assert!(near < 0.05, "{} 계양에서 {t} m: 선로 {road:.2}까지 {near:.2} m", c.dir);
                    seen += 1;
                }
            }
        }
        assert!(seen > 300, "{seen}");
    }
    /// 경춘선의 장면은 상봉 간선 승강장 옆에서 높이를 경의중앙선의 레일에서 잰다. 그 레일은 높이만 주고 지도의 선로나 건물을
    /// 가리지 않는다.
    #[test]
    fn the_yard_beside_sangbong_is_levelled_by_the_jungang_line() {
        use crate::scene::clearance::Clearance;
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for key in ["Kf", "KfG"] {
            let (plan, tracks) = departure_of(&db, key);
            let c = Course::new(&plan.line, 1., &tracks);
            let envelope = Clearance::new(&c);
            let (o, _) = rails_beside_mangu(&c).expect("경의중앙선");
            let stop = o.stations.iter().find(|s| s.stop.name == "상봉").unwrap().d;
            // 간선 승강장의 두 끝.
            for t in js::through(171., 525., 6.) {
                let p = o.frame(stop + t);
                let near = envelope.adjacent(p.x, p.z);
                assert!(near.distance < 2. && js::abs(near.height - p.y) < 0.1, "{key} {t} m: {near:?}, 레일 {:.2}", p.y);
                assert!(!envelope.on_track(p.x, p.z, 2.), "{key} {t} m: 달리는 선로로 셈");
                assert_eq!(envelope.floor(p.x, p.z, 1., 1., 0.), f64::NEG_INFINITY, "{key} {t} m: 여유로 셈");
            }
        }
    }
}
