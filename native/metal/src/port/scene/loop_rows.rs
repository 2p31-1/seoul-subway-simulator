//! 장면이 스스로 그리는 부본선(대피선, 수원 남쪽의 바깥 본선) 위에 놓인 지도의 조각을 찾는다.
//! 지도와 다듬은 선형은 1 m쯤 어긋나므로, 그대로 두면 한 선로가 두 벌로 보인다.
use super::way::side_roads;
use crate::course::Course;
use crate::js;
use crate::material::WEB_LOOK;
use std::collections::HashMap;

const CELL: f64 = 8.;
const STEP: f64 = 6.;
/// 노선의 끝 너머로 선로를 그리는 거리. 신창에서 그려진 레일을 재면 역에서 335 m까지다.
const REACH: f64 = 335.;
/// 분기기에서 갈라진 레일이 상대 선로의 레일을 벗어나는 거리보다 조금 넓다. `yard_joins`가 이 안에서 붙인다.
const NEAR: f64 = 1.65;

/// 침목의 길이보다 조금 길다.
const CLOSE: f64 = 2.8;

/// 부본선 위의 점과 거기서 부본선이 가는 방향.
struct Loops(HashMap<(i32, i32), Vec<[f64; 4]>>);
fn cell(x: f64, z: f64) -> (i32, i32) {
    (js::floor(x / CELL) as i32, js::floor(z / CELL) as i32)
}
fn loops(c: &Course) -> Loops {
    let mut cells: HashMap<_, Vec<_>> = HashMap::new();
    let [from, to] = [c.stations.first(), c.stations.last()].map(|s| s.map_or(0., |s| s.d));
    // 선로는 노선의 두 끝을 지나서도 그려진다.
    for d in js::upto(from - REACH, to + REACH, STEP).filter(|d| !c.tunnel(*d)) {
        // 부본선이 노선과 비스듬한 자리가 있다. 능곡의 안쪽 두 선로는 서해선과 약 14도 어긋난다.
        let [behind, ahead]: [Vec<f64>; 2] = [d - 1., d + 1.].map(|d| side_roads(c, d).collect());
        for (i, x) in side_roads(c, d).enumerate().filter(|(_, x)| js::abs(*x) > 0.02) {
            let turn = match (behind.get(i), ahead.get(i)) {
                (Some(p), Some(q)) if js::abs(q - p) < 1. => (q - p) / 2. * c.layout_sign(d),
                _ => 0.,
            };
            let p = c.place(d, x * c.layout_sign(d), 0.);
            let long = js::hypot(&[1., turn]);
            cells.entry(cell(p.x, p.z)).or_default().push([p.x, p.z, (p.dx - p.dz * turn) / long, (p.dz + p.dx * turn) / long]);
        }
    }
    Loops(cells)
}

/// 이 조각의 처음, 가운데, 끝이 모두 부본선의 레일 위인가. 부본선에서 갈라져 나가는 조각은 남는다.
pub fn loop_row(c: &Course, row: [f64; 4]) -> bool {
    within(c, row, NEAR)
}
/// 부본선과 침목이 겹칠 만큼 가까이 나란한 조각인가. 두 선로가 이렇게 가까운 곳은 분기기뿐이다.
pub fn close_row(c: &Course, row: [f64; 4]) -> bool {
    within(c, row, CLOSE)
}
fn within(c: &Course, [x, z, u, v]: [f64; 4], most: f64) -> bool {
    let length = js::hypot(&[u - x, v - z]);
    if WEB_LOOK || length < 0.1 {
        return false;
    }
    let loops = &c.memo.peek(|| loops(c)).0;
    let (dx, dz) = ((u - x) / length, (v - z) / length);
    let on = |t: f64| {
        let (px, pz) = (x + (u - x) * t, z + (v - z) * t);
        let (i, j) = cell(px, pz);
        let near = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).filter_map(|k| loops.get(&k)).flatten();
        near.into_iter().any(|[a, b, s, w]| {
            let (p, q) = (a - px, b - pz);
            js::abs(p * dx + q * dz) < STEP && js::abs(q * dx - p * dz) < most && js::abs(s * dz - w * dx) < 0.15
        })
    };
    [0., 0.5, 1.].into_iter().all(on)
}
