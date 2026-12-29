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
/// 비탈은 이보다 길게 이어질 때만 둔다. 칸마다 따로 고르면 높이가 문턱을 넘나드는 곳에서 한두 칸만 옹벽 사이로 튀어나온다(수원 북쪽의
/// 서쪽 바깥 측선, 29 m). 한 칸은 20 m를 넘지 않으므로 두 칸은 언제나 이보다 짧다. 추정.
const LEAST: f64 = 40.;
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
    if !draw_bank(b, ground, [x, z, u, v], y, y, clear, &|sides| sides, [Edge::Mound; 2]) {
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

/// 지도의 측선 칸들과, 칸마다 비탈이 설 수 있는 쪽. 왼쪽이 1, 오른쪽이 2이고, 칸의 첫 점에서 끝 점을 본 것이다.
pub struct Beds<'a> {
    /// 이 점에 닿는 칸들.
    pub joined: &'a dyn Fn([f64; 2]) -> Vec<[f64; 4]>,
    pub sides: &'a dyn Fn([f64; 4]) -> usize,
}
impl Beds<'_> {
    /// `last` 칸에서 `at`을 지나 나갈 때 `side` 쪽의 비탈이 더 이어지는 길이. `left`를 넘으면 더 보지 않는다.
    fn onward(&self, last: [f64; 4], at: [f64; 2], side: usize, left: f64) -> f64 {
        if left <= 0. {
            return 0.;
        }
        let rows = (self.joined)(at);
        // 막힌 끝은 `draw_end`가 비탈로 닫는다.
        if rows.iter().all(|row| *row == last) {
            return left;
        }
        let back = if [last[0], last[1]] == at { [last[2], last[3]] } else { [last[0], last[1]] };
        let on = rows.into_iter().filter(|row| *row != last).map(|row| {
            let [from, to] = [[row[0], row[1]], [row[2], row[3]]];
            let (own, next) = if from == at { (side, to) } else { (3 - side, from) };
            let long = js::hypot(&[row[2] - row[0], row[3] - row[1]]);
            // 두 선로가 모이는 점에서 되돌아 나가는 옆 가지는 이 비탈의 이음이 아니다.
            let ahead = (at[0] - back[0]) * (next[0] - at[0]) + (at[1] - back[1]) * (next[1] - at[1]) > 0.;
            if long < 0.01 || !ahead || (self.sides)(row) & own == 0 {
                return 0.;
            }
            long + self.onward(row, next, side, left - long)
        });
        on.fold(0., js::max)
    }
    /// `sides` 가운데 비탈이 `LEAST`보다 길게 이어지는 쪽. `part`는 칸에서 이 비탈이 차지하는 몫이다.
    pub fn lasting(&self, row: [f64; 4], [from, to]: [f64; 2], sides: usize) -> usize {
        let long = js::hypot(&[row[2] - row[0], row[3] - row[1]]) * (to - from);
        let lasts = |side: usize| {
            let ahead = if to == 1. { self.onward(row, [row[2], row[3]], side, LEAST - long) } else { 0. };
            let behind = if from == 0. { self.onward(row, [row[0], row[1]], 3 - side, LEAST - long) } else { 0. };
            long + ahead + behind >= LEAST
        };
        [1, 2].into_iter().filter(|side| sides & side != 0 && lasts(*side)).sum()
    }
}

