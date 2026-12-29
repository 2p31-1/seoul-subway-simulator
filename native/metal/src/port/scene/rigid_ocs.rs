//! `src/scene/rigid-ocs.ts`.
use super::wire_height::wire_height;
use super::catenary_types::{k_line, number};
use super::catenary::{round_the_circle, wire_joins};
use super::geometry::{Batch, P, P3, ProfilePoint, Sweep};
use super::turnout::turnouts;
use super::wire_spans::{crossing, point};
use crate::course::Course;
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::geom::{Geometry, LatheGeometry, v2};
use crate::material::Mat;
use std::sync::{Arc, LazyLock};

// MOLIT/KORAIL 01:26–01:44. The short open cutting at Sari keeps the rigid
// conductor from portal to portal. Outer steel masts give way to centre tees.
// https://www.youtube.com/watch?v=9Ea7jFvnkZQ&t=86s
// Songdo–Yeonsu tunnel (ordinary overhead on the open approaches) and the
// extension from Songdo towards Incheon, LS Cable report p.30.
// https://www.youtube.com/watch?v=pJRXAFrvnYg&t=80s
// https://www.lscns.co.kr/upload/download/LS_2015_reports_korean.pdf#page=30
// AREX R-bar reference, table 3. The two terminal halls use their roof beams.
// https://koreascience.kr/article/JAKO201505042695668.pdf#page=3
// Portal positions follow the simulated alignment. Pitch and sizes are estimates.
#[derive(Clone, Copy)]
struct Section {
    start: f64,
    end: f64,
    station: usize,
}
struct Sections(Vec<Section>);
fn sections(c: &Course) -> Sections {
    let mut result = vec![];
    let zones = &c.track.zones;
    let portals: Vec<(f64, bool)> =
        (1..zones.len()).filter(|&i| zones[i][1] != zones[i - 1][1]).map(|i| (zones[i][0], zones[i][1] == 1.)).collect();
    for (station, st) in c.stations.iter().enumerate() {
        let (d, half) = (st.d, st.half);
        let code = st.stop.code.as_str();
        let before: Vec<_> = portals.iter().copied().filter(|p| p.0 < d).collect();
        let after: Vec<_> = portals.iter().copied().filter(|p| p.0 > d).collect();
        if c.line.code == "Ke" {
            if code == "A10" || code == "A11" {
                result.push(Section { start: d - half, end: d + half, station });
            }
        } else if code == "K250" {
            // Include only the two adjoining tunnels and the daylight section
            // between them, regardless of the train's direction or stopping pattern.
            if let (Some(&(start, true)), Some(&(end, false))) = (before.iter().nth_back(1), after.get(1)) {
                result.push(Section { start, end, station });
            }
        } else if code == "K267" {
            // Incheon is the terminal. In reverse, the very first zone is
            // underground, so it has no preceding aboveground portal.
            if let Some(&(end, false)) = before.last() {
                let start = before.iter().nth_back(1).map_or(f64::NEG_INFINITY, |p| p.0);
                result.push(Section { start, end, station });
            }
            if let Some(&(start, true)) = after.first() {
                let end = after.get(1).map_or(f64::INFINITY, |p| p.0);
                result.push(Section { start, end, station });
            }
        }
    }
    Sections(result)
}
fn section_at(c: &Course, d: f64) -> Option<Section> {
    if c.line.code != "Kd" && c.line.code != "Ke" {
        return None;
    }
    c.memo.get(|| sections(c)).0.iter().find(|r| d >= r.start && d < r.end).copied()
}
pub fn rigid_section(c: &Course, d: f64) -> bool {
    // Use the exact zone boundary used by the track mesh at Gwanggyo.
    if c.line.code == "Kg" {
        let zones = &c.track.zones;
        return zones.iter().rfind(|z| z[0] <= d).unwrap_or(&zones[0])[1] == 1.;
    }
    section_at(c, d).is_some()
}

const ZINC: u32 = 0xb5bcbf;
const SHADOW: u32 = 0x656e73;
const ALUMINIUM: u32 = 0xc3c5c2;
// SR 도시철도 시스템 일반, figs. 7-12 and 7-24: 12 m bars and independent
// 10 m bracket spacing. The transverse insulator and steel drop are based
// on the cab view at 01:25. Cross-section and mounting dimensions estimated.
// https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=192
// https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=205
// https://www.youtube.com/watch?v=K0zVF_Sr4Hk&t=85s
static LONG_ROD: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let mut points = vec![];
    for i in 0..13 {
        let y = (i as f64 - 6.5) / 13.;
        points.extend([v2(0.043, y), v2(0.088, y + 0.025)]);
    }
    points.push(v2(0.043, 0.5));
    Arc::new(LatheGeometry(&points, &[7.]).bound())
});

