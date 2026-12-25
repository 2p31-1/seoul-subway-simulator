//! 장내와 출발신호기를 역 앞뒤의 분기기에 맞춰 세우는 자리. docs/driving-signals.md
//!
//! 철도건설공사 시방서(신호편): 장내신호기는 처음 만나는 대향 분기기의 첨단에서
//! 100 m 이상, 배향이면 접촉한계에서 60 m 이상 바깥에 세운다.
use super::turnout::{Road, Turnout, platform_end, rail_centre, switch_geometry, turnouts};
use crate::course::{Course, Platform};
use crate::js;

const FACING: f64 = 100.;
const TRAILING: f64 = 60.;
/// 두 선로가 이만큼 벌어져야 열차가 나란히 설 수 있다. 시방서에 수치가 없어 구내의 값을 쓴다. 추정.
const FOUL: f64 = 3.55;
/// 승강장에서 이보다 먼 분기기는 그 역의 것이 아니다.
const FAR: f64 = 700.;

struct Points {
    /// 열차가 가는 쪽으로 갈라진다.
    facing: bool,
    toe: f64,
    /// 두 선로가 `FOUL`만큼 벌어지는 곳.
    foul: f64,
}
impl Points {
    fn new(c: &Course, t: &Turnout, dir: f64) -> Option<Self> {
        let way = js::sign(t.end - t.start);
        let apart = |d: f64| t.branch.at(c, d) - t.main.at(c, d);
        if apart(t.end) == 0. {
            return None;
        }
        let gauge = 2. * rail_centre(c.line.train.gauge) - super::turnout::HEAD_WIDTH;
        let toe = switch_geometry(t.start, t.end, &apart, gauge).toe;
        let foul = js::through(0., 400., 2.).map(|u| t.start + way * u).find(|d| apart(*d).abs() >= FOUL).unwrap_or(t.end);
        Some(Self { facing: way == dir, toe, foul })
    }
    /// 이 분기기를 지키는 신호기는 이보다 앞에 선다.
    fn before(&self, dir: f64) -> f64 {
        if self.facing { self.toe - dir * FACING } else { self.foul - dir * TRAILING }
    }
}
/// 역의 한쪽에서 한 방향의 열차가 지나는 분기기들.
fn beside(c: &Course, st: &Platform, side: f64, dir: f64, reverse: bool) -> Vec<Points> {
    let road = if reverse { Road::Gap } else { Road::Own };
    let edge = platform_end(c, st, side);
    let near = |t: &&Turnout| {
        let out = (t.start - edge) * side;
        out > 0. && out < FAR && c.nearest(t.start).index == st.index && (t.main == road || t.branch == road)
    };
    turnouts(c).iter().filter(near).filter_map(|t| Points::new(c, t, dir)).collect()
}
/// `s`에서 `t`로 가는 열차가 만나는 장내신호기. `now`는 분기기를 보지 않은 자리다.
pub fn home(c: &Course, s: &Platform, t: &Platform, reverse: bool, now: f64) -> f64 {
    let dir = if reverse { -1. } else { 1. };
    let first = |a: f64, b: f64| if (a - b) * dir < 0. { a } else { b };
    let place = beside(c, t, -dir, dir, reverse).iter().map(|p| p.before(dir)).fold(now, first);
    // 여기에 멈춘 열차의 꼬리가 앞 역의 승강장과 분기기를 벗어나야 한다.
    let clear = beside(c, s, dir, dir, reverse).iter().map(|p| if p.facing { p.toe } else { p.foul }).fold(platform_end(c, s, dir), |a, b| if (a - b) * dir > 0. { a } else { b });
    if (place - clear) * dir >= 2. * c.half_train + 8. { place } else { now }
}
/// `s`의 출발신호기. 합류하는 선로의 열차에 닿기 전에 선다.
pub fn starting(c: &Course, s: &Platform, reverse: bool, now: f64) -> f64 {
    let dir = if reverse { -1. } else { 1. };
    let place = beside(c, s, dir, dir, reverse).iter().map(|p| if p.facing { p.toe } else { p.foul }).fold(now, |a, b| if (a - b) * dir < 0. { a } else { b });
    // 승강장 안으로는 들이지 않는다.
    if (place - platform_end(c, s, dir)) * dir > 5. { place } else { now }
}
