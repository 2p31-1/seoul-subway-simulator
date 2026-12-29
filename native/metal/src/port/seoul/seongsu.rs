//! src/seoul/seongsu.ts
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::{mix, smoothstep, Dir, Stop};
use crate::scene::way::gap_at;
use std::sync::{Arc, OnceLock};

// West from the station centre. The two branch stop_position nodes are
// at opposite ends of the station, NOT opposite one another.
pub const MARKER: f64 = 99.;
pub const ISLAND_PITCH: f64 = 8.4;
const BASE: f64 = 3.86;
/// 지선의 정차점이 역 가운데에서 서쪽으로 얼마나 떨어져 있는가. 지도의 정차점은 앞 운전실의 자리라
/// 두 방향이 역의 두 끝에 있다. 한 지도에서는 network.rs의 `TERMINAL_CENTRES`가 가운데로 옮긴다(추정).
fn marker(c: &Course) -> f64 {
    if c.line.shared {
        0.
    } else if c.dir < 0. {
        -MARKER
    } else {
        MARKER
    }
}
/// The stop on the map of the trains down the branch, at the west end of the station, for those of
/// either direction that stop at `d`.
pub fn branch_stop(c: &Course, d: f64) -> f64 {
    d - c.dir * (marker(c) - MARKER)
}
pub fn west(c: &Course, station: f64, d: f64) -> f64 {
    if c.line.code == "K2S" {
        return (d - station) * c.dir + marker(c);
    }
    (station - d) * c.dir
}

// https://m.blog.naver.com/ianhan/120116566741 (west-facing platform)
// https://www.redaily.co.kr/news/articleView.html?idxno=2599
// Estimated, not surveyed: the central pair crests above the south
// branch road. Keep the north road beside it, not crossing the mains.
/// `stops` are the distances of the stops, `labels` their stations in the same order.
/// 한 지도(`shared`)에서는 정차점이 역 가운데이므로, 두 방향의 지선이 같은 자리에서 내려간다.
pub fn seongsu_profile(profile: &mut Vec<[f64; 3]>, stops: &[f64], labels: &[Stop], dir: Dir, branch: bool, shared: bool) {
    for i in 0..labels.len() {
        if labels[i].code != "211" {
            continue;
        }
        let d = stops[i];
        if branch {
            // 지선은 서쪽으로 나간다.
            let west = if shared { 0. } else { MARKER };
            let centre = d - west;
            profile.iter_mut().find(|p| p[0] == d).expect("no level at 211")[2] = 149. - dir * west;
            // 본선(30.7 m)의 상판 밑에 전차선이 들고, 그 아래로 성수일로의 차가 지나는 높이. 잰 값이 아니라 추정이다.
            profile.push([centre + dir * 454., 22.9, 24.]);
        } else if neighbour(labels, i, -dir).is_some_and(|s| s.code == "210") {
            profile.push([d - dir * 448., 30.7, 24.]);
        }
    }
    profile.sort_by(|a, b| a[0].partial_cmp(&b[0]).unwrap());
}
/// `list[i + step]`, if there is one.
fn neighbour<T>(list: &[T], i: usize, step: Dir) -> Option<&T> {
    list.get(i.checked_add_signed(step as isize)?)
}

type Build = Box<dyn Fn() -> [Arc<Course>; 4] + Send + Sync>;
/// The eastbound and westbound main line and the northern and southern
/// branch, for the tracks of those four (`Track::seongsu`). Only a scenery
/// cell containing the junction needs the other routes, so they are built
/// on first use and shared by every track of one database.
pub struct Roads {
    build: Build,
    courses: OnceLock<[Arc<Course>; 4]>,
}
impl Roads {
    /// `registerSeongsu`. `build` makes K2 and K2S, each in directions 1 and -1.
    pub fn new(build: impl Fn() -> [Arc<Course>; 4] + Send + Sync + 'static) -> Arc<Self> {
        Arc::new(Self { build: Box::new(build), courses: OnceLock::new() })
    }
    pub(crate) fn courses(&self) -> &[Arc<Course>; 4] {
        self.courses.get_or_init(&self.build)
    }
}
impl std::fmt::Debug for Roads {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("Roads")
    }
}

