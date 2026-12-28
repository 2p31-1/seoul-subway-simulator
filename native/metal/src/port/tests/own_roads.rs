//! 선로마다 자기 중심선을 달리는가. data/centrelines.txt와, 아직 앱에 싣지 않은 data/centrelines-more.txt의 선로를
//! 모두 다섯 가지 잣대로 잰다.
//! 1 자리 0.3 m, 2 지도에 없는 S자 0곳, 3 섬식 승강장의 앞뒤에서 두 선로가 나눠 벌어짐, 4 분기기의 곧은 쪽과 각,
//! 5 어느 쪽 열차에서 보아도 같은 자리. docs/rail-map.md의 "선로마다 자기 중심선" 참고.
//!
//! 이름은 하행이 `down`, 상행이 `up`이고 역의 옆 선로는 `역-down`, `역-up`이다. 한 노선이 땅 위로 여러 번 나오면
//! `down2`처럼 적는다. 경부·경인·경원선은 seoul/map/centre.rs의 시험이 따로 본다.
//!
//! 옆 선로의 중심선을 장면에 붙이기 전에는 떨어지므로 켜 두지 않는다. 표만 볼 때는
//! `cargo test --test own_roads -- --ignored --nocapture`로 돌린다. ROADS=Kh,K4처럼 적으면 그 노선만 본다.
use seoul_port::course::Course;
use seoul_port::js;
use seoul_port::scene::way::{far_siding_at, gap_at, siding_at};
use seoul_port::seoul::map::centre::{Centre, across, read};
use seoul_port::seoul::map::pairs::BENT;
use seoul_port::seoul::network::Database;
use std::sync::{Arc, LazyLock};

static CENTRES: LazyLock<Vec<Centre>> = LazyLock::new(|| {
    let mut out = read(include_str!("../data/centrelines.txt"));
    out.extend(read(include_str!("../data/centrelines-more.txt")));
    out
});

/// 재는 간격(m).
const PITCH: f64 = 10.;
/// 중심선에서 벗어나도 되는 거리.
const OFF: f64 = 0.3;
/// S자를 볼 때 앞뒤로 이은 현의 반(표본 수)과, 휘어진 것으로 보는 크기(m).
const CHORD: usize = 10;
const BOW: f64 = 0.2;
/// 분기기의 각을 재는 앞뒤 거리와, 달라도 되는 각(도).
const ARM: f64 = 50.;
const ANGLE: f64 = 1.;

