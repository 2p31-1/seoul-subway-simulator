//! 역 밖의 땅 위에서 본선과 부본선 사이의 자갈. 노반의 슬래브는 선로마다 따로 깔려, 사이가 벌어지면
//! 슬래브의 옆면이 드러난 도랑이 된다. 병점 남쪽의 운전실 영상(ABSAeSrvsG8 2370~2382초)에서는 나란한
//! 네 선로가 턱도 도랑도 없는 한 노반 위에 있다. 다른 역에도 그렇다고 본 것은 추정이다.
use super::geometry::Batch;
use super::mapped_roads::mapped_axes;
use super::platform_bed::{lay, roads};
use super::stations::neighbour::{Neighbour, neighbour_roads};
use super::turnout::platform_end;
use crate::course::Course;
use crate::js;

/// 이보다 멀면 저마다의 노반으로 본다(추정).
const WIDEST: f64 = 12.;
/// 선로의 자갈 비탈 밑으로 들어가는 자리와, 슬래브(-0.35 m)를 덮는 높이.
const UNDER: f64 = 1.64;
const TOP: f64 = -0.335;

/// 경의중앙선과 경춘선은 `loop_fill`이 깔고, 4호선의 틈에는 풀이 있다(w82nya1_t0c 0초).
fn shares(c: &Course) -> bool {
    ["K1", "Kd", "Kh", "Ki"].iter().any(|k| c.line.code.starts_with(k))
}
/// 자갈을 깔 이웃한 두 선로(`roads`의 번호). `near`는 그 둘레의 다른 노선이다.
fn pairs(c: &Course, a: f64, z: f64, near: &[Neighbour]) -> Vec<[usize; 2]> {
    let mid = (a + z) / 2.;
    if !shares(c) || mapped_axes(c, mid).next().is_some() {
        return vec![];
    }
    let at = [a, mid, z];
    let ends = at.map(|d| roads(c, &[], d));
    if ends.iter().any(|r| r.len() != ends[1].len()) {
        return vec![];
    }
    let mut order: Vec<usize> = (0..ends[1].len()).collect();
    order.sort_by(|i, j| ends[1][*i][0].total_cmp(&ends[1][*j][0]));
    order.dedup_by(|j, i| js::abs(ends[1][*j][0] - ends[1][*i][0]) < 0.5);
    let level = |p: &[usize]| {
        ends.iter().zip(at).all(|(r, d)| {
            let ([l, low], [x, high]) = (r[p[0]], r[p[1]]);
            // 사이에서 내려가거나 올라가는 다른 노선의 길은 덮지 않는다.
            let crossed = near.iter().any(|n| (l..x).contains(&n.axis(c, d)) && js::abs(n.rise(c, d) - low) > 0.3);
            x - l > 2. * UNDER + 0.1 && x - l < WIDEST && js::abs(high - low) < 0.3 && !crossed
        })
    };
    order.windows(2).filter(|p| level(p)).map(|p| [p[0], p[1]]).collect()
}
/// 승강장의 바닥은 역이 깐다.
pub fn loop_bed(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let st = c.nearest((a + z) / 2.);
    let (mut a, mut z) = (a, z);
    if !st.absent {
        let [from, to] = [-1., 1.].map(|side| platform_end(c, st, side));
        if a < from { z = js::min(z, from) } else { a = js::max(a, to) }
    }
    if z - a < 0.1 {
        return;
    }
    for pair in pairs(c, a, z, &neighbour_roads(c, a, z)) {
        lay(b, a, z, &[], pair, [UNDER, TOP]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::Database;

    /// 슬래브(양쪽 2.52 m)가 서로 닿지 않게 벌어진 본선과 부본선 사이에는 자갈이 있다.
    #[test]
    fn no_ditch_opens_between_a_main_and_its_loop() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for name in ["연천", "창동", "도봉산"] {
            let mut open = 0;
            for c in db.trunk("K1") {
                let Some(st) = c.stations.iter().find(|s| s.stop.name == name) else { continue };
                for side in [-1., 1.] {
                    for u in 1..20 {
                        let d = platform_end(&c, st, side) + side * 8. * f64::from(u);
                        let mut x: Vec<f64> = roads(&c, &[], d).iter().map(|r| r[0]).collect();
                        x.sort_by(f64::total_cmp);
                        let wide = x.windows(2).filter(|w| w[1] - w[0] > 5.1 && w[1] - w[0] < WIDEST - 1.).count();
                        let laid = pairs(&c, d - 4., d + 4., &[]).len();
                        assert!(laid >= wide, "{name} {} {d}: {x:?}, 자갈 {laid}", c.dir);
                        open += wide;
                    }
                }
            }
            assert!(open > 0, "{name}");
        }
    }

    /// 4호선의 본선과 부본선 사이에는 풀이 그대로 있다.
    #[test]
    fn the_grass_of_line_four_stays() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for c in db.trunk("K4") {
            assert!(c.stations.iter().all(|s| pairs(&c, s.d + 150., s.d + 158., &[]).is_empty()));
        }
    }
}
