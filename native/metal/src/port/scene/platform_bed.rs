//! 지상역의 승강장 구간에서 나란한 두 선로 사이의 자갈. 역 밖에서는 노반의 슬래브(±2.52 m)가 이
//! 틈을 닫지만, 역 안에서는 선로마다 ±1.93 m의 자갈만 깔려 사이가 땅까지 뚫려 보인다.
use super::ballast::ballast;
use super::geometry::*;
use super::stations::neighbour::{Neighbour, neighbour_roads};
use super::way::{gap_at, side_roads};
use crate::course::Course;
use crate::geom::*;
use crate::js;

/// 이보다 멀면 사이에 승강장이 있을 수 있다(양쪽 한계 1.6 m와 섬식 승강장의 너비).
const WIDEST: f64 = 6.;
/// 선로의 자갈 자락(1.93 m, -0.414 m) 밑으로 들어가는 자리와 높이.
const UNDER: f64 = 1.8;
const TOP: f64 = -0.425;

/// `d`에 있는 선로의 자리와 높이.
fn roads(c: &Course, others: &[Neighbour], d: f64) -> Vec<[f64; 2]> {
    let mut list = vec![[0., 0.], [gap_at(c, d), c.beside(d)]];
    list.extend(side_roads(c, d).map(|x| [x, 0.]));
    list.extend(others.iter().map(|r| [r.axis(c, d), r.rise(c, d)]));
    list
}
/// 자갈을 깔 이웃한 두 선로(`roads`의 번호).
fn open_pairs(c: &Course, a: f64, z: f64, others: &[Neighbour]) -> Vec<[usize; 2]> {
    let ends = [a, (a + z) / 2., z].map(|d| roads(c, others, d));
    if ends.iter().any(|r| r.len() != ends[1].len()) {
        return vec![];
    }
    let mut order: Vec<usize> = (0..ends[1].len()).collect();
    order.sort_by(|i, j| ends[1][*i][0].total_cmp(&ends[1][*j][0]));
    order.dedup_by(|j, i| js::abs(ends[1][*j][0] - ends[1][*i][0]) < 0.5);
    let near = |p: &[usize]| {
        ends.iter().all(|r| {
            let ([l, low], [x, high]) = (r[p[0]], r[p[1]]);
            x - l > 2. * UNDER && x - l < WIDEST && js::abs(high - low) < 0.3
        })
    };
    order.windows(2).filter(|p| near(p)).map(|p| [p[0], p[1]]).collect()
}
pub fn platform_bed(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    // 옆 노선의 장면에서는 줄기의 장면이 이미 깐다.
    let mut others = if b.part { vec![] } else { neighbour_roads(c, a, z) };
    others.retain(|r| r.a <= a && r.z >= z);
    let others = &others[..];
    for [i, j] in open_pairs(c, a, z, others) {
        let pair = |d: f64| {
            let r = roads(c, others, d);
            [r[i], r[j]]
        };
        let half = |d: f64| {
            let [l, r] = pair(d);
            (r[0] - l[0]) / 2. - UNDER
        };
        let own = half((a + z) / 2.);
        let centre = |d: f64| {
            let [l, r] = pair(d);
            (l[0] + r[0]) / 2.
        };
        let rise = |d: f64, x: f64, y: f64| {
            let [l, r] = pair(d);
            y + l[1] + (r[1] - l[1]) * (0.5 + 0.5 * x / own)
        };
        let stretch = |d: f64| half(d) / own;
        let form = Sweep { shift: Some(&centre), stretch: Some(&stretch), height: Some(&rise), ..Sweep::default() };
        b.sweep_with(ballast(&b.kit), a, z, &[P(-own, TOP), P(own, TOP)], 0xb9b2a4, 1.48, 2., form);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::{Database, departure_of};

    /// 바깥 승강장 역은 두 선로 사이가 비어 있고, 섬식 승강장 역은 승강장이 있다.
    #[test]
    fn only_roads_without_a_platform_between_share_a_bed() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure_of(&db, "Kf");
        let c = Course::new(&plan.line, 1., &tracks);
        let mut seen = [0, 0];
        for st in c.stations.iter().filter(|st| st.outside && !st.absent && st.siding.is_none()) {
            let shared = open_pairs(&c, st.d - 4., st.d + 4., &[]).contains(&[0, 1]);
            let island = st.side > 0.;
            assert!(!(shared && island), "{}", st.stop.name);
            seen[usize::from(shared)] += 1;
        }
        assert!(seen[0] > 0 && seen[1] > 5, "{seen:?}");
    }
}