type Lateral = fn(&Course, f64) -> f64;
struct Road {
    centre: &'static Centre,
    line: &'static str,
    name: &'static str,
    up: bool,
    /// 역의 옆 선로인가.
    side: bool,
}
impl Road {
    fn all() -> Vec<Self> {
        let only = std::env::var("ROADS").ok();
        let wanted = |line: &str| only.as_ref().is_none_or(|v| v.split(',').any(|k| k == line));
        let read = |centre: &'static Centre| {
            let (line, name) = (centre.line, centre.road);
            let (side, way) = name.rsplit_once('-').map_or((false, name), |(_, way)| (true, way));
            Self { centre, line, name, up: way.starts_with("up"), side }
        };
        // 지도가 급하게 꺾여 장면이 일부러 따르지 않는 옆 선로는 잴 것이 없다.
        let used = |c: &&Centre| c.line.starts_with('K') && wanted(c.line) && !BENT.contains(&(c.line, c.road));
        CENTRES.iter().filter(used).map(read).collect()
    }
    fn lateral(&self) -> Lateral {
        match (self.side, self.up) {
            (false, false) => |_, _| 0.,
            (false, true) => gap_at,
            (true, false) => siding_at,
            (true, true) => far_siding_at,
        }
    }
    /// 장면이 이 자리에 이 선로를 따로 놓는가.
    fn laid(&self, c: &Course, d: f64) -> bool {
        let gap = gap_at(c, d);
        match (self.side, self.up) {
            (false, false) => true,
            // 단선에서는 상행이 따로 없다.
            (false, true) => js::abs(gap) > 0.5,
            _ => {
                let main = if self.up { gap } else { 0. };
                js::abs(self.lateral()(c, d) - main) > 0.5
            }
        }
    }
    fn main(&self) -> Vec<Self> {
        let of = |r: &Self| r.line == self.line && !r.side && r.up == self.up;
        Self::all().into_iter().filter(of).collect()
    }
}
/// 한 표본: 하행에서 잰 거리, 장면의 자리, 중심선에서 가장 가까운 자리, 거기까지의 오른쪽 거리(장면이 오른쪽이면 +).
#[derive(Clone, Copy)]
struct Mark {
    d: f64,
    scene: [f64; 2],
    own: [f64; 2],
    s: f64,
    off: f64,
}
fn courses(db: &Arc<Database>, key: &str) -> [Arc<Course>; 2] {
    db.trunk(key)
}
fn spot(c: &Course, d: f64, x: f64) -> [f64; 2] {
    let p = c.place(d, x * c.layout_sign(d), 0.);
    [p.x, p.z]
}
fn mark(c: &Course, road: &Centre, lateral: Lateral, d: f64, guess: Option<f64>) -> Option<Mark> {
    let at = |d: f64| spot(c, d, lateral(c, d));
    let ([a, b], p) = ([at(d - 5.), at(d + 5.)], at(d));
    let run = js::hypot(&[b[0] - a[0], b[1] - a[1]]);
    let way = [(b[0] - a[0]) / run, (b[1] - a[1]) / run];
    // 앞 표본에서 이어 찾고, 못 찾으면 처음부터 찾는다.
    let (s, x) = guess.and_then(|s| across(road, s, p, way)).or_else(|| across(road, road.nearest(p), p, way))?;
    let q = road.at(s);
    // 다른 노선의 자리까지 재지 않게 가까운 곳만 본다.
    (js::abs(x) < 12.).then_some(Mark { d, scene: p, own: [q.x, q.z], s, off: -x })
}
/// 땅 위에서 장면이 이 선로를 놓는 구간마다의 표본.
fn marks(c: &Course, road: &Road) -> Vec<Vec<Mark>> {
    let (centre, lateral) = (road.centre, road.lateral());
    let mut out: Vec<Vec<Mark>> = vec![];
    let mut last: Option<Mark> = None;
    for d in js::through(PITCH, c.length - PITCH, PITCH) {
        // 굴 안의 지도는 어림이고, 그 앞뒤는 거기서 옮겨 오는 자리다.
        let open = [-220., -110., 0., 110., 220.].iter().all(|x| !c.tunnel(js::max(0., js::min(c.length, d + x))));
        let found = (open && road.laid(c, d)).then(|| mark(c, centre, lateral, d, last.map(|m| m.s))).flatten();
        if let Some(m) = found {
            if last.is_none() {
                out.push(vec![]);
            }
            out.last_mut().expect("a run was just started").push(m);
        }
        last = found;
    }
    out.retain(|run| run.len() > 5);
    out
}
fn named(c: &Course, d: f64) -> String {
    let st = c.nearest(d);
    format!("{} {:+.0} m", st.stop.name, d - st.d)
}
/// 앞뒤를 이은 현에서 가운데가 벗어난 거리. 오른쪽이 +다.
fn bows(run: &[Mark], at: fn(&Mark) -> [f64; 2]) -> Vec<f64> {
    let bow = |w: &[Mark]| {
        let [a, m, b] = [0, CHORD, 2 * CHORD].map(|i| at(&w[i]));
        let (u, v) = (b[0] - a[0], b[1] - a[1]);
        ((m[1] - a[1]) * u - (m[0] - a[0]) * v) / js::hypot(&[u, v])
    };
    run.windows(2 * CHORD + 1).map(bow).collect()
}
/// 지도에 없는 S자의 자리(표본 번호)와 크기. 휘어진 차이가 `BOW`를 넘으며 부호가 바뀌고, 장면이 지도보다 더 굽은 곳이다.
fn false_bends(run: &[Mark]) -> Vec<(usize, f64)> {
    let (scene, own) = (bows(run, |m| m.scene), bows(run, |m| m.own));
    let more: Vec<f64> = scene.iter().zip(&own).map(|(a, b)| a - b).collect();
    let mut out = vec![];
    let mut i = 0;
    while i < more.len() {
        if js::abs(more[i]) <= BOW {
            i += 1;
            continue;
        }
        // 현의 길이 안에서 다시 넘는 곳까지 한 굽음으로 본다.
        let mut end = i;
        while let Some(next) = (end + 1..more.len().min(end + 1 + CHORD)).find(|k| js::abs(more[*k]) > BOW) {
            end = next;
        }
        let of = |order: fn(&f64, &f64) -> bool| (i..=end).reduce(|a, b| if order(&more[a], &more[b]) { a } else { b }).expect("not empty");
        let (right, left) = (of(|a, b| a >= b), of(|a, b| a <= b));
        if more[right] > BOW && more[left] < -BOW && js::abs(scene[right] - scene[left]) > js::abs(own[right] - own[left]) {
            let worst = if more[right] > -more[left] { right } else { left };
            out.push((worst + CHORD, js::abs(more[worst])));
        }
        i = end + 1;
    }
    out
}
fn heading(a: [f64; 2], b: [f64; 2]) -> f64 {
    js::atan2(b[1] - a[1], b[0] - a[0]).to_degrees()
}
fn between(from: f64, to: f64) -> f64 {
    (to - from + 540.).rem_euclid(360.) - 180.
}
/// `at`을 따라 `s` 앞뒤 `ARM`에서 돈 각(도). 방향은 40 m의 현으로 잰다.
fn turn(at: impl Fn(f64) -> [f64; 2], s: f64) -> f64 {
    let way = |m: f64| heading(at(m - 20.), at(m + 20.));
    between(way(s - ARM), way(s + ARM))
}
/// 두 갈래 가운데 곧은 쪽. 0은 본선, 1은 옆 선로이고, 가리기 어려우면 비어 있다.
fn straight([main, side]: [f64; 2]) -> Option<usize> {
    let (a, b) = (js::abs(main), js::abs(side));
    (js::max(a, b) > 0.8 && js::min(a, b) < 0.5 * js::max(a, b)).then_some(usize::from(b < a))
}
struct Fork {
    d: f64,
    /// 본선과 옆 선로가 돈 각: 장면, 지도.
    scene: [f64; 2],
    map: [f64; 2],
    /// 합친 쪽의 곡선을 뺀 각에서 곧은 쪽.
    normal: [Option<usize>; 2],
}
/// 옆 선로의 양 끝에서 본선과 0.8 m 떨어지는 자리를 갈림으로 보고 각을 잰다.
fn forks(c: &Course, road: &Road, runs: &[Vec<Mark>]) -> Vec<Fork> {
    let side = road.centre;
    let own_main: Lateral = if road.up { gap_at } else { |_, _| 0. };
    let mut out = vec![];
    for main in road.main() {
        let main = main.centre;
        let apart = |s: f64| {
            let p = side.at(s);
            across(main, main.nearest([p.x, p.z]), [p.x, p.z], [p.dx, p.dz]).map(|(t, x)| (t, js::abs(x)))
        };
        for run in runs {
            for (end, inward) in [(run.first(), 1.), (run.last(), -1.)] {
                let Some(end) = end else { continue };
                // 옆 선로가 거리 `d`를 따라 느는가.
                let along = if run[run.len() - 1].s > run[0].s { 1. } else { -1. };
                let away = |k: f64| (end.s + k * 5. * inward * along, k * 5. * inward);
                // 장면의 갈림에서 앞뒤 250 m 안에 지도의 갈림이 있다.
                let toe = js::through(-50., 50., 1.).find_map(|k| {
                    let (s, by) = away(k);
                    if s < 120. || s > side.length() - 120. {
                        return None;
                    }
                    let ((_, x), (_, y)) = (apart(s)?, apart(s + 40. * inward * along)?);
                    (x > 0.8 && x < 1.6 && y > x).then_some((s, end.d + by))
                });
                let Some((s, d)) = toe else { continue };
                let Some((t, _)) = apart(s) else { continue };
                if t < 170. || t > main.length() - 170. || d < 200. || d > c.length - 200. {
                    continue;
                }
                let on = |r: &'static Centre| move |s: f64| [r.at(s).x, r.at(s).z];
                let same = main.at(t).dx * side.at(s).dx + main.at(t).dz * side.at(s).dz;
                // 두 중심선을 모두 하행의 거리가 느는 쪽으로 읽는다.
                let (sw, tw) = (along, if same > 0. { along } else { -along });
                let map = [turn(|m| on(main)(t + m * tw), 0.), turn(|m| on(side)(s + m * sw), 0.)];
                let scene = [own_main, road.lateral()].map(|x| turn(|m| spot(c, m, x(c, m)), d));
                // 합친 쪽 100 m에서 본디 돌던 각.
                let bed = [turn(|m| spot(c, m, own_main(c, m)), d - 100. * inward), turn(|m| on(main)(t + m * tw), -100. * inward)];
                let normal = [straight(scene.map(|a| a - bed[0])), straight(map.map(|a| a - bed[1]))];
                out.push(Fork { d, scene, map, normal });
            }
        }
    }
    out
}
fn report(what: &str, bad: Vec<String>) {
    println!("{what}: {}곳", bad.len());
    bad.iter().for_each(|b| println!("  {b}"));
    assert!(bad.is_empty(), "{what}: {}곳", bad.len());
}
fn database() -> Arc<Database> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    seoul_port::seoul::city::set_source_dir(root);
    Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap()
}