// A row runs south to north at the station: south branch, eastbound
// main, westbound main, north branch. Distances along each path diverge
// on the turn. Each independently sampled road carries its own cant.
/// x, y, z and roll.
pub type RoadPoint = [f64; 4];
pub type Row = [RoadPoint; 4];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub start: f64,
    pub end: f64,
    pub sign: f64,
    pub centre: f64,
    pub branch: bool,
}
/// The four roads west of Seongsu, or the yard east of it when `yard` is set.
#[derive(Clone, Debug, PartialEq)]
pub struct Junction {
    pub start: f64,
    pub end: f64,
    pub sign: f64,
    pub branch: bool,
    pub rows: Vec<Row>,
    pub yard: Option<Yard>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Yard {
    pub links: Vec<Link>,
    /// The row at which the outer roads end.
    pub buffers: usize,
}
/// One road of a scissors crossover, from row `i` on.
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub i: usize,
    pub path: Vec<RoadPoint>,
}

fn seongsu(c: &Course, branch: bool, step: Dir, next: &str) -> Platform {
    let beside = |s: &Platform| neighbour(&c.stations, s.index, step).is_some_and(|s| s.stop.code == next);
    c.stations.iter().find(|s| s.stop.code == "211" && (branch || beside(s))).expect("no Seongsu on this course").clone()
}
fn own_road(branch: bool, dir: Dir) -> usize {
    match (branch, dir == 1.) {
        (true, true) => 3,
        (true, false) => 0,
        (false, true) => 1,
        (false, false) => 2,
    }
}
fn origin(c: &Course) -> f64 {
    c.stations.iter().find(|s| s.stop.code == "211").expect("no Seongsu on this course").d
}

pub fn seongsu_bounds(c: &Course) -> Option<Bounds> {
    c.track.seongsu.as_ref()?;
    let branch = c.line.code == "K2S";
    let s = seongsu(c, branch, -c.dir, "210");
    let sign = if branch { c.dir } else { -c.dir };
    let centre = s.d - west(c, s.d, s.d) * sign;
    let mut start = 5. * js::round((centre + sign * 145.) / 5.);
    // 한 지도의 상행은 하행과 같은 자리에서 시작한다. 저마다 5 m에 맞추면 교각이 몇 미터 어긋난다.
    if let Some(lane) = c.track.lane.as_ref().filter(|_| !crate::material::WEB_LOOK) {
        let home = seongsu_bounds(&lane.course).map(|b| lane.reference(b.start));
        start = home.filter(|d| js::abs(d - start) < 10.).unwrap_or(start);
    }
    let end = start + sign * 530.;
    Some(Bounds { start, end, sign, centre, branch })
}
/// 성수 승강장의 서쪽 끝과 갈림 구조 사이의 고가. 갈림 구조의 교각은 네 선로의 바로 밑에 30 m마다 서므로, 여기에도
/// 같은 줄을 하나 더 세운다. 자리는 추정이다.
pub struct WestBay {
    /// 다른 교각을 세우지 않는 구간.
    pub span: [f64; 2],
    /// 교각 줄의 거리.
    pub row: f64,
    /// 네 선로가 제 선로에서 옆으로 떨어진 거리. 작은 것부터 적는다.
    pub roads: [f64; 4],
}
pub fn west_bay(c: &Course) -> Option<WestBay> {
    /// 갈림 구조의 교각 사이와 같다.
    const PITCH: f64 = 30.;
    let Bounds { start, sign, centre, branch, .. } = seongsu_bounds(c)?;
    let half = c.stations.iter().find(|s| s.stop.code == "211").map_or(0., |s| s.half);
    let platform = centre + sign * js::max(half, 100.);
    let own = own_road(branch, c.dir);
    let axes = [-ISLAND_PITCH, 0., BASE, BASE + ISLAND_PITCH];
    let row = start - sign * PITCH;
    let mut roads = axes.map(|x| (axes[own] - x) * if own < 2 { 1. } else { -1. } * c.layout_sign(row));
    roads.sort_by(f64::total_cmp);
    Some(WestBay { span: [js::min(platform, start), js::max(platform, start)], row, roads })
}
pub fn seongsu_rows(c: &Course) -> Option<Junction> {
    let Bounds { start, end, sign, centre, branch } = seongsu_bounds(c)?;
    let [east, westbound, north, south] = c.track.seongsu.as_ref()?.courses();
    let roads = [south, east, westbound, north];
    let own = own_road(branch, c.dir);
    let axes = [-ISLAND_PITCH, 0., BASE, BASE + ISLAND_PITCH];
    let origins = roads.map(|r| origin(r) - if r.line.code == "K2S" { r.dir * marker(r) } else { 0. });
    // 한 지도에서는 네 선로가 처음부터 제자리에 있다. 고른 간격에서 옮겨 가면 그만큼 어긋난다.
    let exact = c.line.shared && roads.iter().all(|r| r.line.shared);
    let rows = (0..107)
        .map(|i| {
            let i = i as f64;
            let d = start + sign * i * 5.;
            let w = (d - centre) * sign;
            // 이 칸의 끝에서 이어지는 선로는 `gap_at`의 간격으로 놓인다.
            let far = c.place(d, if exact { gap_at(c, d) * c.layout_sign(d) } else { -BASE }, 0.);
            std::array::from_fn(|k| {
                let r = roads[k];
                let main = k == 1 || k == 2;
                let forward = (if main { -1. } else { 1. }) * r.dir;
                let local = c.place(d, (axes[own] - axes[k]) * if own < 2 { 1. } else { -1. }, 0.);
                if k == own {
                    return [local.x, local.y, local.z, local.roll * sign];
                }
                // Continue the non-player line past the junction and out of the
                // local scene, rather than cutting it off just beyond the bridge.
                let passive = main == branch;
                let run = w + if passive { js::max(0., i - 85.) * if main { 1. } else { 9. } } else { 0. };
                let p = r.frame(origins[k] + forward * run);
                let t = if exact { 1. } else { smoothstep(0., 12., i) };
                let u = if passive { 0. } else { smoothstep(88., 106., i) };
                [
                    mix(mix(local.x, p.x, t), far.x, u),
                    mix(mix(local.y, p.y, t), far.y, u),
                    mix(mix(local.z, p.z, t), far.z, u),
                    mix(mix(local.roll * sign, p.roll * forward, t), far.roll * sign, u),
                ]
            })
        })
        .collect();
    Some(Junction { start, end, sign, branch, rows, yard: None })
}

