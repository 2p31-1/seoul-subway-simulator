//! 반대 방향의 선로를 기준 선형의 차선으로 만든다.
//!
//! 노선마다 하행 `Course` 하나를 기준으로 삼는다. 상행 열차는 자기 점열이 아니라
//! 기준 선형에서 `gap_at`만큼 떨어진 선로를 달린다. 상행의 거리도 호 길이가 아니라
//! 기준 거리를 뒤집은 값(`length - d`)이고, 좌우도 기준 선형에 수직으로 잰다. 그래서
//! 역 중심, 승강장 끝, 터널 입구처럼 거리로 적은 것이 어느 쪽에서 보아도 같은 자리다.
//! 열차의 차 간격처럼 레일을 따라 재는 길이는 `Course::shift`로 옮긴다.
//! docs/rail-map.md 참고.
use super::rail_map::{BACK, rail_section, road_rise};
use super::track_spacing::loop_station;
use super::trunk::{trunk_edge, trunk_rise};
use crate::js;
use crate::samples::Samples;
use crate::course::{Course, MARGIN, Platform, STEP, Track, TrackStop, elevation};
use crate::lines::{Line, clamp, mix, smoothstep};
use crate::scene::turnout::platform_reach;
use crate::scene::way::gap_at;
use crate::warp::Warp;
use std::collections::HashMap;
use std::sync::Arc;

