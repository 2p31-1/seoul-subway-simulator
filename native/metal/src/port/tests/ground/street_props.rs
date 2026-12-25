//! 소품을 놓은 열 역 둘레의 거리를 실제 지도로 지어, 봉투 더미가 선로, 출구, 다른 길을 막지 않는지 본다.
//! 자리는 `--nocapture`로 적는다. 촬영 자세를 정할 때 쓴다.
use super::land;
use seoul_port::material::Surfaces;
use seoul_port::model::Shape;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::{Cell, Land};
use seoul_port::scene::props::{Lod, street_kr::{Street, mesh}};
use seoul_port::scene::road_features::load_road_features;
use seoul_port::scene::road_grade::Clear;
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::seoul_roads::{RoadTile, StreetSource};
use seoul_port::scene::street_finish::Streets;
use seoul_port::scene::subway_entrances::{at_entrance, entrances};
use seoul_port::scene::powerlines::{self, Site};
use seoul_port::seoul::{city, pack::Power};
use std::collections::BTreeSet;
use std::sync::Arc;

const NAMES: [&str; 8] = ["가로등 봉투", "전주 봉투", "음식물 통", "의류 수거함", "자전거", "하수 맨홀", "통신 맨홀", "밸브"];

fn heaps_around(key: &str, stations: &[&str]) {
    let (c, land) = land(key, 1.);
    load_road_features(&city::unzip("data/seoul-road-features.bin").unwrap()).unwrap();
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let envelope = land.envelope.clone();
    let clearance: Arc<Clear> = Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r));
    let source = StreetSource { course: c.clone(), kit: kit.clone(), land: land.clone(), clearance, grade: land.grade.clone() };
    let power = Power::open();
    let poles = Site { course: &c, kit: &kit, land: &*land, clearance: &land.envelope };
    // 앞의 둘은 더미, 그다음 둘은 뒷길 전주 밑의 것, 나머지는 바닥의 뚜껑이다.
    let models = [Street::Bags, Street::FoodBins, Street::ClothesBin, Street::Cycle, Street::LidSewer, Street::LidTelecom, Street::LidValve]
        .map(|k| mesh(k, Lod::Near));
    for station in stations {
        let cells: BTreeSet<Cell> = entrances()
            .filter(|e| e.station == *station)
            .flat_map(|e| {
                let [i, j] = [e.x, e.z].map(|v| (v / 250.).floor() as i32);
                (i - 2..=i + 2).flat_map(move |a| (j - 2..=j + 2).map(move |b| (a, b)))
            })
            .collect();
        let streets = Streets { roads: land.roads.clone(), tiles: Arc::new(cells.iter().copied().collect()) };
        let mut found: [BTreeSet<[i64; 3]>; NAMES.len()] = Default::default();
        for cell in cells {
            let mut grove = Batch::new(&c, &kit, "");
            grove.streets = Some(streets.check());
            let tile = RoadTile::new(&source, &grove, cell, &streets);
            let lines = power.grids[0].get(&powerlines::key(cell.0.into(), cell.1.into())).map(|k| powerlines::build(poles, &power, k, false));
            for (back, model) in std::iter::once((false, &tile.street)).chain(lines.iter().map(|m| (true, m))) {
                for d in &model.draws {
                    let Shape::Standard(shape) = &d.shape else { continue };
                    let Some(k) = models.iter().position(|m| m.has(shape)) else { continue };
                    for i in &d.instances {
                        let [x, y, z] = i.columns[3].map(f64::from);
                        if k == 4 {
                            assert!(streets.contains(x, z, 0.), "{station}: 차도 밖의 맨홀 {x:.1},{z:.1}");
                            found[1 + k].insert([x, y, z].map(|v| (v * 10.).round() as i64));
                            continue;
                        }
                        assert!(!land.on_track(x, z, 2., 2., 0.), "{station}: 선로 위의 더미 {x:.1},{z:.1}");
                        assert!(!at_entrance(x, z, 0.5), "{station}: 출구 앞의 더미 {x:.1},{z:.1}");
                        assert!(!streets.contains(x, z, 0.), "{station}: 차도의 더미 {x:.1},{z:.1}");
                        found[if back || k > 1 { 1 + k } else { 0 }].insert([x, y, z].map(|v| (v * 10.).round() as i64));
                    }
                }
            }
        }
        println!("{station}: {:?}", NAMES.iter().zip(&found).map(|(n, f)| (*n, f.len())).collect::<Vec<_>>());
        for (name, list) in NAMES.iter().zip(&found) {
            for p in list.iter().take(12) {
                println!("  {name} {:.1?}", p.map(|v| v as f64 / 10.));
            }
        }
        // 제물포 앞은 전주가 드물어 자전거만 남을 수 있다.
        assert!(found[..5].iter().any(|f| !f.is_empty()), "{station}: 놓인 것이 없음");
        assert!(!found[5].is_empty() && !found[6].is_empty(), "{station}: 맨홀이 없음");
        assert!(found[3].len() < 6, "{station}: 의류 수거함이 너무 많음");
    }
}

#[test]
fn street_props_at_hanyang() {
    heaps_around("K2", &["한양대", "왕십리", "신도림"]);
}
#[test]
fn street_props_at_yongsan() {
    heaps_around("K1", &["용산", "청량리", "회기"]);
}
#[test]
fn street_props_at_ichon() {
    heaps_around("Kc", &["이촌", "상봉", "망우", "중랑"]);
}
#[test]
fn heaps_stay_off_the_roads_on_line_one() {
    heaps_around("K1", &["신길", "외대앞", "제물포", "월계"]);
}
#[test]
fn heaps_stay_off_the_roads_south_of_guro() {
    heaps_around("K1S", &["독산", "의왕"]);
}
#[test]
fn heaps_stay_off_the_roads_on_lines_three_and_four() {
    heaps_around("K3", &["옥수", "원당"]);
    heaps_around("K4", &["불암산", "상계", "상록수"]);
}
#[test]
fn heaps_stay_off_the_roads_on_line_two() {
    heaps_around("K2", &["뚝섬", "대림", "당산", "신당"]);
    heaps_around("K2S", &["용답"]);
    heaps_around("Kc", &["응봉"]);
}
