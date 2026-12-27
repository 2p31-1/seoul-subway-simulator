//! 상행과 하행 두 줄의 중심선만 있는 노선. 하행은 제 중심선에 놓고, 상행은 역 모형의 배치에서 제 중심선으로
//! 옮긴다(warp.rs). 노선의 way 목록은 scripts/seoul/centreline-ways.txt에 있고, 노선을 더할 때는 `LINES`에 적는다.
//!
//! 굴 안의 지도는 어림으로 그린 선이라 쓰지 않는다. 앱의 자료와 지도의 판이 달라 멀리 떨어진 곳도 그대로 둔다.
use super::centre::{Beside, across, centre};
use super::l1::reference;
use crate::course::{Course, MARGIN, STEP};
use crate::js;
use crate::lines::{Line, smoothstep};
use crate::scene::way::{far_siding_at, gap_at, siding_at};

pub const LINES: [&str; 5] = ["Kc", "Kd", "Ke", "Kf", "Ki"];
/// 쓰지 않는 자리에서 이만큼 떨어진 곳부터 옮기기 시작해, 이만큼 떨어지면 온전히 옮긴다.
const EASE: [f64; 2] = [20., 220.];
/// 하행이 이보다 멀리 있으면 자료의 판이 다른 것이다.
const APART: f64 = 1.5;
/// 상행의 배치가 이보다 멀리 있으면 다른 선로를 가리키는 것이다.
const FAR: f64 = 6.;
/// 지도의 점을 믿을 수 없는 곳: 노선, 가운데(x, z), 반지름. 원덕 앞의 다리(OSM 1317367600, 1317367602)는 두 점이 이웃과
/// 6~8 m 어긋나 본선에 있을 수 없는 S자가 된다. 어느 점이 틀렸는지는 가릴 사진이 없다.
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
/// 선로마다 `[배치의 자리, 땅 위의 자리]`. 두 선로 사이의 선로는 가까운 본선과 함께 옮긴다.
pub fn places(c: &Course, d: f64) -> Option<Vec<[f64; 2]>> {
    struct Shift(Vec<f64>);
    if !LINES.contains(&c.line.code.as_str()) || !reference(c) {
        return None;
    }
    let at = |i: usize| i as f64 * STEP - MARGIN;
    let make = || {
        let beside = Beside::of(c, centre(&c.line.code, "up"));
        let raw = |i: usize| {
            let gap = gap_at(c, at(i));
            let p = c.frame(at(i));
            if unsure(&c.line.code, p.x, p.z) {
                return None;
            }
            // 단선에서는 상행이 따로 없다.
            let by = beside.at(at(i)).filter(|_| gap > 0.5 && !c.tunnel(at(i)))? - gap;
            (js::abs(by) < FAR).then_some(by)
        };
        Shift(eased(&(0..c.samples()).map(raw).collect::<Vec<_>>()))
    };
    let by = c.memo.peek(make).0[js::round((d + MARGIN) / STEP) as usize];
    if by == 0. {
        return None;
    }
    let gap = gap_at(c, d);
    let between = |x: &f64| *x > 0.5 && *x < gap - 0.5;
    let siding = Some(siding_at(c, d)).filter(between);
    let far = Some(far_siding_at(c, d)).filter(between).filter(|x| siding.is_some_and(|s| *x > s + 0.5));
    let own = [Some([0.; 2]), Some([gap, gap + by]), siding.map(|x| [x; 2]), far.map(|x| [x, x + by])];
    Some(own.into_iter().flatten().collect())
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
    fn road_name(up: bool) -> &'static str {
        if up { "상행" } else { "하행" }
    }
}
