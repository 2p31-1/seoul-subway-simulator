//! 지하철 출구의 문턱에서 보도까지 걸어 나갈 수 있는지 본다. 출구를 실제로 만든 삼각형과 땅,
//! 보도의 높이를 0.25 m 칸에 담고, 한 걸음에 0.25 m까지만 오르내리며 길을 찾는다. 보도가
//! 가까이 없으면 출구에서 6 m 떨어진 땅까지 간다. 나무, 가로등, 건물은 보지 않는다.
//! 길이 끊긴 곳은 둘레의 도로 칸을 실제로 지어 다시 걷는다. 보도 옆의 풀 비탈이 거기에 있다.
//! `PLACES=all cargo test --release -p seoul-port --test ground -- exits --nocapture`
use super::{Built, land, lines};
use seoul_port::material::Surfaces;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::{Land, Surface};
use seoul_port::scene::road_grade::Clear;
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::seoul_land::SeoulLand;
use seoul_port::scene::seoul_roads::{RoadTile, StreetSource};
use seoul_port::scene::stations::exit_form::{exit_form, steps_reach};
use seoul_port::scene::stations::exit_walk::exit_walks;
use seoul_port::scene::street_finish::Streets;
use seoul_port::scene::subway_entrances::{Entry, entrances, exit_plates, exit_treads, opens, subway_entrances};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock};

const CELL: f64 = 0.25;
/// 문 앞을 중심으로 살피는 칸의 수(한쪽).
const REACH: i32 = 44;
/// 한 걸음에 오르내릴 수 있는 높이.
const STEP: f64 = 0.25;
/// 보도를 찾는 거리.
const NEAR: f64 = 8.;
/// 사람의 키와, 발목 높이의 것을 넘어서는 높이.
const BODY: [f64; 2] = [0.45, 1.7];

/// 문턱에서 걸어 나온 결과.
#[derive(Debug, PartialEq)]
enum Walk {
    Free,
    /// 문턱에 설 자리가 없다.
    Buried,
    /// 보도까지 길이 끊겼다. 닿은 가장 가까운 거리와 거기서 남은 높이.
    Stopped(f64, f64),
}

