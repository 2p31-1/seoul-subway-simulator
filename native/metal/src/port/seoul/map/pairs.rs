//! 상행과 하행의 중심선과 역의 옆 선로만 있는 노선. 하행은 제 중심선에 놓고, 상행과 옆 선로는 역 모형의 배치에서
//! 제 중심선으로 옮긴다(warp.rs). 노선의 way 목록은 scripts/seoul/centreline-ways.txt에 있고, 노선을 더할 때는 `LINES`에 적는다.
//!
//! 굴 안의 지도는 어림으로 그린 선이라 쓰지 않는다. 앱의 자료와 지도의 판이 달라 멀리 떨어진 곳도 그대로 둔다.
use super::centre::{Beside, across, centre, find};
use super::l1::reference;
use crate::course::{Course, MARGIN, STEP};
use crate::js;
use crate::lines::{Line, mix, smoothstep};
use crate::scene::way::{far_siding_at, gap_at, siding_at};

pub const LINES: [&str; 6] = ["Kc", "Kd", "Ke", "Kf", "Kh", "Ki"];
/// 쓰지 않는 자리에서 이만큼 떨어진 곳부터 옮기기 시작해, 이만큼 떨어지면 온전히 옮긴다.
const EASE: [f64; 2] = [20., 220.];
/// 하행이 이보다 멀리 있으면 자료의 판이 다른 것이다.
const APART: f64 = 1.5;
/// 상행의 배치가 이보다 멀리 있으면 다른 선로를 가리키는 것이다.
const FAR: f64 = 6.;
/// 지도의 선이 이어지는 곳에서 꺾이는 자리: 노선, 가운데(x, z), 반지름. 원덕 앞의 다리(OSM 1317367600, 1317367602)는 위성
/// 사진(2025-04-20)과 1~2 m 안에서 맞지만, 그 서쪽 2.5 km쯤은 지도의 선이 남쪽으로 8 m쯤 벗어나 있어 이음매가 S자가 된다.
/// 실제 선로는 매끈하다. 서쪽을 제자리로 옮길 만큼 정확한 자료는 없어(사진에서 잰 오차 1~2 m) 다리 앞뒤만 쓰지 않는다.
const UNSURE: [(&str, [f64; 2], f64); 1] = [("Kc", [49700., 10680.], 250.)];
fn unsure(key: &str, x: f64, z: f64) -> bool {
    UNSURE.iter().any(|(line, [a, b], r)| *line == key && js::hypot(&[x - a, z - b]) < *r)
}

