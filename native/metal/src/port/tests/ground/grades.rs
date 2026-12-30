//! 선로 근처 도로의 기울기를 맞춘 결과를 본다. 만나는 도로끼리 높이가 이어지고,
//! 오르막이 19%를 넘지 않고, 땅 밑으로 들어가지 않아야 한다.
//! 영등포 남쪽의 한 칸(2호선)은 가운데가 땅보다 조금 낮다.
use super::{land, lines};
use seoul_port::scene::land::{Land, Surface};
use seoul_port::scene::road_network::RoadKind;
use std::collections::HashMap;

#[test]
fn roads_near_the_line_join_without_steps_and_stay_on_the_land() {
    let mut failed = vec![];
    for key in lines(&["K1", "K2", "K7", "Ke"]) {
        for dir in [1., -1.] {
            let (c, land) = land(&key, dir);
            let mut cells = vec![];
            for d in (0..).map(|i| f64::from(i) * 50.).take_while(|d| *d < c.length) {
                if c.tunnel(d) {
                    continue;
                }
                let p = c.frame(d);
                let (u, v) = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
                cells.extend((u - 2..=u + 2).flat_map(|i| (v - 2..=v + 2).map(move |j| (i, j))));
            }
            cells.sort_unstable();
            cells.dedup();
            let (mut rows, mut buried, mut steep, mut most) = (0, 0, 0, 0f64);
            let mut nodes: HashMap<[u64; 2], [f64; 2]> = HashMap::new();
            for id in cells.into_iter().flat_map(|cell| land.roads.corrected(cell)) {
                let r = &land.roads[id];
                // Ways of the campuses follow the hill as it is.
                if r.length() < 1. || r.is_campus() {
                    continue;
                }
                rows += 1;
                let g = land.grade.profile(id);
                let slope = (g.a - g.b).abs() / r.length();
                most = most.max(slope);
                steep += usize::from(slope > 0.19 + 1e-6);
                // 옹벽 사이로 내려가는 지하차도는 underpasses.rs가 본다.
                let below = land.ground((r.x + r.u) / 2., (r.z + r.v) / 2.) - (g.a + g.b) / 2.;
                let sunk = !land.grade.trenches.contains_key(&id) && below > 0.;
                buried += usize::from(sunk);
                if sunk || slope > 0.19 + 1e-6 {
                    let name = r.name.as_deref().unwrap_or("-");
                    println!("  {name} ({:.0}, {:.0})-({:.0}, {:.0}) 폭 {} 다리 {} 기울기 {:.1}% 땅보다 {below:.2} m 낮음", r.x, r.z, r.u, r.v, r.width, r.bridge, slope * 100.);
                }
                for (x, z, y) in [(r.x, r.z, g.a), (r.u, r.v, g.b)] {
                    let level = nodes.entry([x.to_bits(), z.to_bits()]).or_insert([y, y]);
                    *level = [level[0].min(y), level[1].max(y)];
                }
            }
            let steps = nodes.values().filter(|[a, b]| b - a > 0.1).count();
            println!("{key} {dir}: 도로 {rows}, 턱 {steps}, 19% 넘음 {steep}, 땅 밑 {buried}, 최대 {:.2}%", most * 100.);
            if rows == 0 || steps > 0 || steep > 0 || buried > 1 {
                failed.push(format!("{key} {dir}"));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

/// 신도림과 구로 사이 공원로 네거리의 길이 언덕에 걸려 다리처럼 뜨거나 묻히지 않는다. 가운데 줄만 보면 풀밭이 길을 덮은 것을
/// 놓치므로 차도의 너비 전체를 본다. 풀이 덮은 까닭은 같은 자리를 지나는 두 길의 높이가 2 m 어긋난 것이었다.
#[test]
fn the_crossing_on_gongwon_ro_lies_on_the_ground() {
    /// 네거리의 가운데와, 거기서 만나는 길의 줄기.
    const CROSSING: [f64; 2] = [-8060., 6723.];
    const SALTS: [f64; 4] = [2052., 4923., 625., GONGWON];
    /// 남쪽에서 1호선의 둑을 지나 네거리로 올라오는 길.
    const GONGWON: f64 = 900079.;
    for key in lines(&["K1", "K1S", "K1D", "K1G", "K2", "K2D"]) {
        let (_, land) = land(&key, 1.);
        let level = land.road_base(CROSSING[0], CROSSING[1]);
        assert!((12. ..18.).contains(&level), "{key}: 네거리의 땅 {level:.1} m");
        let far = |x: f64, z: f64| (x - CROSSING[0]).hypot(z - CROSSING[1]);
        let mut seen = 0;
        let mut rows = vec![];
        for id in (-34..=-31).flat_map(|i| (25..=28).map(move |j| (i, j))).flat_map(|cell| land.roads.corrected(cell)) {
            let r = &land.roads[id];
            let near = far(r.x, r.z).min(far(r.u, r.v));
            if !SALTS.contains(&r.salt) || r.length() < 1. || near > 75. {
                continue;
            }
            // 네거리에 닿는 공원로의 토막은 모두 땅 위의 길이다. 굴로 남으면 둘레 길의 풀 비탈이 그 차도를 비키지 않는다.
            if matches!(r.kind, RoadKind::Under { .. }) {
                assert!(near > 40., "{key}: 네거리에서 {near:.0} m 앞까지 굴");
                continue;
            }
            seen += 1;
            let g = land.grade.profile(id);
            let over = (g.a + g.b) / 2. - land.road_base((r.x + r.u) / 2., (r.z + r.v) / 2.);
            println!("{key} ({:.0}, {:.0})-({:.0}, {:.0}) 땅에서 {over:.2} m", r.x, r.z, r.u, r.v);
            assert!((-1. ..1.5).contains(&over), "{key} ({:.0}, {:.0}) 땅에서 {over:.2} m", r.x, r.z);
            rows.push(id);
        }
        assert!(seen >= 8, "{key}: {seen}");
        assert!(rows.iter().any(|id| land.roads[*id].salt == GONGWON), "{key}: 공원로가 네거리에 닿지 않음");
        for &id in &rows {
            let (r, g) = (&land.roads[id], land.grade.profile(id));
            let (l, half) = (r.length(), r.width / 2. - 0.2);
            let (dx, dz) = ((r.u - r.x) / l, (r.v - r.z) / l);
            for (i, k) in (0..=20).flat_map(|i| [-1., -0.5, 0., 0.5, 1.].map(|k| (i, k))) {
                let (t, q) = (l * f64::from(i) / 20., k * half);
                let (x, z, y) = (r.x + dx * t - dz * q, r.z + dz * t + dx * q, g.a + (g.b - g.a) * t / l);
                let over = y - land.ground(x, z);
                assert!(over > 0., "{key}: 줄기 {} ({x:.1}, {z:.1})에서 차도가 땅에 {:.2} m 덮임", r.salt, -over);
                // 같은 자리를 지나는 다른 줄기의 차도와 높이가 이어진다.
                for &other in rows.iter().filter(|o| land.roads[**o].salt != r.salt) {
                    let (o, h) = (&land.roads[other], land.grade.profile(other));
                    let n = o.length();
                    let (ex, ez) = ((o.u - o.x) / n, (o.v - o.z) / n);
                    let (s, w) = ((x - o.x) * ex + (z - o.z) * ez, (z - o.z) * ex - (x - o.x) * ez);
                    if (0. ..=n).contains(&s) && w.abs() < o.width / 2. {
                        let step = (y - h.a - (h.b - h.a) * s / n).abs();
                        assert!(step < 0.3, "{key}: 줄기 {}와 {}의 차도가 ({x:.1}, {z:.1})에서 {step:.2} m 어긋남", r.salt, o.salt);
                    }
                }
            }
        }
    }
}

/// 굴 위의 마두역 앞에서 강석로로 나오는 골목이 땅에 덮이지 않고, 어귀가 큰길 밑으로 꺼지지 않는다.
#[test]
fn a_lane_over_the_tunnel_at_madu_comes_out_on_the_street() {
    /// 강석로의 두 토막이 만나고 골목이 갈라지는 마디와, 골목의 그다음 마디들.
    const LANE: [[f64; 2]; 4] = [[-17612., -9607.], [-17609., -9608.], [-17575., -9624.], [-17541., -9639.]];
    for dir in [1., -1.] {
        let (_, land) = land("K3", dir);
        let ids: Vec<_> = (-72..=-69).flat_map(|i| (-40..=-37).map(move |j| (i, j))).flat_map(|cell| land.roads.corrected(cell)).collect();
        let ends = |id: u32| (&land.roads[id], land.grade.drawn(id));
        let street = ids.iter().map(|id| ends(*id)).find(|(r, _)| r.width >= 6. && [r.u, r.v] == LANE[0]).expect("강석로").1.b;
        let mut seen = 0;
        for (r, g) in ids.iter().map(|id| ends(*id)) {
            let Some(n) = LANE.windows(2).position(|w| [r.x, r.z] == w[0] && [r.u, r.v] == w[1]) else { continue };
            seen += 1;
            let length = r.length();
            let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
            for (i, q) in (0..=40).flat_map(|i| [-2.5, 0., 2.5].map(|q| (i, q))) {
                let t = length * f64::from(i) / 40.;
                let (x, z) = (r.x + dx * t - dz * q, r.z + dz * t + dx * q);
                let over = g.a + (g.b - g.a) * t / length - land.ground(x, z);
                assert!(over > 0., "{dir}: ({x:.1}, {z:.1})에서 골목이 땅보다 {:.2} m 낮음", -over);
            }
            for ([x, z], y) in [([r.x, r.z], g.a), ([r.u, r.v], g.b)] {
                let over = y - (land.grade.ground)(x, z);
                assert!(over < 0.501, "{dir}: ({x}, {z})에서 표고보다 {over:.2} m 뜸");
            }
            if n == 1 {
                // 큰길의 가장자리는 이 토막의 어귀에서 1 m 안이다.
                assert!(street - g.a < 0.3, "{dir}: 어귀가 큰길보다 {:.2} m 낮음", street - g.a);
            }
        }
        assert_eq!(seen, 3, "{dir}");
    }
}
