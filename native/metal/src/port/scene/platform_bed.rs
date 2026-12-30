//! 지상역의 승강장 구간에서 나란한 두 선로 사이의 자갈. 역 밖에서는 노반의 슬래브(±2.52 m)가 이
//! 틈을 닫지만, 역 안에서는 선로마다 ±1.93 m의 자갈만 깔려 사이가 땅까지 뚫려 보인다.
use super::ballast::ballast;
use super::incheon2_track::slab_line;
use super::geometry::*;
use super::goldline_tunnel::goldline_open_slab;
use super::stations::mainline_islands::beside_low_island;
use super::stations::neighbour::{Neighbour, neighbour_roads};
use super::way::{gap_at, side_roads};
use crate::course::Course;
use crate::geom::*;
use crate::js;
use crate::material::{Mat, WEB_LOOK};

/// 이보다 멀면 사이에 승강장이 있을 수 있다(양쪽 한계 1.6 m와 섬식 승강장의 너비).
const WIDEST: f64 = 6.;
/// 양평과 용문의 낮은 섬이 놓인 틈. 섬은 이 자갈 위에 서고, 섬이 끝난 곳에서는 자갈이 보인다.
const LOW_ISLAND: f64 = 13.;
/// 낮은 섬의 끝에서 전철 승강장의 끝까지보다 길다(양평 약 140 m).
const BEYOND: f64 = 160.;
/// 선로의 자갈 비탈 밑으로 들어가는 자리와, 슬래브(-0.35 m)와 역의 어두운 콘크리트 바닥(-0.41 m)을 덮는
/// 높이. 역 밖(`loop_bed`)과 같아야 승강장 끝에 턱이 지지 않는다.
pub(super) const UNDER: f64 = 1.64;
pub(super) const TOP: f64 = -0.335;

