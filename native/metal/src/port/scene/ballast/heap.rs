//! 가까운 자갈의 돌. 침목 한 칸에 드는 돌무더기를 모형으로 만들어 칸마다 놓는다. 침목 사이와 어깨를 나누어,
//! 분기기나 승강장 옆에서는 어깨만 뺀다. 돌의 크기는 `section.rs`를 따르고, 꼴과 섞인 색의 몫은 추정이다.
use super::section::*;
use crate::geom::*;
use crate::js;
use crate::scene::geometry::{random, Random, PI};
use std::sync::{Arc, LazyLock};

/// 침목 한 칸의 무더기. 원점은 두 침목의 가운데, 레일 윗면의 높이다. x는 바깥쪽, z는 선로를 따른다.
pub(super) struct Heaps {
    /// 침목 사이. 좌우가 같은 자리라 반 바퀴 돌려도 된다.
    pub crib: Arc<Geometry>,
    /// 둔덕이 있는 어깨. x가 큰 쪽이 바깥이다.
    pub shoulder: Arc<Geometry>,
    /// 다리 위의 둔덕. 발치 밖에 흩어진 돌이 없다.
    pub held: Arc<Geometry>,
    /// 옆 선로까지 이어진 자갈.
    pub joined: Arc<Geometry>,
    /// 다리의 턱까지 평평한 옆 선로의 어깨.
    pub deck: Arc<Geometry>,
    /// 둔덕이 없는 굴의 어깨.
    pub flat: Arc<Geometry>,
}
/// 가까이에서 돌아가며 쓰는 꼴의 수.
pub(super) const KINDS: usize = 3;
pub(super) static NEAR: LazyLock<[Heaps; KINDS]> =
    LazyLock::new(|| std::array::from_fn(|i| Heaps::new(i as f64 + 1., GRAIN, true)));
pub(super) static AWAY: LazyLock<Heaps> = LazyLock::new(|| Heaps::new(9., GRAIN_AWAY, false));

/// 침목 사이의 자갈이 침목 옆면에 닿는 곳.
const CRIB: f64 = TIE_PITCH / 2. - TIE_SIDE;

impl Heaps {
    fn new(seed: f64, pitch: f64, fine: bool) -> Self {
        let rolls = random(seed * 7919.);
        let half = TIE_PITCH / 2.;
        let heap =
            |x: [f64; 2], z: f64, height: &dyn Fn(f64) -> f64, strays: usize, raised: bool| {
                let x0 = x[0];
                let buried = if x0 > 0. {
                    BURYING[usize::from(!fine)]
                } else {
                    0
                };
                let surface = |x| (height(x), if raised { mound_light(x) } else { 1. });
                let top = |x: f64| if x0 < 0. { tie_top(x) + OVER_TIES[usize::from(!fine)] } else { f64::INFINITY };
                Arc::new(stones(
                    &rolls,
                    pitch,
                    fine,
                    x,
                    z,
                    (&surface, &top),
                    [strays, buried],
                ))
            };
        let strays = STRAYS[usize::from(!fine)];
        let mound = |x: f64| heap_height(x, 1., Form::Mound);
        Self {
            crib: heap([-1.2, 1.2], CRIB, &|x| surface_height(js::abs(x)), 0, false),
            shoulder: heap([1.21, 2.06], half, &mound, strays, true),
            held: heap([1.21, 1.97], half, &mound, 0, true),
            joined: heap([1.21, 2.3], half, &|x| heap_height(x, 1., Form::Joined), 0, false),
            deck: heap(
                [1.21, 1.92],
                half,
                &|x| heap_height(js::min(x, 1.7), 1., Form::Flat),
                0,
                false,
            ),
            flat: heap([1.21, 1.97], half, &|x| heap_height(x, 1., Form::Flat), 0, false),
        }
    }
}

/// 모난 돌 하나의 꼭짓점과 면. 깬 돌은 면이 적고 넓다. 가까이에서는 이지러진 육면체, 멀리서는 팔면체다.
fn block(fine: bool) -> Geometry {
    if fine {
        BoxGeometry(&[1.24, 1.24, 1.24])
    } else {
        OctahedronGeometry(1., 0)
    }
}

