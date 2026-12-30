//! 굽은 길의 이음매에서 바깥쪽 보도가 이어지는지 만들어진 면으로 본다. 도로는 곧은 토막으로 그리므로, 토막의
//! 끝을 이웃과 만나는 데까지 늘이지 않으면 바깥쪽에 세모난 틈이 벌어진다. 땅이 답하는 보도(`Land::paving`)가
//! 만들어진 보도와 같은 자리인지도 여기서 본다.
use super::signals::Faces;
use super::{Built, land};
use seoul_port::material::Surfaces;
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::{Cell, Land};
use seoul_port::scene::road_corner::footway;
use seoul_port::scene::road_grade::Clear;
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::seoul_roads::{RoadTile, StreetSource};
use seoul_port::scene::street_finish::{SIDEWALK, Streets};
use std::collections::HashMap;
use std::sync::Arc;

/// 구로 남쪽에서 경부선 옆으로 내려오는 굽은 고가의 이음매.
const GURO: [[f64; 2]; 3] = [[-8570., 7186.], [-8590., 7206.], [-8603., 7226.]];

#[test]
fn the_walk_goes_on_round_the_outside_of_a_bend() {
    super::road_features();
    let (course, land) = land("K1S", 1.);
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let envelope = land.envelope.clone();
    let clearance: Arc<Clear> = Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r));
    let source = StreetSource { course: course.clone(), kit: kit.clone(), land: land.clone(), clearance, grade: land.grade.clone() };
    let cells: Vec<Cell> = (-36..=-34).flat_map(|i| (27..=29).map(move |j| (i, j))).collect();
    let streets = Streets { roads: source.grade.roads.clone(), tiles: Arc::new(cells.iter().copied().collect()) };
    let mut walk = Faces::default();
    for cell in &cells {
        let mut grove = Batch::new(&course, &kit, "");
        grove.streets = Some(streets.check());
        walk.add(Built::of(&RoadTile::new(&source, &grove, *cell, &streets).street, |m| m == SIDEWALK));
    }
    let ids: Vec<_> = cells.iter().flat_map(|c| land.roads.corrected(*c)).collect();
    let key = |salt: f64, x: f64, z: f64| [salt, x, z].map(|v| (v * 10.).round() as i64);
    let starts: HashMap<_, _> = ids.iter().map(|id| (key(land.roads[*id].salt, land.roads[*id].x, land.roads[*id].z), *id)).collect();
    let (mut seen, mut open, mut failed) = (0, 0, vec![]);
    for id in &ids {
        let r = &land.roads[*id];
        if !r.chained || r.bridge || r.freeway || r.is_campus() || !r.is_street() || r.end.abs() < 5. || land.grade.profile(*id).blocked() {
            continue;
        }
        let Some(o) = starts.get(&key(r.salt, r.u, r.v)).map(|o| &land.roads[*o]).filter(|o| o.width == r.width && !o.bridge) else { continue };
        let of = |r: &seoul_port::scene::road_network::Road| [(r.u - r.x) / r.length(), (r.v - r.z) / r.length()];
        let ([a, b], [c, d]) = (of(r), of(o));
        let turn = (a * d - b * c).asin();
        // 왼쪽으로 돌면 오른쪽이 바깥이다. 두 방향의 가운데에 직각인 쪽으로, 보도의 한가운데.
        let side = -turn.signum();
        let q = side * (r.width / 2. + footway(r.width) / 2.) / (turn / 2.).cos();
        let n = (a + c).hypot(b + d);
        let (x, z) = (r.u - (b + d) / n * q, r.v + (a + c) / n * q);
        let covered = walk.under(x, land.grade.profile(*id).b + 0.135, z);
        let guro = GURO.iter().any(|p| (p[0] - r.u).hypot(p[1] - r.v) < 1.);
        (seen, open) = (seen + 1, open + usize::from(!covered));
        if !covered || guro {
            println!("({:.1}, {:.1}) 폭 {} 꺾임 {:.2} 보도 {covered}", r.u, r.v, r.width, turn);
        }
        if guro {
            failed.push(covered);
        }
    }
    println!("굽은 이음매 {seen}, 바깥쪽 보도가 없는 곳 {open}(옆길, 선로, 가운데 띠가 있어 비운 곳도 든다)");
    assert!(failed.len() == GURO.len() && failed.iter().all(|c| *c), "구로의 이음매 {failed:?}");
}

/// 청구역 네거리. 예전에는 둥근 모퉁이의 차도 위에도 보도가 있다고 답해, 3번 출구의 앞바닥이 차도로 나왔다.
#[test]
fn the_land_knows_where_the_walk_is_laid() {
    super::road_features();
    let (course, land) = land("K5", 1.);
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let envelope = land.envelope.clone();
    let clearance: Arc<Clear> = Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r));
    let source = StreetSource { course: course.clone(), kit: kit.clone(), land: land.clone(), clearance, grade: land.grade.clone() };
    let cells: Vec<Cell> = (11..=13).flat_map(|i| (1..=3).map(move |j| (i, j))).collect();
    let streets = Streets { roads: source.grade.roads.clone(), tiles: Arc::new(cells.iter().copied().collect()) };
    let mut walk = Faces::default();
    for cell in &cells {
        let mut grove = Batch::new(&course, &kit, "");
        grove.streets = Some(streets.check());
        walk.add(Built::of(&RoadTile::new(&source, &grove, *cell, &streets).street, |m| m == SIDEWALK));
    }
    let (mut laid, mut bare, mut spots) = (0, 0, vec![]);
    for (i, j) in (-120..=120).flat_map(|i| (-120..=120).map(move |j| (i, j))) {
        let (x, z) = (3165. + f64::from(i) * 0.5, 650. + f64::from(j) * 0.5);
        // 연석 위와 계단 구멍 둘레는 보도의 면이 없다.
        let top = land.paving(x, z);
        if !top.is_finite() || seoul_port::scene::subway_entrances::at_entrance(x, z, 1.) || [[0.3, 0.], [-0.3, 0.], [0., 0.3], [0., -0.3]].iter().any(|[u, v]| !land.paving(x + u, z + v).is_finite()) {
            continue;
        }
        laid += 1;
        if !walk.under(x, top, z) {
            bare += 1;
            spots.push([x, z]);
        }
    }
    println!("땅이 보도라고 답한 점 {laid}, 그 자리에 보도가 없는 점 {bare}: {:?}", &spots[..spots.len().min(12)]);
    // 다산로와 청구로의 가장자리가 만나는 모서리에서 두 길을 따라 0.6 m씩.
    let corner = [3168.77, 649.42];
    assert!(land.rounded_off(corner[0], corner[1]) && !land.paving(corner[0], corner[1]).is_finite());
    assert!(laid > 1000 && bare * 100 <= laid, "{bare}/{laid}");
}
