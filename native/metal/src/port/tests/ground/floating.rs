//! 역 둘레의 거리와 동네를 실제 지도로 지어, 세워 둔 차와 전신주 옆 물건이 그려진 땅에
//! 닿는지 잰다. 땅 높이는 고도 격자에서 온 것이라 실제 비탈과 같은지는 알 수 없다.
//! `cargo test --release -p seoul-port --test ground -- floating --nocapture`
use super::land;
use seoul_port::geom::{Matrix4, v3};
use seoul_port::material::Surfaces;
use seoul_port::model::{Draw, Model, Shape};
use seoul_port::scene::cityscape::{Blocks, City};
use seoul_port::scene::land::{Cell, Land, Surface};
use seoul_port::scene::materials::LightMode;
use seoul_port::scene::powerlines::{self, Site};
use seoul_port::scene::road_features::load_road_features;
use seoul_port::scene::road_models::FLEET;
use seoul_port::scene::seoul_facades::load_seoul_trees;
use seoul_port::scene::subway_entrances::entrances;
use seoul_port::scene::town::Town;
use seoul_port::seoul::{city, pack::Power};
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

/// 역의 출구에서 `reach`칸까지. 한 칸의 크기는 `size`다.
fn around(station: &str, size: f64, reach: i32) -> BTreeSet<Cell> {
    entrances()
        .filter(|e| e.station == station)
        .flat_map(|e| {
            let [i, j] = [e.x, e.z].map(|v| (v / size).floor() as i32);
            (i - reach..=i + reach).flat_map(move |a| (j - reach..=j + reach).map(move |b| (a, b)))
        })
        .collect()
}
fn placed(model: &Model, d: &Draw) -> Vec<Matrix4> {
    let world = model.world(d.node);
    d.instances.iter().map(|i| *Matrix4::new().multiply_matrices(world, i.matrix())).collect()
}

fn stands(key: &str, stations: &[&str]) {
    let (c, land) = land(key, 1.);
    load_road_features(&city::unzip("data/seoul-road-features.bin").unwrap()).unwrap();
    let kit = Surfaces::open();
    load_seoul_trees(&kit);
    seoul_port::scene::road_models::fleet_material(&kit);
    let envelope = land.envelope.clone();
    let city = City::new(
        c.clone(),
        kit.clone(),
        land.clone(),
        Box::new(move |x, z, w, l, r| envelope.floor(x, z, w, l, r)),
        land.roads.clone(),
        Blocks::load().unwrap(),
        Box::new(|_, _, _, _| ()),
        |_, _, _, _, _, _, _| (),
    )
    .with_town(Town::open());
    let power = Power::open();
    let poles = Site { course: &c, kit: &kit, land: &*land, clearance: &land.envelope };
    for station in stations {
        // 바퀴 넷이 닿는 점에서 바닥까지. 골목과 주차장은 땅보다 10 cm 높다.
        let (mut cars, mut loose, mut worst) = (0, 0, 0f64);
        for tile in around(station, 176., 1) {
            let street = [tile.0, tile.1].map(|v| ((f64::from(v) + 0.5) * 176. / 250.).floor() as i32);
            let model = city.tile(tile, LightMode::Day, (street[0], street[1]));
            let fleet = model.draws.iter().filter(|d| d.material == FLEET);
            let standing: Vec<Matrix4> = fleet.flat_map(|d| placed(&model, d)).collect();
            let mut middles: Vec<[f64; 2]> = vec![];
            for m in &standing {
                let at = |x: f64, z: f64| {
                    let mut p = v3(x, 0., z);
                    p.apply_matrix4(*m);
                    p
                };
                let wheels = [(-0.8, -1.35), (0.8, -1.35), (-0.8, 1.35), (0.8, 1.35)].map(|(x, z)| at(x, z));
                let off = wheels.map(|p| (p.y - land.ground(p.x, p.z) - 0.1).abs()).into_iter().fold(0., f64::max);
                cars += 1;
                loose += usize::from(off > 0.05);
                worst = worst.max(off);
                let p = at(0., 0.);
                assert!(middles.iter().all(|q| (q[0] - p.x).hypot(q[1] - p.z) > 1.7), "{station}: 겹친 차 {:.1},{:.1}", p.x, p.z);
                middles.push([p.x, p.z]);
            }
        }
        // 전신주 옆에 선 것. 전선 뭉치와 덮개는 전신주를 가운데로 삼으므로 뺀다.
        let mut things: HashMap<[i64; 3], Vec<[f64; 3]>> = HashMap::new();
        for cell in around(station, 250., 1) {
            let Some(block) = power.grids[0].get(&powerlines::key(cell.0.into(), cell.1.into())) else { continue };
            let feet: Vec<[f64; 2]> = block.supports().map(|i| power.support(i)).map(|p| [p.0, p.1]).collect();
            let lines = powerlines::build(poles, &power, block, false);
            for d in &lines.draws {
                let (Some(range), Shape::Standard(shape)) = (d.range.as_ref().filter(|r| r.near == 0.), &d.shape) else { continue };
                let at = range.center;
                if feet.iter().any(|p| (p[0] - at.x).hypot(p[1] - at.z) <= 0.5) {
                    continue;
                }
                let list = things.entry([at.x, at.y, at.z].map(|v| (v * 1000.).round() as i64)).or_default();
                for m in placed(&lines, d) {
                    list.extend(shape.vertices.iter().map(|v| {
                        let mut p = v.p();
                        p.apply_matrix4(m);
                        [p.x, p.y, p.z]
                    }));
                }
            }
        }
        let mut high = 0f64;
        for (center, points) in &things {
            let [x, z] = [center[0], center[2]].map(|v| v as f64 / 1000.);
            let walk = land.paving(x, z);
            let floor = |x: f64, z: f64| {
                let y = if walk.is_finite() { land.paving(x, z) } else { land.ground(x, z) };
                if y.is_finite() { y } else { walk }
            };
            let bottom = points.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
            for [u, y, v] in points.iter().filter(|p| p[1] < bottom + 0.02) {
                let gap = y - floor(*u, *v);
                high = high.max(gap);
                assert!(gap < 0.12, "{station}: 떠 있는 것 {u:.1},{v:.1}, {gap:.2} m");
            }
        }
        println!("{station}: 차 {cars}대 가운데 5 cm 넘게 어긋난 것 {loose}, 가장 큰 것 {worst:.2} m, 전신주 옆 {}, 가장 높이 뜬 것 {high:.2} m", things.len());
        assert!(cars > 0 && !things.is_empty(), "{station}: 잴 것이 없음");
        // 땅은 32 m 삼각형이라, 두 삼각형에 걸친 차는 조금 어긋난다.
        assert!(loose * 20 <= cars && worst < 0.25, "{station}: 땅에서 뜬 차 {loose}/{cars}, {worst:.2} m");
    }
}

#[test]
fn floating_things_on_line_one() {
    stands("K1", &["영등포"]);
}
#[test]
fn floating_things_south_of_guro() {
    stands("K1S", &["석수", "관악"]);
}
