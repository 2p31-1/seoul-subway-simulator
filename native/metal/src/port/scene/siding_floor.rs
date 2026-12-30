//! 땅 위에서 본선과 그 옆 측선 사이의 자갈 바닥. 두 노반은 따로 깔려, 땅이 낮은 곳에서는 사이가 콘크리트 옹벽과
//! 자갈 벽 사이의 도랑이 되었다(동두천 남쪽). 병점 남쪽의 운전실 영상(ABSAeSrvsG8 2370~2382초)에서는
//! 나란한 선로가 한 노반 위에 있다. 다른 역의 측선도 그렇다고 본 것과 아래의 치수는 추정이다.
use super::ballast::shoulder_stone;
use super::geometry::Batch;
use super::platform_bed::TOP;
use super::sidetrack_support::on_platform;
use super::way::gap_at;
use super::wayside::road_axes;
use super::yard_joins::{beside, modelled, on_course};
use crate::course::Course;
use crate::geom::{Vector3, v3};
use crate::js;
use crate::lines::mix;
use crate::seoul::map::l1::open_roads;
use crate::seoul::map::terminal_yards::floor_end;

/// 이보다 좁으면 두 노반이 맞닿는다.
const CLOSE: f64 = 4.6;
/// 두 선로의 중심이 이만큼 떨어질 때까지 한 바닥이고, 그 뒤로는 벌어지는 만큼 바닥이 땅으로 내려간다.
const LEVEL: f64 = 9.;
const FAR: f64 = 12.;
/// 바닥이 본선의 슬래브와 측선의 노반 밑으로 들어가는 자리.
const MAIN: f64 = 2.3;
const SIDE: f64 = 1.95;
/// 이보다 높이가 다르거나 땅이 낮으면 저마다의 둑이다.
const STEP: f64 = 0.5;
const DEEP: f64 = 3.2;
const PIECE: f64 = 4.;
const TILE: f64 = 1.48;
/// 측선의 받침 높이에서 레일까지.
const RAIL: f64 = 0.593;

/// 바닥의 단면: 측선 쪽과 본선 쪽의 가장자리.
pub type Edge = [Vector3; 2];