fn stones(
    rolls: &Random,
    pitch: f64,
    fine: bool,
    [from, to]: [f64; 2],
    half: f64,
    (surface, top): (&dyn Fn(f64) -> (f64, f64), &dyn Fn(f64) -> f64),
    [strays, buried]: [usize; 2],
) -> Geometry {
    let shape = block(fine);
    let mut out = Geometry {
        has: Has {
            normal: true,
            uv: true,
            color: true,
        },
        ..Geometry::default()
    };
    let (rows, files) = (js::round(2. * half / pitch), js::round((to - from) / pitch));
    let count = files as usize * rows as usize;
    for n in 0..count + strays + 2 * buried {
        let (i, j) = (n / rows as usize, n % rows as usize);
        let (x, z) = if n < count {
            let x = from + (i as f64 + 0.5 + (rolls.next() - 0.5) * 0.9) * (to - from) / files;
            (
                x,
                -half + (j as f64 + 0.5 + (rolls.next() - 0.5) * 0.9) * 2. * half / rows,
            )
        } else if n >= count + strays {
            // 어깨에서 침목 끝으로 흘러든 돌. 안쪽으로 갈수록 드물다.
            let deep = rolls.next();
            let side = if n % 2 == 0 { -1. } else { 1. };
            (
                1.23 - (1.23 - BURIED) * deep * deep,
                side * (half - TIE_SIDE * rolls.next()),
            )
        } else {
            // 발치에서 멀수록 드물다.
            let out = rolls.next();
            (
                STRAY[0] + (STRAY[1] - STRAY[0]) * out * out,
                half * (2. * rolls.next() - 1.),
            )
        };
        // 멀리서 쓰는 돌은 드물어서 크다. 둔덕 위로 너무 솟지 않게 줄인다.
        let [least, more] = if fine { SIZE } else { SIZE_AWAY };
        let radius = pitch * (least + more * rolls.next());
        let (bed, shade) = surface(x);
        let ground = if n < count + strays { bed } else { TIE_END };
        // 레일 밑에서는 돌이 레일에 닿지 않게 낮춘다.
        let under = js::abs(js::abs(x) - RAIL) < 0.12;
        let y = ground
            + radius
                * if under {
                    -0.45
                } else {
                    (rolls.next() - 0.45) * 0.5
                };
        // 마루의 큰 돌도 레일 윗면에서 3.5 cm 아래에 머문다. 1.3은 이지러진 돌의 가장 먼 꼭짓점이다.
        let y = js::min(y, -0.035 - 1.3 * radius);
        let turn = Euler::new(rolls.next() * PI, rolls.next() * PI, rolls.next() * PI);
        let q = *Quaternion::default().set_from_euler(turn);
        let size = v3(
            radius,
            radius * (0.62 + 0.3 * rolls.next()),
            radius * (0.7 + 0.3 * rolls.next()),
        );
        let tone = stained(tone(rolls), x).map(|v| v * shade);
        // 같은 꼭짓점은 어느 면에서나 같은 만큼 들고 난다.
        let salt = rolls.next() * 40.;
        let bump = |p: [f32; 3], y: f64| {
            let [a, b, c] = p.map(f64::from);
            let k = 0.96 + 0.24 * js::sin(a * 5.3 + b * 9.1 + c * 7.7 + salt);
            *v3(a * k, b * k, c * k).apply_matrix4(*Matrix4::new().compose(v3(x, y, z), q, size))
        };
        // 침목 사이의 돌은 침목의 윗면을 가리지 않게 내려놓는다.
        let highest = shape.vertices.iter().map(|v| bump(v.position, y).y).fold(f64::NEG_INFINITY, f64::max);
        let y = y - js::max(0., highest - top(x));
        let faces: Vec<usize> = if shape.indices.is_empty() {
            (0..shape.vertices.len()).collect()
        } else {
            shape.indices.iter().map(|i| *i as usize).collect()
        };
        for face in faces.chunks_exact(3) {
            let p = [0, 1, 2].map(|k| bump(shape.vertices[face[k]].position, y));
            let normal = *v3(0., 0., 0.)
                .cross_vectors(*p[1].clone().sub(p[0]), *p[2].clone().sub(p[0]))
                .normalize();
            // 바닥에 묻힌 면은 그리지 않는다.
            if normal.y < -0.12 || p.iter().all(|p| p.y < ground - 0.012) {
                continue;
            }
            // 어느 면을 그릴지는 제 노멀로 정하고, 빛은 위쪽으로 조금 돌린 노멀로 받는다.
            let normal = *v3(normal.x * (1. - LEVELLED), normal.y * (1. - LEVELLED) + LEVELLED, normal.z * (1. - LEVELLED)).normalize();
            for p in p {
                // 돌 틈으로 내려갈수록 어둡다.
                let light = 0.34 + 0.72 * smooth((p.y - ground + radius * 0.55) / (radius * 1.25));
                out.vertices.push(Vertex {
                    position: [p.x as f32, p.y as f32, p.z as f32],
                    normal: [normal.x as f32, normal.y as f32, normal.z as f32],
                    uv: [p.x as f32, p.z as f32],
                    color: tone.map(|c| (c * light) as f32),
                });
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
    let mut upto = 0.;
    let mix = MIXED.iter().find(|(share, _)| {
        upto += share;
        kind < upto
    });
    mix.map_or([1., 1., 1.01], |(_, mix)| *mix)
        .map(|c| c * light)
}
/// 레일 옆의 돌은 쇳가루로 붉다.
fn stained(tone: [f64; 3], x: f64) -> [f64; 3] {
    let rust = 1. - smooth((js::abs(js::abs(x) - RAIL) - 0.05) / 0.3);
    let out = smooth((js::abs(x) - 1.) / 0.28);
    std::array::from_fn(|i| {
        tone[i] * (INNER[i] + (OUTER[i] - INNER[i]) * out) * (1. - RUST[i] * rust)
    })
}

#[cfg(test)]
mod matching;
#[cfg(test)]
mod tests {
    use super::*;

    /// 렌더러가 이 이름으로 돌을 가려 해의 그림자에서 뺀다(`render/web/material.rs`의 `GRAVEL`).
    #[test]
    fn the_stones_keep_the_name_the_renderer_looks_for() {
        let kit = crate::material::Surfaces::open();
        let key = super::super::heap_stone(&kit);
        assert_eq!(kit.vertex_material(key).name, "ballast-heap");
    }

    /// 돌은 레일의 밑과 차량 한계에 닿지 않고, 침목 사이의 돌은 침목 위로 올라오지 않는다.
    #[test]
    fn stones_stay_below_the_rails_and_between_the_sleepers() {
        for (i, heaps) in NEAR.iter().chain(std::iter::once(&*AWAY)).enumerate() {
            for (name, shape) in [
                ("crib", &heaps.crib),
                ("shoulder", &heaps.shoulder),
                ("held", &heaps.held),
                ("joined", &heaps.joined),
                ("deck", &heaps.deck),
                ("flat", &heaps.flat),
            ] {
                assert!(!shape.vertices.is_empty(), "{i} {name}");
                for v in &shape.vertices {
                    let [x, y, z] = v.position.map(f64::from);
                    assert!(y < -0.03, "{i} {name}: {x:.3} {y:.3}");
                    if (x.abs() - RAIL).abs() < 0.075 {
                        assert!(y < -0.15, "{i} {name} 레일 밑: {x:.3} {y:.3}");
                    }
                    if name == "crib" {
                        assert!(y < tie_top(x) + 0.02, "{i} 침목을 가림: {x:.3} {y:.3}");
                        assert!(z.abs() < TIE_PITCH / 2. - 0.06, "{i} 침목 위: {z:.3}");
                    }
                }
            }
            let faces = |g: &Geometry| g.vertices.len() / 3;
            println!(
                "{i}: crib {} shoulder {} joined {}",
                faces(&heaps.crib),
                faces(&heaps.shoulder),
                faces(&heaps.joined)
            );
        }
    }
}
