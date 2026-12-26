//! 지상 선로 옆의 케이블 트로프와 신호기함, 전환기를 센다. 열차가 지나는 자리를 비웠는지는
//! `clearance::line::<계통>`이 잰다. `PLACES=K4 … -- track_props --nocapture`
use super::{land, lines};
use seoul_port::material::{Material, Surfaces};
use seoul_port::model::Shape;
use seoul_port::scene::props::{Lod, trackside_kr::{TROUGH, Trackside, mesh}};
use seoul_port::scene::way::track_section;
use std::collections::HashSet;

#[test]
fn track_props_stand_once_and_leave_gaps() {
    for key in lines(&["Kc", "K1"]) {
        let (c, _) = land(&key, 1.);
        let kit = Surfaces::open();
        // 앱에서는 도시가 먼저 등록한다.
        kit.set("Seoul foliage", Material::standard());
        let kinds = Trackside::ALL;
        let models = kinds.map(|k| mesh(k, Lod::Mid));
        let mut found: [HashSet<[i64; 3]>; 11] = Default::default();
        let mut twice = vec![];
        let (mut a, mut parts) = (0., 0);
        while a < c.length {
            let z = c.length.min(a + 60.);
            for d in &track_section(&c, &kit, a, z).model.draws {
                let Shape::Standard(shape) = &d.shape else { continue };
                let Some(k) = models.iter().position(|m| m.has(shape)) else { continue };
                // 한 모형이 재질마다 한 번씩 그려지므로 첫 재질만 센다.
                let first = models[k].first(shape);
                for i in d.instances.iter().filter(|_| first) {
                    let at = i.columns[3].map(|v| (f64::from(v) * 10.).round() as i64);
                    parts += 1;
                    if !found[k].insert(at) {
                        twice.push((kinds[k], at.map(|v| v as f64 / 10.)));
                    }
                }
            }
            a = z;
        }
        let count = |k: Trackside| found[kinds.iter().position(|x| *x == k).unwrap()].len();
        let line: Vec<_> = kinds.iter().map(|k| format!("{k:?} {}", count(*k))).collect();
        println!("{key}: 트로프 {:.1} km / {:.1} km, 조각 {parts}: {}", count(Trackside::Trough) as f64 * TROUGH / 1000., c.length / 1000., line.join(", "));
        assert!(twice.is_empty(), "{key}: 두 번 놓임 {:?}", &twice[..twice.len().min(8)]);
        for k in [Trackside::Trough, Trackside::RelayCase, Trackside::PointMachine] {
            assert!(count(k) > 0, "{key}: {k:?}가 없음");
        }
        // 한쪽에만 두고 역과 다리에서 끊으므로 선로보다 짧다.
        assert!(count(Trackside::Trough) as f64 * TROUGH < c.length, "{key}");
    }
}
