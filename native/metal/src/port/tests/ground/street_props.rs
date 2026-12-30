//! 소품을 놓은 열 역 둘레의 거리를 실제 지도로 지어, 봉투 더미가 선로, 출구, 다른 길을 막지 않는지 본다.
//! 자리는 `--nocapture`로 적는다. 촬영 자세를 정할 때 쓴다.
use super::land;
use seoul_port::geom::{Matrix4, v3};
use seoul_port::material::{Mat, Surfaces, mat};
use seoul_port::model::{Draw, Model, Shape};
use seoul_port::scene::cityscape::{Blocks, City};
use seoul_port::scene::geometry::Batch;
use seoul_port::scene::land::{Cell, Land};
use seoul_port::scene::props::{Lod, street_kr::{Street, mesh, other_bags}};
use seoul_port::scene::road_grade::Clear;
use seoul_port::scene::road_network::Road;
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::seoul_roads::{RoadTile, StreetSource};
use seoul_port::scene::street_finish::Streets;
use seoul_port::scene::subway_entrances::{at_entrance, entrances};
use seoul_port::scene::town::Town;
use seoul_port::scene::underpass::buried;
use seoul_port::scene::powerlines::{self, Site};
use seoul_port::seoul::{city, pack::Power};
use std::collections::BTreeSet;
use std::sync::Arc;

/// 사진 두 장 이상에서 보도에 둥근 맨홀이 있는 역. 놓는 쪽의 `ROUND`와 같다.
const PAVED_LIDS: [&str; 3] = ["신당", "석계", "마장"];
const NAMES: [&str; 8] = ["가로등 봉투", "전주 봉투", "음식물 통", "의류 수거함", "자전거", "하수 맨홀", "통신 맨홀", "밸브"];

/// 두 끝의 높이가 `a`와 `b`인 길의 도로면에 하수 맨홀이 통째로 놓였는가. 지하차도는 위로 다른 땅이 지나므로
/// 높이까지 본다.
fn lid_lies_on(r: &Road, [a, b]: [f64; 2], [x, y, z]: [f64; 3]) -> bool {
    /// 뚜껑의 반지름, 놓는 쪽이 도로면 위로 띄운 높이, 그 높이의 오차.
    const LID: [f64; 3] = [0.38, 0.012, 0.01];
    let l = r.length();
    if l < 1. {
        return false;
    }
    let (dx, dz) = ((r.u - r.x) / l, (r.v - r.z) / l);
    let (t, q) = ((x - r.x) * dx + (z - r.z) * dz, (z - r.z) * dx - (x - r.x) * dz);
    (LID[0]..=l - LID[0]).contains(&t) && q.abs() + LID[0] <= r.width / 2. && (y - a - (b - a) * t / l - LID[1]).abs() < LID[2]
}
#[test]
fn a_lid_belongs_to_the_underpass_only_on_its_asphalt() {
    let r = Road { u: 30., width: 14., ..Road::default() };
    let on = |p| lid_lies_on(&r, [10., 7.], p);
    assert!(on([10., 9.012, 5.1]) && on([10., 9.012, -5.1]));
    // 위의 땅, 도로면 밑, 벽 쪽 턱, 어귀 밖.
    assert!(!on([10., 13.5, 5.1]) && !on([10., 8.95, 5.1]) && !on([10., 9.012, 6.8]) && !on([-0.5, 10.062, 5.1]));
}

