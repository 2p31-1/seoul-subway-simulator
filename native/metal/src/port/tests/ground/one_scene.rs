//! 1호선의 여러 운행이 나란히 달리는 곳(서울역 남쪽 어귀~구로~가산디지털단지)에서, 장면마다 지은 선로와 그 구조물이
//! 같은지 견준다. 역이나 고가가 한 장면에서만 빠지면 옆 선로가 허공에 끊긴다. 그려진 삼각형만 읽고, 장면끼리만
//! 견주므로 실물과 같은지는 알 수 없다.
use super::clearance::{Stretch, seoul_expresses};
use super::{land, land_of};
use seoul_port::course::Course;
use seoul_port::material::{Mat, Surfaces};
use seoul_port::scene::land::{Land, SideTrack};
use seoul_port::scene::other_lines::settle;
use seoul_port::scene::way::track_section;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

const SECTION: f64 = 60.;
/// 재는 간격.
const STEP: f64 = 10.;
/// 제 선로에서 이만큼 안에 있는 선로를 견준다. 더 먼 것은 배경이다.
const NEAR: f64 = 25.;
/// 이보다 가까우면 같은 선로다. 자리의 어긋남은 cross_check.rs가 5 cm까지 따로 잰다.
const SAME: f64 = 1.;
const LEVEL: f64 = 1.;
/// 이보다 짧게 빠진 것은 토막과 분기기의 이음매다.
const SHORT: f64 = 15.;

