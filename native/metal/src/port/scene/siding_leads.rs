//! 본선 옆을 길게 달리는 기지 인입선의 다리. 짧은 다리(`siding_map`)와 달리 250 m가 넘어 그리지 않았고, 평내에서는
//! 구내로 드는 두 선로가 저마다 1.27 km 비어 있었다. 역의 대피선은 장면이 따로 그리므로, 지도에서 두 끝이 땅 위의
//! 측선에 닿는데 그 표에는 없는 곳만 여기 적는다. 강매의 고양기지 인입선은 본선을 넘는 높이를 몰라 뺐다.
//! 본선에서 먼 곳의 높이와 기둥의 치수, 간격은 추정이다.
use super::clearance::Adjacent;
use super::geometry::Batch;
use crate::geom::{Geometry, Matrix4, Quaternion, v3};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::Mat;
use std::sync::Arc;

type P2 = [f64; 2];
/// 인입선의 다리가 드는 네모(x, z부터 x, z까지): 평내, 용문, 부발.
const LEADS: [[f64; 4]; 3] = [[22400., -9710., 23695., -9560.], [55500., 8850., 55760., 9000.], [47080., 33870., 47195., 34155.]];
/// 본선의 상판과 나란히 붙어, 본선과 같은 높이로 달리는 거리.
pub const BESIDE: f64 = 14.;
/// 이보다 가까우면 본선과 같은 선로다. 평내의 인입선은 본선에서 5 m 남짓 떨어져 있다.
pub const SAME: f64 = 4.;
/// 기둥의 간격.
const PITCH: f64 = 25.;
/// 받침 높이에서 양옆 보의 밑면까지.
const UNDER: f64 = 0.9;

/// 두 끝이 모두 인입선의 네모 안인가.
pub fn is_lead(ends: [P2; 2]) -> bool {
    let within = |[x, z]: P2, [a, b, u, v]: [f64; 4]| (a..=u).contains(&x) && (b..=v).contains(&z);
    LEADS.iter().any(|r| ends.into_iter().all(|p| within(p, *r)))
}
/// 이 자리의 `room` 안에 인입선의 네모가 있는가. 다리를 하나씩 보기 전에 가려낸다.
pub fn around(x: f64, z: f64, room: f64) -> bool {
    LEADS.iter().any(|[a, b, u, v]| x > a - room && x < u + room && z > b - room && z < v + room)
}
/// 두 끝을 곧게 이은 높이 `rail`을, 본선 옆에서는 본선의 높이로 당긴다. `near`는 가까운 본선, `inside`는 다리의
/// 가까운 끝에서 잰 거리다. 끝에서는 닿는 선로의 높이 그대로다.
pub fn level(rail: f64, near: Adjacent, inside: f64) -> f64 {
    let close = 1. - smoothstep(BESIDE, BESIDE + 10., near.distance);
    mix(rail, near.height, close * smoothstep(0., 60., inside))
}
/// 다리의 길이에 대한 몫이 `part`인 토막의 뒤쪽 끝에 기둥이 서는가. 다리의 두 끝에는 서지 않는다.
pub fn stands(length: f64, [from, to]: [f64; 2]) -> bool {
    let n = js::ceil(length / PITCH);
    to < 1. - 1e-9 && js::floor(from * n + 1e-6) < js::floor(to * n + 1e-6)
}
/// `y`는 받침의 높이, `shape`는 한 변이 1 m인 상자다. 상판이 땅에 가까우면 기둥이 없다.
pub fn draw_pier(b: &Batch, shape: &Arc<Geometry>, [x, z]: P2, way: P2, y: f64, ground: f64) {
    let (top, head) = (y - UNDER, 0.62);
    if top - head < ground + 0.3 {
        return;
    }
    let (across, up) = (v3(way[1], 0., -way[0]), v3(0., 1., 0.));
    let turn = *Quaternion::default().set_from_rotation_matrix(*Matrix4::new().make_basis(across, up, v3(way[0], 0., way[1])));
    let block = |key: Mat, low: f64, high: f64, [w, l]: P2, color: u32| {
        b.add(shape, key, Matrix4::new().compose(v3(x, (low + high) / 2., z), turn, v3(w, high - low, l)), color);
    };
    block(Mat::CEMENT, top - head, top, [4.9, 1.7], 0xa8a59c);
    block(Mat::COLUMN, ground - 0.8, top - head, [1.5, 1.5], 0xa6a399);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 끝에서는 닿는 선로의 높이이고, 본선 옆에서는 본선의 높이이며, 멀면 곧게 잇는다.
    #[test]
    fn a_lead_keeps_to_the_level_of_the_main_beside_it() {
        let main = |distance: f64| Adjacent { distance, height: 60. };
        assert_eq!(level(52., main(6.), 0.), 52.);
        assert!(js::abs(level(52., main(6.), 60.) - 60.) < 1e-9);
        assert_eq!(level(52., main(30.), 300.), 52.);
        let between = level(52., main(19.), 300.);
        assert!(between > 52. && between < 60.);
    }
    /// 토막이 어떻게 나뉘어도 기둥의 수는 간격이 정한다.
    #[test]
    fn piers_stand_at_their_pitch() {
        for spans in [36, 60, 90] {
            let part = |i: i32| [f64::from(i) / f64::from(spans), f64::from(i + 1) / f64::from(spans)];
            let count = (0..spans).filter(|i| stands(600., part(*i))).count();
            assert_eq!(count, 23, "{spans}");
        }
    }
    #[test]
    fn only_bridges_inside_a_yard_are_leads() {
        assert!(is_lead([[22407., -9614.], [23002., -9658.]]));
        // 강매의 다리와, 평내에서 밖으로 나가는 다리.
        assert!(!is_lead([[-10011., -4465.], [-10707., -4775.]]) && !is_lead([[22407., -9614.], [23900., -9700.]]));
    }
}
