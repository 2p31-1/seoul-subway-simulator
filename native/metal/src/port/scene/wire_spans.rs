//! 전차선이 걸리는 자리와 그 사이. 전선은 받침과 받침 사이에서 위에서 볼 때 곧다.
//!
//! 치수는 철도전철전력설비시설지침(건설교통부)의 전주 경간 표, 제122조(편위)와
//! KR E-03060 Rev.3(전철주의 경간)에서 가져왔다.
//! https://www.codil.or.kr/filebank/moctroadguide/RR/CIKCRR213974/CIKCRR213974.pdf
//! 받침의 자리는 추정이다. 전주의 격자는 그대로 두고, 굽은 칸의 가운데와 옆선이 급히 벌어지는 반쪽에만 더한다.
use super::catenary::{ORIGIN, run_in, span};
use super::props::placing::front_reach;
use super::stations::bubal_arch::masts_around;
use super::turnout::Axis;
use super::way::{far_siding_at, gap_at, siding_at};
use super::wire_height::wire_beside;
use crate::course::Course;
use crate::js;
use std::sync::atomic::{AtomicU8, Ordering};

/// 직선과 큰 곡선에서 좌우로, 작은 곡선에서 바깥쪽으로 두는 편위.
const STAGGER: f64 = 0.2;
/// 승강장에서의 편위.
const AT_PLATFORM: f64 = 0.1;
/// 이보다 작은 반지름에서는 바깥쪽으로만 당긴다.
const OUTWARD: f64 = 1600.;
/// 칸 안에서 전선이 선로의 가운데에서 이보다 벗어나면 가운데에 받침을 더한다. 추정.
const STRAY: f64 = 0.33;
/// 옆으로 이만큼 튀면 다른 선로이다. 분기기는 2.5 m에 0.4 m를 넘게 벌어지지 않는다.
const JUMP: f64 = 0.7;
const PROBE: f64 = 2.5;

/// 이 경간으로 걸 수 있는 가장 작은 반지름. 지침의 표에서 50 m는 1,000 m, 30 m는 300 m까지다.
fn least_radius(span: f64) -> f64 {
    if span > 45. { 1000. } else { 300. }
}

// 이음 너머 받침도 한 바퀴 안의 같은 단면에서 잰다. 전주 번호와 경간 길이를
// 셀 때 쓰는 연속 거리는 그대로 둔다.
fn on_lap(c: &Course, d: f64) -> f64 {
    if (d < 0. || d >= c.length) && c.length > 0. && c.closed_circuit() { d.rem_euclid(c.length) } else { d }
}

/// 거리 `d`에서 옆으로 `x`인 자리의 평면 좌표.
pub(super) fn point(c: &Course, d: f64, x: f64) -> [f64; 2] {
    let d = on_lap(c, d);
    let (p, sign) = (c.frame(d), c.layout_sign(d));
    // 배치의 옆 거리를 `geometry::coord`처럼 땅으로 옮긴다.
    let x = p.onto(x * sign);
    [p.x - p.dz * x, p.z + p.dx * x]
}
/// 두 점을 지나는 직선이 거리 `d`의 단면과 만나는 옆 거리.
pub(super) fn crossing(c: &Course, d: f64, [p, q]: [[f64; 2]; 2]) -> f64 {
    let d = on_lap(c, d);
    let (frame, sign) = (c.frame(d), c.layout_sign(d));
    let (at, n) = ([frame.x, frame.z], [-frame.dz, frame.dx]);
    let along = [q[0] - p[0], q[1] - p[1]];
    let cross = |v: [f64; 2]| along[0] * v[1] - along[1] * v[0];
    frame.flat(-cross([at[0] - p[0], at[1] - p[1]]) / cross(n)) * sign
}

/// 두 거리를 잇는 곧은 선에서 선로가 가장 멀리 벗어나는 길이.
pub(super) fn bow(c: &Course, a: f64, z: f64, axis: Axis) -> f64 {
    let ends = [point(c, a, axis(a)), point(c, z, axis(z))];
    let off = [0.25, 0.5, 0.75].map(|t| a + (z - a) * t).map(|d| js::abs(crossing(c, d, ends) - axis(d)));
    js::max_of(off)
}

/// 기울어진 단면 위에서 편위를 준 뒤의 평면 좌표. 실제 가닥과 받침 후보가 같은 식을 쓴다.
pub(super) fn contact_point(c: &Course, d: f64, axis: f64, height: f64, off: f64) -> [f64; 2] {
    let roll = c.frame(d).roll * c.layout_sign(d);
    point(c, d, axis - height * js::sin(roll) + off * js::cos(roll))
}

/// 가운데 받침과 그 양쪽의 추가 받침. 그리는 쪽과 경간을 찾는 쪽이 이 표를 함께 읽는다.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Extra {
    center: bool,
    sides: [bool; 2],
}
impl Extra {
    fn bits(self) -> u8 {
        u8::from(self.center) | u8::from(self.sides[0]) << 1 | u8::from(self.sides[1]) << 2
    }
    fn of(bits: u8) -> Self {
        Self { center: bits & 1 != 0, sides: [bits & 2 != 0, bits & 4 != 0] }
    }
}
/// 칸마다 `Extra::bits`. 처음 묻는 칸만 셈한다. 긴 노선은 5천 칸이 넘는데 신호기와 표지는 그 일부만 묻는다.
struct Tight(Vec<AtomicU8>);
/// 아직 셈하지 않은 칸.
const UNKNOWN: u8 = u8::MAX;

