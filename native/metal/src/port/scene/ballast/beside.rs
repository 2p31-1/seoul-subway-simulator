//! 노선을 따라 재지 않고 좌표로 놓는 옆 선로. 지도의 측선과 구로의 선로가 본선과 같은 레일, 침목, 자갈을 쓰게 한다.
//! 자리는 모두 레일 윗면의 가운데이고, 단면과 색은 `section.rs`를 따른다.
use super::heap::HEAPS;
use super::section::*;
use super::{ballast, concrete_tie, heap_stone, line_tone, yard_stone, Layer, Shoulder};
use crate::geom::*;
use crate::js;
use crate::material::Mat;
use crate::model::Instance;
use crate::scene::geometry::{random, tint, Batch, Sweep, P};
use crate::scene::turnout::Axis;
use std::sync::{Arc, LazyLock};

/// 침목 끝 바깥의 꼴.
#[derive(Clone, Copy, PartialEq)]
pub enum Edge {
    /// 둔덕과 비탈.
    Mound = 0,
    /// 가까운 옆 선로까지 이어진 자갈.
    Joined = 1,
    /// 다리의 턱에 갇힌 평평한 자갈.
    Deck = 2,
    /// 높은 둑과 고가의 둔덕. 발치 밖에 흩어진 돌이 없다.
    Held = 3,
}
/// 자갈의 반너비. 이 밖은 둑이나 턱이 받는다.
pub const HALF: f64 = 1.925;
/// 자갈 모형의 옆면이 내려가는 데.
pub const FOOT: f64 = -0.46;

fn edge_height(x: f64, edge: Edge) -> f64 {
    match edge {
        Edge::Mound | Edge::Held => heap_height(x, 1., Form::Mound),
        Edge::Joined => heap_height(x, 1., Form::Joined),
        Edge::Deck => heap_height(js::min(x, 1.7), 1., Form::Flat),
    }
}

/// 왼쪽에서 오른쪽으로 적은 단면을 z로 1 m 늘인 모형. `foot`이 있으면 그 높이까지 두 끝을 막는다.
fn extrude(line: &[[f64; 2]], foot: Option<f64>) -> Arc<Geometry> {
    let mut out = Geometry {
        has: Has {
            normal: true,
            uv: true,
            color: false,
        },
        ..Geometry::default()
    };
    let mut face = |p: [[f64; 3]; 4], n: [f64; 3], uv: [[f64; 2]; 4]| {
        for k in [0, 1, 2, 0, 2, 3] {
            out.vertices.push(Vertex {
                position: p[k].map(|v| v as f32),
                normal: n.map(|v| v as f32),
                uv: uv[k].map(|v| v as f32),
                color: [1.; 3],
            });
        }
    };
    let whole: f64 = line
        .windows(2)
        .map(|w| js::hypot(&[w[1][0] - w[0][0], w[1][1] - w[0][1]]))
        .sum();
    let mut run = 0.;
    for w in line.windows(2) {
        let [[x, y], [u, v]] = [w[0], w[1]];
        let long = js::hypot(&[u - x, v - y]);
        let (s, t) = (run / whole, (run + long) / whole);
        run += long;
        face(
            [[x, y, -0.5], [x, y, 0.5], [u, v, 0.5], [u, v, -0.5]],
            [(y - v) / long, (u - x) / long, 0.],
            [[s, 0.], [s, 1.], [t, 1.], [t, 0.]],
        );
        if let Some(low) = foot.filter(|_| u - x > 1e-6) {
            let flat = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
            face(
                [[x, low, 0.5], [u, low, 0.5], [u, v, 0.5], [x, y, 0.5]],
                [0., 0., 1.],
                flat,
            );
            face(
                [[u, low, -0.5], [x, low, -0.5], [x, y, -0.5], [u, v, -0.5]],
                [0., 0., -1.],
                flat,
            );
        }
    }
    Arc::new(out.bound())
}
static BLOCK: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
/// 본선의 레일(`way.rs`의 `running_rail`)과 같은 단면. 밑면은 자갈에 묻혀 그리지 않는다.
static WEB: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let half = [
        [-0.07, -0.15],
        [-0.068, -0.132],
        [-0.012, -0.112],
        [-0.011, -0.052],
        [-0.0335, -0.044],
        [-0.0335, -0.013],
    ];
    let line: Vec<_> = half
        .into_iter()
        .chain(half.into_iter().rev().map(|[x, y]| [-x, y]))
        .collect();
    extrude(&line, None)
});
static HEAD: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    extrude(
        &[
            [-0.0335, -0.013],
            [-0.032, -0.004],
            [-0.02, 0.],
            [0.02, 0.],
            [0.032, -0.004],
            [0.0335, -0.013],
        ],
        None,
    )
});
/// 자갈의 겉. 왼쪽 꼴 * 4 + 오른쪽 꼴.
static BEDS: LazyLock<[Arc<Geometry>; 16]> = LazyLock::new(|| {
    std::array::from_fn(|n| {
        let edges = [EDGES[n / 4], EDGES[n % 4]];
        let across = [HALF, 1.7, 1.54, 1.38, 1.24, 0.89, 0.75, 0.59, 0.36];
        let left = across.iter().map(|x| [-x, edge_height(*x, edges[0])]);
        let right = across.iter().rev().map(|x| [*x, edge_height(*x, edges[1])]);
        let line: Vec<_> = [[-HALF, FOOT]]
            .into_iter()
            .chain(left)
            .chain(right)
            .chain([[HALF, FOOT]])
            .collect();
        extrude(&line, Some(FOOT))
    })
});
const EDGES: [Edge; 4] = [Edge::Mound, Edge::Joined, Edge::Deck, Edge::Held];
/// 침목 한 칸의 돌. 침목 사이와 두 어깨를 한 모형으로 묶어 그리는 수를 줄인다.
static STONES: LazyLock<[Arc<Geometry>; 16]> = LazyLock::new(|| {
    std::array::from_fn(|n| {
        let heap = &HEAPS[0];
        let mut out = (*heap.crib).clone();
        for (edge, side) in [(EDGES[n / 4], -1.), (EDGES[n % 4], 1.)] {
            let shape = match edge {
                Edge::Mound => &heap.shoulder,
                Edge::Held => &heap.held,
                Edge::Joined => &heap.joined,
                Edge::Deck => &heap.deck,
            };
            for v in &shape.vertices {
                let turn = |[x, y, z]: [f32; 3]| [x * side, y, z * side];
                out.vertices.push(Vertex {
                    position: turn(v.position),
                    normal: turn(v.normal),
                    // x와 z가 함께 반 바퀴 돈다. 둘째 값의 부호로 중심 z의 방향을 전한다.
                    uv: v.uv.map(|value| value * side),
                    ..*v
                });
            }
        }
        Arc::new(out.bound())
    })
});
fn pick([left, right]: [Edge; 2]) -> usize {
    left as usize * 4 + right as usize
}