/// 성수지선 옆을 지나는 본선 하행과, 지선의 `a`에서 `z`까지에 나란한 본선의 거리. 갈림 구조의 칸은 두 노선에서 번호가 같다.
pub fn main_beside(c: &Course, a: f64, z: f64) -> Option<(Arc<Course>, [f64; 2])> {
    let own = seongsu_bounds(c).filter(|own| own.branch)?;
    let main = c.track.seongsu.as_ref()?.courses()[0].clone();
    let there = seongsu_bounds(&main)?;
    let along = |d: f64| there.start + there.sign * (d - own.start) * own.sign;
    let [p, q] = [along(a), along(z)];
    let [lo, hi] = [js::max(js::min(p, q), js::min(there.start, there.end)), js::min(js::max(p, q), js::max(there.start, there.end))];
    (hi > lo).then_some((main, [lo, hi]))
}

struct West(Arc<Junction>);
pub fn seongsu_cell(c: &Course, a: f64, z: f64) -> Option<Arc<Junction>> {
    let Bounds { start, end, .. } = seongsu_bounds(c)?;
    if z <= js::min(start, end) || a >= js::max(start, end) {
        return None;
    }
    Some(c.memo.get(|| West(Arc::new(seongsu_rows(c).unwrap()))).0.clone())
}