struct Site<'a> {
    levels: HashMap<(i32, i32), Vec<f64>>,
    land: &'a SeoulLand,
    middle: [f64; 2],
}
impl<'a> Site<'a> {
    fn new(land: &'a SeoulLand, built: &[&Built], middle: [f64; 2]) -> Self {
        let mut levels: HashMap<(i32, i32), Vec<f64>> = HashMap::new();
        let cell = |p: f64, m: f64| ((p - m) / CELL).round() as i32;
        let wide = f64::from(REACH) * CELL;
        for t in built.iter().flat_map(|b| &b.0) {
            let p = t.map(|p| p.map(f64::from));
            let apart = |k: usize, m: f64| p.iter().all(|p| p[k] < m - wide) || p.iter().all(|p| p[k] > m + wide);
            if apart(0, middle[0]) || apart(2, middle[1]) {
                continue;
            }
            let far = |a: usize, b: usize| (0..3).map(|k| (p[a][k] - p[b][k]).powi(2)).sum::<f64>().sqrt();
            let n = (far(0, 1).max(far(1, 2)).max(far(2, 0)) / 0.12).ceil().clamp(1., 400.) as i32;
            for i in 0..=n {
                for j in 0..=n - i {
                    let (u, v) = (f64::from(i) / f64::from(n), f64::from(j) / f64::from(n));
                    let q: [f64; 3] = std::array::from_fn(|k| p[0][k] + (p[1][k] - p[0][k]) * u + (p[2][k] - p[0][k]) * v);
                    let at = (cell(q[0], middle[0]), cell(q[2], middle[1]));
                    if at.0.abs() <= REACH && at.1.abs() <= REACH {
                        levels.entry(at).or_default().push(q[1]);
                    }
                }
            }
        }
        for i in -REACH..=REACH {
            for j in -REACH..=REACH {
                let [x, z] = [middle[0] + f64::from(i) * CELL, middle[1] + f64::from(j) * CELL];
                let list = levels.entry((i, j)).or_default();
                list.extend([land.ground(x, z), land.paving(x, z)].into_iter().filter(|y| y.is_finite()));
                list.sort_by(f64::total_cmp);
                list.dedup_by(|a, b| (*a - *b).abs() < 0.02);
            }
        }
        Self { levels, land, middle }
    }
    fn place(&self, (i, j): (i32, i32)) -> [f64; 2] {
        [self.middle[0] + f64::from(i) * CELL, self.middle[1] + f64::from(j) * CELL]
    }
    fn at(&self, at: (i32, i32)) -> &[f64] {
        self.levels.get(&at).map_or(&[], Vec::as_slice)
    }
    /// 여기 서면 둘레 한 칸에 몸에 걸리는 것이 없는가.
    fn stands(&self, (i, j): (i32, i32), y: f64) -> bool {
        let clear = |list: &[f64]| !list.iter().any(|q| *q > y + BODY[0] && *q < y + BODY[1]);
        (i - 1..=i + 1).all(|i| (j - 1..=j + 1).all(|j| clear(self.at((i, j))))) && !self.at((i, j)).iter().any(|q| *q > y + 0.03 && *q <= y + BODY[0])
    }
    fn walk(&self, start: (i32, i32), top: f64) -> Walk {
        self.reached(start, top).0
    }
    /// 걸은 결과와 닿은 칸들.
    fn reached(&self, start: (i32, i32), top: f64) -> (Walk, HashMap<(i32, i32), f64>) {
        let mut trod = HashMap::new();
        let first = self.at(start).iter().copied().filter(|y| *y < top).rev().find(|y| self.stands(start, *y));
        let Some(first) = first else { return (Walk::Buried, trod) };
        let away = |(i, j): (i32, i32)| f64::from(i - start.0).hypot(f64::from(j - start.1)) * CELL;
        let paved: Vec<((i32, i32), f64)> = self
            .levels
            .keys()
            .filter(|k| away(**k) < NEAR)
            .filter_map(|k| {
                let [x, z] = self.place(*k);
                Some((*k, self.land.paving(x, z))).filter(|p| p.1.is_finite())
            })
            .collect();
        let pavement: HashMap<_, _> = paved.iter().copied().collect();
        let mut seen: HashSet<((i32, i32), i64)> = HashSet::new();
        let mut open = vec![(start, first)];
        let mut nearest = (f64::INFINITY, 0.);
        while let Some((at, y)) = open.pop() {
            if !seen.insert((at, (y * 50.).round() as i64)) {
                continue;
            }
            trod.insert(at, y);
            let [x, z] = self.place(at);
            let done = match paved.is_empty() {
                true => away(at) > 6. && (y - self.land.ground(x, z)).abs() < 0.3,
                false => pavement.get(&at).is_some_and(|top| (top - y).abs() < 0.1),
            };
            if done {
                return (Walk::Free, trod);
            }
            for (k, top) in &paved {
                let far = f64::from(k.0 - at.0).hypot(f64::from(k.1 - at.1)) * CELL;
                if far < nearest.0 {
                    nearest = (far, top - y);
                }
            }
            for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = (at.0 + di, at.1 + dj);
                for q in self.at(next) {
                    if (q - y).abs() <= STEP && self.stands(next, *q) {
                        open.push((next, *q));
                    }
                }
            }
        }
        (Walk::Stopped(nearest.0, nearest.1), trod)
    }
}