/// 실제 고정점을 이은 가닥을 집전판 단면으로 돌려 본다. 전환 후보에서는 두 가닥의 간격도 넣는다.
/// 여기서 Run이나 가닥 전환표를 조회하면 받침 표를 만드는 중에 다시 이곳으로 들어온다.
pub(super) fn strays_between(c: &Course, a: f64, z: f64, axis: Axis, shift: [f64; 2]) -> bool {
    let [x, y, w] = [a, (a + z) / 2., z].map(axis);
    if ![x, y, w].into_iter().all(f64::is_finite) {
        return false;
    }
    let fade = [a, z].map(|d| run_in(c, d));
    let changing = (x - y).abs().max((y - w).abs()) >= MERGED;
    if !changing && fade == [1., 1.] && shift == [0., 0.] {
        return false;
    }
    let [lo, hi] = [wire_beside(c, a, x), wire_beside(c, z, w)];
    let start = stagger(c, a, x) * fade[0] + shift[0];
    let end = stagger(c, z, w) * fade[1] + shift[1];
    let ends = [contact_point(c, a, x, lo, start), contact_point(c, z, w, hi, end)];
    let outside = |d: f64, at: f64| {
        let roll = c.frame(d).roll * c.layout_sign(d);
        let t = (d - a) / (z - a);
        let h = crate::lines::mix(lo, hi, t);
        let off = (crossing(c, d, ends) - at + h * js::sin(roll)) / js::cos(roll);
        // 넓은 구내를 나가며 선간격이 바뀌면 기둥의 가로보를 기준으로 한 꺾임도 제한한다.
        // 양쪽 본선이 함께 휘면 한쪽의 평면 좌표에서는 그 꺾임이 상쇄될 수 있다.
        off.abs() > STRAY || changing && (crate::lines::mix(x + start, w + end, t) - at).abs() > STRAY
    };
    let mut last = x * c.layout_sign(a);
    // 합류하면 옆 가닥은 도중에 본선의 전선에 붙는다. 한 칸을 그대로 건너지 않게 한다.
    let mut stray = (x.abs() < MERGED) != (w.abs() < MERGED);
    let n = js::ceil((z - a) / PROBE);
    let step = (z - a) / n;
    for j in 1..=n as i32 {
        let d = a + step * f64::from(j);
        let x = axis(d);
        let sign = c.layout_sign(d);
        // 이웃 선로로 뛰어넘은 토막은 piece가 끊는다. 그 틈에 전주를 세우지 않는다.
        if !x.is_finite() || (x * sign - last).abs() > JUMP {
            return false;
        }
        last = x * sign;
        // 받침에서 2.5 m씩 잰 단면과, 그 사이에 드는 노선 원점 기준 단면을 모두 본다.
        // 한 번 벗어난 뒤에는 격자 끝까지 선로의 연속성만 확인한다.
        if !stray {
            let at = js::floor(d / PROBE) * PROBE;
            stray = outside(d, x) || (at > d - step && at < d && outside(at, axis(at)));
        }
    }
    stray
}

