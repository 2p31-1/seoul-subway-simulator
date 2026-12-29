//! 본선 옆을 길게 달리는 기지 인입선의 다리. 짧은 다리(`siding_map`)와 달리 250 m가 넘어 그리지 않았고, 평내에서는
//! 구내로 드는 두 선로가 저마다 1.27 km 비어 있었다. 역의 대피선은 장면이 따로 그리므로, 지도에서 두 끝이 땅 위의
//! 측선에 닿는데 그 표에는 없는 곳만 여기 적는다. 강매의 고양기지 인입선 둘은 본선들의 위를 넘는다(OSM layer 1, 본선은 0).
//! 넘는 높이, 본선에서 먼 곳의 높이, 기둥의 치수와 간격은 추정이다.
use super::clearance::Adjacent;
use super::geometry::Batch;
use crate::geom::{Geometry, Matrix4, Quaternion, v3};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::Mat;
use std::sync::Arc;

type P2 = [f64; 2];
/// 인입선의 다리가 드는 네모(x, z부터 x, z까지): 평내, 용문, 부발, 강매.
const LEADS: [[f64; 4]; 4] =
    [[22400., -9710., 23695., -9560.], [55500., 8850., 55760., 9000.], [47080., 33870., 47195., 34155.], [-10712., -4778., -10008., -4462.]];
/// 본선들의 위를 넘는 다리의 첫 점과, 넘는 동안의 거리(첫 점에서 잰 m). 지도에서 만나는 자리의 앞뒤로 8 m를 더했다.
/// 고양기지 인입선 407864117은 본선 넷, 405845149는 북쪽의 둘을 넘는다.
const OVER: [(P2, [f64; 2]); 2] = [([-10010.9, -4464.7], [439., 555.]), ([-10709.2, -4770.4], [337., 396.])];
/// 넘는 다리의 레일이 본선의 레일보다 높은 만큼. 강매 남쪽의 고가(`map::east`)와 같은 값이다.
pub const RISE: f64 = 7.2;
/// 본선의 상판과 나란히 붙어, 본선과 같은 높이로 달리는 거리.
pub const BESIDE: f64 = 14.;
/// 이보다 가까우면 본선과 같은 선로다. 평내의 인입선은 본선에서 5 m 남짓 떨어져 있다.
pub const SAME: f64 = 4.;
/// 기둥의 간격.
const PITCH: f64 = 25.;
/// 받침 높이에서 양옆 보의 밑면까지.
const UNDER: f64 = 0.9;

/// 본선의 고가 옆에 따로 선 긴 고가: 지도에 적힌 두 끝과, 두 끝이 모두 본선 옆인가. 가능의 교외선 두 선로와 덕정의 대피선 밖
/// 측선들이다. 250 m가 넘어 빠지면 그 끝에 이어진 짧은 다리도 높이를 알 길이 없어 함께 빠졌다. 가능에서는 본선과 같은 높이로
/// 나란하다(사진 26459). 덕정도 같다고 본 것과, 본선에서 먼 곳을 곧게 이은 높이는 추정이다.
const ASIDE: [([P2; 2], bool); 9] = [
    ([[5122.1, -20760.5], [5766.7, -20511.9]], false),
    ([[5124.1, -20756.1], [5763., -20510.4]], false),
    ([[5763., -20510.4], [5981.3, -19392.]], true),
    ([[5985.4, -19403.], [5817.5, -20366.3]], true),
    ([[7345.6, -31104.1], [7318.6, -31389.1]], true),
    ([[7354.7, -30902.3], [7392.9, -30490.7]], true),
    ([[7400.3, -30441.], [7353.5, -30863.3]], true),
    ([[7392.9, -30490.7], [7353.5, -30863.3]], true),
    ([[7356.2, -31016.], [7409.3, -30413.9]], true),
];
/// 그 고가의 끝이 이보다 가까운 본선의 높이에 놓인다. 가능의 분기기는 본선에서 15.2 m다.
pub const ASIDE_ROOM: f64 = 17.;