/// 직류 구간의 T형인지. 1호선은 서울역~청량리의 굴, 4호선은 남태령까지다.
fn direct(c: &Course, d: f64) -> bool {
    let code = &*c.line.code;
    let id = number(&c.nearest(d).stop.code);
    k_line(code, "2356789a") || code.starts_with("K1") && (124. ..=133.).contains(&id) || code == "K4" && id < 435.
}
/// 두 줄이 겹치는 길이의 반.
const LAP: f64 = 2.8;
/// 겹친 두 줄의 사이의 반.
const BESIDE: f64 = 0.1;
/// 강체를 바꾸는 자리들. T형은 200 m(최대 250 m), R형은 400~600 m마다 하나다(5호선 강체전차선 용어 글과
/// 철도전철전력설비시설지침 제131조).
/// 두 선로가 같은 자리에서 바뀐다(신분당선 신논현 남쪽 #58341). 어느 자리인지는 추정이다.
struct Handovers(Vec<f64>);
fn find_handovers(c: &Course) -> Handovers {
    let mut edges = vec![0.];
    edges.extend_from_slice(wire_joins(c));
    edges.push(c.length);
    // 만나는 자리의 목록에 없는 어귀와, 두 꼴이 바뀌는 자리에서도 나눈다.
    let kind = |d: f64| (c.tunnel(d) || rigid_section(c, d)).then(|| direct(c, d));
    let mut turns = vec![];
    for d in js::range(0., js::floor(c.length / 10.)).map(|i| i * 10.) {
        let (mut lo, mut hi) = (d, js::min(d + 10., c.length));
        let first = kind(lo);
        if first == kind(hi) {
            continue;
        }
        for _ in 0..12 {
            let m = (lo + hi) / 2.;
            if kind(m) == first { lo = m } else { hi = m }
        }
        if edges.iter().all(|e| js::abs(e - hi) > 12.) {
            turns.push((hi, first.is_some() && kind(hi).is_some()));
        }
    }
    edges.extend(turns.iter().map(|t| t.0));
    js::sort_by(&mut edges, |a, b| a - b);
    let mut out: Vec<f64> = turns.iter().filter(|t| t.1).map(|t| t.0).collect();
    for w in edges.windows(2) {
        let (from, long, mid) = (w[0], w[1] - w[0], (w[0] + w[1]) / 2.);
        if !c.tunnel(mid) && !rigid_section(c, mid) {
            continue;
        }
        let most = if direct(c, mid) { 200. } else { 480. };
        let count = js::ceil(long / most);
        for k in js::range(1., count) {
            let even = from + long * k / count;
            let clear = |m: f64| !turnouts(c).iter().any(|t| js::min(t.start, t.end) < m + 8. && js::max(t.start, t.end) > m - 8.);
            let away = |m: f64| c.stations.iter().all(|t| js::abs(t.d - m) > t.half + 8.);
            // 역과 분기기를 피해 가까운 자리부터. 역을 못 피하면 분기기만 피한다.
            let spots = || (0..=6).flat_map(move |i| [1., -1.].map(|s| even + s * f64::from(i) * most / 50.));
            out.push(spots().find(|m| clear(*m) && away(*m)).or_else(|| spots().find(|m| clear(*m))).unwrap_or(even));
        }
    }
    js::sort_by(&mut out, |a, b| a - b);
    Handovers(out)
}
/// 강체가 겹쳐 갈아타는 자리들. 작은 것부터.
pub fn handovers(c: &Course) -> &[f64] {
    &c.memo.peek(|| find_handovers(c)).0
}
/// 한 줄. 끝은 겹침의 가운데이거나 굴 어귀다.
#[derive(Clone, Copy)]
struct Bar {
    ends: [f64; 2],
    laps: [bool; 2],
    /// 가운데에서 비키는 쪽. 이웃한 줄은 반대쪽이라 물결이 이어진다.
    side: f64,
}
impl Bar {
    /// `d`가 든 것. 겹침의 가운데에서 다음 것으로 넘어간다.
    fn around(c: &Course, d: f64) -> Self {
        let near = |list: &[f64]| {
            let i = list.partition_point(|m| *m <= d);
            [if i > 0 { list[i - 1] } else { f64::NEG_INFINITY }, list.get(i).copied().unwrap_or(f64::INFINITY)]
        };
        let (edge, lap) = (near(wire_joins(c)), near(handovers(c)));
        Self {
            ends: [js::max(js::max(edge[0], lap[0]), 0.), js::min(js::min(edge[1], lap[1]), c.length)],
            laps: [lap[0] > edge[0], lap[1] < edge[1]],
            side: if handovers(c).partition_point(|m| *m <= d) % 2 == 0 { 1. } else { -1. },
        }
    }
    /// 그려지는 길이. 겹치는 쪽은 가운데를 넘어간다.
    fn reach(&self) -> [f64; 2] {
        [self.ends[0] - if self.laps[0] { LAP } else { 0. }, self.ends[1] + if self.laps[1] { LAP } else { 0. }]
    }
    /// 받침에서 궤도 중심으로부터 비킨 거리. 이음에서는 두 줄이 가운데의 양옆에 서고,
    /// 한 줄의 한가운데에서 가장 멀다(이음에서 0, 고정점에서 200 mm). 그 사이의 모양은 추정이다.
    fn off(&self, d: f64) -> f64 {
        let [a, z] = self.ends;
        let t = js::max(0., js::min(1., (d - a) / js::max(1., z - a)));
        let lead = |on: bool, away: f64| if on { BESIDE * (1. - smoothstep(4., 60., away)) } else { 0. };
        // 짧은 줄은 덜 비킨다.
        let wide = self.side * 0.2 * js::min(1., (z - a) / 200.);
        wide * js::sin(js::PI * t) + lead(self.laps[0], d - a) - lead(self.laps[1], z - d)
    }
    /// 받침과 받침 사이에서 곧은 줄이 `d`에서 비킨 거리. `grid`는 받침의 간격과 첫 자리.
    fn at(&self, c: &Course, d: f64, axis: Axis, [pitch, first]: [f64; 2]) -> f64 {
        let i = js::floor((d - first) / pitch + 1e-9);
        let seat = |i: f64| js::max(self.reach()[0], js::min(self.reach()[1], first + pitch * i));
        let (u, v) = (seat(i), seat(i + 1.));
        let [p, q] = [u, v].map(|e| axis(e) + self.off(e));
        let x = if v - u > 0.5 { crossing(c, d, [point(c, u, p), point(c, v, q)]) } else { f64::NAN };
        // 옆 선로의 값이 없는 곳이나 선로가 건너뛰는 곳에서는 선로를 그대로 따른다.
        let own = axis(d) + self.off(d);
        if x.is_finite() && js::abs(x - own) < 0.3 { x } else { own }
    }
    /// 겹친 끝은 집전판이 걸리지 않게 조금 들린다. 들림의 크기는 추정.
    fn lift(&self, d: f64) -> f64 {
        let [a, z] = self.reach();
        let end = |on: bool, away: f64| if on { 0.07 * js::max(0., 1. - away / 1.2) } else { 0. };
        end(self.laps[0], d - a) + end(self.laps[1], z - d)
    }
}
/// 이 묶음에 그려질 줄들과 그 범위.
fn bars(c: &Course, a: f64, z: f64) -> Vec<(Bar, f64, f64)> {
    let mut out = vec![];
    let mut d = js::max(0., a - LAP);
    while d < js::min(z + LAP, c.length) {
        let bar = Bar::around(c, d);
        let [from, to] = bar.reach();
        let (from, to) = (js::max(a, from), js::min(z, to));
        if to - from > 1e-3 {
            out.push((bar, from, to));
        }
        d = js::max(bar.ends[1], d + 1e-6);
    }
    out
}
/// 받침들의 자리와 그 자리의 줄이 비킨 거리. 겹침에서는 두 줄의 받침이 둘씩 두 쌍으로 선다(#58341).
fn seats(c: &Course, a: f64, z: f64, axis: Axis, grid: [f64; 2]) -> Vec<(f64, f64)> {
    let [pitch, first] = grid;
    let laps = handovers(c);
    let mut out = vec![];
    let mut i = js::ceil((a - first) / pitch);
    while first + i * pitch < z {
        let d = first + i * pitch;
        i += 1.;
        let k = laps.partition_point(|m| *m < d - 3.4);
        if laps.get(k).is_none_or(|m| *m > d + 3.4) {
            out.push((d, Bar::around(c, d).at(c, d, axis, grid)));
        }
    }
    for &m in &laps[laps.partition_point(|m| *m < a - LAP)..] {
        if m > z + LAP {
            break;
        }
        let pair = [Bar::around(c, m - 1e-3), Bar::around(c, m + 1e-3)];
        for (bar, off) in [(0, -2.1), (1, -1.5), (0, 1.5), (1, 2.1)] {
            let d = m + off;
            if d >= a && d < z {
                out.push((d, pair[bar].at(c, d, axis, grid)));
            }
        }
    }
    out
}
/// 겹친 두 줄을 잇는 고리꼴 전선.
fn loops(b: &Batch, a: f64, z: f64, axis: Axis, grid: [f64; 2]) {
    let c = b.course.clone();
    let laps = handovers(&c);
    for &m in &laps[laps.partition_point(|m| *m < a)..] {
        if m >= z {
            break;
        }
        let ends = [-1e-3, 1e-3].map(|e| Bar::around(&c, m + e).at(&c, m, axis, grid));
        let h = wire_height(&c, m);
        let roll = b.frame(m).roll * c.layout_sign(m);
        let at = |t: f64| {
            let (x, up) = (mix(ends[0], ends[1], t), h + 0.13 + 0.26 * js::sin(js::PI * t));
            b.coord(m + 0.5 * (t - 0.5), x - up * js::sin(roll), up * js::cos(roll))
        };
        for i in 0..6 {
            let t = f64::from(i) / 6.;
            b.rod(Mat::BASE, at(t), at(t + 1. / 6.), 0.012, 0x7a4e36, 0.024);
        }
    }
}
/// 한 줄의 가운데를 천장에 비스듬히 매어 흐르지 않게 한다. 설비시설지침의 강체 흐름방지장치이고 꼴은 추정이다.
fn held_still(b: &Batch, a: f64, z: f64, axis: Axis, grid: [f64; 2], top: &dyn Fn(f64, f64) -> f64) {
    let c = b.course.clone();
    for (bar, _, _) in bars(&c, a, z) {
        let [from, to] = bar.ends;
        // 받침 사이의 가운데에 둔다.
        let d = grid[1] + grid[0] * (js::floor(((from + to) / 2. - grid[1]) / grid[0]) + 0.5);
        if to - from < 60. || d < a || d >= z {
            continue;
        }
        let x = bar.at(&c, d, axis, grid);
        let h = wire_height(&c, d);
        let roll = b.frame(d).roll * c.layout_sign(d);
        let y = (h + 0.16) * js::cos(roll);
        let x = x - (h + 0.16) * js::sin(roll);
        b.box_(Mat::BASE, d, x, y, 0.12, 0.07, 0.3, SHADOW);
        for k in [-1., 1.] {
            let roof = js::max(y + 0.1, top(d, x) - 0.03);
            b.rod(Mat::BASE, b.coord(d + k * 0.12, x, y), b.coord(d + k * 1.5, x, roof), 0.014, ZINC, 0.028);
            // 줄에 끼운 애자.
            let at = |t: f64| b.coord(d + k * (0.12 + 1.38 * t), x, y + (roof - y) * t);
            b.rod(Mat::BASE, at(0.35), at(0.62), 0.045, 0x443e36, 0.09);
            b.box_(Mat::BASE, d + k * 1.5, x, roof, 0.16, 0.06, 0.2, ZINC);
        }
    }
}

