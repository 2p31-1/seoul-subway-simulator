//! 소품을 놓은 두 역 둘레의 거리를 실제 지도로 지어, 봉투 더미가 선로, 출구, 다른 길을 막지 않는지 본다.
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
use seoul_port::seoul::city;
use std::collections::BTreeSet;
use std::sync::Arc;

fn heaps_around(key: &str, station: &str) {
    load_road_features(&city::unzip("data/seoul-road-features.bin").unwrap()).unwrap();
    let (c, land) = land(key, 1.);
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let envelope = land.envelope.clone();
    let clearance: Arc<Clear> = Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r));
    let source = StreetSource { course: c.clone(), kit: kit.clone(), land: land.clone(), clearance, grade: land.grade.clone() };
    let cells: BTreeSet<Cell> = entrances()
        .filter(|e| e.station == station)
        .flat_map(|e| {
            let [i, j] = [e.x, e.z].map(|v| (v / 250.).floor() as i32);
            (i - 2..=i + 2).flat_map(move |a| (j - 2..=j + 2).map(move |b| (a, b)))
        })
        .collect();
    let streets = Streets { roads: land.roads.clone(), tiles: Arc::new(cells.iter().copied().collect()) };
    let bags = mesh(Street::Bags, Lod::Near);
    let mut found = BTreeSet::new();
    for cell in cells {
        let mut grove = Batch::new(&c, &kit, "");
        grove.streets = Some(streets.check());
        for d in &RoadTile::new(&source, &grove, cell, &streets).street.draws {
            let Shape::Standard(shape) = &d.shape else { continue };
            if !bags.has(shape) {
                continue;
            }
            for i in &d.instances {
                let [x, y, z] = i.columns[3].map(f64::from);
                assert!(!land.on_track(x, z, 2., 2., 0.), "{station}: 선로 위의 더미 {x:.1},{z:.1}");
                assert!(!at_entrance(x, z, 0.5), "{station}: 출구 앞의 더미 {x:.1},{z:.1}");
                assert!(!streets.contains(x, z, 0.), "{station}: 차도의 더미 {x:.1},{z:.1}");
                found.insert([x, y, z].map(|v| (v * 10.).round() as i64));
            }
        }
    }
    println!("{station}: 봉투 더미 {}곳", found.len());
    for p in &found {
        println!("  {:.1?}", p.map(|v| v as f64 / 10.));
    }
    assert!(!found.is_empty(), "{station}: 놓인 것이 없음");
}

#[test]
fn street_props_at_hanyang() {
    heaps_around("K2", "한양대");
}
#[test]
fn street_props_at_yongsan() {
    heaps_around("K1", "용산");
}
