//! 원경의 동력차도 같은 단면과 등·창 마스크를 쓴다. 객차는 기존 관절 편성 그대로 재사용한다.
use super::*;
use crate::geom::{Euler, Matrix4, v3};
use crate::material::{Material, Program, Surfaces, mat};
use crate::model::{CoachGeometry, Draw, Model, Shape};
use crate::train::index::posed;
use crate::train::intercity::{CarModel, IntercityKind, emblem, intercity_cars, minus};
use std::sync::Arc;

const STATIONS: [f64; 24] = [
    0.,
    0.04,
    0.12,
    0.25,
    0.5,
    0.72,
    0.9,
    1.2,
    1.38,
    1.75,
    2.1,
    2.4,
    2.72,
    3.,
    3.3,
    3.8,
    4.32,
    4.75,
    5.2,
    5.6,
    6.,
    7.,
    14.,
    REAR - TIP,
];
const PROFILE: [usize; 16] = [0, 2, 4, 6, 8, 10, 12, 15, 18, 21, 24, 27, 30, 33, 36, 38];

fn section(d: f64, s: f64, inset: f64) -> Vec<V> {
    let ring = half_ring(d, s, inset);
    PROFILE.map(|k| ring[k]).to_vec()
}

// 근·중경과 같은 세 관절각으로 원경의 습판 높이를 정한다.
fn collector(m: &CoachMesh, raised: bool, wire: f64) {
    let rest = hinges(MAST, 1.);
    let [base, elbow, head] = if raised { crate::train::collector::raised(rest, wire - 0.10) } else { rest };
    let advance = |p: V, a: V, b: V, angle: f64| {
        let [_, dy, dz] = minus(b, a);
        let (s, c) = angle.sin_cos();
        [0., p[1] + dy * c - dz * s, p[2] + dy * s + dz * c]
    };
    let [low, high, _] = if raised { [0.; 3] } else { super::super::KTX_FOLD };
    let knee = advance(base, base, elbow, low);
    let top = advance(knee, elbow, head, low + high);
    let steel = rgb(0x4b4a47);
    for s in SIDES {
        m.box_(STEEL, steel, [s * 0.42, base[1] - 0.03, MAST[0]], [0.060, 0.060, 1.48]);
        m.box_(STEEL, steel, [0., MAST[1] + 0.11, MAST[0] + s * 0.62], [0.86, 0.058, 0.058]);
        for t in SIDES {
            m.box_(COATED, rgb(0x6d3b2a), [s * 0.42, MAST[1] + 0.090, MAST[0] + 0.62 * t], [0.13, 0.25, 0.13]);
        }
        m.rod(
            STEEL,
            steel,
            [s * 0.05, knee[1], knee[2]],
            [s * 0.25, top[1], top[2]],
            0.027,
            5.,
            0.02,
            false,
        );
        m.box_(STEEL, DARK, [0., top[1] + 0.082, top[2] + s * 0.19], [1.12, 0.036, 0.036]);
        m.box_(STEEL, steel, [s * 0.25, top[1] + 0.034, top[2]], [0.03, 0.074, 0.41]);
    }
    m.box_(STEEL, steel, base, [0.88, 0.066, 0.066]);
    m.box_(STEEL, steel, knee, [0.16, 0.066, 0.066]);
    m.rod(STEEL, steel, base, knee, 0.055, 6., 0.045, true);
}

pub(in crate::train::express) fn power_body(raised: bool, wire: f64) -> CoachGeometry {
    let m = CoachMesh::new(false, false, false);
    for s in SIDES {
        let rows = |ds: &[f64], inset| ds.iter().map(|&d| section(d, s, inset)).collect::<Vec<_>>();
        skin(&m, finish(0.3, 0.05, 0., 10.), WHITE, &rows(&STATIONS, 0.), axis);
        // 등집부터 측창까지 외판과 같은 격자를 써서 안쪽 면이 외판을 뚫지 않게 한다.
        skin(&m, finish(0.08, 0., 0., 33.), WHITE, &rows(&STATIONS[5..=20], 0.012), axis);
        emblem(&m, s, 1.386, -5.95, 0.80);
    }
    for d in [0., REAR - TIP] {
        let right = section(d, 1., 0.);
        let left = section(d, -1., 0.);
        let cap: Vec<UV> = right.iter().chain(left.iter().rev()).map(|p| [p[0], p[1]]).collect();
        m.fill(COATED, if d == 0. { WHITE } else { rgb(0x55565a) }, &flat_at(TIP + d), &cap);
    }
    shell::lamps_lod(&m);
    for z in CARS[0].bogies {
        plain_bogie(&m, z);
    }
    m.box_(IRON, rgb(0x2b2c2d), [0., 0.72, 1.4], [2.3, 0.76, 9.6]);
    collector(&m, raised, wire);
    m.take().body
}

