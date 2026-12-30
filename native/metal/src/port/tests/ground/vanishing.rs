//! 보이는 거리 안에서 자동차가 한 장 사이에 없어지거나 생기거나 멀리 뛰지 않는지 전 노선에서 센다.
//! 카메라는 선로를 따라 달리고, 거리의 조각은 앱처럼 지나간 것부터 버리고 새것을 하나씩 받는다.
//! `PLACES=all SPOTS=8 cargo test --release --test ground -- vanishing --nocapture`
use super::traffic::around;
use super::{land, lines};
use rayon::prelude::*;
use seoul_port::material::Surfaces;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::Cell;
use seoul_port::scene::road_grade::Clear;
use seoul_port::scene::road_traffic::{RoadTraffic, TrafficLane, VehicleGrid, vehicle_pose};
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::seoul_roads::{RoadTile, StreetSource};
use seoul_port::scene::street_finish::Streets;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// 이보다 먼 차는 화면에서 몇 점이라 나고 들어도 된다. 거리의 조각은 적어도 500 m까지 있다.
const SEEN: f64 = 480.;
/// 열차의 빠르기(m/s)와 한 장의 길이(초), 한 자리에서 보는 장의 수.
const RUN: f64 = 16.;
const FRAME: f64 = 0.1;
const FRAMES: usize = 1500;
/// 앞 장에서 옮긴 거리보다 이만큼 더 옮겨 가면 뛴 것이다.
const LEAP: f64 = 0.6;
/// 신호 한 바퀴가 90초다. 이보다 오래 한자리에 서면 막힌 것이다.
const STUCK: usize = 950;