// East of 211 the four roads share a deck. Projected OSM nodes in metres
// along the station tangent; see docs/seongsu-track-layout.md. Track order
// is the same as on the west side. The middle pair is not a depot lead.
const SCISSORS: [([f64; 3], [usize; 2]); 3] = [
    ([119., 147., 174.], [1, 2]), // 625534092/093
    ([200., 228., 257.], [0, 1]), // 625534088/089
    ([200., 228., 257.], [2, 3]), // 625534090/091
];
/// 건대입구에서 성수로 드는 본선의 열차가 처음 만나는 건넘선의 끝. 역에서 동쪽으로 잰 거리다.
pub fn east_entry(c: &Course) -> Option<f64> {
    (c.line.code == "K2" && c.track.seongsu.is_some()).then(|| SCISSORS.iter().fold(0., |far, (at, _)| js::max(far, at[2])))
}
pub fn east_yard(c: &Course) -> Option<Junction> {
    let sources = c.track.seongsu.as_ref()?;
    let branch = c.line.code == "K2S";
    let sign = if branch { -c.dir } else { c.dir };
    let s = seongsu(c, branch, c.dir, "212");
    let centre = s.d + sign * west(c, s.d, s.d);
    // The measured road of a shuttle that stops at the west marker ends there, and on the
    // shared map that of every shuttle in the middle of the station.
    // Replace its extrapolated tail from the end of the train nearer the yard.
    let tail = branch && (c.line.shared || marker(c) > 0.);
    let start = 5. * js::round((if tail { s.d - c.dir * 45. } else { centre + sign * 110. }) / 5.);
    let first = (start - centre) * sign;
    // Ways 909585304/305 stop at nodes 5906079882/3 (498 m east).
    // Leave at least 2 m of slab for the frame behind each buffer.
    let count = ((500. - first) / 5.).ceil();
    let [east, westbound, ..] = sources.courses();
    let (a, b) = (origin(east), origin(westbound));
    let own = own_road(branch, c.dir);
    let offsets = [ISLAND_PITCH, 0., -BASE, -BASE - ISLAND_PITCH];
    // 한 지도에서는 두 본선이 지도의 자리에 있으므로, 구내의 끝에서 이어지는 선로도 `gap_at`의 간격으로 놓는다.
    let exact = c.line.shared && east.line.shared && westbound.line.shared;
    let mut rows: Vec<Row> = js::range_to(0., count)
        .map(|i| {
            let d = start + sign * i * 5.;
            let u = first + i * 5.;
            let south = east.frame(a + u);
            let north = westbound.frame(b - u);
            // The yard narrows beyond the islands. Ease the map's two sharp
            // vertices before the lateral crossovers, leaving room for both cars.
            let factor = smoothstep(145., 200., u);
            let pitch = mix(ISLAND_PITCH, 4.05, factor);
            let blend = if branch && !tail {
                smoothstep(145., 195., u)
            } else {
                smoothstep(first, if branch { 90. } else { 158. }, u)
            };
            std::array::from_fn(|k| {
                let beside = exact && !branch && k != own && (k == 1 || k == 2);
                let across = if beside { gap_at(c, d) * c.layout_sign(d) } else { sign * (offsets[k] - offsets[own]) };
                let local = c.place(d, across, 0.);
                let main = if k < 2 { south } else { north };
                let r = if k == 0 || k == 3 { pitch } else { 0. };
                let (x, z) = (main.x - main.dz * r, main.z + main.dx * r);
                let join = if !branch && k != own && r == 0. { smoothstep(425., 490., u) } else { 0. };
                if !branch && k == own {
                    return [local.x, local.y, local.z, local.roll * sign];
                }
                let t = blend * (1. - join);
                [mix(local.x, x, t), mix(local.y, main.y, t), mix(local.z, z, t), 0.]
            })
        })
        .collect();
    let mut links = Vec::with_capacity(6);
    for ([begin, mid, finish], [left, right]) in SCISSORS {
        let index = |v: f64| js::round((v - first) / 5.) as usize;
        let (i, j) = (index(begin), index(finish));
        for (from, to) in [(left, right), (right, left)] {
            let path = (i..=j)
                .map(|row| {
                    let (p, q) = (rows[row][from], rows[row][to]);
                    if row == i {
                        return p;
                    }
                    if row == j {
                        return q;
                    }
                    let u = first + row as f64 * 5.;
                    let t = if u <= mid { 0.5 * (u - begin) / (mid - begin) } else { 0.5 + 0.5 * (u - mid) / (finish - mid) };
                    std::array::from_fn(|n| mix(p[n], q[n], t))
                })
                .collect();
            links.push(Link { i, path });
        }
    }
    // The K2 scene resumes its normal pair here. On K2S there is no
    // following track section, so carry both mains beyond the buffers
    // using K2 geometry. The outside slots become the deck edges only.
    if branch {
        for i in js::range_to(1., 130.) {
            let u = first + (count + i) * 5.;
            // Match the ordinary K2 scene outside the yard: equal chainages
            // on independently digitised lines drift apart on the next curve.
            let p = east.frame(a + u);
            let gap = if exact { gap_at(east, a + u) * east.layout_sign(a + u) } else { -BASE };
            let q = east.place(a + u, gap, 0.);
            let main = [p.x, p.y, p.z, p.roll];
            let opposite = [q.x, q.y, q.z, p.roll];
            rows.push([main, main, opposite, opposite]);
        }
    }
    let end = start + sign * (rows.len() as f64 - 1.) * 5.;
    Some(Junction { start, end, sign, branch, rows, yard: Some(Yard { links, buffers: count as usize }) })
}

struct East(Arc<Junction>);
pub fn yard_cell(c: &Course, a: f64, z: f64) -> Option<Arc<Junction>> {
    c.track.seongsu.as_ref()?;
    let yard = c.memo.get(|| East(Arc::new(east_yard(c).unwrap()))).0.clone();
    let inside = if yard.branch {
        z > yard.start && yard.sign == 1. || a <= yard.start && yard.sign == -1.
    } else {
        z > js::min(yard.start, yard.end) && a < js::max(yard.start, yard.end)
    };
    inside.then_some(yard)
}