fn same(p: P2, q: P2) -> bool {
    js::hypot(&[p[0] - q[0], p[1] - q[1]]) < 0.05
}
/// 두 끝이 이것인 다리가 본선 옆에 따로 선 긴 고가이면, 두 끝이 모두 본선 옆인가.
pub fn aside(ends: [P2; 2]) -> Option<bool> {
    ASIDE.iter().find(|(own, _)| same(own[0], ends[0]) && same(own[1], ends[1])).map(|a| a.1)
}
/// 그런 고가의 끝인가.
pub fn aside_end(p: P2) -> bool {
    ASIDE.iter().any(|(own, _)| own.iter().any(|q| same(*q, p)))
}
/// `level`과 같되 `ASIDE_ROOM`까지 본선의 높이다.
pub fn aside_level(rail: f64, near: Adjacent, inside: f64) -> f64 {
    level(rail, Adjacent { distance: near.distance - (ASIDE_ROOM - BESIDE), height: near.height }, inside)
}
/// 이 자리의 `room` 안에 그런 고가가 있을 수 있는가. 굽은 고가는 두 끝의 네모에서 82 m까지 나간다.
pub fn near_aside(x: f64, z: f64, room: f64) -> bool {
    let within = |p: f64, a: f64, b: f64| p > js::min(a, b) - 90. - room && p < js::max(a, b) + 90. + room;
    ASIDE.iter().any(|([[a, b], [u, v]], _)| within(x, *a, *u) && within(z, *b, *v))
}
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
/// 첫 점이 `first`인 다리가 본선들을 넘는 동안의 거리.
pub fn crossing(first: P2) -> Option<[f64; 2]> {
    OVER.iter().find(|(p, _)| js::hypot(&[p[0] - first[0], p[1] - first[1]]) < 1.).map(|(_, s)| *s)
}
/// 본선을 넘는 다리의 높이. `at`은 첫 점에서 잰 거리, `crest`는 넘는 동안의 높이다. 두 끝까지 한 기울기로 내려오고,
/// 기울기가 바뀌는 자리는 그 길이의 1/8에 걸쳐 휜다.
pub fn climb(at: f64, long: f64, [from, to]: [f64; 2], [first, last]: [f64; 2], crest: f64) -> f64 {
    const BEND: f64 = 1. / 8.;
    let ease = |t: f64| {
        let steep = 1. / (1. - BEND);
        if t < BEND {
            steep * t * t / (2. * BEND)
        } else if t > 1. - BEND {
            1. - steep * (1. - t) * (1. - t) / (2. * BEND)
        } else {
            steep * (t - BEND / 2.)
        }
    };
    if at < from {
        mix(first, crest, ease(at / from))
    } else if at > to {
        mix(last, crest, ease((long - at) / (long - to)))
    } else {
        crest
    }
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
        assert!(is_lead([[-10010.9, -4464.7], [-10706.6, -4774.8]]));
        // 평내에서 밖으로 나가는 다리.
        assert!(!is_lead([[22407., -9614.], [23900., -9700.]]));
    }
    /// 넘는 동안은 높이가 같고, 두 끝에서는 닿는 선로의 높이이며, 전동차가 오르지 못할 만큼 급하지 않다.
    #[test]
    fn a_lead_over_the_mains_climbs_gently() {
        for (long, over) in [(786.3, OVER[0].1), (657.6, OVER[1].1)] {
            let y = |at: f64| climb(at, long, over, [14., 15.], 21.2);
            assert!((y(0.) - 14.).abs() < 1e-9 && (y(long) - 15.).abs() < 1e-9);
            assert!(over.iter().all(|s| y(*s) == 21.2));
            let mut last = 0.;
            for k in 0..long as i32 {
                let slope = y(f64::from(k) + 1.) - y(f64::from(k));
                assert!(slope.abs() < 0.036, "{k} m: {slope}");
                assert!(k == 0 || js::abs(slope - last) < 0.0015, "{k} m에서 꺾임");
                last = slope;
            }
        }
    }
}