#[test]
fn people_walk_from_every_exit_to_the_pavement() {
    let mut seen = HashSet::new();
    let mut failed = vec![];
    let mut count = 0;
    for key in lines(&["K1", "K2", "K3", "K4", "K5", "K6", "K7", "K8", "K9", "Kc", "Ki"]) {
        let (c, land) = land(&key, 1.);
        let kit = Surfaces::open();
        load_seoul_trees(&kit);
        let envelope = land.envelope.clone();
        let clearance: Arc<Clear> = Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r));
        let source = StreetSource { course: c.clone(), kit: kit.clone(), land: land.clone(), clearance, grade: land.grade.clone() };
        // 출구 둘레의 도로 칸 아홉.
        let around = |e: &Entry| -> Vec<Built> {
            let (i, j) = ((e.x / 250.).floor() as i32, (e.z / 250.).floor() as i32);
            let cells: HashSet<(i32, i32)> = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))).collect();
            let streets = Streets { roads: land.roads.clone(), tiles: Arc::new(cells.clone()) };
            let made = cells.into_iter().flat_map(|cell| {
                let mut grove = Batch::new(&c, &kit, "");
                grove.streets = Some(streets.check());
                let tile = RoadTile::new(&source, &grove, cell, &streets);
                [Built::new(&tile.pavement), Built::new(&tile.street)]
            });
            made.collect()
        };
        let mut tiles: HashMap<(i32, i32), Vec<&Entry>> = HashMap::new();
        for e in entrances() {
            let near = c.stations.iter().any(|s| {
                let p = c.frame(s.d);
                (p.x - e.x).hypot(p.z - e.z) < 260.
            });
            // 고가의 계단(뚝섬 7)처럼 다른 데서 통째로 짓는 출구는 표의 자리에 문이 없다.
            if near && opens(&*land, &c.line.code, e) && seen.insert((e.x.to_bits(), e.z.to_bits())) {
                tiles.entry(((e.x / 176.).floor() as i32, (e.z / 176.).floor() as i32)).or_default().push(e);
            }
        }
        for (tile, list) in tiles {
            // 출구에서 보도까지 이어지는 바닥도 게임처럼 함께 놓는다.
            let cell = |i: i32| ((f64::from(i) + 0.5) * 176. / 250.).floor() as i32;
            let cells: HashSet<(i32, i32)> = (-2..=2).flat_map(|a| (-2..=2).map(move |b| (cell(tile.0) + a, cell(tile.1) + b))).collect();
            let road = Streets { roads: land.roads.clone(), tiles: Arc::new(cells) }.check();
            let mut b = Batch::new(&c, &kit, "Entrances");
            b.streets = Some(road.clone());
            subway_entrances(&b, &*land, tile);
            exit_walks(&b, &*land, tile, &|_, _| f64::NEG_INFINITY, &road);
            let built = Built::new(&b.finish());
            for e in list {
                // 선로 위나 벼랑에는 출구를 만들지 않는다.
                let Some([_, high]) = seoul_port::scene::subway_entrances::entrance_levels(&*land, e) else { continue };
                count += 1;
                let (s, co) = e.yaw.sin_cos();
                let v = -e.length / 2. - 0.3;
                let door = [e.x + s * v, e.z + co * v];
                // 문의 가운데에 손잡이가 선 출구(구산 4, 응암 3)가 있어 그 양옆에서도 걸어 나와 본다.
                let starts = [0., -0.25, 0.25].map(|k| [co, -s].map(|way| (way * e.width * k / CELL).round() as i32));
                let walk = |site: &Site| {
                    let mut all: Vec<Walk> = starts.iter().map(|[i, j]| site.walk((*i, *j), high + 1.5)).collect();
                    let free = all.iter().position(|w| *w == Walk::Free).unwrap_or(0);
                    all.swap_remove(free)
                };
                let mut site = Site::new(&land, &[&built], door);
                let mut found = walk(&site);
                if found != Walk::Free {
                    let streets = around(e);
                    site = Site::new(&land, &std::iter::once(&built).chain(&streets).collect::<Vec<_>>(), door);
                    let again = walk(&site);
                    println!("  다시 걸음 {} {}: {found:.2?} -> {again:.2?}", e.station, e.exit);
                    found = again;
                }
                if found == Walk::Buried {
                    // 문 앞 1.5 m 안에서 문턱 둘레에 있는 것의 높이(문턱에서 잼). 무엇이 막는지 찾을 때 본다.
                    let near = (-6..=6).flat_map(|i| (-6..=6).map(move |j| (i, j)));
                    let mut around: Vec<i32> = near.flat_map(|k| site.at(k)).map(|y| ((y - high) * 10.).round() as i32).filter(|y| (-10..25).contains(y)).collect();
                    around.sort_unstable();
                    around.dedup();
                    println!("  설 자리 없음 {} {}: 발치의 높이 {:.1?}, 둘레 {:.1?}", e.station, e.exit, site.at((0, 0)).iter().map(|y| y - high).collect::<Vec<_>>(), around.iter().map(|y| f64::from(*y) / 10.).collect::<Vec<_>>());
                }
                if found != Walk::Free {
                    // 끊긴 자리를 찾을 단면. 입구의 가운데와 두 옆에서 앞으로, 그리고 앞 0.9 m에서 옆으로. 높이는 문턱 밑의 땅에서 잰다.
                    let ground = seoul_port::scene::subway_entrances::threshold(&*land, e).unwrap_or(high);
                    println!("  단면 {} {}: 문턱 {:.2}, 올린 바닥 {high:.2}, 땅 {:.2}", e.station, e.exit, ground, land.ground(e.x, e.z));
                    let ways = [("앞", [0., 0.], [0., -1.]), ("앞-", [-e.width / 2., 0.], [0., -1.]), ("앞+", [e.width / 2., 0.], [0., -1.]), ("옆-", [0., -0.6], [-1., 0.]), ("옆+", [0., -0.6], [1., 0.])];
                    for (name, from, out) in ways {
                        let row: Vec<String> = (0..14)
                            .map(|i| {
                                let d = f64::from(i) * 0.5;
                                let (u, w) = (from[0] + out[0] * d, v + from[1] + out[1] * d);
                                let (x, z) = (e.x + co * u + s * w, e.z - s * u + co * w);
                                let k = [(x, 0), (z, 1)].map(|(p, a)| ((p - site.middle[a]) / CELL).round() as i32);
                                let list: Vec<String> = site.at((k[0], k[1])).iter().map(|y| y - high).filter(|y| y.abs() < 4.).map(|y| format!("{y:.2}")).collect();
                                let paved = land.paving(x, z);
                                format!("{}{}", list.join("/"), if paved.is_finite() { format!("(보도 {:.2})", paved - high) } else { String::new() })
                            })
                            .collect();
                        println!("    {name} {}", row.join(" | "));
                    }
                    // 위에서 본 7 m 둘레. 닿은 자리는 높이(cm), 못 닿은 보도는 P와 높이, 나머지는 땅의 높이. 북쪽이 위.
                    let (_, trod) = site.reached((0, 0), high + 1.5);
                    let cm = |y: f64| ((y - high) * 100.).round();
                    println!("    지도 {} {}: 입구는 ({:.2}, {:.2})쪽을 본다", e.station, e.exit, -s, -co);
                    for j in (-28..=28).step_by(2) {
                        let row = (-28..=28).step_by(2).map(|i| {
                            let [x, z] = site.place((i, j));
                            let paved = land.paving(x, z);
                            match trod.get(&(i, j)) {
                                Some(y) => format!("{:>5}", cm(*y)),
                                None if paved.is_finite() => format!("{:>5}", format!("P{}", cm(paved))),
                                None => format!("{:>5}", format!("g{}", cm(land.ground(x, z)))),
                            }
                        });
                        println!("    {}", row.collect::<String>());
                    }
                    failed.push(format!("{key} {} {} {found:.2?}", e.station, e.exit));
                }
            }
        }
    }
    failed.sort();
    println!("출구 {count}곳, 길이 끊긴 곳 {}", failed.len());
    failed.iter().for_each(|f| println!("  {f}"));
    assert!(failed.is_empty(), "보도까지 걸어 나갈 수 없는 출구 {}곳", failed.len());
}

