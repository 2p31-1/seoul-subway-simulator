//! 도로와 차가 철로를 뚫지 않는지 본다. 차로마다 2 m 간격으로 가장 큰 차(버스나 트럭)의
//! 상자를 놓고, 실제로 만든 선로, 역, 교량, 측선의 삼각형과 겹치는지 잰다. 길 바닥, 보도,
//! 가로 시설은 거꾸로 그 삼각형이 열차 자리(레일 밑 0.6 m부터 위 4.3 m)에 들어오는지 본다.
//! `PLACES=K1,Kc TABLE=<파일> cargo test --release -p seoul-port --test ground -- traffic --nocapture`
use super::{FILES, land, lines};
use rayon::prelude::*;
use seoul_port::course::Course;
use seoul_port::geom::{Matrix4, Vector3, v3};
use seoul_port::material::{Mat, Surfaces};
use seoul_port::model::{Model, Shape, Topology};
use seoul_port::scene::underpass::{buried, headroom};
use seoul_port::scene::bridges::spans;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::guil::{guil_limits, gyeongin_axes};
use seoul_port::scene::land::{Cell, Land, Surface};
use seoul_port::scene::magok::magok_bridge;
use seoul_port::scene::road_flow::{RoadFlow, vehicle_half};
use seoul_port::scene::road_grade::{Clear, RoadGrade};
use seoul_port::scene::road_network::{Edit, Road, RoadNetwork};
use seoul_port::scene::road_rail::{on_crossing, rail_crossing};
use seoul_port::scene::road_traffic::{TrafficLane, lane_position};
use seoul_port::scene::seoul_bridges::seoul_bridge;
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::seoul_land::SeoulLand;
use seoul_port::scene::seoul_roads::{RoadTile, StreetSource};
use seoul_port::scene::station::Station;
use seoul_port::scene::street_finish::Streets;
use seoul_port::scene::way::{gap_at, side_roads, track_section};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex};

const STEP: f64 = 2.;
/// 레일 밑의 도상과 위의 열차. 전차선은 넣지 않는다.
const WAY: [f64; 2] = [-0.6, 4.3];
const TRAIN: f64 = 1.6;
const TILE: f64 = 4.;
/// 지붕의 장비까지 잰 간선버스의 높이.
const BUS: f64 = 3.4;