fn bays(c: &Course) -> usize {
    js::max(0., js::ceil((c.length - ORIGIN) / span(c))) as usize
}
/// 격자의 `i`번째 칸. 선형과 `i`만 보므로 언제 어느 스레드가 물어도 같다.
fn tight(c: &Course, i: usize) -> Extra {
    let s = span(c);
    let most = |long: f64| long * long / (8. * least_radius(s));
    // 두 끝의 편위까지 넣은 전선이 칸 안에서 선로에서 벗어나는 길이. 굽은 쪽이 바뀌는 칸에서 크다.
    let strays = |a: f64, z: f64, axis: Axis| {
        let ends = [a, z].map(|d| point(c, d, axis(d) + stagger(c, d, axis(d))));
        [0.25, 0.4, 0.5, 0.6, 0.75].iter().map(|t| a + (z - a) * t).any(|d| js::abs(crossing(c, d, ends) - axis(d)) > STRAY)
    };
    let joins = super::catenary::wire_joins(c);
    let clear = |a: f64, z: f64| {
        let next = joins.partition_point(|d| *d <= a);
        joins.get(next).is_none_or(|d| *d >= z)
    };
    let (a, z) = (post(c, i as f64), post(c, (i + 1) as f64));
    let mid = (a + z) / 2.;
    // 아치의 갈비 사이는 넓어도 비워 둔다.
    if z - a > 1.3 * s || c.tunnel(mid) {
        return Extra::default();
    }
    // 굴에는 전주가 없다. 두 선로 가운데 하나라도 급하면 둘 다 받친다.
    let roads: [Axis; 2] = [&|_| 0., &|d| gap_at(c, d)];
    let center = roads.into_iter().any(|axis| bow(c, a, z, axis) > most(z - a) || strays(a, z, axis));
    let mut extra = Extra { center, ..Extra::default() };
    // 어귀에서 옮긴 받침과, 칸 안에 강체 접속점이 있는 구간은 보존한다.
    if !crate::material::WEB_LOOK && z <= c.length && z - a == s && !moved(c, i as f64) && !moved(c, (i + 1) as f64)
        && clear(a, z) && !super::rigid_ocs::rigid_section(c, mid) && middle(c, i as f64) == mid
    {
        // 세 발 틀을 쓰는 구내의 승강장 끝도 짧은 경간으로 받친다. 이곳에서 승강장용
        // 편위가 끝나고 바깥 선로의 간격도 바뀐다. 받침 사이 거리는 추정이다.
        let st = c.nearest(mid);
        let edge = st.d + js::sign(mid - st.d) * st.half;
        let frame = !st.absent && super::catenary::three_legs(c, mid);
        let needs = |p: f64, q: f64| {
            (frame && (p..q).contains(&edge) || roads.into_iter().any(|axis| strays_between(c, p, q, axis, [0.; 2])))
                && !super::road_rail::level_openings(c).iter().any(|[d, half]| (d - (p + q) / 2.).abs() < *half)
        };
        extra.center = center || needs(a, z);
        if extra.center {
            extra.sides = [needs(a, mid), needs(mid, z)];
        }
    }
    extra
}
fn extra(c: &Course, i: f64) -> Extra {
    let known = &c.memo.peek(|| Tight((0..bays(c)).map(|_| AtomicU8::new(UNKNOWN)).collect())).0;
    // 한 바퀴를 도는 노선의 이음 너머는 반대쪽 끝이다.
    let i = if c.closed_circuit() && !known.is_empty() { i.rem_euclid(js::round(c.length / span(c))) } else { i };
    let Some(bay) = known.get(i as usize).filter(|_| i >= 0.) else { return Extra::default() };
    match bay.load(Ordering::Relaxed) {
        UNKNOWN => {
            // 두 스레드가 함께 셈해도 같은 값을 적는다. 기다리지 않는다.
            let extra = tight(c, i as usize);
            bay.store(extra.bits(), Ordering::Relaxed);
            extra
        }
        bits => Extra::of(bits),
    }
}
/// 가운데 받침이 있는 칸(네 등분한 곳 포함)은 가닥을 바꾸는 데 쓰지 않는다.
pub(super) fn halved(c: &Course, i: f64) -> bool {
    extra(c, i).center
}
/// 격자 사이의 추가 받침을 거리 순서로 돌려준다.
pub(super) fn interior(c: &Course, i: f64) -> [Option<f64>; 3] {
    let Extra { center, sides } = extra(c, i);
    if !center {
        return [None; 3];
    }
    let d = middle(c, i);
    [sides[0].then(|| (post(c, i) + d) / 2.), Some(d), sides[1].then(|| (d + post(c, i + 1.)) / 2.)]
}
/// 격자의 `i`번째 칸의 가운데. 굴 어귀에 걸리면 격자의 전주처럼 밖으로 옮긴다.
pub(super) fn middle(c: &Course, i: f64) -> f64 {
    let d = (post(c, i) + post(c, i + 1.)) / 2.;
    let mouths = &c.memo.peek(|| find_mouths(c)).0;
    mouths.iter().find_map(|m| m.outside(d)).unwrap_or(d)
}
/// 어귀에서 이보다 가까운 전주를 이만큼 떨어진 밖에 세운다. 추정.
const MOUTH: [f64; 2] = [2.5, 3.];
/// 깔때기나 아치로 된 어귀의 끝에서 전주의 가운데까지. 추정.
const BEYOND: f64 = 0.5;
/// 굴 어귀: 자리, 굴 밖으로 가는 방향, 전주가 비켜야 하는 길이와 비켜서 서는 거리.
struct Mouth {
    at: f64,
    out: f64,
    near: f64,
    clear: f64,
}
impl Mouth {
    /// `d`의 전주가 어귀에 걸리면 옮겨 설 자리.
    fn outside(&self, d: f64) -> Option<f64> {
        let t = (d - self.at) * self.out;
        (t > -MOUTH[0] && t < self.near).then_some(self.at + self.out * self.clear)
    }
}
struct Mouths(Vec<Mouth>);
fn find_mouths(c: &Course) -> Mouths {
    if span(c) < 45. {
        // 30 m 격자의 전주는 그대로 둔다. 어귀의 장비가 그 자리에 맞춰 놓였다.
        return Mouths(vec![]);
    }
    let zones = &c.track.zones;
    let mouths = (1..zones.len()).filter(|&i| zones[i][1] != zones[i - 1][1]).map(|i| {
        let at = zones[i][0];
        let reach = match front_reach(c, at) {
            0. => 0.,
            long => long + BEYOND,
        };
        let out = if js::truthy(zones[i][1]) { -1. } else { 1. };
        Mouth { at, out, near: js::max(MOUTH[0], reach), clear: js::max(MOUTH[1], reach) }
    });
    Mouths(mouths.collect())
}
/// 제 격자의 자리에서 옮겨 세우는 전주들: 굴 어귀의 벽과 겹치는 것과, 아치의 갈비 사이에 들 것.
struct Moved(Vec<(f64, f64)>);
/// 아치 때문에 옮긴 전주에서 이만큼의 이웃까지 간격의 차이를 고르게 나눈다. 추정.
const SHARED: i32 = 4;
fn find_moved(c: &Course) -> Moved {
    let s = span(c);
    if s < 45. {
        return Moved(vec![]);
    }
    let mouths = &c.memo.peek(|| find_mouths(c)).0;
    let moved = mouths.iter().filter_map(|m| {
        let n = js::round((m.at - ORIGIN) / s);
        m.outside(n * s + ORIGIN).map(|d| (n, d))
    });
    // 아치의 앞뒤에 한 쌍씩 서고 갈비 사이에는 없다. 옮기는 거리는 한 칸이 안 된다.
    let arches = masts_around(c).flat_map(|[a, z]| {
        let i = js::round(((a + z) / 2. - ORIGIN) / s - 0.5);
        let grid = move |i: f64| i * s + ORIGIN;
        let by = [a - grid(i), z - grid(i + 1.)];
        (0..=SHARED).flat_map(move |k| {
            let part = 1. - f64::from(k) / f64::from(SHARED + 1);
            let [before, after] = [i - f64::from(k), i + 1. + f64::from(k)];
            [(before, grid(before) + by[0] * part), (after, grid(after) + by[1] * part)]
        })
    });
    Moved(moved.chain(arches.filter(|m| !c.tunnel(m.1))).collect())
}
/// 격자의 `i`번째 전주가 서는 거리.
pub(super) fn post(c: &Course, i: f64) -> f64 {
    let moved = &c.memo.peek(|| find_moved(c)).0;
    moved.iter().find(|m| m.0 == i).map_or(i * span(c) + ORIGIN, |m| m.1)
}
/// 그 전주를 어귀 밖으로 옮겼는지.
pub(super) fn moved(c: &Course, i: f64) -> bool {
    c.memo.peek(|| find_moved(c)).0.iter().any(|m| m.0 == i)
}
/// `d`에서 가장 가까운 격자의 전주의 번호와 거기까지의 거리. 옮긴 전주는 제자리에서 한 칸이 안 되게 떨어져 있다.
pub(super) fn nearest_post(c: &Course, d: f64) -> (f64, f64) {
    let i = js::round((d - ORIGIN) / span(c));
    let off = [i, i - 1., i + 1.].map(|i| (i, js::abs(post(c, i) - d)));
    off.into_iter().fold(off[0], |p, q| if q.1 < p.1 { q } else { p })
}
/// `d`에 선 격자의 전주의 번호.
fn index_at(c: &Course, d: f64) -> Option<f64> {
    let (i, off) = nearest_post(c, d);
    (off < 0.01 * span(c)).then_some(i)
}
/// 이 거리의 앞뒤 받침.
pub(super) fn between(c: &Course, d: f64) -> [f64; 2] {
    let s = span(c);
    let i = js::floor((d - ORIGIN) / s);
    // 옮겨 세운 전주는 제 격자의 자리와 몇 미터 다르다.
    let i = if d < post(c, i) { i - 1. } else if d >= post(c, i + 1.) { i + 1. } else { i };
    let mut a = post(c, i);
    for at in interior(c, i).into_iter().flatten() {
        if d < at {
            return [a, at];
        }
        a = at;
    }
    [a, post(c, i + 1.)]
}