/// 한 단면에 놓인 선로 하나.
#[derive(Clone, Copy)]
struct Road {
    at: [f64; 3],
    head: [f64; 2],
    /// 이 장면의 열차에서 잰 거리와 좌우.
    d: f64,
    x: f64,
    /// 레일 밑의 노반이나 바닥판.
    bed: bool,
    /// 바닥판 밑에 빈 데가 있는 다리나 고가.
    deck: bool,
}
struct Scene {
    name: &'static str,
    c: Arc<Course>,
    reach: [f64; 2],
    ground: Arc<dyn Land>,
    roads: Vec<Road>,
    cells: HashMap<(i64, i64), Vec<usize>>,
}
fn cell(x: f64, z: f64) -> (i64, i64) {
    ((x / 20.).floor() as i64, (z / 20.).floor() as i64)
}
fn reach(c: &Course) -> [f64; 2] {
    let at = |code: &str| c.stations.iter().find(|s| s.stop.code == code).map(|s| s.d);
    let north = at("134").map(|d| d - 950. * c.dir).or(at("139")).unwrap_or(0.);
    let south = at("P142").map(|d| d + 300. * c.dir).or(at("141").map(|d| d + 1100. * c.dir)).unwrap();
    [north.min(south).max(0.), north.max(south).min(c.length)]
}
fn roads(c: &Course, built: &Stretch, d: f64) -> Vec<Road> {
    let gauge = c.line.train.gauge + 0.067;
    // 분기기에서는 두 선로의 레일이 20 m 넘게 맞닿아 하나로 넓게 나온다(영등포 +671~695 m). 가운데 대신 왼쪽 끝끼리,
    // 오른쪽 끝끼리 재면 두 선로가 저마다 궤간을 지킨다. 맞닿은 레일이 낀 쌍만 그렇게 잰다.
    const HEAD: f64 = 0.067;
    const TOUCHING: f64 = 0.4;
    let edges = |d: f64, k: usize| -> Vec<([f64; 2], bool)> {
        let heads = built.rail_heads(d).into_iter().map(|h| (h, h[1] - h[0]));
        heads.filter(|(_, wide)| *wide < TOUCHING).map(|(h, wide)| ([h[k] + [HEAD, -HEAD][k] / 2., h[2]], wide >= 0.12)).collect()
    };
    let plain = |d: f64| -> Vec<([f64; 2], bool)> { built.rails(d).into_iter().map(|r| (r, false)).collect() };
    let mut pairs: Vec<([f64; 2], [f64; 2], f64)> = vec![];
    for by in 0..3 {
        let at = |d: f64| if by == 0 { plain(d) } else { edges(d, by - 1) };
        let rails = at(d);
        if by > 0 && !rails.iter().any(|(_, touching)| *touching) {
            continue;
        }
        let near = [0.4, -0.4].map(|e| (e, at(d + e)));
        for (i, (l, one)) in rails.iter().enumerate() {
            // 부채꼴로 갈라지는 구내의 선로는 열차의 선로와 나란하지 않다. 0.4 m 앞이나 뒤의 같은 레일로 기울기를 잰다.
            // 구로 남쪽에서 경인선과 경부선은 37도까지 엇갈린다.
            let lean = near.iter().find_map(|(e, near)| {
                let near = near.iter().filter(|(q, _)| (q[1] - l[1]).abs() < 0.2).map(|(q, _)| q[0] - l[0]).filter(|x| x.abs() < 0.5);
                near.min_by(|a, b| a.abs().total_cmp(&b.abs())).map(|x| x / e)
            });
            let lean = lean.unwrap_or(0.);
            let found = rails[i + 1..].iter().find(|(r, other)| {
                (by == 0 || *one || *other) && ((r[0] - l[0]) / 1f64.hypot(lean) - gauge).abs() < 0.05 && (r[1] - l[1]).abs() < 0.34
            });
            pairs.extend(found.map(|(r, _)| (*l, *r, lean)));
        }
    }
    let mut out: Vec<Road> = vec![];
    for (l, r, lean) in pairs {
        let (x, y) = ((l[0] + r[0]) / 2., (l[1] + r[1]) / 2.);
        if x.abs() > NEAR + 5. {
            continue;
        }
        // 상판의 이음매에 걸린 단면은 빈 것으로 보인다. 앞뒤 60 cm까지 본다. 한강철교는 거더 위에 0.673 m마다 놓인
        // 침목(폭 0.22 m)뿐이라, 셋만 짚으면 70 m마다 침목 사이에 든다. 어느 침목에든 닿게 15 cm마다 본다.
        let under: Vec<_> = [0., -0.15, 0.15, -0.3, 0.3, -0.45, 0.45, -0.6, 0.6].iter().flat_map(|e| built.across(d + e, |m| m != Mat::CHROME && m != Mat::STEEL)).collect();
        let spans_at = |x: f64, low: f64, high: f64| {
            under.iter().any(|[a, b]| a[0] <= x && b[0] >= x && (a[1] + b[1]) / 2. > y + low && (a[1] + b[1]) / 2. < y + high)
        };
        let spans = |low: f64, high: f64| spans_at(x, low, high);
        // 구로의 고가는 거더 둘이라 가운데가 비어 있고, 땅 위의 노반은 레일 밑 6.5 m까지 속이 차 있다.
        let deck = [0., -1.52, 1.52].into_iter().any(|e| spans_at(x + e, -3., -1.)) && !spans(-6.9, -3.2);
        let p = c.place(d, x * c.layout_sign(d), 0.);
        let q = c.place(d + 1., (x + lean) * c.layout_sign(d), 0.);
        let long = (q.x - p.x).hypot(q.z - p.z);
        out.push(Road { at: [p.x, p.y + y, p.z], head: [(q.x - p.x) / long, (q.z - p.z) / long], d, x, bed: spans(-1., -0.2), deck });
    }
    out
}
impl Scene {
    fn new(name: &'static str, c: Arc<Course>, ground: Arc<dyn Land>, kit: &Arc<Surfaces>) -> Self {
        let reach = reach(&c);
        let mut out = Self { name, reach, ground, roads: vec![], cells: HashMap::new(), c };
        let mut found: Vec<Road> = vec![];
        for i in (reach[0] / SECTION) as usize..=(reach[1] / SECTION) as usize {
            let (a, z) = (i as f64 * SECTION, out.c.length.min((i + 1) as f64 * SECTION));
            if z - a < STEP {
                continue;
            }
            let model = track_section(&out.c, kit, a, z).model;
            // 구로의 갈림은 선로마다 제 길이로 토막을 나누어, 같은 단면의 선로가 80 m까지 앞뒤의 토막에 들어 있다.
            let near = out.c.stations.iter().any(|s| s.stop.code == "141" && (a - s.d).abs() < 1400.);
            for shift in if near { vec![0., -1., 1., -2., 2.] } else { vec![0.] } {
                let (from, to) = (a + shift * SECTION, z + shift * SECTION);
                if from < 0. || to > out.c.length {
                    continue;
                }
                let built = Stretch::new(&model, &out.c, from, to);
                for k in 0..((to - from) / STEP) as usize {
                    let d = from + STEP / 2. + k as f64 * STEP;
                    if out.sees(d) {
                        found.extend(roads(&out.c, &built, d));
                    }
                }
            }
        }
        // 토막의 끝이 겹쳐 두 번 읽힌 선로는 하나만 남긴다.
        found.sort_by(|p, q| p.d.total_cmp(&q.d).then(p.x.total_cmp(&q.x)));
        for r in found {
            match out.roads.iter_mut().rev().take_while(|q| q.d == r.d).find(|q| (q.x - r.x).abs() < 0.1 && (q.at[1] - r.at[1]).abs() < 0.1) {
                Some(q) => (q.bed, q.deck) = (q.bed || r.bed, q.deck || r.deck),
                None => out.roads.push(r),
            }
        }
        for (i, r) in out.roads.iter().enumerate() {
            out.cells.entry(cell(r.at[0], r.at[2])).or_default().push(i);
        }
        out
    }
    fn sees(&self, d: f64) -> bool {
        (self.reach[0]..=self.reach[1]).contains(&d) && !self.c.tunnel(d)
    }
    /// 이 장면의 열차 옆에서 보이는 자리인가.
    fn beside(&self, p: [f64; 3], guess: f64) -> bool {
        let d = settle(&self.c, guess, p[0], p[2]);
        let q = self.c.frame(d);
        self.sees(d) && (p[0] - q.x).hypot(p[2] - q.z) < NEAR
    }
    fn find(&self, r: &Road) -> Option<&Road> {
        let (i, j) = cell(r.at[0], r.at[2]);
        let near = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))).filter_map(|k| self.cells.get(&k)).flatten();
        let off = |q: &Road| {
            let (x, z) = (r.at[0] - q.at[0], r.at[2] - q.at[2]);
            [(x * q.head[0] + z * q.head[1]).abs(), (z * q.head[0] - x * q.head[1]).abs()]
        };
        let here = near.map(|i| &self.roads[*i]).filter(|q| {
            let [along, across] = off(q);
            along <= STEP * 0.8 && across < SAME && (q.at[1] - r.at[1]).abs() < LEVEL
        });
        here.min_by(|p, q| off(p)[0].total_cmp(&off(q)[0]))
    }
    /// 가장 가까운 다른 선로까지 옆으로, 위로 얼마인가. 선로가 없는지, 다른 자리나 높이에 있는지를 가린다.
    fn nearest(&self, r: &Road, seen: &HashMap<(i32, i32), Vec<SideTrack>>) -> String {
        let (i, j) = cell(r.at[0], r.at[2]);
        let near = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))).filter_map(|k| self.cells.get(&k)).flatten();
        let own = near.map(|i| &self.roads[*i]).filter_map(|q| {
            let (x, z) = (r.at[0] - q.at[0], r.at[2] - q.at[2]);
            let (along, across) = ((x * q.head[0] + z * q.head[1]).abs(), (z * q.head[0] - x * q.head[1]).abs());
            (along <= STEP * 0.8).then_some((across, q.at[1] - r.at[1]))
        });
        let mapped = seen.values().flatten().map(|t| {
            let (dx, dz) = (t.u - t.x, t.v - t.z);
            let f = (((r.at[0] - t.x) * dx + (r.at[2] - t.z) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
            ((t.x + dx * f - r.at[0]).hypot(t.z + dz * f - r.at[2]), t.y + (t.h - t.y) * f - r.at[1])
        });
        let show = |found: Option<(f64, f64)>| found.map_or("없음".into(), |(x, y)| format!("옆 {x:.1} 위 {y:+.1}"));
        // 높이만 다른 선로를 먼저 찾는다.
        let off = |p: &(f64, f64)| p.0 + p.1.abs() * 0.2;
        let (own, mapped) = (own.min_by(|a, b| off(a).total_cmp(&off(b))), mapped.min_by(|a, b| off(a).total_cmp(&off(b))));
        format!("가까운 것 {}, 배경 {}", show(own), show(mapped))
    }
    /// 지도의 배경 선로로 놓였는가.
    fn mapped(&self, r: &Road, seen: &mut HashMap<(i32, i32), Vec<SideTrack>>) -> bool {
        let (i, j) = ((r.at[0] / 250.).floor() as i32, (r.at[2] / 250.).floor() as i32);
        (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))).any(|k| {
            seen.entry(k).or_insert_with(|| self.ground.background_tracks(k)).iter().any(|t| {
                let (dx, dz) = (t.u - t.x, t.v - t.z);
                let f = (((r.at[0] - t.x) * dx + (r.at[2] - t.z) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                let y = t.y + (t.h - t.y) * f;
                (t.x + dx * f - r.at[0]).hypot(t.z + dz * f - r.at[2]) < 1.5 && (y - r.at[1]).abs() < 2.
            })
        })
    }
}
/// 이어진 자리를 한 줄로 모은다.
struct Run {
    first: Road,
    last: Road,
}
fn collect(rows: &[Road]) -> Vec<Run> {
    let mut runs: Vec<Run> = vec![];
    for r in rows {
        match runs.iter_mut().find(|q| r.d - q.last.d <= 2.5 * STEP && (r.x - q.last.x).abs() < 3.) {
            Some(q) => q.last = *r,
            None => runs.push(Run { first: *r, last: *r }),
        }
    }
    runs.retain(|q| q.last.d - q.first.d + STEP > SHORT);
    runs
}

