//! 같은 자리를 지나는 운행끼리 견준다. 계통, 방향, 종별마다 만든 `Course` 둘이 한곳을
//! 지나면 선로 중심, 레일 높이, 승강장 끝이 세계 좌표에서 같아야 한다(0.05 m).
//! 지도(seoul/rail_map.rs)로 옮긴 구간은 하나라도 어긋나면 실패하고, 옮기지 않은
//! 구간은 개수만 적는다. 견준 자리가 없어도 실패한다.
//! `ONLY=K1G,K1S SHIFT=0.06 cargo test --release -p seoul-port --test cross_check -- --ignored --nocapture`
//! SHIFT는 첫 운행의 옆 선로를 옮겨, 어긋난 것을 찾아내는지 보는 값이다.
use seoul_port::course::{Course, Platform};
use seoul_port::scene::clearance::Clearance;
use seoul_port::scene::daebang_platforms::daebang_aprons;
use seoul_port::scene::guil::{guil_axis, guil_limits};
use seoul_port::scene::guro_junction::{guro_beside, guro_beyond, guro_bounds};
use seoul_port::scene::guro_station::guro_aprons;
use seoul_port::scene::guro_yard::guro_layout;
use seoul_port::scene::gwangmyeong::gwangmyeong_layout;
use seoul_port::scene::gwangmyeong_yard as yard;
use seoul_port::scene::han::{han_layout, han_siding, jungang_apart, yongsan_aprons};
use seoul_port::scene::mapped_roads::{mapped_axes, mapped_levels, on_map};
use seoul_port::scene::open_station::noryangjin_aprons;
use seoul_port::scene::other_lines::{Slab, partners};
use seoul_port::scene::yongsan_flyover::flyover_roads;
use seoul_port::scene::sindorim::sindorim_aprons;
use seoul_port::scene::stations::neighbour::{Neighbour, island_slabs, neighbour_roads};
use seoul_port::scene::turnout::{lone_road, platform_end};
use seoul_port::scene::land::Land;
use seoul_port::scene::lane_station;
use seoul_port::scene::seoul_land::{LandData, SeoulLand};
use seoul_port::seoul::city;
use seoul_port::scene::way::{common, far_siding_at, gap_at, is_tube, laid, side_roads, siding_at};
use seoul_port::scene::wayside::road_axes;
use seoul_port::scene::world::stream::SECTION;
use seoul_port::scene::yeongdeungpo::yeongdeungpo_layout;
use seoul_port::scene::yongsan_north_yard::yongsan_north_axes;
use seoul_port::seoul::map::{balgok_cross, leaves_trunk, leaving_by, nose};
use seoul_port::seoul::map::l1::{calling_road, crossovers, fast_levels, north_end, open_roads, road_kind, south_turn, yard_links};
use seoul_port::seoul::trunk::{beside_view, trunk_roads};
use seoul_port::seoul::network::{Database, departure, seoul_network};
use seoul_port::seoul::seongsu::seongsu_cell;
use seoul_port::seoul::service::{Booking, available, corridor, read_runs, runs_file};
use seoul_port::seoul::track_spacing::shared_route;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

const TOLERANCE: f64 = 0.05;
struct Ride {
    key: String,
    dir: f64,
    name: String,
    course: Arc<Course>,
    /// 첫 정차역부터 끝 정차역까지. 노선의 나머지는 이 열차가 다니지 않는다.
    span: [f64; 2],
}
/// 시각표의 열차가 역에서 더 나아가는 길이와, 열차에서 내다보이는 길이.
const OVERRUN: f64 = 200.;
const SIGHT: f64 = 600.;
impl Ride {
    fn runs(&self, d: f64, more: f64) -> bool {
        d >= self.span[0] - more && d <= self.span[1] + more
    }
}

/// 계통과 방향마다 기본 열차 하나와, 시각표에 있는 종별마다 가장 긴 열차 하나.
fn rides(only: Option<&[&str]>) -> Vec<Ride> {
    // 성수의 네 선로는 처음 볼 때 노선망에서 읽으므로, 노선망을 끝까지 들고 있는다.
    static NETWORK: OnceLock<Arc<Database>> = OnceLock::new();
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/");
    let read = |name: &str| std::fs::read(format!("{root}{name}")).unwrap();
    let db = NETWORK.get_or_init(|| Database::read(&read("seoul.json")).unwrap());
    let mut out = vec![];
    for line in &seoul_network(db) {
        let key = line.code.as_str();
        if only.is_some_and(|only| !only.contains(&key)) {
            continue;
        }
        let shift = usize::from(key == "K9X");
        for dir in [1., -1.] {
            let mut make = |kind: &str, from: usize, booking: Option<&Booking>| {
                let (plan, tracks) = departure(db, key, from, dir, booking, None);
                let way = if dir > 0. { "하행" } else { "상행" };
                let course = Arc::new(Course::new(&plan.line, dir, &tracks));
                // K1S와 K1D의 용산~구로 셔틀처럼 노선의 일부만 달리는 열차가 있다.
                let ends = booking.map(|b| [b.run.calls.first().unwrap(), b.run.calls.last().unwrap()].map(|c| c.station as usize - shift));
                let span = ends.filter(|_| key != "K2" && key != "K6").map_or([0., course.length], |ends| {
                    let at = |i: usize| course.stations.iter().find(|s| s.i == i).map(|s| s.d);
                    match ends.map(at) {
                        [Some(a), Some(z)] if a < z => [a, z],
                        _ => [0., course.length],
                    }
                });
                out.push(Ride { key: key.into(), dir, name: format!("{key} {way} {kind}"), course, span });
            };
            if key != "K9X" {
                make("기본", if dir > 0. { 0 } else { line.stops.len() - 1 }, None);
            }
            if !available(key) {
                continue;
            }
            // 중랑에 서는지, 오이도까지 가는지에 따라서도 선로가 달라진다.
            let mut found: BTreeMap<String, Booking> = BTreeMap::new();
            for day in [0., 1.] {
                let runs = read_runs(&read(&runs_file(key, day)), key).unwrap();
                for run in runs.iter().filter(|r| r.dir == dir && r.key == corridor(key)) {
                    let plain = run.type_ == "일반";
                    let names: Vec<&str> = line.stops.iter().map(|s| s.name.as_str()).collect();
                    let turn = south_turn(key, &names, run);
                    if turn.is_none() && plain && (key == "K9X" || key != "Kd" && !key.starts_with("Kc")) {
                        continue;
                    }
                    let stop = |i: f64| line.stops.get((i as usize).wrapping_sub(shift));
                    // 구로에서 떠나거나 끝나는 경부선 열차, 영등포에 서는 서울 급행은 따로 정한 선로를 달린다.
                    let mut kind = turn.or(road_kind(key, &names, run)).map_or_else(|| run.type_.clone(), String::from);
                    if run.calls.iter().skip(1).any(|c| c.arr == 0. && stop(c.station).is_some_and(|s| s.code == "K119")) {
                        kind += " 중랑 통과";
                    }
                    if key == "Kd" && run.calls.iter().any(|c| stop(c.station).is_some_and(|s| s.name == "오이도")) {
                        kind += " 오이도";
                    }
                    if found.get(&kind).is_none_or(|old| run.calls.len() > old.run.calls.len()) {
                        found.insert(kind, Booking { run: run.clone(), day, at: 0, runs: runs.clone() });
                    }
                }
            }
            for (kind, booking) in &found {
                make(kind, booking.run.calls[0].station as usize - shift, Some(booking));
            }
        }
    }
    out
}