type Axis<'a> = &'a dyn Fn(f64) -> f64;
type Ceiling<'a> = &'a dyn Fn(f64, f64) -> f64;

/// Both conductors follow the banked axis of their own running road.
fn conductor(b: &Batch, a: f64, z: f64, axis: Axis, grid: [f64; 2], color: u32, points: &[ProfilePoint]) {
    let c = b.course.clone();
    // 단면의 기준 높이는 묶음 가운데다. 경사 구간에서는 겹침과 묶음 경계 양쪽 모두 실제 거리에서 맞춘다.
    let reference = wire_height(&c, (a + z) / 2.);
    let sloping = wire_height(&c, a) != wire_height(&c, z);
    for (bar, from, to) in bars(&c, a, z) {
        let shift = |d: f64| bar.at(&c, d, axis, grid);
        let height = |d: f64, _: f64, h: f64| {
            let rise = if sloping { wire_height(&c, d) - reference } else { 0. };
            h + rise + bar.lift(d)
        };
        // 겹치는 짧은 끝에는 들린 모양이 나오게 촘촘히 놓는다.
        let lay = |from: f64, to: f64, step: f64, height: Option<&dyn Fn(f64, f64, f64) -> f64>| {
            b.sweep_with(Mat::STEEL, from, to, points, color, 1., step, Sweep { shift: Some(&shift), banked: true, height, ..Default::default() });
        };
        let [first, last] = [bar.ends[0] + if bar.laps[0] { LAP } else { 0. }, bar.ends[1] - if bar.laps[1] { LAP } else { 0. }];
        lay(from, js::min(to, first), 0.6, Some(&height));
        lay(js::max(from, first), js::min(to, last), 2., if sloping { Some(&height) } else { None });
        lay(js::max(js::max(from, first), last), to, 0.6, Some(&height));
    }
}
fn r_bar(b: &Batch, a: f64, z: f64, axis: Axis, roof: f64, ceiling: Option<Ceiling>) {
    let c = b.course.clone();
    let h = wire_height(&c, (a + z) / 2.);
    let grid = [10., 0.];
    loops(b, a, z, axis, grid);
    if let Some(ceiling) = ceiling {
        held_still(b, a, z, axis, grid, ceiling);
    }
    // Copper in the two jaws of the extruded lower flange. Sweep about the
    // same banked axis as the pantograph, separately for each running road.
    conductor(b, a, z, axis, grid, 0xbe8256, &[P(-0.011, h + 0.021), P(0., h), P(0.011, h + 0.021)]);
    conductor(b, a, z, axis, grid, ALUMINIUM, &[
        P(-0.009, h + 0.014), P3(-0.028, h + 0.034, 0.6), P(-0.048, h + 0.031), P(-0.048, h + 0.045),
        P3(-0.026, h + 0.045, 0.55), P3(-0.026, h + 0.127, 0.66), P(-0.051, h + 0.127), P(-0.051, h + 0.137),
        P(0.051, h + 0.137), P(0.051, h + 0.127), P3(0.026, h + 0.127, 0.66), P3(0.026, h + 0.045, 0.55),
        P(0.048, h + 0.045), P(0.048, h + 0.031), P3(0.028, h + 0.034, 0.6), P(0.009, h + 0.014)
    ]);
    // Offset the joint grid by one metre so a clamp never shares a joint.
    let mut d = 1. + 12. * js::ceil((a - 1.) / 12.);
    while d < z {
        let h = wire_height(&c, d);
        let roll = b.frame(d).roll * c.layout_sign(d);
        let bar = Bar::around(&c, d);
        let at = bar.at(&c, d, axis, grid);
        let (x, y) = (at - (h + 0.083) * js::sin(roll), (h + 0.083) * js::cos(roll));
        b.box_r(Mat::BASE, d, x, y, 0.091, 0.076, 0.51, SHADOW, 0., 0., roll);
        for offset in [-0.16, 0.16] {
            b.box_r(Mat::BASE, d + offset, x, y, 0.116, 0.043, 0.037, ZINC, 0., 0., roll);
        }
        d += 12.;
    }
    for (d, track) in seats(&c, a, z, axis, grid) {
        let h = wire_height(&c, d);
        let side = if axis(d) > 0. { 1. } else { -1. };
        let roll = b.frame(d).roll * c.layout_sign(d);
        let (x, y) = (track - (h + 0.142) * js::sin(roll), (h + 0.142) * js::cos(roll));
        let (post, arm) = (x + side * 1.34, y + 0.109);
        let station = c.nearest(d);
        let top = match ceiling {
            Some(ceiling) => ceiling(d, post),
            None => roof + if js::abs(station.d - d) <= station.half { 0.39 } else { -0.015 },
        };
        // 높은 강체를 둥근 굴에 넣으면 옆 팔의 절연봉이 벽을 뚫을 수 있다.
        // 그런 곳은 강체 바로 위의 짧은 매달림으로 추정했다. 아래 죔쇠 높이는 그대로 둔다.
        if h > c.line.train.wire && top < arm + 0.2 && let Some(ceiling) = ceiling {
            let roof = ceiling(d, x);
            let foot = y + 0.08;
            b.box_r(Mat::BASE, d, x, y, 0.168, 0.049, 0.202, ALUMINIUM, 0., 0., roll);
            b.box_(Mat::BASE, d, x, y + 0.043, 0.104, 0.1, 0.131, SHADOW);
            b.box_(Mat::BASE, d, x, roof - 0.035, 0.26, 0.07, 0.25, ZINC);
            let length = roof - 0.05 - foot;
            if length > 0. {
                b.place_r(&LONG_ROD, Mat::BASE, d, x, foot + length / 2., 1., length, 1., 0x443e36, 0., 0., 0.);
            }
            continue;
        }
        // Roof plate, flanges and web of the H-shaped drop support.
        b.box_(Mat::BASE, d, post, top - 0.041, 0.43, 0.119, 0.34, ZINC);
        for f in [-1., 1.] {
            b.box_(Mat::BASE, d, post + f * 0.077, (top + arm - 0.13) / 2., 0.025, top - arm + 0.13, 0.15, ZINC);
        }
        b.box_(Mat::BASE, d, post, (top + arm - 0.13) / 2., 0.149, top - arm + 0.13, 0.033, SHADOW);
        b.box_(Mat::BASE, d, x + side * 1.194, arm, 0.195, 0.192, 0.185, SHADOW);
        b.place_r(&LONG_ROD, Mat::BASE, d, x + side * 0.851, arm, 1., 0.57, 1., 0x443e36, 0., 0., js::PI / 2.);
        b.box_(Mat::BASE, d, x + side * 0.54, arm, 0.121, 0.185, 0.178, ZINC);
        b.box_(Mat::BASE, d, x + side * 0.142, arm, 0.723, 0.072, 0.12, ZINC);
        b.box_(Mat::BASE, d, x, y + 0.043, 0.104, 0.1, 0.131, SHADOW);
        b.box_r(Mat::BASE, d, x, y, 0.168, 0.049, 0.202, ALUMINIUM, 0., 0., roll);
    }
}

