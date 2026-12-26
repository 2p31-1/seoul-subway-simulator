//! 땅 위 역의 앞에서 도로가 둘레의 땅보다 얼마나 높은지 본다. 역 앞의 광장과 차도는 실제로 거의 같은
//! 높이인데, 거친 땅 자료의 높은 쪽에 맞추면 차도가 광장 위에 턱처럼 솟는다.
use super::land;
use seoul_port::scene::land::Surface;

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
            println!("{name} ({:.0}, {:.0})-({:.0}, {:.0}) 폭 {} 도로 {y:.2} 땅보다 가운데 {:.2}, 오른쪽 {:.2}, 왼쪽 {:.2}, 자료 {:.2}", r.x, r.z, r.u, r.v, r.width, sides[0], sides[1], sides[2], (land.grade.ground)(u, v));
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
        if g.blocked() {
            failed.push([r.x, r.z, r.u, r.v]);
        }
    }
    assert!(seen >= 14 && failed.is_empty(), "{seen} {failed:?}");
}
