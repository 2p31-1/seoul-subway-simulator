//! 땅 위 역의 앞에서 도로가 둘레의 땅보다 얼마나 높은지 본다. 역 앞의 광장과 차도는 실제로 거의 같은
//! 높이인데, 거친 땅 자료의 높은 쪽에 맞추면 차도가 광장 위에 턱처럼 솟는다.
use super::land;
use seoul_port::scene::land::Surface;
use seoul_port::scene::subway_entrances::to_entrance;

/// 노선, 이름, 자리. 자리는 자세 `junction-anyang-eye`와 `junction-donong-eye`의 가운데.
const FRONTS: [(&str, &str, [f64; 2]); 2] = [("K1S", "안양", [-4925., 18302.]), ("Kc", "도농", [17128., -5165.])];

#[test]
fn roads_before_a_station_lie_on_the_square() {
    let mut failed = vec![];
    for (key, name, [x, z]) in FRONTS {
        let (_, land) = land(key, 1.);
        let cells = (-1..=1).flat_map(|i| (-1..=1).map(move |j| ((x / 250.).floor() as i32 + i, (z / 250.).floor() as i32 + j)));
        for id in cells.flat_map(|cell| land.roads.corrected(cell)) {
            let r = &land.roads[id];
            let (u, v) = ((r.x + r.u) / 2., (r.z + r.v) / 2.);
            if r.bridge || r.is_campus() || r.length() < 1. || (u - x).hypot(v - z) > 70. {
                continue;
            }
            let g = land.grade.profile(id);
            let y = (g.a + g.b) / 2.;
            let (dx, dz) = ((r.u - r.x) / r.length(), (r.v - r.z) / r.length());
            // 도로 가운데와 양쪽 가장자리에서 4 m 밖.
            let sides = [0., 1., -1.].map(|side: f64| {
                let q = side * (r.width / 2. + 4.);
                y - land.ground(u - dz * q, v + dx * q)
            });
            println!("{name} ({:.0}, {:.0})-({:.0}, {:.0}) 폭 {} 도로 {y:.2} 땅보다 가운데 {:.2}, 오른쪽 {:.2}, 왼쪽 {:.2}, 자료 {:.2}, 출구까지 {:.0}", r.x, r.z, r.u, r.v, r.width, sides[0], sides[1], sides[2], (land.grade.ground)(u, v), to_entrance(u, v));
            if sides.iter().any(|s| *s > 1.3) {
                failed.push(format!("{name} ({u:.0}, {v:.0}) {:.2}", sides.into_iter().fold(0., f64::max)));
            }
        }
    }
    assert!(failed.is_empty(), "{failed:?}");
}

/// 월롱 북쪽에서 통일로의 두 차도가 선로 위를 끊기지 않고 지난다. 열차 자리에 걸린 토막은 그려지지 않는다.
#[test]
fn tongil_ro_is_whole_over_the_railway() {
    let (_, land) = land("Kc", 1.);
    let cells = (-68..=-66).flat_map(|i| (-100..=-98).map(move |j| (i, j)));
    let mut failed = vec![];
    let mut seen = 0;
    for id in cells.flat_map(|cell| land.roads.corrected(cell)) {
        let r = &land.roads[id];
        if ![801, 5537].contains(&(r.salt as i64)) || !(-24790. ..=-24576.).contains(&((r.z + r.v) / 2.)) {
            continue;
        }
        seen += 1;
        let g = land.grade.profile(id);
        println!("({}, {})-({}, {}) 폭 {} 다리 {} 높이 {:.2} {:.2} 천장 {:.2}", r.x, r.z, r.u, r.v, r.width, r.bridge, g.a, g.b, g.roof);
        // 두 차로다. 선로변의 표가 옛 폭으로 되돌리면 상판이 길 밖으로 삐져나온다.
        if g.blocked() || r.width > 7. {
            failed.push([r.x, r.z, r.u, r.v]);
        }
    }
    assert!(seen >= 14 && failed.is_empty(), "{seen} {failed:?}");
}

/// 문산에서 비스듬히 건너는 길의 포장이 레일을 덮지 않는다. 레일마다 0.5 m 간격으로 그 위에 놓인 모든 토막의
/// 도로면을 본다. 이웃과 겹치려고 뻗은 끝은 보지 않는다.
#[test]
fn no_street_covers_the_rails_at_munsan() {
    let mut failed = vec![];
    for dir in [1., -1.] {
        let (c, land) = land("KcN", dir);
        let ids: Vec<_> = (-68..=-66).flat_map(|i| (-133..=-131).map(move |j| (i, j))).flat_map(|cell| land.roads.corrected(cell)).collect();
        for id in &ids {
            let (r, g) = (&land.roads[*id], land.grade.profile(*id));
            if ((r.x + r.u) / 2. + 16722.).hypot((r.z + r.v) / 2. + 32985.) < 90. {
                println!("{dir} ({:.1}, {:.1})-({:.1}, {:.1}) 폭 {} 표 {} 높이 {:.3} {:.3} 막힘 {}", r.x, r.z, r.u, r.v, r.width, r.salt, g.a, g.b, g.blocked());
            }
        }
        let mut seen = 0;
        for n in 0..(c.length * 2.) as usize {
            let p = c.frame(n as f64 / 2.);
            if (p.x + 16722.).hypot(p.z + 32985.) > 70. {
                continue;
            }
            for rail in [-0.75, 0.75] {
                let (x, z) = (p.x - p.dz * rail, p.z + p.dx * rail);
                for id in &ids {
                    let r = &land.roads[*id];
                    let length = r.length();
                    let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
                    let (s, q) = ((x - r.x) * dx + (z - r.z) * dz, (z - r.z) * dx - (x - r.x) * dz);
                    let g = land.grade.profile(*id);
                    if !(0. ..=length).contains(&s) || q.abs() > r.width / 2. || g.blocked() {
                        continue;
                    }
                    seen += 1;
                    let over = g.a + (g.b - g.a) * s / length - p.y;
                    if over > -0.01 {
                        failed.push(format!("{dir} 레일 {rail} ({x:.1}, {z:.1}) 표 {} s {s:.1}/{length:.1}: {over:.3}", r.salt));
                    }
                }
            }
        }
        println!("{dir} 본 점 {seen}");
        assert!(seen > 100, "{seen}");
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