#[test]
fn every_scene_of_line_one_lays_the_same_roads() {
    let kit = Surfaces::open();
    seoul_port::scene::seoul_facades::load_seoul_trees(&kit);
    let mut scenes: Vec<Scene> = vec![];
    for (name, key, dir) in [("K1 하행", "K1", 1.), ("K1 상행", "K1", -1.), ("K1S 하행", "K1S", 1.), ("K1S 상행", "K1S", -1.), ("K1D 하행", "K1D", 1.), ("K1G 하행", "K1G", 1.), ("K1G 상행", "K1G", -1.)] {
        let (c, ground) = land(key, dir);
        scenes.push(Scene::new(name, c, ground, &kit));
    }
    for (name, c) in ["서울 급행 하행", "서울 급행 상행"].into_iter().zip(seoul_expresses()) {
        let ground = land_of(&c);
        scenes.push(Scene::new(name, c, ground, &kit));
    }
    let mut table: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (i, own) in scenes.iter().enumerate() {
        assert!(own.roads.len() > 100, "{}: 잰 선로 {}", own.name, own.roads.len());
        for (_, other) in scenes.iter().enumerate().filter(|(k, _)| *k != i) {
            let mut tracks = HashMap::new();
            let (mut lost, mut bare, mut unlike) = (vec![], vec![], vec![]);
            // 두 선형의 거리는 역에서 맞춘다.
            let guess = |r: &Road| {
                let far = |s: &&seoul_port::course::Platform| (own.c.frame(s.d).x - r.at[0]).hypot(own.c.frame(s.d).z - r.at[2]);
                let st = own.c.stations.iter().filter(|s| other.c.stations.iter().any(|o| o.stop.code == s.stop.code)).min_by(|a, b| far(a).total_cmp(&far(b)))?;
                let there = other.c.stations.iter().find(|o| o.stop.code == st.stop.code)?;
                Some(there.d + (r.d - st.d) * own.c.dir * other.c.dir)
            };
            for r in own.roads.iter().filter(|r| r.x.abs() < NEAR) {
                if !guess(r).is_some_and(|d| other.beside(r.at, d)) {
                    continue;
                }
                match other.find(r) {
                    None if !other.mapped(r, &mut tracks) => lost.push(*r),
                    None => {}
                    Some(q) if r.bed && !q.bed => bare.push(*r),
                    Some(q) if r.deck && !q.deck => unlike.push(*r),
                    Some(_) => {}
                }
            }
            for (what, rows) in [("선로 없음", lost), ("노반 없음", bare), ("고가나 다리가 아님", unlike)] {
                for run in collect(&rows) {
                    let st = own.c.nearest((run.first.d + run.last.d) / 2.);
                    let [a, z] = [run.first.d, run.last.d].map(|d| (d - st.d) * own.c.dir);
                    let p = run.first.at;
                    table.entry(format!("{} | {what}", other.name)).or_default().push(format!(
                        "{} {a:+.0}~{z:+.0} m, 옆 {:+.1} m, 높이 {:.1} m [{:.0}, {:.0}]: {}에는 있음 ({})",
                        st.stop.name, run.first.x, p[1], p[0], p[2], own.name, other.nearest(&run.first, &tracks)
                    ));
                }
            }
        }
    }
    for (what, rows) in &table {
        println!("== {what}: {}곳", rows.len());
        rows.iter().for_each(|row| println!("  {row}"));
    }
    let lost: usize = table.iter().filter(|(what, _)| !what.ends_with("아님")).map(|(_, rows)| rows.len()).sum();
    assert_eq!(lost, 0, "한 장면에만 있는 선로나 노반");
}
