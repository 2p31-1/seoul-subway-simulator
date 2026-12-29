//! 장면이 스스로 그리는 부본선(대피선, 수원 남쪽의 바깥 본선) 위에 놓인 지도의 조각을 찾는다.
//! 지도와 다듬은 선형은 1 m쯤 어긋나므로, 그대로 두면 한 선로가 두 벌로 보인다.
use super::way::{far_siding_at, side_roads, siding_at};
use super::yard_joins::join_offset;
use crate::course::Course;
use crate::js;
use crate::lines::mix;
use crate::material::WEB_LOOK;
use crate::seoul::map::l1::{loops_on_the_map, passing_mains};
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
    let [from, to] = [(c.stations.first(), -1.), (c.stations.last(), 1.)].map(|(s, side)| {
        s.map_or(side * REACH, |s| s.d + side * crate::seoul::map::terminal_yards::reach(c, s).unwrap_or(REACH))
    });
    // 선로는 노선의 두 끝을 지나서도 그려진다.
    for d in js::upto(from, to, STEP).filter(|d| !c.tunnel(*d)) {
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
    let homes = c.track.lane.iter().map(|lane| &lane.course).chain(c.track.trunks.iter().map(|on| &on.course));
    for o in homes.map(|o| &**o).chain([c]) {
        let mut add = |p: [f64; 4]| cells.entry(cell(p[0], p[1])).or_default().push(p);
        replaced(o, &mut add);
        passed(o, &mut add);
        led(o, &mut add);
    }
    Loops(cells)
}
/// 1호선의 대피선은 섬의 너비를 같게 두느라 승강장 끝에서 지도보다 바깥에 놓인다. 신창 앞에서는 4.6 m까지 벗어나,
/// 지도의 그 선로가 앞뒤 없는 동강으로 남고 그 바깥의 측선은 대피선을 한 번 가로질렀다. 지도의 자리와 장면의 자리
/// 사이는 장면의 대피선이 대신하는 것으로 본다. 바깥의 측선은 대피선을 벗어난 데서부터 그려진다.
fn replaced(o: &Course, add: &mut dyn FnMut([f64; 4])) {
    // 표의 두 끝은 역에서 560 m를 넘지 않는다.
    const FAR: f64 = 560.;
    let roads = |d: f64| {
        let [down, up] = loops_on_the_map(o, d);
        [down.map(|x| [x, siding_at(o, d)]), up.map(|x| [x, far_siding_at(o, d)])]
    };
    for st in &o.stations {
        for d in js::through(st.d - FAR, st.d + FAR, STEP).filter(|d| o.nearest(*d).index == st.index) {
            let [here, behind, ahead] = [d, d - 1., d + 1.].map(roads);
            for (k, pair) in here.into_iter().enumerate() {
                let Some([map, drawn]) = pair else { continue };
                let n = js::max(1., js::ceil(js::abs(drawn - map) / NEAR));
                for i in js::through(0., n, 1.) {
                    let p = o.place(d, mix(map, drawn, i / n) * o.layout_sign(d), 0.);
                    // 지도의 선로와 장면의 선로는 방향도 조금 다르다.
                    for of in [0, 1] {
                        let (Some(q), Some(r)) = (behind[k], ahead[k]) else { continue };
                        let turn = (r[of] - q[of]) / 2. * o.layout_sign(d);
                        let long = js::hypot(&[1., turn]);
                        add([p.x, p.z, (p.dx - p.dz * turn) / long, (p.dz + p.dx * turn) / long]);
                    }
                }
            }
        }
    }
}

/// 병점과 두정처럼 두 섬 사이를 지나는 본선은 줄기가 그린다. 넓은 구내의 조각은 여유가 아니라 이 표로만 가리므로, 없으면
/// 본선의 레일이 두 벌이 된다.
fn passed(o: &Course, add: &mut dyn FnMut([f64; 4])) {
    for d in js::through(0., o.length, STEP) {
        let (Some(here), Some(behind), Some(ahead)) = (passing_mains(o, d), passing_mains(o, d - 1.), passing_mains(o, d + 1.)) else { continue };
        for k in [0, 1] {
            let p = o.place(d, here[k] * o.layout_sign(d), 0.);
            let turn = (ahead[k] - behind[k]) / 2. * o.layout_sign(d);
            let long = js::hypot(&[1., turn]);
            add([p.x, p.z, (p.dx - p.dz * turn) / long, (p.dz + p.dx * turn) / long]);
        }
    }
}

