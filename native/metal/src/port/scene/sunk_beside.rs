//! 회기와 청량리 사이에서 경의중앙선과 경춘선 옆을 달리던 1호선이 지하로 내려가는 비탈.
//!
//! OSM에서 1호선의 두 선로는 땅을 판 길로 내려가(405047381, 772050083, 405054042) 굴로 들어간다
//! (405047382). 옹벽의 두께와 높이, 굴의 머리벽은 추정이다. 옆 노선의 장면에서는 1호선이 내려가는 길을,
//! 1호선의 장면에서는 옆 노선을 받치는 옹벽과 흙을 이 파일로 짓는다. 남영에서 서울역(지상)으로 오르는 서울
//! 급행의 장면에서도 그 옆에서 굴로 내려가는 1호선을 같은 모형으로 짓는다.
//! 금천구청의 남쪽에서 두 경부 본선 사이를 내려가는 시흥연결선(OSM 310013691, 310013692)도 여기에 있다.
use super::ballast::ballast;
use super::geometry::*;
use super::other_lines::{axis, line_code, other_roads, rise};
use super::rail_ground::{bank_surface, rail_street};
use super::way::{far_siding_at, gap_at, interval, outer_axis, siding_at};
use crate::course::{Course, Frame};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::Mat;
use crate::seoul::map::l1::open_roads;

/// 이 노선의 레일에서 이만큼 낮아지면 옹벽 사이로 본다.
const LOWER: f64 = -0.15;
/// 굴의 어귀보다 깊은 높이.
const DEEP: f64 = -16.;
/// 이보다 멀리 떨어진 비탈과의 사이에는 저마다의 비탈이 있다.
const APART: f64 = 24.;
/// 1호선은 굴의 어귀에서 경의중앙선 하행에서 27 m 떨어져 있다. 선로를 짓는 한 토막이 어귀를 지나서까지
/// 이어져도 비탈이 끊기지 않게 더 멀리까지 본다.
const SUNK_APART: f64 = 46.;
const CONCRETE: u32 = 0xb7b4aa;
/// 레일에서 굴의 천장까지.
const SOFFIT: f64 = 5.6;

