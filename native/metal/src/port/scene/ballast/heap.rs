//! 가까운 자갈의 돌. 침목 한 칸에 드는 돌무더기를 모형으로 만들어 칸마다 놓는다. 침목 사이와 어깨를 나누어,
//! 분기기나 승강장 옆에서는 어깨만 뺀다. 돌의 크기는 `ballast.rs`의 22.4~63 mm를 따르고, 꼴과 섞인 색의 몫은 추정이다.
use super::{Form, TIE_PITCH, heap_height, surface_height};
use crate::geom::*;
use crate::js;
use crate::material::{Mat, Surfaces, mat};
use crate::scene::geometry::{PI, Random, random};
use std::sync::{Arc, LazyLock};

pub(in crate::scene) const HEAP: Mat = mat("ballast-heap");
/// 돌의 겉. `base`의 셰이더를 쓰고 윤만 없앤다.
pub(super) fn heap_stone(kit: &Surfaces) -> Mat {
    if !kit.has(HEAP) {
        let mut stone = kit.material(Mat::BASE).plain_copy();
        stone.roughness = 0.95;
        stone.metalness = 0.;
        kit.set("ballast-heap", stone);
    }
    HEAP
}

/// 침목 한 칸의 무더기. 원점은 두 침목의 가운데, 레일 윗면의 높이다. x는 바깥쪽, z는 선로를 따른다.
pub(super) struct Heaps {
    /// 침목 사이. 좌우가 같은 자리라 반 바퀴 돌려도 된다.
    pub crib: Arc<Geometry>,
    /// 둔덕이 있는 어깨. x가 큰 쪽이 바깥이다.
    pub shoulder: Arc<Geometry>,
    /// 옆 선로까지 이어진 자갈.
    pub joined: Arc<Geometry>,
    /// 둔덕이 없는 굴의 어깨.
    pub flat: Arc<Geometry>,
}
/// 가까이에서 돌아가며 쓰는 꼴의 수.
pub(super) const KINDS: usize = 3;
pub(super) static NEAR: LazyLock<[Heaps; KINDS]> = LazyLock::new(|| std::array::from_fn(|i| Heaps::new(i as f64 + 1., 0.045, true)));
pub(super) static AWAY: LazyLock<Heaps> = LazyLock::new(|| Heaps::new(9., 0.078, false));

/// 레일 밑의 자리.
const RAIL: f64 = 0.751;
/// 침목 사이의 자갈이 침목 옆면에 닿는 곳. 침목은 너비가 0.26 m이고 위로 좁아진다.
const CRIB: f64 = TIE_PITCH / 2. - 0.118;

impl Heaps {
    fn new(seed: f64, pitch: f64, fine: bool) -> Self {
        let rolls = random(seed * 7919.);
        let half = TIE_PITCH / 2.;
        let heap = |x: [f64; 2], z: f64, height: &dyn Fn(f64) -> f64| Arc::new(stones(&rolls, pitch, fine, x, z, height));
        Self {
            crib: heap([-1.2, 1.2], CRIB, &|x| surface_height(js::abs(x))),
            shoulder: heap([1.21, 2.06], half, &|x| heap_height(x, 1., Form::Mound)),
            joined: heap([1.21, 2.3], half, &|x| heap_height(x, 1., Form::Joined)),
            flat: heap([1.21, 2.06], half, &|x| heap_height(x, 1., Form::Flat)),
        }
    }
}

/// 모난 돌 하나의 꼭짓점과 면. 가까이에서는 면이 스물, 멀리서는 여덟이다.
fn block(fine: bool) -> Geometry {
    if fine { IcosahedronGeometry(1., 0) } else { OctahedronGeometry(1., 0) }
}

