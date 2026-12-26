//! 지도의 측선이 땅에서 뜨지 않고 서로 이어지는지 본다. 자리와 모양은 그려지는
//! 그대로 읽는다. 측선은 배경이고 열차가 다니지 않는다.
use super::{land, lines};
use seoul_port::material::{Mat, Surfaces, mat};
use seoul_port::model::Model;
use seoul_port::scene::daebang::underpass_roof;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::{Land, SideTrack, Surface};
use seoul_port::scene::way::side_roads;
use seoul_port::scene::wayside::cross_section;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

type Columns = [[f64; 3]; 4];
fn placed(model: &Model, key: Mat) -> Vec<Columns> {
    let draws = model.draws.iter().filter(|d| d.material == key);
    draws.flat_map(|d| d.instances.iter().map(|i| i.columns.map(|c| c.map(f64::from)))).collect()
}
fn long(v: [f64; 3]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}
fn middle(m: &Columns) -> [i64; 2] {
    [0, 2].map(|k| (m[3][k] * 50.).round() as i64)
}

#[test]
fn side_tracks_lie_on_the_ground_and_join() {
    let kit: Arc<Surfaces> = Surfaces::open();
    let mut failed = vec![];
    for key in lines(&["K1", "Kc", "Kf"]) {
        for dir in [1., -1.] {
            let (c, land) = land(&key, dir);
            let (mut seen, mut cells) = (HashSet::new(), HashSet::new());
            for d in (0..).map(|i| f64::from(i) * 4.).take_while(|d| *d < c.length + 4.) {
                if c.tunnel(d) && c.tunnel(d + 335.) && c.tunnel(d - 335.) {
                    continue;
                }
                let p = c.frame(d);
                let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
                if seen.insert((i, j)) {
                    cells.extend((i - 2..=i + 2).flat_map(|a| (j - 2..=j + 2).map(move |b| (a, b))));
                }
            }
            let (mut beds, mut spans, mut floating, mut joined, mut widest) = (0, 0, vec![], 0, (0f64, [0; 2]));
            // The level of the rails at each end of a track, by its place.
            let mut ends: HashMap<[i64; 2], Vec<f64>> = HashMap::new();
            for cell in cells {
                let over = land.over_roads(cell);
                // 짧은 다리는 바닥판과 보로 받치고 땅에 닿지 않는다.
                let decks = land.siding_bridges(cell);
                let b = Batch::new(&c, &kit, "");
                land.sidetracks(&b, cell);
                let model = b.finish();
                let walls: HashMap<_, _> = placed(&model, Mat::SEOUL_PIER).into_iter().map(|m| (middle(&m), m)).collect();
                for bed in placed(&model, mat("yard-ballast")) {
                    beds += 1;
                    let deck = |t: &SideTrack| ((t.x + t.u) / 2. - bed[3][0]).hypot((t.z + t.v) / 2. - bed[3][2]) < 0.05;
                    if decks.iter().any(deck) {
                        spans += 1;
                        continue;
                    }
                    let foot = walls.get(&middle(&bed)).unwrap_or(&bed);
                    let [across, up, along, at] = *foot;
                    let roof = (c.track.han.is_some() && at[1] > 24.).then(|| underpass_roof(at[0], at[2])).flatten();
                    // 다른 선로의 위를 건너는 토막은 그 선로의 지붕까지만 내려간다.
                    let bridge = over.iter().find(|([x, z, u, v], ..)| ((x + u) / 2. - at[0]).hypot((z + v) / 2. - at[2]) < 0.05);
                    let level = |x: f64, z: f64| bridge.map_or(land.ground(x, z), |(.., roof)| roof.max(land.ground(x, z)));
                    let count = long(along).ceil();
                    let mut low = f64::INFINITY;
                    for i in 0..=count as usize {
                        for side in [-0.5, 0., 0.5] {
                            let q: [f64; 3] = std::array::from_fn(|k| {
                                at[k] + side * across[k] - 0.5 * up[k] + (i as f64 / count - 0.5) * along[k]
                            });
                            low = low.min(q[1] - roof.unwrap_or_else(|| level(q[0], q[2])));
                        }
                    }
                    if low > 0.02 {
                        floating.push((at.map(f64::round), low));
                    }
                }
                // The bright heads of the rails, without the overlap at both ends.
                for [_, _, along, at] in placed(&model, Mat::CHROME).into_iter().filter(|m| (long(m[1]) - 0.018).abs() < 1e-4) {
                    let share = 0.5 * (1. - 0.04 / long(along));
                    let normal = [along[2], -along[0]].map(|v| v / along[0].hypot(along[2]));
                    for sign in [-share, share] {
                        let q: [f64; 3] = std::array::from_fn(|k| at[k] + sign * along[k]);
                        // Both rails of a pair meet at the mapped node.
                        for side in [-0.751, 0.751] {
                            let node = [q[0] + normal[0] * side, q[2] + normal[1] * side].map(|v| (v * 50.).round() as i64);
                            ends.entry(node).or_default().push(q[1]);
                        }
                    }
                }
            }
            for (node, levels) in ends.iter().filter(|(_, l)| l.len() >= 4) {
                let (low, high) = levels.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), y| (a.min(*y), b.max(*y)));
                joined += 1;
                if high - low > widest.0 {
                    widest = (high - low, node.map(|v| v / 50));
                }
            }
            println!("{key} {dir}: 측선 {beds}칸(다리 {spans}), 뜬 칸 {}, 이음 {joined}곳, 높이 차 최대 {:.3} m {:?}", floating.len(), widest.0, widest.1);
            for (at, gap) in floating.iter().take(5) {
                println!("  {at:?} {gap:.2} m");
            }
            if !floating.is_empty() || widest.0 > 0.02 {
                failed.push(format!("{key} {dir}"));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

/// 배경 선로가 열차가 달리는 선로의 위를 건너는 모든 자리. 역에서 잰 거리와 높이 차를 적는다.
#[test]
#[ignore = "a table of the whole network"]
fn side_tracks_over_the_roads() {
    let all: Vec<&str> = super::FILES.net.iter().map(|l| &*l.code).collect();
    for key in lines(&all) {
        for dir in [1., -1.] {
            let (c, land) = land(&key, dir);
            // 칸마다 가장 가까운 선로의 자리. 배경 선로는 두 칸 밖까지 그린다.
            let mut cells: HashMap<(i32, i32), Vec<f64>> = HashMap::new();
            for d in (0..).map(|i| f64::from(i) * 4.).take_while(|d| *d < c.length + 4.) {
                let p = c.frame(d);
                let (i, j) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
                for cell in (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))) {
                    cells.entry(cell).or_default().push(d);
                }
            }
            let mut found = vec![];
            for (cell, near) in &cells {
                for ([x, z, u, v], rail, roof) in land.over_roads(*cell) {
                    let (mx, mz) = ((x + u) / 2., (z + v) / 2.);
                    let off = |d: &f64| (c.frame(*d).x - mx).hypot(c.frame(*d).z - mz);
                    let d = near.iter().copied().min_by(|a, b| off(a).total_cmp(&off(b))).unwrap();
                    found.push((d, off(&d), (u - x).hypot(v - z), rail - roof + 6.05, [mx, mz]));
                }
            }
            found.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut runs: Vec<Vec<(f64, f64, f64, f64, [f64; 2])>> = vec![];
            for at in found {
                match runs.last_mut().filter(|run| at.0 - run.last().unwrap().0 < 60.) {
                    Some(run) => run.push(at),
                    None => runs.push(vec![at]),
                }
            }
            for run in runs {
                let (from, to) = (run[0].0, run[run.len() - 1].0);
                let s = c.stations.iter().rfind(|s| s.d <= from).unwrap_or(&c.stations[0]);
                let low = run.iter().map(|r| r.3).fold(f64::INFINITY, f64::min);
                let off = run.iter().map(|r| r.1).fold(f64::INFINITY, f64::min);
                let long: f64 = run.iter().map(|r| r.2).sum();
                println!(
                    "OVER {key} {dir} {} {:+.0}~{:+.0} m, 토막 {}개 {long:.0} m, 레일 차 {low:.2} m, 옆 {off:.1} m, {:.0?}",
                    s.stop.name, from - s.d, to - s.d, run.len(), run[0].4
                );
            }
        }
    }
}

