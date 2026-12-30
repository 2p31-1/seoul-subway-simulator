//! 자갈 위로 솟은 돌. 침목 한 칸에 드는 돌무더기를 모형으로 만들어 칸마다 놓는다. 침목 사이와 어깨를 나누어,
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
/// 본선과 옆 선로가 거리와 무관하게 돌아가며 쓰는 꼴의 수.
pub(super) const KINDS: usize = 3;
pub(super) static HEAPS: LazyLock<[Heaps; KINDS]> =
    LazyLock::new(|| std::array::from_fn(|i| Heaps::new(i as f64 + 1.)));

/// 침목 사이의 자갈이 침목 옆면에 닿는 곳.
const CRIB: f64 = TIE_PITCH / 2. - TIE_SIDE;

impl Heaps {
    fn new(seed: f64) -> Self {
        let rolls = random(seed * 7919.);
        let half = TIE_PITCH / 2.;
        let heap =
            |x: [f64; 2], z: f64, height: &dyn Fn(f64) -> f64, strays: usize, form: Form| {
                let buried = if x[0] > 0. { BURYING } else { 0 };
                let surface = |x| {
                    let light = match form {
                        Form::Mound => mound_light(x),
                        Form::Joined => joined_light(x),
                        Form::Flat => bed_light(x),
                    };
                    (height(x), light)
                };
                Arc::new(stones(&rolls, x, z, &surface, [strays, buried]))
            };
        let mound = |x: f64| heap_height(x, 1., Form::Mound);
        Self {
            crib: heap([-1.2, 1.2], CRIB, &|x| surface_height(js::abs(x)), 0, Form::Flat),
            shoulder: heap([1.21, 2.06], half, &mound, STRAYS, Form::Mound),
            held: heap([1.21, 1.97], half, &mound, 0, Form::Mound),
            joined: heap([1.21, 2.3], half, &|x| heap_height(x, 1., Form::Joined), 0, Form::Joined),
            deck: heap(
                [1.21, 1.92],
                half,
                &|x| heap_height(js::min(x, 1.7), 1., Form::Flat),
                0,
                Form::Flat,
            ),
            flat: heap([1.21, 1.97], half, &|x| heap_height(x, 1., Form::Flat), 0, Form::Flat),
        }
    }
}

/// 침목 사이의 돌은 아래 단면의 명암을 그대로 따른다.
fn bed_light(x: f64) -> f64 {
    let x = x.abs();
    for w in BED_PROFILE.windows(2) {
        let [[left, _, a], [right, _, b]] = [w[0], w[1]];
        if x <= right {
            return a + (b - a) * (x - left) / (right - left);
        }
    }
    BED_PROFILE.last().unwrap()[2]
}

