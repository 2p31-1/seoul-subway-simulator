//! 평택지제 서쪽 #52903의 난간 옆 두 대와 중화역의 밝은 연두색 차체.
//! 금천구 주차대 사진(연합 20230111018500004)에서 앞 포크, 굽은 뒤 덮개와 반사판 참고.
//! 축척은 b2b.segway.com/max-series-products 및 max-plus-x의 1196×556×1219 mm,
//! 외경 285/260 mm. 사진 속 기종은 미확인이고 축 위치·각도·받침과 세부 치수는 추정이다.
//! 자전거 7대와 9칸 거치대는 기존 scene::park_bikes::bike_rack을 그대로 쓴다.
use super::{Arc, Batch, Geometry, LazyLock, Lod, Mat, Matrix4, Quaternion, Vector3, js, v3};
use crate::geom::{BoxGeometry, CylinderGeometry, merge_geometries};

// 작은 틈과 반사판의 치수까지 mm로 작성한 후 묶음마다 한 번만 m로 바꾼다.
type Point = [f64; 3];
const REAR: f64 = -448.;
const FRONT: f64 = 455.5;
const GRIP: f64 = 278.;
const HEIGHT: f64 = 1219.;
const END: f64 = 598.;

fn block([x, y, z]: Point, size: Point) -> Geometry {
    BoxGeometry(&size).translate(x, y, z)
}

fn bar([x, y, z]: Point, [u, v, w]: Point, shape: Geometry) -> Geometry {
    let mut axis = v3(u - x, v - y, w - z);
    let length = axis.length();
    let rotation = *Quaternion::default().set_from_unit_vectors(v3(0., 1., 0.), *axis.normalize());
    shape
        .scale(1., length, 1.)
        .apply_quaternion(rotation)
        .translate((x + u) / 2., (y + v) / 2., (z + w) / 2.)
}

fn round(a: Point, b: Point, r: f64, sides: f64) -> Geometry {
    bar(a, b, CylinderGeometry(&[r, r, 1., sides]))
}

// The hub centre is at one outside radius above grade. Both tyre meshes
// sample all four quarter turns, including the contact at y = 0.
fn wheel(dark: &mut Vec<Geometry>, metal: &mut Vec<Geometry>, z: f64, radius: f64, near: bool) {
    let axle = |part: Geometry| part.rotate_z(-js::PI / 2.).translate(0., radius, z);
    if !near {
        dark.push(axle(CylinderGeometry(&[radius, radius, 70., 8.])));
        return;
    }
    dark.push(axle(CylinderGeometry(&[radius, radius, 44., 16., 1., 1.])));
    let rim = radius * 0.66;
    for (side, a, b) in [(-1., radius, rim), (1., rim, radius)] {
        dark.push(axle(CylinderGeometry(&[a, b, 13., 16., 1., 1.]).translate(0., side * 28.5, 0.)));
    }
    metal.push(axle(CylinderGeometry(&[rim, rim, 71., 16.])));
    dark.push(axle(CylinderGeometry(&[rim - 8., rim - 8., 74., 12.])));
    metal.push(axle(CylinderGeometry(&[18., 18., 136., 8.])));
}

// Bend a closed strip around the axle. Increasing angle runs toward +Z.
// The inner chord stays outside the tyre even at the coarsest segment count.
fn guard(z: f64, y: f64, inner: f64, from: f64, to: f64, steps: f64) -> Geometry {
    BoxGeometry(&[80., 10., 1., 1., 1., steps])
        .map(|p| {
            let (s, c) = js::sin_cos((from + (p.z + 0.5) * (to - from)).to_radians());
            let r = inner + 5. + p.y;
            p.y = y + c * r;
            p.z = z + s * r;
        })
        .compute_vertex_normals()
}

fn rear_guard(near: bool) -> Geometry {
    guard(REAR, 130., 140., -90., 84., if near { 12. } else { 5. })
}

fn front_guard() -> Geometry {
    guard(FRONT, 142.5, 151., -68., 45., 8.)
}

fn deck(w: f64, y: f64, h: f64, near: bool) -> Geometry {
    if !near {
        return block([0., y, -52.], [w, h, 480.]);
    }
    BoxGeometry(&[w, h, 6., 1., 1., 3.])
        .map(|p| {
            let end = p.z.abs() > 2.;
            p.x *= if end { 0.78 } else { 1. };
            p.z = -52. + p.z.signum() * if end { 240. } else { 220. };
            p.y += y;
        })
        .compute_vertex_normals()
}

fn steering(y: f64) -> Point {
    [0., y, 417. - (y - 332.) * (165. / 842.)]
}