/// 측선의 한 점에서 `side` 쪽 가장 가까운 선로까지의 바닥. `d`와 `own`은 노선에서 본 그 점의 자리이고, `rail`은
/// 측선의 레일 높이다.
fn edge(c: &Course, [d, own]: [f64; 2], rail: f64, side: f64, clear: &dyn Fn(f64, f64, f64) -> bool) -> Option<Edge> {
    if d < 0. || d > c.length || c.tunnel(d) || modelled(c, d) {
        return None;
    }
    let road = road_axes(c, d, true).into_iter().filter(|q| (q - own) * side > 0.5).min_by(|p, q| ((p - own) * side).total_cmp(&((q - own) * side)))?;
    let gap = (road - own) * side;
    if !(CLOSE..FAR).contains(&gap) {
        return None;
    }
    let at = |out: f64, y: f64| {
        let p = c.place(d, (road - side * out) * c.layout_sign(d), 0.);
        v3(p.x, y, p.z)
    };
    let rise = open_roads(c, d).into_iter().flatten().find(|r| js::abs(r[0] - road) < 0.3).map(|r| r[1]);
    let rise = rise.unwrap_or_else(|| if js::abs(road - gap_at(c, d)) < 0.3 { c.beside(d) } else { 0. });
    let main = c.frame(d).y + rise;
    if js::abs(main - rail) > STEP {
        return None;
    }
    let sunk = TOP - js::max(0., gap - LEVEL);
    // 승강장이나 길, 다른 측선이 사이에 있으면 깔지 않는다.
    let open = [2.5, gap / 2., gap - 1.8].into_iter().all(|out| {
        let p = at(out, 0.);
        clear(p.x, p.z, mix(main, rail, out / gap) + TOP) && !on_platform(c, p.x, p.z)
    });
    open.then(|| [at(gap - SIDE, rail + sunk), at(MAIN, main + sunk)])
}
/// 측선 한 칸의 양쪽에서 이어지는 바닥들. `y`와 `h`는 두 끝의 받침 높이다.
pub fn floors(c: &Course, [x, z, u, v]: [f64; 4], y: f64, h: f64, clear: &dyn Fn(f64, f64, f64) -> bool) -> Vec<Vec<Edge>> {
    let count = js::max(1., js::ceil(js::hypot(&[u - x, v - z]) / PIECE)) as usize;
    let mut out = vec![];
    // 다른 노선의 구내나 먼 측선은 여기서 거른다.
    let Some([d, own]) = on_course(c, (x + u) / 2., (z + v) / 2.) else { return out };
    if !road_axes(c, d, true).iter().any(|road| js::abs(road - own) < FAR + 10.) {
        return out;
    }
    let spots: Vec<_> = (0..=count)
        .map(|i| {
            let t = i as f64 / count as f64;
            (beside(c, mix(x, u, t), mix(z, v, t), d), mix(y, h, t) + RAIL)
        })
        .collect();
    for side in [-1., 1.] {
        let mut run = vec![];
        for &(spot, rail) in &spots {
            match edge(c, spot, rail, side, clear) {
                Some(edge) => run.push(edge),
                None => out.push(std::mem::take(&mut run)),
            }
        }
        out.push(run);
    }
    out.retain(|run| run.len() > 1);
    out
}
/// 지도의 측선 한 칸과 두 끝의 받침 높이.
pub type Lane = ([f64; 4], [f64; 2]);
/// 끝역 너머에서 본선이 배경 선로로 넘어간 뒤(`floor_end`), `own`에서 오른쪽의 가장 가까운 측선까지 이어지는 바닥. 역의 바닥은 넘기는
/// 자리에서 끝나, 둑 위의 네 선로 사이가 거기서 땅으로 뚝 떨어졌다(오이도). 선로를 따라 내려가 땅에 닿으면 끝난다. 달리는 노선의 선로가 그
/// 너머에 없으므로 `floors`는 여기에 깔지 못한다.
pub fn past_floors(c: &Course, own: Lane, others: &[Lane], ground: &dyn Fn(f64, f64) -> f64) -> Vec<Vec<Edge>> {
    /// 넘기는 자리에서 이만큼까지만 깐다. 그 앞에서 바닥이 땅에 닿는다(셈).
    const LONG: f64 = 110.;
    /// 바닥이 땅에서 이보다 낮게 떠 있으면 끝낸다.
    const LOW: f64 = 0.5;
    /// 두 선로의 높이가 이만큼까지 다르면 바닥이 옆으로 기운다. 지도의 마디가 엇갈려 비탈이 꺾이는 자리에서 0.6 m쯤 다르다(셈).
    const LEAN: f64 = 1.;
    let Some([d, out]) = floor_end(c) else { return vec![] };
    let f = c.frame(d);
    let (dx, dz) = (f.dx * out, f.dz * out);
    let to = |x: f64, z: f64| [(x - f.x) * dx + (z - f.z) * dz, (z - f.z) * dx - (x - f.x) * dz];
    let at = |t: f64, q: f64, y: f64| v3(f.x + dx * t - dz * q, y, f.z + dz * t + dx * q);
    // 넘기는 자리에서 `t`만큼 나간 단면에서 이 칸의 옆 거리와 받침 높이.
    let spot = |&([x, z, u, v], [y, h]): &Lane, t: f64| {
        let ([a, p], [b, q]) = (to(x, z), to(u, v));
        let k = (t - a) / (b - a);
        (js::abs(b - a) > 0.05 && (-1e-6..=1. + 1e-6).contains(&k)).then(|| (mix(p, q, k), mix(y, h, k)))
    };
    let ([x, z, u, v], _) = own;
    let (a, b) = (to(x, z)[0], to(u, v)[0]);
    let (from, till) = (js::max(0., js::min(a, b)), js::min(LONG, js::max(a, b)));
    if till - from < 0.05 {
        return vec![];
    }
    let edge = |t: f64| {
        let (q, y) = spot(&own, t)?;
        let (p, h) = others.iter().filter_map(|o| spot(o, t)).filter(|(p, _)| *p > q + 0.5).min_by(|a, b| a.0.total_cmp(&b.0))?;
        if !(CLOSE..FAR).contains(&(p - q)) || js::abs(h - y) > LEAN {
            return None;
        }
        let edge = [at(t, q + SIDE, y + RAIL + TOP), at(t, p - SIDE, h + RAIL + TOP)];
        edge.iter().any(|e| e.y - ground(e.x, e.z) > LOW).then_some(edge)
    };
    let count = js::max(1., js::ceil((till - from) / PIECE)) as usize;
    let (mut out, mut run) = (vec![], vec![]);
    for i in 0..=count {
        match edge(mix(from, till, i as f64 / count as f64)) {
            Some(edge) => run.push(edge),
            None => out.push(std::mem::take(&mut run)),
        }
    }
    out.push(run);
    out.retain(|run| run.len() > 1);
    out
}
/// `ground`는 땅의 높이다. 땅이 바닥보다 높은 곳에서는 땅에 가려진다.
pub fn draw_floors(b: &Batch, row: [f64; 4], y: f64, h: f64, ground: &dyn Fn(f64, f64) -> f64, clear: &dyn Fn(f64, f64, f64) -> bool) {
    let shallow = |x: f64, z: f64, level: f64| level - ground(x, z) < DEEP && clear(x, z, level);
    lay(b, floors(&b.course, row, y, h, &shallow), ground);
}
/// 바닥들을 자갈로 깔고 두 끝을 땅까지 막는다.
pub fn lay(b: &Batch, runs: Vec<Vec<Edge>>, ground: &dyn Fn(f64, f64) -> f64) {
    for run in runs {
        let (key, color) = shoulder_stone(&b.kit, 0xb9b2a4);
        // 무늬는 지도의 미터로 깔아 이웃한 칸과 이어진다. 값이 커지지 않게 40장마다 새로 센다.
        let corner = js::floor(run[0][0].x / (40. * TILE)) * 40.;
        let row = js::floor(run[0][0].z / (40. * TILE)) * 40.;
        let place = |p: Vector3| (p, [p.x / TILE - corner, p.z / TILE - row]);
        for w in run.windows(2) {
            let [[p, s], [q, r]] = [w[0], w[1]];
            let up = (q.z - p.z) * (s.x - p.x) - (q.x - p.x) * (s.z - p.z);
            let corners = if up < 0. { [q, p, s, r] } else { [p, q, r, s] };
            b.quad_uv(key, corners.map(place), color);
        }
        // 끝을 땅까지 막는다. 다음 칸으로 이어지는 끝에서는 바닥에 가린다.
        let last = run.len() - 1;
        for (end, next) in [(run[0], run[1]), (run[last], run[last - 1])] {
            let [p, s] = end;
            let foot = |p: Vector3| v3(p.x, js::min(p.y, ground(p.x, p.z)) - 0.3, p.z);
            // 안쪽에서 바깥을 보는 방향과 같은 쪽을 보게 돌린다.
            let outward = (p.x - next[0].x) * (s.z - p.z) - (p.z - next[0].z) * (s.x - p.x);
            let [p, s] = if outward > 0. { [s, p] } else { [p, s] };
            b.quad(key, foot(p), foot(s), s, p, color, TILE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::Database;

    /// 동두천 남쪽의 본선 옆에 나란한 측선을 놓아 본다.
    #[test]
    fn a_floor_joins_a_siding_to_the_main_and_sinks_as_they_part() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for c in db.trunk("K1") {
            let st = c.stations.iter().find(|s| s.stop.name == "동두천").unwrap();
            let d = st.d - c.dir * 425.;
            for side in [-1., 1.] {
                // 측선은 가장 바깥 본선의 `side` 쪽에 있다.
                let outer = |d: f64| road_axes(&c, d, true).into_iter().map(|x| x * side).fold(f64::NEG_INFINITY, js::max) * side;
                let floor = |gap: f64, up: f64| {
                    let at = |d: f64| c.place(d, (outer(d) + side * gap) * c.layout_sign(d), up - RAIL);
                    let (p, q) = (at(d), at(d + 12.));
                    floors(&c, [p.x, p.z, q.x, q.z], p.y, q.y, &|_, _, _| true)
                };
                let near = floor(6., 0.);
                assert_eq!(near.len(), 1, "{} {side}", c.dir);
                for [p, s] in &near[0] {
                    let [a, b] = [p, s].map(|p| on_course(&c, p.x, p.z).unwrap());
                    assert!(js::abs(js::abs(a[1] - b[1]) - (6. - MAIN - SIDE)) < 0.1, "{a:?} {b:?}");
                    let main = c.frame(b[0]).y;
                    assert!(p.y < main && p.y > main - 0.9 && js::abs(p.y - s.y) < STEP, "{p:?} {s:?} {main}");
                }
                let parted = floor(10.5, 0.);
                assert!(parted.iter().flatten().all(|e| e[1].y < c.frame(d).y - 1.), "{} {side}", c.dir);
                assert!(!parted.is_empty());
                // 멀거나 바싹 붙었거나 높이가 다른 측선은 저마다의 둑에 있다.
                assert!(floor(13., 0.).is_empty() && floor(4., 0.).is_empty() && floor(6., 1.6).is_empty());
            }
        }
    }
}