/// 이 노선의 옆에서 내려가는 1호선.
pub struct Sunk {
    /// 배치 좌표에서 1호선이 있는 쪽.
    pub side: f64,
    /// 이 노선에 가까운 선로와 먼 선로의 번호.
    near: usize,
    far: usize,
}
impl Sunk {
    pub fn far(&self, c: &Course, d: f64) -> f64 {
        axis(c, self.far, d)
    }
    fn up(&self, c: &Course, d: f64) -> f64 {
        js::min(rise(c, self.near, d), rise(c, self.far, d))
    }
    /// 1호선 쪽에서 이 노선의 높이로 달리는 맨 바깥 선로.
    fn edge(&self, c: &Course, d: f64) -> f64 {
        let near = axis(c, self.near, d);
        let level = other_roads(c).filter(|(_, [a, z])| (*a..=*z).contains(&d)).filter(|(i, _)| js::abs(rise(c, *i, d)) < 1. && !ramps(c, *i));
        let inside = level.map(|(i, _)| axis(c, i, d)).filter(|x| (near - x) * self.side > 2.);
        inside.fold(outer_axis(c, d, self.side), |e, x| if (x - e) * self.side > 0. { x } else { e })
    }
}
fn ramps(c: &Course, i: usize) -> bool {
    line_code(c, i).is_some_and(|code| code == "K1")
}
/// 1호선이 굴로 내려가는 옆의 두 역. 서울 급행(K1S)은 서울역과 남영 사이에서 본다.
fn by_the_ramp(c: &Course, name: &str) -> bool {
    matches!(name, "회기" | "청량리") || c.line.code == "K1S" && matches!(name, "서울역" | "남영")
}
/// `d`에서 이 노선의 옆을 내려가는 1호선.
pub fn sunk(c: &Course, d: f64) -> Option<Sunk> {
    if !(c.line.code.starts_with("Kc") || c.line.code.starts_with("Kf") || c.line.code == "K1S") {
        return None;
    }
    beside(c, d, SUNK_APART, &|i| ramps(c, i) && (DEEP..LOWER).contains(&rise(c, i, d)))
}
/// `a..z`의 어디든 1호선이 내려가면 그 비탈과, 두 선로가 모두 땅 위에 있는 구간. 선로는 굴의 어귀에서
/// 끝나므로 토막의 가운데만 보면 어귀가 걸린 토막이 통째로 빠진다.
fn sunk_within(c: &Course, a: f64, z: f64) -> Option<(Sunk, [f64; 2])> {
    let here = other_roads(c).filter(|(i, [u, v])| ramps(c, *i) && js::min(z, *v) - js::max(a, *u) > 0.05);
    let [from, to] = here.fold([a, z], |e, (_, [u, v])| [js::max(e[0], u), js::min(e[1], v)]);
    let s = sunk(c, (from + to) / 2.)?;
    let ends = other_roads(c).filter(|(i, _)| *i == s.near || *i == s.far).map(|(_, e)| e);
    let span = ends.fold([f64::NEG_INFINITY, f64::INFINITY], |e, p| [js::max(e[0], p[0]), js::min(e[1], p[1])]);
    Some((s, span))
}
/// 1호선의 장면에서, 내려가는 1호선 옆에 높이 남은 경의중앙선과 경춘선.
fn risen(c: &Course, d: f64) -> Option<Sunk> {
    if !c.line.code.starts_with("K1") {
        return None;
    }
    let high = |i: usize| (-LOWER..-DEEP).contains(&rise(c, i, d));
    beside(c, d, APART, &|i| matches!(line_code(c, i), Some("Kc" | "Kf")) && high(i))
}
fn beside(c: &Course, d: f64, apart: f64, wanted: &dyn Fn(usize) -> bool) -> Option<Sunk> {
    if !c.line.shared || !by_the_ramp(c, &c.nearest(d).stop.name) {
        return None;
    }
    let here = other_roads(c).filter(|(i, [a, z])| (*a..=*z).contains(&d) && wanted(*i));
    let mut roads: Vec<(f64, usize)> = here.map(|(i, _)| (axis(c, i, d), i)).collect();
    js::sort_by(&mut roads, |p, q| p.0 - q.0);
    let (first, last) = (*roads.first()?, *roads.last()?);
    let (left, right) = (outer_axis(c, d, -1.), outer_axis(c, d, 1.));
    let row = if last.0 < left - 1. {
        (left - last.0 < apart).then_some(Sunk { side: -1., near: last.1, far: first.1 })
    } else if first.0 > right + 1. {
        (first.0 - right < apart).then_some(Sunk { side: 1., near: first.1, far: last.1 })
    } else {
        None
    };
    row.filter(|s| js::abs(axis(c, s.far, d) - axis(c, s.near, d)) < 24.)
}
/// `x`가 이 노선과 내려가는 1호선 사이이거나 1호선의 위인가. 이 노선의 비탈과 옹벽은 여기에 서지 않는다.
pub fn over_sunk(c: &Course, d: f64, x: f64) -> bool {
    sunk(c, d).or_else(|| risen(c, d)).is_some_and(|s| (x - outer_axis(c, d, s.side)) * s.side > 0. && (s.far(c, d) + s.side * 2.75 - x) * s.side > 0.)
}
/// 이 노선의 맨 바깥 선로에서 1호선 쪽 옹벽의 안쪽 면까지. 노반의 슬래브는 여기까지만 깐다.
pub fn slab_beside(c: &Course, a: f64, z: f64, side: f64) -> Option<f64> {
    let s = sunk(c, (a + z) / 2.).filter(|s| s.side == side)?;
    let room = |d: f64| js::abs(axis(c, s.near, d) - outer_axis(c, d, side));
    Some(js::max(1.6, js::min_of([a, (a + z) / 2., z].into_iter().map(room)) - 1.98))
}
/// 이 노선의 장면에서 1호선이 내려가는 옹벽 사이인가. 나무는 이 밖에 심는다.
pub fn in_ramp(c: &Course, x: f64, z: f64, room: f64) -> bool {
    struct Way(Vec<[f64; 2]>);
    let points = || {
        let express = c.line.code == "K1S";
        let here = |s: &&crate::course::Platform| by_the_ramp(c, &s.stop.name) && express == matches!(&*s.stop.name, "서울역" | "남영");
        let stops = || c.stations.iter().filter(here).map(|s| s.d);
        let (from, to) = (stops().fold(f64::INFINITY, js::min), stops().fold(f64::NEG_INFINITY, js::max));
        let mut out = vec![];
        for d in js::upto(from, js::max(from, to), 4.).take_while(|d| d.is_finite()) {
            let Some(s) = sunk(c, d) else { continue };
            let (near, far) = (axis(c, s.near, d), s.far(c, d));
            out.extend([near, (near + far) / 2., far].map(|x| c.place(d, x * c.layout_sign(d), 0.)).map(|p| [p.x, p.z]));
        }
        if let Some(link) = link(c) {
            for d in js::upto(link.ends[0], link.ends[1], 4.) {
                let [l, r] = link.axes(c, d);
                out.extend([l, (l + r) / 2., r].map(|x| c.place(d, x * c.layout_sign(d), 0.)).map(|p| [p.x, p.z]));
            }
        }
        Way(out)
    };
    c.memo.peek(points).0.iter().any(|p| js::hypot(&[p[0] - x, p[1] - z]) < 3.4 + room)
}
/// 1호선의 옆에 높이 남은 노선을 받치는 옹벽과 윗면, 바깥쪽의 비탈.
pub fn risen_way(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    let Some(s) = risen(c, (a + z) / 2.) else { return };
    let ends = other_roads(c).find(|(i, _)| *i == s.near).map(|(_, e)| e);
    let [a, z] = ends.map_or([a, z], |e| [js::max(a, e[0]), js::min(z, e[1])]);
    if z - a < 0.05 {
        return;
    }
    let side = s.side;
    // 옆 노선의 장면에서 이쪽 옹벽이 서는 자리와 같다.
    let face = |d: f64| {
        let own = outer_axis(c, d, side);
        let room = (axis(c, s.near, d) - own) * side;
        own + side * js::max(1.85, js::min(2.75, room - 1.95))
    };
    let top = |d: f64| rise(c, s.near, d) - 0.5;
    let far = |d: f64| s.far(c, d) + side * 3.;
    let (centre, wide) = (|d: f64| (face(d) + far(d)) / 2., |d: f64| js::abs(far(d) - face(d)));
    let level = |d: f64, _: f64, y: f64| if y > 0. { top(d) } else { -1. };
    let along = |shift| Sweep { shift: Some(shift), height: Some(&level), ..Sweep::default() };
    let wall = if side > 0. { [P(0., 0.), P(0., 1.)] } else { [P(0., 1.), P(0., 0.)] };
    b.sweep_with(Mat::CEMENT, a, z, &wall, CONCRETE, 2., 2.5, along(&face));
    let kerb = |d: f64| face(d) + side * 0.12;
    let cap = |d: f64, _: f64, y: f64| top(d) + y;
    b.sweep_with(
        Mat::CEMENT,
        a,
        z,
        &[P(-0.18, -0.1), P(-0.18, 0.14), P(0.18, 0.14), P(0.18, 0.)],
        0xc9c6bc,
        1.,
        2.5,
        Sweep { shift: Some(&kerb), height: Some(&cap), ..Sweep::default() },
    );
    let bed = wide((a + z) / 2.);
    b.sweep_with(ballast(&b.kit), a, z, &[P(-bed / 2., 1.), P(bed / 2., 1.)], 0xb5ad9f, 1.48, 2.5, Sweep { stretch: Some(&|d| wide(d) / bed), ..along(&centre) });
    // 바깥쪽은 풀이 난 비탈로 땅까지 내려간다.
    let mut slope = vec![P(0., 0.), P(side * 1.5, -0.7), P(side * 6., -3.7), P(side * 15., -10.)];
    if side < 0. {
        slope.reverse();
    }
    b.sweep_with(bank_surface(b), a, z, &slope, 0xffffff, 23., 2.5, Sweep { shift: Some(&far), height: Some(&cap), ..Sweep::default() });
    interval(
        a,
        z,
        10.,
        &mut |d, _| b.box_(Mat::BASE, d, face(d) - side * 0.005, (top(d) - 0.6) / 2., 0.02, top(d) + 0.6, 0.04, 0x77736a),
        0.,
    );
}
/// 바닥과 두 옹벽, 이 노선까지의 땅, 굴의 어귀.
pub fn sunk_way(b: &Batch, a: f64, z: f64) {
    const THICK: f64 = 0.24;
    let c = &*b.course;
    let Some((s, [first, last])) = sunk_within(c, a, z) else { return };
    let (a, z) = (js::max(a, first), js::min(z, last));
    if z - a < 0.05 {
        return;
    }
    let side = s.side;
    // 두 옹벽의 안쪽 면. 이 노선의 선로가 바로 옆이면 옹벽은 그 사이의 좁은 틈에 선다.
    let near = |d: f64| {
        let x = axis(c, s.near, d);
        let room = (x - s.edge(c, d)) * side;
        x - side * js::max(1.85, js::min(2.75, room - 1.95))
    };
    let far = |d: f64| s.far(c, d) + side * 2.5;
    let (centre, wide) = (|d: f64| (near(d) + far(d)) / 2., |d: f64| js::abs(far(d) - near(d)));
    let floor = |d: f64| s.up(c, d) - 0.56;
    let brim = |_: f64| -0.44;
    // 땅이 이 노선보다 높으면 바깥쪽 옹벽이 그 위까지 올라간다.
    let bank = |d: f64| js::max(-0.25, js::min(4., rail_street(c, d, far(d) + side * 4., -6.) + 0.6));
    let height = |d: f64, _: f64, y: f64| match y as i32 {
        0 => floor(d),
        1 => brim(d),
        2 => bank(d),
        _ => floor(d) - 1.,
    };
    let t = THICK / wide((a + z) / 2.);
    let (left, right) = if side > 0. { (1., 2.) } else { (2., 1.) };
    let wall = |points: &[ProfilePoint], key: Mat, tone: u32, across: f64| {
        b.sweep_with(key, a, z, points, tone, across, 2.5, Sweep { shift: Some(&centre), stretch: Some(&wide), height: Some(&height), ..Sweep::default() });
    };
    wall(&[P(-0.5 - t, 3.), P(-0.5 - t, left), P(-0.5, left), P(-0.5, 0.)], Mat::CEMENT, CONCRETE, 2.);
    wall(&[P(0.5, 0.), P(0.5, right), P(0.5 + t, right), P(0.5 + t, 3.)], Mat::CEMENT, CONCRETE, 2.);
    // 무늬가 옆으로 늘어나지 않게 제 폭으로 깐다.
    let bed = wide((a + z) / 2.);
    let o = Sweep { shift: Some(&centre), stretch: Some(&|d| wide(d) / bed), height: Some(&height), ..Sweep::default() };
    b.sweep_with(ballast(&b.kit), a, z, &[P(-bed / 2., 0.), P(bed / 2., 0.)], 0xb9b2a4, 1.48, 2.5, o);
    // 이 노선의 자갈에서 옹벽까지. 넓은 곳은 자갈길 너머로 풀이 난다.
    let from = |d: f64| s.edge(c, d) + side * 2.4;
    let to = |d: f64| near(d) - side * THICK * 0.5;
    let path = |d: f64| js::max(0.01, js::min(2.2, (to(d) - from(d)) * side));
    let rest = |d: f64| js::max(0.01, (to(d) - from(d)) * side - path(d));
    let strip = |key: Mat, tone: u32, middle: &dyn Fn(f64) -> f64, width: &dyn Fn(f64) -> f64, grain: f64| {
        let w = js::max(width(a), width(z));
        let o = Sweep { shift: Some(middle), stretch: Some(&|d| width(d) / w), ..Sweep::default() };
        b.sweep_with(key, a, z, &[P(-w / 2., -0.5), P(w / 2., -0.5)], tone, grain, 2.5, o);
    };
    if [a, z].iter().any(|&d| path(d) > 0.05) {
        strip(ballast(&b.kit), 0xb5ad9f, &|d| from(d) + side * path(d) / 2., &path, 1.48);
    }
    if [a, z].iter().any(|&d| rest(d) > 0.05) {
        strip(bank_surface(b), 0xffffff, &|d| from(d) + side * (path(d) + rest(d) / 2.), &rest, 23.);
    }
    // 이어 친 자리의 줄눈.
    interval(
        a,
        z,
        10.,
        &mut |d, _| {
            for (x, top, way) in [(near(d), brim(d), side), (far(d), bank(d), -side)] {
                b.box_(Mat::BASE, d, x + way * 0.005, (top + floor(d)) / 2., 0.02, top - floor(d), 0.04, 0x77736a);
            }
        },
        0.,
    );
    // 깊은 곳에는 이 노선 쪽 옹벽 위에 난간이 선다.
    let rail = |d: f64| near(d) - side * THICK / 2.;
    let fenced = |d: f64| s.up(c, d) < -1.6 && (rail(d) - s.edge(c, d)) * side > 2.3;
    interval(
        a,
        z,
        2.,
        &mut |d, _| {
            if !fenced(d) {
                return;
            }
            b.box_(Mat::STEEL, d, rail(d), brim(d) + 0.55, 0.05, 1.1, 0.05, 0x8b9091);
            let next = js::min(z, d + 2.);
            for y in [0.55, 1.08].into_iter().filter(|_| next - d > 0.05) {
                b.rod(Mat::STEEL, b.coord(d, rail(d), brim(d) + y), b.coord(next, rail(next), brim(next) + y), 0.02, 0x9aa0a1, 0.04);
            }
        },
        0.,
    );
    for (d, out) in [(a, -1.), (z, 1.)] {
        let end = if out < 0. { first } else { last };
        if js::abs(d - end) > 0.01 || s.up(c, d) > -3. {
            continue;
        }
        let (up, w) = (s.up(c, d), wide(d));
        let top = js::max(bank(d), up + SOFFIT + 0.6);
        // 굴 위의 땅은 머리벽 앞으로 조금 넘어와 천장 밑까지 처진다. 머리벽을 그만큼 앞으로 두껍게 해 덮는다.
        const HOOD: f64 = 2.5;
        let front = |back: f64| d + out * (back - HOOD / 2.);
        b.box_(Mat::BASE, d + out * (0.3 - HOOD), centre(d), up + SOFFIT / 2. - 0.3, w, SOFFIT + 0.6, 0.1, 0x020202);
        b.box_(Mat::CEMENT, front(0.2), centre(d), (up + SOFFIT + top) / 2., w + 2. * THICK, top - up - SOFFIT, 0.36 + HOOD, 0xbfbcb2);
        b.box_(Mat::CEMENT, front(0.18), centre(d), top + 0.06, w + 2. * THICK + 0.2, 0.12, 0.46 + HOOD, 0xc9c6bc);
    }
}

