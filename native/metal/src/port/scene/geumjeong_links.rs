//! 금정에서 1호선의 바깥 두 선로와 4호선의 두 선로를 잇는 건넘선 넷. 지도의 자리(OSM 496135084, 496135085,
//! 496135089, 943468148과 496135088)를 1호선의 기준 선형에서 양 끝이 분기기인 이음(`Join`)으로 바꾼다. 어느
//! 노선의 장면에서도 그 선형에서 그리므로 같은 자리에 선다.
use super::other_lines::mate_roads;
use super::wayside::road_axes;
use super::way::gap_at;
use super::yard_joins::{Join, project, rise_at};
use crate::course::{Course, Platform};
use crate::js;
use crate::lines::mix;

/// 만나는 4호선의 선로(0은 하행, 1은 상행)와, 1호선 쪽 끝부터 적은 지도의 점들.
const LINKS: [(usize, &[[f64; 2]]); 4] = [
    (0, &[[-2942.2, 21790.9], [-2959.7, 21713.0]]),
    (1, &[[-2957.5, 21784.8], [-3008.3, 21690.7]]),
    (1, &[[-3177.2, 21212.1], [-3156.9, 21290.6]]),
    (0, &[[-3192.1, 21133.1], [-3147.3, 21217.9], [-3097.2, 21344.8]]),
];
/// 지도의 꺾인 점을 앞뒤 이만큼씩 고르게 휘어 분기기의 곡선으로 삼는다. 8번 분기기(R145)에 가깝게 둔 추정이다.
const EASE: f64 = 10.;
/// 이음의 점 사이.
const STEP: f64 = 2.;

