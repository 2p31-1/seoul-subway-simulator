//! 교차로를 전 노선에서 센다. 만든 거리와 그린 차만 보므로 어느 판의 코드에도 쓸 수 있다.
//! - 교차로 안에 남은 차선: 가로지르는 두 도로가 함께 덮는 곳에 놓인 가는 선의 길이.
//! - 교차로 안에 5초 넘게 선 차.
//! - 겹쳐서 그리지 않은 차: 길 위에 있으나 다른 차와 겹쳐 `VehicleGrid`가 뺀 것. 화면에서는 차가 깜박인다.
//! `PLACES=all SPOTS=8 cargo test --release --test ground -- junctions --nocapture`
use super::traffic::around;
use super::{land, lines};
use rayon::prelude::*;
use seoul_port::geom::v3;
use seoul_port::material::Surfaces;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::Cell;
use seoul_port::scene::road_flow::RoadFlow;
use seoul_port::scene::road_grade::Clear;
use seoul_port::scene::road_traffic::{RoadTraffic, TrafficLane, lane_position};
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::seoul_land::SeoulLand;
use seoul_port::scene::seoul_roads::{RoadTile, StreetSource};
use seoul_port::scene::street_finish::{PAINTED, Streets};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// 차가 다니는 포장 한 토막.
struct Slab {
    x: f64,
    z: f64,
    dx: f64,
    dz: f64,
    length: f64,
    half: f64,
    y: [f64; 2],
    salt: f64,
}
struct Slabs(HashMap<Cell, Vec<Slab>>);
fn bin(x: f64, z: f64) -> Cell {
    ((x / 64.).floor() as i32, (z / 64.).floor() as i32)
}
impl Slabs {
    fn new(land: &SeoulLand, cells: &HashSet<Cell>) -> Self {
        let mut out: HashMap<Cell, Vec<Slab>> = HashMap::new();
        for id in cells.iter().flat_map(|c| land.grade.roads.corrected(*c)) {
            let (r, g) = (&land.grade.roads[id], land.grade.profile(id));
            let length = r.length();
            if length < 1. || r.width < 6. || !r.chained || g.blocked() {
                continue;
            }
            let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
            let slab = Slab { x: r.x, z: r.z, dx, dz, length, half: r.width / 2., y: [g.a, g.b], salt: r.salt };
            out.entry(bin((r.x + r.u) / 2., (r.z + r.v) / 2.)).or_default().push(slab);
        }
        Self(out)
    }
    /// 가장자리에서 `margin` 안쪽까지 덮는 포장 가운데 서로 가로지르는 두 길이 있는가.
    fn junction(&self, x: f64, y: f64, z: f64, margin: f64) -> bool {
        let (i, j) = bin(x, z);
        let near = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))).flat_map(|c| self.0.get(&c).into_iter().flatten());
        let over: Vec<&Slab> = near
            .filter(|s| {
                let (u, v) = (x - s.x, z - s.z);
                let (t, q) = (u * s.dx + v * s.dz, v * s.dx - u * s.dz);
                let level = s.y[0] + (s.y[1] - s.y[0]) * (t / s.length).clamp(0., 1.);
                (0. ..=s.length).contains(&t) && q.abs() < s.half - margin && (level - y).abs() < 1.2
            })
            .collect();
        // 넓은 길에 붙는 골목은 세지 않는다. 큰길의 차선은 거기서 끊기지 않는다.
        over.iter().enumerate().any(|(n, a)| over[n + 1..].iter().any(|b| a.salt != b.salt && (a.dx * b.dz - a.dz * b.dx).abs() > 0.5 && a.half.min(b.half) > 0.62 * a.half.max(b.half)))
    }
}