/// 받침에서 전선이 궤도 중심에서 비켜 있는 거리.
pub(super) fn stagger(c: &Course, d: f64, axis: f64) -> f64 {
    let d = on_lap(c, d);
    let half = span(c) / 2.;
    let ends = [point(c, d - half, axis), point(c, d + half, axis)];
    // 선로가 곧은 선의 어느 쪽으로 불룩한지가 곡선의 바깥쪽이다.
    let bulge = axis - crossing(c, d, ends);
    let radius = half * half / (2. * js::max(js::abs(bulge), 1e-9));
    let st = c.nearest(d);
    let most = if js::abs(st.d - d) <= st.half && radius > 600. { AT_PLATFORM } else { STAGGER };
    if radius < OUTWARD {
        return js::sign(bulge) * most;
    }
    let Some(i) = index_at(c, d) else { return 0. };
    if i % 2. == 0. { most } else { -most }
}

/// 갈라지는 선로가 이만큼 붙으면 본선에 올라탄 것이다.
const MERGED: f64 = 0.03;
/// 제 두 본선과 그 바깥의 부본선.
pub(super) fn trunk(c: &Course, d: f64, i: usize) -> f64 {
    match i {
        0 => 0.,
        1 => gap_at(c, d),
        2 => siding_at(c, d),
        _ => far_siding_at(c, d),
    }
}
/// `axis`의 선로가 이 자리에서 올라타 있는 선로의 번호. 본선이 먼저다.
fn riding(c: &Course, d: f64, axis: f64) -> Option<usize> {
    (0..4).find(|i| js::abs(axis - trunk(c, d, *i)) < MERGED)
}
/// 이 자리에서 다른 선로에 올라타거나 거기서 내리면 그 선로의 번호. 번호는 부를수록 작아진다.
pub(super) fn met(c: &Course, d: f64, axis: Axis) -> Option<usize> {
    let ends = [d - 1e-3, d + 1e-3];
    let [before, after] = ends.map(|d| riding(c, d, axis(d)));
    if before == after {
        return None;
    }
    // 대피선의 자리는 다음 역의 것으로 넘어가는 곳에서 0으로 튄다. 선로가 본선에 붙은 것이 아니고, 그 너머는 다른 노선이 그린다.
    let [p, q] = ends.map(|d| axis(d) * c.layout_sign(d));
    if js::abs(p - q) > 2. * MERGED {
        return None;
    }
    // 튀는 대피선을 이웃 노선의 선로가 이어받는 곳에서도 붙은 것이 아니다. 여기서 대피선의 값을 따르면 전선이 본선으로 가로질러 간다.
    let kept = |i: usize| {
        let [p, q] = ends.map(|d| trunk(c, d, i) * c.layout_sign(d));
        js::abs(p - q) <= 2. * MERGED
    };
    before.into_iter().chain(after).filter(|i| kept(*i)).min()
}

/// `d`가 든 곧은 토막의 두 끝. 받침이거나, 강체 전차선과 만나는 자리(`joins`)이거나, 선로가 끊기거나
/// 본선에 올라타는 자리다.
/// 칸 전체를 보고 정하므로 묶음이 경간 가운데에서 갈려도 같다.
pub(super) fn piece(c: &Course, d: f64, axis: Axis, joins: &[f64]) -> [f64; 2] {
    let [mut a, mut z] = between(c, d);
    let (first, last) = (a, z);
    for &j in joins.iter().filter(|j| **j > first && **j < last) {
        if j <= d { a = js::max(a, j) } else { z = js::min(z, j) }
    }
    let at = |d: f64| axis(d) * c.layout_sign(d);
    // 값이 없는 곳(NaN)과의 사이는 무한히 튄 것으로 본다.
    let gap = |p: f64, q: f64| match (p.is_finite(), q.is_finite()) {
        (true, true) => js::abs(p - q),
        (false, false) => 0.,
        _ => f64::INFINITY,
    };
    let n = js::ceil((last - first) / PROBE);
    let step = (last - first) / n;
    let mut p = (first, at(first));
    let mut i = 1.;
    while i <= n {
        let q = (first + step * i, at(first + step * i));
        i += 1.;
        if gap(p.1, q.1) > JUMP {
            let (mut lo, mut hi) = (p, q);
            for _ in 0..18 {
                let m = (lo.0 + hi.0) / 2.;
                let m = (m, at(m));
                if gap(lo.1, m.1) >= gap(m.1, hi.1) { hi = m } else { lo = m }
            }
            if hi.0 <= d { a = js::max(a, hi.0) } else { z = js::min(z, lo.0) }
        }
        let on = |d: f64| riding(c, d, axis(d));
        if p.1.is_finite() && q.1.is_finite() && on(p.0) != on(q.0) {
            let (mut lo, mut hi, first) = (p.0, q.0, on(p.0));
            for _ in 0..24 {
                let m = (lo + hi) / 2.;
                if on(m) == first { lo = m } else { hi = m }
            }
            if hi <= d { a = js::max(a, hi) } else { z = js::min(z, hi) }
        }
        p = q;
    }
    [a, js::max(a, z)]
}

