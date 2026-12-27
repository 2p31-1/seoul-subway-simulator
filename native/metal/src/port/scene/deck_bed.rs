//! 한 고가 위에서 본선과 부본선 사이의 자갈(4호선과 수인분당선). 콘크리트 판은 선로마다 따로 깔려,
//! 사이가 벌어지면 0.8 m 아래의 상판이 도랑처럼 드러난다. 한 상판 위의 선로는 한 자갈 위에
//! 있다고 보았다. 이 고가를 위에서 본 사진이나 영상은 없어 추정이다.
use super::ballast::ballast;
use super::geometry::{Batch, P, Sweep};
use super::mapped_roads::mapped_axes;
use super::platform_bed::roads;
use super::stations::neighbour::{Neighbour, neighbour_roads};
use super::turnout::platform_end;
use crate::course::Course;
use crate::js;

/// 선로의 자갈 비탈 밑으로 들어가는 자리와, 판(-0.35 m)을 덮는 높이.
const UNDER: f64 = 1.64;
const TOP: f64 = -0.335;
/// 분기기 가까이에서는 사이가 빨리 벌어지므로 이 길이로 나누어 깐다.
const STEP: f64 = 4.;

/// 자갈을 깔 이웃한 두 선로(`roads`의 번호). 0과 1이 본선이고, 두 본선 사이는 판이 닫는다.
fn pairs(c: &Course, a: f64, z: f64, near: &[Neighbour]) -> Vec<[usize; 2]> {
    let mid = (a + z) / 2.;
    if !(c.line.code.starts_with("K4") || c.line.code.starts_with("Kd")) || mapped_axes(c, mid).next().is_some() {
        return vec![];
    }
    let at = [a, mid, z];
    let ends = at.map(|d| roads(c, &[], d));
    if ends.iter().any(|r| r.len() != ends[1].len()) {
        return vec![];
    }
    let mut order: Vec<usize> = (0..ends[1].len()).collect();
    order.sort_by(|i, j| ends[1][*i][0].total_cmp(&ends[1][*j][0]));
    // 본선에 아직 붙어 있는 부본선은 본선으로 센다.
    order.dedup_by(|j, i| {
        let one = js::abs(ends[1][*j][0] - ends[1][*i][0]) < 0.5;
        if one { *i = (*i).min(*j) }
        one
    });
    let open = |p: &[usize]| {
        let spread = ends.iter().map(|r| r[p[1]][0] - r[p[0]][0]);
        spread.fold(0., js::max) > 2. * UNDER + 0.1
            && ends.iter().zip(at).all(|(r, d)| {
                let ([l, low], [x, high]) = (r[p[0]], r[p[1]]);
                js::abs(high - low) < 0.3 && !near.iter().any(|n| (l..x).contains(&n.axis(c, d)))
            })
    };
    order.windows(2).filter(|p| p[0].max(p[1]) > 1 && open(p)).map(|p| [p[0], p[1]]).collect()
}
/// 승강장의 바닥은 역이 깐다.
pub fn deck_bed(b: &Batch, a: f64, z: f64) {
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
    let near = neighbour_roads(c, a, z);
    let n = js::ceil((z - a) / STEP);
    let l = (z - a) / n;
    for i in js::range(0., n) {
        let [a, z] = [a + i * l, a + (i + 1.) * l];
        for [p, q] in pairs(c, a, z, &near) {
            let at = |d: f64| {
                let r = roads(c, &[], d);
                [r[p], r[q]]
            };
            let half = |d: f64| {
                let [l, r] = at(d);
                js::max(0.02, (r[0] - l[0]) / 2. - UNDER)
            };
            let own = half((a + z) / 2.);
            let centre = |d: f64| {
                let [l, r] = at(d);
                (l[0] + r[0]) / 2.
            };
            let rise = |d: f64, x: f64, y: f64| {
                let [l, r] = at(d);
                y + l[1] + (r[1] - l[1]) * (0.5 + 0.5 * x / own)
            };
            let stretch = |d: f64| half(d) / own;
            let form = Sweep { shift: Some(&centre), stretch: Some(&stretch), height: Some(&rise), ..Sweep::default() };
            b.sweep_with(ballast(&b.kit), a, z, &[P(-own, TOP), P(own, TOP)], 0xb9b2a4, 1.48, 2., form);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::Database;

    /// 상록수의 앞뒤에서 판(양쪽 2.42~2.52 m)이 서로 닿지 않는 본선과 부본선 사이는 모두 덮인다.
    #[test]
    fn no_ditch_opens_on_the_viaduct_of_line_four() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut open = 0;
        for c in db.trunk("K4") {
            let st = c.stations.iter().find(|s| s.stop.name == "상록수").unwrap();
            for side in [-1., 1.] {
                for u in 1..50 {
                    let d = platform_end(&c, st, side) + side * STEP * f64::from(u);
                    let mut x: Vec<[f64; 2]> = roads(&c, &[], d).iter().enumerate().map(|(i, r)| [r[0], i as f64]).collect();
                    x.sort_by(|p, q| p[0].total_cmp(&q[0]));
                    let wide = x.windows(2).filter(|w| w[1][0] - w[0][0] > 4.9 && w[0][1].max(w[1][1]) > 1.).count();
                    assert!(pairs(&c, d - STEP / 2., d + STEP / 2., &[]).len() >= wide, "{} {d}: {x:?}", c.dir);
                    open += wide;
                }
            }
        }
        assert!(open > 0);
    }
}