/// 기울지 않은 상자. 앞쪽은 (dx, dz)이다.
struct Solid {
    x: f64,
    z: f64,
    dx: f64,
    dz: f64,
    half: [f64; 2],
    y: [f64; 2],
    owner: usize,
}
impl Solid {
    fn corners(&self) -> [[f64; 2]; 4] {
        let [w, l] = self.half;
        [[-w, -l], [w, -l], [w, l], [-w, l]].map(|[q, s]| [self.x + self.dx * s - self.dz * q, self.z + self.dz * s + self.dx * q])
    }
    /// 삼각형을 상자의 여섯 면으로 잘라 남는 것이 있는가.
    fn cuts(&self, triangle: &[Vector3; 3]) -> bool {
        let local = triangle.map(|p| {
            let (x, z) = (p.x - self.x, p.z - self.z);
            [z * self.dx - x * self.dz, p.y, x * self.dx + z * self.dz]
        });
        let bounds = [[-self.half[0], self.half[0]], self.y, [-self.half[1], self.half[1]]];
        let outside = |k: usize| local.iter().all(|p| p[k] <= bounds[k][0]) || local.iter().all(|p| p[k] >= bounds[k][1]);
        if (0..3).any(outside) {
            return false;
        }
        let mut shape = local.to_vec();
        for (k, [low, high]) in bounds.into_iter().enumerate() {
            for (limit, sign) in [(low, 1.), (high, -1.)] {
                let inside = |p: &[f64; 3]| (p[k] - limit) * sign;
                let mut next = vec![];
                for (i, a) in shape.iter().enumerate() {
                    let b = &shape[(i + 1) % shape.len()];
                    let (u, v) = (inside(a), inside(b));
                    if u > 0. {
                        next.push(*a);
                    }
                    if (u > 0.) != (v > 0.) {
                        let t = u / (u - v);
                        next.push(std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t));
                    }
                }
                shape = next;
                if shape.is_empty() {
                    return false;
                }
            }
        }
        true
    }
}
fn tile(x: f64, z: f64) -> Cell {
    ((x / TILE).floor() as i32, (z / TILE).floor() as i32)
}
/// 상자를 4 m 칸에 나눠 담는다.
#[derive(Default)]
struct Solids {
    list: Vec<Solid>,
    bins: HashMap<Cell, Vec<u32>>,
}
impl Solids {
    fn push(&mut self, s: Solid) {
        let corners = s.corners();
        let range = |k: usize| corners.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], p| [a.min(p[k]), b.max(p[k])]);
        let ([x0, x1], [z0, z1]) = (range(0), range(1));
        let (a, b) = (tile(x0, z0), tile(x1, z1));
        let at = self.list.len() as u32;
        for i in a.0..=b.0 {
            for j in a.1..=b.1 {
                self.bins.entry((i, j)).or_default().push(at);
            }
        }
        self.list.push(s);
    }
    fn around(&self, [x0, z0]: [f64; 2], [x1, z1]: [f64; 2]) -> Vec<u32> {
        let (a, b) = (tile(x0, z0), tile(x1, z1));
        let mut out: Vec<u32> = vec![];
        if i64::from(b.0 - a.0 + 1) * i64::from(b.1 - a.1 + 1) > self.bins.len() as i64 {
            return (0..self.list.len() as u32).collect();
        }
        for i in a.0..=b.0 {
            for j in a.1..=b.1 {
                out.extend(self.bins.get(&(i, j)).into_iter().flatten());
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }
    /// 이 모형의 삼각형이 들어온 상자와 그 재질.
    fn pierced(&self, model: &Model) -> HashSet<(u32, Mat)> {
        let mut found = HashSet::new();
        for draw in &model.draws {
            let Shape::Standard(geometry) = &draw.shape else { continue };
            if draw.topology != Topology::Triangles || draw.group.is_some_and(|g| g > 0) || geometry.vertices.is_empty() {
                continue;
            }
            let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
            for v in &geometry.vertices {
                let p = v.p();
                for (k, q) in [p.x, p.y, p.z].into_iter().enumerate() {
                    (lo[k], hi[k]) = (lo[k].min(q), hi[k].max(q));
                }
            }
            let world = model.world(draw.node);
            let places: Vec<Matrix4> = match draw.instances.is_empty() {
                true => vec![world],
                false => draw.instances.iter().map(|i| *Matrix4::new().multiply_matrices(world, i.matrix())).collect(),
            };
            for m in places {
                let (mut a, mut b) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
                for i in 0..8 {
                    let pick = |k: usize| if i >> k & 1 == 0 { lo[k] } else { hi[k] };
                    let mut p = v3(pick(0), pick(1), pick(2));
                    p.apply_matrix4(m);
                    for (k, q) in [p.x, p.y, p.z].into_iter().enumerate() {
                        (a[k], b[k]) = (a[k].min(q), b[k].max(q));
                    }
                }
                let near: Vec<u32> = self.around([a[0], a[2]], [b[0], b[2]]);
                if !near.iter().any(|i| self.list[*i as usize].y[0] < b[1] && self.list[*i as usize].y[1] > a[1]) {
                    continue;
                }
                let points: Vec<Vector3> = geometry.vertices.iter().map(|v| *v.p().apply_matrix4(m)).collect();
                let corners: Vec<usize> = match geometry.indices.is_empty() {
                    true => (0..points.len()).collect(),
                    false => geometry.indices.iter().map(|i| *i as usize).collect(),
                };
                for t in corners.as_chunks::<3>().0 {
                    let t = t.map(|i| points[i]);
                    let least = |f: fn(&Vector3) -> f64| t.iter().map(f).fold(f64::INFINITY, f64::min);
                    let most = |f: fn(&Vector3) -> f64| t.iter().map(f).fold(f64::NEG_INFINITY, f64::max);
                    let (low, high) = (least(|p| p.y), most(|p| p.y));
                    let near = match near.len() {
                        0..=16 => near.clone(),
                        _ => self.around([least(|p| p.x), least(|p| p.z)], [most(|p| p.x), most(|p| p.z)]),
                    };
                    for i in near {
                        let s = &self.list[i as usize];
                        if s.y[0] < high && s.y[1] > low && !found.contains(&(i, draw.material)) && s.cuts(&t) {
                            found.insert((i, draw.material));
                        }
                    }
                }
            }
        }
        found
    }
}

/// 이 차로에서 가장 큰 차. 폭의 반과 높이. 거울은 뺀다.
fn largest(lane: &TrafficLane) -> [f64; 2] {
    if lane.bus { [1.25, BUS] } else { [1., 2.4] }
}
/// 끊긴 토막: 길이, 이름, 다리인지, 양 끝, 양 끝의 높이와 막은 높이.
type Cut = (f64, Option<Arc<str>>, bool, [f64; 4], [f64; 3]);
struct Rail {
    /// 선로 위의 거리. 측선이면 없다.
    d: Option<f64>,
    y: f64,
}
/// 같은 자리의 겹침을 도로 한 토막마다 모은 것.
#[derive(Default)]
struct Hit {
    length: f64,
    seen: HashSet<u32>,
    rise: [f64; 2],
}
pub struct Census {
    /// 겹친 차 자리의 길이(m): 종류마다.
    pub totals: BTreeMap<(&'static str, &'static str), f64>,
    pub rows: Vec<String>,
    pub samples: usize,
}

/// 땅 위를 달리는 자리와 그 둘레의 칸.
pub(super) fn around(c: &Course) -> (Vec<f64>, Vec<Cell>) {
    let open: Vec<f64> = (0..).map(|i| f64::from(i) * STEP).take_while(|d| *d <= c.length).filter(|d| !c.tunnel(*d)).collect();
    let mut cells: Vec<Cell> = vec![];
    for &d in &open {
        let p = c.frame(d);
        let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
        cells.extend((i - 2..=i + 2).flat_map(|a| (j - 2..=j + 2).map(move |b| (a, b))));
    }
    cells.sort_unstable();
    cells.dedup();
    (open, cells)
}
/// 옆 거리 `q`에 놓인 선로의 레일이 이 열차의 레일보다 얼마나 높은가. 구일에서는 인천 방면 완행만 고가를 달리고
/// 나머지 세 선로는 8.8 m 낮다. 맞은편 선로와 구일의 네 선로만 안다. 다른 옆 선로는 이 열차의 높이로 본다.
fn rise(c: &Course, d: f64, q: f64) -> f64 {
    let near = |x: f64| (x - q).abs() < 0.3;
    if near(0.) {
        return 0.;
    }
    let guil = guil_limits(c).filter(|g| d >= g.a && d <= g.b).and_then(|_| gyeongin_axes(c, d));
    let road = guil.into_iter().flatten().find(|road| near(road.x)).map(|road| road.y);
    road.unwrap_or_else(|| if near(gap_at(c, d)) { c.beside(d) } else { 0. })
}
/// 열차 자리: 달리는 선로와 지도의 측선.
fn trains(c: &Course, land: &SeoulLand, open: &[f64], cells: &[Cell]) -> (Solids, Vec<Rail>) {
    let (mut ways, mut rails) = (Solids::default(), vec![]);
    for &d in open {
        let p = c.frame(d);
        let mut across = vec![0., gap_at(c, d)];
        across.extend(side_roads(c, d));
        across.sort_by(f64::total_cmp);
        across.dedup_by(|a, b| (*a - *b).abs() < 0.3);
        for q in across {
            let rail = p.y + rise(c, d, q);
            let q = p.onto(q * c.layout_sign(d));
            rails.push(Rail { d: Some(d), y: rail });
            let (x, z) = (p.x - p.dz * q, p.z + p.dx * q);
            ways.push(Solid { x, z, dx: p.dx, dz: p.dz, half: [TRAIN, STEP / 2.], y: WAY.map(|h| rail + h), owner: rails.len() - 1 });
        }
    }
    for t in cells.iter().flat_map(|cell| land.background_tracks(*cell)) {
        let length = (t.u - t.x).hypot(t.v - t.z);
        let (dx, dz, n) = ((t.u - t.x) / length, (t.v - t.z) / length, (length / STEP).ceil());
        for i in 0..n as usize {
            let s = (i as f64 + 0.5) / n;
            let y = t.y + (t.h - t.y) * s + 0.593;
            rails.push(Rail { d: None, y });
            let (x, z) = (t.x + dx * length * s, t.z + dz * length * s);
            ways.push(Solid { x, z, dx, dz, half: [TRAIN, length / n / 2.], y: WAY.map(|h| y + h), owner: rails.len() - 1 });
        }
    }
    (ways, rails)
}
/// 열차가 다니지 않는 측선을 같은 높이에서 가로지르는가. `y`는 도로면이다.
fn flush(way: &Solid, rail: &Rail, car: &Solid, y: f64) -> bool {
    rail.d.is_none() && (y - rail.y).abs() < 0.9 && (way.dx * car.dx + way.dz * car.dz).abs() < 0.9
}
/// 이 차 자리와 겹치는 열차 자리.
fn meets(ways: &Solids, car: &Solid) -> Vec<u32> {
    let corners = car.corners();
    let [a, b, e, f] = corners.map(|[x, z]| [v3(x, car.y[0], z), v3(x, car.y[1], z)]);
    let faces = [[a[0], b[0], e[0]], [a[0], e[0], f[0]], [a[1], b[1], e[1]], [a[1], e[1], f[1]]];
    let sides = [[a, b], [b, e], [e, f], [f, a]].map(|[p, q]| [[p[0], q[0], q[1]], [p[0], q[1], p[1]]]);
    let range = |k: usize| corners.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], p| [a.min(p[k]), b.max(p[k])]);
    let ([x0, x1], [z0, z1]) = (range(0), range(1));
    let mut near = ways.around([x0, z0], [x1, z1]);
    near.retain(|w| faces.iter().chain(sides.iter().flatten()).any(|t| ways.list[*w as usize].cuts(t)));
    near
}