/// 이 자리에 그리는 모든 선로의 좌우 거리. 첫 값은 열차가 달리는 선로다.
fn roads(c: &Course, d: f64) -> Vec<f64> {
    let distinct = |list: &[f64]| {
        let mut out: Vec<f64> = vec![];
        for &x in list {
            if !out.contains(&x) {
                out.push(x);
            }
        }
        out
    };
    // 용산 북쪽의 구내는 두 방향의 선로가 멀리 떨어져 따로 그린다(yongsan_north_yard.rs).
    if let Some(north) = yongsan_north_axes(c, d) {
        return distinct(&[vec![0., gap_at(c, d)], north, flyover_roads(c, d).iter().map(|r| r[0]).collect()].concat());
    }
    // 용산과 노량진의 구내: 여섯 선로와 고속철도 승강장의 선로, 옆을 달리는 경의중앙선.
    if let Some(han) = han_layout(c, d) {
        let lines = neighbour_roads(c, d, d + 1.).iter().map(|r| r.axis(c, d)).collect();
        // 경의중앙선이 제 모형으로 놓이면 구내의 첫 두 자리는 높이가 없는 그 두 선로다. 선로는 `lines`에 있다.
        let yard = han_siding(c, d).split_off(if jungang_apart(c) { 2 } else { 0 });
        return distinct(&[han.positions.to_vec(), yard, lines].concat());
    }
    if let Some(guro) = guro_layout(c, d) {
        return distinct(&guro.positions);
    }
    // 구로 남쪽의 갈림에서는 갈림의 모형이 자기 선로를 뺀 모두를 그린다(way.rs).
    if guro_bounds(c).is_some_and(|j| d > j.a && d < j.b) {
        return distinct(&[vec![0.], guro_beside(c, d).iter().map(|r| r[0]).collect()].concat());
    }
    let place: Vec<f64> = (0..8).filter_map(|i| yard::offset(c, i, d)).collect();
    if !place.is_empty() {
        return std::iter::once(0.).chain(place).collect();
    }
    let s = c.nearest(d);
    if s.stop.code == "139" && c.line.code.starts_with("K1") && (d - s.d).abs() < 475. {
        return distinct(&[vec![0., gap_at(c, d)], yeongdeungpo_layout(c, s, d).to_vec()].concat());
    }
    // 구일 둘레의 네 선로는 guil.rs가 짓는다.
    if let Some(four) = guil(c, d) {
        return distinct(&[vec![0.], four.map(|r| r[0]).to_vec()].concat());
    }
    let mut out = vec![0.];
    // 김포공항의 두 선로는 층이 다른 따로 난 굴로 들어온다. 장암과 신내는 단선이 끝나면 두 선로를 모두 그린다.
    let apart = s.layout.as_deref() == Some("stacked") && matches!(s.stop.code.as_str(), "902" | "A05") && (d - s.d).abs() < 360.;
    if !shared_route(c, d, 0.) && !apart {
        out.push(gap_at(c, d));
    }
    if on_map(c, d) {
        out.extend(mapped_axes(c, d));
        out.extend(flyover_roads(c, d).iter().map(|r| r[0]));
        return out;
    }
    if s.siding.is_some() {
        let own = out.clone();
        out.extend(side_roads(c, d).filter(|x| own.iter().all(|y| (x - y).abs() > 0.01)));
    }
    out.extend(neighbour_roads(c, d, d + 1.).iter().map(|r| r.axis(c, d)));
    // 구로의 갈림이 끝나고 이어지는 위쪽 선로는 `raised`에 들어 있다(guro_junction.rs의 guro_viaducts).
    out.extend(raised(c, d).iter().map(|r| r[0]));
    // 영등포 5번에서 본선 상행으로 가는 연결 선로. 줄기가 본선과 함께 그린다(way.rs).
    out.extend(calling_road(c, d));
    out.extend(yard_links(c, d).into_iter().flatten());
    // 두정 북쪽과 천안의 건넘선도 본선과 함께 그린다.
    out.extend(crossovers(c, d).into_iter().flatten());
    // 발곡의 건넘선. 줄기가 곧은 두 선로와 함께 그린다(guideway.rs).
    out.extend(balgok_cross(c, d));
    out
}

/// 구일의 네 선로: 좌우 거리와 자기 레일에서 잰 높이.
fn guil(c: &Course, d: f64) -> Option<[[f64; 2]; 4]> {
    let g = guil_limits(c).filter(|g| d > g.a && d < g.b)?;
    Some([0., 1., 2., 3.].map(|i| guil_axis(c, &g, d, i)).map(|q| [q.x, q.y]))
}

/// 자기 레일과 높이가 다를 수 있는 옆 선로: 노량진~신도림의 네 선로, 구로 남쪽의 갈림,
/// 옆을 달리는 다른 계통의 선로.
fn raised(c: &Course, d: f64) -> Vec<[f64; 2]> {
    if let Some(four) = guil(c, d) {
        return four.to_vec();
    }
    let lines = neighbour_roads(c, d, d + 1.);
    let lines = lines.iter().filter_map(|r| r.lift().map(|(i, rise)| [r.axis(c, d), rise(c, i, d)]));
    let mut out: Vec<[f64; 2]> = open_roads(c, d).into_iter().flatten().chain(guro_beside(c, d)).chain(guro_beyond(c, d)).chain(flyover_roads(c, d)).chain(mapped_levels(c, d)).chain(lines).collect();
    // 안양천을 건너는 급행 두 선로는 상행 완행과 같은 높이다.
    if let Some([y, _]) = fast_levels(c, d).filter(|_| c.line.code == "K1" && c.track.lane.is_none()) {
        out.extend(side_roads(c, d).map(|x| [x, y - c.frame(d).y]));
    }
    out
}

/// 이 자리의 선로를 짓는 줄기와 거기서의 거리(way.rs의 track_beside). 열차가 달리는 선로를
/// 줄기가 그리지 않으면 열차가 스스로 짓는다. 상행은 줄기의 옆 선로를 달릴 때만 옮긴다. 하행이 먼저 줄기에 닿고
/// 상행은 아직 옆에 있는 곳(대곡 북쪽의 서해선)에서도 장면은 줄기가 짓는다(trunk.rs의 Home::of). 상행만 제 굴로 떠난
/// 곳(강동 남쪽의 마천지선)은 상행이 스스로 짓는다(way.rs의 common). 상행의 선로를 줄기가 그리지 않는 자리(남영 북쪽의
/// 건넘선)는 장면이 그 토막을 정말로 줄기에 맡기지 않을 때만 제 것으로 본다. 줄기에 맡겼다면 벗어난 만큼 드러난다.
fn home(c: &Course, d: f64) -> (&Course, f64) {
    let (map, at) = c.track.lane.as_ref().map_or((c, d), |lane| (&*lane.course, lane.reference(d)));
    // 장면은 열차의 거리로 60 m마다 토막을 나눈다. 그 토막의 두 끝을 지금 보는 선형의 거리로 옮긴다.
    let cell = (d / SECTION).floor() * SECTION;
    let mut span = [cell, (cell + SECTION).min(c.length)].map(|e| c.track.lane.as_ref().map_or(e, |lane| lane.reference(e)));
    span.sort_by(f64::total_cmp);
    let mut out = (c, d);
    let mut here = (map, at);
    while let Some((trunk, at, own)) = beside_view(here.0, here.1) {
        if !laid(here.0, here.1) {
            break;
        }
        let missing = trunk_roads(here.0, here.1).is_some_and(|(trunk, at, [_, up])| !road_axes(trunk, at, false).iter().any(|x| (x - up).abs() < TOLERANCE));
        // 하행의 급행 장면도 상행이 건넘선을 달리는 토막은 스스로 짓는다(way.rs의 common).
        if missing && !common(here.0, span[0], span[1]) {
            break;
        }
        span = span.map(|e| e + at - here.1);
        let up_beside = !leaves_trunk(c, d) && trunk_roads(here.0, here.1).is_some_and(|(trunk, at, [_, up])| (up - gap_at(trunk, at)).abs() > 1e-6);
        here = (&**trunk, at);
        if own != 0. || up_beside || c.track.lane.is_none() || !std::ptr::eq(out.0, c) {
            out = here;
        }
    }
    out
}

