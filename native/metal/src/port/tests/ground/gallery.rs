//! 한남~옥수의 2층 도로: 아래층은 용산에서 옥수로, 위층은 반대로 달린다.
use super::{land, lines};
use seoul_port::geom::v3;
use seoul_port::material::Surfaces;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::Cell;
use seoul_port::scene::road_features::load_road_features;
use seoul_port::scene::road_grade::Clear;
use seoul_port::scene::road_traffic::{TrafficLane, lane_position};
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::seoul_roads::{RoadTile, StreetSource};
use seoul_port::scene::street_finish::Streets;
use seoul_port::seoul::city;
use std::collections::HashSet;
use std::sync::Arc;

/// 버스의 높이 3.4 m, 위층 들보의 두께 1.45 m, 틈 0.3 m.
const ROOM: f64 = 5.15;

#[test]
fn both_decks_of_the_gallery_carry_traffic() {
    load_road_features(&city::unzip("data/seoul-road-features.bin").unwrap()).unwrap();
    let mut failed = vec![];
    for key in lines(&["Kc", "K3"]).into_iter().filter(|k| k == "Kc" || k == "K3") {
        let (c, land) = land(&key, 1.);
        let kit = Surfaces::open();
        load_seoul_trees(&kit);
        let envelope = land.envelope.clone();
        let clearance: Arc<Clear> = Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r));
        let source = StreetSource { course: c.clone(), kit: kit.clone(), land: land.clone(), clearance, grade: land.grade.clone() };
        let cells: HashSet<Cell> = (11..=13).flat_map(|i| (12..=15).map(move |j| (i, j))).collect();
        let streets = Streets { roads: land.roads.clone(), tiles: Arc::new(cells.clone()) };
        let mut sorted: Vec<Cell> = cells.into_iter().collect();
        sorted.sort_unstable();
        let mut lanes: Vec<Arc<TrafficLane>> = vec![];
        for cell in sorted {
            let mut grove = Batch::new(&c, &kit, "");
            grove.streets = Some(streets.check());
            lanes.extend(RoadTile::new(&source, &grove, cell, &streets).traffic);
        }
        // 남서에서 북동으로 가는 길이 옥수 쪽이다. 두 층이 겹치는 곳만 본다.
        for step in 0..=16 {
            let (x, z) = (3030. + f64::from(step) * 20., 3786. - f64::from(step) * 40.6);
            let near = |east: bool| {
                let found = lanes.iter().filter(|l| (l.dx > 0. && l.dz < 0.) == east).flat_map(|l| {
                    (0..=(l.length / 2.) as usize).map(move |i| (l, lane_position(l, (i as f64 * 2. / l.length).min(1.))))
                });
                found.map(|(_, p)| (v3(p.x - x, 0., p.z - z).length(), p.y)).filter(|p| p.0 < 14.).min_by(|a, b| a.0.total_cmp(&b.0))
            };
            let (lower, upper) = (near(true), near(false));
            println!("{key} {x:.0},{z:.0}: 옥수 쪽 {lower:.1?}, 용산 쪽 {upper:.1?}");
            match (lower, upper) {
                (Some(a), Some(b)) if b.1 - a.1 >= ROOM => (),
                _ => failed.push(format!("{key} {x:.0},{z:.0}")),
            }
        }
    }
    assert!(failed.is_empty(), "차가 두 층으로 나뉘지 않은 자리: {failed:?}");
}