/// 카메라에서 `reach` 안에 있으면서 다른 차와 몸이 겹친 차의 자리. 오토바이는 세지 않는다.
pub(super) fn overlapping(traffic: &RoadTraffic, [x, z]: [f64; 2], reach: f64) -> Vec<[f64; 2]> {
    let mut grid = VehicleGrid::default();
    let mut out = vec![];
    for v in traffic.driving().filter(|v| !v.bike) {
        let (p, _, yaw) = vehicle_pose(&v);
        if (p.x - x).hypot(p.z - z) < reach && !grid.claim(p, yaw.sin(), yaw.cos(), v.kind) {
            out.push([p.x, p.z]);
        }
    }
    out
}
/// 까닭마다 센 수.
#[derive(Default)]
struct Count {
    /// 본 교차로.
    junctions: HashSet<u64>,
    /// 그린 차를 장마다 센 수.
    drawn: usize,
    /// 겹쳐 그린 차를 장마다 센 수와 몇 자리. 차를 숨기지 않는 대신 겹치지 않아야 한다.
    over: usize,
    piles: Vec<String>,
    /// 까닭과 교차로 안팎마다 센 수, 몇 자리.
    lost: HashMap<(&'static str, bool), usize>,
    spots: Vec<String>,
}
impl Count {
    fn note(&mut self, why: &'static str, crossing: bool, at: [f64; 2], time: f64) {
        let n = self.lost.entry((why, crossing)).or_default();
        *n += 1;
        if *n <= 3 {
            self.spots.push(format!("{why} {:.0},{:.0} {time:.1}초", at[0], at[1]));
        }
    }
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
    let build = |cell: Cell| {
        let near = (-2..=2).flat_map(|i| (-2..=2).map(move |j| (cell.0 + i, cell.1 + j))).collect();
        let streets = Streets { roads: land.roads.clone(), tiles: Arc::new(near) };
        let mut grove = Batch::new(&c, &kit, "");
        grove.streets = Some(streets.check());
        RoadTile::new(&source, &grove, cell, &streets).traffic
    };
    for n in 0..spots {
        let from = open[(open.len() * (2 * n + 1)) / (2 * spots)];
        let mut tiles: HashMap<Cell, Vec<Arc<TrafficLane>>> = HashMap::new();
        // 온 차례대로.
        let mut have: Vec<Cell> = vec![];
        let mut traffic = RoadTraffic::new();
        let mut before: HashMap<u64, [f64; 2]> = HashMap::new();
        // 앞 장에서 옮긴 거리와 한자리에 선 장의 수.
        let mut moves: HashMap<u64, (f64, usize)> = HashMap::new();
        let mut driven: HashSet<u64> = HashSet::new();
        let mut middles: Vec<([f64; 2], u64)> = vec![];
        for step in 0..FRAMES {
            let (time, d) = (500. + step as f64 * FRAME, from + step as f64 * FRAME * RUN);
            if d > c.length {
                break;
            }
            let p = c.frame(d);
            let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
            let wanted: Vec<Cell> = (i - 2..=i + 2).flat_map(|a| (j - 2..=j + 2).map(move |b| (a, b))).collect();
            let old = have.len();
            have.retain(|c| wanted.contains(c));
            let mut changed = have.len() != old || step == 0;
            let missing: Vec<Cell> = wanted.iter().filter(|c| !have.contains(c)).copied().collect();
            for cell in missing.into_iter().take(if step == 0 { 25 } else { 1 }) {
                have.push(cell);
                changed = true;
            }
            if changed {
                for cell in &have {
                    tiles.entry(*cell).or_insert_with(|| build(*cell));
                }
                middles.clear();
                for lane in have.iter().flat_map(|c| &tiles[c]) {
                    for (g, id) in lane.gates.iter().filter_map(|g| Some((g, g.junction?))) {
                        let s = (g.stop + g.clear) / 2.;
                        middles.push(([lane.x + lane.dx * s, lane.z + lane.dz * s], id));
                    }
                }
            }
            let lanes = || have.iter().flat_map(|c| tiles[c].iter().cloned()).collect();
            traffic.arrange(p.x, p.z, time, true, lanes, changed, false);
            let away = |[x, z]: [f64; 2]| (x - p.x).hypot(z - p.z);
            let now: HashMap<u64, [f64; 2]> = traffic.drawn().collect();
            let on: HashSet<u64> = traffic.driving().map(|v| v.name).collect();
            out.drawn += now.len();
            let over = overlapping(&traffic, [p.x, p.z], SEEN);
            out.over += over.len();
            if step % 100 == 0 {
                out.piles.extend(over.iter().take(2).map(|p| format!("겹침 {:.0},{:.0} {time:.1}초", p[0], p[1])));
            }
            out.junctions.extend(middles.iter().filter(|m| away(m.0) < SEEN).map(|m| m.1));
            let crossing = |at: [f64; 2]| middles.iter().any(|(m, _)| (m[0] - at[0]).hypot(m[1] - at[1]) < 30.);
            let mut moved = HashMap::new();
            if step > 0 {
                for (name, at) in before.iter().filter(|(_, at)| away(**at) < SEEN) {
                    match now.get(name) {
                        Some(to) => {
                            let far = (to[0] - at[0]).hypot(to[1] - at[1]);
                            let last = moves.get(name);
                            if far > last.map_or(2.5, |m| m.0) + LEAP {
                                out.note("뜀", crossing(*at), *at, time);
                            }
                            let still = if far < 0.01 { last.map_or(0, |m| m.1) + 1 } else { 0 };
                            if still == STUCK {
                                out.note("오래 섬", crossing(*at), *at, time);
                            }
                            moved.insert(*name, (far, still));
                        }
                        None if on.contains(name) => out.note("겹쳐 숨음", crossing(*at), *at, time),
                        None if changed => out.note("조각이 바뀌며 없어짐", crossing(*at), *at, time),
                        None => out.note("길이 끝나 없어짐", crossing(*at), *at, time),
                    }
                }
                for (name, at) in now.iter().filter(|(name, at)| !before.contains_key(*name) && away(**at) < SEEN) {
                    let why = match (driven.contains(name), changed) {
                        (true, _) => "숨었다 나옴",
                        (_, true) => "조각이 바뀌며 생김",
                        _ => "길이 시작하며 생김",
                    };
                    out.note(why, crossing(*at), *at, time);
                }
            }
            (before, driven, moves) = (now, on, moved);
        }
    }
    out
}

#[test]
fn cars_in_sight_neither_vanish_nor_jump() {
    super::road_features();
    let spots = std::env::var("SPOTS").map_or(2, |n| n.parse().unwrap());
    let keys = lines(&["K1", "K2", "K4", "Kc", "KcN", "Kg"]);
    let found: Vec<(String, Count)> = keys.into_par_iter().filter(|k| k != "K9X").map(|key| (key.clone(), count(&key, spots))).collect();
    let mut failed = vec![];
    for (key, c) in &found {
        let share = c.over as f64 / c.drawn.max(1) as f64 * 100.;
        println!("{key}: 본 교차로 {}, 그린 차 {:.0}, 겹친 차 {share:.2}%", c.junctions.len(), c.drawn as f64 / (FRAMES * spots) as f64);
        c.piles.iter().take(8).for_each(|s| println!("    {s}"));
        let mut lost: Vec<_> = c.lost.iter().collect();
        lost.sort();
        lost.iter().for_each(|((why, crossing), n)| println!("  {why} ({}) {n}", if *crossing { "교차로" } else { "길" }));
        c.spots.iter().for_each(|s| println!("    {s}"));
        // 본 차가 없으면 사라지지 않았다고 할 수 없다.
        if !c.lost.is_empty() || c.drawn == 0 || c.junctions.is_empty() || share > 1. {
            failed.push(key);
        }
    }
    assert!(failed.is_empty(), "보이는 차가 사라지거나 뛴 노선: {failed:?}");
}