fn layers(near: bool) -> Vec<Arc<Geometry>> {
    let [mut paint, mut dark, mut red, mut metal, mut amber]: [Vec<Geometry>; 5] = std::array::from_fn(|_| Vec::new());
    wheel(&mut dark, &mut metal, REAR, 130., near);
    wheel(&mut dark, &mut metal, FRONT, 142.5, near);
    dark.push(rear_guard(near));
    red.push(block([0., 175., -588.], [43., 28., 18.]));
    paint.push(deck(182., 121., 78., near));
    dark.push(deck(168., 164., 10., near));
    paint.push(bar([0., 141., 145.], [0., 363., 397.], BoxGeometry(&[78., 1., 68.])));
    dark.push(block([0., 342., 414.], [132., 44., 56.]));
    let x = if near { 54. } else { 44. };
    for side in [-1., 1.] {
        // The near fork and arms clear the tyre, the mid ones meet the hub directly.
        dark.push(bar([side * x, 133., 457.], [side * x, 345., 412.], BoxGeometry(&[24., 1., 34.])));
        paint.push(block([side * x, 130., -362.], [24., 48., 220.]));
        if near {
            red.push(block([side * 67., 130., -389.], [5., 18., 70.]));
            metal.push(block([side * 41., 148., -306.], [16., 19., 13.]));
            metal.push(block([side * 41., 293., 423.], [16., 22., 15.]));
            amber.push(bar([side * 65., 209., 441.], [side * 65., 277., 427.], BoxGeometry(&[6., 1., 14.])));
        }
    }
    dark.push(round([-76., 109., 82.], [-156., 9., -2.], 8., if near { 5. } else { 3. }));
    dark.push(block([-156., 5., -2.], [34., 10., 42.]));

    paint.push(round(steering(332.), steering(1174.), 34., if near { 10. } else { 5. }));
    let span = if near { 170. } else { GRIP };
    dark.push(round(
        [-span, 1160., 254.],
        [span, 1160., 254.],
        if near { 14. } else { 19. },
        if near { 8. } else { 5. },
    ));
    // Plain sloping console. Leave operator codes, print and decals off.
    dark.push(BoxGeometry(&[112., 50., 114.]).rotate_x(-0.23).translate(0., 1181., 237.));
    if near {
        dark.push(front_guard());
        for (a, b, radius) in [(345., 392., 42.), (498., 553., 38.), (1087., 1155., 40.)] {
            dark.push(round(steering(a), steering(b), radius, 8.));
        }
        for side in [-1., 1.] {
            let grip = |x| [side * x, 1160., 254.];
            dark.push(round(grip(145.), grip(GRIP), 19.5, 8.));
            metal.push(round(grip(138.), grip(148.), 21., 6.));
            // Pivot, swept brake lever, and exposed cable into the stem.
            dark.push(block([side * 126., 1154., 271.], [32., 31., 49.]));
            metal.push(bar(
                [side * 126., 1152., 288.],
                [side * 237., 1141., 304.],
                BoxGeometry(&[11., 1., 10.]),
            ));
            let path = [
                [side * 120., 1148., 282.],
                [side * 87., 1092., 306.],
                [side * 43., 1074., 301.],
                steering(1104.),
            ];
            for pair in path.windows(2) {
                dark.push(bar(pair[0], pair[1], CylinderGeometry(&[3., 3., 1.09, 4.])));
            }
            for x in [39., 68.] {
                dark.push(block([side * x, 169., -62.], [3., 2., 353.]));
            }
        }
        metal.push(block([0., 1179., 291.], [70., 21., 15.]));
        metal.push(BoxGeometry(&[77., 3., 55.]).rotate_x(-0.23).translate(0., 1203., 217.));
    }
    [paint, dark, red, metal, amber]
        .into_iter()
        .filter(|layer| !layer.is_empty())
        .map(|layer| Arc::new(merge_geometries(&layer).scale(0.001, 0.001, 0.001).bound()))
        .collect()
}

/// 수평 지면에 세워 둔 1대. p는 외곽 상자의 바닥 중심(m), +Z는 앞바퀴 방향.
/// 같은 방향 나란히 세울 때 폭 0.556 m와 여유를 확보한다. 흰색은 seed 17, 검정은 42.
/// 예시 `kickboard(b, p, yaw, 17, lod)`. 호출자가 출구·점자블록·난간과의 간격을 확인한다.
pub fn kickboard(b: &Batch, p: Vector3, yaw: f64, seed: u32, lod: Lod) -> Vector3 {
    static NEAR: LazyLock<Vec<Arc<Geometry>>> = LazyLock::new(|| layers(true));
    static MID: LazyLock<Vec<Arc<Geometry>>> = LazyLock::new(|| layers(false));
    let parts = if lod == Lod::Near { &NEAR } else { &MID };
    let body: u32 = [0x383c44, 0xa8d571, 0xe1e4df][(seed % 3) as usize];
    let pose = *Matrix4::new().make_rotation_y(yaw).set_position(p.x, p.y, p.z);
    for (shape, color) in parts.iter().zip([body, 0x23262b, 0xcb4033, 0x919b9f, 0xe39c35]) {
        b.add(shape, Mat::BASE, &pose, color);
    }
    v3(GRIP * 0.002, HEIGHT * 0.001, END * 0.002)
}