/// 두 본선 사이에서 굴로 내려가는 시흥연결선. 고속열차와 광명셔틀이 다닌다. 사진(2024년 3월, 금천구청 남쪽)에는 두 선로가 함께
/// 드는 넓고 납작한 네모난 어귀가 있고, 그 위에 밝은 콘크리트 보와 난간이 있으며, 양옆의 본선과의 사이는 평평한 자갈이다.
/// 비탈 안쪽은 사진에 보이지 않아 옹벽의 두께와 높이, 난간의 꼴, 어귀의 높이는 추정이다.
#[derive(Clone, Copy)]
struct Link {
    /// 왼쪽과 오른쪽 선로의 `other_lines` 번호.
    roads: [usize; 2],
    /// 굴의 어귀.
    mouth: f64,
    /// 본선과 같은 높이로 갈라져 있는 자리에서 어귀까지. 작은 값이 먼저다.
    ends: [f64; 2],
}
impl Link {
    fn axes(&self, c: &Course, d: f64) -> [f64; 2] {
        self.roads.map(|i| axis(c, i, d))
    }
    fn up(&self, c: &Course, d: f64) -> f64 {
        js::min(rise(c, self.roads[0], d), rise(c, self.roads[1], d))
    }
    /// 양옆의 가장 가까운 본선.
    fn mains(&self, c: &Course, d: f64) -> [f64; 2] {
        let [l, r] = self.axes(c, d);
        let mut roads = vec![0., gap_at(c, d), siding_at(c, d), far_siding_at(c, d)];
        roads.extend(open_roads(c, d).into_iter().flatten().map(|road| road[0]));
        let left = roads.iter().copied().filter(|x| *x < l - 1.).reduce(js::max);
        let right = roads.iter().copied().filter(|x| *x > r + 1.).reduce(js::min);
        [left.unwrap_or(l - 6.), right.unwrap_or(r + 6.)]
    }
    /// 두 옹벽의 안쪽 면. 본선이 바로 옆이면 그 사이의 좁은 틈에 선다.
    fn faces(&self, c: &Course, d: f64) -> [f64; 2] {
        let ([l, r], [p, q]) = (self.axes(c, d), self.mains(c, d));
        let room = |gap: f64| js::max(1.85, js::min(2.75, gap - 1.95));
        [l - room(l - p), r + room(q - r)]
    }
}
fn link(c: &Course) -> Option<Link> {
    /// 금천구청에서 두 선로가 모두 본선에서 벗어나 있는 자리와, 어귀에서 비탈 앞까지.
    const APART: f64 = 600.;
    const FRONT: f64 = 300.;
    struct Found(Option<Link>);
    if !c.line.shared || !matches!(&*c.line.code, "K1S" | "K1D") {
        return None;
    }
    let find = || {
        let at = c.stations.iter().find(|s| s.stop.code == "P144")?.d + APART * c.dir;
        let here = |(i, [a, z]): &(usize, [f64; 2])| line_code(c, *i) == Some("K1G") && *a < at && at < *z;
        let mut roads: Vec<_> = other_roads(c).filter(here).collect();
        js::sort_by(&mut roads, |p, q| axis(c, p.0, at) - axis(c, q.0, at));
        let [(i, [a, z]), (j, [p, q])] = roads[..] else { return None };
        let mouth = if c.dir > 0. { js::min(z, q) } else { js::max(a, p) };
        let front = mouth - FRONT * c.dir;
        Some(Link { roads: [i, j], mouth, ends: [js::min(front, mouth), js::max(front, mouth)] })
    };
    c.memo.peek(|| Found(find())).0
}
/// 땅을 비울 자리: 그 연결선의 어귀까지 두 옹벽 사이의 가운데.
pub struct Trough {
    /// 어귀까지 남은 거리.
    pub ahead: f64,
    /// 두 선로 사이의 가운데. 높이는 레일의 것이다.
    pub middle: Frame,
    /// 가운데에서 옹벽 속까지.
    pub half: f64,
}
pub fn link_trough(c: &Course) -> Vec<Trough> {
    /// 땅은 레일보다 2 m 낮게 골라 둔다. 연결선이 거기까지 내려가는 자리보다 앞에서 비우기 시작하되, 땅의 칸
    /// 때문에 64 m 더 앞까지 비어도 바닥의 자갈(`ends`)이 있는 만큼만이다.
    const DUG: f64 = 230.;
    const STEP: f64 = 8.;
    let Some(link) = link(c) else { return vec![] };
    let spot = |ahead: f64| {
        let d = link.mouth - ahead * c.dir;
        let [l, r] = link.faces(c, d);
        Trough { ahead, middle: c.place(d, (l + r) / 2. * c.layout_sign(d), link.up(c, d)), half: (r - l) / 2. + 0.12 }
    };
    js::upto(0., DUG, STEP).map(spot).collect()
}
/// 그 비탈의 바닥과 두 옹벽, 본선까지의 자갈, 굴의 어귀.
pub fn link_way(b: &Batch, a: f64, z: f64) {
    const THICK: f64 = 0.24;
    const TOP: f64 = -0.44;
    let c = &*b.course;
    let Some(link) = link(c) else { return };
    let (a, z) = (js::max(a, link.ends[0]), js::min(z, link.ends[1]));
    if z - a < 0.05 {
        return;
    }
    let (left, right) = (|d: f64| link.faces(c, d)[0], |d: f64| link.faces(c, d)[1]);
    let (centre, wide) = (|d: f64| (left(d) + right(d)) / 2., |d: f64| right(d) - left(d));
    let floor = |d: f64| link.up(c, d) - 0.56;
    // 아직 본선과 같은 높이인 곳에는 옹벽이 없다.
    let brim = |d: f64| mix(floor(d), TOP, smoothstep(0., 0.3, -link.up(c, d)));
    let height = |d: f64, _: f64, y: f64| match y as i32 {
        0 => floor(d),
        1 => brim(d),
        _ => floor(d) - 1.,
    };
    let bed = wide((a + z) / 2.);
    let t = THICK / bed;
    for points in [[P(-0.5 - t, 3.), P(-0.5 - t, 1.), P(-0.5, 1.), P(-0.5, 0.)], [P(0.5, 0.), P(0.5, 1.), P(0.5 + t, 1.), P(0.5 + t, 3.)]] {
        let form = Sweep { shift: Some(&centre), stretch: Some(&wide), height: Some(&height), ..Sweep::default() };
        b.sweep_with(Mat::CEMENT, a, z, &points, CONCRETE, 2., 2.5, form);
    }
    // 무늬가 옆으로 늘어나지 않게 제 폭으로 깐다.
    let form = Sweep { shift: Some(&centre), stretch: Some(&|d| wide(d) / bed), height: Some(&height), ..Sweep::default() };
    b.sweep_with(ballast(&b.kit), a, z, &[P(-bed / 2., 0.), P(bed / 2., 0.)], 0xb9b2a4, 1.48, 2.5, form);
    for (k, side) in [(0, -1.), (1, 1.)] {
        // 본선의 자갈에서 옹벽까지.
        let from = |d: f64| link.mains(c, d)[k] - side * 2.4;
        let to = |d: f64| link.faces(c, d)[k] + side * THICK / 2.;
        let width = |d: f64| js::max(0.01, (from(d) - to(d)) * side);
        let w = js::max(width(a), width(z));
        if w > 0.05 {
            let middle = |d: f64| to(d) + side * width(d) / 2.;
            let form = Sweep { shift: Some(&middle), stretch: Some(&|d| width(d) / w), ..Sweep::default() };
            b.sweep_with(ballast(&b.kit), a, z, &[P(-w / 2., -0.5), P(w / 2., -0.5)], 0xb5ad9f, 1.48, 2.5, form);
        }
        // 이어 친 자리의 줄눈과, 깊은 곳의 난간.
        let face = |d: f64| link.faces(c, d)[k];
        interval(
            a,
            z,
            10.,
            &mut |d, _| b.box_(Mat::BASE, d, face(d) - side * 0.005, (brim(d) + floor(d)) / 2., 0.02, brim(d) - floor(d), 0.04, 0x77736a),
            0.,
        );
        interval(
            a,
            z,
            2.,
            &mut |d, _| {
                if link.up(c, d) > -1.6 {
                    return;
                }
                b.box_(Mat::STEEL, d, to(d), TOP + 0.55, 0.05, 1.1, 0.05, 0x8b9091);
            },
            0.,
        );
        // 가로대는 토막의 끝에서 끝까지 잇는다. 기둥은 2 m의 배수에만 서므로 기둥에서 시작하면 토막 사이가 빈다.
        for d in js::upto(a, z, 2.) {
            let next = js::min(z, d + 2.);
            if next - d < 0.01 || link.up(c, d) > -1.6 {
                continue;
            }
            for y in [0.55, 1.08] {
                b.rod(Mat::STEEL, b.coord(d, to(d), TOP + y), b.coord(next, to(next), TOP + y), 0.02, 0x9aa0a1, 0.04);
            }
        }
    }
    let (d, out) = (link.mouth, c.dir);
    if !(a - 0.01..=z + 0.01).contains(&d) {
        return;
    }
    // 어귀: 두 선로를 함께 덮는 보와 그 위의 난간. 안쪽은 어둡다. 어두운 판은 레일의 끝 뒤에 두어, 드는 차가 그 속으로 사라진다.
    let (up, w) = (link.up(c, d), wide(d));
    let top = js::max(TOP, up + SOFFIT + 0.6);
    b.box_(Mat::BASE, d + out * 0.3, centre(d), up + SOFFIT / 2. - 0.3, w, SOFFIT + 0.6, 0.1, 0x020202);
    b.box_(Mat::CEMENT, d - out * 0.4, centre(d), (up + SOFFIT + top) / 2., w + 2. * THICK, top - up - SOFFIT, 1.6, 0xbfbcb2);
    b.box_(Mat::CEMENT, d - out * 0.4, centre(d), top + 0.06, w + 2. * THICK + 0.2, 0.12, 1.7, 0xc9c6bc);
    let at = d - out;
    for y in [0.65, 1.18] {
        b.rod(Mat::STEEL, b.coord(at, left(d), top + y), b.coord(at, right(d), top + y), 0.02, 0x9aa0a1, 0.04);
    }
    for i in 0..=6 {
        b.box_(Mat::STEEL, at, left(d) + w * f64::from(i) / 6., top + 0.65, 0.05, 1.1, 0.05, 0x8b9091);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::network::{Database, departure_of};

    /// 시흥연결선은 어귀까지 5 m 넘게 내려가고, 두 옹벽은 연결선의 차와 양옆의 본선에 닿지 않는다.
    #[test]
    fn the_link_to_gwangmyeong_goes_down_between_the_mains() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for c in ["K1S", "K1D"].into_iter().flat_map(|key| db.trunk(key)) {
            let c = &*c;
            let label = format!("{} {:+}", c.line.code, c.dir);
            let link = link(c).unwrap_or_else(|| panic!("{label}: 연결선이 없음"));
            let st = c.stations.iter().find(|s| s.stop.code == "P144").unwrap().d;
            // OSM의 어귀는 금천구청에서 844 m다.
            assert!(((link.mouth - st) * c.dir - 844.).abs() < 30., "{label} {:.0}", (link.mouth - st) * c.dir);
            assert!(link.up(c, link.mouth) < -5., "{label}");
            for t in js::upto(0., 230., 2.) {
                let d = link.mouth - t * c.dir;
                let ([l, r], [p, q], [a, z]) = (link.axes(c, d), link.mains(c, d), link.faces(c, d));
                assert!(l - a > 1.84 && z - r > 1.84, "{label} {t}: [{a:.2}, {z:.2}]와 연결선 [{l:.2}, {r:.2}]");
                assert!(a - 0.24 - p >= 1.7 && q - z - 0.24 >= 1.7, "{label} {t}: [{a:.2}, {z:.2}]와 본선 [{p:.2}, {q:.2}]");
            }
        }
    }

    /// 굴의 어귀가 어느 토막에 걸려도 비탈은 어귀까지 이어진다.
    #[test]
    fn the_ramp_reaches_the_mouth_in_every_piece() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for key in ["Kc", "Kf"] {
            let (plan, tracks) = departure_of(&db, key);
            let c = Course::new(&plan.line, 1., &tracks);
            let at = |name: &str| c.stations.iter().find(|s| s.stop.name == name).unwrap().d;
            let deep = |d: &f64| sunk(&c, *d).is_some_and(|s| s.up(&c, *d) < -3.);
            let mouth = js::upto(at("청량리"), at("회기"), 1.).find(deep).expect(key);
            for before in [3., 15., 30., 45., 57.] {
                assert!(sunk_within(&c, mouth - before, mouth - before + 60.).is_some(), "{key} {before}");
            }
        }
    }
}
