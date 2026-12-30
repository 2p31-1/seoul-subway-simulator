//! 2호선과 신정지선의 장면에서 신도림과 구로 사이를 지나는 1호선의 선로. 지도의 배경 선로를 1호선의 기준 선형과 같은 높이에 놓고,
//! 나란한 여섯 선로를 한 둑(`airport_beside::Bank`)으로 받친다. 전에는 배경 선로가 땅을 따라 1호선의 장면보다 4 m쯤 낮았고, 그 밑을
//! 지나는 공원로의 굴도 그만큼 깊었다. 자리는 지도의 것을 그대로 쓴다. 열차는 그리지 않는다.
//!
//! 1호선의 레일 높이 자체가 추정이다. 신도림의 승강장 옆과 구로의 구내는 건드리지 않고 그 사이만 올린다.
use super::airport_beside::{Spot, Stretch};
use super::sidetrack_support::RAIL_TOP;
use super::yard_joins::on_course;
use crate::course::Course;
use crate::js;
use crate::material::WEB_LOOK;
use std::sync::Arc;

/// 신도림에서 구로 쪽으로 잰, 1호선의 높이를 그대로 지키는 구간. 공원로는 493 m에 있다. 구로 쪽의 끝은 선로들이 구내로 갈라지기
/// 시작하는 자리다. 두 끝은 추정이다.
const HELD: [f64; 2] = [290., 620.];
/// 그 밖에서 땅으로 내려가는 비탈. 추정이다.
const RAMP: f64 = 0.03;
/// 비탈이 땅 밑으로 다 들어가는 데까지. 여기서는 노반이 땅보다 낮아(셈) 배경 선로가 땅을 따르므로, 둘 가운데 높은 쪽을 고르면 턱 없이
/// 이어진다.
const SPAN: [f64; 2] = [80., 850.];
/// 하행 선로에서 옆으로 이 안에 있는 선로. 올리는 선로는 25 m까지 떨어져 있다(셈).
const ACROSS: f64 = 32.;
/// 위의 구간이 다 드는 상자: x와 z의 두 끝.
const AROUND: [[f64; 2]; 2] = [[-8_450., -7_745.], [6_365., 6_925.]];
/// `Stretch::origin`.
const ORIGIN: [f64; 2] = [-8_100., 6_660.];

/// 배경으로 그리는 1호선의 기준 선형. 2호선과 신정지선에만 있다.
pub fn line(c: &Course) -> Option<&Arc<Course>> {
    if WEB_LOOK {
        return None;
    }
    let home = c.track.lane.as_ref().map_or(c, |lane| &*lane.course);
    home.track.line_one.as_ref()?.courses().first()
}
fn middle(o: &Course) -> Option<f64> {
    o.stations.iter().find(|s| s.stop.name == "신도림").map(|s| s.d)
}
/// 1호선에서 본 자리. `t`는 신도림에서 구로 쪽으로 간 거리다.
pub fn on_line(c: &Course, x: f64, z: f64) -> Option<Spot<'_>> {
    let [across, along] = AROUND;
    if !(across[0]..across[1]).contains(&x) || !(along[0]..along[1]).contains(&z) {
        return None;
    }
    let course = line(c)?;
    let [d, q] = on_course(course, x, z)?;
    let t = (d - middle(course)?) * course.dir;
    ((SPAN[0]..SPAN[1]).contains(&t) && js::abs(q) < ACROSS).then_some(Spot { course, d, x: q, t })
}
/// 1호선의 거리 `d`에서 여섯 선로의 노반(`SideTrack::y`).
fn level(o: &Course, d: f64) -> f64 {
    let Some(own) = middle(o) else { return f64::NEG_INFINITY };
    let t = (d - own) * o.dir;
    let held = js::max(HELD[0], js::min(HELD[1], t));
    o.frame(own + held * o.dir).y - RAIL_TOP - RAMP * js::abs(t - held)
}
/// 이 자리를 지나는 1호선의 노반 높이. 땅보다 낮으면 선로는 땅을 따른다.
pub fn bed(c: &Course, x: f64, z: f64) -> Option<f64> {
    on_line(c, x, z).map(|p| level(p.course, p.d))
}
/// 여섯 선로를 함께 받치는 둑.
pub fn stretch(c: &Course) -> Option<Stretch> {
    let course = line(c)?.clone();
    let middle = middle(&course)?;
    Some(Stretch { course, middle, span: SPAN, around: AROUND, origin: ORIGIN, station: false, on: on_line, bed: level })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::Database;

    /// 1호선의 선형은 2호선과 신정지선에만 달려 있고, 구간은 상자 안에 다 든다.
    #[test]
    fn only_line_two_knows_line_one_west_of_sindorim() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for key in ["K1", "K1S", "K3"] {
            assert!(line(&db.trunk(key)[0]).is_none(), "{key}");
        }
        let c = &db.trunk("K2")[0];
        let o = line(c).expect("1호선이 없다");
        assert_eq!(&*o.line.code, "K1");
        let own = middle(o).unwrap();
        let guro = o.stations.iter().find(|s| s.stop.name == "구로").unwrap().d;
        assert!((guro - own) * o.dir > SPAN[1], "구간이 구로를 지남");
        for t in js::through(SPAN[0] + 1., SPAN[1] - 1., 10.) {
            let d = own + t * o.dir;
            for x in [0.1 - ACROSS, 0., ACROSS - 0.1] {
                let p = o.place(d, x * o.layout_sign(d), 0.);
                assert!(on_line(c, p.x, p.z).is_some_and(|q| js::abs(q.t - t) < 0.1), "{t}: {:.0} {:.0}", p.x, p.z);
            }
        }
        // 지키는 구간에서는 1호선의 레일 그대로이고, 두 끝은 그보다 낮다.
        for t in [HELD[0], 493., HELD[1]] {
            let d = own + t * o.dir;
            assert!(js::abs(level(o, d) + RAIL_TOP - o.frame(d).y) < 1e-6);
        }
        assert!(SPAN.into_iter().all(|t| level(o, own + t * o.dir) < level(o, own + 493. * o.dir) - 5.));
    }
}
