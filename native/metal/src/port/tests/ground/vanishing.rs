//! 보이는 거리 안에서 자동차가 한 장 사이에 없어지거나 생기거나 멀리 뛰지 않는지 전 노선에서 센다.
//! 카메라는 선로를 따라 달리고, 거리의 조각은 앱처럼 지나간 것부터 버리고 새것을 하나씩 받는다.
//! 열차가 지나는 건널목과, 구급차가 선 길 앞에서는 서서 본다.
//! `PLACES=all SPOTS=8 cargo test --release --test ground -- vanishing --nocapture`
use super::traffic::around;
use super::{land, lines};
use rayon::prelude::*;
use seoul_port::course::Course;
use seoul_port::geom::Vector3;
use seoul_port::material::Surfaces;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::gyeongwon_river::gyeongwon_crossings;
use seoul_port::scene::land::Cell;
use seoul_port::scene::road_flow::vehicle_half;
use seoul_port::scene::road_grade::Clear;
use seoul_port::scene::road_models::RoadVehicle;
use seoul_port::scene::road_rail::{crossing_poses, level_openings};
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
/// 구급차가 온다고 아는 장, 나타나는 장, 떠나는 장.
const HELP: [usize; 3] = [200, 230, 830];
/// 한 번 보는 동안의 카메라와 그 앞의 일.
struct Look {
    from: f64,
    run: f64,
    /// 이만큼의 장을 달린 뒤에 선다.
    drive: usize,
    /// 열차가 카메라의 자리를 지나 건널목이 닫혔다 열린다.
    train: bool,
    /// 달리는 차가 있던 자리에 구급차가 선다.
    help: bool,
}
/// 까닭마다 센 수.
#[derive(Default)]
struct Count {
    looks: usize,
    /// 구급차가 선 횟수.
    stood: usize,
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
fn count(key: &str, looks: impl Fn(&Course, &[f64]) -> Vec<Look>) -> Count {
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
    for Look { from, run, drive, train, help } in looks(&c, &open) {
        out.looks += 1;
        // 구급차의 자리와 방향.
        let mut place: Option<(Vector3, f64)> = None;
        let mut tiles: HashMap<Cell, Vec<Arc<TrafficLane>>> = HashMap::new();
        // 온 차례대로.
        let mut have: Vec<Cell> = vec![];
        let mut traffic = RoadTraffic::new();
        let mut before: HashMap<u64, [f64; 2]> = HashMap::new();
        // 앞 장에서 옮긴 거리와 한자리에 선 장의 수.
        let mut moves: HashMap<u64, (f64, usize)> = HashMap::new();
        let mut driven: HashSet<u64> = HashSet::new();
        let mut middles: Vec<([f64; 2], u64)> = vec![];
        // 구급차가 떠난 뒤에 오래 선 차도 셀 만큼 본다.
        let frames = if help { HELP[2] + STUCK + 50 } else { if drive < FRAMES { drive + STUCK + 50 } else { FRAMES } };
        for step in 0..frames {
            let (time, d) = (500. + step as f64 * FRAME, from + step.min(drive) as f64 * FRAME * run);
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
            if train {
                // 900 m 앞에서 다가오는 열차.
                let poses = crossing_poses(&c, from + (step as f64 * FRAME * RUN - 900.), time, Vec::new);
                traffic.shut = poses.iter().map(|p| p.blink >= 0.).collect();
            }
            if help && step == HELP[0] {
                let near = |v: &(u64, Vector3, f64)| (40. ..300.).contains(&(v.1.x - p.x).hypot(v.1.z - p.z));
                let cars = traffic.driving().filter(|v| !v.bike && v.bend.is_none()).map(|v| {
                    let (at, _, yaw) = vehicle_pose(&v);
                    (v.name, at, yaw)
                });
                place = cars.filter(near).min_by_key(|v| v.0).map(|v| (v.1, v.2));
                traffic.close(place.into_iter(), false);
            }
            if place.is_some() && step == HELP[1] {
                out.stood += 1;
                traffic.close(place.into_iter(), true);
            }
            if place.is_some() && step == HELP[2] {
                traffic.close(std::iter::empty(), true);
            }
            let stands = place.filter(|_| (HELP[1]..HELP[2]).contains(&step));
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
                            // 구급차 뒤의 줄은 막힌 것이 아니다.
                            let still = if far < 0.01 && stands.is_none() { last.map_or(0, |m| m.1) + 1 } else { 0 };
                            if still == STUCK {
                                out.note("오래 섬", crossing(*at), *at, time);
                            }
                            moved.insert(*name, (far, still));
                        }
                        // 구급차가 나타나는 장에 그 자리에 갇혀 있던 차.
                        None if step == HELP[1] && stands.is_some_and(|(q, _)| (q.x - at[0]).hypot(q.z - at[1]) < 14.) => (),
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
            for v in traffic.driving() {
                let (at, _, yaw) = vehicle_pose(&v);
                let at = [at.x, at.z];
                if let Some((q, turn)) = stands.filter(|_| !v.bike) {
                    let mut grid = VehicleGrid::default();
                    grid.claim(q, turn.sin(), turn.cos(), RoadVehicle::Sedan);
                    if !grid.claim(vehicle_pose(&v).0, yaw.sin(), yaw.cos(), v.kind) {
                        out.note("구급차를 뚫음", crossing(at), at, time);
                    }
                }
                // 1초를 선 차가 선로의 가운데에 걸리는가. 두 선로의 바깥 레일까지 3 m로 본다(어림).
                let Some((_, [a, b])) = v.lane.track.filter(|_| v.bend.is_none()) else { continue };
                let s = (v.lane.offset + v.t * v.lane.length) * v.lane.sign;
                if (s - (a + b) / 2.).abs() < 3. + vehicle_half(v.kind) && away(at) < SEEN && moved.get(&v.name).is_some_and(|m: &(f64, usize)| m.1 == 10) {
                    out.note("선로 위에 섬", crossing(at), at, time);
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
    let looks = |_: &Course, open: &[f64]| -> Vec<Look> { (0..spots).map(|n| Look { from: open[(open.len() * (2 * n + 1)) / (2 * spots)], run: RUN, drive: FRAMES, train: false, help: false }).collect() };
    let found: Vec<(String, Count)> = keys.into_par_iter().filter(|k| k != "K9X").map(|key| (key.clone(), count(&key, looks))).collect();
    judge(&found, true);
}
/// 달려온 뒤에 서서 본다. 합칠 자리를 지나친 차가 끝이 보이는 순간에 서서, 보이는 동안 풀리지 않고 옆 차로까지 막던 자리들이다(셈).
#[test]
fn cars_that_missed_their_merge_do_not_stand_in_sight() {
    super::road_features();
    const PLACES: [(&str, [f64; 2]); 4] = [("K1", [-11600., 7700.]), ("K1", [-1900., 4500.]), ("K4", [800., 7600.]), ("Kc", [-17000., -10500.])];
    let looks = |c: &Course, open: &[f64]| -> Vec<Look> {
        let near = |[x, z]: [f64; 2]| {
            let far = |d: &f64| (c.frame(*d).x - x).hypot(c.frame(*d).z - z);
            open.iter().copied().min_by(|a, b| far(a).total_cmp(&far(b))).filter(|d| far(d) < 1500.)
        };
        let places = PLACES.iter().filter(|p| p.0 == c.line.code);
        places.filter_map(|p| near(p.1)).map(|from| Look { from, run: RUN, drive: 450, train: false, help: false }).collect()
    };
    let found: Vec<(String, Count)> = lines(&["K1", "K4", "Kc"]).into_par_iter().filter(|key| PLACES.iter().any(|p| p.0 == key)).map(|key| (key.clone(), count(&key, looks))).collect();
    let looked = found.iter().map(|(_, c)| c.looks).sum::<usize>();
    let asked = PLACES.iter().filter(|p| found.iter().any(|(key, _)| key == p.0)).count();
    assert_eq!(looked, asked, "가까운 선로를 찾지 못한 자리가 있다");
    judge(&found, true);
}
/// 선로 위에서 차로 수가 바뀌는 문산을 비롯해, 노선이 지나는 건널목마다 열차가 지나가는 동안을 본다.
#[test]
fn cars_neither_vanish_nor_stand_on_level_crossings() {
    super::road_features();
    let looks = |c: &Course, _: &[f64]| -> Vec<Look> {
        let gates = gyeongwon_crossings(c);
        let barriers = gates.0.iter().filter(|p| !p.service).map(|p| p.d);
        let mut at: Vec<f64> = level_openings(c).into_iter().map(|[d, _]| d).chain(barriers).filter(|d| !c.tunnel(*d)).collect();
        at.sort_by(f64::total_cmp);
        at.dedup_by(|b, a| *b - *a < 60.);
        at.into_iter().map(|from| Look { from, run: 0., drive: FRAMES, train: true, help: false }).collect()
    };
    let found: Vec<(String, Count)> = ["Kc", "KcN"].into_par_iter().map(|key| (key.to_string(), count(key, looks))).collect();
    assert!(found.iter().map(|(_, c)| c.looks).sum::<usize>() >= 5, "본 건널목이 적다");
    judge(&found, false);
}
/// 차로에 구급차가 서면 뒤의 차는 숨거나 뚫지 않고 그 앞에 서며, 떠나면 다시 간다.
#[test]
fn cars_stop_before_an_ambulance() {
    super::road_features();
    let looks = |_: &Course, open: &[f64]| -> Vec<Look> { (0..2).map(|n| Look { from: open[open.len() * (2 * n + 1) / 4], run: 0., drive: FRAMES, train: false, help: true }).collect() };
    let found: Vec<(String, Count)> = lines(&["K1", "K2"]).into_par_iter().map(|key| (key.clone(), count(&key, looks))).collect();
    assert!(found.iter().any(|(_, c)| c.stood > 0), "구급차가 선 길이 없다");
    judge(&found, true);
}
/// `junctions`이면 교차로도 하나는 보았어야 한다.
fn judge(found: &[(String, Count)], junctions: bool) {
    let mut failed = vec![];
    for (key, c) in found {
        let share = c.over as f64 / c.drawn.max(1) as f64 * 100.;
        println!("{key}: 본 교차로 {}, 그린 차 {:.0}, 겹친 차 {share:.2}%", c.junctions.len(), c.drawn as f64 / (FRAMES * c.looks.max(1)) as f64);
        c.piles.iter().take(8).for_each(|s| println!("    {s}"));
        let mut lost: Vec<_> = c.lost.iter().collect();
        lost.sort();
        lost.iter().for_each(|((why, crossing), n)| println!("  {why} ({}) {n}", if *crossing { "교차로" } else { "길" }));
        c.spots.iter().for_each(|s| println!("    {s}"));
        // 본 차가 없으면 사라지지 않았다고 할 수 없다.
        if !c.lost.is_empty() || c.drawn == 0 || junctions && c.junctions.is_empty() || share > 1. {
            failed.push(key);
        }
    }
    assert!(failed.is_empty(), "보이는 차가 사라지거나 뛴 노선: {failed:?}");
}