/// 가로지르는 두 레일의 윗면으로 적은 선로의 한 토막에서 가운데와, 기운 만큼 누운 축.
fn canted([left, right]: [Vector3; 2], way: Vector3) -> (Vector3, [Vector3; 3]) {
    let way = *way.clone().normalize();
    let mut across = *right.clone().sub(left).normalize();
    let mut up = *v3(0., 0., 0.).cross_vectors(way, across).normalize();
    if up.y < 0. {
        across = *across.multiply_scalar(-1.);
        up = *up.multiply_scalar(-1.);
    }
    let across = *v3(0., 0., 0.).cross_vectors(up, way);
    (*left.clone().lerp(right, 0.5), [across, up, way])
}
/// 선로 한 토막을 통째로 놓는다: 레일, 자갈, 침목, 돌. `from`과 `to`는 두 끝에서 왼쪽과 오른쪽 레일의 윗면이다.
pub fn piece(b: &Batch, from: [Vector3; 2], to: [Vector3; 2], edges: [Edge; 2]) {
    (0..2).for_each(|k| rail(b, from[k], to[k]));
    sleepers(b, from, to);
    let middle = |ends: [Vector3; 2]| *ends[0].clone().lerp(ends[1], 0.5);
    let way = *middle(to).sub(middle(from));
    let long = way.length();
    let across = [0, 1].map(|k| *from[k].clone().lerp(to[k], 0.5));
    let (at, [x, y, z]) = canted(across, way);
    let m = placed([x, y, z], [1., 1., long + 0.1], at);
    b.add(
        &BEDS[pick(edges)],
        yard_stone(&b.kit),
        &m,
        line_tone(&b.course),
    );
    let n = js::max(1., js::round(long / TIE_PITCH));
    let places: Vec<_> = (0..n as usize)
        .map(|k| {
            let t = k as f64 / n;
            canted([0, 1].map(|i| *from[i].clone().lerp(to[i], t)), way)
        })
        .collect();
    loose(b, &places, edges);
}
/// 토막에 고르게 놓은 콘크리트 침목.
pub fn sleepers(b: &Batch, from: [Vector3; 2], to: [Vector3; 2]) {
    let middle = |ends: [Vector3; 2]| *ends[0].clone().lerp(ends[1], 0.5);
    let way = *middle(to).sub(middle(from));
    let n = js::max(1., js::round(way.length() / TIE_PITCH));
    for k in 0..n as usize {
        let t = (k as f64 + 0.5) / n;
        let (at, axes) = canted([0, 1].map(|i| *from[i].clone().lerp(to[i], t)), way);
        tie_on(b, at, axes);
    }
}
/// 노선의 거리로 재는 옆 선로의 자갈과 돌. 다른 선로가 가까우면 둔덕을 눕힌다. `level`은 이 선로의 레일이
/// 달리는 선로보다 높은 만큼, `foot`은 비탈 발치의 높이다. 침목은 `TIE_PITCH`의 곱에 놓여 있어야 한다.
pub fn along(b: &Batch, a: f64, z: f64, axis: Axis, level: Axis, foot: f64, color: u32) {
    if z - a < 0.01 {
        return;
    }
    let sides = Shoulder::both(b, a, z, axis);
    let across = [2.1, HALF, 1.7, 1.54, 1.38, 1.24, 0.89, 0.75, 0.59, 0.36];
    let profile: Vec<_> = across
        .iter()
        .map(|x| P(-x, foot))
        .chain(across.iter().rev().map(|x| P(*x, foot)))
        .collect();
    let height = |d: f64, x: f64, y: f64| {
        let side = &sides[usize::from(x > 0.)];
        let share = side.at(d);
        // 다른 선로의 자갈과 겹치는 곳에서는 조금 낮아, 두 면이 떨리지 않는다.
        level(d)
            + if x.abs() > HALF + 0.01 {
                y
            } else {
                heap_height(
                    if side.form == Form::Flat {
                        js::min(x.abs(), 1.7)
                    } else {
                        x
                    },
                    share,
                    side.form,
                ) - 0.012 * (1. - share)
            }
    };
    b.sweep_with(
        ballast(&b.kit),
        a,
        z,
        &profile,
        color,
        1.8,
        1.25,
        Sweep {
            shift: Some(axis),
            height: Some(&height),
            ..Sweep::default()
        },
    );
    let edge = |s: &Shoulder| match s.form {
        Form::Mound if s.high => Edge::Held,
        Form::Mound => Edge::Mound,
        Form::Joined => Edge::Joined,
        Form::Flat => Edge::Deck,
    };
    // 모형의 오른쪽은 거리가 느는 쪽을 볼 때 세계의 왼쪽이다.
    let [left, right] = [edge(&sides[0]), edge(&sides[1])];
    let edges = if b.layout_sign((a + z) / 2.) > 0. {
        [right, left]
    } else {
        [left, right]
    };
    let at = |d: f64| b.coord(d, axis(d), level(d));
    let places: Vec<_> = ((a / TIE_PITCH - 0.5).ceil() as i64..(z / TIE_PITCH - 0.5).ceil() as i64)
        .map(|i| (i as f64 + 0.5) * TIE_PITCH)
        .filter(|d| sides.iter().all(|s| s.at(*d) > 0.9))
        .map(|d| (at(d), *at(d + 0.3).sub(at(d - 0.3))))
        .collect();
    stones(b, &places, edges);
}