#[derive(Default)]
struct Count {
    /// 본 차선의 길이.
    lanes: f64,
    paint: f64,
    stood: HashSet<[i64; 2]>,
    hidden: usize,
    drawn: usize,
    spots: Vec<String>,
}
fn count(key: &str, spots: usize) -> Count {
    let (c, land) = land(key, 1.);
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let (open, _) = around(&c);
    let mut out = Count::default();
    if open.is_empty() {
        return out;
    }
    let envelope = land.envelope.clone();
    let clearance: Arc<Clear> = Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r));
    let source = StreetSource { course: c.clone(), kit: kit.clone(), land: land.clone(), clearance, grade: land.grade.clone() };
    for n in 0..spots {
        let d = open[(open.len() * (2 * n + 1)) / (2 * spots)];
        let p = c.frame(d);
        let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
        let cells: HashSet<Cell> = (i - 2..=i + 2).flat_map(|a| (j - 2..=j + 2).map(move |b| (a, b))).collect();
        let slabs = Slabs::new(&land, &cells);
        let streets = Streets { roads: land.roads.clone(), tiles: Arc::new(cells.clone()) };
        let mut sorted: Vec<Cell> = cells.into_iter().collect();
        sorted.sort_unstable();
        let mut lanes: Vec<Arc<TrafficLane>> = vec![];
        for cell in sorted {
            let mut grove = Batch::new(&c, &kit, "");
            grove.streets = Some(streets.check());
            let tile = RoadTile::new(&source, &grove, cell, &streets);
            for draw in tile.street.draws.iter().filter(|d| d.material == PAINTED) {
                for m in draw.instances.iter().map(|i| i.matrix()) {
                    let e = m.elements;
                    let (w, l) = ((e[0].powi(2) + e[1].powi(2) + e[2].powi(2)).sqrt(), (e[8].powi(2) + e[9].powi(2) + e[10].powi(2)).sqrt());
                    // 차선은 폭 15 cm 안쪽의 긴 선이다. 횡단보도와 정지선, 화살표는 아니다.
                    if !(0.1..0.16).contains(&w) || l < 1. {
                        continue;
                    }
                    out.lanes += l;
                    let steps = l.ceil();
                    let piece = l / steps;
                    for s in 0..steps as usize {
                        let k = (s as f64 + 0.5) / steps - 0.5;
                        let at = [e[12] + e[8] * k, e[13] + e[9] * k, e[14] + e[10] * k];
                        if slabs.junction(at[0], at[1], at[2], 0.8) {
                            out.paint += piece;
                            if out.spots.len() < 6 {
                                out.spots.push(format!("차선 {:.0},{:.0}", at[0], at[2]));
                            }
                        }
                    }
                }
            }
            lanes.extend(tile.traffic);
        }
        // 신호 한 바퀴 반. 차는 0.1초마다 움직이고 0.5초마다 본다.
        let (mut traffic, mut flow) = (RoadTraffic::new(), RoadFlow::default());
        let mut still: HashMap<[i64; 2], u32> = HashMap::new();
        for step in 0..270 {
            let time = 500. + f64::from(step) * 0.5;
            traffic.arrange(p.x, p.z, time, true, || lanes.clone(), step == 0, false);
            flow.update(&lanes, time, step == 0, &[]);
            let mut now = HashMap::new();
            for m in traffic.pools[..16].iter().chain(&traffic.pools[19..]).flat_map(|p| &p.list).chain(traffic.blinds().flat_map(|b| b.2)) {
                out.drawn += 1;
                let e = m.matrix().elements;
                let place = [e[12], e[14]].map(|v| (v * 100.).round() as i64);
                if slabs.junction(e[12], e[13], e[14], 1.5) {
                    let n = still.get(&place).map_or(0, |n| n + 1);
                    if n > 10 && out.stood.insert(place) && out.spots.len() < 12 {
                        out.spots.push(format!("선 차 {:.0},{:.0} {time:.0}초", e[12], e[14]));
                    }
                    now.insert(place, n);
                }
            }
            still = now;
            let near = flow.vehicles().filter(|v| {
                let at = lane_position(v.lane, v.t);
                v3(at.x - p.x, 0., at.z - p.z).length() <= 535.
            });
            let drawn = traffic.pools[..16].iter().chain(&traffic.pools[19..]).map(|p| p.list.len()).sum::<usize>() + traffic.blinds().map(|b| b.2.len()).sum::<usize>();
            out.hidden += near.count().saturating_sub(drawn);
        }
    }
    out
}

#[test]
fn junctions_are_bare_and_kept_clear() {
    super::road_features();
    let spots = std::env::var("SPOTS").map_or(2, |n| n.parse().unwrap());
    let keys = lines(&["K1", "K2", "K4", "Kc"]);
    let found: Vec<(String, Count)> = keys.into_par_iter().filter(|k| k != "K9X").map(|key| (key.clone(), count(&key, spots))).collect();
    let mut failed = vec![];
    for (key, c) in &found {
        let share = c.hidden as f64 / (c.drawn + c.hidden).max(1) as f64 * 100.;
        let (stood, cars) = (c.stood.len(), c.drawn / 270);
        println!("{key}: 교차로 안 차선 {:.0} / {:.0} m, 5초 넘게 선 차 {stood}, 겹쳐 빠진 차 {share:.2}%, 본 차 {cars}", c.paint, c.lanes);
        c.spots.iter().for_each(|s| println!("  {s}"));
        // 본 차선이나 차가 없으면 비어 있다고 할 수 없다.
        if c.lanes == 0. || c.drawn == 0 || c.paint > 0. || !c.stood.is_empty() || share > 1. {
            failed.push(key);
        }
    }
    assert!(failed.is_empty(), "교차로가 비지 않은 노선: {failed:?}");
}