/// 성수 서쪽에서 따로 그리는 네 선로 가운데 이 점에 가장 가까운 선로까지의 거리와 그 높이.
fn junction(c: &Course, d: f64, x: f64, z: f64) -> Option<(f64, f64)> {
    let cell = seongsu_cell(c, d - 5., d + 5.)?;
    let roads = (0..4).flat_map(|k| cell.rows.windows(2).map(move |w| (w[0][k], w[1][k])));
    let off = roads.map(|(a, b)| {
        let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
        let t = (((x - a[0]) * dx + (z - a[2]) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
        ((a[0] + dx * t - x).hypot(a[2] + dz * t - z), a[1] + (b[1] - a[1]) * t)
    });
    off.min_by(|a, b| a.0.total_cmp(&b.0))
}

/// 남영 북쪽에서 경부 본선은 줄기의 끝(`north_end`)부터 지도의 배경 선로로 그린다. 거기서 이 운행의 장면이 실제로 놓는
/// 배경 선로 가운데 이 점에 가장 가까운 것까지의 거리와 그 레일 높이.
fn background(c: &Arc<Course>, x: f64, z: f64) -> Option<(f64, f64)> {
    type Scenes = Mutex<HashMap<usize, (Arc<Course>, Arc<SeoulLand>)>>;
    static DATA: LazyLock<Arc<LandData>> = LazyLock::new(|| {
        city::set_source_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets"));
        LandData::load().unwrap()
    });
    static SCENES: LazyLock<Scenes> = LazyLock::new(Mutex::default);
    /// 배경 선로의 높이는 바닥에서 잰다.
    const RAIL: f64 = 0.593;
    let map = c.map();
    let ([a, b], [dx, dz], _) = north_end(&map)?;
    let north = (x - a) * dx + (z - b) * dz;
    // 상행의 건넘선(OSM 428893916)은 줄기의 끝보다 41 m 남쪽에서 갈라지고, 통째로 배경 선로다.
    if !(-45. ..400.).contains(&north) || (x - a).hypot(z - b) > 400. {
        return None;
    }
    let land = {
        let mut scenes = SCENES.lock().unwrap();
        let new = || (map.clone(), SeoulLand::new(&map, &DATA, &Arc::new(Clearance::new(&map))));
        scenes.entry(Arc::as_ptr(&map) as usize).or_insert_with(new).1.clone()
    };
    let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
    let rows = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))).flat_map(|cell| land.background_tracks(cell));
    let off = rows.map(|s| {
        let (dx, dz) = (s.u - s.x, s.v - s.z);
        let t = (((x - s.x) * dx + (z - s.z) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
        ((s.x + dx * t - x).hypot(s.z + dz * t - z), s.y + (s.h - s.y) * t + RAIL)
    });
    off.min_by(|a, b| a.0.total_cmp(&b.0))
}

const CELL: f64 = 60.;
type Grid = HashMap<(i32, i32), Vec<(usize, f64)>>;
fn cell(x: f64, z: f64) -> (i32, i32) {
    ((x / CELL).floor() as i32, (z / CELL).floor() as i32)
}
/// 45 m 안에서 나란히 달리는 다른 운행과, 그 운행에서 가장 가까운 거리.
fn near(list: &[Ride], grid: &Grid, own: usize, d: f64) -> BTreeMap<usize, f64> {
    let p = list[own].course.frame(d);
    let mut best: BTreeMap<usize, (f64, f64)> = BTreeMap::new();
    let (x, z) = cell(p.x, p.z);
    for i in x - 1..=x + 1 {
        for j in z - 1..=z + 1 {
            for &(n, at) in grid.get(&(i, j)).into_iter().flatten().filter(|q| q.0 != own) {
                let q = list[n].course.frame(at);
                let r = (q.x - p.x).hypot(q.z - p.z);
                let beside = (q.dx * p.dx + q.dz * p.dz).abs() >= 0.966 && (q.y - p.y).abs() <= 6. && r < 45.;
                if beside && best.get(&n).is_none_or(|b| r < b.1) {
                    best.insert(n, (at, r));
                }
            }
        }
    }
    best.into_iter().map(|(n, (at, _))| (n, at)).collect()
}
/// 한 점과 나란한 거리, 그 점의 좌우 거리와 그곳의 레일 높이.
fn foot(c: &Course, x: f64, z: f64, mut d: f64) -> (f64, f64, f64) {
    let mut p = c.frame(d);
    for _ in 0..8 {
        let along = (x - p.x) * p.dx + (z - p.z) * p.dz;
        if along.abs() < 0.001 {
            break;
        }
        d += along;
        p = c.frame(d);
    }
    (d, p.flat((z - p.z) * p.dx - (x - p.x) * p.dz) * c.layout_sign(d), p.y)
}
type Point = [f64; 2];
/// 상·하행이 한 기준 선형을 쓰는 계통인가.
fn joined(c: &Course) -> bool {
    c.track.lane.is_some() || c.track.facing.is_some()
}
/// 서지 않고 옆 선로로 지나가 자기 승강장이 없는 급행인가.
fn passes(c: &Arc<Course>, s: &Platform) -> bool {
    s.siding.as_deref() == Some("bypass") || lane_station::on_map(c, s).is_some_and(|stand| stand.passes(c, s))
}
/// 승강장을 선로마다 제자리에 짓는 역의 모든 면. 모형을 짓는 함수에서 가져온다.
fn model_edges(c: &Course, s: &Platform, d: f64) -> Option<Vec<f64>> {
    if !c.line.code.starts_with("K1") || s.absent {
        return None;
    }
    let both = |list: Vec<[f64; 2]>| list.into_iter().flatten().collect();
    let edges = match s.stop.code.as_str() {
        "135" if c.track.han.as_ref().is_some_and(|h| h.road != "main") => both(yongsan_aprons(c, s).map(|p| [p.left, p.right]).to_vec()),
        "136" => both(noryangjin_aprons(c, s).iter().map(|p| [p.left, p.right]).collect()),
        "137" | "138" => both(daebang_aprons(c, s)?.iter().map(|p| [p.left, p.right]).collect()),
        "139" => both(yeongdeungpo_layout(c, s, d).map(|x| [x - s.edge, x + s.edge]).to_vec()),
        "140" => both(sindorim_aprons(c, s).iter().map(|p| [p.left, p.right]).collect()),
        "141" => both(guro_aprons(c, s).iter().map(|p| [p.left, p.right]).collect()),
        // 두 방향의 정차점이 어긋난 종점. 섬 하나를 하행의 자리에서 짓는다.
        "161" => vec![s.edge, gap_at(c, s.d) - s.edge],
        _ => return None,
    };
    Some(edges)
}
/// 이 열차가 보는 역의 승강장 면. 여러 승강장을 짓는 역은 그 모형의 면이다.
fn seen_faces(c: &Arc<Course>, s: &Platform) -> Vec<[Point; 2]> {
    let stand = lane_station::on_map(c, s);
    let (home, st) = stand.as_ref().map_or((c, s), |t| (&t.home.course, &t.st));
    let ends = [-1., 1.].map(|side| {
        let d = platform_end(home, st, side);
        model_edges(home, st, d).map(|edges| {
            edges.into_iter().map(|x| home.place(d, x * home.layout_sign(d), 0.)).map(|p| [p.x, p.z]).collect::<Vec<Point>>()
        })
    });
    let [Some(a), Some(z)] = ends else { return faces(home, st) };
    a.into_iter().zip(z).map(|(a, z)| [a, z]).collect()
}
/// 상대의 승강장과 길이가 다를 때, 두 끝의 바로 옆에 있는 면까지의 거리. 영등포 5번처럼
/// 휘는 승강장은 두 끝을 이은 줄과 견줄 수 없다.
fn beside_longer(c: &Arc<Course>, s: &Platform, half: f64, ends: [Point; 2]) -> Option<f64> {
    let stand = lane_station::on_map(c, s);
    let (home, st) = stand.as_ref().map_or((c, s), |t| (&t.home.course, &t.st));
    if (st.half - half).abs() <= 10. {
        return None;
    }
    let [a, z] = ends.map(|[x, z]| {
        let d = foot(home, x, z, st.d).0;
        let edges = model_edges(home, st, d).unwrap_or_else(|| if stand.is_some() { edges(home, st) } else { edges(c, s) }).into_iter();
        edges.map(|e| home.place(d, e * home.layout_sign(d), 0.)).map(|p| (p.x - x).hypot(p.z - z)).collect::<Vec<f64>>()
    });
    Some(a.into_iter().zip(z).map(|(a, z)| a.max(z)).fold(f64::INFINITY, f64::min))
}
/// 다른 노선의 열차가 서는, 건너편에 따로 그린 승강장의 면.
fn opposite(c: &Arc<Course>, s: &Platform) -> Vec<[Point; 2]> {
    let point = |d: f64, x: f64| {
        let p = c.place(d, x * c.layout_sign(d), 0.);
        [p.x, p.z]
    };
    let sides = |slab: Slab| {
        let ends = slab.ends().map(|d| (d, slab.at(d)));
        [0, 1].map(|k| ends.map(|(d, x)| point(d, x[k])))
    };
    // 저마다의 모형을 함께 짓는 역에서는 상대 노선의 면이다.
    // 줄기를 타는 계통의 역은 줄기의 모형이다.
    let stand = lane_station::on_map(c, s);
    let home = stand.as_ref().map_or(c, |t| &t.home.course);
    let whole = partners(home, &s.stop.name).into_iter().flat_map(|(o, t)| seen_faces(o, t));
    island_slabs(c, s).into_iter().flat_map(sides).chain(whole).collect()
}
/// 역에 있는 모든 승강장의 양 끝. 첫 값은 자기 열차가 서는 면이다. 대피선이 있는 섬은
/// 대피선 쪽 면도 센다. 거기 서는 다른 열차가 있기 때문이다.
fn faces(c: &Course, s: &Platform) -> Vec<[Point; 2]> {
    let end = |x: f64, side: f64| {
        let d = platform_end(c, s, side);
        let p = c.place(d, x * c.layout_sign(d), 0.);
        [p.x, p.z]
    };
    edges(c, s).into_iter().map(|x| [end(x, -1.), end(x, 1.)]).collect()
}
/// 그 면들의 좌우 거리.
fn edges(c: &Course, s: &Platform) -> Vec<f64> {
    let mut edges = vec![s.side * s.edge];
    if lone_road(s).is_some() {
        // 셋째 선로가 있으면 승강장 하나는 가운데 두 선로 사이에 있다.
        let roads = [0., gap_at(c, s.d)].into_iter().chain(side_roads(c, s.d));
        edges.extend(roads.flat_map(|x| [x - s.edge, x + s.edge]));
    } else if s.layout.as_deref() != Some("stacked") {
        let gap = gap_at(c, s.d);
        let (extra, far) = (siding_at(c, s.d), far_siding_at(c, s.d));
        match s.siding.as_deref() {
            Some("outer") => edges.push(extra - s.edge),
            Some("inner") => edges.push(extra + s.edge),
            _ => {}
        }
        edges.push(gap - s.side * s.edge);
        // 반대 방향의 승강장이 마주 보는 자리에 있지 않은 역(외대앞, 광운대). 그 열차의 면을 센다.
        let other = c.track.lane.as_ref().map(|lane| &lane.course).or(c.track.facing.as_ref().map(|f| &f.0));
        if let Some(t) = other.map(|o| &o.stations[o.stations.len() - 1 - s.index]) {
            edges.push(gap - t.side * t.edge);
        }
        match s.siding.as_deref() {
            Some("outer") => edges.push(far + s.edge),
            Some("inner") => edges.push(far - s.edge),
            _ => {}
        }
    }
    // 청량리의 섬은 경춘선의 모형 하나이고, 건너편 면에는 수인분당선이 선다.
    edges.extend(lane_station::far_face(c, s).map(|face| face.x));
    edges
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum State {
    Same,
    Moved,
    Missing,
}
struct Note {
    pair: (usize, usize),
    what: &'static str,
    state: State,
    off: f64,
    at: String,
    /// 두 운행 모두 지도에서 온 자리. 여기서 어긋나면 시험이 실패한다.
    mapped: bool,
    /// 한 지도를 쓰는데도 어긋남을 실패로 치지 않은 자리.
    waived: bool,
    /// 같은 결과를 묶은 수.
    times: usize,
}
/// 두 계통이 모두 한 지도를 쓰는가. 그러면 어디서 만나든 같은 선로와 승강장이어야 한다.
fn settled(a: &Course, b: &Course) -> bool {
    a.line.shared && b.line.shared
}
fn place(c: &Course, d: f64) -> String {
    let s = c.before(d);
    let next = &c.stations[(s.index + 1).min(c.stations.len() - 1)];
    format!("{}→{} {:.0} m", s.stop.name, next.stop.name, d - s.d)
}
/// 옆 선로가 굴 어귀나 분기기에서 끝나는 자리는 운행마다 몇 cm 다르게 찾는다. 끝에서 이만큼은 견주지 않는다.
const ROAD_END: f64 = 1.;
/// 이 열차에서 보이는 옆 계통의 선로들. 세계 좌표와 레일 높이다.
fn other_lines(c: &Course, d: f64) -> Vec<[f64; 3]> {
    let (c, d) = home(c, d);
    let point = |r: &Neighbour| {
        let p = c.place(d, r.axis(c, d) * c.layout_sign(d), 0.);
        [p.x, c.frame(d).y + r.lift().map_or(0., |(i, rise)| rise(c, i, d)), p.z]
    };
    neighbour_roads(c, d, d + 1.).iter().filter(|r| d >= r.a + ROAD_END && d <= r.z - ROAD_END).map(point).collect()
}
/// 그 자리에 이 운행이 그리는 선로까지의 거리와 높이 차. 토막의 끝에서는 견주지 않는다.
fn beside_line(e: &Course, f: f64, x: f64, y: f64, z: f64) -> Option<[f64; 2]> {
    let (e, f) = home(e, f);
    let (f, x, own) = foot(e, x, z, f);
    if f < 20. || f > e.length - 20. {
        return None;
    }
    let levels = raised(e, f);
    let level = |q: f64| {
        let rise = levels.iter().find(|r| (r[0] - q).abs() < 1e-6 && q.abs() > 1e-6).map(|r| r[1]);
        own + rise.unwrap_or(if (q - gap_at(e, f)).abs() < 1e-6 { e.beside(f) } else { 0. })
    };
    let near = roads(e, f).into_iter().map(|q| [(q - x).abs(), (level(q) - y).abs()]);
    near.min_by(|a, b| (a[0] + a[1]).total_cmp(&(b[0] + b[1])))
}
/// 강동을 지나 하행 마천지선은 5호선에서 분기기로 갈라진다. 한 장면에는 5호선만, 다른 장면에는 마천지선만 있어
/// 서로 다른 두 선로를 견주게 되므로, 이 점에서 두 선로가 벌어진 거리를 준다. 다른 쌍이나 갈라지기 전에는 0이다.
fn parted(c: &Arc<Course>, e: &Arc<Course>, x: f64, z: f64) -> f64 {
    let of = |code: &str| [c, e].into_iter().find(|r| r.line.code == code);
    let (Some(five), Some(_)) = (of("K5"), of("K5M")) else { return 0. };
    let five = five.map();
    let Some([from, end]) = nose(&five) else { return 0. };
    let p = five.frame(from);
    if (p.x - x).hypot(p.z - z) > 200. {
        return 0.;
    }
    let (f, ..) = foot(&five, x, z, from);
    if (from..end).contains(&f) { leaving_by(&five, f) } else { 0. }
}
/// 터널 하나가 레일에서 천장 바깥까지 차지하는 높이(추정).
const BORE: f64 = 5.;
/// 선로가 갈라지거나 모이는 곳. 이 열차가 보는 선로의 수가 바뀌거나 줄기를 갈아타는 자리다.
fn throats(c: &Course) -> Vec<f64> {
    let seen = |d: f64| (roads(c, d).len(), other_lines(c, d).len(), std::ptr::from_ref(home(c, d).0) as usize);
    let at: Vec<f64> = (0..=(c.length / 10.) as usize).map(|i| i as f64 * 10.).collect();
    let seen: Vec<_> = at.iter().map(|d| seen(*d)).collect();
    (1..at.len()).filter(|&i| seen[i] != seen[i - 1]).map(|i| at[i]).collect()
}
/// 견주는 자리. 역과 100 m마다이고, `close`면 역과 갈림의 앞뒤 500 m를 10 m마다 더 본다.
fn stands(c: &Course, close: bool) -> Vec<f64> {
    const REACH: f64 = 500.;
    let mut at: Vec<f64> = c.stations.iter().map(|s| s.d).collect();
    let marks: Vec<f64> = if close { at.iter().copied().chain(throats(c)).collect() } else { vec![] };
    at.extend((0..=(c.length / 100.) as usize).map(|i| i as f64 * 100.));
    let mut near = vec![false; (c.length / 10.) as usize + 1];
    let last = near.len() - 1;
    for d in marks {
        let (from, to) = (((d - REACH) / 10.).ceil().max(0.) as usize, (((d + REACH) / 10.).max(0.) as usize).min(last));
        if from <= to {
            near[from..=to].fill(true);
        }
    }
    at.extend(near.iter().enumerate().filter(|n| *n.1).map(|(i, _)| i as f64 * 10.));
    at.sort_by(f64::total_cmp);
    at.dedup();
    at
}
fn compare(list: &[Ride], grid: &Grid, n: usize, shift: f64, close: bool) -> Vec<Note> {
    let c = &list[n].course;
    let shifted = |m: usize| if m == 0 { shift } else { 0. };
    let state = |off: f64| if off <= TOLERANCE { State::Same } else { State::Moved };
    let mut out = vec![];
    for d in stands(c, close).into_iter().filter(|d| list[n].runs(*d, OVERRUN)) {
        let own = c.frame(d);
        let lines = other_lines(c, d);
        for (m, close) in near(list, grid, n, d) {
            let e = &list[m].course;
            let (f, x, y) = foot(e, own.x, own.z, close);
            if f < 0. || f > e.length || !list[m].runs(f, SIGHT) {
                continue;
            }
            // 옆 선로를 달리는 열차는 줄기가 그린 선로를 본다.
            let (e, f, x, y) = match home(e, f) {
                (trunk, _) if std::ptr::eq(trunk, &**e) => (&**e, f, x, y),
                (trunk, at) => {
                    let (f, x, y) = foot(trunk, own.x, own.z, at);
                    (trunk, f, x, y)
                }
            };
            let x = x + shifted(n);
            let other = roads(e, f).into_iter().enumerate().map(|(i, q)| if i > 0 { q + shifted(m) } else { q });
            let gap = gap_at(e, f);
            let beyond = junction(e, f, own.x, own.z);
            let (off, y) = other.fold((f64::INFINITY, y), |best, q| {
                let beside = raised(e, f).into_iter().find(|r| (r[0] - q).abs() < 1e-6 && q.abs() > 1e-6);
                let level = if let Some([_, rise]) = beside {
                    y + rise
                } else if (q - gap - shifted(m)).abs() < 1e-6 { y + e.beside(f) } else { y };
                // 두 선로가 위아래로 엇갈리는 점(구로의 고가)에서는 높이까지 가까운 것이 같은 선로다.
                let far = |(off, y): (f64, f64)| off + (y - own.y).abs();
                if best.0.is_infinite() || far(((q - x).abs(), level)) < far(best) { ((q - x).abs(), level) } else { best }
            });
            let (off, y) = beyond.filter(|b| b.0 < off).unwrap_or((off, y));
            let mapped = if off > TOLERANCE { background(&list[m].course, own.x, own.z) } else { None };
            let (off, y) = mapped.filter(|b| b.0 < off).unwrap_or((off, y));
            let split = parted(c, &list[m].course, own.x, own.z);
            if split > TOLERANCE && (off - split).abs() <= TOLERANCE {
                if settled(c, e) {
                    out.push(Note { pair: (n, m), what: "갈라진 두 선로", state: State::Same, off, at: place(c, d), mapped: true, waived: true, times: 1 });
                }
                continue;
            }
            // 서로 다른 터널로 나란히 가는 두 노선은 상대를 그리지 않는다.
            if off > 2.5 && (c.tunnel(d) || e.tunnel(f)) {
                continue;
            }
            // 아래위로 터널 하나 높이 넘게 떨어진 다른 노선은 다른 터널이다(송정~마곡, 미금). 줄기를 함께
            // 쓰는 노선은 같은 선로여야 하므로 센다.
            let trunks = |a: &Course, b: &Course| home(a, d).0.line.code == b.line.code || home(b, f).0.line.code == a.line.code;
            // 신정지선은 신도림을 나와 2호선의 굴 아래를, 마천지선은 강동을 나와 5호선의 굴 아래를 건넌다.
            let under = matches!((&*list[n].key, &*list[m].key), ("K2", "K2D") | ("K2D", "K2") | ("K5", "K5M") | ("K5M", "K5"));
            if (under || kind(&list[n], &list[m]) == "노선 사이") && c.tunnel(d) && e.tunnel(f) && (y - own.y).abs() > BORE && !trunks(c, e) {
                if under && settled(c, e) {
                    out.push(Note { pair: (n, m), what: "깊이가 다른 굴", state: State::Same, off: (y - own.y).abs(), at: place(c, d), mapped: true, waived: true, times: 1 });
                }
                continue;
            }
            let known = |c: &Course, d: f64| on_map(c, d) || yard::offset(c, 0, d).is_some();
            let mapped = known(c, d) && known(e, f);
            let mut note = |what, state, off| {
                let mapped = mapped || settled(c, e);
                let at = if state == State::Same { String::new() } else { place(c, d) };
                out.push(Note { pair: (n, m), what, state, off, at, mapped, waived: false, times: 1 });
            };
            note("선로", if off < 2.5 { state(off) } else { State::Missing }, off);
            if off < 2.5 {
                note("높이", state((y - own.y).abs()), (y - own.y).abs());
            }
            for [x, y, z] in &lines {
                if let Some([off, rise]) = beside_line(e, f, *x, *y, *z) {
                    note("옆 계통 선로", if off < 2.5 { state(off) } else { State::Missing }, off);
                    if off < 2.5 {
                        note("옆 계통 높이", state(rise), rise);
                    }
                }
            }
        }
    }
    for s in c.stations.iter().filter(|s| !s.absent && list[n].runs(s.d, 0.)) {
        for (m, close) in near(list, grid, n, s.d) {
            let e = &list[m].course;
            let t = e.nearest(close);
            if !list[m].runs(t.d, SIGHT) {
                continue;
            }
            if t.absent || t.stop.name != s.stop.name || t.stop.code != s.stop.code || (t.d - close).abs() > 150. {
                continue;
            }
            if passes(c, s) || passes(e, t) {
                continue;
            }
            let [p, q] = faces(c, s)[0];
            let gap = |a: Point, b: Point| (a[0] - b[0]).hypot(a[1] - b[1]);
            let far = |[u, v]: [Point; 2]| gap(u, p).max(gap(v, q)).min(gap(v, p).max(gap(u, q)));
            // 성수의 지선처럼 승강장의 길이가 다르면 끝이 맞을 수 없다. 두 끝이 상대의 가장자리
            // 줄 위에 있는지, 곧 옆으로 벗어난 거리만 본다.
            let aside = |[u, v]: [Point; 2]| {
                let (dx, dz) = (v[0] - u[0], v[1] - u[1]);
                [p, q].map(|a| ((a[1] - u[1]) * dx - (a[0] - u[0]) * dz).abs() / dx.hypot(dz)).into_iter().fold(0., f64::max)
            };
            let built = lane_station::on_map(e, t).map_or(t.half, |stand| stand.st.half);
            let differ = (s.half - built).abs() > 10.;
            let whole = || seen_faces(e, t).into_iter().map(|face| if differ { aside(face) } else { far(face) }).fold(f64::INFINITY, f64::min);
            let off = beside_longer(e, t, s.half, [p, q]).unwrap_or_else(whole);
            let mapped = joined(c) && joined(e) || settled(c, e);
            // 가장 가까운 면도 다른 승강장이면 상대는 이 면을 그리지 않는다.
            let state = |off: f64| if off < 2.5 { state(off) } else { State::Missing };
            // 중랑의 승강장은 열차보다 20 m 길고, 회기 쪽 끝의 4 m에서는 대피선이 이미 본선 쪽으로 3 cm 휘기
            // 시작한다. 상행의 끝을 제 선로에서 재면 곧은 가장자리와 6 cm까지 어긋난다. 열차는 거기 닿지 않는다.
            let state = |off: f64| if s.stop.code == "K119" && off <= 0.065 { State::Same } else { state(off) };
            // 두 열차가 그 역에서 서로 다른 선로에 서면, 상대가 건너편에 그린 다른 노선의 승강장과 견준다.
            if off >= 2.5 {
                let across = opposite(e, t).into_iter().map(|face| if differ { aside(face) } else { far(face) }).fold(f64::INFINITY, f64::min);
                if across < 2.5 {
                    out.push(Note { pair: (n, m), what: "건너편 승강장", state: state(across), off: across, at: s.stop.name.clone(), mapped, waived: false, times: 1 });
                    continue;
                }
            }
            let waived = settled(c, e) && off > TOLERANCE && state(off) == State::Same;
            out.push(Note { pair: (n, m), what: "승강장 끝", state: state(off), off, at: s.stop.name.clone(), mapped, waived, times: 1 });
        }
    }
    out
}
/// 같다고 나온 것은 쌍과 종류마다 하나로 묶는다. 촘촘히 재면 수백만 개가 된다.
fn folded(notes: Vec<Note>) -> Vec<Note> {
    let mut same: BTreeMap<((usize, usize), &'static str, bool), usize> = BTreeMap::new();
    let mut out = vec![];
    for n in notes {
        if n.state == State::Same && !n.waived {
            *same.entry((n.pair, n.what, n.mapped)).or_default() += n.times;
        } else {
            out.push(n);
        }
    }
    let row = |((pair, what, mapped), times)| Note { pair, what, state: State::Same, off: 0., at: String::new(), mapped, waived: false, times };
    out.extend(same.into_iter().map(row));
    out
}
fn check(list: &[Ride], shift: f64) -> Vec<Note> {
    check_at(list, shift, false)
}
fn check_at(list: &[Ride], shift: f64, close: bool) -> Vec<Note> {
    let mut grid = Grid::new();
    for (n, ride) in list.iter().enumerate() {
        for i in 0..=(ride.course.length / 20.) as usize {
            let d = i as f64 * 20.;
            let p = ride.course.frame(d);
            grid.entry(cell(p.x, p.z)).or_default().push((n, d));
        }
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        let mut out = vec![];
        loop {
            let n = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            if n >= list.len() {
                return out;
            }
            out.extend(folded(compare(list, &grid, n, shift, close)));
        }
    };
    std::thread::scope(|s| {
        let threads: Vec<_> = (0..4).map(|_| s.spawn(work)).collect();
        threads.into_iter().flat_map(|t| t.join().unwrap()).collect()
    })
}
fn kind(a: &Ride, b: &Ride) -> &'static str {
    if a.key[..2] != b.key[..2] {
        "노선 사이"
    } else if a.dir != b.dir {
        "상행·하행"
    } else if a.key != b.key {
        "갈래"
    } else {
        "종별"
    }
}
fn report(list: &[Ride], notes: &[Note]) {
    println!("운행 {}가지", list.len());
    let mut pairs: BTreeMap<&str, BTreeMap<(usize, usize), bool>> = BTreeMap::new();
    let mut counts: BTreeMap<(&str, &str), [usize; 3]> = BTreeMap::new();
    for n in notes {
        for group in [kind(&list[n.pair.0], &list[n.pair.1]), "모두"] {
            *pairs.entry(group).or_default().entry(n.pair).or_default() |= n.state != State::Same;
            counts.entry((group, n.what)).or_default()[n.state as usize] += n.times;
        }
    }
    for (group, pairs) in &pairs {
        println!("{group}: 견준 쌍 {}, 어긋난 쌍 {}", pairs.len(), pairs.values().filter(|&&off| off).count());
        for ((_, what), [same, moved, missing]) in counts.iter().filter(|c| c.0.0 == *group) {
            println!("  {what}: 같음 {same}, 어긋남 {moved}, 없음 {missing}");
        }
    }
}
/// 위의 표는 끈 계통까지 모두 센다. 한 지도를 말하는 것은 두 계통을 모두 켠 쌍뿐이라 따로 나누고, 어긋난 것은 노선별로 적는다.
fn report_by_line(list: &[Ride], notes: &[Note]) {
    let off = |i: usize| !list[i].course.line.shared;
    let mut groups: BTreeMap<usize, BTreeMap<(usize, usize), bool>> = BTreeMap::new();
    let mut lines: BTreeMap<(usize, String), [usize; 3]> = BTreeMap::new();
    for n in notes {
        let (a, b) = n.pair;
        let group = usize::from(off(a)) + usize::from(off(b));
        *groups.entry(group).or_default().entry(n.pair).or_default() |= n.state != State::Same;
        let mut keys = [&*list[a].key, &*list[b].key];
        keys.sort_unstable();
        lines.entry((group, keys.join("–"))).or_default()[n.state as usize] += n.times;
    }
    // 언제나 함께 적는 세 수.
    let on = |n: &Note| !off(n.pair.0) && !off(n.pair.1);
    let differs = |n: &Note| n.state != State::Same;
    let pairs = |keep: &dyn Fn(&Note) -> bool| notes.iter().filter(|n| keep(n)).map(|n| n.pair).collect::<BTreeSet<_>>().len();
    let (all, both, waived) = (pairs(&differs), pairs(&|n| on(n) && differs(n)), pairs(&|n| n.waived));
    println!("세 수: 모두 {all}쌍, 둘 다 켠 {both}쌍, 봐준 자리 {waived}쌍 {}곳", notes.iter().filter(|n| n.waived).count());
    let mut spots: BTreeMap<(String, String, &str), (usize, f64)> = BTreeMap::new();
    for n in notes.iter().filter(|n| n.waived || on(n) && differs(n)) {
        let mut keys = [&*list[n.pair.0].key, &*list[n.pair.1].key];
        keys.sort_unstable();
        let name = format!("{}{}", keys.join("–"), if n.waived { " (봐줌)" } else { "" });
        let spot = spots.entry((name, n.at.split(' ').next().unwrap_or("").into(), n.what)).or_default();
        *spot = (spot.0 + 1, spot.1.max(n.off));
    }
    for ((keys, leg, what), (count, most)) in &spots {
        println!("  자리 {keys} {leg} {what}: {count}곳, 최대 {most:.3} m");
    }
    for (group, pairs) in &groups {
        let name = ["두 계통을 모두 켠 쌍", "한 계통만 켠 쌍", "둘 다 끈 쌍"][*group];
        println!("{name}: 견준 쌍 {}, 어긋난 쌍 {}", pairs.len(), pairs.values().filter(|&&off| off).count());
        for ((_, keys), [same, moved, missing]) in lines.iter().filter(|row| row.0.0 == *group && row.1[1] + row.1[2] > 0) {
            println!("  {keys}: 같음 {same}, 어긋남 {moved}, 없음 {missing}");
        }
    }
}
/// 같은 승강장 면에 서는 길이가 다른 열차와, 역 중심에서 잰 선두 위치.
fn mixed_lengths(list: &[Ride]) {
    let mut faces: BTreeMap<(String, String), BTreeMap<String, String>> = BTreeMap::new();
    let mut at: Vec<(Point, String, String)> = vec![];
    for ride in list {
        let c = &ride.course;
        for s in c.stations.iter().filter(|s| !s.absent && s.platform.is_some()) {
            let p = c.place(s.d, s.side * s.edge * c.layout_sign(s.d), 0.);
            let (x, z) = (p.x, p.z);
            let same = at.iter().find(|q| q.1 == s.stop.name && (q.0[0] - x).hypot(q.0[1] - z) < 2.2).map(|q| q.2.clone());
            let id = same.unwrap_or_else(|| {
                let id = format!("{} {}번", s.stop.code, s.platform.as_deref().unwrap());
                at.push(([x, z], s.stop.name.clone(), id.clone()));
                id
            });
            let head = c.frame(s.d + c.half_train);
            let way = if head.dx * 0.3 - head.dz > 0. { "북" } else { "남" };
            let cars = format!("{:.0}량", c.line.train.count);
            faces.entry((s.stop.name.clone(), id)).or_default().entry(cars).or_insert_with(|| {
                format!("{} {way}쪽으로 {:.1} m, 승강장 {:.0} m", ride.name, c.half_train, 2. * s.half)
            });
        }
    }
    for ((name, id), cars) in faces.iter().filter(|f| f.1.len() > 1) {
        println!("다른 량수 {name} {id}: {}", cars.iter().map(|(n, at)| format!("{n}({at})")).collect::<Vec<_>>().join(", "));
    }
}
/// 지도로 옮긴 계통의 곡선에서 객차 가운데 사이가 객차 길이보다 0.5 m 넘게 좁은 곳.
/// 거리는 다듬기 전의 선을 따라 재므로, 선로를 따라 다시 재지 않으면 객차가 겹친다.
fn squeezed(ride: &Ride) -> Option<String> {
    let c = &ride.course;
    if !joined(c) {
        return None;
    }
    let long = c.length_of_car;
    let gap = |d: f64| {
        let (a, b) = (c.coach(d), c.coach(c.shift(d, long)));
        (b.x - a.x).hypot(b.z - a.z) - long
    };
    let steps = ((c.length - 2. * long) / 5.) as usize;
    // 용산~구로 셔틀(일반·급행선)은 구로에서 끝난다. 그 너머의 선형은 다른 노선으로 이어 놓은 것이고 열차가 가지 않는다.
    let there = |d: &f64| ride.runs(*d, OVERRUN);
    let tight: Vec<_> = (0..steps).map(|i| long + i as f64 * 5.).filter(there).map(|d| (d, gap(d))).filter(|g| g.1 < -0.5).collect();
    let (d, least) = tight.iter().min_by(|a, b| a.1.total_cmp(&b.1))?;
    Some(format!("{}: {} {least:.2} m, 모두 {} m", ride.name, place(c, *d), tight.len() * 5))
}
/// 지도로 옮긴 자리에서 어긋난 것.
fn wrong<'a>(list: &[Ride], notes: &'a [Note]) -> Vec<String> {
    let bad = notes.iter().filter(|n: &&'a Note| n.mapped && n.state != State::Same);
    bad.map(|n| format!("{} | {}: {} {} {:.3} m {:?}", list[n.pair.0].name, list[n.pair.1].name, n.at, n.what, n.off, n.state)).collect()
}

#[test]
fn mapped_roads_are_the_same_from_every_run() {
    let list = rides(Some(&["K1G"]));
    // 지도와 이어지는 곳에 높이 턱이 없어야 한다.
    for ride in &list {
        let steep = (0..=(ride.course.length / 2.) as usize).map(|i| i as f64 * 2.).find(|&d| ride.course.grade(d).abs() > 0.03);
        assert_eq!(steep, None, "{}", ride.name);
    }
    let notes = check(&list, 0.);
    assert!(notes.iter().filter(|n| n.mapped).map(|n| n.times).sum::<usize>() > 40, "견준 자리가 없습니다");
    let bad = wrong(&list, &notes);
    assert!(bad.is_empty(), "{bad:#?}");
    // 옆 선로를 6 cm만 옮겨도 알아채야 한다.
    assert!(!wrong(&list, &check(&list, 0.06)).is_empty());
}

/// 광명역의 여덟 선로는 터널 안까지 상행과 하행에서 같은 자리에 있다. 역 건물이 쓰는
/// 자리와도 같다. 두 방향의 셔틀은 45 m 넘게 떨어져 있어 위의 비교에는 걸리지 않는다.
#[test]
fn gwangmyeong_yard_is_one_place() {
    let list = rides(Some(&["K1G"]));
    let of = |dir: f64| &list.iter().find(|r| r.dir == dir).unwrap().course;
    let (down, up) = (of(1.), of(-1.));
    let hall = |c: &Course| gwangmyeong_layout(c.stations.iter().find(|s| s.stop.code == "P144-1").unwrap().d, c.dir);
    // 정차점에서 셈하는 역 건물의 가운데가 두 방향 모두 지도의 역 가운데다. 상행의 정차점이 하행의 맞은편에
    // 놓이면 121.6 m 어긋난다.
    for c in [down, up] {
        let off = yard::along(c, hall(c).center).unwrap() - yard::CENTRE;
        assert!(off.abs() < 1., "역 가운데 {}: {off:.2} m", c.dir);
    }
    let mut checked = 0;
    for t in (yard::ENDS[0] as i32 + 2..yard::ENDS[1] as i32 - 2).step_by(5).map(f64::from) {
        for i in 0..8 {
            let map = yard::place(i, t);
            for c in [down, up] {
                // 열차에서 본 옆 거리를 세계 좌표로 되돌리면 그 선로 위여야 한다.
                let d = yard::distance(c, t);
                let p = c.place(d, yard::offset(c, i, d).unwrap() * c.layout_sign(d), 0.);
                let off = (-50..=50).map(|k| yard::place(i, t + k as f64 / 5.)).map(|q| (q[0] - p.x).hypot(q[1] - p.z)).fold(f64::MAX, f64::min);
                assert!(off < 0.11, "{t} 선로 {i}: {off:.3} m");
                assert!((p.y - yard::axis(t).y).abs() < TOLERANCE, "{t} 높이 {:.3}", p.y - yard::axis(t).y);
                let l = hall(c);
                if d > l.start && d < l.end {
                    // 터널 바로 앞에서는 셔틀이 몇 cm 비스듬하므로 선로까지의 옆 거리로 잰다.
                    let (q, r) = (c.place(d, l.tracks[i] * c.layout_sign(d), 0.), yard::place(i, t + 1.));
                    let off = (q.x - map[0]) * (r[1] - map[1]) - (q.z - map[1]) * (r[0] - map[0]);
                    assert!(off.abs() < TOLERANCE, "{t} 역 안 선로 {i}: {off:.3} m");
                }
                checked += 1;
            }
        }
        // 셔틀이 달리는 선로도 지도의 5번, 6번이다.
        for (c, i) in [(down, 0), (up, 7)] {
            let x = yard::offset(c, i, yard::distance(c, t)).unwrap();
            assert!(x.abs() < TOLERANCE || t > 64. && c.dir == 1. || t > 0. && c.dir != 1., "{t} {i}: {x:.3}");
        }
    }
    assert!(checked > 3000);
}
/// 옆 선로가 다른 선로에 붙지 않고 갑자기 끝나는 자리.
fn cut_roads(c: &Course) -> Vec<(f64, f64, f64)> {
    let mut out = vec![];
    let step = 2.;
    let mut last = roads(c, 0.);
    for k in 1..=(c.length / step) as usize {
        let d = k as f64 * step;
        let now = roads(c, d);
        for (from, to, way) in [(&last, &now, 1.), (&now, &last, -1.)] {
            out.extend(from.iter().filter(|x| to.iter().all(|q| (*x - q).abs() > 0.8)).map(|x| (d, *x, way)));
        }
        last = now;
    }
    out
}
#[test]
#[ignore = "a table of the whole network"]
fn roads_that_stop_short() {
    let only = std::env::var("ONLY").ok();
    let only: Option<Vec<&str>> = only.as_ref().map(|o| o.split(',').collect());
    for ride in rides(only.as_deref()).iter().filter(|r| r.name.ends_with("기본")) {
        let c = &ride.course;
        for (d, x, way) in cut_roads(c) {
            let s = c.nearest(d);
            let far = d - s.d;
            println!("끊긴 선로 {}\t{}\t{far:+.0} m\t옆 {x:.1} m\t{}\t{}", ride.name, s.stop.name, if way > 0. { "앞이 없음" } else { "뒤가 없음" }, if c.tunnel(d) { "터널" } else { "지상" });
        }
    }
}

#[test]
#[ignore = "compares the whole network"]
fn every_run_shares_one_map() {
    shares_one_map(false);
}
/// 같은 시험을 역과 갈림의 앞뒤 500 m에서 10 m마다 한다. 100 m 사이의 짧은 어긋남을 찾는다.
#[test]
#[ignore = "compares the whole network every 10 m"]
fn every_run_shares_one_map_every_ten_metres() {
    shares_one_map(true);
}
fn shares_one_map(close: bool) {
    let only = std::env::var("ONLY").ok();
    let only: Option<Vec<&str>> = only.as_ref().map(|o| o.split(',').collect());
    let shift = std::env::var("SHIFT").map_or(0., |s| s.parse().unwrap());
    let list: Arc<[Ride]> = rides(only.as_deref()).into();
    let notes = check_at(&list, shift, close);
    report(&list, &notes);
    report_by_line(&list, &notes);
    mixed_lengths(&list);
    // 두 선로의 높이가 갈라지는 곳.
    for ride in list.iter().filter(|r| r.dir > 0. && r.name.ends_with("기본")) {
        let c = &ride.course;
        let apart: Vec<f64> = (0..=(c.length / 10.) as usize).map(|i| i as f64 * 10.).filter(|&d| c.beside(d).abs() > TOLERANCE).collect();
        for part in apart.chunk_by(|a, b| b - a < 15.) {
            let most = part.iter().map(|&d| c.beside(d)).fold(0., |a: f64, b| if b.abs() > a.abs() { b } else { a });
            let covered = part.iter().filter(|&&d| c.tunnel(d)).count() * 100 / part.len();
            println!("높이 차 {}: {} ~ {} 최대 {most:.1} m, 터널 {covered}%", ride.key, place(c, part[0]), place(c, part[part.len() - 1]));
        }
    }
    if let Ok(file) = std::env::var("OUT") {
        let row = |n: &Note| format!("{}\t{}\t{}\t{:?}\t{:.3}\t{}\n", list[n.pair.0].name, list[n.pair.1].name, n.what, n.state, n.off, n.at);
        std::fs::write(file, notes.iter().filter(|n| n.state != State::Same).map(row).collect::<String>()).unwrap();
    }
    assert!(!notes.is_empty(), "견준 쌍이 없습니다");
    let bad = wrong(&list, &notes);
    assert!(bad.is_empty(), "지도로 옮긴 자리에서 어긋남 {}: {bad:#?}", bad.len());
    let tight: Vec<String> = list.iter().filter_map(squeezed).collect();
    assert!(tight.is_empty(), "객차가 겹치는 계통 {}: {tight:#?}", tight.len());
}

/// 열차가 달리는 선로와 그 장면이 그리는 레일 사이. 단선이 갈라지는 자리, 줄기를 갈아타는 자리,
/// 굴이 외줄로 바뀌는 자리에서도 레일이 열차 밑에 이어져 있어야 한다. 50 cm마다 본다.
#[test]
#[ignore = "모든 계통을 본다"]
fn every_train_runs_on_its_rails() {
    // 두 선로의 높이가 이보다 다르면 위아래로 지나간다.
    const STACKED: f64 = 4.;
    let (mut seen, mut bad, mut narrow) = (0, vec![], vec![]);
    let only = std::env::var("ONLY").ok();
    let only: Option<Vec<&str>> = only.as_ref().map(|only| only.split(',').collect());
    for ride in rides(only.as_deref()) {
        let c = &*ride.course;
        let (mut most, mut bend, mut tight, mut last) = ((0f64, 0.), (0f64, 0.), (f64::INFINITY, 0.), None::<f64>);
        for i in 1..(c.length * 2.) as usize {
            let d = i as f64 / 2.;
            if !ride.runs(d, 0.) {
                continue;
            }
            let p = c.frame(d);
            let lane = c.track.lane.as_ref().filter(|_| !(c.tunnel(d) && is_tube(c, d)));
            let (e, f) = home(c, d);
            let (e, f) = lane.filter(|_| std::ptr::eq(e, c)).map_or((e, f), |lane| (&*lane.course, lane.reference(d)));
            let (f, x, _) = foot(e, p.x, p.z, f);
            let off = roads(e, f).into_iter().map(|q| (q - x).abs()).fold(f64::INFINITY, f64::min);
            let off = junction(e, f, p.x, p.z).map_or(off, |j| j.0.min(off));
            // 남영 북쪽의 건넘선은 줄기가 아니라 배경 선로가 그린다. 거기서는 그 선로까지 잰다.
            let off = if off > TOLERANCE { background(&ride.course, p.x, p.z).map_or(off, |b| b.0.min(off)) } else { off };
            if off > most.0 {
                most = (off, d);
            }
            // 옆 선로가 50 cm 사이에 옆으로 옮겨 간 거리.
            let gap = gap_at(c, d);
            if let Some(step) = last.map(|old| (gap - old).abs()).filter(|step| *step > bend.0) {
                bend = (step, d);
            }
            last = Some(gap);
            // 두 선로로 달리는 곳에서 가장 좁은 간격. 분기점에서 모이는 자리와, 위아래로 엇갈리는 자리는 뺀다.
            if !shared_route(c, d, 130.) && c.beside(d).abs() < STACKED && gap < tight.0 {
                tight = (gap, d);
            }
            seen += 1;
        }
        let name = &ride.name;
        println!("{name}: 레일에서 벗어남 {:.3} m ({}), 옆 선로의 꺾임 {:.3} m ({})", most.0, place(c, most.1), bend.0, place(c, bend.1));
        println!("  가장 좁은 간격 {:.2} m ({}), 차체 너비 {:.2} m", tight.0, place(c, tight.1), c.line.train.width);
        if most.0 > TOLERANCE && joined(c) {
            bad.push(format!("{name} {:.3} {}", most.0, place(c, most.1)));
        }
        // 상행이 하행을 가로지르거나 두 열차가 스치는 곳.
        if tight.0 < c.line.train.width && joined(c) {
            narrow.push(format!("{name} {:.2} {}", tight.0, place(c, tight.1)));
        }
    }
    assert!(seen > 0, "본 자리가 없습니다");
    assert!(bad.is_empty() && narrow.is_empty(), "레일을 벗어난 계통 {bad:#?}, 두 선로가 겹치는 계통 {narrow:#?}");
}