/// 위에서 본 바닥. 0.5 m 칸마다 그 위를 지나는 삼각형을 적어 둔다.
struct Sheet<'a> {
    built: &'a Built,
    cells: HashMap<(i32, i32), Vec<usize>>,
}
impl<'a> Sheet<'a> {
    const WIDE: f32 = 0.5;
    fn new(built: &'a Built) -> Self {
        let mut cells: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
        for (n, t) in built.0.iter().enumerate() {
            let span = |k: usize| {
                let (low, high) = t.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), p| (a.min(p[k]), b.max(p[k])));
                (low / Self::WIDE).floor() as i32..=(high / Self::WIDE).floor() as i32
            };
            for i in span(0) {
                for j in span(2) {
                    cells.entry((i, j)).or_default().push(n);
                }
            }
        }
        Self { built, cells }
    }
    fn heights(&self, x: f64, z: f64) -> impl Iterator<Item = f64> {
        let key = [x, z].map(|v| (v / f64::from(Self::WIDE)).floor() as i32);
        let list = self.cells.get(&(key[0], key[1])).map_or(&[][..], Vec::as_slice);
        list.iter().filter_map(move |n| height(self.built.0[*n], x, z))
    }
    /// 이 자리의 가장 높은 면. 없으면 -∞.
    fn top(&self, x: f64, z: f64) -> f64 {
        self.heights(x, z).fold(f64::NEG_INFINITY, f64::max)
    }
    /// 이 자리의 이 높이에 면이 있는가.
    fn has(&self, x: f64, z: f64, y: f64) -> bool {
        self.heights(x, z).any(|h| (h - y).abs() < 0.02)
    }
}
fn height(t: [[f32; 3]; 3], x: f64, z: f64) -> Option<f64> {
    let [a, b, c] = t.map(|p| p.map(f64::from));
    let area = |p: [f64; 3], q: [f64; 3], x: f64, z: f64| (q[0] - p[0]) * (z - p[2]) - (q[2] - p[2]) * (x - p[0]);
    let all = area(a, b, c[0], c[2]);
    if all.abs() < 1e-5 {
        return None;
    }
    let part = [area(b, c, x, z), area(c, a, x, z), area(a, b, x, z)].map(|v| v / all);
    part.iter().all(|v| *v > -1e-3).then_some(part[0] * a[1] + part[1] * b[1] + part[2] * c[1])
}

