//! 표지의 글자 면이 그 판의 몸통 앞에 있는지 1호선의 모든 역에서 묻는다. 승강장이 제 중심선을 따라 비스듬해진 곳에서
//! 몸통만 돌고 글자 면은 돌지 않아, 의왕과 신도림의 역명판이 반 넘게 회색으로 덮인 적이 있다.
use crate::course::Course;
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::{Mat, Surfaces};
use crate::model::{Model, Shape};
use crate::scene::geometry::FACES;
use crate::scene::lane_station::on_map;
use crate::scene::pieces::pieces;
use crate::scene::station::Station;
use crate::seoul::network::{Database, departure, seoul_network};
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

/// 가운데와, 저마다 길이의 제곱으로 나눈 세 축. 점의 상자 안 자리가 곧 나온다.
struct Solid {
    at: Vector3,
    axes: [Vector3; 3],
    size: f64,
    material: Mat,
}
impl Solid {
    fn holds(&self, p: Vector3) -> bool {
        let q = *p.clone().sub(self.at);
        self.axes.iter().all(|a| js::abs(a.dot(q)) < 0.5)
    }
}
fn far(a: Vector3, b: Vector3) -> f64 {
    js::hypot(&[a.x - b.x, a.y - b.y, a.z - b.z])
}
/// 여덟 모서리의 상자만 몸통으로 본다. 둥근 기둥이나 그물은 세지 않는다.
fn solids(model: &Model) -> Vec<Solid> {
    let mut out = vec![];
    for piece in pieces(model) {
        let (Some([x, y, z]), Shape::Standard(g)) = (piece.origin, &piece.draw.shape) else { continue };
        let boxed = g.vertices.len() == 24 && g.vertices.iter().all(|v| [v.p().x, v.p().y, v.p().z].iter().all(|k| js::abs(js::abs(*k) - 0.5) < 1e-6));
        if !boxed {
            continue;
        }
        // 정점은 옮긴 뒤의 것이라, 모서리의 차이에서 축을 되찾는다.
        let edge = |k: usize| {
            let mut sum = v3(0., 0., 0.);
            for (v, p) in g.vertices.iter().zip(&piece.points) {
                sum.add_scaled_vector(*p, [v.p().x, v.p().y, v.p().z][k] / 6.);
            }
            sum
        };
        let axes = [0, 1, 2].map(edge);
        let size = axes.iter().map(|a| a.length()).fold(0., |a, b| a + b);
        let axes = axes.map(|a| *a.clone().multiply_scalar(1. / js::max(a.dot(a), 1e-12)));
        out.push(Solid { at: v3(x, y, z), axes, size, material: piece.draw.material });
    }
    out
}
/// 글자 면마다 가로로 아홉 자리를 짚어, 몸통 속에 1 cm 넘게 묻힌 자리의 수를 센다.
fn buried(model: &Model, keys: &HashSet<Mat>) -> (usize, Vec<(Mat, Mat, usize, Vector3)>) {
    const DEEP: f64 = 0.01;
    let boxes = solids(model);
    let (mut seen, mut out) = (0, vec![]);
    for piece in pieces(model) {
        if piece.origin.is_none() || !keys.contains(&piece.draw.material) || piece.points.len() != 4 {
            continue;
        }
        // PlaneGeometry의 차례: 왼쪽 위, 오른쪽 위, 왼쪽 아래, 오른쪽 아래.
        let [a, b, c, d] = [0, 1, 2, 3].map(|k| piece.points[k]);
        let normal = {
            let mut n = v3(0., 0., 0.);
            n.cross_vectors(*c.clone().sub(a), *b.clone().sub(a));
            *n.normalize()
        };
        // 바닥에 누운 그림자와 판은 표지가 아니다.
        if js::abs(normal.y) > 0.7 {
            continue;
        }
        seen += 1;
        let middle = *a.clone().add(d).multiply_scalar(0.5);
        let reach = far(a, d) / 2.;
        // 제 판이나 기둥은 가운데가 면의 뒤에 있고 면의 폭을 거의 덮는다. 앞에 선 다른 물건과 가는 창살은 세지 않는다.
        let along = *b.clone().sub(a);
        let wide = js::sqrt(along.dot(along));
        let own = |s: &&Solid| {
            let behind = s.at.clone().sub(middle).dot(normal) < 0.;
            let cover: f64 = s.axes.iter().map(|k| js::abs(k.dot(along)) / js::max(k.dot(*k), 1e-12)).sum();
            behind && cover > 0.75 * wide * wide
        };
        let near: Vec<&Solid> = boxes.iter().filter(|s| far(s.at, middle) < reach + s.size).filter(own).collect();
        let mut hit: BTreeMap<Mat, HashSet<i32>> = BTreeMap::new();
        for k in 1..10 {
            let t = f64::from(k) / 10.;
            let mut p = *a.clone().add(c).multiply_scalar(0.5 * (1. - t));
            p.add_scaled_vector(*b.clone().add(d), 0.5 * t).add_scaled_vector(normal, DEEP);
            for s in near.iter().filter(|s| s.holds(p)) {
                hit.entry(s.material).or_default().insert(k);
            }
        }
        out.extend(hit.into_iter().map(|(body, at)| (piece.draw.material, body, at.len(), middle)));
    }
    (seen, out)
}

#[test]
fn names_stand_before_their_boards() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets");
    crate::seoul::city::set_source_dir(root);
    let db = Database::read(&std::fs::read(format!("{root}/data/seoul.json")).unwrap()).unwrap();
    let net = seoul_network(&db);
    let (mut seen, mut places, mut bad) = (0, 0, vec![]);
    for line in net.iter().filter(|l| l.code.starts_with("K1")) {
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { line.stops.len() - 1 };
            let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| departure(&db, &line.code, start, dir, None, None)));
            let Ok((plan, tracks)) = made else { continue };
            let c = Arc::new(Course::new(&plan.line, plan.dir, &tracks));
            let kit = Surfaces::open();
            kit.set("Seoul foliage", crate::material::Material::standard());
            for st in c.stations.iter().filter(|st| on_map(&c, st).is_none()) {
                FACES.set(Some(vec![]));
                let station = Station::new(&c, &kit, st, &net);
                let keys: HashSet<Mat> = FACES.take().unwrap_or_default().into_iter().map(|f| f.0).collect();
                let (count, found) = buried(&station.model, &keys);
                seen += count;
                places += 1;
                for (face, body, n, at) in found {
                    let near = c.frame(st.d);
                    let along = (at.x - near.x) * near.dx + (at.z - near.z) * near.dz;
                    bad.push(format!("{} {dir} {} {along:+.1} m, 높이 {:.2}: {face:?}의 아홉 자리 가운데 {n}곳이 {body:?} 속", line.code, st.stop.name, at.y - near.y));
                }
            }
        }
    }
    println!("글자 면 {seen}개, 역 {places}곳, 묻힌 면 {}개", bad.len());
    for row in &bad {
        println!("{row}");
    }
    assert!(places > 100 && seen > 2000, "{places} {seen}");
    assert!(bad.is_empty(), "{}", bad.len());
}
