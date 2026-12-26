//! 1호선의 세 계통이 같은 역에서 같은 땅을 보는지 잰다. 역 앞의 건물과 다리는 땅 높이에 맞춰 서므로, 보는 계통에
//! 따라 땅이 다르면 어느 한 계통에서만 건물이 선로로 솟는다.
use super::land;
use seoul_port::scene::land::Surface;
use std::collections::HashMap;

/// 이만큼 다르면 건물이 눈에 띄게 뜨거나 묻힌다. 추정.
const APART: f64 = 0.5;

#[test]
fn trains_of_line_one_see_the_same_ground_at_a_station() {
    // 역마다 재는 자리는 그 역을 처음 본 장면에서 정한다.
    let mut spots: HashMap<String, (String, Vec<[f64; 3]>)> = HashMap::new();
    let mut rows = vec![];
    for (key, dir) in ["K1", "K1S", "K1D"].into_iter().flat_map(|key| [1., -1.].map(|dir| (key, dir))) {
        let (c, ground) = land(key, dir);
        let view = format!("{key} {dir}");
        for s in &c.stations {
            let name = s.stop.name.to_string();
            let Some((first, places)) = spots.get(&name) else {
                let along = (-6..=6).map(|i| s.d + f64::from(i) * 30.);
                let places = along.flat_map(|d| (-4..=4).map(move |j| (d, f64::from(j) * 20.))).map(|(d, x)| {
                    let p = c.place(d, x, 0.);
                    [p.x, p.z, ground.ground(p.x, p.z)]
                });
                let places = places.collect();
                spots.insert(name, (view.clone(), places));
                continue;
            };
            let apart = |p: &[f64; 3]| (ground.ground(p[0], p[1]) - p[2]).abs();
            let [x, z, before] = places.iter().copied().max_by(|a, b| apart(a).total_cmp(&apart(b))).unwrap();
            let level = ground.ground(x, z);
            if (level - before).abs() > APART {
                let (mut d, mut across) = (s.d, 0.);
                for _ in 0..8 {
                    let p = c.frame(d);
                    d += (x - p.x) * p.dx + (z - p.z) * p.dz;
                    across = (z - p.z) * p.dx - (x - p.x) * p.dz;
                }
                let deck = format!("역에서 {:+.0} m, 옆 {across:.0} m, 레일 {:.1} m, 둘레의 땅 {:.1} m", (d - s.d) * c.dir, c.frame(d).y, c.surface_level(d));
                rows.push(format!("{name}: [{x:.0}, {z:.0}]의 땅이 {first}에서 {before:.1} m, {view}에서 {level:.1} m ({deck})"));
            }
        }
        if let Some(s) = c.stations.iter().find(|s| s.stop.code == "134") {
            println!("남영 1번 출구 앞, {view}: 땅 {:.2}, 레일 {:.2}", ground.ground(-590.5, 2703.2), c.frame(s.d).y);
        }
    }
    println!("{}", rows.join("\n"));
    assert!(rows.is_empty(), "{}곳", rows.len());
}