/// Shared tunnel model. The T-bar's web locks the copper into the top
/// flange, which in turn is fastened to the tunnel through an insulator.
/// SR figs. 7-11–12 and §7.2.3.2.2 give a 5 m support spacing for T-bars.
/// https://www.srail.or.kr/editor/2022/09/27/file2.pdf#page=191
/// 교류 구간의 굴은 모두 R형으로 본다. 수인분당선과 신분당선 말고는 추정이다.
pub fn tunnel_ocs(b: &Batch, a: f64, z: f64, axis: Axis, roof: f64, ceiling: Ceiling) {
    let c = b.course.clone();
    let h = wire_height(&c, (a + z) / 2.);
    if !direct(&c, (a + z) / 2.) {
        r_bar(b, a, z, axis, roof, Some(ceiling));
        return;
    }
    let grid = [round_the_circle(&b.course, 5.), 0.23];
    loops(b, a, z, axis, grid);
    held_still(b, a, z, axis, grid, ceiling);
    conductor(b, a, z, axis, grid, 0x99684e, &[P(-0.014, h + 0.023), P(0., h), P(0.014, h + 0.023)]);
    conductor(b, a, z, axis, grid, 0x939898, &[
        P(-0.025, h + 0.017), P(-0.025, h + 0.041), P(-0.011, h + 0.041), P(-0.011, h + 0.105),
        P(-0.061, h + 0.105), P(-0.061, h + 0.128), P(0.061, h + 0.128), P(0.061, h + 0.105), P(0.011, h + 0.105),
        P(0.011, h + 0.041), P(0.025, h + 0.041), P(0.025, h + 0.017), P(-0.025, h + 0.017)
    ]);
    for (d, at) in seats(&c, a, z, axis, grid) {
        let roll = b.frame(d).roll * c.layout_sign(d);
        let (x, y) = (at - (h + 0.141) * js::sin(roll), (h + 0.141) * js::cos(roll));
        let top = ceiling(d, x);
        b.box_r(Mat::STEEL, d, x, y, 0.23, 0.055, 0.126, ZINC, 0., 0., roll);
        b.pole(Mat::BASE, d, x, y + 0.116, 0.07, 0.201, 0x968c6e);
        b.pole(Mat::BASE, d, x, y + 0.075, 0.131, 0.041, 0xc5bdaa);
        b.box_(Mat::STEEL, d, x, (top + y + 0.1) / 2., 0.061, top - y - 0.21, 0.079, SHADOW);
        b.box_(Mat::STEEL, d, x, top - 0.05, 1.24, 0.132, 0.13, 0x89908f);
    }
}

