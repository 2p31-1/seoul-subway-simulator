//! 김포공항에서 맞은편 노선의 열차가 시각표대로 서고, 섬 쪽 문을 여는지 본다.
mod drawn;

use drawn::Leaves;
use seoul_port::course::Course;
use seoul_port::geom::Vector3;
use seoul_port::scene::gimpo_trains::Across;
use seoul_port::seoul::network::{Database, departure, seoul_network};
use std::sync::Arc;

#[test]
fn trains_of_both_lines_stand_at_the_shared_platforms() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/");
    let read = |name: &str| std::fs::read(format!("{root}{name}")).ok();
    let db = Arc::new(Database::read(&read("seoul.json").unwrap()).unwrap());
    let net = seoul_network(&db);
    let mut rails = vec![];
    for (key, code, other) in [("K9", "902", "Ke"), ("K9X", "902", "Ke"), ("Ke", "A05", "K9")] {
        let line = net.iter().find(|l| l.code == key).unwrap();
        let from = line.stops.iter().position(|s| s.code == code).unwrap();
        for dir in [1., -1.] {
            let from = if dir > 0. { from } else { line.stops.len() - 1 };
            let (plan, tracks) = departure(&db, key, from, dir, None, None);
            let c = Course::new(&plan.line, plan.dir, &tracks);
            let st = c.stations.iter().find(|s| s.stop.code == code).unwrap();
            let level = c.frame(st.d).y;
            if key != "K9X" {
                rails.push((key, dir, level));
            }
            // 역 안에서 선로는 평평하고, 두 층의 승강장은 곧다.
            for o in [-80., 80.] {
                assert!((c.frame(st.d + o).y - level).abs() < 0.3, "{key} {dir}: {o} m에서 {:.2} m", c.frame(st.d + o).y - level);
            }
            let mut across = Across::open(&c, &net, read).unwrap();
            assert_eq!(across.roads.len(), 3);
            assert_eq!(across.roads[0].line.code, other);
            // 승강장 한가운데에 선 사람. 다른 층의 열차도 있다.
            let mid = c.place(st.d, st.side * 10.6 * c.layout_sign(st.d), 2.8);
            let eye = Vector3 { x: mid.x, y: mid.y, z: mid.z };
            let mut stood = [0; 3];
            let leaves: Vec<Leaves> = across.roads.iter().map(|r| Leaves::new(&r.line.train)).collect();
            for t in 0..3600 {
                across.update(&c, st.d, 0, 8. * 3600. + f64::from(t), eye);
                let doors = across.doors(&c);
                assert!(doors.iter().all(|(_, open)| (0. ..=1.).contains(open)));
                // 목록의 차례는 길의 차례에서 서 있지 않은 것을 뺀 것이다.
                let standing = across.roads.iter().zip(&leaves).filter(|(r, _)| r.shown.updated && r.shown.motion.standing);
                for ((road, leaves), (p, open)) in standing.zip(&doors) {
                    let away = if *open > 0. { leaves.away(&road.shown, *p, road.line.train.count as usize) } else { 0. };
                    assert!(away < 0.8, "{key} {dir}: {} 열차가 승강장 반대쪽 문을 엶({away:.2} m)", road.line.code);
                }
                for (i, road) in across.roads.iter().enumerate() {
                    let m = &road.shown.motion;
                    if road.shown.updated && m.standing && m.left + m.right == 1. {
                        stood[i] += 1;
                        assert_eq!(road.shown.cars.len(), road.line.train.count as usize);
                    }
                }
                // 섬 쪽 옆면은 그 선로보다 승강장 가운데에 가깝다.
                // 열린 문은 섬 쪽이다.
                for road in &across.roads {
                    assert!(!road.shown.updated || road.shown.faces([mid.x, mid.y, mid.z]), "{key} {dir}: 섬의 반대쪽 문이 열림");
                }
                for (p, _) in doors {
                    let away = (p[0] - mid.x).hypot(p[2] - mid.z);
                    assert!((8. ..9.8).contains(&away), "{key} {dir}: 가운데에서 {away:.2} m");
                }
            }
            println!("{key} {dir}: 8시대에 문을 연 초 {stood:?}");
            assert!(stood.iter().all(|s| *s > 100), "{key} {dir}: {stood:?}");
        }
    }
    // 두 층의 레일은 6.9 m 떨어져 있고(노선의 높이는 5 cm 단위로 저장된다), 같은 층의 두 노선은 높이가 같다.
    let y = |key: &str, dir: f64| rails.iter().find(|r| r.0 == key && r.1 == dir).unwrap().2;
    println!("레일 {rails:?}");
    assert!((y("K9", 1.) - y("K9", -1.) - 6.9).abs() < 0.06);
    assert!((y("Ke", -1.) - y("Ke", 1.) - 6.9).abs() < 0.06);
    assert!((y("K9", 1.) - y("Ke", -1.)).abs() < 0.5);
}