/// 남영 북쪽에서 줄기가 그리는 경부 본선이 끝나는 자리에 배경 선로가 틈과 턱 없이 이어진다.
#[test]
fn the_mains_run_on_into_the_mapped_tracks_north_of_namyeong() {
    use seoul_port::scene::land::Land;
    use seoul_port::seoul::map::l1::north_end;
    let mut failed = vec![];
    for key in ["K1", "K1S", "K1D"] {
        for dir in [1., -1.] {
            let (c, land) = land(key, dir);
            let Some(([x, z], [dx, dz], rail)) = north_end(&c.map()) else { continue };
            let (i, j) = ((x / 250.).floor() as i32, (z / 250.).floor() as i32);
            let rows: Vec<_> = (i - 1..=i + 1).flat_map(|a| (j - 1..=j + 1).map(move |b| (a, b))).flat_map(|cell| land.background_tracks(cell)).collect();
            // 본선은 가운데에서 2 m 안팎의 양쪽에 있다.
            for side in [-1., 1.] {
                let near = rows.iter().flat_map(|s| [([s.x, s.z], s.y), ([s.u, s.v], s.h)]).filter_map(|([a, b], y)| {
                    let (t, q) = ((a - x) * dx + (b - z) * dz, (b - z) * dx - (a - x) * dz);
                    (t.abs() < 0.3 && (q * side - 2.).abs() < 0.4).then_some((y + 0.593 - rail).abs())
                });
                let step = near.fold(f64::INFINITY, f64::min);
                if step > 0.05 {
                    failed.push(format!("{key} {dir} {side}: 턱 {step:.2} m"));
                }
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

/// 지도의 조각이 장면이 그리는 대피선이나 바깥 본선 위에 한 번 더 놓이지 않는다. 두 선형은 1 m쯤
/// 어긋나므로 겹치면 레일이 두 벌로 보인다.
#[test]
fn no_side_track_doubles_a_loop() {
    let mut failed = vec![];
    for key in lines(&["K1S", "K4", "Kh", "Ki"]) {
        let (c, land) = land(&key, 1.);
        let mut cells: HashMap<(i32, i32), f64> = HashMap::new();
        for d in (0..).map(|i| f64::from(i) * 20.).take_while(|d| *d < c.length) {
            if !c.tunnel(d) {
                let p = c.frame(d);
                cells.entry(((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32)).or_insert(d);
            }
        }
        // 조각의 처음, 가운데, 끝이 대피선에서 벗어난 거리.
        let off = |[x, z, u, v]: [f64; 4], near: f64| {
            let at = [0., 0.5, 1.].map(|t| {
                let (d, q) = cross_section(&c, x + (u - x) * t, z + (v - z) * t, near);
                let loops = side_roads(&c, d).filter(|x| x.abs() > 0.1);
                loops.map(|x| (x - q).abs()).fold(f64::INFINITY, f64::min)
            });
            at.into_iter().fold(0., f64::max)
        };
        let (mut left, mut twice) = (0., vec![]);
        for (cell, near) in cells {
            for row in land.data.yards.get(&cell).into_iter().flatten() {
                left += if off(*row, near) < 1.5 { (row[2] - row[0]).hypot(row[3] - row[1]) } else { 0. };
            }
            for t in land.background_tracks(cell) {
                let level = c.frame(cross_section(&c, t.x, t.z, near).0).y;
                if (t.y + 0.593 - level).abs() < 1.5 && off([t.x, t.z, t.u, t.v], near) < 1.5 {
                    twice.push([t.x, t.z, (t.u - t.x).hypot(t.v - t.z)].map(f64::round));
                }
            }
        }
        println!("{key}: 부본선 위의 지도 조각 {left:.0} m, 그 가운데 그려진 것 {}칸 {:?}", twice.len(), &twice[..twice.len().min(12)]);
        assert!(left > 500., "{key}: 견줄 조각이 없다");
        if !twice.is_empty() {
            failed.push(format!("{key} {}", twice.len()));
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}