pub(in crate::train::express) fn make(kit: &Surfaces) -> Model {
    // make_far를 직접 부를 때에도 객차용 재질이 있어야 한다.
    let trailers = [("intercity", "intercity"), ("intercity rear", "intercity-rear")].map(|(name, program)| {
        if !kit.has(mat(name)) {
            let paint = Material {
                vertex_colors: true,
                ..Material::standard()
            };
            kit.set(name, paint.with_program(Program(program), vec![]));
        }
        mat(name)
    });
    let mut shared: Vec<(CarModel, Arc<CoachGeometry>)> = Vec::new();
    let mut model = Model::default();
    let cars = intercity_cars(IntercityKind::Ktx);
    for _ in &cars {
        model.node(0, Matrix4::new());
    }
    for (i, car) in cars.iter().enumerate() {
        let rear = car.reverse as usize;
        let (mesh, material) = if let CarModel::Power { .. } = car.model {
            (Arc::new(power_body(car.reverse, super::super::pickup::NORMAL)), super::super::BODY[rear])
        } else {
            let shape = match shared.iter().find(|(key, _)| *key == car.model) {
                Some((_, shape)) => shape.clone(),
                None => {
                    let shape = Arc::new(car.model.build());
                    shared.push((car.model, shape.clone()));
                    shape
                }
            };
            (shape, trailers[rear])
        };
        let mut draw = Draw::new(Shape::Coach(mesh), material);
        draw.node = if car.reverse {
            model.node(i + 1, posed(v3(0., 0., 0.), Euler::new(0., js::PI, 0.)))
        } else {
            i + 1
        };
        draw.receive_shadow = true;
        model.push(draw);
    }
    model
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::train::intercity::make_intercity;
    use std::collections::HashSet;

    #[test]
    fn formation_keeps_one_shell_per_car_and_the_two_pickup_heights() {
        let kit = Surfaces::default();
        let (model, lengths) = make_intercity(&kit, IntercityKind::Ktx);
        assert_eq!((model.draws.len(), lengths.len()), (20, 20));
        assert!((lengths.iter().sum::<f64>() - 388.).abs() < 1e-8);
        let mut seen = HashSet::new();
        let (mut bytes, mut tris) = (0, 0);
        for (i, draw) in model.draws.iter().enumerate() {
            assert_eq!(
                lengths[i],
                if i == 0 || i == 19 {
                    22.7
                } else if i == 1 || i == 18 {
                    21.7
                } else {
                    18.7
                }
            );
            assert!(kit.has(draw.material));
            if i < 10 {
                assert_eq!(draw.node, i + 1);
            } else {
                assert_eq!(model.nodes[draw.node].parent, Some(i + 1));
                assert!((model.nodes[draw.node].local.elements[0] + 1.).abs() < 1e-8);
            }
            let Shape::Coach(g) = &draw.shape else { panic!() };
            tris += g.indices.len() / 3;
            if seen.insert(Arc::as_ptr(g)) {
                bytes += std::mem::size_of_val(g.vertices.as_slice()) + std::mem::size_of_val(g.indices.as_slice());
                assert!(g.indices.iter().all(|&j| (j as usize) < g.vertices.len()));
                assert!(g.vertices.iter().all(|v| v.position.iter().all(|x| x.is_finite())));
            }
            if i != 0 && i != 19 {
                continue;
            }
            assert_eq!(draw.material, super::super::super::BODY[usize::from(i == 19)]);
            let max_y = g.vertices.iter().map(|v| v.position[1] as f64).fold(0., f64::max);
            let expected = if i == 19 { 4.60 } else { 4.51365 };
            assert!((max_y - expected).abs() < 0.0002, "{i} {max_y}");
            for d in [0.90, 1.38, 4.32, 5.20] {
                let mut w: f64 = 0.;
                let mut h: f64 = 0.;
                for v in &g.vertices {
                    let [x, y, z] = v.position.map(f64::from);
                    if v.finish[3] == 10 && (z - TIP - d).abs() < 1e-5 {
                        w = w.max(x.abs());
                        h = h.max(y);
                    }
                }
                assert!((w - curve(&HALF, d)).abs() < 1e-5 && (h - curve(&TOP, d)).abs() < 1e-5);
            }
            for part in [2, 3, 33] {
                assert!(g.vertices.iter().any(|v| v.finish[3] == part && (part == 33 || v.finish[2] > 0)));
            }
        }
        println!("원형 KTX 원경 {tris} tri, 고유 {bytes} B");
        assert_eq!(seen.len(), 6);
        assert!(tris < 24_000 && bytes < 1_600_000);
    }
}