/// 기준 선형 위의 한 차선.
pub struct Lane {
    /// 기준 선형.
    pub course: Arc<Course>,
    /// 상행 `Course`의 표본마다 x, z, 레일 높이, 방위각. 따로 두어 그 `Course`의 표본과 한 벌을 나눠 쓴다.
    pub points: [Samples<f64>; 4],
    /// 그 표본마다의 옮김. 기준 선형에 옮기는 것이 없으면 비어 있다.
    warps: Arc<[Warp]>,
}
impl std::fmt::Debug for Lane {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Lane({} {})", self.course.line.code, self.points[0].len())
    }
}
impl PartialEq for Lane {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.course, &other.course) && self.points == other.points
    }
}
/// 기준 선형의 차선을 달리는 상행 `Course`. 하행 열차가 상행의 정차 표지를 세울 때 쓴다.
#[derive(Clone)]
pub struct Facing(pub Arc<Course>);
impl std::fmt::Debug for Facing {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "Facing({})", self.0.line.code)
    }
}
impl PartialEq for Facing {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
/// 응암순환처럼 한 선로를 한 방향으로만 쓰는 곳에서 두 선로가 얼마나 벌어져 있는가. 한 선로면 0,
/// 고리 밖이면 1이다. 고리의 첫 역(역촌)과 끝 역(구산)에서는 승강장을 온전히 벗어난 뒤에
/// 벌어진다. 승강장 가운데에서 갈리면 차선이 옆으로 뛰어, 그 차선을 달리는 차체에 맞춘
/// 승강장 끝이 선로에서 4 m 물러난다. 응암의 앞뒤 300 m는 고리에 드는 열차가 이 차선을
/// 따르므로(seoul/eungam.rs) 그대로 둔다.
fn paired(c: &Course, d: f64) -> f64 {
    const CLEAR: f64 = 60.;
    const EASE: f64 = 200.;
    if c.line.code != "K6" {
        return 1.;
    }
    let s = c.before(d);
    let looped = |s: &&Platform| loop_station(&s.stop.code);
    let (first, second) = (Some(s).filter(looped), c.stations.get(s.index + 1).filter(looped));
    if first.is_some() && second.is_some() {
        return 0.;
    }
    let far = [first, second].into_iter().flatten().map(|s| js::abs(d - s.d) - s.half - CLEAR);
    far.map(|far| smoothstep(0., EASE, far)).fold(1., js::min)
}
/// 두 선로의 높이 차에서, 자료의 잔차는 지우고 따로 오르내리는 구간만 남긴다.
/// 1.2 m 넘게 벌어지는 곳을 찾아 다시 만나는 자리까지 넓힌다. 남긴 높이는 자료보다 5 cm 낮고, `exact`이면 떨어진
/// 곳에서 자료 그대로다. 그러면 만나는 끝의 비탈이 4 % 가팔라져, 3.5 %에 가까운 9호선은 한도를 넘는다.
fn part(own: &mut [f64], exact: bool) {
    const APART: f64 = 1.2;
    const MEET: f64 = 0.05;
    let mut kept = vec![0f64; own.len()];
    let mut i = 0;
    while i < own.len() {
        if own[i].abs() < APART {
            i += 1;
            continue;
        }
        let side = own[i].signum();
        let from = own[..i].iter().rposition(|y| y * side < MEET).map_or(0, |k| k + 1);
        let to = own[i..].iter().position(|y| y * side < MEET).map_or(own.len(), |k| i + k);
        for k in from..to {
            // 만나는 끝에서는 0으로 이어지고, 떨어진 곳에서는 자료의 높이 그대로다.
            let apart = own[k] * side;
            kept[k] = side * if !exact { apart - MEET } else if apart < APART { (apart - MEET) * APART / (APART - MEET) } else { apart };
        }
        i = to;
    }
    own.copy_from_slice(&kept);
}
impl Lane {
    /// 상행의 거리를 기준 거리로, 또는 그 반대로 바꾼다.
    pub fn reference(&self, d: f64) -> f64 {
        self.course.length - d
    }
    /// 표본이 `n`개인 상행 `Course`의 옮김.
    pub fn warps(&self, n: usize) -> Arc<[Warp]> {
        if self.warps.is_empty() || self.warps.len() == n { self.warps.clone() } else { self.warps[..n].into() }
    }
}
/// 지상과 고가의 간격을 지도에서 잰 값으로 쓰는 계통. 맡은 레인이 그림을 보고 더한다.
const MEASURED: &[&str] = &[
    "K8", //
    "K2", "K2S", "K3", "K6", "K7", "Ka", "Kb", "Kg", "Kh", "Kj", "KjD", "Kk", "Km", "Kp", // map-solo
    "K4", "Kd", "Ke", // map-south
    "K1", "K1S", // map-l1
];
/// 기준 표본마다 반대 선로가 얼마나 높은지. `level`은 기준 거리에서 상행 자료의 높이.
fn rises(c: &Course, level: impl Fn(f64) -> f64) -> Vec<f64> {
    let at = |i: usize| i as f64 * STEP - MARGIN;
    let mut out: Vec<f64> = (0..c.samples()).map(|i| level(at(i)) - c.frame(at(i)).y).collect();
    part(&mut out, c.line.code.starts_with("K1"));
    let mut out = crate::spread::map(out.len(), |i| trunk_rise(c, at(i), out[i] + super::map::fit_rise(c, at(i))));
    if let Some(section) = rail_section(c) {
        for (i, y) in out.iter_mut().enumerate().filter(|(i, _)| (section.a..=section.z).contains(&at(*i))) {
            // 지도의 상행이 하행보다 먼저 끝나는 자리부터는 이미 구한 높이를 둔다.
            *y = Some(road_rise(c, BACK, at(i))).filter(|y| y.is_finite()).unwrap_or(*y);
        }
    }
    // 단선에서는 한 선로이므로 높이도 하나다. 분기기를 지난 60 m에서 저마다의 높이로 옮긴다.
    for [a, z] in c.track.sections.iter().flatten().filter_map(|s| s.single) {
        for (i, y) in out.iter_mut().enumerate() {
            *y *= smoothstep(0., 60., js::max(a - at(i), at(i) - z));
        }
    }
    out
}
/// 순환선(`round`는 한 바퀴의 길이)에서 두 끝 너머의 거리를 한 바퀴 안으로 옮긴다.
fn around(d: f64, round: Option<f64>) -> f64 {
    round.filter(|round| !(0. ..=*round).contains(&d)).map_or(d, |round| d.rem_euclid(round))
}
/// 지상과 고가에서 두 선로의 간격을 상행 자료의 점열에서 잰 값과, 그 값을 얼마나 쓰는지.
/// `old`는 기준 거리를 상행 자료의 거리로 바꾼다. 승강장과 분기기, 단선, 터널은 노선마다
/// 정한 식이 맞으므로 0이고, 그 끝에서 100 m에 걸쳐 잰 값으로 옮긴다. 지상의 상대식
/// 승강장 사이는 그 역에서 잰 값들의 가운데 값 하나로 곧게 둔다.
fn spreads(c: &Course, up: &Track, old: impl Fn(f64) -> f64 + Sync) -> Vec<[f64; 2]> {
    const EASE: f64 = 100.;
    const SMOOTH: f64 = 30.;
    // 단선이 두 선로로 갈라지는 분기점에서 이만큼은 식을 섞지 않고 잰 값만 쓴다.
    const THROAT: f64 = 250.;
    // 차체가 스치지 않을 가장 좁은 간격과, 한 노반으로 볼 가장 넓은 간격.
    // 성수의 지선은 본선 두 선로와 섬식 승강장 둘을 사이에 두고 갈라져 나온다.
    // 청라국제도시는 섬을 사이에 두고 14 m 벌어진다.
    let widest = match c.line.code.as_str() {
        "K2S" => 25.,
        "Ke" => 15.,
        _ => 13.,
    };
    // 인천 1호선의 계양에서 OSM의 두 선은 330 m 동안 3 m 안팎까지 붙는다. 차체가 스칠 간격이라 그린 이의 오차로 보고,
    // 옆 구간인 계양~귤현의 가운데 값 4.1 m로 받친다(추정).
    let narrowest = if c.line.code == "Ka" { 4.1 } else { c.line.train.width + 0.6 };
    let limits = [narrowest, widest];
    let south = matches!(c.line.code.as_str(), "K4" | "Kd" | "Ke");
    let n = c.samples();
    // 순환선에서는 시작한 역 너머도 한 바퀴를 돈 자리다. 두 끝에서 같은 값을 재야 넘어갈 때 선로가 옮겨 가지 않는다.
    let round = c.closed_circuit().then_some(c.length);
    let at = |i: usize| around(i as f64 * STEP - MARGIN, round);
    let from = |d: f64, stop: f64| {
        let far = js::abs(d - stop);
        round.map_or(far, |round| js::min(far, round - far))
    };
    let measure = |d: f64| {
        let (p, sign, near) = (c.frame(d), c.layout_sign(d), old(d));
        let from = up.path.partition_point(|q| q[2] < near - 200.).saturating_sub(1);
        let to = (up.path.partition_point(|q| q[2] < near + 200.) + 1).min(up.path.len());
        let local = |q: &[f64; 3]| {
            let (x, z) = (q[0] - p.x, q[1] - p.z);
            (x * p.dx + z * p.dz, (z * p.dx - x * p.dz) * sign)
        };
        let across = up.path[from..to].windows(2).filter_map(|w| {
            let ((u, x), (v, y)) = (local(&w[0]), local(&w[1]));
            (u * v <= 0. && u != v).then(|| x + (y - x) * u / (u - v))
        });
        across.min_by(|a, b| a.abs().total_cmp(&b.abs())).filter(|x| *x > 0. && *x < 45.)
    };
    let single = |d: f64| c.track.sections.iter().flatten().filter_map(|s| s.single).any(|[a, z]| d > a - 122. && d < z + 122.);
    let mapped: Vec<Option<f64>> = crate::spread::map(n, |i| (0. ..=c.length).contains(&at(i)).then(|| measure(at(i))).flatten());
    // 단선의 분기점에서 두 선로 쪽으로 나온 거리.
    let fork = |d: f64| {
        let roads = c.track.sections.iter().flatten().filter_map(|s| s.single);
        roads.map(|[a, z]| js::max(a - d, d - z)).fold(f64::INFINITY, js::min)
    };
    // 선형을 매끄럽게 하면 분기점에서도 두 선로가 조금 떨어진 것으로 잰다. 단선에서는 두 선로가
    // 하나이므로, 분기점에서 0이 되도록 그만큼을 60 m에 걸쳐 뺀다.
    let ends: Vec<(f64, f64)> = c.track.sections.iter().flatten().filter_map(|s| s.single).flat_map(|[a, z]| {
        let first = |i: Option<usize>| i.and_then(|i| mapped.get(i).copied().flatten()).unwrap_or(0.);
        [(a, first((0..n).rev().find(|&i| at(i) < a))), (z, first((0..n).find(|&i| at(i) > z)))]
    }).collect();
    let left = |d: f64| {
        let near = ends.iter().min_by(|p, q| (p.0 - d).abs().total_cmp(&(q.0 - d).abs()));
        near.map_or(0., |(end, gap)| gap * (1. - smoothstep(0., 60., (d - end).abs())))
    };
    let throat = |i: usize| (0. ..THROAT).contains(&fork(at(i))) && mapped[i].is_some() && !c.tunnel(at(i));
    let open_pair = |s: &Platform| {
        // 곤지암과 부발은 본선 바깥에 승강장이 있고 그 너머가 대피선이다.
        // 4호선, 수인분당선, 공항철도도 안쪽의 두 가닥이 본선이다.
        let main = s.siding.is_none() || (c.line.code == "Kh" || south) && s.siding.as_deref() == Some("inner");
        s.outside && s.side < 0. && main && s.layout.as_deref() == Some("side") && !single(s.d)
    };
    // 지상의 섬식 승강장은 너비에서 정한 간격을 지키고, 그 밖의 목은 잰 대로 벌어진다.
    // 공항철도의 청라국제도시와 수인분당선의 왕십리는 승강장 사이도 잰 값이다.
    let open_island = |s: &Platform| {
        let main = matches!(s.siding.as_deref(), None | Some("flank")) && s.stop.code != "211";
        s.outside && s.side > 0. && main && s.layout.as_deref() == Some("island") && !single(s.d)
    };
    // 경강선의 승강장은 열차보다 길다. 그 끝까지 간격이 같아야 가장자리가 곧다.
    let kh = c.line.code == "Kh";
    let long = |s: &Platform| if kh { js::max(platform_reach(c, s, -1.), platform_reach(c, s, 1.)) } else { s.half };
    let steady = super::map::steady_gap(c);
    // 여주의 섬 앞에서는 두 선로가 13 m에서 천천히 모여 440~480 m에서야 한 간격이 된다(OSM).
    let alike = |d: f64| {
        let isles = c.stations.iter().filter(|s| kh && open_island(s));
        isles.map(|s| smoothstep(380., 480., js::abs(d - s.d))).fold(1., js::min)
    };
    let halls: Vec<(f64, f64, f64)> = c
        .stations
        .iter()
        .filter(|s| open_pair(s) || open_island(s))
        .filter_map(|s| {
            if open_island(s) && !south {
                return Some((s.d, long(s) + 10., gap_at(c, s.d)));
            }
            let mut own: Vec<f64> = (0..n).filter(|&i| from(at(i), s.d) < s.half).filter_map(|i| mapped[i]).collect();
            own.sort_by(f64::total_cmp);
            // 종점에서는 상행 자료가 승강장에 닿기 전에 끝나기도 한다. 가장 가까운 값을 쓴다.
            let beyond = || {
                let near = (0..n).filter(|&i| from(at(i), s.d) < s.half + EASE);
                near.filter_map(|i| mapped[i].map(|x| (from(at(i), s.d), x))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|v| v.1)
            };
            let even = steady.filter(|s| s.1).map(|s| s.0);
            even.or_else(|| own.get(own.len() / 2).copied()).or_else(beyond).map(|x| (s.d, long(s) + 10., clamp(x, limits[0], limits[1])))
        })
        .collect();
    // 아직 쓸 수 없는 자리까지의 거리를 앞뒤로 훑어 잰다.
    let shut = |i: usize| {
        let d = at(i);
        let s = c.nearest(d);
        let far = js::abs(d - s.d);
        if halls.iter().any(|h| h.0 == s.d) && (far < s.half + 25. || !(0. ..=c.length).contains(&d)) {
            return false;
        }
        // 바깥의 대피선은 본선의 간격을 바꾸지 않는다.
        let forked = !matches!(s.siding.as_deref(), None | Some("flank" | "inner")) || s.layout.as_deref() == Some("stacked");
        mapped[i].is_none() || c.tunnel(d) || single(d) && !throat(i) || far < s.half + if forked { 190. } else { 25. }
    };
    let mut room = vec![f64::INFINITY; n];
    for i in 0..n {
        room[i] = if shut(i) { 0. } else if i > 0 { room[i - 1] + STEP } else { room[0] };
    }
    for i in (0..n - 1).rev() {
        room[i] = js::min(room[i], room[i + 1] + STEP);
    }
    (0..n)
        .map(|i| {
            // 단선 안에서는 두 선로가 하나다. 다른 값을 두면 분기점을 낀 두 표본 사이에서 섞여 나온다.
            if fork(at(i)) <= 0. {
                return [0., 0.];
            }
            // 분기점에서는 두 선로가 만나므로 평균하는 폭을 줄이고 0까지 좁아지게 둔다.
            let throat = throat(i);
            let (wide, least) = if throat { (js::min(SMOOTH, fork(at(i))), 0.) } else { (SMOOTH, limits[0]) };
            let reach = (wide / STEP) as usize;
            let part = &mapped[i.saturating_sub(reach)..(i + reach + 1).min(n)];
            let (sum, count) = part.iter().flatten().fold((0., 0.), |(s, k), x| (s + x, k + 1.));
            let over = if throat { left(at(i)) } else { 0. };
            let gap = if count > 0. { clamp(sum / count - over, least, limits[1]) } else { 0. };
            let gap = steady.filter(|_| count > 0.).map_or(gap, |s| mix(gap, s.0, alike(at(i))));
            let open = if throat { 1. } else if room[i].is_finite() { smoothstep(0., EASE, room[i]) } else { 1. };
            // 굴 입구가 바로 앞에 있어도 승강장 사이는 곧다.
            let hall = halls.iter().map(|(d, half, own)| (js::abs(at(i) - d) - half, *own)).min_by(|a, b| a.0.total_cmp(&b.0));
            match hall {
                Some((far, own)) if far < EASE => {
                    let gap = if count > 0. { gap } else { own };
                    [mix(own, gap, smoothstep(0., EASE, far)), js::max(open, 1. - smoothstep(0., EASE / 2., far))]
                }
                Some((_, own)) if count == 0. => [own, open],
                _ => [gap, open],
            }
        })
        .collect()
}
/// 지도에서 잰 간격을 쓰는 곳에서는 그 값을, 아니면 `own`을 돌려준다.
pub fn mapped_spread(c: &Course, d: f64, own: f64) -> f64 {
    let Some([gap, w]) = spread_at(c, d) else { return own };
    if w == 0. { own } else { mix(own, gap, w) }
}
/// 잰 간격과, 그 값을 얼마나 쓰는지. 재지 못한 자리의 간격은 0이다.
pub fn spread_at(c: &Course, d: f64) -> Option<[f64; 2]> {
    let spread = c.track.spread.as_ref()?;
    let t = clamp((d + MARGIN) / STEP, 0., spread.len() as f64 - 1.);
    let i = (t as usize).min(spread.len() - 2);
    Some(std::array::from_fn(|k| mix(spread[i][k], spread[i + 1][k], t - i as f64)))
}
fn opposite(course: Arc<Course>) -> Lane {
    let c = &*course;
    let point = |i: usize| {
        let d = c.length - (i as f64 * STEP - MARGIN);
        let (side, part) = (gap_at(c, d) * c.layout_sign(d), paired(c, d));
        let p = c.place(d, side * part, c.beside(d));
        // 옮김은 고리에서도 배치의 간격에서 본다.
        let warp = if part == 1. { p.warp } else { c.frame(d).warp.aside(side) };
        ([p.x, p.z, p.y, p.yaw + std::f64::consts::PI], warp.back())
    };
    let rows: Vec<([f64; 4], Warp)> = crate::spread::map(c.samples(), point);
    let points = std::array::from_fn(|k| rows.iter().map(|p| p.0[k]).collect());
    let warps: Arc<[Warp]> = if c.has_warps() { rows.iter().map(|p| p.1).collect() } else { Arc::default() };
    Lane { course, points, warps }
}

fn reversed<T, U>(list: &[T], each: impl Fn(&T) -> U) -> Vec<U> {
    list.iter().rev().map(each).collect()
}
/// 한쪽 승강장에만 붙은 셋째 선로(강동, 광명사거리, 새절, 수서)를 반대 방향에서도
/// 적는다. 거리는 그대로 두고 반대 선로에서 잰다(`scene/turnout.rs`의 `lone_road`).
/// 셋째 선로까지의 거리는 사이에 낀 섬의 너비로 정하므로 그 섬에 서는 쪽의 너비를 함께 쓴다.
fn mirror_third_roads(pair: &mut [Track; 2]) {
    let seen = |own: &TrackStop| match own.siding.as_deref()? {
        "beside" => Some("across".to_string()),
        "behind" => Some("beyond".to_string()),
        _ => None,
    };
    let [down, up] = pair;
    for (a, b) in down.stops.iter_mut().zip(up.stops.iter_mut().rev()) {
        if let Some(kind) = seen(a) {
            (b.siding, b.isle) = (Some(kind), a.width.or(Some(0.)));
        } else if let Some(kind) = seen(b) {
            (a.siding, a.isle) = (Some(kind), b.width.or(Some(0.)));
        }
    }
}
/// `pair[1]`을 `pair[0]`이 만드는 기준 선형의 차선으로 바꾼다. 역의 성격(승강장
/// 번호, 문이 열리는 쪽, 대피선)은 상행의 것을 두고, 자리와 높이는 기준을 따른다.
/// 돌려주는 것은 바뀐 `pair`로 `Course::new`가 지을 두 선형과 표본이 같은 선형이다. 끝선과 건너편 열차는
/// `pair`의 것이 아니므로 `again`으로 옮겨 쓴다. 바꾸지 않았으면 None이다.
pub fn share_track(line: &Arc<Line>, pair: &mut [Track; 2]) -> Option<[Arc<Course>; 2]> {
    let [down, up] = &*pair;
    if down.stops.len() != up.stops.len() || down.stops.iter().zip(up.stops.iter().rev()).any(|(a, b)| a.i != b.i) {
        return None;
    }
    mirror_third_roads(pair);
    let [down, up] = &*pair;
    let build = |dir: f64, track: Track| {
        let track = Arc::new(track);
        Arc::new(Course::new(line, dir, &HashMap::from([(line.code.clone(), [track.clone(), track])])))
    };
    // 다듬은 평면과 높이가 `like`와 같은 선형. 1호선은 `rise`가 생기면 더 바짝 다듬으므로 그때는 처음부터 짓는다.
    let relay = |like: &Course, track: Track| {
        if line.code.starts_with("K1") && like.track.rise.is_some() != track.rise.is_some() {
            return build(1., track);
        }
        Arc::new(like.relaid(Arc::new(track)))
    };
    let circle = line.code == "K2" && line.stops[0].code == line.stops[line.stops.len() - 1].code;
    let round = down.stops.last().filter(|_| circle).map(|last| last.d);
    // 상행 자료의 거리. 역과 역 사이는 비례로 옮긴다.
    let old = |d: f64| {
        let d = around(d, round);
        let i = down.stops.partition_point(|s| s.d < d).clamp(1, down.stops.len() - 1);
        let n = up.stops.len();
        let ([a, b], [u, v]) = ([down.stops[i - 1].d, down.stops[i].d], [up.stops[n - i].d, up.stops[n - 1 - i].d]);
        u + clamp((d - a) / (b - a), 0., 1.) * (v - u)
    };
    let mut rough = build(1., down.clone());
    if MEASURED.contains(&line.code.as_str()) {
        let spread = spreads(&rough, up, old).into();
        rough = relay(&rough, Track { spread: Some(spread), ..down.clone() });
    }
    // 광교 너머에서는 두 선로가 함께 내려가 차량기지의 선로에 잇는다.
    let yard = |d: f64| super::map::terminal_yards::beyond(&rough, d);
    let rise: Samples<f64> = rises(&rough, |d| if yard(d) { rough.frame(d).y } else { elevation(&up.profile, old(d)) }).into();
    // 두 선로를 지나는 차체가 모두 닿지 않는 승강장 끝선을 두 방향이 함께 쓴다.
    let mut shared = Track { rise: Some(rise.clone()), spread: rough.track.spread.clone(), ..down.clone() };
    // 더 긴 열차가 서는 승강장에서 짧은 열차가 서는 자리. 그 자리에서도 끝선에 닿지 않아야 한다.
    let mut up = up.clone();
    super::berths::berth(&rough, &mut shared.stops, &mut up.stops);
    // 두 승강장이 어긋난 종점에서는 마주 오는 열차가 이 열차의 정차점 맞은편이 아니라 제 정차점에 선다.
    for (a, b) in shared.stops.iter_mut().zip(up.stops.iter_mut().rev()) {
        let apart = super::map::set_back(line, a.i);
        a.ahead[1] += apart;
        b.ahead[1] += apart;
    }
    let up = &up;
    let mut like = rough.clone();
    if line.code == "K1" || line.code == "K1S" || super::map::pairs::LINES.contains(&line.code.as_str()) {
        // 옆 노선을 떼고 짓는다. 구내의 배치가 옆 노선을 물으면 그 노선이 다시 이 선형을 짓는다.
        let bare = Track { others: None, fork: None, guests: vec![], ..shared.clone() };
        like = relay(&like, bare);
        shared.warp = super::map::warps(&like);
    }
    let front = relay(&like, shared.clone());
    let back = build(-1., mirrored(up, &shared, opposite(front.clone())));
    for (k, stop) in shared.stops.iter_mut().enumerate() {
        let own = || front.stations[k].edge.max(back.stations[back.stations.len() - 1 - k].edge);
        stop.edge = Some(trunk_edge(&rough.track.trunks, stop.d).unwrap_or_else(own));
    }
    // 아래의 선형들은 표본이 같고 승강장 끝선과 건너편 열차만 다르다.
    let again = |like: &Course, track: Track| Arc::new(like.again(Arc::new(track)));
    let lane = opposite(again(&front, shared.clone()));
    let mut length = 0.;
    let [x, z, ..] = &lane.points;
    let step = |i: usize| {
        let k = i.saturating_sub(1);
        length += js::hypot(&[x[i] - x[k], z[i] - z[k]]);
        length
    };
    shared.beside_run = Some((0..x.len()).map(step).collect());
    // 상행이 타는 역도 기준 선형에 지으므로, 그 기준 선형에서도 건너편 열차를 알아야 한다.
    // 서로를 붙잡아 지워지지 않는 고리가 되지 않게, 그 건너편은 한 겹에서 끝난다.
    let Lane { points, warps, .. } = lane;
    let over = |facing: Option<Facing>| {
        let course = again(&front, Track { facing, ..shared.clone() });
        mirrored(up, &shared, Lane { course, points: points.clone(), warps: warps.clone() })
    };
    let across = build(-1., over(None));
    pair[1] = over(Some(Facing(across.clone())));
    shared.facing = Some(Facing(again(&across, pair[1].clone())));
    pair[0] = shared;
    Some([front, across])
}
/// 기준 `down`을 뒤집어 차선 위의 상행으로 만든다.
fn mirrored(up: &Track, down: &Track, lane: Lane) -> Track {
    let line = lane.course.line.clone();
    let length = lane.course.length;
    let to = |d: f64| length - d;
    let span = |&[a, b]: &[f64; 2]| [to(b), to(a)];
    let point = |&[d, y]: &[f64; 2]| [to(d), y];
    let stops: Vec<TrackStop> = up
        .stops
        .iter()
        .zip(down.stops.iter().rev())
        .map(|(own, at)| TrackStop {
            d: to(at.d) - super::map::set_back(&line, own.i),
            span: at.span,
            platform_length: at.platform_length,
            reach: at.reach,
            edge: at.edge,
            ground: at.ground,
            rail_z: at.rail_z,
            platform_depth: at.platform_depth,
            elevation_source: at.elevation_source.clone(),
            ..own.clone()
        })
        .collect();
    let skip = (MARGIN / STEP) as usize;
    let count = (length / STEP).ceil() as usize + 1;
    let path = (0..count).map(|i| [lane.points[0][skip + i], lane.points[1][skip + i], i as f64 * STEP]).collect();
    let zones = down.zones.iter().enumerate().rev().map(|(i, z)| {
        let from = down.zones.get(i + 1).map_or(0., |next| to(next[0]));
        [from, z[1], z[2]]
    });
    Track {
        path,
        stops,
        zones: zones.collect(),
        profile: reversed(&down.profile, |p| [to(p[0]), p[1], p[2]]),
        surface: reversed(&down.surface, |leg| reversed(leg, point)),
        water: down.water.as_ref().map(|w| reversed(w, span)),
        ground: down.ground.as_ref().map(|g| reversed(g, point)),
        sections: down.sections.as_ref().map(|s| {
            reversed(s, |s| super::track_spacing::RunningSection { metres: s.metres, single: s.single.as_ref().map(span) })
        }),
        change_at: down.change_at.map(to),
        han: down.han.as_ref().map(|h| crate::course::HanCrossing {
            north: to(h.north),
            south: to(h.south),
            yongsan: to(h.yongsan),
            noryangjin: to(h.noryangjin),
            road: h.road.clone(),
        }),
        rails: down.rails.as_ref().map(|r| super::rail_map::Rails { from: to(r.to), to: to(r.from), level: reversed(&r.level, point) }),
        rise: None,
        beside_run: None,
        spread: None,
        facing: None,
        trunks: vec![],
        lane: Some(Arc::new(lane)),
        ..up.clone()
    }
}