/// `d`에 있는 선로의 자리와 높이.
pub(super) fn roads(c: &Course, others: &[Neighbour], d: f64) -> Vec<[f64; 2]> {
    let mut list = vec![[0., 0.], [gap_at(c, d), c.beside(d)]];
    list.extend(side_roads(c, d).map(|x| [x, 0.]));
    list.extend(others.iter().map(|r| [r.axis(c, d), r.rise(c, d)]));
    list
}
/// 왼쪽부터 늘어놓은 선로의 번호. 겹친 선로는 앞 번호만 남긴다. 대피선이 없는 역에서는 그 자리가 본선과
/// 같은데, -0.0이라 본선보다 앞에 오기도 한다.
pub(super) fn across(roads: &[[f64; 2]]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..roads.len()).collect();
    order.retain(|&i| (0..i).all(|j| js::abs(roads[j][0] - roads[i][0]) >= 0.5));
    order.sort_by(|i, j| roads[*i][0].total_cmp(&roads[*j][0]));
    order
}
/// 자갈을 깔 이웃한 두 선로(`roads`의 번호).
fn open_pairs(c: &Course, a: f64, z: f64, others: &[Neighbour]) -> Vec<[usize; 2]> {
    let ends = [a, (a + z) / 2., z].map(|d| roads(c, others, d));
    if ends.iter().any(|r| r.len() != ends[1].len()) {
        return vec![];
    }
    let order = across(&ends[1]);
    let near = |p: &[usize]| {
        ends.iter().zip([a, (a + z) / 2., z]).all(|(r, d)| {
            let ([l, low], [x, high]) = (r[p[0]], r[p[1]]);
            let gap = x - l;
            let island = || {
                let middle = c.place(d, (l + x) / 2. * c.layout_sign(d), 0.);
                gap < LOW_ISLAND && beside_low_island(middle.x, middle.z, BEYOND)
            };
            gap > 2. * UNDER && (gap < WIDEST || island()) && js::abs(high - low) < 0.3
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
    for pair in open_pairs(c, a, z, others) {
        lay(b, a, z, others, pair, [UNDER, TOP]);
    }
}
/// 이웃한 두 선로(`roads`의 번호) 사이의 자갈. 선로 중심에서 `under`만큼 떨어진 데서 시작한다.
pub(super) fn lay(b: &Batch, a: f64, z: f64, others: &[Neighbour], [i, j]: [usize; 2], [under, top]: [f64; 2]) {
    let c = &*b.course;
    let pair = |d: f64| {
        let r = roads(c, others, d);
        [r[i], r[j]]
    };
    let half = |d: f64| {
        let [l, r] = pair(d);
        (r[0] - l[0]) / 2. - under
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
    // 양촌은 두 선로 사이도 콘크리트 바닥이다(사진 45541, 45544).
    let open_slab = goldline_open_slab(c, (a + z) / 2.);
    let (key, tone) = if open_slab { (Mat::CEMENT, 0x9d9b99) } else { (ballast(&b.kit), 0xb9b2a4) };
    b.sweep_with(key, a, z, &[P(-own, top), P(own, top)], tone, 1.48, 2., form);
}
/// 지상역의 선로가 자갈 위에 놓이는가. 공항철도는 영종 사진 6800·6802·6710, 안산선은 신길온천
/// 사진 3007에서 보았고 같은 노선의 다른 역은 추정이다. 콘크리트 슬래브에 레일을 붙인 노선은 아니다.
pub fn gravelled(c: &Course, code: &str) -> bool {
    let rail = ["K1", "Kc", "Kd", "Ke", "Kf", "Kh"].iter().any(|k| c.line.code.starts_with(k));
    let ansan = c.line.code == "K4" && ("443"..="456").contains(&code);
    !WEB_LOOK && (rail || ansan) && !slab_line(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::{Database, departure_of};

    /// 양평과 용문에서는 낮은 섬이 끝난 너머까지 본선과 승강장 선로 사이에 자갈이 있다.
    #[test]
    fn the_gaps_of_the_low_islands_are_filled() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for c in db.trunk("Kc") {
            for name in ["양평", "용문"] {
                let st = c.stations.iter().find(|s| s.stop.name == name).unwrap();
                for u in [-95., 0., 95.] {
                    let d = st.d + u;
                    let list = roads(&c, &[], d);
                    let wide = open_pairs(&c, d - 4., d + 4., &[]).into_iter().filter(|[i, j]| list[*j][0] - list[*i][0] > WIDEST).count();
                    println!("{name} {} {u}: {list:?}, 넓은 틈 {wide}", c.dir);
                    assert!(wide > 0, "{name} {} {u}: {list:?}", c.dir);
                }
            }
        }
    }

    /// 본선과 겹친 대피선은 본선의 번호로 남는다.
    #[test]
    fn a_loop_on_the_main_keeps_the_number_of_the_main() {
        assert_eq!(across(&[[0., 0.], [4.15, 0.], [-0., 0.], [4.15, 0.]]), [0, 1]);
        assert_eq!(across(&[[0., 0.], [4.15, 0.], [-5., 0.], [9.15, 0.]]), [2, 0, 1, 3]);
    }

    /// 바깥 승강장 역은 두 선로 사이가 비어 있고, 섬식 승강장 역은 승강장이 있다.
    #[test]
    fn only_roads_without_a_platform_between_share_a_bed() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure_of(&db, "Kf");
        let c = Course::new(&plan.line, 1., &tracks);
        let mut seen = [0, 0];
        let mut found = vec![];
        for st in c.stations.iter().filter(|st| st.outside && !st.absent && st.siding.is_none()) {
            // 옆선이 없는 역에서는 `roads`에 같은 자리의 선로가 겹친다. 번호가 아니라 자리로 견준다.
            let list = roads(&c, &[], st.d);
            let at = |i: usize, x: f64| js::abs(list[i][0] - x) < 0.5;
            let gap = list[1][0];
            let pairs = open_pairs(&c, st.d - 4., st.d + 4., &[]);
            let shared = pairs.iter().any(|&[i, j]| at(i, 0.) && at(j, gap) || at(i, gap) && at(j, 0.));
            found.push(format!("{} {}: {list:?}, {pairs:?}", st.stop.name, st.side));
            let island = st.side > 0.;
            assert!(!(shared && island), "{}", st.stop.name);
            seen[usize::from(shared)] += 1;
        }
        assert!(seen[0] > 0 && seen[1] > 5, "{seen:?}\n{}", found.join("\n"));
    }
}
