//! 땅보다 조금 높은 옆 선로의 자갈 둑. 공용 받침은 0.64 m만 떠도 수직 옹벽이 되어, 나란한 본선과의 사이가
//! 도랑처럼 보였다. 여주역 앞의 사진 60997과 60999에서는 옆 선로가 저마다 자갈 비탈 위에 놓이고 그 사이는
//! 평평한 흙이다. 비탈의 기울기와 옹벽으로 바뀌는 높이는 추정이다.
use super::ballast::{beside::Edge, slope_stone};
use super::geometry::Batch;
use super::land::Surface;
use super::sidetrack_support::{STONE_WIDTH, WIDTH, bed_of, draw_sidetrack_bed, draw_stone};
use crate::geom::{BoxGeometry, Geometry, Matrix4};
use crate::js;
use crate::lines::mix;
use std::sync::{Arc, LazyLock};

/// 자갈 아래, 비탈이 시작하는 자리의 반너비.
const TOP: f64 = 4.13 / 2.;
/// 받침의 윗면에서 비탈이 시작하는 자리까지.
const UNDER: f64 = 0.55;
/// 받침의 윗면은 선로의 높이보다 이만큼 위에 있다.
const OVER: f64 = 0.34;
/// 1 m 내려갈 때 옆으로 나가는 거리.
const RUN: f64 = 1.5;
/// 이보다 높으면 옹벽으로 받친다.
const HIGH: f64 = 3.;
/// 윗변과 밑변의 비를 이만큼씩 나누어 모양을 돌려쓴다.
const STEPS: usize = 32;

/// 비탈의 모양: 윗변의 몫과, 왼쪽과 오른쪽이 비탈인가. 비탈이 아닌 쪽은 수직이다.
static BANKS: LazyLock<Vec<Arc<Geometry>>> = LazyLock::new(|| (0..=STEPS).flat_map(|n| (0..4).map(move |sides| bank(n, sides))).collect());
fn bank(n: usize, sides: usize) -> Arc<Geometry> {
    let part = n as f64 / STEPS as f64;
    let mut shape = BoxGeometry(&[]);
    for v in &mut shape.vertices {
        let side = if v.position[0] < 0. { 1 } else { 2 };
        let slope = sides & side != 0;
        if v.position[1] > 0. || !slope {
            v.position[0] = (v.position[0] as f64 * part) as f32;
        }
    }
    Arc::new(shape.compute_vertex_normals().bound())
}
/// 막힌 끝의 비탈: 윗변이 안쪽 끝에 모이고, 밑변은 안쪽에서 자갈의 너비에 두 비탈을 더한 만큼 넓다. 모양은
/// 안쪽 밑변에 대한 윗변의 몫으로 고른다.
static ENDS: LazyLock<Vec<Arc<Geometry>>> = LazyLock::new(|| (0..=STEPS).map(end_bank).collect());
fn end_bank(n: usize) -> Arc<Geometry> {
    let part = n as f64 / STEPS as f64;
    let mut shape = BoxGeometry(&[]);
    for v in &mut shape.vertices {
        let (high, outer) = (v.position[1] > 0., v.position[2] > 0.);
        if high || outer {
            v.position[0] = (v.position[0] as f64 * part) as f32;
        }
        if high {
            v.position[2] = -0.5;
        }
    }
    Arc::new(shape.compute_vertex_normals().bound())
}
/// 막힌 끝에서 노반이 선로보다 더 나가는 길이. 추정이다.
const BEYOND: f64 = 0.8;

/// 막힌 선로의 끝 `at`에서 바깥 `out`으로, 노반을 조금 더 깔고 그 끝을 자갈 비탈로 내린다. `y`는 선로의
/// 높이다. 전에는 자갈이 레일 끝에서 칼로 자른 듯 섰다. 비탈이 설 자리가 없거나 너무 높으면 놓지 않는다.
pub fn draw_end(b: &Batch, paving: &Arc<Geometry>, ground: &dyn Surface, [x, z]: [f64; 2], out: [f64; 2], y: f64, clear: &dyn Fn(f64, f64, f64) -> bool) -> bool {
    let (nx, nz) = (out[1], -out[0]);
    let point = |along: f64, side: f64| [x + out[0] * along + nx * side, z + out[1] * along + nz * side];
    // 레일의 높이에서 밑변의 가장 낮은 땅까지. 밑변은 높이만큼 나가므로 한 번 더 잰다.
    let tall = |reach: f64| {
        let ([a, c], [u, v]) = (point(BEYOND, 0.), point(BEYOND + js::max(reach, 0.5), 0.));
        bed_of(ground, [a, c, u, v], y, y, STONE_WIDTH + 2. * reach).elements[5]
    };
    let first = tall(0.);
    let high = tall(RUN * first);
    if high - UNDER > HIGH {
        return false;
    }
    let half = STONE_WIDTH / 2.;
    let n = js::max(1., js::floor(half / (half + RUN * high) * STEPS as f64));
    let (wide, long) = (STONE_WIDTH * STEPS as f64 / n, RUN * high);
    let fits = |along: f64, side: f64, level: f64| {
        let [a, c] = point(along, side);
        clear(a, c, level)
    };
    let open = [-1., 0., 1.].into_iter().all(|side| {
        fits(BEYOND, side * TOP, y + OVER - UNDER)
            && [0.3, 0.65, 1.].into_iter().all(|t| fits(BEYOND + long * t, side * mix(wide / 2., half, t) * 0.95, y + OVER - UNDER - high * t))
    });
    if !open {
        return false;
    }
    let [u, v] = point(BEYOND, 0.);
    if !draw_bank(b, ground, [x, z, u, v], y, y, clear, [Edge::Mound; 2]) {
        draw_sidetrack_bed(b, paving, ground, [x, z, u, v], y, y, false, [Edge::Mound; 2]);
    }
    let [cx, cz] = point(BEYOND + long / 2., 0.);
    let m = *Matrix4::new().set([wide * nx, 0., long * out[0], cx, 0., high, 0., y + OVER - high / 2., wide * nz, 0., long * out[1], cz, 0., 0., 0., 1.]);
    b.add(&ENDS[n as usize], slope_stone(&b.kit), &m, 0x9c9386);
    true
}

