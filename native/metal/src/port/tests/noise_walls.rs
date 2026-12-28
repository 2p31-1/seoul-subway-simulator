//! 구간 표의 방음벽이 어느 노선에서도 열차가 지나는 자리에 들어오지 않는지 본다.
//! 벽에서 선로 쪽으로 가장 나온 곳(지주, 꺾인 갓)과 그 노선의 모든 선로(측선, 유치선 포함)
//! 중심 사이를 1 m마다 잰다. 지도에 있는 옆 측선과 승강장에 겹치지 않는지도 본다.
//! 여유가 2.1 m보다 좁은 자리는 실패로 치지 않고 목록으로만 찍는다.
//! 벽이 지나가는 건물도 목록으로 찍는다. 전주는 여기서 보지 않는다.
//! `WALL_LIST=1`이면 노선별 구간 표를 함께 찍는다.
#![cfg(feature = "oracle")]
use seoul_port::course::Course;
use seoul_port::scene::building_clearance::inside_building;
use seoul_port::scene::clearance::Clearance;
use seoul_port::scene::infill::load_seoul_buildings;
use seoul_port::scene::land::{Land, SideTrack, Surface};
use seoul_port::scene::other_lines::pair_beyond;
use seoul_port::scene::seoul_facades::{SeoulBlock, seoul_roof_height};
use seoul_port::scene::seoul_land::{LandData, SeoulLand};
use seoul_port::scene::sidetrack_support::on_platform;
use seoul_port::scene::verge::{barriers, nearest_face};
use seoul_port::scene::seongsu::junction_faces;
use seoul_port::seoul::seongsu::{seongsu_cell, yard_cell};
use seoul_port::seoul::network::{Database, departure, seoul_network};
use std::collections::HashMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

/// 차체 절반 1.6 m에 흔들림 0.2 m를 더한 값.
const GAUGE: f64 = 1.8;
/// 이보다 좁으면 겹치지 않아도 목록에 적는다.
const TIGHT: f64 = 2.1;

