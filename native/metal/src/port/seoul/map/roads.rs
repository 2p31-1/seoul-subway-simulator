//! 역의 대피선과 통과선 가운데 어느 쪽이 곧은지는 역마다 다르다. 기준 선형은 각역
//! 열차의 선로라, 각역 쪽이 갈라지는 역에서는 기준 선형부터 그 선로의 점열로 바꾼다.
//! 통과선은 그 기준에서 잰 거리로 `fit_siding`, `fit_far`에 적는다.
use crate::lines::{mix, smoothstep};
use crate::seoul::network::{Legs, XY};

/// 한 역을 지나는 선로. 점은 하행이 달리는 차례의 절대 좌표이고, 본선과 만나는 점에서
/// 시작해 다시 만나는 점에서 끝난다. 앞뒤 역에는 닿지 않는다.
pub struct Road {
    pub key: &'static str,
    /// 역 이름.
    pub at: &'static str,
    pub down: &'static [XY],
    /// 상행 각역 열차의 선로. 없으면 지금의 점열을 그대로 쓴다.
    pub up: &'static [XY],
}

/// 꺾은선에서 점에 가장 가까운 자리: 선분의 번호와 그 안의 비율.
fn nearest(line: &[XY], [x, z]: XY) -> (usize, f64) {
    let along = |w: &[XY]| {
        let (dx, dz) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
        let long = dx * dx + dz * dz;
        let t = if long > 0. { (((x - w[0][0]) * dx + (z - w[0][1]) * dz) / long).clamp(0., 1.) } else { 0. };
        (t, (w[0][0] + dx * t - x).hypot(w[0][1] + dz * t - z))
    };
    let far = line.windows(2).map(along).enumerate();
    let (i, (t, _)) = far.min_by(|a, b| a.1.1.total_cmp(&b.1.1)).expect("a road has two points");
    (i, t)
}
fn point(line: &[XY], (i, t): (usize, f64)) -> XY {
    [mix(line[i][0], line[i + 1][0], t), mix(line[i][1], line[i + 1][1], t)]
}
/// `stop`번째 역을 지나는 두 구간을 `road`로 바꾼다. 정차 위치는 새 선로에서 가장 가까운 점이다.
pub fn lay(legs: &mut Legs, stop: usize, road: &[XY]) {
    let (before, after) = legs.split_at_mut(stop);
    let (before, after) = (before.last_mut().expect("no leg before the stop"), &mut after[0]);
    let halt = nearest(road, after[0]);
    let centre = point(road, halt);
    let (from, to) = (nearest(before, road[0]), nearest(after, road[road.len() - 1]));
    before.truncate(from.0 + 1);
    before.extend(&road[..=halt.0]);
    before.push(centre);
    let rest = after.split_off(to.0 + 1);
    *after = std::iter::once(centre).chain(road[halt.0 + 1..].iter().copied()).chain(rest).collect();
}
/// 끝 역에 드는 구간의 끝을 `road`로 바꾼다. 구간은 끝 역에서 가장 가까운 `road`의 점에서 끝난다.
pub fn end_on(leg: &mut Vec<XY>, road: &[XY]) {
    let halt = nearest(road, leg[leg.len() - 1]);
    let from = nearest(leg, road[0]);
    leg.truncate(from.0 + 1);
    leg.extend(&road[..=halt.0]);
    leg.push(point(road, halt));
}
/// 역 사이의 한 구간을 `road`의 점으로 바꾼다. 역은 두고, 양 끝의 `EASE`에서 앞뒤의 점열에 잇는다.
pub fn along(leg: &mut Vec<XY>, road: &[XY]) {
    const EASE: f64 = 40.;
    let ends = [road[0], road[road.len() - 1]];
    let far = |p: XY, q: XY| (p[0] - q[0]).hypot(p[1] - q[1]);
    let eased = |&p: &XY| {
        let own = point(leg, nearest(leg, p));
        let w = smoothstep(0., EASE, ends.iter().map(|&q| far(p, q)).fold(f64::INFINITY, f64::min));
        [mix(own[0], p[0], w), mix(own[1], p[1], w)]
    };
    let road: Vec<XY> = road.iter().map(eased).collect();
    let (from, to) = (nearest(leg, ends[0]), nearest(leg, ends[1]));
    leg.splice(from.0 + 1..to.0 + 1, road);
}
/// 계통의 두 방향 점열에 역마다 적은 선로를 놓는다.
pub fn over(rows: &[Road], key: &str, names: &[&str], forward: &mut Legs, back: &mut Legs) {
    for row in rows.iter().filter(|row| row.key == key) {
        let Some(i) = names.iter().position(|name| *name == row.at) else { continue };
        if i == 0 || i + 1 == names.len() {
            continue;
        }
        if !row.down.is_empty() {
            lay(forward, i, row.down);
        }
        if !row.up.is_empty() {
            let up: Vec<XY> = row.up.iter().rev().copied().collect();
            lay(back, names.len() - 1 - i, &up);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loop_replaces_the_main_line_around_its_stop() {
        let mut legs: Legs = vec![vec![[0., 0.], [500., 0.], [1000., 0.]], vec![[1000., 0.], [2000., 0.]]];
        lay(&mut legs, 1, &[[800., 0.], [900., 4.], [1100., 4.], [1200., 0.]]);
        assert_eq!(legs[0], [[0., 0.], [500., 0.], [800., 0.], [900., 4.], [1000., 4.]]);
        assert_eq!(legs[1], [[1000., 4.], [1100., 4.], [1200., 0.], [2000., 0.]]);
    }
}