/// Offsets, in the cross section of a course at `d`, of all the roads and crossovers that the
/// two drawings on either side of Seongsu lay there.
pub fn seongsu_axes(c: &Course, d: f64) -> Vec<f64> {
    let mut out = vec![];
    for j in [seongsu_cell(c, d, d), yard_cell(c, d, d)].into_iter().flatten() {
        let at = js::max(0., (d - j.start) * j.sign / 5.);
        let (i, t) = (at.floor() as usize, at.fract());
        let p = c.frame(d);
        let mut add = |a: &RoadPoint, b: &RoadPoint| {
            let (x, z) = (mix(a[0], b[0], t), mix(a[2], b[2], t));
            out.push(((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d));
        };
        if let [a, b, ..] = &j.rows[i.min(j.rows.len())..] {
            let whole = j.yard.as_ref().is_none_or(|yard| i < yard.buffers);
            for k in (0..4).filter(|k| whole || matches!(k, 1 | 2)) {
                add(&a[k], &b[k]);
            }
        }
        for link in j.yard.iter().flat_map(|yard| &yard.links).filter(|link| i >= link.i) {
            if let Some([a, b, ..]) = link.path.get(i - link.i..) {
                add(a, b);
            }
        }
    }
    out
}

/// On the shared map the shuttles stop in the middle of the station, abreast of the trains of the
/// loop, so that all of a shuttle is at the islands.
#[test]
fn the_shuttles_stop_in_the_middle_of_seongsu() {
    use crate::seoul::network::{Database, make_departure};
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let course = |key: &str, dir: Dir| {
        let start = if dir > 0. { 0 } else { db.route(key).stops.len() - 1 };
        let (plan, tracks) = make_departure(&db, key, start, dir, None, None, true);
        Course::new(&plan.line, dir, &tracks)
    };
    let stop = |c: &Course| c.stations.iter().find(|s| s.stop.code == "211").expect("no Seongsu").clone();
    for dir in [1., -1.] {
        let (loops, branch) = (course("K2", dir), course("K2S", dir));
        let (there, here) = (stop(&loops), stop(&branch));
        let (p, q) = (loops.frame(there.d), branch.frame(here.d));
        let (x, z) = (q.x - p.x, q.z - p.z);
        let along = x * p.dx + z * p.dz;
        println!("{dir:+} 가운데에서 {along:.2} m, 옆으로 {:.2} m", z * p.dx - x * p.dz);
        assert!(js::abs(along) < 3., "{dir:+} {along}");
        assert!(js::abs(along) + branch.half_train < there.half, "{dir:+}: the shuttle is longer than the island");
    }
}
/// On the shared map the shuttles of either direction see the yard in one place.
#[test]
fn the_yard_east_of_seongsu_is_one_for_both_directions() {
    use crate::seoul::network::{Database, departure, seoul_network};
    if !crate::seoul::map::on("K2S") {
        return println!("성수지선은 아직 한 지도로 옮기지 않음");
    }
    let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let line = seoul_network(&db).iter().find(|line| &*line.code == "K2S").expect("no such line").clone();
    let yards = [1., -1.].map(|dir| {
        let start = if dir > 0. { 0 } else { line.stops.len() - 1 };
        let (plan, tracks) = departure(&db, "K2S", start, dir, None, None);
        east_yard(&Course::new(&plan.line, dir, &tracks)).expect("no yard")
    });
    // The rows start at a multiple of 5 m of each course, so measure to the line between two rows.
    let mut worst = (0., 0, 0);
    for k in 0..4 {
        for (i, row) in yards[0].rows.iter().enumerate().take(yards[0].yard.as_ref().unwrap().buffers).skip(2) {
            let p = row[k];
            let away = yards[1].rows.windows(2).map(|w| {
                let (a, b) = (w[0][k], w[1][k]);
                let (x, z) = (b[0] - a[0], b[2] - a[2]);
                let t = (((p[0] - a[0]) * x + (p[2] - a[2]) * z) / (x * x + z * z)).clamp(0., 1.);
                js::hypot(&[a[0] + x * t - p[0], mix(a[1], b[1], t) - p[1], a[2] + z * t - p[2]])
            });
            let away = away.fold(f64::INFINITY, js::min);
            if away > worst.0 {
                worst = (away, k, i);
            }
        }
    }
    println!("{worst:?}");
    assert!(worst.0 < 0.3, "{worst:?}");
}