/// 1호선의 기준 선형 `c`에서 본 건넘선들. 다른 선형에는 없다.
pub fn links(c: &Course) -> &[Join] {
    if c.line.code != "K1S" || !c.line.shared || c.track.lane.is_some() {
        return &[];
    }
    &known(c).0
}
/// 이음들과, 저마다 붙는 4호선의 선로.
struct Links(Vec<Join>, Vec<usize>);
fn known(c: &Course) -> &Links {
    c.memo.peek(|| {
        let (joins, roads) = LINKS.iter().filter_map(|row| Some((link(c, row)?, row.0))).unzip();
        Links(joins, roads)
    })
}
/// 건넘선이면 그것이 붙는 4호선의 선로(`mate_roads`의 번호).
pub fn far_of(c: &Course, join: &Join) -> Option<usize> {
    let i = links(c).iter().position(|j| j.points[0] == join.points[0])?;
    Some(known(c).1[i])
}
fn link(c: &Course, &(far, map): &(usize, &[[f64; 2]])) -> Option<Join> {
    let st = c.stations.iter().find(|s| s.stop.name == "금정")?;
    let nodes: Vec<[f64; 2]> = map.iter().map(|&[x, z]| project(c, x, z, st.d)).map(|p| [p.d, p.x]).collect();
    let last = nodes.len() - 1;
    let theirs = |d: f64| Some(mate_roads(c, d)?[far]);
    let side = js::sign(theirs(nodes[last][0])?[0] - nodes[0][1]);
    let own = |d: f64| {
        let roads = road_axes(c, d, false);
        if side < 0. { js::min_of(roads) } else { js::max_of(roads) }
    };
    let points = eased(&nodes, &|d| Some(own(d)), &|d| Some(theirs(d)?[0]))?;
    Some(Join { points, rise: [0.; 2], side, between: false, merges: true, meets: [false; 2], wired: true, decks: vec![] })
}
/// 지도의 마디 `nodes`(노선의 거리와 옆 거리)를 지나 선로 `own`에서 `theirs`로 가는 건넘선의 점들. 노선의 거리가 느는 차례다.
pub(super) fn eased(nodes: &[[f64; 2]], own: &dyn Fn(f64) -> Option<f64>, theirs: &dyn Fn(f64) -> Option<f64>) -> Option<Vec<[f64; 2]>> {
    let last = nodes.len() - 1;
    // 두 끝은 앱의 선로에 맞추고, 그 사이는 지도의 점을 곧게 잇는다.
    let way = js::sign(nodes[last][0] - nodes[0][0]);
    let mut knots = nodes.to_vec();
    knots[0][1] = own(nodes[0][0])?;
    knots[last][1] = theirs(nodes[last][0])?;
    let raw = |d: f64| {
        if (d - knots[0][0]) * way <= 0. {
            return own(d);
        }
        if (d - knots[last][0]) * way >= 0. {
            return theirs(d);
        }
        let w = knots.windows(2).find(|w| (d - w[1][0]) * way <= 0.)?;
        Some(mix(w[0][1], w[1][1], (d - w[0][0]) / (w[1][0] - w[0][0])))
    };
    let (from, to) = (js::min(knots[0][0], knots[last][0]) - EASE, js::max(knots[0][0], knots[last][0]) + EASE);
    let steps = js::ceil((to - from) / STEP);
    let mut points = vec![];
    for i in js::through(0., steps, 1.) {
        let d = mix(from, to, i / steps);
        let sum = js::through(-EASE, EASE, 1.).map(|u| raw(d + u)).sum::<Option<f64>>()?;
        points.push([d, sum / (2. * EASE + 1.)]);
    }
    // 끝에서는 선로에 꼭 올라탄다.
    let end = points.len() - 1;
    for k in [0, end] {
        let near = js::abs(points[k][0] - knots[0][0]) < EASE + 1.;
        points[k][1] = if near { own(points[k][0])? } else { theirs(points[k][0])? };
    }
    Some(points)
}
/// 금정에 드는 열차가 제 선로에서 만나는 건넘선의 분기기.
pub struct Entry {
    /// 열차가 가는 쪽으로 갈라진다.
    pub facing: bool,
    pub toe: f64,
    /// 두 선로가 `foul`만큼 벌어지는 곳. 건넘선을 곧은 선으로 본 셈이다.
    pub foul: f64,
}
/// 1호선이나 4호선의 기준 선형 `c`에서 `dir` 쪽으로 가는 열차의 것. `up`은 그 열차가 상행인가이다. 건넘선 넷은 저마다 두 노선의
/// 같은 방향 선로를 잇는다.
pub fn entry(c: &Course, st: &Platform, dir: f64, up: bool, foul: f64) -> Option<Entry> {
    let four = c.line.code == "K4";
    if !(four || c.line.code == "K1S") || !c.line.shared || c.track.lane.is_some() || st.stop.name != "금정" {
        return None;
    }
    LINKS.iter().filter(|(far, _)| *far == usize::from(up)).find_map(|(_, map)| {
        let [one, other] = [map[0], map[map.len() - 1]].map(|[x, z]| project(c, x, z, st.d));
        let (near, far) = if four { (other, one) } else { (one, other) };
        if (near.d - st.d) * dir >= 0. {
            return None;
        }
        let road = if up { gap_at(c, far.d) } else { 0. };
        let part = foul / js::max(foul, js::abs(far.x - road));
        Some(Entry { facing: (far.d - near.d) * dir > 0., toe: near.d, foul: mix(near.d, far.d, part) })
    })
}
/// 4호선에서 본 건넘선의 자리. 1호선의 장면과 4호선의 장면이 같은 선형에서 얻는다.
pub fn from_line_four(c: &Course, d: f64) -> Vec<f64> {
    seen(c, d).into_iter().map(|s| s[0]).collect()
}
/// 4호선의 두 굴착 사이에서 건넘선이 지나는 자리, 그 레일이 이 열차의 레일보다 높은 만큼, 붙는 4호선의 선로 쪽(부호).
/// 상행의 선형에서도 답한다.
pub fn falls(c: &Course, d: f64) -> Vec<[f64; 3]> {
    let Some(lane) = &c.track.lane else { return seen(c, d) };
    let (h, at) = (&lane.course, lane.reference(d));
    seen(h, at).into_iter().map(|[x, up, side]| [gap_at(h, at) - x, up - h.beside(at), -side]).collect()
}
/// 기준 선형에서 본 건넘선들의 자리, 높이, 붙는 쪽.
fn seen(c: &Course, d: f64) -> Vec<[f64; 3]> {
    if c.line.code != "K4" || !c.line.shared || c.track.lane.is_some() {
        return vec![];
    }
    let Some(st) = c.stations.iter().find(|s| s.stop.name == "금정").filter(|s| js::abs(d - s.d) < 500.) else { return vec![] };
    let Some(o) = c.track.others.as_ref().and_then(|others| others.courses().iter().find(|o| o.line.code == "K1S")) else { return vec![] };
    let Some(there) = o.stations.iter().find(|s| s.stop.name == "금정") else { return vec![] };
    let p = c.frame(d);
    let at = project(o, p.x, p.z, there.d + (d - st.d) * c.dir * o.dir).d;
    let mut out = vec![];
    for join in links(o) {
        let mut u = at;
        // 4호선에 직각인 선이 건넘선을 지나는 자리.
        for _ in 0..3 {
            let q = o.place(u, super::yard_joins::join_offset(join, u) * o.layout_sign(u), 0.);
            u -= ((q.x - p.x) * p.dx + (q.z - p.z) * p.dz) * (p.dx * q.dx + p.dz * q.dz);
        }
        let [first, last] = [join.points[0][0], join.points[join.points.len() - 1][0]];
        if u >= first && u <= last {
            let q = o.place(u, super::yard_joins::join_offset(join, u) * o.layout_sign(u), 0.);
            let up = o.frame(u).y + rise_at(o, join, u) - p.y;
            let side = if far_of(o, join) == Some(0) { -1. } else { 1. };
            out.push([project(c, q.x, q.z, d).x, up, side]);
        }
    }
    out
}
/// 금정의 승강장 밖에서 1호선을 사이에 두고 달리는 4호선인가.
pub fn around_line_one(c: &Course, d: f64) -> bool {
    let st = c.nearest(d);
    c.line.code == "K4" && c.line.shared && st.stop.name == "금정" && js::abs(d - st.d) > st.half + 10. && mate_roads(c, d).is_some()
}
/// 4호선 노반의 옹벽 자리 `x`가 1호선을 마주 보는 쪽이고, 그 선로가 비슷한 높이여서 버틸 땅이 없는가. 건넘선이 지나는
/// 자리도 비운다.
pub fn level_with_line_one(c: &Course, d: f64, side: f64, x: f64) -> bool {
    if !around_line_one(c, d) {
        return false;
    }
    let facing = |[r, up]: [f64; 2]| js::sign(r - x) == side && js::abs(up) < 0.8;
    mate_roads(c, d).is_some_and(|roads| roads.into_iter().any(facing)) || from_line_four(c, d).iter().any(|q| js::abs(q - x) < 4.6)
}
/// 지도의 배경 조각이 건넘선인가. 이음이 대신 그린다.
pub fn link_mapped(c: &Course, [x, z, u, v]: [f64; 4]) -> bool {
    if !c.line.shared || !matches!(&*c.line.code, "K1S" | "K1D" | "K4") {
        return false;
    }
    let on = |p: [f64; 2]| {
        LINKS.iter().flat_map(|(_, map)| map.windows(2)).any(|w| {
            let ([a, b], [s, t]) = (w[0], w[1]);
            let (dx, dz) = (s - a, t - b);
            let k = (((p[0] - a) * dx + (p[1] - b) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
            js::hypot(&[p[0] - a - k * dx, p[1] - b - k * dz]) < 0.6
        })
    };
    js::abs(x + 3060.) < 400. && js::abs(z - 21495.) < 500. && on([x, z]) && on([(x + u) / 2., (z + v) / 2.]) && on([u, v])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::yard_joins::join_offset;
    use crate::seoul::network::Database;

    fn trunk(db: &std::sync::Arc<Database>, key: &str) -> std::sync::Arc<Course> {
        db.trunk(key)[0].clone()
    }
    fn read() -> std::sync::Arc<Database> {
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets/data/seoul.json");
        Database::read(&std::fs::read(file).unwrap()).unwrap()
    }
    /// 넷이 모두 1호선의 바깥 선로에서 갈라져 4호선에 붙고, 분기기로 달릴 만큼만 굽으며, 두 노선의 높이가 맞는다.
    #[test]
    fn four_crossovers_join_lines_one_and_four_at_geumjeong() {
        let db = read();
        let c = trunk(&db, "K1S");
        let all = links(&c);
        assert_eq!(all.len(), LINKS.len());
        for (i, join) in all.iter().enumerate() {
            let far = far_of(&c, join).unwrap();
            let p = &join.points;
            let (first, last) = (p[0][0], p[p.len() - 1][0]);
            let gap = |d: f64| js::abs(join_offset(join, d) - mate_roads(&c, d).unwrap()[far][0]);
            assert!(js::min(gap(first), gap(last)) < 0.01, "{i}: {} {}", gap(first), gap(last));
            let turn = |d: f64| {
                let at = |d: f64| c.place(d, join_offset(join, d) * c.layout_sign(d), 0.);
                let [a, b, z] = [at(d - 4.), at(d), at(d + 4.)];
                let way = |p: crate::course::Frame, q: crate::course::Frame| [(q.x - p.x) / 4., (q.z - p.z) / 4.];
                let ([p, q], [r, s]) = (way(a, b), way(b, z));
                js::abs(p * s - q * r) / 4.
            };
            let most = js::upto(first + 4., last - 4., 1.).map(turn).fold(0., js::max);
            let rise = js::upto(first, last, 5.).map(|d| js::abs(mate_roads(&c, d).unwrap()[far][1])).fold(0., js::max);
            println!("건넘선 {i}: {:.0} m, 가장 급한 곳 R {:.0} m, 두 노선의 높이 차 {rise:.2} m", last - first, 1. / most);
            assert!(most < 1. / 110., "{i}: R {:.0}", 1. / most);
        }
    }
    /// 두 굴착 사이의 자갈판은 건넘선의 레일보다 낮아야 한다. 범계 쪽의 건넘선은 1호선의 높이에서 4호선의 높이로
    /// 내려가므로, 1호선의 높이로 고른 판은 그것을 덮는다.
    #[test]
    fn the_links_come_down_from_line_one_to_line_four() {
        let db = read();
        let c = trunk(&db, "K4");
        let st = c.stations.iter().find(|s| s.stop.name == "금정").unwrap().d;
        let mut lowest = 0f64;
        for out in js::upto(-380., -160., 5.) {
            let d = st + out * c.dir;
            let Some(first) = crate::scene::other_lines::between_level(&c, d) else { continue };
            for [x, up, side] in falls(&c, d) {
                assert!(side > 0. || up < first + 0.05 && up > -0.7, "{out}: {up} {first}");
                assert!((side < 0.) == (x < gap_at(&c, d) / 2.), "{out}: {x} {side}");
                if side < 0. {
                    lowest = js::min(lowest, up - first);
                }
            }
        }
        println!("1호선보다 가장 낮은 건넘선 {lowest:.2} m");
        assert!(lowest < -0.8);
    }
    /// 4호선은 건넘선이 붙는 동안 1호선과 거의 같은 높이로 평평하고(범계 쪽 끝만 0.35 m 낮다), 1호선 위를 넘는 자리에서는 열차와 전차선이 지날 만큼 높다.
    #[test]
    fn line_four_is_level_beside_the_crossovers_and_clears_line_one() {
        let db = read();
        let c = trunk(&db, "K4");
        let st = c.stations.iter().find(|s| s.stop.name == "금정").unwrap();
        for out in js::upto(-150., 325., 5.) {
            let y = c.frame(st.d + out * c.dir).y;
            let low = if out < -109. { 0.36 } else { 0.02 };
            assert!((-low..0.02).contains(&(y - 41.8)), "{out}: {y}");
        }
        for out in [686., 709.] {
            let y = c.frame(st.d + out * c.dir).y;
            println!("{out}: {y:.2}");
            assert!(y - 43.13 > 7.5, "{out}: {y}");
        }
    }
}
