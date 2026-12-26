//! 교차로의 모퉁이. 두 도로의 가장자리가 만나는 각진 모서리를 둥근 연석과 보도로 바꾼다. 반지름은 도로
//! 폭에 따라 정한 추정값이고, 옆 모퉁이까지의 거리가 모자라면 줄인다.
use super::geometry::Batch;
use super::road_meet::{Meets, Way};
use super::street_finish::{ASPHALT, SIDEWALK};
use crate::geom::*;
use crate::material::Mat;
use std::collections::HashMap;
use std::f64::consts::FRAC_PI_2;
use std::sync::{Arc, LazyLock, RwLock};

/// 도로 가장자리에서 모서리부터 둥근 부분이 시작하는 거리(m).
const SIZES: [f64; 7] = [12., 10., 8., 6., 4.5, 3., 2.];
/// 연석의 폭.
const KERB: f64 = 0.24;
const STEPS: usize = 8;

/// 보도의 폭.
pub fn footway(width: f64) -> f64 {
    if width >= 10. { 2.56 } else { 1.64 }
}
/// 모서리 하나. 두 가장자리의 방향은 모서리에서 멀어지는 쪽이다.
#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub at: [f64; 2],
    pub arms: [[f64; 2]; 2],
    pub size: f64,
    /// 모서리와 두 끝의 도로면.
    pub level: [f64; 3],
    /// 두 도로의 보도 폭.
    pub side: [f64; 2],
}
/// 이 토막의 가장자리가 다른 토막의 가장자리와 만나는 모서리. 한 모서리는 번호가 작은 토막이 맡는다.
pub fn corners(meets: &Meets, way: u32, others: impl Iterator<Item = u32>) -> Vec<Corner> {
    let r = &meets.ways[way as usize];
    let mut out = vec![];
    let kerbed = |w: &Way| w.main && !w.bridge && !w.freeway;
    if !kerbed(r) {
        return out;
    }
    for i in others {
        let o = &meets.ways[i as usize];
        if !kerbed(o) || o.id <= r.id || r.sine(o) < 0.5 {
            continue;
        }
        for (u, v) in [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)] {
            // 나뉜 도로의 왼쪽은 가운데 띠다.
            if !(r.divided && u < 0. || o.divided && v < 0.) {
                out.extend(corner(meets, r, o, u, v));
            }
        }
    }
    out
}
/// `r`의 `u`쪽 가장자리와 `o`의 `v`쪽 가장자리.
fn corner(meets: &Meets, r: &Way, o: &Way, u: f64, v: f64) -> Option<Corner> {
    let (a, b) = (r.at(0., u * r.width / 2.), o.at(0., v * o.width / 2.));
    let det = r.dx * o.dz - r.dz * o.dx;
    let (x, z) = (b[0] - a[0], b[1] - a[1]);
    let (s, t) = ((x * o.dz - z * o.dx) / det, (x * r.dz - z * r.dx) / det);
    if !(0. ..r.length).contains(&s) || !(0. ..o.length).contains(&t) {
        return None;
    }
    let y = [r.level(s), o.level(t)];
    if (y[0] - y[1]).abs() > 0.8 {
        return None;
    }
    let at = r.at(s, u * r.width / 2.);
    // 바깥쪽 법선은 (-dz, dx)의 `u`배와 `v`배이다. 두 길은 서로의 바깥으로 뻗는다.
    let along = |w: &Way, n: [f64; 2]| if w.dx * n[0] + w.dz * n[1] > 0. { [w.dx, w.dz] } else { [-w.dx, -w.dz] };
    let normal = |w: &Way, k: f64| [-w.dz * k, w.dx * k];
    let (nr, no) = (normal(r, u), normal(o, v));
    let (p, q) = (along(r, no), along(o, nr));
    let point = |p: [f64; 2], k: f64, n: [f64; 2], m: f64| [at[0] + p[0] * k + n[0] * m, at[1] + p[1] * k + n[1] * m];
    let y = (y[0] + y[1]) / 2.;
    let least = r.width.min(o.width);
    let wanted = if least >= 14. {
        10.
    } else if least >= 10. {
        8.
    } else {
        6.
    };
    // 두 길의 가장자리가 그만큼 뻗고, 그 사이가 빈 땅이어야 한다.
    let fits = |size: f64| {
        [0.35, 0.7, 1.05].iter().all(|k| {
            let d = size * k;
            meets.paved(point(p, d, nr, -0.4), y) && !meets.paved(point(p, d, nr, 0.4), y) && meets.paved(point(q, d, no, -0.4), y) && !meets.paved(point(q, d, no, 0.4), y)
        }) && !meets.paved(point(p, size * 0.5, q, size * 0.5), y)
    };
    let size = SIZES.into_iter().filter(|s| *s <= wanted).find(|s| fits(*s))?;
    let slope = |w: &Way, d: [f64; 2]| (w.b - w.a) / w.length * if w.dx * d[0] + w.dz * d[1] > 0. { 1. } else { -1. };
    let level = [y, y + slope(r, p) * size, y + slope(o, q) * size];
    let mut corner = Corner { at, arms: [p, q], size, level, side: [footway(r.width), footway(o.width)] };
    // 면이 위를 보게 두 팔의 차례를 맞춘다.
    if p[0] * q[1] - p[1] * q[0] < 0. {
        corner.arms.swap(0, 1);
        corner.level.swap(1, 2);
        corner.side.swap(0, 1);
    }
    Some(corner)
}