/// 수원 북쪽에서 본선이 급행의 선로와 갈라지는 두 이음도 줄기가 그린다.
fn led(o: &Course, add: &mut dyn FnMut([f64; 4])) {
    for join in super::suwon_mains::leads(o) {
        let [from, to] = [join.points[0][0], join.points[join.points.len() - 1][0]];
        for d in js::through(from, to, STEP) {
            let at = |d: f64| join_offset(join, d);
            let p = o.place(d, at(d) * o.layout_sign(d), 0.);
            let turn = (at(d + 1.) - at(d - 1.)) / 2. * o.layout_sign(d);
            let long = js::hypot(&[1., turn]);
            add([p.x, p.z, (p.dx - p.dz * turn) / long, (p.dz + p.dx * turn) / long]);
        }
    }
}

/// 줄기가 그리던 두정의 두 본선과 상행 쪽 대피선이 끝나는 자리(`l1::decks_part`)에서 배경 선로가 이어받는 칸. 끝에 걸친 칸은
/// 거기서 자르고, 바로 뒤의 칸은 여유에 걸려도 그린다. 없으면 레일이 칸 하나만큼 끊긴다.
pub fn after_passing(c: &Course, row: [f64; 4]) -> Option<[f64; 4]> {
    /// 여유가 끝 너머로 닿는 거리에 표본의 간격을 더했다.
    const REACH: f64 = 14.;
    /// 한 선로로 볼 옆 거리.
    const SAME: f64 = 1.;
    struct Ends(Vec<[f64; 4]>);
    let find = || {
        let homes = c.track.lane.iter().map(|lane| &*lane.course).chain(c.track.trunks.iter().map(|on| &*on.course)).chain([c]);
        let ends = homes.filter_map(|o| Some((o, crate::seoul::map::l1::decks_part(o)?[0]))).next().and_then(|(o, end)| {
            let d = end - 0.01;
            let [a, b] = passing_mains(o, d)?;
            let ways = [a, b, far_siding_at(o, d)].map(|x| {
                let p = o.place(d, x * o.layout_sign(d), 0.);
                [p.x, p.z, p.dx, p.dz]
            });
            Some(ways.map(|[x, z, dx, dz]| if o.dir > 0. { [x, z, dx, dz] } else { [x, z, -dx, -dz] }).to_vec())
        });
        Ends(ends.unwrap_or_default())
    };
    if WEB_LOOK {
        return None;
    }
    c.memo.peek(find).0.iter().find_map(|&[x, z, dx, dz]| {
        // 끝에서 남쪽으로 잰 거리와 옆 거리.
        let to = |a: f64, b: f64| [(a - x) * dx + (b - z) * dz, (b - z) * dx - (a - x) * dz];
        let ([t, q], [u, v]) = (to(row[0], row[1]), to(row[2], row[3]));
        let (near, far) = (js::min(t, u), js::max(t, u));
        if far < 0.5 || near > REACH || far > 60. {
            return None;
        }
        let across = mix(q, v, js::max(0., js::min(1., (js::max(0., near) - t) / js::or(u - t, 1.))));
        if js::abs(across) > SAME {
            return None;
        }
        let mut out = row;
        if near < 0. {
            (out[if t < u { 0 } else { 2 }], out[if t < u { 1 } else { 3 }]) = (x, z);
        }
        Some(out)
    })
}

/// 이 조각의 처음, 가운데, 끝이 모두 부본선의 레일 위인가. 부본선에서 갈라져 나가는 조각은 남는다.
pub fn loop_row(c: &Course, row: [f64; 4]) -> bool {
    within(c, row, NEAR)
}
/// 부본선과 침목이 겹칠 만큼 가까이 나란한 조각인가. 두 선로가 이렇게 가까운 곳은 분기기뿐이다.
pub fn close_row(c: &Course, row: [f64; 4]) -> bool {
    within(c, row, CLOSE)
}
/// 이 조각의 처음, 가운데, 끝 가운데 하나라도 나란한 부본선에서 `most` 안인가.
pub fn near_loop(c: &Course, row: [f64; 4], most: f64) -> bool {
    beside(c, row, most).contains(&true)
}
fn within(c: &Course, row: [f64; 4], most: f64) -> bool {
    beside(c, row, most) == [true; 3]
}
fn beside(c: &Course, [x, z, u, v]: [f64; 4], most: f64) -> [bool; 3] {
    let length = js::hypot(&[u - x, v - z]);
    if WEB_LOOK || length < 0.1 {
        return [false; 3];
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
    [0., 0.5, 1.].map(on)
}