fn census(key: &str) -> Census {
    super::road_features();
    let (c, land) = land(key, 1.);
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    seoul_port::scene::road_models::fleet_material(&kit);
    let (open, cells) = around(&c);
    let line: Vec<[f64; 3]> = open.iter().step_by(5).map(|d| [*d, c.frame(*d).x, c.frame(*d).z]).collect();
    let (ways, rails) = trains(&c, &land, &open, &cells);

    // 거리와 그 위의 차로.
    let envelope = land.envelope.clone();
    let clearance: Arc<Clear> = Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r));
    // 측선을 모르던 때의 자리와 높이를 함께 본다.
    let old = &land.grade;
    let old = Arc::new(RoadGrade::new(c.clone(), old.ground.clone(), old.clearance.clone(), mapped(&land)));
    let sources = [("전", old), ("후", land.grade.clone())]
        .map(|(stage, grade)| (stage, StreetSource { course: c.clone(), kit: kit.clone(), land: land.clone(), clearance: clearance.clone(), grade }));
    let streets = Streets { roads: land.roads.clone(), tiles: Arc::new(cells.iter().copied().collect()) };
    let bodies = Mutex::new(vec![]);
    let work: Vec<(&'static str, &StreetSource, Cell)> =
        sources.iter().flat_map(|(stage, source)| cells.iter().map(move |cell| (*stage, source, *cell))).collect();
    let lanes: Vec<(&'static str, Arc<TrafficLane>)> = work
        .par_iter()
        .flat_map_iter(|&(stage, source, cell)| {
            let mut grove = Batch::new(&c, &kit, "");
            grove.streets = Some(streets.check());
            let tile = RoadTile::new(source, &grove, cell, &streets);
            let mut hits = vec![];
            for (what, model) in [("바닥", &tile.pavement), ("시설", &tile.street), ("나무", &grove.finish())] {
                hits.extend(ways.pierced(model).into_iter().map(|(i, m)| (stage, what, i, m)));
            }
            bodies.lock().unwrap().extend(hits);
            tile.traffic.into_iter().map(move |lane| (stage, lane))
        })
        .collect();
    // `core`는 옆과 위아래를 0.3 m 줄인 차이다. 여기까지 들어오지 않은 것은 스친 것으로 센다.
    let (mut cars, mut core) = (Solids::default(), Solids::default());
    for (n, (_, lane)) in lanes.iter().enumerate() {
        let count = (lane.length / STEP).ceil();
        let [half, height] = largest(lane);
        for i in 0..count as usize {
            let p = lane_position(lane, (i as f64 + 0.5) / count);
            let half = [half, lane.length / count / 2.];
            cars.push(Solid { x: p.x, z: p.z, dx: lane.dx, dz: lane.dz, half, y: [p.y + 0.25, p.y + height], owner: n });
            let half = [half[0] - 0.3, half[1]];
            core.push(Solid { x: p.x, z: p.z, dx: lane.dx, dz: lane.dz, half, y: [p.y + 0.55, p.y + height - 0.3], owner: n });
        }
    }

    let mut hits: BTreeMap<(&'static str, String, usize), Hit> = BTreeMap::new();
    let note = |hits: &mut BTreeMap<_, Hit>, kind: &'static str, what: String, i: u32, rise: f64| {
        let car = &cars.list[i as usize];
        let hit = hits.entry((kind, what, car.owner)).or_insert_with(|| Hit { rise: [f64::INFINITY, f64::NEG_INFINITY], ..Hit::default() });
        if hit.seen.insert(i) {
            hit.length += car.half[1] * 2.;
        }
        hit.rise = [hit.rise[0].min(rise), hit.rise[1].max(rise)];
    };
    // 차와 열차 자리.
    for (i, car) in cars.list.iter().enumerate() {
        for w in meets(&ways, car) {
            let rail = &rails[ways.list[w as usize].owner];
            let what = if rail.d.is_some() { "본선" } else { "측선" };
            let level = flush(&ways.list[w as usize], rail, car, car.y[0] - 0.25);
            let y = car.y[0] - 0.25 - rail.y;
            let kind = match level {
                true => "측선 건널목",
                false if y > -0.9 && on_crossing(&c, car.x, car.z) => "본선 건널목",
                false => "열차 자리",
            };
            note(&mut hits, kind, what.into(), i as u32, car.y[0] - 0.25 - rail.y);
        }
        // 땅에 묻힌 차.
        let earth = land.ground(car.x, car.z) - car.y[0];
        if earth > 0.35 && !land.surface.open(car.x, car.z) {
            note(&mut hits, "땅에 묻힘", "땅".into(), i as u32, earth);
        }
    }
    // 차와 만든 구조물.
    enum Part {
        Track(f64),
        Station(usize),
        Bridge(usize),
        Side(Cell),
    }
    let mut sections: Vec<i64> = open.iter().map(|d| (d / 60.).floor() as i64).collect();
    sections.dedup();
    let parts: Vec<Part> = sections
        .into_iter()
        .map(|i| Part::Track(i as f64 * 60.))
        .chain((0..c.stations.len()).filter(|i| !c.tunnel(c.stations[*i].d)).map(Part::Station))
        .chain((0..spans(&c).len()).map(Part::Bridge))
        .chain(cells.iter().map(|cell| Part::Side(*cell)))
        .collect();
    let built: Vec<(&'static str, u32, Mat, bool)> = parts
        .par_iter()
        .flat_map_iter(|part| {
            let (what, model) = match part {
                Part::Track(a) => ("선로", track_section(&c, &kit, *a, (a + 60.).min(c.length)).model),
                Part::Station(i) => ("역", Station::beside(&c, &kit, &c.stations[*i], &FILES.net, None).model),
                Part::Bridge(i) => {
                    let (span, b) = (spans(&c)[*i], Batch::new(&c, &kit, "River crossing"));
                    let magok = c.line.code == "Ke" && c.frame((span.a + span.b) / 2.).x > -25000.;
                    ("교량", if magok { magok_bridge(b, span.a, span.b) } else { seoul_bridge(b, span.a, span.b) })
                }
                Part::Side(cell) => {
                    let b = Batch::new(&c, &kit, "Street");
                    land.sidetracks(&b, *cell);
                    ("측선", b.finish())
                }
            };
            let deep = core.pierced(&model);
            cars.pierced(&model).into_iter().map(move |(i, m)| (what, i, m, deep.contains(&(i, m))))
        })
        .collect();
    let name = |m: Mat| kit.material(m).name.clone();
    for (what, i, m, deep) in built {
        note(&mut hits, if deep { "구조물" } else { "구조물 스침" }, format!("{what} {}", name(m)), i, 0.);
    }

    let mut out = Census { totals: BTreeMap::new(), rows: vec![], samples: cars.list.len() };
    for ((kind, what, n), hit) in &hits {
        let (stage, lane) = &lanes[*n];
        *out.totals.entry((*stage, *kind)).or_default() += hit.length;
        let at = &cars.list[*hit.seen.iter().min().unwrap() as usize];
        out.rows.push(format!(
            "{stage}\t{key}\t차\t{kind}\t{what}\t{}\t{:.0}\t{:.0}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{}",
            place(&c, &line, at.x, at.z),
            at.x,
            at.z,
            at.y[0] - 0.25,
            hit.length,
            if kind.starts_with("구조물") { at.y[0] - 0.25 - rail_at(&c, &line, at.x, at.z) } else { hit.rise[0] },
            hit.rise[1],
            describe(if *stage == "전" { &sources[0].1.grade } else { &land.grade }, lane.salt, lane.x, lane.z)
        ));
    }
    let mut parts: BTreeMap<(&'static str, &'static str, String, bool, Cell), (HashSet<u32>, u32)> = BTreeMap::new();
    for (stage, what, i, m) in bodies.into_inner().unwrap() {
        let way = &ways.list[i as usize];
        let spot = ((way.x / 30.).floor() as i32, (way.z / 30.).floor() as i32);
        let entry = parts.entry((stage, what, name(m), rails[way.owner].d.is_some(), spot)).or_insert((HashSet::new(), i));
        entry.0.insert(i);
    }
    for ((stage, what, material, own, _), (seen, first)) in &parts {
        let way = &ways.list[*first as usize];
        let length: f64 = seen.iter().map(|i| ways.list[*i as usize].half[1] * 2.).sum();
        let kind = match *what {
            "바닥" => "길 바닥",
            "시설" => "보도와 시설",
            _ => "길가 나무",
        };
        *out.totals.entry((*stage, kind)).or_default() += length;
        out.rows.push(format!(
            "{stage}\t{key}\t길\t{kind}\t{material}\t{}\t{:.0}\t{:.0}\t{:.1}\t{length:.1}\t0\t0\t{}",
            place(&c, &line, way.x, way.z),
            way.x,
            way.z,
            way.y[0] - WAY[0],
            if *own { "본선" } else { "측선" }
        ));
    }
    out
}
/// 측선에서 떼어 놓기 전, 지도 그대로의 도로.
fn mapped(land: &SeoulLand) -> Arc<RoadNetwork> {
    let table: Vec<[f64; 10]> = serde_json::from_str(include_str!("../../data/yard-roads.json")).unwrap();
    let mut roads = (*land.roads).clone();
    for [x, z, u, v, x1, z1, u1, v1, ..] in table {
        let cell = (((x + u) / 500.).floor() as i32, ((z + v) / 500.).floor() as i32);
        let map = &FILES.land.streets;
        let Some(id) = map.cell(cell).find(|id| (map[*id].x, map[*id].z, map[*id].u, map[*id].v) == (x, z, u, v)) else { continue };
        roads.edit(cell, |r| match (r.x, r.z, r.u, r.v) == (x1, z1, u1, v1) {
            true => Edit::Replace(Box::new(map[id].clone())),
            false => Edit::Keep,
        });
    }
    Arc::new(roads)
}
/// 가까운 본선의 레일 높이.
fn rail_at(c: &Course, line: &[[f64; 3]], x: f64, z: f64) -> f64 {
    let far = |p: &[f64; 3]| (p[1] - x).hypot(p[2] - z);
    line.iter().min_by(|a, b| far(a).total_cmp(&far(b))).map_or(0., |p| c.frame(p[0]).y)
}
/// 가까운 역과 거기서의 거리, 선로에서 떨어진 거리.
fn place(c: &Course, line: &[[f64; 3]], x: f64, z: f64) -> String {
    let (mut best, mut at) = (f64::INFINITY, 0.);
    for &[d, a, b] in line {
        let r = (a - x).hypot(b - z);
        if r < best {
            (best, at) = (r, d);
        }
    }
    let s = c.nearest(at);
    format!("{}\t{:+.0}\t{:.0}\t{at:.0}", s.stop.name, at - s.d, best)
}
fn describe(grade: &RoadGrade, salt: f64, x: f64, z: f64) -> String {
    let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
    let around = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b)));
    let found = around.flat_map(|cell| grade.roads.corrected(cell)).find(|id| {
        let r = &grade.roads[*id];
        r.salt == salt && r.x == x && r.z == z
    });
    found.map_or(String::new(), |id| {
        let r = &grade.roads[id];
        let g = grade.profile(id);
        let flags = [(r.bridge, "교량"), (r.freeway, "자동차길"), (g.overpass, "고가")];
        let flags: Vec<&str> = flags.iter().filter(|f| f.0).map(|f| f.1).collect();
        format!("{}\t{}\t{}\t{},{},{},{}", r.name.as_deref().unwrap_or("-"), r.width, flags.join("·"), r.x, r.z, r.u, r.v)
    })
}

