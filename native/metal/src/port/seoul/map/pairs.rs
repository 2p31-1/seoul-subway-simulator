//! 상행과 하행의 중심선과 역의 옆 선로만 있는 노선. 하행은 제 중심선에 놓고, 상행과 옆 선로는 역 모형의 배치에서
//! 제 중심선으로 옮긴다(warp.rs). 노선의 way 목록은 scripts/seoul/centreline-ways.txt에 있고, 노선을 더할 때는 `LINES`에 적는다.
//!
//! 굴 안의 지도는 어림으로 그린 선이라 쓰지 않는다. 앱의 자료와 지도의 판이 달라 멀리 떨어진 곳도 그대로 둔다.
use super::centre::{Beside, across, find, sections};
use super::l1::reference;
use super::south::{bends, straight_main};
use crate::course::{Course, MARGIN, STEP, Track};
use crate::js;
use crate::lines::{Line, mix, smoothstep};
use crate::scene::way::{far_siding_at, gap_at, siding_at};

pub const LINES: [&str; 19] =
    ["Kc", "Kd", "Ke", "Kf", "Kh", "Ki", "K2", "K2S", "K3", "K4", "K6", "K7", "K9", "Ka", "Kb", "Kk", "KjD", "Kg", "KfG"];
/// 쓰지 않는 자리에서 이만큼 떨어진 곳부터 옮기기 시작해, 이만큼 떨어지면 온전히 옮긴다.
pub const EASE: [f64; 2] = [20., 220.];
/// 하행이 이보다 멀리 있으면 자료의 판이 다른 것이다.
const APART: f64 = 1.5;
/// 상행의 배치가 이보다 멀리 있으면 다른 선로를 가리키는 것이다.
const FAR: f64 = 6.;
/// 표본마다 옮길 거리에, 쓰지 못하는 자리(None)에서 떨어진 만큼의 몫을 곱한다. `ease`는 옮기기 시작하는 거리와 온전히 옮기는 거리다.
pub fn eased(raw: &[Option<f64>], ease: [f64; 2]) -> Vec<f64> {
    let mut away = vec![f64::INFINITY; raw.len()];
    let mut far = f64::INFINITY;
    for (i, x) in raw.iter().enumerate() {
        far = if x.is_none() { 0. } else { far + STEP };
        away[i] = far;
    }
    far = f64::INFINITY;
    for (i, x) in raw.iter().enumerate().rev() {
        far = if x.is_none() { 0. } else { far + STEP };
        away[i] = js::min(away[i], far);
    }
    raw.iter().zip(away).map(|(x, d)| x.map_or(0., |x| x * smoothstep(ease[0], ease[1], d))).collect()
}
/// 청량리에서 경춘선을 배치의 곧은 선 그대로 두는 길이(정차점의 앞뒤). `rail_curves.rs`가 섬 옆의 선로를 곧게 잡는 길이와 같다.
/// 수인분당선과 한 섬의 두 쪽에 서므로, 0.7 m까지 불룩한 중심선으로 여기서 옮겨 가면 섬이 수인분당선 쪽으로 밀린다.
const ISLAND: f64 = 85.;
/// 다듬은 하행을 제 중심선에 놓는다.
pub fn hold(line: &Line, track: &Track, tunnels: &[u8], x: &mut [f64], z: &mut [f64]) {
    if !line.shared || !LINES.contains(&line.code.as_str()) {
        return;
    }
    let roads = sections(&line.code, "down");
    let n = x.len();
    let island = track.stops.iter().find(|s| line.code == "Kf" && line.stops[s.i].name == "청량리").map(|s| s.d);
    let straight = |i: usize| island.is_some_and(|d| js::abs(i as f64 * STEP - MARGIN - d) < ISLAND);
    // 구간마다 앞 표본에서 이어 찾은 거리. 한 구간이 끊기면 다음에 가까워질 때 처음부터 찾는다.
    let mut last = vec![None::<f64>; roads.len()];
    let way = |i: usize| {
        let (a, b) = (i.saturating_sub(3), (i + 3).min(n - 1));
        let (u, v) = (x[b] - x[a], z[b] - z[a]);
        let run = js::hypot(&[u, v]);
        [u / run, v / run]
    };
    let ways: Vec<[f64; 2]> = (0..n).map(way).collect();
    let raw: Vec<Option<f64>> = (0..n)
        .map(|i| {
            let at = [x[i], z[i]];
            // 굴 안은 쓰지 않으므로 찾지도 않는다.
            if tunnels[i] != 0 || straight(i) {
                last.fill(None);
                return None;
            }
            let found = roads.iter().zip(&mut last).filter_map(|(road, last)| {
                // 이 구간이 옆에 없는 곳에서는 드문드문 다시 찾는다.
                let guess = last.map(|s| s + STEP).or_else(|| (i % 10 == 0).then(|| road.nearest(at)))?;
                let (s, off) = across(road, guess, at, ways[i]).unzip();
                *last = s;
                off
            });
            found.min_by(|a, b| js::abs(*a).total_cmp(&js::abs(*b))).filter(|off| js::abs(*off) < APART)
        })
        .collect();
    for (i, by) in eased(&raw, EASE).into_iter().enumerate() {
        x[i] -= ways[i][1] * by;
        z[i] += ways[i][0] * by;
    }
}
/// 옆 선로가 본선에서 이만큼 떨어질 때까지는 본선과 함께 옮기고, 이만큼 떨어지면 제 중심선에 놓는다. 두 선로의 레일이 서로
/// 비킨 뒤(1.6 m)부터 옮긴다. 더 일찍 옮기면 지도의 분기기가 배치보다 앞에 있는 국수와 평내호평에서 대피선이 본선에 다가갔다가
/// 되돌아 나오고, 본선의 레일까지 민다.
const PART: [f64; 2] = [1.6, 4.1];
/// 지도의 점이 실제 분기기에는 없는 굽이로 꺾여 중심선을 쓰지 않는 옆 선로. 죽전의 하행은 반지름이 42 m, 상행은 131 m, 안산의
/// 상행은 114 m까지 급해지고, 검암의 바깥 본선은 갈라지는 곳에서 487 m로 휜다. 배치가 정한 굽이를 그쪽 본선과 함께 옮긴다.
/// 검암의 하행 본선은 거기에 `straight_main`을 더한다.
pub const BENT: [(&str, &str); 5] = [("Kd", "죽전-down"), ("Kd", "죽전-up"), ("Kd", "안산-up"), ("Ke", "검암-down"), ("Ke", "검암-up")];
/// 역마다 옆 선로(대피선, 통과선)의 중심선에서 잰 거리: 하행 쪽, 상행 쪽. 선로가 없는 역은 비어 있다.
struct Loops(Vec<[Option<Beside>; 2]>);
impl Loops {
    fn of(c: &Course) -> Self {
        // 1호선의 본선은 노선 둘이 나눠 달리므로 역의 옆 선로만 따로 묶었다.
        let group = if matches!(c.line.code.as_str(), "K1" | "K1S") { "l1" } else { &c.line.code };
        let road = |name: &str, way: &str| {
            let road = find(group, &format!("{name}-{way}")).filter(|road| !BENT.contains(&(road.line, road.road)));
            road.map(|road| Beside::of(c, road))
        };
        Self(c.stations.iter().map(|s| ["down", "up"].map(|way| road(&s.stop.name, way))).collect())
    }
}
/// 가장 가까운 역의 옆 선로가 제 중심선에서 있는 자리: 하행 쪽, 상행 쪽.
pub fn loops(c: &Course, d: f64) -> [Option<f64>; 2] {
    let roads = &c.shape.peek(|| Loops::of(c)).0[c.nearest(d).index];
    [0, 1].map(|side| roads[side].as_ref().and_then(|road| road.at(d)))
}
/// 그 두 중심선이 끝나는 데까지의 거리. 중심선이 없는 곳에서는 0이다.
pub fn loop_room(c: &Course, d: f64) -> [f64; 2] {
    let roads = &c.shape.peek(|| Loops::of(c)).0[c.nearest(d).index];
    [0, 1].map(|side| roads[side].as_ref().map_or(0., |road| road.room(d)))
}
/// 옆 선로의 중심선이 반대쪽 본선에 합쳐지는 역(의정부의 북쪽, 천안의 남쪽)이 있다. 배치는 옆 선로를 제 쪽 본선에 붙이므로,
/// 그 자리에서는 반대쪽 본선에서 이만큼 떨어진 곳까지만 중심선을 따른다. 그러지 않으면 본선이 옆 선로에 밀려 휜다.
const ROOM: f64 = 3.3;
/// 배치의 `x`에 있는 옆 선로를 놓을 자리. `other`는 반대쪽 본선의 배치의 자리와 땅 위의 자리다.
pub fn clear(own: f64, x: f64, other: [f64; 2]) -> f64 {
    let way = js::sign(x - other[0]);
    let least = other[1] + way * js::min(ROOM, js::abs(x - other[0]));
    if way < 0. { js::min(own, least) } else { js::max(own, least) }
}
/// 배치의 `x`에 있는 옆 선로를 옮길 거리. `main`은 그쪽 본선의 자리와 옮기는 거리, `own`은 중심선에서 잰 자리다.
pub fn aside(x: f64, [main, by]: [f64; 2], own: Option<f64>) -> f64 {
    let Some(own) = own.filter(|own| js::abs(own - x) < FAR) else { return by };
    mix(by, own - x, smoothstep(PART[0], PART[1], js::abs(x - main)))
}
/// 중심선이 배치보다 본선에 가까울 때 배치의 간격에서 이만큼은 남긴다. 다 다가가면 목에서 두 선로의 레일이 겹친다. 추정.
const HELD: f64 = 0.5;
/// `aside`와 같지만 지도의 분기기가 배치보다 승강장에 가까운 곳(천안~신창)에서는 목에서부터 중심선을 따른다. 본선과 함께
/// 옮기다가 `PART`의 20 m 남짓에서 한꺼번에 중심선으로 가면, 벌어지던 대피선이 되돌아왔다가 다시 벌어지는 S자가 된다.
pub fn aside_early(x: f64, [main, by]: [f64; 2], own: Option<f64>) -> f64 {
    let Some(own) = own.filter(|own| js::abs(own - x) < FAR) else { return by };
    let (side, apart) = (js::sign(x - main), js::abs(x - main));
    let there = (own - main - by) * side;
    if there >= apart {
        return aside(x, [main, by], Some(own));
    }
    main + by + side * js::max(there, HELD * apart) - x
}
/// 중심선의 거리가 배치의 간격의 이만큼 안에서 경계에 다가오면 둥글린다. 승강장 옆에서는 경계에서 이보다 멀다.
const ROUND: f64 = 0.2;
/// `aside_early`와 같은 자리이되, 중심선에서 `HELD`나 배치의 자리로 바뀌는 두 경계를 둥글린다. 꺾인 채로 두면 배치까지 이 자리에
/// 놓는 배방~신창에서 대피선의 반지름이 거기서만 100 m 안팎이 된다.
pub fn aside_rounded(x: f64, [main, by]: [f64; 2], own: Option<f64>) -> f64 {
    let (side, apart) = (js::sign(x - main), js::abs(x - main));
    let Some(own) = own.filter(|own| js::abs(own - x) < FAR && apart > 1e-6) else { return by };
    let larger = |a: f64, b: f64| js::max(a, b) + js::max(0., ROUND - js::abs(a - b)).powi(2) / (4. * ROUND);
    let there = larger((own - main - by) * side / apart, HELD);
    let inside = -larger(-there, -1.);
    main + by + side * apart * mix(inside, there, smoothstep(PART[0], PART[1], apart)) - x
}
/// 지도의 꺾인 점을 피해 굽이를 정해 둔 대피선(south.rs의 `BENDS`)은 승강장 옆에서만 중심선을 따른다. 승강장 끝에서 옮긴 거리를
/// 이만큼 나가는 동안 그쪽 본선이 옮긴 거리로 바꾸어, 정해 둔 굽이를 그대로 지난다.
const LEAVE: f64 = 120.;
/// 선로마다 `[배치의 자리, 땅 위의 자리]`. 옆 선로도 제 중심선에 놓고, 중심선이 없는 것은 그쪽 본선과 함께 옮긴다.
pub fn places(c: &Course, d: f64) -> Option<Vec<[f64; 2]>> {
    /// 상행을 옮길 거리와, 중심선을 쓰는 몫.
    struct Shift(Vec<f64>, Vec<f64>);
    if !LINES.contains(&c.line.code.as_str()) || !reference(c) {
        return None;
    }
    let at = |i: usize| i as f64 * STEP - MARGIN;
    let make = || {
        let beside: Vec<Beside> = sections(&c.line.code, "up").into_iter().map(|road| Beside::of(c, road)).collect();
        let sure = |i: usize| !c.tunnel(at(i));
        let raw = |i: usize| {
            let gap = gap_at(c, at(i));
            // 단선에서는 상행이 따로 없다.
            if gap <= 0.5 || !sure(i) {
                return None;
            }
            let by = beside.iter().filter_map(|road| Some(road.at(at(i))? - gap));
            by.min_by(|a, b| js::abs(*a).total_cmp(&js::abs(*b))).filter(|by| js::abs(*by) < FAR)
        };
        let weight = |i: usize| sure(i).then_some(1.);
        Shift(eased(&(0..c.samples()).map(raw).collect::<Vec<_>>(), EASE), eased(&(0..c.samples()).map(weight).collect::<Vec<_>>(), EASE))
    };
    let shift: &Shift = c.memo.peek(make);
    let i = js::round((d + MARGIN) / STEP) as usize;
    let (by, weight) = (shift.0[i], shift.1[i]);
    let gap = gap_at(c, d);
    let mains = [[0.; 2], [gap, by]];
    let apart = |x: &f64| js::abs(*x) > 0.5 && js::abs(x - gap) > 0.5;
    let near = Some(siding_at(c, d)).filter(apart);
    let far = Some(far_siding_at(c, d)).filter(apart).filter(|x| near.is_none_or(|s| js::abs(x - s) > 0.5));
    if by == 0. && near.is_none() && far.is_none() {
        return None;
    }
    let loops = &c.shape.peek(|| Loops::of(c)).0[c.nearest(d).index];
    let s = c.nearest(d);
    let past = js::abs(d - s.d) - s.half;
    let bent = past > 0. && bends(c, d);
    let loops = [(near, 0), (far, 1)].into_iter().filter_map(|(x, side)| {
        let x = x?;
        if bent {
            let end = s.d + js::sign(d - s.d) * s.half;
            let from = if side == 0 { siding_at(c, end) } else { far_siding_at(c, end) };
            let held = loops[side].as_ref().and_then(|road| road.at(end)).map(|own| own - from).filter(|by| js::abs(*by) < FAR);
            let by = held.map_or(mains[side][1], |held| mix(held * weight, mains[side][1], smoothstep(0., LEAVE, past)));
            return Some([x, x + by]);
        }
        let own = loops[side].as_ref().and_then(|road| road.at(d)).map(|own| clear(x + (own - x) * weight, x, [[gap, gap + by], [0.; 2]][side]));
        let straight = if side == 0 { straight_main(c, d) } else { 0. };
        Some([x, x + aside(x, mains[side], own) + straight])
    });
    Some([Some([0.; 2]), (gap > 0.5).then_some([gap, gap + by])].into_iter().flatten().chain(loops).collect())
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::Database;

    /// 땅 위에서 상행이 제 중심선에서 0.3 m 안에 있는 몫. 굴의 앞뒤와 자료의 판이 다른 곳은 옮겨 가는 자리라 빠진다.
    #[test]
    fn the_road_up_keeps_to_its_own_line() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut bad = vec![];
        for key in LINES {
            let [c, _] = db.trunk(key);
            let (mut open, mut off) = (0, 0);
            for (name, up) in [("down", false), ("up", true)] {
                let roads = sections(key, name);
                for d in js::through(0., c.length, 10.) {
                    let near = js::through(d - 220., d + 220., 20.).any(|d| c.tunnel(d) || gap_at(&c, d) < 0.5);
                    if near || crate::seoul::trunk::shares(&c, d) {
                        continue;
                    }
                    let p = c.place(d, if up { gap_at(&c, d) * c.layout_sign(d) } else { 0. }, 0.);
                    let found = roads.iter().filter_map(|road| Some(across(road, road.nearest([p.x, p.z]), [p.x, p.z], [p.dx, p.dz])?.1));
                    // 30 m 넘게 떨어진 것은 이 노선의 다른 구간이다.
                    let Some(x) = found.min_by(|a, b| js::abs(*a).total_cmp(&js::abs(*b))).filter(|x| js::abs(*x) < 30.) else { continue };
                    open += 1;
                    if js::abs(x) > 0.3 {
                        off += 1;
                        if off % 10 == 1 {
                            println!("{key} {} {} {:+.0} m: {x:+.2} m", road_name(up), c.nearest(d).stop.name, d - c.nearest(d).d);
                        }
                    }
                }
            }
            println!("{key}: 땅 위 {open}점 가운데 0.3 m 넘는 곳 {off}");
            if f64::from(off) > 0.03 * f64::from(open) {
                bad.push(format!("{key} {off}/{open}"));
            }
        }
        assert!(bad.is_empty(), "{bad:?}");
    }
    /// 청량리의 섬 옆에서 경춘선은 곧다. 한 섬의 반대쪽에 서는 수인분당선과 나란해야 한다.
    #[test]
    fn the_island_of_cheongnyangni_stands_on_a_straight_road() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("Kf");
        let s = c.stations.iter().find(|s| s.stop.name == "청량리").unwrap().d;
        let (p, q) = (c.frame(s), c.frame(s + 80.));
        let run = js::hypot(&[q.x - p.x, q.z - p.z]);
        for t in js::through(0., 80., 5.) {
            let r = c.frame(s + t);
            let off = ((r.z - p.z) * (q.x - p.x) - (r.x - p.x) * (q.z - p.z)) / run;
            assert!(js::abs(off) < 0.05, "{t:+.0} m: {off:.3} m");
        }
    }
    /// 승강장 옆에서 옆 선로가 제 중심선에서 0.3 m 안에 있는가. 어긋난 역은 모두 적는다.
    #[test]
    fn the_loops_beside_a_platform_keep_to_their_own_lines() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (mut seen, mut bad) = (0, vec![]);
        for key in LINES.into_iter().chain(["K1", "K1S"]) {
            let [c, _] = db.trunk(key);
            let loops = Loops::of(&c);
            for (st, roads) in c.stations.iter().zip(&loops.0) {
                for (up, road) in [false, true].into_iter().zip(roads) {
                    let Some(road) = road else { continue };
                    for d in [-0.7, 0., 0.7].map(|x| st.d + x * st.half) {
                        let (x, main) = if up { (far_siding_at(&c, d), gap_at(&c, d)) } else { (siding_at(&c, d), 0.) };
                        let near = js::through(d - 220., d + 220., 20.).any(|d| c.tunnel(d));
                        if near || js::abs(x - main) < 2.5 {
                            continue;
                        }
                        // 다른 노선의 줄기를 타는 역은 그 줄기의 옮김을 따른다.
                        if crate::seoul::trunk::shares(&c, d) {
                            println!("{key} {} {}: 줄기를 탐", st.stop.name, road_name(up));
                            continue;
                        }
                        let sign = c.layout_sign(d);
                        let Some(own) = road.at(d) else {
                            bad.push(format!("{key} {} {} {:+.0} m: 옆에 중심선이 없음", st.stop.name, road_name(up), d - st.d));
                            continue;
                        };
                        let off = c.frame(d).onto(x * sign) * sign - own;
                        seen += 1;
                        if js::abs(off) > 0.3 {
                            bad.push(format!("{key} {} {} {:+.0} m: 배치 {x:.2}, 지도 {own:.2}, 남은 {off:+.2} m", st.stop.name, road_name(up), d - st.d));
                        }
                    }
                }
            }
        }
        println!("옆 선로 {seen}점");
        assert!(bad.is_empty() && seen > 100, "{seen}\n{}", bad.join("\n"));
    }
    fn road_name(up: bool) -> &'static str {
        if up { "상행" } else { "하행" }
    }
}