/// 표본마다 옮길 거리에, 쓰지 못하는 자리(None)에서 떨어진 만큼의 몫을 곱한다.
fn eased(raw: &[Option<f64>]) -> Vec<f64> {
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
    raw.iter().zip(away).map(|(x, d)| x.map_or(0., |x| x * smoothstep(EASE[0], EASE[1], d))).collect()
}
/// 다듬은 하행을 제 중심선에 놓는다.
pub fn hold(line: &Line, tunnels: &[u8], x: &mut [f64], z: &mut [f64]) {
    if !line.shared || !LINES.contains(&line.code.as_str()) {
        return;
    }
    let road = centre(&line.code, "down");
    let (n, mut last) = (x.len(), None::<f64>);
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
            let found = across(road, last.map_or_else(|| road.nearest(at), |s| s + STEP), at, ways[i]);
            last = found.map(|(s, _)| s);
            found.map(|(_, off)| off).filter(|off| tunnels[i] == 0 && js::abs(*off) < APART && !unsure(&line.code, x[i], z[i]))
        })
        .collect();
    for (i, by) in eased(&raw).into_iter().enumerate() {
        x[i] -= ways[i][1] * by;
        z[i] += ways[i][0] * by;
    }
}
/// 옆 선로가 본선에서 이만큼 떨어질 때까지는 본선과 함께 옮기고, 이만큼 떨어지면 제 중심선에 놓는다.
const PART: [f64; 2] = [0.5, 2.5];
/// 역마다 옆 선로(대피선, 통과선)의 중심선에서 잰 거리: 하행 쪽, 상행 쪽. 선로가 없는 역은 비어 있다.
struct Loops(Vec<[Option<Beside>; 2]>);
impl Loops {
    fn of(c: &Course) -> Self {
        let road = |name: &str, way: &str| find(&c.line.code, &format!("{name}-{way}")).map(|road| Beside::of(c, road));
        Self(c.stations.iter().map(|s| ["down", "up"].map(|way| road(&s.stop.name, way))).collect())
    }
}
/// 배치의 `x`에 있는 옆 선로를 옮길 거리. `main`은 그쪽 본선의 자리와 옮기는 거리, `own`은 중심선에서 잰 자리다.
fn aside(x: f64, [main, by]: [f64; 2], own: Option<f64>) -> f64 {
    let Some(own) = own.filter(|own| js::abs(own - x) < FAR) else { return by };
    mix(by, own - x, smoothstep(PART[0], PART[1], js::abs(x - main)))
}
/// 선로마다 `[배치의 자리, 땅 위의 자리]`. 옆 선로도 제 중심선에 놓고, 중심선이 없는 것은 그쪽 본선과 함께 옮긴다.
pub fn places(c: &Course, d: f64) -> Option<Vec<[f64; 2]>> {
    /// 상행을 옮길 거리와, 중심선을 쓰는 몫.
    struct Shift(Vec<f64>, Vec<f64>);
    if !LINES.contains(&c.line.code.as_str()) || !reference(c) {
        return None;
    }
    let at = |i: usize| i as f64 * STEP - MARGIN;
    let make = || {
        let beside = Beside::of(c, centre(&c.line.code, "up"));
        let sure = |i: usize| {
            let p = c.frame(at(i));
            !unsure(&c.line.code, p.x, p.z) && !c.tunnel(at(i))
        };
        let raw = |i: usize| {
            let gap = gap_at(c, at(i));
            // 단선에서는 상행이 따로 없다.
            let by = beside.at(at(i)).filter(|_| gap > 0.5 && sure(i))? - gap;
            (js::abs(by) < FAR).then_some(by)
        };
        let weight = |i: usize| sure(i).then_some(1.);
        Shift(eased(&(0..c.samples()).map(raw).collect::<Vec<_>>()), eased(&(0..c.samples()).map(weight).collect::<Vec<_>>()))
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
    let loops = &c.memo.peek(|| Loops::of(c)).0[c.nearest(d).index];
    let loops = [(near, 0), (far, 1)].into_iter().filter_map(|(x, side)| {
        let x = x?;
        let own = loops[side].as_ref().and_then(|road| road.at(d)).map(|own| x + (own - x) * weight);
        Some([x, x + aside(x, mains[side], own)])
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
            for (road, up) in [("down", false), ("up", true)] {
                let road = centre(key, road);
                for d in js::through(0., c.length, 10.) {
                    let near = js::through(d - 220., d + 220., 20.).any(|d| c.tunnel(d) || gap_at(&c, d) < 0.5 || unsure(key, c.frame(d).x, c.frame(d).z));
                    if near || crate::seoul::trunk::shares(&c, d) {
                        continue;
                    }
                    let p = c.place(d, if up { gap_at(&c, d) * c.layout_sign(d) } else { 0. }, 0.);
                    let Some((_, x)) = across(road, road.nearest([p.x, p.z]), [p.x, p.z], [p.dx, p.dz]) else { continue };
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
    /// 승강장 옆에서 옆 선로가 제 중심선에서 0.3 m 안에 있는가. 어긋난 역은 모두 적는다.
    #[test]
    fn the_loops_beside_a_platform_keep_to_their_own_lines() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let (mut seen, mut bad) = (0, vec![]);
        for key in LINES {
            let [c, _] = db.trunk(key);
            let loops = Loops::of(&c);
            for (st, roads) in c.stations.iter().zip(&loops.0) {
                for (up, road) in [false, true].into_iter().zip(roads) {
                    let Some(road) = road else { continue };
                    for d in [-0.7, 0., 0.7].map(|x| st.d + x * st.half) {
                        let (x, main) = if up { (far_siding_at(&c, d), gap_at(&c, d)) } else { (siding_at(&c, d), 0.) };
                        let near = js::through(d - 220., d + 220., 20.).any(|d| c.tunnel(d) || unsure(key, c.frame(d).x, c.frame(d).z));
                        if near || js::abs(x - main) < PART[1] {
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