/// 출구의 앞바닥, 거기서 이어지는 보도, 길의 보도가 한 바닥으로 이어지는지 모든 출구에서 잰다.
/// 구멍은 양쪽이 1 m 안에서 다시 포장인데 그 자리만 포장이 없거나 땅이 솟은 곳이다. 턱은 0.2 m
/// 떨어진 두 자리의 높이가 0.15 m 넘게 다른 곳이다(문턱으로 오르는 비탈보다 가파름). 점자블록은
/// 바닥에 묻히지 않아야 한다. 디딤판은 발치의 계단, 옆 보도로 가는 계단, 난간 있는 앞바닥에서 내려가는
/// 계단의 것이며, 둘레의 바닥이나 보도, 땅이 그 위로 올라오지 않아야 한다. 사진 한 장이 아니라 만든 삼각형을 잰다.
#[derive(Default)]
struct Faults {
    holes: Vec<String>,
    edges: Vec<String>,
    sunk: Vec<String>,
    /// 묻힌 디딤판.
    buried: Vec<String>,
    /// 규칙이 아는 자리에 그려지지 않은 디딤판.
    missing: Vec<String>,
    measured: usize,
    treads: usize,
    /// 에스컬레이터 발판의 자리.
    plates: usize,
}
/// 모든 출구를 짓는 데 오래 걸려, 두 시험이 한 번 잰 것을 나누어 본다.
static FAULTS: LazyLock<Faults> = LazyLock::new(measure);
fn told(what: &str, list: &[String]) {
    println!("{what} {}곳", list.len());
    list.iter().for_each(|f| println!("  {f}"));
}

#[test]
fn the_paving_round_every_exit_is_one_floor() {
    let Faults { holes, edges, sunk, measured, .. } = &*FAULTS;
    for (what, list) in [("구멍", holes), ("턱", edges), ("묻힌 점자블록", sunk)] {
        told(what, list);
    }
    let all = entrances().filter(|e| !e.above).count();
    println!("땅의 출구 {all}곳 가운데 {measured}곳을 잼(나머지는 역이 따로 짓거나 어느 노선의 역에서도 260 m보다 멂)");
    assert!(*measured > 0);
    assert!(holes.is_empty() && edges.is_empty() && sunk.is_empty(), "구멍 {}, 턱 {}, 묻힌 점자블록 {}", holes.len(), edges.len(), sunk.len());
}
/// 디딤판이나 에스컬레이터의 발판이 바닥에 0.03 m 넘게 묻힌 출구가 없는지 모든 출구에서 잰다.
#[test]
fn no_floor_covers_the_steps_of_an_exit() {
    let Faults { buried, missing, measured, treads, plates, .. } = &*FAULTS;
    told("묻힌 디딤판", buried);
    told("그려지지 않은 디딤판", missing);
    println!("출구 {measured}곳에서 디딤판의 자리 {treads}곳과 에스컬레이터 발판의 자리 {plates}곳을 잼");
    assert!(*treads > 0 && *plates > 0);
    assert!(buried.is_empty() && missing.is_empty(), "묻힌 디딤판 {}, 그려지지 않은 디딤판 {}", buried.len(), missing.len());
}

