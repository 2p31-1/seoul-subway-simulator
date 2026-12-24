//! 옆을 나란히 달리는 다른 계통의 선로. 그 계통의 기준 선형에서 자리와 높이를 읽으므로
//! 어느 계통의 열차에서 보아도 같은 곳에 있다. 기준 선형으로 옮긴 계통에만 있다.
use crate::course::Course;
use crate::js;
use crate::lines::mix;
use crate::scene::way::{far_siding_at, gap_at, siding_at};
use std::collections::HashMap;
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
/// 경의중앙선과 경춘선은 상봉과 망우 사이에서 92 m까지 벌어졌다가 다시 나란해진다.
/// 경춘선이 3 m 높아 배경의 선로와는 이어지지 않으므로 끝까지 그린다.
fn reach(c: &Course, o: &Course) -> f64 {
    let pair = |a: &Course, b: &Course| a.line.code == "Kc" && b.line.code.starts_with("Kf");
    if pair(c, o) || pair(o, c) { 100. } else { REACH }
}
/// 자기 선로로 보는 거리.
const SAME: f64 = 0.3;
/// 기준 선형의 거리, 배치 좌표의 좌우 거리, 레일 높이의 차.
type Point = [f64; 3];
/// 끊기지 않고 이어진 한 선로.
pub struct Road(Vec<Point>);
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
    let lines = || others.courses().iter().filter(|o| c.line.code != "Kc" || o.line.code != "K1");
    &c.memo.peek(|| Roads(lines().flat_map(|o| beside(c, o)).collect())).0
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
    let flip = c.track.lane.is_some();
    of(home(c)).iter().enumerate().map(move |(i, road)| {
        let [a, z] = road.ends();
        (i, if flip { [c.length - z, c.length - a] } else { [a, z] })
    })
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

const CELL: f64 = 60.;
fn cell(x: f64, z: f64) -> (i32, i32) {
    ((x / CELL).floor() as i32, (z / CELL).floor() as i32)
}
fn grid(c: &Course) -> HashMap<(i32, i32), Vec<f64>> {
    let mut out: HashMap<_, Vec<f64>> = HashMap::new();
    for d in js::upto(0., c.length, 20.) {
        let p = c.frame(d);
        out.entry(cell(p.x, p.z)).or_default().push(d);
    }
    out
}
/// `x`, `z`에서 가장 가까운 거리.
fn foot(c: &Course, grid: &HashMap<(i32, i32), Vec<f64>>, x: f64, z: f64) -> Option<f64> {
    let (u, v) = cell(x, z);
    let near = (u - 2..=u + 2).flat_map(|i| (v - 2..=v + 2).map(move |j| (i, j))).filter_map(|k| grid.get(&k)).flatten();
    let far = |d: f64| {
        let p = c.frame(d);
        js::hypot(&[p.x - x, p.z - z])
    };
    let mut d = near.copied().min_by(|a, b| far(*a).total_cmp(&far(*b)))?;
    for _ in 0..8 {
        let p = c.frame(d);
        let along = (x - p.x) * p.dx + (z - p.z) * p.dz;
        d += along;
        if js::abs(along) < 0.001 {
            break;
        }
    }
    (0. ..=c.length).contains(&d).then_some(d)
}
/// `o`의 두 선로 가운데 `c` 옆을 땅 위로 나란히 달리는 구간. `c`가 이미 그리는 선로는 뺀다.
fn beside(c: &Course, o: &Course) -> Vec<Road> {
    let (grid, far) = (grid(c), reach(c, o));
    let mut out = vec![];
    for back in [false, true] {
        let mut run: Vec<Point> = vec![];
        for u in js::upto(0., o.length, STEP) {
            let point = (!o.tunnel(u)).then(|| {
                let (x, y) = if back { (gap_at(o, u) * o.layout_sign(u), o.beside(u)) } else { (0., 0.) };
                let p = o.place(u, x, y);
                let d = foot(c, &grid, p.x, p.z)?;
                let q = c.frame(d);
                let x = ((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * c.layout_sign(d);
                let up = p.y - q.y;
                let along = js::abs(p.dx * q.dx + p.dz * q.dz) > 0.966;
                (along && !drawn(c, o, d) && !c.tunnel(d) && js::abs(x) < far && !own(c, d, x, up)).then_some([d, x, up])
            });
            let next = point.flatten();
            // 같은 쪽으로 이어지는 점만 한 선로다.
            let joins = |p: &Point| run.last().is_none_or(|q| js::abs(p[0] - q[0]) < 3. * STEP && js::abs(p[1] - q[1]) < 2.);
            if !next.as_ref().is_some_and(joins) {
                close(&mut run, &mut out);
            }
            run.extend(next);
        }
        close(&mut run, &mut out);
    }
    out
}
/// 다른 모형이 이미 그리는 선로. 용산 북쪽의 육교(yongsan_flyover.rs)와 1호선의 용산
/// 구내(han.rs)는 경의중앙선의 선로를 1호선의 장면에 그리고, 왕십리 구내(gyeongwon_yard.rs)는 수인분당선의 선로를 경의중앙선의 장면에 그린다.
fn drawn(c: &Course, o: &Course, d: f64) -> bool {
    let (code, other) = (&*c.line.code, &*o.line.code);
    let (name, [from, to]) = match (code, other) {
        (k1, "Kc") if k1.starts_with("K1") => ("용산", [-1008., 200.]),
        ("Kc", "Kd") => ("왕십리", [-620., 286.]),
        _ => return false,
    };
    c.stations.iter().find(|s| s.stop.name == name).is_some_and(|s| (from..to).contains(&((d - s.d) * c.dir)))
}
fn own(c: &Course, d: f64, x: f64, up: f64) -> bool {
    let (gap, siding) = (gap_at(c, d), siding_at(c, d));
    let same = |road: f64, level: f64| js::abs(x - road) < SAME && js::abs(up - level) < 1.;
    same(0., 0.) || same(gap, c.beside(d)) || same(siding, 0.) || same(far_siding_at(c, d), 0.)
}
fn close(run: &mut Vec<Point>, out: &mut Vec<Road>) {
    let mut points = std::mem::take(run);
    points.sort_by(|a, b| a[0].total_cmp(&b[0]));
    points.dedup_by(|b, a| b[0] - a[0] < 0.5);
    if points.len() > 5 {
        out.push(Road(points));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::{Database, departure_of};
    /// 노선 자료를 버린 뒤에 물어도, 능곡의 경의중앙선 옆에는 서해선의 두 선로가 있다.
    #[test]
    fn the_roads_outlive_the_network() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure_of(&db, "Kc");
        let c = Course::new(&plan.line, 1., &tracks);
        drop(db);
        let d = c.stations.iter().find(|s| s.stop.name == "능곡").unwrap().d;
        let near = other_roads(&c).filter(|(_, [a, z])| *a < d && d < *z).map(|(i, _)| axis(&c, i, d)).collect::<Vec<_>>();
        assert_eq!(near.len(), 2, "{near:?}");
        assert!(near.iter().all(|x| *x > 10. && *x < gap_at(&c, d) - 10.), "{near:?}");
    }
}