/// 모서리를 원점, 두 팔을 x축과 z축의 1로 둔 모양. 호는 두 팔의 끝에서 가장자리에 닿는다.
struct Shapes {
    paving: Arc<Geometry>,
    kerb: Arc<Geometry>,
    walk: Arc<Geometry>,
}
fn arc(i: usize) -> ([f64; 2], [f64; 2]) {
    let (s, c) = (FRAC_PI_2 * i as f64 / STEPS as f64).sin_cos();
    ([1. - s, 1. - c], [s, c])
}
/// 셰이더는 음수 u를 보고 세계 좌표의 무늬를 쓴다.
fn flat(faces: &[[[f64; 3]; 3]]) -> Arc<Geometry> {
    let vertices = faces.iter().flatten().map(|p| Vertex::at(*p, [-1., 0.])).collect();
    Arc::new(Geometry { vertices, ..Geometry::default() }.compute_vertex_normals().bound())
}
/// 호에서 바깥으로 `from`부터 `to`까지의 띠. 윗면과 안쪽, 바깥쪽 옆면.
fn ring(from: [f64; 2], to: [f64; 2], top: f64, foot: f64) -> Arc<Geometry> {
    let point = |i: usize, out: [f64; 2], y: f64| {
        let ([x, z], [s, c]) = arc(i);
        // 첫 팔의 끝에서는 z쪽, 둘째 팔의 끝에서는 x쪽이 바깥이다.
        [x + s * out[1], y, z + c * out[0]]
    };
    let mut faces = vec![];
    let mut quad = |a: [f64; 3], b: [f64; 3], c: [f64; 3], d: [f64; 3]| faces.extend([[a, b, c], [a, c, d]]);
    for i in 0..STEPS {
        let [a, b] = [point(i, from, top), point(i + 1, from, top)];
        let [c, d] = [point(i, to, top), point(i + 1, to, top)];
        let low = |p: [f64; 3]| [p[0], foot, p[2]];
        quad(a, b, d, c);
        quad(low(a), low(b), b, a);
        quad(low(d), low(c), c, d);
    }
    flat(&faces)
}
fn shapes(size: f64, side: [f64; 2]) -> Arc<Shapes> {
    type Cache = HashMap<[u64; 3], Arc<Shapes>>;
    static CACHE: LazyLock<RwLock<Cache>> = LazyLock::new(RwLock::default);
    let key = [size, side[0], side[1]].map(f64::to_bits);
    if let Some(found) = CACHE.read().unwrap().get(&key) {
        return found.clone();
    }
    // 팔 길이가 짧으면 보도의 바깥은 호의 중심에서 멈춘다.
    let share = |w: f64| (w / size).min(0.98);
    let kerb = [share(KERB); 2];
    let fan: Vec<_> = (0..STEPS)
        .map(|i| {
            let ([a, b], [c, d]) = (arc(i).0, arc(i + 1).0);
            [[0., 0., 0.], [c, 0., d], [a, 0., b]]
        })
        .collect();
    let made = Arc::new(Shapes {
        paving: flat(&fan),
        kerb: ring([0.; 2], kerb, 0.169, -0.25),
        walk: ring(kerb, side.map(|w| share(w + 0.1)), 0.135, -0.5),
    });
    CACHE.write().unwrap().entry(key).or_insert(made).clone()
}
pub fn place(pavement: &Batch, street: &Batch, c: &Corner) {
    let [p, q] = c.arms;
    let arm = |d: [f64; 2], y: f64| v3(d[0] * c.size, y - c.level[0], d[1] * c.size);
    let basis = *Matrix4::new().make_basis(arm(p, c.level[1]), v3(0., 1., 0.), arm(q, c.level[2]));
    let at = |y: f64| *basis.clone().set_position(c.at[0], c.level[0] + y, c.at[1]);
    let shapes = shapes(c.size, c.side);
    pavement.add(&shapes.paving, ASPHALT, &at(0.), 0xe6e6e5);
    street.add(&shapes.kerb, Mat::BASE, &at(0.), 0xc6c4bd);
    street.add(&shapes.walk, SIDEWALK, &at(0.), super::props::placing::paving(v3(c.at[0], 0., c.at[1])).blocks);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::road_meet::tests::divided;

    #[test]
    fn four_round_corners() {
        let m = divided();
        let found: Vec<Corner> = (0..8).flat_map(|i| corners(&m, i, (0..8).filter(move |o| *o != i))).collect();
        assert_eq!(found.len(), 4, "{found:?}");
        for c in &found {
            // 바깥 네 귀퉁이.
            assert!((c.at[0].abs() - 11.175).abs() < 0.01 && (c.at[1].abs() - 7.5).abs() < 0.01, "{c:?}");
            assert!(c.arms.iter().all(|a| a[0] * c.at[0] + a[1] * c.at[1] > 0.), "{c:?}");
        }
    }
    #[test]
    fn the_pieces_face_up() {
        let s = shapes(8., [2.56, 1.64]);
        let up = |g: &Geometry| g.vertices.as_chunks::<3>().0.iter().all(|t| t[0].normal[1] > -0.01);
        assert!(up(&s.paving) && up(&s.kerb) && up(&s.walk));
        assert!(s.paving.vertices.iter().all(|v| v.normal[1] > 0.99));
        // 보도의 윗면이 연석에서 끊기지 않는다.
        let top = |g: &Geometry, y: f32| g.vertices.iter().filter(|v| v.position[1] == y).count();
        assert!(top(&s.kerb, 0.169) > 0 && top(&s.walk, 0.135) > 0);
    }
}
