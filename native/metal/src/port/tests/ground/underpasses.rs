//! 철길 밑 지하차도: 길과 차의 자리에 땅이 끼지 않는지, 내려가는 비탈이 너무 가파르지 않은지,
//! 옹벽이 땅과 만나는 곳에서 끝나는지 본다.
use super::wells::height;
use super::{land, lines};
use seoul_port::scene::road_network::{RoadId, RoadKind};
use std::collections::{BTreeMap, HashMap};

const TILE: f64 = 4096.;
/// 모든 운행. 양평의 지하차도에서 장면을 만들다 멈춘 것을 놓친 적이 있어 노선을 고르지 않는다.
const ALL: &[&str] = &["K1", "K1S", "K1D", "K1G", "K2", "K2S", "K2D", "K3", "K4", "K5", "K5M", "K6", "K7", "K8", "K9", "Ka", "Kb", "Kc", "KcS", "KcN", "KcD", "Kd", "Ke", "Kf", "KfG", "Kg", "Kh", "Ki", "Kj", "KjD", "Kp", "Kk", "Kl", "Km", "Kn", "Ko", "KoS"];

/// 둘레의 땅에서는 얕아도 선로의 둑을 지나는 굴에는 지붕과 어귀가 있고, 땅 위에 놓인 그 앞뒤의 길에는 옹벽이 없다. 고가와 다리
/// 밑의 굴은 땅 위의 길로 남는다.
#[test]
fn shallow_bores_through_the_bank_are_roofed() {
    /// 신도림과 구로 사이 공원로의 줄기와, 선로의 두 옆에서 땅 위로 이어지는 자리.
    const GONGWON: f64 = 900079.;
    const OPEN: [[f64; 2]; 2] = [[-8131., 6634.], [-8080.8, 6703.3]];
    /// 다리와 고가 밑의 굴: 노선, 줄기.
    const BELOW_DECKS: [(&str, f64); 2] = [("K1", 900057.), ("K2", 900062.)];
    fn all(land: &seoul_port::scene::seoul_land::SeoulLand, salt: f64) -> Vec<RoadId> {
        let ids = land.roads.cells().flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>());
        ids.filter(|id| land.roads[*id].salt == salt).collect()
    }
    for key in lines(&["K1", "K1S", "K1D", "K1G"]) {
        for dir in [1., -1.] {
            let (_, land) = land(&key, dir);
            let grade = &land.grade;
            let bores = seoul_port::scene::underpass::bores(grade, &|x, z| seoul_port::scene::land::Surface::ground(&land.surface, x, z));
            let mut under = 0;
            for id in all(&land, GONGWON) {
                let r = &land.roads[id];
                let bored = matches!(r.kind, RoadKind::Under { .. });
                assert_eq!(grade.trenches.contains_key(&id), bored, "{key} {dir}: ({:.0}, {:.0})", r.x, r.z);
                if !bored {
                    continue;
                }
                under += 1;
                let g = grade.profile(id);
                for t in [0.05, 0.5, 0.95] {
                    let (x, z, y) = (r.x + (r.u - r.x) * t, r.z + (r.v - r.z) * t, g.a + (g.b - g.a) * t);
                    let roof = bores.iter().map(|b| b.near(x, z)).find(|(gap, roof)| *gap < 0. && roof.is_some()).and_then(|(_, roof)| roof);
                    let roof = roof.unwrap_or_else(|| panic!("{key} {dir}: ({x:.0}, {z:.0})에 지붕이 없음"));
                    println!("{key} {dir}: ({x:.0}, {z:.0}) 도로 {y:.2}, 지붕 {roof:.2}, 땅 {:.2}", (grade.ground)(x, z));
                    assert!((4.4..5.2).contains(&(roof - y)), "{key} {dir}: 지붕이 도로에서 {:.2} m", roof - y);
                }
            }
            assert_eq!(under, 2, "{key} {dir}");
            for [x, z] in OPEN {
                assert!(bores.iter().all(|b| b.near(x, z).0 > 0.), "{key} {dir}: ({x:.0}, {z:.0})에 쓸데없는 옹벽");
            }
        }
    }
    for (key, salt) in BELOW_DECKS {
        for key in lines(&[key]).iter().filter(|k| *k == key) {
            let (_, land) = land(key, 1.);
            let ids = all(&land, salt);
            assert!(!ids.is_empty(), "{key} {salt}");
            assert!(ids.iter().all(|id| !land.grade.trenches.contains_key(id)), "{key}: 다리 밑의 길 {salt}에 옹벽이 섬");
        }
    }
}