/// 받침에서 전선이 곡선당김쇠를 끌어당기는 반대쪽, 곧 당김쇠의 뿌리가 있어야 할 쪽. 곧게 지나가면 0.
pub(super) fn held_from(c: &Course, d: f64, x: f64, before: [f64; 2], after: [f64; 2]) -> f64 {
    let off = x - crossing(c, d, [before, after]);
    if js::abs(off) < 0.004 { 0. } else { js::sign(off) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Color;
    use crate::material::Surfaces;
    use crate::model::Shape;
    use crate::scene::catenary::{aerial, overhead, overhead_along, second, support, supports_on};
    use crate::scene::geometry::Batch;
    use crate::scene::rigid_ocs::rigid_section;
    use crate::scene::wire_height::wire_height;
    use crate::scene::wire_changes::{LONGEST, change_near, changes, outward, pairs_near};
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure, seoul_network};
    use std::sync::Arc;

    /// 가공 전차선이 있는 모든 계통의 양방향.
    fn courses() -> Vec<Arc<Course>> {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut out = vec![];
        for line in seoul_network(&data).iter() {
            for dir in [1.0_f64, -1.0_f64] {
                let start = if dir > 0. || line.code == "K2" { 0 } else { line.stops.len() - 1 };
                let (plan, tracks) = departure(&data, &line.code, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                if js::truthy(c.line.train.wire) {
                    out.push(Arc::new(c));
                }
            }
        }
        out
    }
    fn open(c: &Course, d: f64) -> bool {
        !c.tunnel(d) && !rigid_section(c, d)
    }

    /// 칸을 처음 물을 때 셈해도, 앞에서부터 모두 셈한 표와 같다. 여러 스레드가 다른 차례로 묻는다.
    #[test]
    fn bays_do_not_depend_on_who_asks_first() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut seen = [0; 3];
        for (key, dir) in [("K1S", 1.), ("K1S", -1.), ("Kf", 1.), ("Kc", 1.), ("K2", 1.), ("K4", -1.)] {
            let start = if dir > 0. || key == "K2" { 0 } else { data.route(key).stops.len() - 1 };
            let (plan, tracks) = departure(&data, key, start, dir, None, None);
            let [whole, asked] = [(); 2].map(|_| Course::new(&plan.line, dir, &tracks));
            let n = bays(&whole);
            let table: Vec<Extra> = (0..n).map(|i| tight(&whole, i)).collect();
            for t in &table {
                assert_eq!(Extra::of(t.bits()), *t);
                seen[0] += usize::from(t.center);
                seen[1] += usize::from(t.sides[0] || t.sides[1]);
                seen[2] += usize::from(!t.center);
            }
            let check = |i: usize| assert_eq!(extra(&asked, i as f64), table[i], "{key} {dir} {i}");
            std::thread::scope(|s| {
                s.spawn(|| (0..n).rev().for_each(check));
                s.spawn(|| (0..n).step_by(7).for_each(check));
                (0..n).for_each(check);
            });
            // 다시 물으면 적어 둔 값이다.
            (0..n).for_each(check);
            let beyond = [extra(&asked, -1.), extra(&asked, n as f64)];
            let ends = if asked.closed_circuit() {
                [-1., n as f64].map(|i: f64| table[i.rem_euclid(js::round(asked.length / span(&asked))) as usize])
            } else {
                [Extra::default(); 2]
            };
            assert_eq!(beyond, ends, "{key} {dir}");
        }
        assert!(seen.iter().all(|n| *n > 0), "{seen:?}");
    }

    /// 대곡과 능곡 사이처럼 대피선의 값이 한 점에서 0으로 튀는 곳은 본선에 붙은 것이 아니다.
    #[test]
    fn a_road_that_jumps_has_not_met_the_main() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let (plan, tracks) = departure(&data, "Kc", 0, 1., None, None);
        let c = Course::new(&plan.line, 1., &tracks);
        let at = |name: &str| c.stations.iter().find(|s| s.stop.name == name).unwrap().d;
        let (a, z) = (js::min(at("대곡"), at("능곡")), js::max(at("대곡"), at("능곡")));
        let siding = |d: f64| siding_at(&c, d);
        let jumps: Vec<f64> = js::upto(a, z, 0.5).filter(|d| js::abs(siding(*d) - siding(d + 0.5)) > 2.).collect();
        for d in jumps {
            let [p, q] = piece(&c, d, &siding, &[]);
            assert!([p, q].iter().all(|e| met(&c, *e, &siding).is_none()), "{d:.1}: {p:.2} {q:.2}");
            // 그 자리를 이어받는 이웃 선로도 제자리로 곧게 간다.
            let held = js::or(siding(d), siding(d + 0.5));
            for at in [d, d + 0.5] {
                let ends = piece(&c, at, &|_| held, &[]);
                assert!(ends.iter().all(|e| met(&c, *e, &|_| held).is_none()), "이웃 {at:.1}: {ends:?}");
            }
        }
        let mid = (a + z) / 2.;
        let merging = |d: f64| js::max(0., (mid - d) * 0.05) + MERGED * 0.99;
        assert_eq!(met(&c, mid - 1e-9, &|d| if d < mid { MERGED * 1.01 } else { merging(d) }), Some(0));
    }

    /// 2호선은 어느 역에서 떠나든, 이음의 양쪽에서 같은 전주를 본다.
    #[test]
    fn the_circle_closes_on_the_same_masts() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let mut open_at_the_seam = 0;
        for start in 0..data.route("K2").stops.len() - 1 {
            for dir in [1., -1.] {
                let (plan, tracks) = departure(&data, "K2", start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                if !c.closed_circuit() {
                    continue;
                }
                let bays = c.length / span(&c);
                assert!(js::abs(bays - js::round(bays)) < 1e-6 && js::round(bays) % 2. == 0., "{start} {dir}: {bays}");
                let bays = js::round(bays);
                open_at_the_seam += i32::from(!c.tunnel(1.));
                for i in js::range(0., 12.) {
                    for (n, other, lap) in [(i, bays + i, c.length), (bays - 1. - i, -1. - i, -c.length)] {
                        let (d, beyond) = (post(&c, n), post(&c, other));
                        assert!((beyond - lap - d).abs() < 1e-6, "{start} {dir} {n}");
                        assert_eq!(halved(&c, other), halved(&c, n), "{start} {dir} {n}");
                        let [x, z] = point(&c, beyond, 0.);
                        let reference = c.frame(d);
                        assert!((x - reference.x).hypot(z - reference.z) < 1e-6, "{start} {dir} {n}");
                        assert_eq!(stagger(&c, beyond, 0.), stagger(&c, d, 0.), "{start} {dir} {n}");
                        // 전선을 고정한 두 점은 옮기지 않고, 그 사이를 자르는 단면만 한 바퀴 옮긴다.
                        let mid = middle(&c, n);
                        let line = [point(&c, d, -0.2), point(&c, mid, 0.2)];
                        let at = (d + mid) / 2.;
                        assert!((crossing(&c, at + lap, line) - crossing(&c, at, line)).abs() < 1e-6, "{start} {dir} {n}");
                    }
                }
            }
        }
        assert!(open_at_the_seam > 0);
    }

    // 실패한 칸의 정점에서만 받침을 더할 때의 예측과 실제 가닥을 비교한다.
    // 마지막 값은 Run이 그리는 가닥 그대로다. 그 앞의 값은 원인을 나누기 위한 가정이다.
    fn span_report(c: &Course, d: f64, k: usize) -> String {
        let axis = |t: f64| if k == 0 { 0. } else { gap_at(c, t) };
        let roll = |t: f64| c.frame(t).roll * c.layout_sign(t);
        let off = |x: f64| (x - axis(d) + wire_height(c, d) * js::sin(roll(d))) / js::cos(roll(d));
        let i = js::floor((d - ORIGIN) / span(c));
        let i = if d < post(c, i) { i - 1. } else if d >= post(c, i + 1.) { i + 1. } else { i };
        let grid = [post(c, i), post(c, i + 1.)];
        let held = between(c, d);
        let ends = piece(c, d, &axis, crate::scene::catenary::wire_joins(c));
        let plain = |t: f64| point(c, t, axis(t) + stagger(c, t, axis(t)));
        let grid_line = grid.map(plain);
        let estimate = |t: f64| crossing(c, t, grid_line) - axis(t);
        let peak = js::max_of([0.25, 0.4, 0.5, 0.6, 0.75].map(|r| js::abs(estimate(grid[0] + (grid[1] - grid[0]) * r))));
        let parallel = held.map(|t| point(c, t, axis(d) + stagger(c, t, axis(t))));
        let fixed = crossing(c, d, parallel) - axis(d);
        let shifted = crossing(c, d, held.map(plain)) - axis(d);
        let banked = held.map(|t| {
            let x = axis(t) - wire_height(c, t) * js::sin(roll(t)) + stagger(c, t, axis(t)) * js::cos(roll(t));
            point(c, t, x)
        });
        let side = ends.map(|t| change_near(c, t, 0.).and_then(|m| outward(c, m, axis(t))).unwrap_or(0.));
        let drawn = off(overhead_along(c, d, &axis).x);
        format!(
            "d={d:.2} 격자={grid:.2?} 5점최대={peak:.5} 예측={:.5} 받침={held:.2?} 축={:.4?} 고정축={fixed:.5} 이동축={shifted:.5} 롤포함={:.5} 끝={ends:.2?} 전환방향={side:?} 실제={drawn:.5}",
            estimate(d), [held[0], d, held[1]].map(axis), off(crossing(c, d, banked))
        )
    }

    /// 금천구청과 중랑은 이미 가운데를 받쳐도 한쪽 반경간에서 벗어났다.
    /// 안양은 기울기를 넣어야, 춘천은 종전 다섯 단면의 사이를 봐야 찾을 수 있다.
    #[test]
    fn the_moving_road_uses_the_drawn_supports() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for (key, cases) in [
            ("K1S", &[("금천구청", 109., true), ("안양", 159., false)][..]),
            ("Kf", &[("회기", 112., true), ("중랑", 186., true), ("춘천", -320., false)][..]),
        ] {
            let (plan, tracks) = departure(&data, key, 0, 1., None, None);
            let c = Course::new(&plan.line, 1., &tracks);
            for &(name, from, split) in cases {
                let at = c.stations.iter().find(|s| s.stop.name == name).unwrap().d + from;
                let i = js::floor((at - ORIGIN) / span(&c));
                let (a, z) = (post(&c, i), post(&c, i + 1.));
                let mut held = vec![];
                supports_on(&c, a, z, |d, _| held.push(d));
                assert_eq!(held.first(), Some(&a));
                assert!(held.contains(&middle(&c, i)), "{name} {held:?}");
                if split {
                    assert!(between(&c, at)[1] - between(&c, at)[0] <= span(&c) / 4., "{name} {held:?}");
                }
                held.push(z);
                for pair in held.windows(2) {
                    let (p, q) = (pair[0], pair[1]);
                    assert!(q - p >= span(&c) / 4.);
                    assert_eq!(between(&c, p), [p, q]);
                    assert_eq!(between(&c, q - 1e-5), [p, q]);
                    assert_eq!(crate::scene::road_rail::off_the_road(&c, p), p);
                    let side = |d| gap_at(&c, d);
                    let actual = overhead_along(&c, p, &side);
                    assert!((actual.x - overhead(&c, p, side(p)).x).abs() < 1e-6);
                }
                // 두 가닥을 모두 보고, 기존 2.5 m 검사점 사이도 확인한다.
                for d in js::through(a, z, 0.5) {
                    for road in [0, 1] {
                        let axis = |t| trunk(&c, t, road);
                        let roll = c.frame(d).roll * c.layout_sign(d);
                        let x = overhead_along(&c, d, &axis).x;
                        let off = (x - axis(d) + wire_beside(&c, d, axis(d)) * js::sin(roll)) / js::cos(roll);
                        assert!(off.abs() <= 0.35, "{name} {d} #{road} {off}");
                    }
                }
            }
        }
    }

    /// 격자 가운데만 보면 놓치는 곳들. 가닥 전환·합류·굴 어귀에서도 그려진 가닥을 직접 잰다.
    #[test]
    fn the_strip_carries_the_wire_at_changes_merges_and_portals() {
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for (key, dir, cases) in [
            ("K1", -1., &[("동인천", -789., 0), ("전곡", 329., 1)][..]),
            ("K4", -1., &[("오이도", 138., 1)][..]),
            ("K9", 1., &[("개화", 112., 1)][..]),
            ("Kc", 1., &[("운길산", -1104., 1)][..]),
            ("Ke", 1., &[("검암", -472., 1)][..]),
            ("Kf", -1., &[("가평", -1944., 0)][..]),
            ("KfG", -1., &[("가평", -1944., 0)][..]),
        ] {
            let start = if dir > 0. { 0 } else { data.route(key).stops.len() - 1 };
            let (plan, tracks) = departure(&data, key, start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            for &(name, from, road) in cases {
                let station = c.stations.iter().find(|s| s.stop.name == name).unwrap();
                let at = js::round((station.d + from) / PROBE) * PROBE;
                let axis = |d| trunk(&c, d, road);
                assert!(open(&c, at), "{key} {name} {at}");
                for d in js::through(at - PROBE, at + PROBE, 0.5).filter(|&d| open(&c, d)) {
                    let roll = c.frame(d).roll * c.layout_sign(d);
                    let x = overhead_along(&c, d, &axis).x;
                    let off = (x - axis(d) + wire_beside(&c, d, axis(d)) * js::sin(roll)) / js::cos(roll);
                    assert!(off.abs() <= 0.35, "{key} {name} {d} {off}");
                }
            }
        }
    }

    /// 집전판의 곧은 부분은 가운데에서 0.75 m까지다(`pantograph`). 바람과 차체의 흔들림 몫을 남긴다.
    #[test]
    fn the_wire_stays_on_the_strip() {
        let mut wrong = vec![];
        for c in courses() {
            let (mut worst, mut more, mut all) = ([0., 0.], 0, 0);
            // 한 자리는 가장 큰 값 하나로 적는다: 거리, 선로, 편위.
            let mut spots: Vec<(f64, usize, f64)> = vec![];
            supports_on(&c, 0., c.length, |d, i| {
                if open(&c, d) {
                    all += 1;
                    more += i32::from(i.fract() != 0.);
                }
            });
            for step in 0..(c.length / 2.5) as usize {
                let d = step as f64 * 2.5;
                if !open(&c, d) {
                    continue;
                }
                // 옆 선로는 갈라지는 곳에서 자신의 모양을 따로 갖는다.
                for (k, axis) in [0., gap_at(&c, d)].into_iter().enumerate() {
                    let p = overhead_along(&c, d, &|d| if k == 0 { 0. } else { gap_at(&c, d) });
                    let roll = c.frame(d).roll * c.layout_sign(d);
                    let off = js::abs((p.x - axis + wire_height(&c, d) * js::sin(roll)) / js::cos(roll));
                    worst[k] = js::max(worst[k], off);
                    if off > 0.35 {
                        match spots.iter_mut().rev().find(|p| p.1 == k && d - p.0 < 30.) {
                            Some(p) if p.2 < off => *p = (d, k, off),
                            Some(_) => {}
                            None => spots.push((d, k, off)),
                        }
                    }
                }
            }
            wrong.extend(spots.iter().map(|&(d, k, off)| {
                let s = c.nearest(d);
                let at = [0., gap_at(&c, d)][k];
                let report = span_report(&c, d, k);
                format!("{} {:+} {} {:+.0} 선로 {k}({at:.1} m): {off:.5} {report}", c.line.code, c.dir, s.stop.name, d - s.d)
            }));
            println!("{} {:+}: 받침 {all}, 더한 것 {more}, 가장 큰 편위 {:.2} {:.2}", c.line.code, c.dir, worst[0], worst[1]);
        }
        assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
    }

    /// 전선이 바뀌는 자리의 표를 적고, 두 가닥이 습판 안에 있는지와 들려 나간 가닥의 끝이 모두 전주나 빔에 묶이는지 본다.
    #[test]
    fn every_wire_ends_on_a_support() {
        let kit = Surfaces::open();
        let (mut wrong, mut count) = (vec![], 0);
        for c in courses() {
            let s = crate::scene::catenary::span(&c);
            let mut last = 0.;
            for &m in changes(&c) {
                let st = c.nearest(m);
                let name = format!("{} {:+} {} {:+.0}", c.line.code, c.dir, st.stop.name, m - st.d);
                // 앞 자리에서 이곳까지 굴이나 강체가 없으면 한 가닥이다.
                let whole = (0..((m - last) / 10.) as usize).all(|i| open(&c, last + i as f64 * 10.));
                let note = if whole && m - last > LONGEST { ", 한도보다 긺" } else { "" };
                println!("{name} m, 앞에서 {:.0} m{note}", m - last);
                last = m;
                count += 1;
                let gap = gap_at(&c, m);
                for axis in if js::abs(gap) < 0.05 { vec![0.] } else { vec![0., gap] } {
                    if outward(&c, m, axis).is_none() {
                        wrong.push(format!("{name}: 바깥쪽을 모름"));
                        continue;
                    }
                    let road = |d: f64| if axis == 0. { 0. } else { gap_at(&c, d) };
                    // 내려와 있는 동안의 두 가닥.
                    for e in [m - 0.05 * s, m + 0.05 * s] {
                        let q = second(&c, e, &road).unwrap();
                        let off = [q.x, overhead(&c, e, road(e)).x].map(|x| js::abs(x - road(e) + wire_height(&c, e) * js::sin(c.frame(e).roll * c.layout_sign(e))));
                        if js::max(off[0], off[1]) > 0.35 {
                            wrong.push(format!("{name}: 편위 {off:.2?}"));
                        }
                    }
                }
            }
            let mouths: Vec<_> = pairs_near(&c, 0., c.length).collect();
            if !mouths.is_empty() {
                println!("{} {:+}: 굴 어귀의 두 줄 {}곳", c.line.code, c.dir, mouths.len());
            }
            let ends = changes(&c).iter().flat_map(|&m| [(m, m - 2. * s), (m, m + 2. * s)]);
            for (m, d) in ends.chain(mouths.iter().map(|[m, j]| (*m, m + js::sign(m - j) * 2. * s))) {
                let st = c.nearest(m);
                let name = format!("{} {:+} {} {:+.0}", c.line.code, c.dir, st.stop.name, m - st.d);
                let gap = gap_at(&c, d);
                let roads = if js::abs(gap) < 0.05 { vec![0.] } else { vec![0., gap] };
                let b = Batch::new(&c, &kit, "");
                support(&b, d, &roads, js::min(0., gap) - 2.41, js::max(0., gap) + 2.41);
                // 받침이 그린 것 가운데 구리 전선은 묶이는 가닥뿐이다.
                let copper = Color::of(0x53_433a);
                let same = |k: &[f32]| [copper.r, copper.g, copper.b].iter().zip(k).all(|(p, q)| js::abs(p - f64::from(*q)) < 1e-5);
                let tails: usize = b.finish().draws.iter().map(|w| w.instances.iter().filter(|i| same(&i.color[..3])).count()).sum();
                if tails != roads.len() {
                    wrong.push(format!("{name}: {:+.0} m 전주에 묶인 가닥 {tails}, 선로 {}", d - m, roads.len()));
                }
            }
        }
        println!("{count}곳");
        assert!(count > 40, "{count}");
        assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
    }

    /// 두 계통이 한 줄기를 쓰는 구간의 장면에서, 전선이 선로를 가로질러 옆 선로로 건너가지 않는다. 대곡과 능곡의 사이에서
    /// 중앙선의 대피선이 끝나고 서해선이 이어받는 자리에 그런 가닥이 있었다.
    #[test]
    fn no_wire_crosses_over_to_the_next_road() {
        use crate::scene::way::track_section;
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        let kit = Surfaces::open();
        // 전차선, 조가선, 급전선의 빛깔.
        let wires = [0x53_433a, 0x4a_504f, 0x47_4740].map(Color::of);
        let mut wrong = vec![];
        let mut seen = 0;
        for (line, dir, name, reach) in [("Ki", 1.0_f64, "대곡", 1500.), ("Ki", -1., "능곡", 1500.), ("KcS", 1., "능곡", 1500.), ("KcS", 1., "행신", 1500.), ("Kc", 1., "강매", 1500.)] {
            let start = if dir > 0. { 0 } else { data.route(line).stops.len() - 1 };
            let (plan, tracks) = departure(&data, line, start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let at = c.stations.iter().find(|s| s.stop.name == name).unwrap().d;
            let mut a = js::floor(at / 60.) * 60.;
            while a < at + reach {
                for draw in &track_section(&c, &kit, a, a + 60.).model.draws {
                    for i in &draw.instances {
                        if !wires.iter().any(|w| [w.r, w.g, w.b].iter().zip(i.color).all(|(p, q)| js::abs(p - f64::from(q)) < 1e-5)) {
                            continue;
                        }
                        let [along, middle] = [1, 3].map(|k| [0, 2].map(|j| f64::from(i.columns[k][j])));
                        let d = (0..=60).map(|k| a + f64::from(k)).min_by(|p, q| {
                            let far = |d: f64| js::hypot(&[c.frame(d).x - middle[0], c.frame(d).z - middle[1]]);
                            far(*p).total_cmp(&far(*q))
                        });
                        let f = c.frame(d.unwrap());
                        let across = js::abs(along[1] * f.dx - along[0] * f.dz);
                        let ahead = js::abs(along[0] * f.dx + along[1] * f.dz);
                        seen += 1;
                        if across > 1.5 && across > ahead {
                            let side = (middle[1] - f.z) * f.dx - (middle[0] - f.x) * f.dz;
                            wrong.push(format!("{line} {dir:+} {name} {:+.0} m, 옆 {side:.1} m, 높이 {:.2}: 옆으로 {across:.1} m, 앞으로 {ahead:.2} m", d.unwrap() - at, f64::from(i.columns[3][1]) - f.y));
                        }
                    }
                }
                a += 60.;
            }
        }
        assert!(seen > 1000, "{seen}");
        assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
    }

    /// 그려진 전선을 잰다. 묶음이 경간 가운데에서 갈려도 받침 사이의 토막들은 한 직선에 있고, 받침에서 이어진다.
    #[test]
    fn the_drawn_wire_is_straight_between_supports() {
        const COPPER: u32 = 0x53_433a;
        let copper = Color::of(COPPER);
        let kit = Surfaces::open();
        let mut seen = 0;
        for c in courses() {
            // 굽은 정도가 큰 칸부터 몇 곳.
            let mut spans: Vec<(f64, [f64; 2])> = vec![];
            let mut d = 60.;
            while d < c.length - 60. {
                let [a, z] = between(&c, d);
                // 전선이 바뀌는 칸에는 다른 가닥도 있다.
                let single = change_near(&c, (a + z) / 2., 2.6).is_none() && pairs_near(&c, a, z).next().is_none();
                if single && open(&c, a) && open(&c, z) && open(&c, (a + z) / 2.) {
                    spans.push((bow(&c, a, z, &|_| 0.), [a, z]));
                }
                d = z + 0.1;
            }
            spans.sort_by(|p, q| q.0.total_cmp(&p.0));
            for (_, [a, z]) in spans.into_iter().take(6) {
                let cuts = [a - 4., a + (z - a) * 0.37, z + 3.];
                let mut middles: Vec<[f64; 2]> = vec![];
                for w in cuts.windows(2) {
                    let b = Batch::new(&c, &kit, "");
                    aerial(&b, w[0], w[1], &|_| 0.);
                    for draw in b.finish().draws {
                        assert!(matches!(draw.shape, Shape::Standard(_)));
                        for i in &draw.instances {
                            let same = [copper.r, copper.g, copper.b].iter().zip(i.color).all(|(p, q)| js::abs(p - f64::from(q)) < 1e-5);
                            if same {
                                middles.push([f64::from(i.columns[3][0]), f64::from(i.columns[3][2])]);
                            }
                        }
                    }
                }
                let ends = [a, z].map(|d| point(&c, d, overhead(&c, d, 0.).x));
                let along = [ends[1][0] - ends[0][0], ends[1][1] - ends[0][1]];
                let long = js::hypot(&along);
                let mut inside = 0;
                for m in middles {
                    let v = [m[0] - ends[0][0], m[1] - ends[0][1]];
                    let t = (v[0] * along[0] + v[1] * along[1]) / long;
                    if t > 0. && t < long {
                        inside += 1;
                        let off = js::abs(v[0] * along[1] - v[1] * along[0]) / long;
                        // 좌표를 f32로 담으므로 원점에서 먼 곳은 8 mm까지 어긋난다.
                        assert!(off < 0.02, "{} {:+} {a}..{z}: {off:.3}", c.line.code, c.dir);
                    }
                }
                assert!(inside >= 3, "{} {a}: {inside}", c.line.code);
                seen += 1;
            }
        }
        assert!(seen > 100, "{seen}");
    }
}