#[test]
fn walls_clear_the_trains() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../");
    seoul_port::seoul::city::set_source_dir(format!("{root}native/assets"));
    let db = Database::read(&std::fs::read(format!("{root}native/assets/data/seoul.json")).unwrap()).unwrap();
    let net = Arc::new(seoul_network(&db));
    let data = LandData::load().unwrap();
    let houses = load_seoul_buildings().unwrap();
    let mut blocks: HashMap<(i32, i32), Vec<&SeoulBlock>> = HashMap::new();
    houses.iter().for_each(|h| blocks.entry(((h.x / 100.).floor() as i32, (h.z / 100.).floor() as i32)).or_default().push(h));
    let list = std::env::var("WALL_LIST").is_ok();
    let mut built = vec![];
    let (mut close, mut tight, mut sidings, mut floors, mut runs, mut metres) = (vec![], vec![], vec![], vec![], 0, 0.);
    for line in net.iter() {
        for dir in [1., -1.] {
            // 끝 역이 타는 곳이 아닌 노선은 다음 역에서 떠난다.
            let n = line.stops.len();
            let c = (0..n)
                .map(|i| if dir > 0. { i } else { n - 1 - i })
                .find_map(|i| {
                    catch_unwind(AssertUnwindSafe(|| {
                        let (plan, tracks) = departure(&db, &line.code, i, dir, None, None);
                        Course::new(&plan.line, plan.dir, &tracks)
                    }))
                    .ok()
                })
                .unwrap_or_else(|| panic!("{} {dir}: 열차가 없음", line.code));
            let c = Arc::new(c);
            // 앱과 같이 상행에서도 그 노선의 한 장면으로 땅을 짓는다.
            let map = c.map();
            let rails = Arc::new(Clearance::new(&map));
            let land = SeoulLand::new(&map, &data, &rails);
            // 화면에 그리는 옆 측선. 250 m 칸마다 한 번만 고른다.
            let mut cells: HashMap<(i32, i32), Vec<SideTrack>> = HashMap::new();
            let mut fouled = |x: f64, y: f64, z: f64, (dx, dz): (f64, f64)| {
                let near = |q: f64| ((q - 11.) / 250.).floor() as i32..=((q + 11.) / 250.).floor() as i32;
                near(x).flat_map(|i| near(z).map(move |j| (i, j))).filter_map(|cell| {
                    let tracks = cells.entry(cell).or_insert_with(|| land.background_tracks(cell));
                    let past = tracks.iter().filter_map(|t| {
                        let (e, g) = (t.u - t.x, t.v - t.z);
                        let k = (((x - t.x) * e + (z - t.z) * g) / (e * e + g * g).max(1e-9)).clamp(0., 1.);
                        let (p, q) = (t.x + e * k - x, t.z + g * k - z);
                        (p.hypot(q) < GAUGE && (t.y + (t.h - t.y) * k - y).abs() < 3.).then_some(p * dx + q * dz + GAUGE)
                    });
                    past.reduce(f64::max)
                })
                .reduce(f64::max)
            };
            for run in barriers(&c, 0., c.length) {
                runs += 1;
                metres += run.last - run.first;
                let p = c.before(run.first);
                let q = &c.stations[(p.index + 1).min(c.stations.len() - 1)];
                if list {
                    println!("{} {dir} {}→{} {:.0}~{:.0} m {} {}", line.code, p.stop.name, q.stop.name, run.first - p.d, run.last - p.d, run.side, run.style);
                }
                let mut worst = (f64::INFINITY, 0.);
                let (mut siding, mut floor, mut house, mut shift) = (vec![], vec![], vec![], 0f64);
                for side in if run.side == 0. { vec![-1., 1.] } else { vec![run.side] } {
                    let n = (run.last - run.first).ceil();
                    for i in 0..=n as usize {
                        let d = run.first + (run.last - run.first) * i as f64 / n;
                        // 성수 갈림목과 기지의 벽은 seongsu.rs가 바깥 선로를 따라 따로 세운다. 아래에서 잰다.
                        let apart = [seongsu_cell(&c, d - 0.1, d + 0.1), yard_cell(&c, d - 0.1, d + 0.1)];
                        if apart.iter().flatten().any(|j| (d - j.start) * j.sign > 0. && (d - j.end) * j.sign <= 0.01) {
                            continue;
                        }
                        // 바깥에 경의선의 다른 두 선로가 있는 곳에서는 앱이 이 벽을 세우지 않는다(강매 남쪽).
                        if pair_beyond(&c, d, side) {
                            continue;
                        }
                        let f = c.frame(d);
                        let u = f.onto(nearest_face(&c, &run, side, d) * c.layout_sign(d));
                        let (x, z) = (f.x - f.dz * u, f.z + f.dx * u);
                        let near = rails.adjacent(x, z);
                        // 벽을 바깥으로 이만큼 물리면 비킨다.
                        let out = side * c.layout_sign(d);
                        if let Some(room) = fouled(x, f.y, z, (-f.dz * out, f.dx * out)) {
                            siding.push(d - p.d);
                            shift = shift.max(room);
                        }
                        let near_by = |q: f64| ((q - 60.) / 100.).floor() as i32..=((q + 60.) / 100.).floor() as i32;
                        let mut standing = near_by(x).flat_map(|i| near_by(z).map(move |j| (i, j))).filter_map(|k| blocks.get(&k)).flatten();
                        // 철길에 걸친 건물은 앱이 그리지 않는다.
                        if standing.any(|h| {
                            let base = land.ground(h.x, h.z);
                            inside_building(h, x, z)
                                && base < f.y + 3.
                                && base + seoul_roof_height(h, x, z) > f.y
                                && rails.floor(h.x, h.z, h.w + 0.2, h.l + 0.23, h.yaw * 0.001) <= base
                                && !land.on_track(h.x, h.z, h.w, h.l, h.yaw * 0.001)
                        }) {
                            house.push(d - p.d);
                        }
                        if on_platform(&c, x, z) {
                            floor.push(d - p.d);
                        }
                        // 위아래로 엇갈리는 선로는 뺀다.
                        if (near.height - f.y).abs() < 3. && near.distance < worst.0 {
                            worst = (near.distance, d - p.d);
                        }
                    }
                }
                let at = |v: &[f64]| format!("{} {dir} {}→{} {} {}: {:.0}~{:.0} m 자리, {}곳", line.code, p.stop.name, q.stop.name, run.style, run.side, v[0], v[v.len() - 1], v.len());
                if !siding.is_empty() {
                    // 고칠 때 볼 것: 이 구간에서 옆 측선이 선로 중심에서 바깥으로 떨어진 거리와 벽의 자리.
                    let side = if run.side == 0. { 1. } else { run.side };
                    for i in 0..=((run.last - run.first) / 10.) as usize {
                        let d = run.first + i as f64 * 10.;
                        let (f, sign) = (c.frame(d), c.layout_sign(d));
                        let mut found = vec![];
                        for a in -1..=1 {
                            for b in -1..=1 {
                                let cell = ((f.x / 250.).floor() as i32 + a, (f.z / 250.).floor() as i32 + b);
                                for t in land.background_tracks(cell) {
                                    // 이 자리의 단면과 만나는 곳
                                    let along = |x: f64, z: f64| (x - f.x) * f.dx + (z - f.z) * f.dz;
                                    let (p, q) = (along(t.x, t.z), along(t.u, t.v));
                                    if p * q > 0. || p == q {
                                        continue;
                                    }
                                    let k = p / (p - q);
                                    let (x, z) = (t.x + (t.u - t.x) * k, t.z + (t.v - t.z) * k);
                                    let out = f.flat((z - f.z) * f.dx - (x - f.x) * f.dz) * sign * side;
                                    if out.abs() < 30. {
                                        found.push(format!("{out:.1}"));
                                    }
                                }
                            }
                        }
                        println!("측선배치 {} {dir} {}→{} {:.0} m (구간 {:.4}) 벽 {:.1} 측선 {}", line.code, p.stop.name, q.stop.name, d - p.d, (d - p.d) / (q.d - p.d), nearest_face(&c, &run, side, d) * side, found.join(" "));
                    }
                    sidings.push(format!("{}, 바깥으로 {shift:.1} m", at(&siding)));
                }
                if !house.is_empty() {
                    built.push(at(&house));
                }
                if !floor.is_empty() {
                    floors.push(at(&floor));
                }
                if worst.0 < TIGHT {
                    let place = format!("{} {dir} {}→{} {} {}: {:.2} m ({:.0} m 자리)", line.code, p.stop.name, q.stop.name, run.style, run.side, worst.0, worst.1);
                    let into = if worst.0 < GAUGE { &mut close } else { &mut tight };
                    into.push(place);
                }
            }
            let mut worst = (f64::INFINITY, 0.);
            for (d, [x, y, z]) in junction_faces(&c) {
                let near = rails.adjacent(x, z);
                if (near.height - y).abs() < 3. && near.distance < worst.0 {
                    worst = (near.distance, d - c.before(d).d);
                }
            }
            if worst.0 < TIGHT {
                let place = format!("{} {dir} 성수 갈림목과 기지: {:.2} m ({:.0} m 자리)", line.code, worst.0, worst.1);
                let into = if worst.0 < GAUGE { &mut close } else { &mut tight };
                    into.push(place);
            }
        }
    }
    println!("구간 {runs}개, {metres:.0} m");
    for (what, found) in [("선로에 너무 가까운", &close), ("여유가 2.1 m보다 좁은", &tight), ("옆 측선과 겹치는", &sidings), ("승강장과 겹치는", &floors), ("건물을 지나는", &built)] {
        println!("{what} 벽 {}:\n{}", found.len(), found.join("\n"));
    }
    assert!(close.is_empty() && sidings.is_empty() && floors.is_empty(), "겹치는 벽: 선로 {}, 측선 {}, 승강장 {}", close.len(), sidings.len(), floors.len());
}