/// 달리는 선로에서 먼 구내의 측선은 둘레의 땅까지 내려온다. 얕은 굴의 지붕이 그 선로 위로 솟지 않는다.
#[test]
fn shallow_roofs_stay_below_the_side_tracks() {
    /// 측선이 달리는 선로에서 23 m 넘게 떨어져 지나는 굴: 노선, 줄기.
    const YARDS: [(&str, f64); 6] = [("K1", 900013.), ("K1", 900044.), ("Kc", 900013.), ("Kc", 900044.), ("Kc", 900176.), ("Kf", 900031.)];
    let mut failed = vec![];
    for (key, salt) in YARDS {
        for key in lines(&[key]).iter().filter(|k| *k == key) {
            let (_, land) = land(key, 1.);
            let grade = &land.grade;
            let bores = seoul_port::scene::underpass::bores(grade, &|x, z| seoul_port::scene::land::Surface::ground(&land.surface, x, z));
            let mut roofed = 0;
            for r in land.roads.cells().flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>()).map(|id| &land.roads[id]).filter(|r| r.salt == salt) {
                let (n, turn) = ((r.length() / 4.).ceil().max(1.) as usize, -(r.u - r.x).atan2(r.v - r.z));
                for t in (0..n).map(|i| (i as f64 + 0.5) / n as f64) {
                    let (x, z) = (r.x + (r.u - r.x) * t, r.z + (r.v - r.z) * t);
                    let Some(roof) = bores.iter().map(|b| b.near(x, z)).filter(|(gap, _)| *gap < 0.).find_map(|(_, roof)| roof) else { continue };
                    roofed += 1;
                    let bed = grade.tracks.below(x, z, r.width, 0., turn);
                    if bed != f64::NEG_INFINITY && bed < roof - 0.31 {
                        failed.push(format!("{key} {salt} ({x:.0}, {z:.0}): 지붕 {roof:.2}, 측선의 노반 {bed:.2}"));
                    }
                }
            }
            println!("{key} {salt}: 지붕이 있는 칸 {roofed}");
            assert!(roofed > 0 || key != "K1", "{key} {salt}: 달리는 선로 밑에 지붕이 없음");
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}

#[test]
fn streets_pass_under_the_railway() {
    let mut failed = vec![];
    let mut seen = 0;
    for key in lines(ALL) {
        let (_, land) = land(&key, 1.);
        let grade = &land.grade;
        let mut ids: Vec<RoadId> = grade.trenches.keys().copied().collect();
        ids.sort_unstable();
        // 굴마다 이름, 자리, 깊이.
        let mut bores: BTreeMap<i64, (Option<String>, [f64; 2], f64, bool)> = BTreeMap::new();
        let known = land.roads.cells().flat_map(|c| land.roads.corrected(c).collect::<Vec<_>>());
        for id in known.filter(|id| matches!(land.roads[*id].kind, RoadKind::Under { .. })) {
            let (r, Some(g)) = (&land.roads[id], grade.known(id)) else { continue };
            let deep = (grade.ground)((r.x + r.u) / 2., (r.z + r.v) / 2.) - (g.a + g.b) / 2.;
            let e = bores.entry(r.salt as i64).or_insert((r.name.as_deref().map(str::to_string), [r.x, r.z], f64::NEG_INFINITY, false));
            e.2 = e.2.max(deep);
            e.3 |= grade.trenches.contains_key(&id);
            if g.blocked() {
                failed.push(format!("{key} 열차 자리에 막힘 {:?} ({:.0}, {:.0}) {:.1} {:.1}", r.name, r.x, r.z, g.a, g.roof));
            }
        }
        seen += bores.len();
        println!("{key}: 지하차도 {}, 그 가운데 땅 밑 {}, 옹벽이 있는 토막 {}", bores.len(), bores.values().filter(|b| b.3).count(), ids.len());
        for (name, [x, z], deep, on) in bores.values() {
            println!("  {} ({x:.0}, {z:.0}) 깊이 {deep:.1}{}", name.as_deref().unwrap_or("이름 없음"), if *on { "" } else { ", 땅 위" });
        }
        // 지붕이 길과 출구 앞의 땅을 덮은 곳(녹천 1번과 대방 6번 출구 앞).
        let mut lids: BTreeMap<i64, (Option<String>, [f64; 2], f64, usize)> = BTreeMap::new();
        for (id, at, over) in seoul_port::scene::underpass::bare_lids(grade) {
            let r = &land.roads[id];
            let e = lids.entry(r.salt as i64).or_insert((r.name.as_deref().map(str::to_string), at, over, 0));
            e.3 += 1;
            if over > e.2 {
                (e.1, e.2) = (at, over);
            }
        }
        for (name, [x, z], over, count) in lids.into_values() {
            failed.push(format!("{key} 지붕이 땅 위로 {over:.1} m 드러남 {} ({x:.0}, {z:.0}), {count}칸", name.as_deref().unwrap_or("이름 없음")));
        }
        let mut tiles: HashMap<(i32, i32), Vec<RoadId>> = HashMap::new();
        let mut nodes: HashMap<[u64; 2], Vec<RoadId>> = HashMap::new();
        for id in &ids {
            let r = &land.roads[*id];
            tiles.entry((((r.x + r.u) / 2. / TILE).floor() as i32, ((r.z + r.v) / 2. / TILE).floor() as i32)).or_default().push(*id);
            for p in [[r.x, r.z], [r.u, r.v]] {
                nodes.entry(p.map(f64::to_bits)).or_default().push(*id);
            }
            let g = grade.profile(*id);
            if g.blocked() {
                failed.push(format!("{key} 내려가는 길이 열차 자리에 막힘 {:?} ({:.0}, {:.0})", r.name, r.x, r.z));
            }
            let slope = (g.a - g.b).abs() / r.length();
            if slope > 0.12 {
                failed.push(format!("{key} 가파름 {:.0}% {:?} ({:.0}, {:.0})", slope * 100., r.name, r.x, r.z));
            }
        }
        // 옹벽이 끝나는 곳은 땅과 만나야 한다.
        for (p, list) in &nodes {
            let [x, z] = p.map(f64::from_bits);
            let r = &land.roads[list[0]];
            if list.len() == 1 && !matches!(r.kind, RoadKind::Under { .. }) {
                let deep = seoul_port::scene::land::Surface::ground(&land.surface, x, z) - grade.known_height(x, z).unwrap_or(f64::INFINITY);
                if deep > 1. {
                    failed.push(format!("{key} 옹벽 끝이 {deep:.1} m 깊이에서 끊김 {:?} ({x:.0}, {z:.0})", r.name));
                }
            }
        }
        for (tile, list) in tiles {
            let mesh = land.surface.mesh(tile);
            let middle = [tile.0, tile.1].map(|k| (f64::from(k) + 0.5) * TILE);
            // 32 m 칸마다 걸친 세모.
            let mut bins: HashMap<(i32, i32), Vec<[[f64; 3]; 3]>> = HashMap::new();
            let bin = |v: f64| (v / 32.).floor() as i32;
            for t in mesh.indices.as_chunks::<3>().0 {
                let t = t.map(|i| {
                    let p = mesh.vertices[i as usize].p();
                    [p.x + middle[0], p.y, p.z + middle[1]]
                });
                let span = |k: usize| t.iter().map(|p| p[k]).fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], v| [a.min(v), b.max(v)]).map(bin);
                let ([a, b], [c, d]) = (span(0), span(2));
                (a..=b).flat_map(|i| (c..=d).map(move |j| (i, j))).for_each(|k| bins.entry(k).or_default().push(t));
            }
            for id in list {
                let (r, g) = (&land.roads[id], grade.profile(id));
                let (l, half) = (r.length(), r.width / 2. - 0.2);
                let (dx, dz) = ((r.u - r.x) / l, (r.v - r.z) / l);
                let mut hits = 0;
                let clear = seoul_port::scene::underpass::headroom(r) - 0.02;
                for i in 0..(l / 1.5) as usize {
                    let t = 0.75 + i as f64 * 1.5;
                    let y = g.a + (g.b - g.a) * t / l;
                    for q in [-half, -half / 2., 0., half / 2., half] {
                        let (x, z) = (r.x + dx * t - dz * q, r.z + dz * t + dx * q);
                        let near = bins.get(&(bin(x), bin(z))).into_iter().flatten();
                        hits += near.filter_map(|t| height(t, x, z)).filter(|h| *h > y + 0.05 && *h < y + clear).count();
                    }
                }
                if hits > 0 {
                    failed.push(format!("{key} 땅이 낀 자리 {hits}점 {:?} ({:.0}, {:.0})-({:.0}, {:.0}) {:?}", r.name, r.x, r.z, r.u, r.v, grade.trenches[&id].covered));
                }
            }
        }
    }
    failed.iter().for_each(|f| println!("  {f}"));
    assert!(seen > 40, "지하차도가 너무 적다: {seen}");
    assert!(failed.is_empty(), "{}곳", failed.len());
}