#[test]
#[ignore = "a table of the whole network"]
fn traffic_census() {
    let mut table = String::new();
    for key in lines(&["K1", "Kc"]) {
        if key == "K9X" {
            continue;
        }
        let start = std::time::Instant::now();
        let found = census(&key);
        println!("{key}: 차 자리 {}, {:.0?}, {:.0}초", found.samples, found.totals, start.elapsed().as_secs_f64());
        table.extend(found.rows.iter().map(|r| format!("{r}\n")));
        if let Ok(file) = std::env::var("TABLE") {
            std::fs::write(file, &table).unwrap();
        }
    }
}

/// 도로의 폭 전체를 버스 높이까지 채워도 열차 자리에 들어오지 않아야 한다. 같은 높이로
/// 건너는 길은 따로 센다.
#[test]
fn roads_stay_out_of_the_way_of_trains() {
    let mut failed = vec![];
    for key in lines(&["K1", "Kc", "K1S", "K3"]) {
        if key == "K9X" {
            continue;
        }
        let (c, land) = land(&key, 1.);
        let (open, cells) = around(&c);
        let (ways, rails) = trains(&c, &land, &open, &cells);
        let old = RoadGrade::new(c.clone(), land.grade.ground.clone(), land.grade.clearance.clone(), mapped(&land));
        let looked = std::cell::Cell::new(0_usize);
        // 측선을 같은 높이로 건너는 길. 그 포장이 끝나는 갈림목에서 시작하는 다른 길의 어귀도 건널목 안이다.
        let decks: Vec<_> = cells
            .iter()
            .flat_map(|cell| land.grade.roads.corrected(*cell))
            .map(|id| land.grade.roads[id].clone())
            .filter(|r| !r.bridge && !buried(r) && land.grade.tracks.crossed(r) != f64::NEG_INFINITY)
            .collect();
        let on_deck = |x: f64, z: f64| {
            decks.iter().any(|r| {
                let (l, half) = (r.length().max(0.1), r.width / 2.);
                let (dx, dz) = ((r.u - r.x) / l, (r.v - r.z) / l);
                let (t, q) = ((x - r.x) * dx + (z - r.z) * dz, (z - r.z) * dx - (x - r.x) * dz);
                q.abs() < half && t > -half && t < l + half
            })
        };
        let count = |grade: &RoadGrade| {
            let (mut length, mut level, mut worst, mut cut, mut uneven) = ([0.; 2], 0., vec![], vec![], vec![]);
            for id in cells.iter().flat_map(|cell| grade.roads.corrected(*cell)) {
                let r = &grade.roads[id];
                let g = grade.profile(id);
                // 차가 다니는 길만.
                if r.length() < 1. || r.width < 5. {
                    continue;
                }
                // 열차 자리에 막혀 그리지 않는 길. 차가 그 앞에서 사라진다. 건널목은 스스로 포장한다.
                if g.blocked() {
                    if r.is_street() && rail_crossing(&c, r).is_none() {
                        cut.push((r.length(), r.name.clone(), r.bridge, [r.x, r.z, r.u, r.v], [g.a, g.b, g.roof]));
                    }
                    continue;
                }
                looked.set(looked.get() + 1);
                let crossing = !r.bridge && !buried(r) && land.grade.tracks.crossed(r) != f64::NEG_INFINITY;
                let (dx, dz, n) = ((r.u - r.x) / r.length(), (r.v - r.z) / r.length(), (r.length() / STEP).ceil());
                let (mut sum, mut high) = (0., 0f64);
                for i in 0..n as usize {
                    let t = (i as f64 + 0.5) / n;
                    let (x, z, y) = (r.x + (r.u - r.x) * t, r.z + (r.v - r.z) * t, g.a + (g.b - g.a) * t);
                    let half = [r.width / 2. - 0.3, r.length() / n / 2.];
                    // 제한 높이가 낮은 지하차도에는 버스가 들지 않는다.
                    let car = Solid { x, z, dx, dz, half, y: [y + 0.25, y + BUS.min(headroom(r))], owner: 0 };
                    let met = meets(&ways, &car);
                    if met.is_empty() {
                        continue;
                    }
                    let level_with = |w: &u32| flush(&ways.list[*w as usize], &rails[ways.list[*w as usize].owner], &car, y);
                    let offs = || met.iter().map(|w| &rails[ways.list[*w as usize].owner]).map(|rail| if rail.d.is_some() { f64::INFINITY } else { (y - rail.y).abs() });
                    let off = offs().fold(0., f64::max);
                    let mouth = !r.bridge && off < 0.5 && on_deck(x, z);
                    if crossing && off.is_finite() && off > 0.9 {
                        uneven.push((off, r.name.clone(), [r.x, r.z, r.u, r.v]));
                    }
                    if crossing || mouth || on_crossing(&c, x, z) && !r.bridge || met.iter().all(level_with) {
                        level += half[1] * 2.;
                        continue;
                    }
                    let own = met.iter().any(|w| rails[ways.list[*w as usize].owner].d.is_some());
                    length[usize::from(own)] += half[1] * 2.;
                    sum += half[1] * 2.;
                    high = high.max(off);
                }
                if sum > 0. {
                    worst.push((sum, r.name.clone(), r.bridge, [r.x, r.z, r.u, r.v], high));
                }
            }
            worst.sort_by(|a, b| b.0.total_cmp(&a.0));
            cut.sort_by(|a, b| b.0.total_cmp(&a.0));
            uneven.sort_by(|a: &(f64, _, _), b| b.0.total_cmp(&a.0));
            uneven.dedup_by(|a, b| a.2 == b.2);
            (length, level, worst, cut, uneven)
        };
        let (before, after) = (count(&old), count(&land.grade));
        println!("{key}: 겹친 길 [측선, 본선] {:.0?} → {:.0?} m, 건널목 {:.0} → {:.0} m", before.0, after.0, before.1, after.1);
        let total = |cut: &[Cut]| cut.iter().map(|c| c.0).sum::<f64>();
        println!("  끊긴 길 {}토막 {:.0} m → {}토막 {:.0} m", before.3.len(), total(&before.3), after.3.len(), total(&after.3));
        after.3.iter().take(12).for_each(|c| println!("  끊김 {c:?}"));
        assert!(looked.get() > 0 && !ways.list.is_empty(), "{key}: 본 길이나 열차 자리가 없다");
        // 높이가 레일과 0.9 m 넘게 다른 건널목. 통과를 가르지는 않고 남은 일로 적는다.
        println!("  높이가 어긋난 건널목 {}곳", after.4.len());
        after.4.iter().take(12).for_each(|c| println!("  어긋남 {c:?}"));
        if after.0.iter().sum::<f64>() > 0. {
            for w in after.2.iter().take(12) {
                println!("  {w:?}");
            }
            failed.push(key);
        }
    }
    assert!(failed.is_empty(), "열차 자리에 든 길: {failed:?}");
}