fn stones(
    rolls: &Random,
    [from, to]: [f64; 2],
    half: f64,
    surface: &dyn Fn(f64) -> (f64, f64),
    [strays, buried]: [usize; 2],
) -> Geometry {
    let mut out = Geometry {
        has: Has {
            normal: true,
            uv: true,
            color: true,
        },
        ..Geometry::default()
    };
    let (rows, files) = (js::round(2. * half / GRAIN), js::round((to - from) / GRAIN));
    let count = files as usize * rows as usize;
    out.vertices.reserve_exact(9 * (count + strays + 2 * buried));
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
        // 바닥 그림이 이미 잔돌을 덮고 있다. 따로 솟은 모서리의 세 면만 내어 한 칸의
        // 정점 수를 제한한다. 밑변은 실제 단면 바로 밑에 묻고 비탈에서도 떠 있지 않게 한다.
        let radius = SIZE[0] + (SIZE[1] - SIZE[0]) * rolls.next();
        let (bed, shade) = surface(x);
        let on_tie = n >= count + strays;
        let ground = if on_tie { TIE_END } else { bed };
        let height = |u| if on_tie { TIE_END } else { surface(u).0 };
        let rise = radius * (0.38 + 0.42 * rolls.next());
        let top = v3(x, ground + rise, z);
        let turn = rolls.next() * 2. * PI;
        let rim = [0, 1, 2].map(|i| {
            let angle = turn - i as f64 * 2. * PI / 3. + (rolls.next() - 0.5) * 0.4;
            let r = radius * (0.78 + 0.22 * rolls.next());
            let u = x + r * js::cos(angle);
            v3(u, height(u) - radius * 0.16, z + r * js::sin(angle))
        });
        // 바닥 무늬는 셰이더에서 만들어 UV 두 칸을 중심에 쓴다. 둘째 값의 정수부는
        // 1/4096 m 단위의 깊이, 소수부는 침목 한 칸 안의 z다. 같은 돌의 모든 면이 함께 줄어든다.
        let pivot = [x as f32, ((-ground * 4096.).round() + 0.5 + z) as f32];
        let slope = (height(x + radius) - height(x - radius)) / (2. * radius);
        let up = *v3(-slope, 1., 0.).normalize();
        // 쇳가루·녹·침목의 그늘은 바닥과 같은 셰이더에서 딱 한 번 넣는다.
        let paint = tone(rolls).map(|v| shade * (1. + (v - 1.) * 0.16));
        for k in 0..3 {
            let (a, b) = (rim[k], rim[(k + 1) % 3]);
            let face = *v3(0., 0., 0.).cross_vectors(*a.clone().sub(top), *b.clone().sub(top)).normalize();
            // 모난 돌 위에도 같은 법선 지도를 씌운다. 지도에 든 굴곡을 두 번 세지 않는다.
            let normal = *up.clone().lerp(face, LEAN).normalize();
            for (p, light) in [(top, 1.04), (a, 0.98), (b, 0.98)] {
                out.vertices.push(Vertex {
                    position: [p.x as f32, p.y as f32, p.z as f32],
                    normal: [normal.x as f32, normal.y as f32, normal.z as f32],
                    uv: pivot,
                    color: paint.map(|c| (c * light) as f32),
                });
            }
        }
    }
    out.bound()
}
/// 돌의 옆면이 제 기울기로 빛을 받는 몫. 눕혀 보는 먼 곳일수록 옆면이 많이 보여, 크면 돌이 바닥과 다른 밝기가 된다.
/// 곡산의 정오에 옆선 60 m에서 .18은 바닥보다 3.0% 어둡고 0은 0.3% 밝았다. 0이면 가까운 돌의 모가 밋밋해진다.
const LEAN: f64 = 0.06;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_low_triangle_budget_and_one_centre_per_grain() {
        for heaps in HEAPS.iter() {
            let shoulders = [&heaps.shoulder, &heaps.held, &heaps.joined, &heaps.deck, &heaps.flat];
            // 가장 넓은 선간 양쪽과 침목 사이를 합쳐도 한 칸에 480면 이내다.
            let largest = shoulders.iter().map(|g| g.vertices.len()).max().unwrap();
            assert!((heaps.crib.vertices.len() + 2 * largest) / 3 <= 480);
            for shape in std::iter::once(&heaps.crib).chain(shoulders) {
                assert_eq!(shape.vertices.len() % 9, 0);
                for stone in shape.vertices.chunks_exact(9) {
                    let [x, packed] = stone[0].uv;
                    let y = -packed.floor() / 4096.;
                    let z = packed.fract() - 0.5;
                    assert!(y < -0.03 && z.abs() <= TIE_PITCH as f32 * 0.5 + 0.0002);
                    assert!((stone[0].position[1] - y) > 0.);
                    for v in stone {
                        assert_eq!(v.uv, stone[0].uv);
                        let [u, _, w] = v.position;
                        assert!((u - x).hypot(w - z) <= SIZE[1] as f32 + 0.0002);
                        assert!(v.normal[1] > 0.);
                    }
                }
            }
        }
    }

    /// 돌은 레일의 밑과 차량 한계에 닿지 않고, 침목 사이의 돌은 침목 위로 올라오지 않는다.
    #[test]
    fn stones_stay_below_the_rails_and_between_the_sleepers() {
        for (i, heaps) in HEAPS.iter().enumerate() {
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