fn mast(b: &Batch, d: f64, x: f64, top: f64) {
    b.pole(Mat::CEMENT, d, x, -0.21, 0.29, 0.82, 0xa9a69e);
    b.pole(Mat::BASE, d, x, 0.242, 0.234, 0.093, SHADOW);
    b.pole(Mat::BASE, d, x, (top + 0.52) / 2., 0.122, top - 0.04, ZINC);
    for y in [top - 0.08, top + 0.08] {
        b.pole(Mat::BASE, d, x, y, 0.147, 0.054, SHADOW);
    }
    b.pole(Mat::BASE, d, x, top + 0.25, 0.132, 0.04, SHADOW);
}
fn bracket(b: &Batch, d: f64, post: f64, x: f64, h: f64) {
    let sign = js::sign(post - x);
    let (arm, top) = (x + sign * 0.81, h + 0.68);
    b.box_(Mat::BASE, d, (arm + post) / 2., top, js::abs(arm - post) + 0.13, 0.112, 0.103, ZINC);
    b.box_(Mat::BASE, d, arm, h + 0.482, 0.083, 0.41, 0.094, ZINC);
    b.box_(Mat::BASE, d, arm + sign * 0.155, top - 0.079, 0.405, 0.079, 0.128, SHADOW);
    b.box_(Mat::BASE, d, x + sign * 0.38, h + 0.283, 0.927, 0.057, 0.073, ALUMINIUM);
    for i in 0..5 {
        b.box_(Mat::BASE, d, x + sign * (0.3 + 0.071 * i as f64), h + 0.283, 0.044, 0.141, 0.137, 0x373b40);
    }
    b.box_(Mat::BASE, d, x, h + 0.217, 0.079, 0.174, 0.1, SHADOW);
}