fn stones(rolls: &Random, pitch: f64, fine: bool, [from, to]: [f64; 2], half: f64, height: &dyn Fn(f64) -> f64) -> Geometry {
    let shape = block(fine);
    let mut out = Geometry { has: Has { normal: true, uv: true, color: true }, ..Geometry::default() };
    let (rows, files) = (js::round(2. * half / pitch), js::round((to - from) / pitch));
    for i in 0..files as usize {
        for j in 0..rows as usize {
            let x = from + (i as f64 + 0.5 + (rolls.next() - 0.5) * 0.9) * (to - from) / files;
            let z = -half + (j as f64 + 0.5 + (rolls.next() - 0.5) * 0.9) * 2. * half / rows;
            // 멀리서 쓰는 돌은 드물어서 크다. 둔덕 위로 너무 솟지 않게 줄인다.
            let radius = pitch * if fine { 0.46 + 0.3 * rolls.next() } else { 0.40 + 0.18 * rolls.next() };
            let ground = height(x);
            // 레일 밑에서는 돌이 레일에 닿지 않게 낮춘다.
            let under = js::abs(js::abs(x) - RAIL) < 0.12;
            let y = ground + radius * if under { -0.45 } else { (rolls.next() - 0.45) * 0.5 };
            let turn = Euler::new(rolls.next() * PI, rolls.next() * PI, rolls.next() * PI);
            let q = *Quaternion::default().set_from_euler(turn);
            let size = v3(radius, radius * (0.62 + 0.3 * rolls.next()), radius * (0.7 + 0.3 * rolls.next()));
            let m = *Matrix4::new().compose(v3(x, y, z), q, size);
            let tone = tone(rolls);
            // 같은 꼭짓점은 어느 면에서나 같은 만큼 들고 난다.
            let salt = rolls.next() * 40.;
            let bump = |p: [f32; 3]| {
                let [a, b, c] = p.map(f64::from);
                let k = 0.98 + 0.2 * js::sin(a * 5.3 + b * 9.1 + c * 7.7 + salt);
                *v3(a * k, b * k, c * k).apply_matrix4(m)
            };
            let faces: Vec<usize> = if shape.indices.is_empty() { (0..shape.vertices.len()).collect() } else { shape.indices.iter().map(|i| *i as usize).collect() };
            for face in faces.chunks_exact(3) {
                let p = [0, 1, 2].map(|k| bump(shape.vertices[face[k]].position));
                let normal = *v3(0., 0., 0.).cross_vectors(*p[1].clone().sub(p[0]), *p[2].clone().sub(p[0])).normalize();
                // 바닥에 묻힌 면은 그리지 않는다.
                if normal.y < -0.12 || p.iter().all(|p| p.y < ground - 0.012) {
                    continue;
                }
                for p in p {
                    // 돌 틈으로 내려갈수록 어둡다.
                    let light = 0.34 + 0.72 * smooth((p.y - ground + radius * 0.55) / (radius * 1.25));
                    out.vertices.push(Vertex {
                        position: [p.x as f32, p.y as f32, p.z as f32],
                        normal: [normal.x as f32, normal.y as f32, normal.z as f32],
                        uv: [p.x as f32, p.z as f32],
                        color: stained(tone, x).map(|c| (c * light) as f32),
                    });
                }
            }
        }
    }
    out.bound()
}
fn smooth(x: f64) -> f64 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
/// 노반의 색에 곱하는 돌마다의 색. 세마(52853)와 지축(55385)에는 회색 돌 사이에 붉은 갈색 돌이 섞여 있다.
fn tone(rolls: &Random) -> [f64; 3] {
    let light = 0.72 + 0.62 * rolls.next();
    let kind = rolls.next();
    let mix = if kind < 0.2 {
        [1.16, 0.95, 0.80]
    } else if kind < 0.34 {
        [0.70, 0.71, 0.74]
    } else if kind < 0.42 {
        [1.30, 1.30, 1.27]
    } else {
        [1., 1., 1.01]
    };
    mix.map(|c| c * light)
}
/// 레일 옆의 돌은 쇳가루로 붉다.
fn stained(tone: [f64; 3], x: f64) -> [f64; 3] {
    let rust = 1. - smooth((js::abs(js::abs(x) - RAIL) - 0.05) / 0.3);
    let [r, g, b] = tone;
    [r * (1. - 0.10 * rust), g * (1. - 0.36 * rust), b * (1. - 0.54 * rust)]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 돌은 레일의 밑과 차량 한계에 닿지 않고, 침목 사이의 돌은 침목 위로 올라오지 않는다.
    #[test]
    fn stones_stay_below_the_rails_and_between_the_sleepers() {
        for (i, heaps) in NEAR.iter().chain(std::iter::once(&*AWAY)).enumerate() {
            for (name, shape) in [("crib", &heaps.crib), ("shoulder", &heaps.shoulder), ("joined", &heaps.joined), ("flat", &heaps.flat)] {
                assert!(!shape.vertices.is_empty(), "{i} {name}");
                for v in &shape.vertices {
                    let [x, y, z] = v.position.map(f64::from);
                    assert!(y < -0.03, "{i} {name}: {x:.3} {y:.3}");
                    if (x.abs() - RAIL).abs() < 0.075 {
                        assert!(y < -0.15, "{i} {name} 레일 밑: {x:.3} {y:.3}");
                    }
                    if name == "crib" {
                        assert!(z.abs() < TIE_PITCH / 2. - 0.06, "{i} 침목 위: {z:.3}");
                    }
                }
            }
            let faces = |g: &Geometry| g.vertices.len() / 3;
            println!("{i}: crib {} shoulder {} joined {}", faces(&heaps.crib), faces(&heaps.shoulder), faces(&heaps.joined));
        }
    }
}