/// 선로를 가로지르는 쪽(모형의 오른쪽), 위, 나아가는 쪽.
fn axes(way: Vector3) -> [Vector3; 3] {
    let mut way = way;
    way.normalize();
    let across = *v3(way.z, 0., -way.x).normalize();
    [across, *v3(0., 0., 0.).cross_vectors(way, across), way]
}
fn placed([x, y, z]: [Vector3; 3], [w, h, l]: [f64; 3], at: Vector3) -> Matrix4 {
    let mut m = *Matrix4::new().make_basis(x, y, z);
    m.scale(v3(w, h, l)).set_position(at.x, at.y, at.z);
    m
}

/// 레일 한 가닥. 두 끝은 그 레일의 윗면이다.
pub fn rail(b: &Batch, from: Vector3, to: Vector3) {
    let way = *to.clone().sub(from);
    let m = placed(
        axes(way),
        [1., 1., way.length() + 0.04],
        *from.clone().lerp(to, 0.5),
    );
    b.add(&WEB, Mat::RAIL_WEB, &m, 0x724c36);
    b.add(&HEAD, Mat::CHROME, &m, 0xd7c9b5);
}
/// 자갈의 겉. `lap`만큼 두 끝을 늘려 이웃 토막과 겹친다. 옆면은 `FOOT`까지 내려간다.
pub fn bed(b: &Batch, from: Vector3, to: Vector3, edges: [Edge; 2], lap: f64) {
    let way = *to.clone().sub(from);
    let long = way.length();
    let [across, ..] = axes(way);
    let along = *way.clone().multiply_scalar((long + 2. * lap) / long);
    let at = *from.clone().lerp(to, 0.5);
    // 높이는 기운 선로에서도 곧게 잰다. 그래야 이웃 토막과 옆면이 벌어지지 않는다.
    let m = *Matrix4::new()
        .make_basis(across, v3(0., 1., 0.), along)
        .set_position(at.x, at.y, at.z);
    b.add(
        &BEDS[pick(edges)],
        yard_stone(&b.kit),
        &m,
        line_tone(&b.course),
    );
}
/// 콘크리트 침목 하나.
pub fn tie(b: &Batch, at: Vector3, way: Vector3) {
    tie_on(b, at, axes(way));
}
/// 분기기에서 두 선로를 함께 받치는 긴 침목. 끝이 좁아지지 않는 곧은 토막이고 윗면의 높이는 `tie`와 같다.
pub fn long_tie(b: &Batch, at: Vector3, way: Vector3, width: f64) {
    let axes = axes(way);
    let at = *at.clone().add_scaled_vector(axes[1], -0.251);
    b.add(&BLOCK, Mat::SLEEPER, &placed(axes, [width, 0.18, 0.26], at), 0x8c857a);
}
fn tie_on(b: &Batch, at: Vector3, axes: [Vector3; 3]) {
    let seed = random(js::abs(js::round(at.x * 71.) * 13. + js::round(at.z * 53.)) % 1e6);
    let shade = tint(0x978f83, 0.76 + 0.26 * seed.next());
    let at = *at.clone().add_scaled_vector(axes[1], -0.251);
    b.add(
        concrete_tie(),
        Mat::SLEEPER,
        &placed(axes, [2.47, 0.18, 0.26], at),
        shade,
    );
}
/// 침목 사이마다 놓는 돌. `places`는 두 침목의 가운데와 나아가는 쪽이다. 본선과 같은 거리를 쓴다.
pub fn stones(b: &Batch, places: &[(Vector3, Vector3)], edges: [Edge; 2]) {
    let places: Vec<_> = places.iter().map(|(at, way)| (*at, axes(*way))).collect();
    loose(b, &places, edges);
}
fn loose(b: &Batch, places: &[(Vector3, [Vector3; 3])], edges: [Edge; 2]) {
    places
        .chunks(BUNCH as usize)
        .for_each(|part| bunch(b, part, edges));
}
fn bunch(b: &Batch, places: &[(Vector3, [Vector3; 3])], edges: [Edge; 2]) {
    heap_stone(&b.kit);
    let center = places[places.len() / 2].0;
    let tone = line_tone(&b.course);
    let mut layer = Layer::new(center, GRAIN_END);
    let instances = places.iter().enumerate().map(|(i, (at, way))| {
        let light = 0.98 + 0.04 * random(i as f64 * 31. + 7.).next();
        let color = tone.to_array().map(|c| c * light);
        Instance::new(&placed(*way, [1.; 3], *at.clone().sub(center)), color)
    });
    layer.heap(&STONES[pick(edges)], instances.collect());
    b.append(layer.model);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_sides_turn_the_stone_centres_with_their_faces() {
        for shape in STONES.iter() {
            let shoulders = &shape.vertices[HEAPS[0].crib.vertices.len()..];
            assert!(shoulders.iter().any(|v| v.uv[1] < 0.));
            assert!(shoulders.iter().any(|v| v.uv[1] > 0.));
            for v in shoulders {
                let [x, packed] = v.uv;
                let z = (packed.abs().fract() - 0.5) * packed.signum();
                assert_eq!(x.signum(), packed.signum());
                assert!((x - v.position[0]).hypot(z - v.position[2]) <= SIZE[1] as f32 + 0.0002);
            }
        }
    }

    /// 자갈의 겉은 레일과 침목 자리의 밑에 있고, 면이 모두 밖을 본다. 돌도 레일 윗면을 넘지 않는다.
    #[test]
    fn the_side_bed_stays_under_its_rails() {
        for (n, shape) in BEDS.iter().enumerate() {
            for t in shape.vertices.chunks_exact(3) {
                let p = [0, 1, 2].map(|k| {
                    let [x, y, z] = t[k].position.map(f64::from);
                    v3(x, y, z)
                });
                let n2 =
                    *v3(0., 0., 0.).cross_vectors(*p[1].clone().sub(p[0]), *p[2].clone().sub(p[0]));
                let own = t[0].normal.map(f64::from);
                assert!(n2.dot(v3(own[0], own[1], own[2])) > 0., "{n}: 뒤집힌 면");
                for p in p {
                    assert!(p.y < -0.079 && p.x.abs() <= HALF + 1e-6);
                    assert!(p.x.abs() > 1.24 || p.y < -0.18, "{n}: 침목보다 높은 자갈");
                }
            }
        }
        for shape in STONES.iter() {
            assert!(shape.vertices.iter().all(|v| v.position[1] < -0.03));
        }
        let faces = |g: &Geometry| g.vertices.len() / 3;
        println!(
            "돌 {:?}, 겉 {}, 레일 {}",
            STONES.each_ref().map(|g| faces(g)),
            faces(&BEDS[0]),
            faces(&WEB) + faces(&HEAD)
        );
    }
}