pub fn rigid_ocs(b: &Batch, a: f64, z: f64, axis: Axis, roof: f64) -> bool {
    let c = b.course.clone();
    let mid = (a + z) / 2.;
    if c.line.code == "Kg" {
        if !rigid_section(&c, mid) {
            return false;
        }
        r_bar(b, a, z, axis, roof, None);
        return true;
    }
    let Some(section) = section_at(&c, mid) else { return false };
    let station = &c.stations[section.station];
    let h = wire_height(&c, (a + z) / 2.);
    let airport = c.line.code == "Ke";
    let outside = !airport && !c.tunnel(mid);
    // A fixed grid around the station keeps clips unique across streamed cells.
    let grid = [10., station.d];
    loops(b, a, z, axis, grid);
    // Contact shoe at the pantograph height, clamped in the split foot of the bar.
    conductor(b, a, z, axis, grid, 0x966344, &[P(-0.013, h + 0.023), P(0., h), P(0.013, h + 0.023)]);
    conductor(b, a, z, axis, grid, ALUMINIUM, &[
        P(-0.036, h + 0.018), P(-0.048, h + 0.109), P(-0.059, h + 0.109), P(-0.059, h + 0.139),
        P(0.059, h + 0.139), P(0.059, h + 0.109), P(0.048, h + 0.109), P(0.036, h + 0.018), P(-0.036, h + 0.018)
    ]);

    for (d, at) in seats(&c, a, z, axis, grid) {
        let x = axis(d);
        let roll = b.frame(d).roll * c.layout_sign(d);
        let (q, y) = (at - h * js::sin(roll), h * js::cos(roll));
        b.box_r(Mat::BASE, d, q - 0.141 * js::sin(roll), y + 0.141 * js::cos(roll), 0.188, 0.069, 0.21, SHADOW, 0., 0., roll);
        if outside {
            if js::abs(d - station.d) <= station.half {
                // One centre post shared by both tracks, emitted on the outer pass.
                if x == 0. {
                    continue;
                }
                mast(b, d, x / 2., y + 0.68);
                bracket(b, d, x / 2., q, y);
                bracket(b, d, x / 2., q - x, y);
            } else {
                let post = x + if x == 0. { -2.69 } else { 2.69 };
                mast(b, d, post, y + 0.68);
                bracket(b, d, post, q, y);
            }
        } else {
            let top = if airport { 6.4 } else { roof };
            b.box_(Mat::BASE, d, q, top - 0.053, if airport { 0.64 } else { 1.48 }, 0.117, 0.205, ZINC);
            b.box_(Mat::BASE, d, q, (top + y + 0.1) / 2., 0.087, top - y - 0.27, 0.091, SHADOW);
            b.pole(Mat::BASE, d, q, y + 0.324, 0.066, 0.349, 0x6c6254);
            for j in 0..4 {
                b.pole(Mat::BASE, d, q, y + 0.218 + j as f64 * 0.075, 0.112, 0.032, 0xb8aea0);
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure, seoul_network};

    /// 기울기가 있는 곳에서 그리기 묶음을 둘로 나눈다. 양쪽 끝의 실제 구리선 꼭짓점이
    /// 같은 높이에 있는지, 강체가 갈아타는 곳에서만 두 줄이고 적어도 하나가 닿는지 검사한다.
    #[test]
    fn the_copper_stays_continuous_between_batches_and_through_the_laps() {
        use crate::model::Shape;
        use crate::scene::way::{is_tube, proportions};
        let db = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = crate::material::Surfaces::open();
        for code in ["K1G", "KoS"] {
            for c in db.trunk(code) {
                let grid = [10., 0.];
                let axis = |_: f64| 0.;
                let slope = |d: f64| (wire_height(&c, d + 1.) - wire_height(&c, d)).abs();
                let clear = |d: f64| handovers(&c).iter().all(|&m| (m - d).abs() > 25.);
                let mid = js::upto(0., c.length, 10.).find(|&d| slope(d) > 0.0005 && clear(d)).unwrap();
                assert!(!direct(&c, mid));
                let want = c.frame(mid).y + wire_height(&c, mid) * c.frame(mid).roll.cos();
                for (a, z) in [(mid - 20., mid), (mid, mid + 20.)] {
                    let b = Batch::new(&c, &kit, "copper");
                    let y = wire_height(&c, (a + z) / 2.);
                    conductor(&b, a, z, &axis, grid, 0xbe8256, &[P(-0.011, y + 0.021), P(0., y), P(0.011, y + 0.021)]);
                    let model = b.finish();
                    let [draw] = model.draws.as_slice() else { panic!("one conductor per road") };
                    let Shape::Standard(g) = &draw.shape else { panic!() };
                    let i = if mid == a { 1 } else { g.vertices.len() - 2 };
                    let actual = g.vertices[i].position[1] as f64;
                    assert!((actual - want).abs() < 1e-4, "{code} {} {mid} {actual} {want}", c.dir);
                }
                let mut laps = 0;
                let dim = proportions(&c);
                for &m in handovers(&c).iter().filter(|&&d| slope(d) > 1e-8) {
                    let pieces = bars(&c, m - 4., m + 4.);
                    for i in -15..=15 {
                        let d = m + f64::from(i) * 0.25;
                        let mut lowest = f64::INFINITY;
                        let mut count = 0;
                        for &(bar, a, z) in &pieces {
                            if d < a || d > z {
                                continue;
                            }
                            count += 1;
                            lowest = lowest.min(bar.lift(d));
                            let x = bar.at(&c, d, &axis, grid);
                            assert!(x.abs() <= 0.35);
                            let h = wire_height(&c, d) + bar.lift(d);
                            if is_tube(&c, d) {
                                let roll = c.frame(d).roll * c.layout_sign(d);
                                let side = x - h * roll.sin();
                                let top = dim.cy + (dim.tube_r.powi(2) - side.powi(2)).sqrt();
                                assert!(top > h * roll.cos() + 0.137, "{code} {d} {top} {h}");
                            }
                        }
                        assert_eq!(count, if (d - m).abs() < LAP { 2 } else { 1 });
                        assert_eq!(lowest, 0.);
                    }
                    laps += 1;
                }
                assert!(laps > 0, "{code} {}", c.dir);
            }
        }
    }

    /// 굴 안의 줄이 한도보다 길지 않고, 습판 안에 있고, 갈아타는 자리에서 두 줄이 함께 닿는지.
    #[test]
    fn the_rigid_bars_hand_over() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (mut wrong, mut count) = (vec![], 0);
        for line in seoul_network(&data).iter().filter(|l| js::truthy(l.train.wire)) {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0. || line.code == "K2" { 0 } else { line.stops.len() - 1 };
                let (plan, tracks) = departure(&data, &line.code, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let list = handovers(&c);
                assert!(list.is_sorted(), "{} {list:?}", c.line.code);
                count += list.len();
                let mut worst = 0.;
                let mut d = 1.;
                while d < c.length {
                    if c.tunnel(d) || rigid_section(&c, d) {
                        let bar = Bar::around(&c, d);
                        let grid = if direct(&c, d) { [5., 0.23] } else { [10., 0.] };
                        worst = js::max(worst, js::abs(bar.at(&c, d, &|_| 0., grid)));
                        let most = if direct(&c, d) { 250. } else { 600. };
                        // 목록에 없는 어귀에서는 줄이 굴의 끝까지만 그려진다.
                        let mut end = d;
                        while end < bar.ends[1] && (c.tunnel(end) || rigid_section(&c, end)) {
                            end += 2.5;
                        }
                        if end - d > most {
                            let st = c.nearest(d);
                            wrong.push(format!("{} {:+} {} {:+.0}: {:.0} m", c.line.code, c.dir, st.stop.name, d - st.d, end - d));
                            d = end;
                        }
                    }
                    d += 2.5;
                }
                println!("{} {:+}: 갈아타는 곳 {}, 가장 큰 편위 {worst:.2}", c.line.code, c.dir, list.len());
                if worst > 0.35 {
                    wrong.push(format!("{} {:+}: 편위 {worst:.2}", c.line.code, c.dir));
                }
                for &m in list {
                    let st = c.nearest(m);
                    println!("{} {:+} {} {:+.0}: 강체의 겹침", c.line.code, c.dir, st.stop.name, m - st.d);
                    let [p, q] = [-1e-3, 1e-3].map(|e| Bar::around(&c, m + e));
                    let apart = js::abs(p.off(m) - q.off(m));
                    if !p.laps[1] || !q.laps[0] || js::abs(apart - 2. * BESIDE) > 0.02 || p.lift(m) + q.lift(m) > 0. {
                        wrong.push(format!("{} {:+} {m:.0}: 두 줄의 사이 {apart:.2}", c.line.code, c.dir));
                    }
                }
            }
        }
        assert!(count > 500, "{count}");
        assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
    }
}