#[test]
#[ignore = "옆 선로의 중심선을 장면에 붙인 뒤에 켠다"]
fn every_road_keeps_to_its_own_line() {
    let db = database();
    let mut bad = vec![];
    for road in Road::all() {
        let [c, _] = courses(&db, road.line);
        let runs = marks(&c, &road);
        let (all, off) = (runs.iter().flatten().count(), runs.iter().flatten().filter(|m| js::abs(m.off) > OFF).count());
        println!("{} {}: 땅 위 {:.2} km 가운데 {OFF} m 넘는 곳 {:.2} km", road.line, road.name, all as f64 * PITCH / 1000., off as f64 * PITCH / 1000.);
        if all == 0 {
            bad.push(format!("{} {}: 장면에 없음", road.line, road.name));
        }
        for part in runs.iter().flat_map(|run| run.chunk_by(|a, b| (js::abs(a.off) > OFF) == (js::abs(b.off) > OFF))) {
            let worst = part.iter().max_by(|a, b| js::abs(a.off).total_cmp(&js::abs(b.off))).expect("not empty");
            if js::abs(worst.off) > OFF {
                let ends = [part[0].d, part[part.len() - 1].d].map(|d| named(&c, d));
                bad.push(format!("{} {} {} ~ {}: 가장 먼 곳 {:+.2} m", road.line, road.name, ends[0], ends[1], worst.off));
            }
        }
    }
    report("1 제 중심선에서 벗어난 구간", bad);
}
#[test]
#[ignore = "옆 선로의 중심선을 장면에 붙인 뒤에 켠다"]
fn no_road_bends_where_the_map_does_not() {
    let db = database();
    let mut bad = vec![];
    for road in Road::all() {
        let [c, _] = courses(&db, road.line);
        for run in marks(&c, &road) {
            bad.extend(false_bends(&run).into_iter().map(|(i, by)| format!("{} {} {}: {by:.2} m", road.line, road.name, named(&c, run[i].d))));
        }
    }
    report("2 지도에 없는 S자", bad);
}
/// 섬식 승강장으로 들어가며 두 선로가 벌어지는 몫이 지도와 같다. 두 선로가 같은 쪽으로 함께 밀려 있으면 한쪽만 비킨 것이다.
#[test]
#[ignore = "옆 선로의 중심선을 장면에 붙인 뒤에 켠다"]
fn both_roads_spread_around_an_island() {
    let db = database();
    let (mut bad, mut seen) = (vec![], 0);
    let roads = Road::all();
    let mut lines: Vec<&str> = roads.iter().map(|r| r.line).collect();
    lines.dedup();
    for key in lines {
        let [c, _] = courses(&db, key);
        let of = |up: bool| -> Vec<Mark> { roads.iter().filter(|r| r.line == key && !r.side && r.up == up).flat_map(|r| marks(&c, r).into_iter().flatten()).collect() };
        let ways = [of(false), of(true)];
        for st in c.stations.iter().filter(|s| s.layout.as_deref() == Some("island")) {
            for side in [-1., 1.] {
                let mean = |marks: &[Mark], a: f64, b: f64| {
                    let part: Vec<f64> = marks.iter().filter(|m| (m.d - st.d) * side >= a && (m.d - st.d) * side <= b).map(|m| m.off).collect();
                    (part.len() > 3).then(|| part.iter().sum::<f64>() / part.len() as f64)
                };
                let gap = gap_at(&c, st.d) - gap_at(&c, st.d + side * (st.half + 325.));
                let by = |marks: &[Mark]| Some(mean(marks, st.half * 0.4, st.half)? - mean(marks, st.half + 250., st.half + 400.)?);
                let (Some(down), Some(up)) = (by(&ways[0]), by(&ways[1])) else { continue };
                if js::abs(gap) < 1. {
                    continue;
                }
                seen += 1;
                if js::abs(down + up) / 2. > OFF {
                    let end = if side > 0. { "뒤" } else { "앞" };
                    bad.push(format!("{key} {} {end}: 간격 {gap:+.1} m, 지도보다 하행 {down:+.2}, 상행 {up:+.2} m", st.stop.name));
                }
            }
        }
    }
    println!("섬식의 끝 {seen}곳");
    report("3 한쪽만 비킨 섬식 승강장", bad);
}
#[test]
#[ignore = "옆 선로의 중심선을 장면에 붙인 뒤에 켠다"]
fn the_points_turn_as_on_the_map() {
    let db = database();
    let (mut bad, mut seen, mut diverging) = (vec![], 0, vec![]);
    for road in Road::all().into_iter().filter(|r| r.side) {
        let [c, _] = courses(&db, road.line);
        for f in forks(&c, &road, &marks(&c, &road)) {
            seen += 1;
            let ([a, b], [p, q]) = (f.scene, f.map);
            let at = format!("{} {} {}", road.line, road.name, named(&c, f.d));
            let swapped = matches!(f.normal, [Some(x), Some(y)] if x != y);
            if js::abs(between(a, p)) > ANGLE || js::abs(between(b, q)) > ANGLE || swapped {
                let note = if swapped { ", 곧은 쪽이 뒤바뀜" } else { "" };
                bad.push(format!("{at}: 본선 {a:+.1}도(지도 {p:+.1}), 옆 선로 {b:+.1}도(지도 {q:+.1}){note}"));
            }
            if f.normal[1] == Some(1) {
                diverging.push(format!("{at}: 본선 {p:+.1}도, 옆 선로 {q:+.1}도"));
            }
        }
    }
    println!("갈림 {seen}곳. 지도에서도 본선이 굽은 쪽인 곳 {}", diverging.len());
    diverging.iter().for_each(|b| println!("  {b}"));
    report("4 지도와 다른 갈림", bad);
}
#[test]
#[ignore = "옆 선로의 중심선을 장면에 붙인 뒤에 켠다"]
fn both_ways_see_a_road_at_one_place() {
    let db = database();
    let mut bad = vec![];
    for road in Road::all() {
        let [c, back] = courses(&db, road.line);
        let mut worst: (f64, f64) = (0., 0.);
        for m in marks(&c, &road).into_iter().flatten() {
            let there = c.length - m.d;
            let p = spot(&back, there, gap_at(&c, m.d) - road.lateral()(&c, m.d));
            let off = js::hypot(&[p[0] - m.scene[0], p[1] - m.scene[1]]);
            if off > worst.0 {
                worst = (off, m.d);
            }
        }
        if worst.0 > 0.05 {
            bad.push(format!("{} {} {}: {:.2} m", road.line, road.name, named(&c, worst.1), worst.0));
        }
    }
    report("5 상행과 하행에서 자리가 다른 선로", bad);
}