#[cfg(test)]
pub(super) fn samples(test: &mut impl FnMut(&str, usize, &dyn Fn(&Batch, Vector3, f64, u32, Lod) -> Vector3)) {
    test("Cycle-Kickboard", 1500, &kickboard);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Shape;

    #[test]
    fn parked_instances_share_meshes_and_meet_the_ground() {
        let fixture = crate::scene::storefronts::testing::batch();
        let poses = [
            (17, v3(-2.3, 0.4, 1.8), 0.86),
            (42, v3(2.5, 0.6, -1.5), -0.86),
            (1, v3(0., 0., 0.), 0.),
        ];
        for (lod, groups, limit) in [(Lod::Near, 5, 1500), (Lod::Mid, 3, 300)] {
            let b = Batch::new(&fixture.course, &fixture.kit, "parked kickboards");
            for (seed, p, yaw) in poses {
                assert_eq!(kickboard(&b, p, yaw, seed, lod), v3(GRIP * 0.002, HEIGHT * 0.001, END * 0.002));
            }
            let model = b.finish();
            assert_eq!(model.draws.len(), groups);
            let paint = &model.draws[0].instances;
            assert_eq!(paint.len(), poses.len());
            for (i, a) in paint.iter().enumerate() {
                assert!(paint[..i].iter().all(|b| b.color != a.color));
            }
            for (i, (_, p, yaw)) in poses.iter().copied().enumerate() {
                let inv = *Matrix4::new().make_rotation_y(-yaw);
                let mut contacts = [false; 3];
                let mut ends = [false; 2];
                let mut count = 0;
                for draw in &model.draws {
                    let Shape::Standard(g) = &draw.shape else {
                        panic!("unexpected nonstandard geometry")
                    };
                    assert_eq!(draw.instances.len(), poses.len());
                    count += g.triangles();
                    for vertex in &g.vertices {
                        let q = *vertex
                            .p()
                            .apply_matrix4(draw.instances[i].matrix())
                            .sub(p)
                            .apply_matrix4(inv)
                            .multiply_scalar(1000.);
                        let eps = 0.005;
                        assert!(q.x.abs() <= GRIP + eps && q.z.abs() <= END + eps && (-eps..=HEIGHT + eps).contains(&q.y));
                        if q.y.abs() < eps {
                            contacts[0] |= (q.z - REAR).abs() < eps && q.x.abs() <= 35. + eps;
                            contacts[1] |= (q.z - FRONT).abs() < eps && q.x.abs() <= 35. + eps;
                            contacts[2] |= (q.x + 156.).abs() <= 17. + eps && (q.z + 2.).abs() <= 21. + eps;
                        }
                        ends[0] |= (q.x + GRIP).abs() < eps && q.y > 1100.;
                        ends[1] |= (q.x - GRIP).abs() < eps && q.y > 1100.;
                    }
                }
                assert!(count <= limit && count > 0);
                assert_eq!(contacts, [true; 3], "{lod:?} at {p:?}");
                assert_eq!(ends, [true; 2]);
            }
        }
    }

    #[test]
    fn mudguard_chords_clear_tread_by_three_mm() {
        for (g, z, radius) in [
            (rear_guard(false), REAR, 130.),
            (rear_guard(true), REAR, 130.),
            (front_guard(), FRONT, 142.5),
        ] {
            for triangle in g.indices.chunks_exact(3) {
                for i in 0..3 {
                    let at = |j: usize| g.vertices[triangle[j] as usize].p();
                    let (a, b) = (at(i), at((i + 1) % 3));
                    let (y0, z0) = (a.y - radius, a.z - z);
                    let (dy, dz) = (b.y - a.y, b.z - a.z);
                    let len2 = dy * dy + dz * dz;
                    let t = if len2 == 0. {
                        0.
                    } else {
                        (-(dy * y0 + dz * z0) / len2).clamp(0., 1.)
                    };
                    assert!(js::hypot(&[y0 + t * dy, z0 + t * dz]) > radius + 3.);
                }
            }
        }
    }
}