/// 비탈의 높이가 `high`일 때 윗변의 몫(`STEPS`로 나눈 것)과 밑변의 반너비.
fn spread(high: f64) -> (usize, f64) {
    let n = js::max(1., js::floor(TOP / (TOP + RUN * high) * STEPS as f64));
    (n as usize, TOP * STEPS as f64 / n)
}

/// 선로 한 칸을 자갈 둑 위에 놓는다. 땅에 바로 놓이거나, 너무 높거나, 비탈이 설 자리가 양쪽에 다 없으면
/// 그리지 않고 거짓을 돌려준다. `clear`는 그 자리에 그 높이의 흙이 있어도 되는가이다.
pub fn draw_bank(b: &Batch, ground: &dyn Surface, row: [f64; 4], y: f64, h: f64, clear: &dyn Fn(f64, f64, f64) -> bool, edges: [Edge; 2]) -> bool {
    let tall = bed_of(ground, row, y, h, WIDTH).elements[5];
    if tall <= 1.25 || tall - UNDER > HIGH {
        return false;
    }
    // 넓은 밑변이 기운 땅에서도 뜨지 않게 그 너비로 다시 잰다.
    let (_, wide) = spread(tall - UNDER);
    let mut bed = bed_of(ground, row, y, h, wide * 2.);
    let high = bed.elements[5] - UNDER;
    if high > HIGH * 1.4 {
        return false;
    }
    let (n, half) = spread(high);
    let [x, z, u, v] = row;
    let length = js::hypot(&[u - x, v - z]);
    let (nx, nz) = ((v - z) / length, -(u - x) / length);
    let fits = |side: f64| {
        [0., 0.5, 1.].into_iter().all(|t| {
            [0.25, 0.6, 1.].into_iter().all(|out| {
                let r = side * mix(TOP, half, out);
                let level = mix(y, h, t) + OVER - UNDER - high * out;
                clear(mix(x, u, t) + nx * r, mix(z, v, t) + nz * r, level)
            })
        })
    };
    let sides = usize::from(fits(-1.)) + 2 * usize::from(fits(1.));
    if sides == 0 {
        return false;
    }
    let mut top = bed_of(ground, row, y, h, STONE_WIDTH);
    top.elements[5] = 0.61;
    top.elements[13] = (y + h) / 2. + 0.035;
    for k in [0, 2] {
        bed.elements[k] *= half / wide;
    }
    bed.elements[5] -= UNDER;
    bed.elements[13] -= UNDER / 2.;
    b.add(&BANKS[n * 4 + sides], slope_stone(&b.kit), &bed, 0x9c9386);
    draw_stone(b, &BANKS[STEPS * 4], top, row, y, h, edges);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 밑변은 높이만큼 벌어지고, 모양의 윗변은 언제나 자갈 밑의 너비와 같다.
    #[test]
    fn the_banks_keep_their_top_and_their_slope() {
        for i in 1..=42 {
            let high = f64::from(i) * 0.1;
            let (n, half) = spread(high);
            assert!((half * n as f64 / STEPS as f64 - TOP).abs() < 1e-9);
            let run = (half - TOP) / high;
            assert!((RUN - 1e-9..RUN + 0.9).contains(&run), "{high:.1} m: 1 : {run:.2}");
            for sides in 0..4 {
                let reach = |side: f32| BANKS[n * 4 + sides].vertices.iter().map(|v| v.position[0] * side).fold(0., f32::max) as f64 * 2. * half;
                let want = |on: bool| if on { half } else { TOP };
                assert!((reach(-1.) - want(sides & 1 != 0)).abs() < 1e-3 && (reach(1.) - want(sides & 2 != 0)).abs() < 1e-3);
            }
        }
    }
    /// 막힌 끝의 비탈은 위에서 자갈의 너비로 시작해 바깥으로만 내려가고, 면이 모두 밖을 본다.
    #[test]
    fn the_end_of_a_bank_falls_away() {
        for n in 1..=STEPS {
            let shape = &ENDS[n];
            for v in &shape.vertices {
                let [x, y, z] = v.position;
                assert!(y < 0. || z == -0.5, "윗변은 안쪽 끝에 있다");
                assert!((x.abs() - 0.5).abs() < 1e-6 || (x.abs() - 0.5 * n as f32 / STEPS as f32).abs() < 1e-6);
                let up = v.normal[1];
                assert!(up.is_finite() && (y < 0. || up > -1e-3));
            }
        }
    }
}
