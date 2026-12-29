//! 수원 북쪽에서 경부 본선이 급행의 두 선로(3번과 8번)와 갈라지는 분기기. 본선은 줄기의 선로들 사이에 있어, 측선을 바깥 선로에
//! 붙이는 `yard_joins::follow`가 여기서는 이음을 찾지 못한다. 갈라지는 자리에서 배경 선로의 첫 칸까지를 본선의 중심선대로 놓는다.
//! 벌어지는 곡선과 그 시작은 급행 선로의 중심선을 본선에 맞춘 추정이다(l1.rs의 `four`).
use super::sidetrack_support::RAIL_TOP;
use super::way::{far_siding_at, siding_at};
use super::yard_joins::{Join, project};
use crate::course::Course;
use crate::js;
use crate::lines::mix;
use crate::material::WEB_LOOK;
use crate::seoul::map::l1::{SUWON_FORKS, mains_to_suwon, reference};
use crate::seoul::trunk::beside_view;

/// 본선의 하행과 상행을 배경 선로가 이어받는 지도의 마디(OSM 770793171, 477092659). 옆 선로와 3.3 m, 2.9 m 벌어져 있다.
const NODES: [[f64; 2]; 2] = [[1751.7, 32911.1], [1680.6, 32749.7]];
/// 역에서 하행으로 잰 그 마디의 거리보다 조금 북쪽. 배경 선로로 놓는 본선이 여기서 시작한다.
pub const FROM: [f64; 2] = [-411.5, -587.];
/// 이음의 점 사이.
const STEP: f64 = 4.;

struct Leads(Vec<Join>);
/// 두 이음. 줄기의 기준 선형에만 있고, 다른 열차의 장면도 그 선형에서 그린다.
pub fn leads(c: &Course) -> &[Join] {
    if WEB_LOOK || c.line.code != "K1S" || !c.line.shared || !reference(c) {
        return &[];
    }
    &c.memo.peek(|| Leads([0, 1].map(|k| lead(c, k)).into_iter().collect::<Option<_>>().unwrap_or_default())).0
}
fn inner(c: &Course, d: f64, k: usize) -> f64 {
    if k == 0 { siding_at(c, d) } else { far_siding_at(c, d) }
}
fn lead(c: &Course, k: usize) -> Option<Join> {
    let st = c.stations.iter().find(|s| s.stop.code == "P155")?;
    let [x, z] = NODES[k];
    let (from, to) = (st.d + SUWON_FORKS[k], project(c, x, z, st.d + FROM[k]).d);
    // 서울 급행의 하행도 기준 선형이지만, 거기서는 줄기가 그린다.
    if beside_view(c, from).is_some() {
        return None;
    }
    let steps = js::ceil((to - from) / STEP);
    let points = js::through(0., steps, 1.).map(|i| mix(from, to, i / steps)).map(|d| Some([d, mains_to_suwon(c, d)?[k]]));
    let mut points: Vec<[f64; 2]> = points.collect::<Option<_>>()?;
    points[0][1] = inner(c, from, k);
    // 하행 본선은 3번의 오른쪽으로, 상행 본선은 8번의 왼쪽으로 갈라진다. 배경 선로의 받침은 레일의 0.58 m 밑에 놓인다.
    let side = if k == 0 { 1. } else { -1. };
    Some(Join { points, rise: [0., RAIL_TOP - 0.58], side, between: false, merges: true, meets: [false, true], wired: true, decks: vec![] })
}
/// 이음이 이 둘 가운데 하나이면, 그것이 갈라져 나온 급행 선로의 자리.
pub fn road(c: &Course, join: &Join, d: f64) -> Option<f64> {
    leads(c).iter().position(|j| j == join).map(|k| inner(c, d, k))
}
/// 배경 선로의 이 끝을 두 이음이 넘겨받는가.
pub fn meets(x: f64, z: f64) -> bool {
    !WEB_LOOK && NODES.iter().any(|[a, b]| js::hypot(&[a - x, b - z]) < 1.)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::yard_joins::join_offset;
    use crate::seoul::network::Database;

    /// 두 이음은 급행의 선로 위에서 시작해, 배경 선로의 칸이 시작하는 마디에서 끝난다. 끝에서는 두 선로가 크로싱을 지나 있다.
    #[test]
    fn the_mains_leave_the_express_roads_north_of_suwon_without_a_gap() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1S");
        let yards = crate::seoul::pack::yards();
        assert_eq!(leads(&c).len(), 2);
        for join in leads(&c) {
            let ([first, _], [last, end]) = (join.points[0], join.points[join.points.len() - 1]);
            let apart = |d: f64| js::abs(join_offset(join, d) - road(&c, join, d).unwrap());
            println!("{:+}: {:.1} m, 떠나고 4 m 뒤 {:.3} m, 끝 {:.2} m", join.side, last - first, apart(first + 4.), apart(last));
            assert!(apart(first + 4.) < 0.05 && apart(last) > 1.7, "{} {}", apart(first + 4.), apart(last));
            // 마디는 중심선에서 0.3 m 안이고, 칸의 끝은 중심선으로 옮겨 그린다(wide_yards.rs의 `onto_suwon_mains`).
            let p = c.place(last, end * c.layout_sign(last), 0.);
            let near = |x: f64, z: f64| js::hypot(&[x - p.x, z - p.z]) < 0.3;
            assert!(yards.values().flat_map(|r| r.iter()).any(|r| near(r[0], r[1]) || near(r[2], r[3])), "{:+}", join.side);
        }
    }
}