/// 1호선의 선로에 막혀 그려지지 않던 길들이 이어졌는가. 월계로53길은 승강장과 나란한 두 토막이다.
/// 3호선의 독서당로는 옥수 북쪽의 굴 위를 지난다.
#[test]
fn streets_across_line_one_are_drawn() {
    type Place = (&'static str, [f64; 4]);
    const K1: &[Place] = &[
        ("구일 안양천로", [-9695.1, 7859., -9704.8, 7820.9]),
        ("구일 안양천로", [-9716., 7823., -9706.7, 7860.9]),
        ("소요산 승전로", [7147., -44581., 7187., -44579.]),
        ("석계 화랑로", [7781., -5389., 7757., -5381.]),
        ("석계 화랑로", [7802., -5402., 7781., -5389.]),
        ("석계 화랑로", [7776., -5374., 7793., -5382.]),
        ("월계 월계로53길", [7131.5, -7307., 7131.5, -7345.]),
        ("월계 월계로53길", [7131.5, -7345., 7131.5, -7384.]),
        ("오류동 경인로", [-12481.2, 8123.3, -12453., 8105.]),
        ("신길 경인로", [-5418., 5407., -5423.9, 5397.]),
        ("도원 샛골로", [-29720., 10781., -29720., 10776.]),
        ("동인천 운교로", [-30954., 9653., -30947., 9642.]),
    ];
    const K1S: &[Place] = &[
        ("병점 북쪽", [4252., 38422., 4278., 38382.]),
        ("천안 백석로", [15051.9, 82959.1, 15091., 82959.]),
        ("천안 백석로", [15091., 82949., 15053., 82948.9]),
        ("명학 시민대로", [-3692., 20282., -3664., 20285.]),
        ("관악 안양로", [-6454., 15715., -6435., 15702.]),
    ];
    const K3: &[Place] = &[("옥수 독서당로", [3396., 2360., 3419., 2340.])];
    let mut wrong = vec![];
    for (key, places) in [("K1", K1), ("K1S", K1S), ("K3", K3)] {
        let (_, land) = land(key, 1.);
        let grade = &land.grade;
        for (name, [x, z, u, v]) in places {
            let [i, j] = [(x + u) / 2., (z + v) / 2.].map(|q| (q / 250.).floor() as i32);
            let cells = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
            let same = |r: &Road| (r.x - x).hypot(r.z - z) < 0.2 && (r.u - u).hypot(r.v - v) < 0.2 && r.width >= 6.;
            let Some(id) = cells.flat_map(|cell| grade.roads.corrected(cell)).find(|id| same(&grade.roads[*id])) else {
                wrong.push(format!("{key} {name} ({x}, {z}): 길이 없음"));
                continue;
            };
            let (r, g) = (&grade.roads[id], grade.profile(id));
            let slope = (g.a - g.b).abs() / r.length();
            println!("{key} {name} ({x}, {z}): 도로 {:.2} {:.2}, 꼭대기 {:.2}, 비탈 {:.1}%", g.a, g.b, g.roof, slope * 100.);
            if g.blocked() || slope > 0.12 {
                wrong.push(format!("{key} {name} ({x}, {z}): {g:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "끊긴 길 {wrong:#?}");
}
/// 건널목마다 차로가 선로 위에서 끊기지 않고, 닫힌 지 12초 뒤에는 열차 자리에 차가 없어야 한다.
#[test]
fn cars_wait_at_level_crossings_and_then_cross() {
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let (mut seen, mut failed) = (0, vec![]);
    for key in ["Kc", "KcN"] {
        let (c, land) = land(key, 1.);
        let (open, cells) = around(&c);
        let (ways, rails) = trains(&c, &land, &open, &cells);
        let envelope = land.envelope.clone();
        let source = StreetSource {
            course: c.clone(),
            kit: kit.clone(),
            land: land.clone(),
            clearance: Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r)),
            grade: land.grade.clone(),
        };
        // 정지선이 있는 도로와 그 둘레.
        let mut sites: BTreeMap<usize, Cell> = BTreeMap::new();
        for id in cells.iter().flat_map(|cell| land.grade.roads.corrected(*cell)) {
            let r = &land.grade.roads[id];
            if let Some(at) = rail_crossing(&c, r).filter(|_| r.chained) {
                sites.insert(at.site, ((r.x / 250.).floor() as i32, (r.z / 250.).floor() as i32));
            }
        }
        for (site, cell) in sites {
            seen += 1;
            let near: HashSet<Cell> = (-1..=1).flat_map(|i| (-1..=1).map(move |j| (cell.0 + i, cell.1 + j))).collect();
            let streets = Streets { roads: land.roads.clone(), tiles: Arc::new(near.clone()) };
            let lanes: Vec<Arc<TrafficLane>> = near
                .iter()
                .flat_map(|cell| {
                    let mut grove = Batch::new(&c, &kit, "");
                    grove.streets = Some(streets.check());
                    RoadTile::new(&source, &grove, *cell, &streets).traffic
                })
                .collect();
            let salts: HashSet<u64> = lanes.iter().filter(|l| l.rail.is_some_and(|(s, _)| s == site)).map(|l| l.salt.to_bits()).collect();
            let lanes: Vec<Arc<TrafficLane>> = lanes.into_iter().filter(|l| salts.contains(&l.salt.to_bits())).collect();
            // 본선의 열차 자리에 든 차.
            let over = |flow: &RoadFlow| {
                flow.vehicles()
                    .filter(|v| {
                        let p = lane_position(v.lane, v.t);
                        let car = Solid { x: p.x, z: p.z, dx: v.lane.dx, dz: v.lane.dz, half: [1.25, vehicle_half(v.kind)], y: [p.y + 0.25, p.y + BUS], owner: 0 };
                        meets(&ways, &car).iter().any(|w| rails[ways.list[*w as usize].owner].d.is_some())
                    })
                    .count()
            };
            let mut flow = RoadFlow::default();
            let (mut crossed, mut time) = (0, 100.);
            flow.update(&lanes, time, true, &[false; 16]);
            for _ in 0..1800 {
                time += 0.1;
                flow.update(&lanes, time, false, &[false; 16]);
                crossed += over(&flow);
            }
            let mut late = 0;
            for _ in 0..900 {
                time += 0.1;
                flow.update(&lanes, time, false, &[true; 16]);
                late = if over(&flow) > 0 { 0 } else { late + 1 };
            }
            println!("{key} 건널목 {site}: 차로 {}, 건넌 차 자리 {crossed}, 닫힌 뒤 비운 때 {:.1}초", lanes.len(), 90. - f64::from(late) * 0.1);
            for v in flow.vehicles().filter(|_| late < 780) {
                let p = lane_position(v.lane, v.t);
                let car = Solid { x: p.x, z: p.z, dx: v.lane.dx, dz: v.lane.dz, half: [1.25, vehicle_half(v.kind)], y: [p.y + 0.25, p.y + BUS], owner: 0 };
                if meets(&ways, &car).iter().any(|w| rails[ways.list[*w as usize].owner].d.is_some()) {
                    println!("  남은 차 {:.0},{:.0} 높이 {:.1}, 차로 {:?}, 정지선 {:?}", p.x, p.z, p.y, [v.lane.dx, v.lane.dz], v.lane.stop);
                }
            }
            if crossed == 0 || late < 780 {
                failed.push((key, site));
            }
        }
    }
    assert!(failed.is_empty(), "차가 건너지 않거나 닫힌 뒤에도 남은 건널목: {failed:?}");
    assert!(seen >= 5, "건널목 {seen}곳");
}

/// 개방 전후 같은 차가 정지선을 지켜 섰다가 본선을 실제로 비울 때까지 0.1초마다 그린 자리를 잇는다.
/// 개방 때의 통행량과 폐쇄 중의 빈 선로만으로는 앞에서 기다리던 차의 재출발을 알 수 없다.
#[test]
fn stopped_cars_restart_and_cross_after_the_gates_reopen() {
    use seoul_port::scene::gyeongwon_river::gyeongwon_crossings;
    use seoul_port::scene::road_rail::{crossing_poses, level_openings};
    use seoul_port::scene::road_traffic::{RoadTraffic, vehicle_pose};

    #[derive(Clone, Copy)]
    struct Line {
        point: [f64; 2],
        axis: [f64; 2],
        clear: f64,
    }
    impl Line {
        fn along(self, [x, z]: [f64; 2]) -> f64 {
            (x - self.point[0]) * self.axis[0] + (z - self.point[1]) * self.axis[1]
        }
    }
    struct Wait {
        line: Line,
        at: [f64; 2],
        side: f64,
        stopped: usize,
        restarted: Option<usize>,
        over: Option<usize>,
    }

    super::road_features();
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let mut failures = vec![];
    let (mut seen, mut passed) = (0, 0);
    for key in ["Kc", "KcN"] {
        let (c, land) = land(key, 1.);
        let (open, cells) = around(&c);
        let (ways, rails) = trains(&c, &land, &open, &cells);
        let envelope = land.envelope.clone();
        let clearance: Arc<Clear> = Arc::new(move |x, z, w, l, r| envelope.floor(x, z, w, l, r));
        let source = StreetSource { course: c.clone(), kit: kit.clone(), land: land.clone(), clearance, grade: land.grade.clone() };
        // crossing_poses와 같은 차례. 차로가 아예 빠져도 검사 대상에서 없어지지 않게 도로 자료로 고른다.
        let crossings = gyeongwon_crossings(&c);
        let ds: Vec<f64> = crossings.0.iter().map(|p| p.d).chain(level_openings(&c).into_iter().map(|[d, _]| d)).collect();
        let mut sites = std::collections::BTreeSet::new();
        for id in cells.iter().flat_map(|cell| land.grade.roads.corrected(*cell)) {
            let road = &land.grade.roads[id];
            if let Some(crossing) = rail_crossing(&c, road).filter(|_| road.chained) {
                sites.insert(crossing.site);
            }
        }
        assert!(!sites.is_empty(), "{key} 건널목이 없음");
        for site in sites {
            seen += 1;
            let d = ds[site];
            let p = c.frame(d);
            let off = p.onto(gap_at(&c, d) * 0.5 * c.layout_sign(d));
            let side = |[x, z]: [f64; 2]| (z - p.z) * p.dx - (x - p.x) * p.dz - off;
            let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
            let cells: Vec<Cell> = (i - 2..=i + 2).flat_map(|a| (j - 2..=j + 2).map(move |b| (a, b))).collect();
            let mut lanes = vec![];
            for &(i, j) in &cells {
                let near = (i - 2..=i + 2).flat_map(|a| (j - 2..=j + 2).map(move |b| (a, b))).collect();
                let streets = Streets { roads: land.roads.clone(), tiles: Arc::new(near) };
                let mut grove = Batch::new(&c, &kit, "");
                grove.streets = Some(streets.check());
                lanes.extend(RoadTile::new(&source, &grove, (i, j), &streets).traffic);
            }
            let mut lines = vec![];
            for lane in &lanes {
                if let (Some((s, clear)), Some(at)) = (lane.rail, lane.stop) {
                    if s == site {
                        let a = lane_position(lane, (at - lane.offset) / lane.length);
                        lines.push(Line { point: [a.x, a.z], axis: [lane.sign * lane.dx, lane.sign * lane.dz], clear });
                    }
                }
            }
            let label = format!("{key} 건널목 {site} [{:.1}, {:.1}]", p.x, p.z);
            if lines.is_empty() {
                failures.push(format!("{label} 차로의 정지선이 없음"));
                continue;
            }

            let mut traffic = RoadTraffic::new();
            let mut waits = BTreeMap::<u64, Wait>::new();
            // 이름마다 끊기지 않은 첫 자리, 직전 자리, 직전 이동 거리, 연속 정지 구간 수.
            let mut previous = HashMap::<u64, ([f64; 2], [f64; 2], f64, usize)>::new();
            let (mut closed, mut down, mut opened) = (None, None, None);
            let mut through = 0;
            // vanishing과 같은 시각, 900 m 앞에서 16 m/s로 들어오는 열차. 신호 한 바퀴 이상 더 본다.
            for step in 0..=1800 {
                let time = 500. + step as f64 * 0.1;
                let poses = crossing_poses(&c, d - 900. + step as f64 * 1.6, time, Vec::new);
                traffic.shut = poses.iter().map(|pose| pose.blink >= 0.).collect();
                let shut = traffic.shut[site];
                if shut {
                    assert!(step > 0 && opened.is_none(), "{label} 개폐 순서");
                    closed.get_or_insert(step);
                    if poses[site].angle.abs() < 0.001 {
                        down.get_or_insert(step);
                    }
                } else if closed.is_some() && opened.is_none() {
                    assert!(down.is_some() && poses[site].angle > 1.43, "{label} 차단기 개폐각");
                    opened = Some(step);
                    if waits.is_empty() {
                        break;
                    }
                }
                traffic.arrange(p.x, p.z, time, true, || lanes.clone(), step == 0, false);
                let drawn: HashMap<_, _> = traffic.drawn().collect();
                let mut now = HashMap::new();
                for v in traffic.driving().filter(|v| !v.bike) {
                    let id = v.name;
                    let Some(&at) = drawn.get(&id) else { continue };
                    let (start, last, past, still) = previous.get(&id).copied().unwrap_or((at, at, 2.5, 0));
                    let delta = (at[0] - last[0]).hypot(at[1] - last[1]);
                    let still = if delta < 0.01 { still + 1 } else { 0 };
                    let half = vehicle_half(v.kind);
                    assert!(now.insert(id, (start, at, delta, still)).is_none(), "{label} 차 {id} 중복");
                    let stopped = shut && v.braking && still >= 10 && closed.is_some_and(|first| step >= first + 10);
                    if !stopped && !waits.contains_key(&id) {
                        continue;
                    }
                    let (point, _, yaw) = vehicle_pose(&v);
                    if stopped && !waits.contains_key(&id) {
                        // 선두가 적어도 1 m 전진한 뒤 정지선 앞에 1초 연속 서야 한다.
                        // 도중에 차로가 끝나면 합류를 위해 1 m 뒤에서 서는 것이 RoadFlow의 규칙이다.
                        let line = lines.iter().find(|g| {
                            let [dx, dz] = g.axis;
                            let lateral = (at[1] - g.point[1]) * dx - (at[0] - g.point[0]) * dz;
                            let gap = -g.along(at) - half;
                            let heading = dx * yaw.sin() + dz * yaw.cos();
                            lateral.abs() < 1.25 && heading > 0.95 && (-0.05..=1.1).contains(&gap) && g.along(at) - g.along(start) >= 1.
                        });
                        if let Some(&line) = line {
                            waits.insert(id, Wait { line, at, side: side(at).signum(), stopped: step - 10, restarted: None, over: None });
                        }
                    }
                    if let Some(w) = waits.get_mut(&id) {
                        let distance = w.line.along(at);
                        let detail = || format!("{label} 차 {id} {time:.1}초 [{:.2}, {:.2}]", at[0], at[1]);
                        if delta > past + 0.6 {
                            failures.push(format!("{} 뜀 {past:.2} → {delta:.2} m", detail()));
                            waits.remove(&id);
                        } else if shut {
                            if distance + half > 0.05 {
                                failures.push(format!("{} 닫힌 동안 정지선 통과", detail()));
                                waits.remove(&id);
                            }
                        } else {
                            if distance - w.line.along(w.at) > 0.10 {
                                w.restarted.get_or_insert(step);
                            }
                            let car = Solid { x: point.x, z: point.z, dx: yaw.sin(), dz: yaw.cos(), half: [1.25, half], y: [point.y + 0.25, point.y + BUS], owner: 0 };
                            let on = meets(&ways, &car).iter().any(|i| rails[ways.list[*i as usize].owner].d.is_some_and(|s| (s - d).abs() < w.line.clear + STEP));
                            if on && w.restarted.is_some() {
                                w.over.get_or_insert(step);
                            }
                            // 같은 이름이 그려진 채 본선과 만나고, 반대쪽으로 넘어가 꼬리까지 통과한다.
                            if let (Some(restart), Some(over)) = (w.restarted, w.over) {
                                if !on && side(at) * w.side < 0. && distance - half > w.line.clear {
                                    let seconds = |i: usize| 500. + i as f64 * 0.1;
                                    println!(
                                        "{label} 차 {id} 경보 {:.1} 닫힘 {:.1} 정차 {:.1} 정지선 앞 {:.2} m 열림 {:.1} 재출발 {:.1} 본선 {:.1} 꼬리 통과 {time:.1}초",
                                        seconds(closed.unwrap()), seconds(down.unwrap()), seconds(w.stopped), -w.line.along(w.at) - half, seconds(opened.unwrap()), seconds(restart), seconds(over)
                                    );
                                    through += 1;
                                    waits.remove(&id);
                                }
                            }
                        }
                    }
                }
                waits.retain(|id, _| {
                    let here = now.contains_key(id);
                    if !here {
                        failures.push(format!("{label} 차 {id} 통과 전 {time:.1}초에 사라짐"));
                    }
                    here
                });
                previous = now;
                if opened.is_some_and(|at| waits.is_empty() || step - at >= 950) {
                    break;
                }
            }
            if through == 0 || !waits.is_empty() {
                failures.push(format!("{label} 닫힘 {closed:?} 열림 {opened:?} 통과 {through} 미통과 {:?}", waits.keys()));
            }
            passed += through;
        }
    }
    println!("본 건널목 {seen}곳, 정차 뒤 다시 건넌 차 {passed}대");
    assert!(seen >= 5 && failures.is_empty(), "건널목 {seen}곳 {failures:#?}");
}