/// 어긋난 것을 모두 모아 돌려준다. 같은 것이 여러 모형에 있으면 한 번만 적는다.
fn heaps_around(key: &str, stations: &[&str]) -> BTreeSet<String> {
    let mut wrong: BTreeSet<String> = BTreeSet::new();
    let (c, land) = land(key, 1.);
    super::road_features();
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
    let other = other_bags(Lod::Near);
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
        // `Streets`는 땅 위의 길만 안다. 지하차도의 토막은 높이와 함께 따로 모은다.
        let under: Vec<(&Road, [f64; 2])> = cells
            .iter()
            .flat_map(|cell| land.roads.corrected(*cell))
            .filter(|id| buried(&land.roads[*id]))
            .map(|id| (&land.roads[id], land.grade.profile(id)))
            .filter(|(_, g)| !g.blocked())
            .map(|(r, g)| (r, [g.a, g.b]))
            .collect();
        for cell in cells {
            let mut grove = Batch::new(&c, &kit, "");
            grove.streets = Some(streets.check());
            let tile = RoadTile::new(&source, &grove, cell, &streets);
            let lines = power.grids[0].get(&powerlines::key(cell.0.into(), cell.1.into())).map(|k| powerlines::build(poles, &power, k, false));
            for (back, model) in std::iter::once((false, &tile.street)).chain(lines.iter().map(|m| (true, m))) {
                for d in &model.draws {
                    let Shape::Standard(shape) = &d.shape else { continue };
                    let Some(k) = models.iter().position(|m| m.has(shape)).or_else(|| other.has(shape).then_some(0)) else { continue };
                    for i in &d.instances {
                        let [x, y, z] = i.columns[3].map(f64::from);
                        if k == 4 {
                            // 보도의 것은 차도 끝에서 2.21 m에 놓인다. 차도의 수에는 넣지 않는다.
                            let paved = entrances().any(|e| PAVED_LIDS.contains(&e.station) && (e.x - x).hypot(e.z - z) < 350.);
                            if paved && !streets.contains(x, z, 0.38) && streets.contains(x, z, 2.3) {
                                continue;
                            }
                            if !streets.contains(x, z, 0.) && !under.iter().any(|(r, ends)| lid_lies_on(r, *ends, [x, y, z])) {
                                wrong.insert(format!("{station}: 차도 밖의 맨홀 {x:.1},{z:.1}"));
                            }
                            found[1 + k].insert([x, y, z].map(|v| (v * 10.).round() as i64));
                            continue;
                        }
                        if land.on_track(x, z, 2., 2., 0.) {
                            wrong.insert(format!("{station}: 선로 위의 더미 {x:.1},{z:.1}"));
                        }
                        if at_entrance(x, z, 0.5) {
                            wrong.insert(format!("{station}: 출구 앞의 더미 {x:.1},{z:.1}"));
                        }
                        if streets.contains(x, z, 0.) {
                            wrong.insert(format!("{station}: 차도의 더미 {x:.1},{z:.1}"));
                        }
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
        if found[..5].iter().all(BTreeSet::is_empty) {
            wrong.insert(format!("{station}: 놓인 것이 없음"));
        }
        if found[5].is_empty() || found[6].is_empty() {
            wrong.insert(format!("{station}: 맨홀이 없음"));
        }
        if found[3].len() >= 6 {
            wrong.insert(format!("{station}: 의류 수거함이 너무 많음"));
        }
    }
    wrong
}
/// 노선마다 모두 본 다음 어긋난 것을 한 번에 보인다.
fn heaps_are_right(places: &[(&str, &[&str])]) {
    let wrong: BTreeSet<String> = places.iter().flat_map(|(key, stations)| heaps_around(key, stations)).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn street_props_at_hanyang() {
    heaps_are_right(&[("K2", &["한양대", "왕십리", "신도림"])]);
}
#[test]
fn street_props_at_yongsan() {
    heaps_are_right(&[("K1", &["용산", "청량리", "회기"])]);
}
#[test]
fn street_props_at_ichon() {
    heaps_are_right(&[("Kc", &["이촌", "상봉", "망우", "중랑"])]);
}
#[test]
fn heaps_stay_off_the_roads_on_line_one() {
    heaps_are_right(&[("K1", &["신길", "외대앞", "제물포", "월계"])]);
}
#[test]
fn heaps_stay_off_the_roads_south_of_guro() {
    heaps_are_right(&[("K1S", &["독산", "의왕"])]);
}
#[test]
fn heaps_stay_off_the_roads_on_lines_three_and_four() {
    heaps_are_right(&[("K3", &["옥수", "원당"]), ("K4", &["불암산", "상계", "상록수"])]);
}
#[test]
fn heaps_stay_off_the_roads_on_line_two() {
    heaps_are_right(&[("K2", &["뚝섬", "대림", "당산", "신당"]), ("K2S", &["용답"]), ("Kc", &["응봉"])]);
}

/// 바닥에서 본 네 귀. 변환마다 하나.
type Ground = [[f64; 2]; 4];
fn placed(model: &Model, d: &Draw) -> Vec<Matrix4> {
    let world = model.world(d.node);
    d.instances.iter().map(|i| *Matrix4::new().multiply_matrices(world, i.matrix())).collect()
}
fn grounds(model: &Model, d: &Draw) -> Vec<Ground> {
    let Shape::Standard(shape) = &d.shape else { return vec![] };
    let b = shape.bounding_box();
    let corners = [[b.min.x, b.min.z], [b.max.x, b.min.z], [b.max.x, b.max.z], [b.min.x, b.max.z]];
    let one = |m: Matrix4| {
        corners.map(|[x, z]| {
            let mut p = v3(x, b.min.y, z);
            p.apply_matrix4(m);
            [p.x, p.z]
        })
    };
    placed(model, d).into_iter().map(one).collect()
}
fn origins(model: &Model, d: &Draw) -> Vec<[f64; 2]> {
    let one = |m: Matrix4| {
        let mut p = v3(0., 0., 0.);
        p.apply_matrix4(m);
        [p.x, p.z]
    };
    placed(model, d).into_iter().map(one).collect()
}
fn middle(g: &Ground) -> [f64; 2] {
    [0, 1].map(|k| g.iter().map(|p| p[k]).sum::<f64>() / 4.)
}
/// 네모를 `gap`만큼 넓힌 안에 점이 드는지. 두께가 없는 판은 한 변의 길이가 0이라 방향이 없다.
/// 그 변은 다른 변에 직각으로 본다. 그러지 않으면 판의 앞뒤로 끝없이 넓어진다.
fn within(g: &Ground, p: [f64; 2], gap: f64) -> bool {
    let m = middle(g);
    let edge = |n: usize| [g[n][0] - g[0][0], g[n][1] - g[0][1]];
    let long = |e: [f64; 2]| e[0].hypot(e[1]);
    let (a, b) = (edge(1), edge(3));
    let way = |e: [f64; 2], other: [f64; 2]| match (long(e), long(other)) {
        (l, _) if l > 1e-6 => [e[0] / l, e[1] / l],
        (_, l) if l > 1e-6 => [-other[1] / l, other[0] / l],
        _ => [0., 0.],
    };
    let d = [p[0] - m[0], p[1] - m[1]];
    // 두 변이 모두 0이면 점이다.
    if long(a).max(long(b)) <= 1e-6 {
        return long(d) < gap;
    }
    [(a, b), (b, a)].into_iter().all(|(e, other)| {
        let w = way(e, other);
        (d[0] * w[0] + d[1] * w[1]).abs() < long(e) / 2. + gap
    })
}
#[test]
fn a_flat_plate_reaches_no_further_than_its_edges() {
    let plate = [[-0.3, 0.], [0.3, 0.], [0.3, 0.], [-0.3, 0.]];
    assert!(within(&plate, [0.35, 0.05], 0.09) && !within(&plate, [0., 160.], 0.09) && !within(&plate, [0.4, 0.], 0.09));
    let turned = plate.map(|[x, z]| [z, x]);
    assert!(within(&turned, [0.05, 0.35], 0.09) && !within(&turned, [160., 0.], 0.09));
    let solid = [[-0.3, -0.2], [0.3, -0.2], [0.3, 0.2], [-0.3, 0.2]];
    assert!(within(&solid, [0.38, 0.28], 0.09) && !within(&solid, [0., 0.3], 0.09));
    assert!(within(&[[0.; 2]; 4], [0.05, 0.], 0.09) && !within(&[[0.; 2]; 4], [1., 0.], 0.09));
}

/// 실제 집을 얹은 지도에서, 전신주 옆 물건의 몸 상자가 집과 점자 띠에 걸리지 않고
/// 가로수가 가로등 옆 물건에서 떨어져 서는지 본다. 셋 다 땅을 한 번만 짓는다.
#[test]
fn things_leave_houses_the_strip_and_trees_alone() {
    let (c, land) = land("K2", 1.);
    super::road_features();
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    let city = City::new(
        c.clone(),
        kit.clone(),
        land.clone(),
        Box::new(|_, _, _, _, _| f64::NEG_INFINITY),
        land.roads.clone(),
        Blocks::load().unwrap(),
        Box::new(|_, _, _, _| ()),
        |_, _, _, _, _, _, _| (),
    )
    .with_town(Town::open());
    let city = Arc::new(city);
    let roofs = Arc::downgrade(&city);
    land.set_roofs(move |x, z| roofs.upgrade().map_or(f64::NEG_INFINITY, |city| city.roof(x, z)));
    let envelope = land.envelope.clone();
    let clearance: Arc<Clear> = Arc::new(move |x: f64, z: f64, w: f64, l: f64, r: f64| envelope.floor(x, z, w, l, r));
    let source = StreetSource { course: c.clone(), kit: kit.clone(), land: land.clone(), clearance, grade: land.grade.clone() };
    let power = Power::open();
    let poles = Site { course: &c, kit: &kit, land: &*land, clearance: &land.envelope };
    let cycle = mesh(Street::Cycle, Lod::Near);
    // 왕십리의 ㄷ자는 크기로 안다.
    let hoop = |shape: &seoul_port::geom::Geometry| {
        let b = shape.bounding_box();
        (0.47..0.53).contains(&b.max.x) && (0.84..0.91).contains(&b.max.y) && b.max.z < 0.07
    };
    for station in ["신도림", "왕십리", "신당"] {
        let cells: BTreeSet<Cell> = entrances()
            .filter(|e| e.station == station)
            .flat_map(|e| {
                let [i, j] = [e.x, e.z].map(|v| (v / 250.).floor() as i32);
                (i - 2..=i + 2).flat_map(move |a| (j - 2..=j + 2).map(move |b| (a, b)))
            })
            .collect();
        let streets = Streets { roads: land.roads.clone(), tiles: Arc::new(cells.iter().copied().collect()) };
        let (mut things, mut kerb): (Vec<Ground>, Vec<Ground>) = Default::default();
        let (mut strip, mut trees): (Vec<[f64; 2]>, Vec<[f64; 2]>) = Default::default();
        for cell in cells {
            let mut grove = Batch::new(&c, &kit, "");
            grove.streets = Some(streets.check());
            let tile = RoadTile::new(&source, &grove, cell, &streets);
            let grove = grove.finish();
            for d in grove.draws.iter().filter(|d| d.material == mat("Street grate")) {
                trees.extend(origins(&grove, d));
            }
            for d in tile.street.draws.iter().filter(|d| d.range.as_ref().is_some_and(|r| r.near == 0.)) {
                let Shape::Standard(shape) = &d.shape else { continue };
                if cycle.has(shape) || hoop(shape) {
                    kerb.extend(grounds(&tile.street, d));
                }
                // 띠의 골판 한 장은 0.27 × 0.3 m다.
                let size = |k: usize, i: &seoul_port::model::Instance| i.columns[k][..3].iter().map(|v| f64::from(*v).powi(2)).sum::<f64>().sqrt();
                if d.material == Mat::RIBS && d.instances.iter().all(|i| (size(0, i) - 0.27).abs() < 0.005 && (size(1, i) - 0.3).abs() < 0.005) {
                    strip.extend(origins(&tile.street, d));
                }
            }
            let Some(block) = power.grids[0].get(&powerlines::key(cell.0.into(), cell.1.into())) else { continue };
            let feet: Vec<[f64; 2]> = block.supports().map(|i| power.support(i)).map(|p| [p.0, p.1]).collect();
            let lines = powerlines::build(poles, &power, block, false);
            for d in &lines.draws {
                // 전선 뭉치와 덮개는 전신주를 가운데로 삼는다. 그 밖의 것이 옆에 선 것이다.
                let Some(range) = d.range.as_ref().filter(|r| r.near == 0.) else { continue };
                let at = range.center;
                if feet.iter().all(|p| (p[0] - at.x).hypot(p[1] - at.z) > 0.5) {
                    things.extend(grounds(&lines, d));
                }
            }
        }
        println!("{station}: 전신주 옆 {}, 가로등 옆 {}, 띠 {}, 나무 {}", things.len(), kerb.len(), strip.len(), trees.len());
        assert!(!things.is_empty() && !strip.is_empty() && !trees.is_empty(), "{station}");
        assert!(station == "신당" || !kerb.is_empty(), "{station}: 가로등 옆에 선 것이 없음");
        for g in &things {
            // 둥근 것은 네모의 귀가 비므로 5 cm 안쪽을 본다.
            let m = middle(g);
            for p in g.iter().chain([&m]) {
                let long = (p[0] - m[0]).hypot(p[1] - m[1]).max(0.05);
                let [x, z] = [0, 1].map(|k| m[k] + (p[k] - m[k]) * (1. - 0.05 / long));
                assert!(land.roof_at(x, z) == f64::NEG_INFINITY, "{station}: 집에 걸린 것 {x:.1},{z:.1}");
            }
            if let Some(p) = strip.iter().find(|p| within(g, **p, 0.09)) {
                panic!("{station}: 점자 띠 위의 것 {p:.1?}");
            }
        }
        for g in &kerb {
            if let Some(p) = trees.iter().find(|p| within(g, **p, 0.3)) {
                panic!("{station}: 나무와 겹친 것 {p:.1?}");
            }
        }
    }
}
