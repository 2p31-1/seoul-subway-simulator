//! 량수가 다른 열차가 함께 서는 승강장에서 짧은 열차가 서는 자리.
//!
//! 안전문은 그 승강장에 서는 가장 긴 열차의 문에 맞춰 한 번만 놓이고, 짧은 열차는 긴 열차와 같은 앞머리
//! 정지 위치에 선다. 한대앞~오이도의 6량과 광명행 4량은 "진행방향 가장 앞쪽부터 정차"한다고 적혀 있다
//! (brunch.co.kr/@bigstar102/174, 2022-05). 경의중앙선에 들어온 서해선 4량과, 두 방향이 한 선로를 쓰는
//! 영등포에 도착한 광명셔틀의 자리는 추정이다. docs/rail-map.md 참고.
use crate::course::{Course, TrackStop};
use crate::js;
use crate::scene::way::gap_at;
use super::trunk::on_trunk;

/// 같은 이름의 역이 줄기에서 이보다 멀면 같은 승강장이 아니다.
const SAME: f64 = 100.;
/// 광명셔틀은 급행의 선로와 갈라진 9번, 5번 선로에 서지만, 거기에는 구로에서 돌아가는 10량 열차도 선다.
/// 선로가 줄기의 본선이 아니어도 그 승강장의 긴 열차에 맞춘다.
const SHUTTLE: &str = "K1G";

/// 하행의 기준 `c`에서 재어 두 방향의 정차점에 적는다. `up`은 반대 순서다.
pub fn berth(c: &Course, down: &mut [TrackStop], up: &mut [TrackStop]) {
    let train = &c.line.train;
    let last = up.len() - 1;
    for (k, stop) in down.iter_mut().enumerate() {
        let Some((on, _)) = on_trunk(&c.track.trunks, stop.d).filter(|(_, w)| *w == 1.) else { continue };
        let (host, at) = (&on.course, on.at(stop.d));
        let name = &c.line.stops[stop.i].name;
        let near = host.stations.iter().filter(|s| s.stop.name == *name && js::abs(s.d - at) < SAME);
        let Some(there) = near.min_by(|a, b| js::abs(a.d - at).total_cmp(&js::abs(b.d - at))) else { continue };
        let long = there.bank.unwrap_or(host.line.train.count);
        if stop.absent || there.absent || long <= train.count || host.line.train.length != train.length {
            continue;
        }
        let shuttle = c.line.code == SHUTTLE;
        if !shuttle && on.joins(there) != [true; 2] {
            continue;
        }
        // 하행은 거리가 느는 쪽이 앞이고, 상행은 주는 쪽이 앞이다. 긴 열차의 자리까지는 이 열차가 달리는 선로의
        // 길이로 잰다. 굽은 구로에서 9번 선로는 기준 거리 63 m마다 0.7 m 길다.
        let (long_d, slack) = (stop.d + there.d - at, host.half_train - c.half_train);
        let [apart, apart_back] = [false, true].map(|up| rails(c, stop.d, long_d, up));
        let there_and_back = [apart + there.ahead[0] + slack, apart_back + there.ahead[1] - slack];
        let [out, mut back] = there_and_back;
        // 영등포 5번처럼 한 선로에서 돌아가면 나갈 자리에 그대로 들어온다. 추정.
        if shuttle && on.single(there) {
            back = out;
        }
        (stop.bank, stop.ahead) = (Some(long), [out, back]);
        let turned = &mut up[last - k];
        (turned.bank, turned.ahead) = (Some(long), [-back, -out]);
    }
}
/// 하행이나 상행의 레일을 따라 기준 거리 `a`에서 `b`까지. 뒤로 가면 음수다.
fn rails(c: &Course, a: f64, b: f64, up: bool) -> f64 {
    let at = |d: f64| c.place(d, if up { gap_at(c, d) * c.layout_sign(d) } else { 0. }, 0.);
    let count = js::abs(b - a).ceil().max(1.);
    let points: Vec<_> = (0..=count as usize).map(|i| at(a + (b - a) * i as f64 / count)).collect();
    let length: f64 = points.windows(2).map(|p| js::hypot(&[p[1].x - p[0].x, p[1].z - p[0].z])).sum();
    if b < a { -length } else { length }
}
