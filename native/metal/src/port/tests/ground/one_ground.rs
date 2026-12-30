//! 1호선의 세 계통이 같은 역에서 같은 땅을 보는지 잰다. 역 앞의 건물과 다리는 땅 높이에 맞춰 서므로, 보는 계통에
//! 따라 땅이 다르면 어느 한 계통에서만 건물이 선로로 솟는다.
use super::land;
use seoul_port::scene::land::{Land, Surface};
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

/// 서울역 앞의 한강대로는 어느 계통에서 보아도 서울교통공사가 공표한 1호선 역의 땅 높이에 있다. 표고대로 두면 20 m 높다.
#[test]
fn the_road_before_seoul_station_lies_at_the_published_level() {
    const PUBLISHED: f64 = 29.69;
    /// 도로의 두께와 가로 비탈을 넘는 차이. 추정.
    const NEAR: f64 = 3.;
    let mut rows = vec![];
    for (key, dir) in ["K1", "K1S", "K1D"].into_iter().flat_map(|key| [1., -1.].map(|dir| (key, dir))) {
        let (_, ground) = land(key, dir);
        for x in [-434., -490.] {
            for z in (0..=6).map(|k| 1100. + f64::from(k) * 20.) {
                let level = ground.ground(x, z);
                if (level - PUBLISHED).abs() > NEAR {
                    rows.push(format!("{key} {dir}: [{x}, {z}]의 땅 {level:.1} m"));
                }
            }
        }
    }
    assert!(rows.is_empty(), "{}", rows.join("\n"));
}

/// 2호선과 신정지선의 장면도 공원로 네거리의 언덕을 1호선처럼 고른 땅으로 본다. 표고로 두면 13 m 높다.
#[test]
fn line_two_sees_the_same_ground_at_gongwon_ro() {
    // 어느 선로에서도 180 m 넘게 떨어져 1호선이 파지 않는 두 점.
    const HILL: [[f64; 2]; 2] = [[-7936., 6784.], [-7872., 6720.]];
    let (_, first) = land("K1", 1.);
    let mut rows = vec![];
    for (key, dir) in ["K2", "K2D"].into_iter().flat_map(|key| [1., -1.].map(|dir| (key, dir))) {
        let (_, second) = land(key, dir);
        for [x, z] in HILL {
            let [a, b] = [&first, &second].map(|land| land.road_base(x, z));
            println!("{key} {dir}: [{x}, {z}]의 땅 {b:.2} m, 1호선에서 {a:.2} m");
            if (a - b).abs() > APART {
                rows.push(format!("{key} {dir}: [{x}, {z}]의 땅 {b:.1} m, 1호선에서 {a:.1} m"));
            }
        }
    }
    assert!(rows.is_empty(), "{}", rows.join("\n"));
}

/// 서울역을 땅 밑으로 지나거나 거기서 떠나는 다른 노선의 장면도 역 앞을 1호선처럼 고른 땅으로 본다. 표고로 두면 20 m 넘게 높다.
#[test]
fn every_line_of_seoul_station_sees_the_same_square() {
    const PUBLISHED: f64 = 29.69;
    /// 앞의 시험과 같다. 추정.
    const NEAR: f64 = 3.;
    /// 9번, 9-1번, 10번, 14번 출구.
    const EXITS: [[f64; 2]; 4] = [[-419., 1122.], [-462., 1215.], [-378., 1322.], [-490., 1383.]];
    let (_, first) = land("K1", 1.);
    let mut rows = vec![];
    for (key, dir) in ["K4", "KcS", "Ke", "Ko"].into_iter().flat_map(|key| [1., -1.].map(|dir| (key, dir))) {
        let (_, second) = land(key, dir);
        let road = [-434., -490.].into_iter().flat_map(|x| (0..=6).map(move |k| [x, 1100. + f64::from(k) * 20.]));
        for [x, z] in road.chain(EXITS) {
            let level = second.ground(x, z);
            let [a, b] = [&first, &second].map(|land| land.road_base(x, z));
            if (level - PUBLISHED).abs() > NEAR || (a - b).abs() > APART {
                rows.push(format!("{key} {dir}: [{x}, {z}]의 땅 {level:.1} m, 길을 놓기 전 {b:.1} m, 1호선에서 {a:.1} m"));
            }
        }
    }
    assert!(rows.is_empty(), "{}", rows.join("\n"));
}