/// 자갈 둑의 밑변, 그 높이와 넓은 밑변의 반너비, 비탈이 설 수 있는 쪽. 땅에 바로 놓이거나 너무 높으면 없다.
fn bank_of(ground: &dyn Surface, row: [f64; 4], y: f64, h: f64, clear: &dyn Fn(f64, f64, f64) -> bool) -> Option<(Matrix4, f64, f64, usize)> {
    let tall = bed_of(ground, row, y, h, WIDTH).elements[5];
    if tall <= 1.25 || tall - UNDER > HIGH {
        return None;
    }
    // 넓은 밑변이 기운 땅에서도 뜨지 않게 그 너비로 다시 잰다.
    let (_, wide) = spread(tall - UNDER);
    let bed = bed_of(ground, row, y, h, wide * 2.);
    let high = bed.elements[5] - UNDER;
    if high > HIGH * 1.4 {
        return None;
    }
    let (_, half) = spread(high);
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
    Some((bed, high, wide, usize::from(fits(-1.)) + 2 * usize::from(fits(1.))))
}
/// 이 칸에서 비탈이 설 수 있는 쪽. 이웃한 칸은 보지 않는다.
pub fn bank_sides(ground: &dyn Surface, row: [f64; 4], y: f64, h: f64, clear: &dyn Fn(f64, f64, f64) -> bool) -> usize {
    bank_of(ground, row, y, h, clear).map_or(0, |bank| bank.3)
}
/// 선로 한 칸을 자갈 둑 위에 놓는다. 땅에 바로 놓이거나, 너무 높거나, 비탈이 설 자리가 양쪽에 다 없으면
/// 그리지 않고 거짓을 돌려준다. `clear`는 그 자리에 그 높이의 흙이 있어도 되는가이고, `keep`은 설 수 있는 쪽 가운데 둘 쪽을
/// 고른다.
#[allow(clippy::too_many_arguments)]
pub fn draw_bank(b: &Batch, ground: &dyn Surface, row: [f64; 4], y: f64, h: f64, clear: &dyn Fn(f64, f64, f64) -> bool, keep: &dyn Fn(usize) -> usize, edges: [Edge; 2]) -> bool {
    let Some((mut bed, high, wide, sides)) = bank_of(ground, row, y, h, clear) else { return false };
    let sides = if sides == 0 { 0 } else { keep(sides) };
    if sides == 0 {
        return false;
    }
    let (n, half) = spread(high);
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
    /// 한두 칸짜리 비탈은 두지 않고, 길게 이어지는 것은 그대로 둔다. 칸이 거꾸로 적혀 있어도 같은 쪽을 따라간다.
    #[test]
    fn a_bank_goes_on_for_more_than_two_pieces() {
        // 15 m 칸 여섯. 셋째와 넷째는 지도에 거꾸로 적혀 있다.
        let row = |i: usize| {
            let [a, b] = [i as f64 * 15., (i + 1) as f64 * 15.];
            if i == 2 || i == 3 { [b, 0., a, 0.] } else { [a, 0., b, 0.] }
        };
        let turned = |i: usize, side: usize| if i == 2 || i == 3 { 3 - side } else { side };
        // 오른쪽에 비탈이 설 수 있는 칸들에서, 비탈이 남는 칸.
        let left = |open: &[usize]| -> Vec<usize> {
            let joined = |at: [f64; 2]| (0..6).map(row).filter(|r| [r[0], r[1]] == at || [r[2], r[3]] == at).collect::<Vec<_>>();
            let sides = |r: [f64; 4]| (0..6).find(|i| row(*i) == r && open.contains(i)).map_or(0, |i| turned(i, 2));
            let beds = Beds { joined: &joined, sides: &sides };
            open.iter().copied().filter(|i| beds.lasting(row(*i), [0., 1.], sides(row(*i))) == turned(*i, 2)).collect()
        };
        assert_eq!(left(&[2]), [0; 0]);
        assert_eq!(left(&[2, 3]), [0; 0]);
        assert_eq!(left(&[1, 2, 3]), [1, 2, 3]);
        assert_eq!(left(&[1, 3, 4]), [0; 0]);
        // 막힌 끝은 비탈로 닫히므로 짧아도 둔다.
        assert_eq!(left(&[0]), [0]);
        assert_eq!(left(&[4, 5]), [4, 5]);
    }
    /// 모이는 점에서 뒤로 갈라져 나가는 옆 가지의 비탈은 이 칸을 길게 하지 않는다.
    #[test]
    fn a_bank_does_not_turn_back_at_a_fork() {
        let alone = [0., 0., 15., 0.];
        let branch = [[15., 0., 0., 5.], [0., 5., -15., 10.], [-15., 10., -30., 15.]];
        let rows = [[-15., 0., 0., 0.], alone, [15., 0., 30., 0.], branch[0], branch[1], branch[2]];
        let joined = |at: [f64; 2]| rows.into_iter().filter(|r| [r[0], r[1]] == at || [r[2], r[3]] == at).collect::<Vec<_>>();
        let sides = |r: [f64; 4]| if r == alone || branch.contains(&r) { 3 } else { 0 };
        let beds = Beds { joined: &joined, sides: &sides };
        assert_eq!(beds.lasting(alone, [0., 1.], 3), 0);
        assert_eq!(beds.lasting(branch[0], [0., 1.], 3), 3);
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
