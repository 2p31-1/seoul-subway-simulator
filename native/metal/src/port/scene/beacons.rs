//! 지상자를 분기기 밖에 놓는 자리. docs/driving-signals.md
//!
//! 텅레일과 크로싱 사이에는 레일 안쪽에 지상자를 놓을 자리가 없다.
use super::turnout::turnout_spans;
use crate::course::Course;
use crate::js;

/// 텅레일 끝과 크로싱에서 떼어 두는 거리. 추정.
pub const MARGIN: f64 = 3.;
/// 신호기에 딸린 지상자는 옮겨도 신호기보다 이만큼 앞에 남는다. 추정.
const BEFORE: f64 = 2.;

/// 한 노선에서 지상자가 비켜야 할 구간. 셈이 길어 계획을 세울 때 한 번만 만든다.
pub struct Clearings([Vec<[f64; 2]>; 2]);
impl Clearings {
    pub fn new(c: &Course) -> Self {
        Self([false, true].map(|opposite| turnout_spans(c, opposite)))
    }
    /// 함께 놓는 지상자들(`group`)을 얼마나 옮겨야 하는가. 가장 조금 옮기는 쪽을 고른다.
    /// `signal`이 있으면 그 신호기를 넘기지 않는다. 자리가 없으면 옮기지 않는다.
    pub fn shift(&self, reverse: bool, group: &[f64], signal: Option<f64>) -> f64 {
        shift(&self.0[reverse as usize], if reverse { -1. } else { 1. }, group, signal)
    }
}
fn shift(spans: &[[f64; 2]], dir: f64, group: &[f64], signal: Option<f64>) -> f64 {
    let first = group.iter().copied().fold(f64::INFINITY, js::min);
    let last = group.iter().copied().fold(f64::NEG_INFINITY, js::max);
    let clear = |u: f64| spans.iter().all(|[a, z]| last + u <= a - MARGIN + 1e-6 || first + u >= z + MARGIN - 1e-6);
    if clear(0.) {
        return 0.;
    }
    let lead = if dir > 0. { last } else { first };
    let before = |u: f64| signal.is_none_or(|s| (s - lead - u) * dir >= BEFORE);
    let ways = spans.iter().flat_map(|[a, z]| [a - MARGIN - last, z + MARGIN - first]);
    ways.filter(|u| clear(*u) && before(*u)).min_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(0.)
}

#[test]
fn beacons_leave_the_turnouts() {
    let spans = [[100., 130.], [134., 160.]];
    // 구간 밖이면 그대로다.
    assert_eq!(shift(&spans, 1., &[90.], Some(110.)), 0.);
    // 가까운 쪽으로 나간다.
    assert_eq!(shift(&spans, 1., &[105.], None), -8.);
    // 두 분기기 사이의 4 m에는 들어가지 않는다.
    assert_eq!(shift(&spans, 1., &[132.], None), 31.);
    // 신호기를 넘지 않고 뒤로 물러난다. 짝은 간격을 지킨다.
    assert_eq!(shift(&spans, 1., &[151., 154.], Some(160.)), -57.);
    // 반대로 달리면 신호기의 앞은 먼 쪽이다.
    assert_eq!(shift(&spans, -1., &[105.], Some(85.)), -8.);
    assert_eq!(shift(&spans, -1., &[115.], Some(96.)), 48.);
}
