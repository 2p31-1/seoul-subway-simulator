//! 땅보다 조금 높은 옆 선로의 자갈 둑. 공용 받침은 0.64 m만 떠도 수직 옹벽이 되어, 나란한 본선과의 사이가
//! 도랑처럼 보였다. 여주역 앞의 사진 60997과 60999에서는 옆 선로가 저마다 자갈 비탈 위에 놓이고 그 사이는
//! 평평한 흙이다. 비탈의 기울기와 옹벽으로 바뀌는 높이는 추정이다.
use super::ballast::{BED_TONE, slope_stone, yard_stone};
use super::geometry::Batch;
use super::land::Surface;
use super::sidetrack_support::{STONE_WIDTH, WIDTH, bed_of};
use crate::geom::{BoxGeometry, Geometry};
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
/// 비탈의 높이가 `high`일 때 윗변의 몫(`STEPS`로 나눈 것)과 밑변의 반너비.
fn spread(high: f64) -> (usize, f64) {
    let n = js::max(1., js::floor(TOP / (TOP + RUN * high) * STEPS as f64));
    (n as usize, TOP * STEPS as f64 / n)
}

/// 선로 한 칸을 자갈 둑 위에 놓는다. 땅에 바로 놓이거나, 너무 높거나, 비탈이 설 자리가 양쪽에 다 없으면
/// 그리지 않고 거짓을 돌려준다. `clear`는 그 자리에 그 높이의 흙이 있어도 되는가이다.
pub fn draw_bank(b: &Batch, ground: &dyn Surface, row: [f64; 4], y: f64, h: f64, clear: &dyn Fn(f64, f64, f64) -> bool) -> bool {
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
    b.add(&BANKS[STEPS * 4], yard_stone(&b.kit), &top, BED_TONE);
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
}