fn measure() -> Faults {
    const GRID: f64 = 0.2;
    const GAP: i32 = 5;
    const JUMP: f64 = 0.15;
    let mut seen = HashSet::new();
    let (mut holes, mut edges, mut sunk, mut buried, mut missing, mut treads, mut plates) = (vec![], vec![], vec![], vec![], vec![], 0, 0);
    // 갈라진 노선까지 모두. 한 출구는 처음 만난 노선에서 한 번만 잰다.
    let every: Vec<String> = super::FILES.net.iter().map(|l| l.code.to_string()).collect();
    for key in lines(&every.iter().map(String::as_str).collect::<Vec<_>>()) {
        // 땅을 짓는 데 오래 걸리므로 새로 잴 출구가 있는 노선만 짓는다.
        let (plan, tracks) = seoul_port::seoul::network::departure(&super::db(), &key, 0, 1., None, None);
        let c = Arc::new(seoul_port::course::Course::new(&plan.line, 1., &tracks));
        let near = |e: &Entry| c.stations.iter().any(|s| { let p = c.frame(s.d); (p.x - e.x).hypot(p.z - e.z) < 260. });
        if !entrances().any(|e| !e.above && !seen.contains(&(e.x.to_bits(), e.z.to_bits())) && near(e)) {
            continue;
        }
        let (_, land) = land(&key, 1.);
        let kit = Surfaces::open();
        load_seoul_trees(&kit);
        let mut tiles: HashMap<(i32, i32), Vec<&Entry>> = HashMap::new();
        for e in entrances().filter(|e| near(e) && !e.above) {
            if seoul_port::scene::subway_entrances::opens(&*land, &c.line.code, e) && seen.insert((e.x.to_bits(), e.z.to_bits())) {
                tiles.entry(((e.x / 176.).floor() as i32, (e.z / 176.).floor() as i32)).or_default().push(e);
            }
        }
        for (tile, list) in tiles {
            let cell = |i: i32| ((f64::from(i) + 0.5) * 176. / 250.).floor() as i32;
            let cells: HashSet<(i32, i32)> = (-2..=2).flat_map(|a| (-2..=2).map(move |b| (cell(tile.0) + a, cell(tile.1) + b))).collect();
            let road = Streets { roads: land.roads.clone(), tiles: Arc::new(cells) }.check();
            let mut b = Batch::new(&c, &kit, "Exits");
            b.streets = Some(road.clone());
            subway_entrances(&b, &*land, tile);
            exit_walks(&b, &*land, tile, &|_, _| f64::NEG_INFINITY, &road);
            let model = b.finish();
            let blocks = Built::of(&model, |m| m == seoul_port::scene::street_finish::SIDEWALK || m == seoul_port::scene::stations::lot::WALK_BLOCK.0);
            let guide = Built::of(&model, |m| m == seoul_port::material::Mat::RIBS || m == seoul_port::material::Mat::BUMPS);
            let stone = Built::of(&model, |m| m == seoul_port::material::Mat::BASE);
            let (sheet, stone) = (Sheet::new(&blocks), Sheet::new(&stone));
            // 출구가 선 자리와 그 앞의 계단, 다른 출구의 자리는 바닥이 아니다.
            let mouth = |x: f64, z: f64| {
                seoul_port::scene::subway_entrances::entrances_near(x, z).any(|o| {
                    let ((s, co), (dx, dz)) = (o.yaw.sin_cos(), (x - o.x, z - o.z));
                    let (u, v) = (dx * co - dz * s, dx * s + dz * co);
                    let steps = steps_reach(o, exit_form(o).steps);
                    u.abs() < o.width / 2. + if steps > 0. { 0.5 } else { 0.05 } && v > -o.length / 2. - steps - 0.05 && v < o.length / 2. + 0.05
                })
            };
            let floor = |x: f64, z: f64| {
                let top = sheet.top(x, z).max(land.paving(x, z));
                Some(top).filter(|y| y.is_finite() && *y > land.ground(x, z) - 0.01)
            };
            for e in list {
                let (s, co) = e.yaw.sin_cos();
                let [left, right, ahead, rear] = e.apron;
                let n = |d: f64| (d / GRID).ceil() as i32;
                let (us, vs) = (-n(e.width / 2. + left + 2.5)..=n(e.width / 2. + right + 2.5), -n(e.length / 2. + ahead + 2.5)..=n(e.length / 2. + rear + 2.));
                let at = |i: i32, j: i32| {
                    let (u, v) = (f64::from(i) * GRID, f64::from(j) * GRID);
                    (e.x + co * u + s * v, e.z - s * u + co * v)
                };
                // 디딤판이 있는 자리도 바닥이 아니다.
                let steps = exit_treads(&*land, e);
                let stairs = |x: f64, z: f64| steps.iter().any(|p| (p.x - x).hypot(p.z - z) < 0.35);
                let mut map: HashMap<(i32, i32), Option<f64>> = HashMap::new();
                for i in us.clone() {
                    for j in vs.clone() {
                        let (x, z) = at(i, j);
                        if !mouth(x, z) && !stairs(x, z) && !road(x, z, 0.1) {
                            map.insert((i, j), floor(x, z));
                        }
                    }
                }
                let paved = |i: i32, j: i32| map.get(&(i, j)).copied().flatten();
                let (mut hole, mut edge) = ((0, [0.; 2]), (0, 0_f64, [0.; 2]));
                for (&(i, j), y) in &map {
                    let (x, z) = at(i, j);
                    let Some(y) = y else {
                        let shut = land.water(x, z) || land.on_track(x, z, 1., 1., 0.);
                        let between = |di: i32, dj: i32| [-1, 1].iter().all(|way| (1..=GAP).any(|k| paved(i + di * k * way, j + dj * k * way).is_some()));
                        if !shut && (between(1, 0) || between(0, 1)) {
                            hole = (hole.0 + 1, [x, z]);
                        }
                        continue;
                    };
                    for (di, dj) in [(1, 0), (0, 1)] {
                        if let Some(q) = paved(i + di, j + dj).filter(|q| (q - y).abs() > JUMP) {
                            let more = (q - y).abs();
                            edge = (edge.0 + 1, edge.1.max(more), if more > edge.1 { [x, z] } else { edge.2 });
                        }
                    }
                }
                let name = format!("{key} {} {}", e.station, e.exit);
                if hole.0 > 2 {
                    holes.push(format!("{name}: {:.2} m², {:.1?}", f64::from(hole.0) * GRID * GRID, hole.1));
                }
                if edge.0 > 2 {
                    edges.push(format!("{name}: {:.1} m, 가장 높은 턱 {:.2} m, {:.1?}", f64::from(edge.0) * GRID, edge.1, edge.2));
                }
                let mut deep = (0, 0_f64);
                for t in &guide.0 {
                    let mid = |k: usize| (f64::from(t[0][k]) + f64::from(t[1][k]) + f64::from(t[2][k])) / 3.;
                    let (x, y, z) = (mid(0), mid(1), mid(2));
                    if (x - e.x).hypot(z - e.z) > e.length / 2. + ahead + 4. || mouth(x, z) {
                        continue;
                    }
                    let under = floor(x, z).map_or(0., |top| top - y);
                    if under > 0.002 && under < 0.5 {
                        deep = (deep.0 + 1, deep.1.max(under));
                    }
                }
                if deep.0 > 0 {
                    sunk.push(format!("{name}: 조각 {}개, {:.3} m", deep.0, deep.1));
                }
                let mut plate = 0_f64;
                for p in exit_plates(&*land, e) {
                    plates += 1;
                    plate = plate.max(sheet.top(p.x, p.z).max(land.paving(p.x, p.z)).max(land.ground(p.x, p.z)) - p.y);
                }
                if plate > 0.03 {
                    buried.push(format!("{name}: 에스컬레이터의 발판, {plate:.2} m"));
                }
                let (mut under, mut absent) = ((0, 0_f64, [0.; 2]), 0);
                for p in &steps {
                    treads += 1;
                    let most = sheet.top(p.x, p.z).max(land.paving(p.x, p.z)).max(land.ground(p.x, p.z)) - p.y;
                    if most > 0.03 {
                        under = (under.0 + 1, under.1.max(most), if most > under.1 { [p.x, p.z] } else { under.2 });
                    }
                    absent += usize::from(!stone.has(p.x, p.z, p.y));
                }
                if under.0 > 0 {
                    buried.push(format!("{name}: 자리 {}곳, 가장 깊은 곳 {:.2} m, {:.1?}", under.0, under.1, under.2));
                }
                if absent > 0 {
                    missing.push(format!("{name}: 자리 {absent}곳"));
                }
            }
        }
    }
    for list in [&mut holes, &mut edges, &mut sunk, &mut buried, &mut missing] {
        list.sort();
    }
    Faults { holes, edges, sunk, buried, missing, measured: seen.len(), treads, plates }
}
