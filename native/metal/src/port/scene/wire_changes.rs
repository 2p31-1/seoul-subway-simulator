//! 전차선이 바뀌는 곳. 한 가닥은 끝없이 길 수 없어, 다음 가닥이 옆에서 내려와 두 칸을 나란히 가고
//! 먼저 것이 들려 올라가 전주에 묶인다.
//!
//! 가운데 전주 M에서 두 가닥이 같은 높이로 15 cm 떨어지고, 한 칸 밖에서 하나가 30 cm 들리고, 두 칸 밖에서
//! 끝난다. 간격과 들림, 인류구간의 길이(1,600 m 이하), 양쪽 끝의 장력장치와 가운데의 흐름방지는
//! 철도전철전력설비시설지침(건설교통부)과 KR E-03060 Rev.3에서 가져왔다.
//! https://www.codil.or.kr/filebank/moctroadguide/RR/CIKCRR213974/CIKCRR213974.pdf
//! 직류 구간의 굴 어귀에서는 강체를 만나기 전의 전차선이 두 줄이다(KR E-03040). 그 길이는 추정이다.
//! 어느 전주에서 바뀌는지는 추정이다. 역, 분기기, 다리, 급한 곡선, 굴 어귀를 피해 고른다.
use super::bridges::spans;
use super::catenary::{ORIGIN, span, wire_joins};
use super::catenary_types::{k_line, number};
use super::rigid_ocs::rigid_section;
use super::road_rail::off_the_road;
use super::stations::gyeongin_halls::soffit_at;
use super::stations::hoegi_house::below_hoegi;
use super::stations::neighbour::neighbour_roads;
use super::turnout::turnouts;
use super::way::gap_at;
use super::wire_spans::{bow, halved, moved, strays_between};
use crate::course::Course;
use crate::js;

/// 한 가닥이 바뀌지 않고 갈 수 있는 길이.
pub(super) const LONGEST: f64 = 1600.;
/// 이보다 자주 바꾸지는 않는다. 추정.
const SHORTEST: f64 = 700.;
/// 나란한 두 가닥의 사이의 반.
pub(super) const APART: f64 = 0.075;
/// 한 칸 밖에서 들린 높이와 비켜난 거리. 비켜난 거리는 추정.
pub(super) const LIFT: f64 = 0.3;
pub(super) const ASIDE: f64 = 0.25;
/// 굴 어귀에서 나란한 두 줄의 사이. KR E-03040의 트윈 심플 커티너리는 약 10 cm다.
pub(super) const TWIN: f64 = 0.1;

/// 한 구간의 바뀌는 자리와, 두 자리의 가운데에서 가닥을 붙드는 전주.
struct Changes {
    at: Vec<f64>,
    held: Vec<f64>,
    /// 굴 어귀의 두 줄 구간: 둘째 줄이 내려오는 전주와 강체를 만나는 자리.
    pairs: Vec<[f64; 2]>,
}

/// 전선이 걸린 칸인지.
fn open(c: &Course, d: f64) -> bool {
    d >= 0. && d <= c.length && !c.tunnel(d) && !rigid_section(c, d)
}
/// 가운데 전주가 될 수 있는 자리인지. 앞뒤 두 칸이 함께 비어 있어야 한다. 굴 어귀에서는 뒤 두 칸만 본다.
fn clear(c: &Course, i: f64, [before, after]: [i32; 2]) -> bool {
    let s = span(c);
    let d = i * s + ORIGIN;
    let (a, z) = (d - f64::from(before) * s, d + f64::from(after) * s);
    let steps = || (0..=16).map(move |k| a - 0.4 * s + f64::from(k) * (z - a + 0.8 * s) / 16.);
    let quiet = |d: f64| open(c, d) && !below_hoegi(c, d) && soffit_at(c, d).is_none();
    if !steps().all(quiet) || (-before..after).any(|k| halved(c, i + f64::from(k))) || (-before..=after).any(|k| moved(c, i + f64::from(k))) {
        return false;
    }
    // 건널목의 차도를 피해 옮겨 서는 전주에는 가닥을 묶을 수 없다.
    let shifted = |k: i32| {
        let post = d + f64::from(k) * s;
        off_the_road(c, post) != post
    };
    if (-before..=after).any(shifted) {
        return false;
    }
    let near = |p: f64, q: f64| js::min(p, q) < z + 15. && js::max(p, q) > a - 15.;
    if c.stations.iter().any(|t| near(t.d - t.half - 40., t.d + t.half + 40.))
        || spans(c).iter().any(|p| near(p.a, p.b))
        || turnouts(c).iter().any(|t| near(t.start, t.end))
    {
        return false;
    }
    // 한강철교의 앞뒤, 영등포와 구로의 구내는 받침이 저마다의 모양이다.
    if c.track.han.as_ref().is_some_and(|h| near(js::min(h.yongsan, h.noryangjin) - 700., js::max(h.yongsan, h.noryangjin) + 700.)) {
        return false;
    }
    // 가닥이 묶이는 양 끝의 전주도 그 구내의 것이 아니어야 한다. 신길의 남쪽에서 한쪽 끝이 영등포의 받침에 걸려 묶이지 않았다.
    if c.line.code.starts_with("K1") && [a, d, z].iter().any(|&d| ["139", "140", "141"].contains(&&*c.nearest(d).stop.code)) {
        return false;
    }
    let gap = gap_at(c, d);
    // 두 선로의 사이가 바뀌는 곳에는 다른 선로가 끼어든다. 지침의 굽은 칸의 한도로는 반지름 600 m.
    let even = |x: f64| js::abs(gap_at(c, x) - gap) < 0.5;
    let straight = |k: f64| bow(c, d + k * s, d + (k + 1.) * s, &|_| 0.) < s * s / (8. * 600.);
    if !(gap.abs() < 0.05 || gap.abs() > 3.4) || !steps().all(even) || !(-before..after).all(|k| straight(f64::from(k))) {
        return false;
    }
    // 두 줄이 반대쪽으로 갈라지는 가운데 전주. 전환을 배치하기 전에 앞뒤의 실제 가닥을 비교한다.
    // 굴 어귀의 덧가닥은 본선의 좌우 편위를 바꾸지 않는다.
    if before > 0 && after > 0 {
        let roads: [super::turnout::Axis; 2] = [&|_| 0., &|at| gap_at(c, at)];
        for axis in roads {
            let Some(side) = outward(c, d, axis(d)) else { return false };
            if strays_between(c, d - s, d, axis, [0., side * APART]) || strays_between(c, d, d + s, axis, [-side * APART, 0.]) {
                return false;
            }
        }
    }
    // 위로 다른 선로나 그 다리가 지나면 전선이 그 밑으로 낮아진다.
    let above = |d: f64| neighbour_roads(c, d - 0.1, d + 0.1).iter().any(|r| r.rise(c, d) > 3. && js::abs(r.axis(c, d)) < 20.);
    !(c.line.shared && steps().any(above))
}
fn find(c: &Course) -> Changes {
    let s = span(c);
    let count = js::max(0., js::floor((c.length - ORIGIN) / s)) as usize;
    let at = |i: usize| i as f64 * s + ORIGIN;
    let mut out = Changes { at: vec![], held: vec![], pairs: vec![] };
    let mut i = 0;
    while i < count {
        if !open(c, at(i) + s / 2.) {
            i += 1;
            continue;
        }
        let first = i;
        while i < count && open(c, at(i) + s / 2.) {
            i += 1;
        }
        let end = at(i);
        let mut from = at(first);
        while end - from > LONGEST {
            let spots = (first..i).filter(|&k| at(k) > from + SHORTEST && at(k) < end - 8. * s);
            let fits = |k: &usize| clear(c, *k as f64, [2, 2]);
            // 남은 길이를 고르게 나누는 자리에 가까운 것부터. 한도 안에 없으면 그 뒤의 첫 자리다.
            let even = (end - from) / js::ceil((end - from) / 1400.);
            let mut within: Vec<usize> = spots.clone().filter(|&k| at(k) <= from + LONGEST).collect();
            within.sort_by(|p, q| js::abs(at(*p) - from - even).total_cmp(&js::abs(at(*q) - from - even)));
            let later = || spots.clone().filter(|&k| at(k) > from + LONGEST).find(fits);
            let Some(k) = within.into_iter().find(fits).or_else(later) else { break };
            out.held.push(at(((at(k) + from) / 2. / s) as usize));
            out.at.push(at(k));
            from = at(k);
        }
        if end - from > 800. {
            out.held.push(at(((end + from) / 2. / s) as usize));
        }
    }
    for &j in wire_joins(c) {
        for way in [-1., 1.] {
            if !open(c, j + way * 2.) || open(c, j - way * 2.) || weighted(c, j) {
                continue;
            }
            let i = if way > 0. { js::ceil((j + 0.8 * s - ORIGIN) / s) } else { js::floor((j - 0.8 * s - ORIGIN) / s) };
            // 짧은 땅 위 구간은 반대쪽 어귀의 줄과 겹친다.
            let short = wire_joins(c).iter().any(|k| (k - j) * way > 0.5 && (k - j) * way < 8. * s);
            if !short && clear(c, i, if way > 0. { [0, 2] } else { [2, 0] }) {
                out.pairs.push([i * s + ORIGIN, j]);
            }
        }
    }
    out
}
/// 이 노선에서 전차선이 바뀌는 자리들.
pub fn changes(c: &Course) -> &[f64] {
    &c.memo.peek(|| find(c)).at
}
/// 양쪽 장력장치 사이의 가운데에서 가닥이 흐르지 않게 붙든 자리들.
pub fn held_still(c: &Course) -> &[f64] {
    &c.memo.peek(|| find(c)).held
}
/// `d`에서 `spans`칸 안에 있는 바뀌는 자리.
pub(super) fn change_near(c: &Course, d: f64, count: f64) -> Option<f64> {
    let reach = count * span(c) + 0.01;
    let list = changes(c);
    let i = list.partition_point(|m| *m < d - reach);
    list.get(i).copied().filter(|m| *m <= d + reach)
}
/// `[from, to]`에 걸치는 두 줄 구간. 둘째 줄이 묶이는 두 칸 뒤까지 센다.
pub(super) fn pairs_near(c: &Course, from: f64, to: f64) -> impl Iterator<Item = [f64; 2]> + '_ {
    let reach = 2. * span(c) + 0.01;
    c.memo.peek(|| find(c)).pairs.iter().copied().filter(move |[m, j]| {
        let end = m + js::sign(m - j) * reach;
        js::min(end, *j) <= to && js::max(end, *j) >= from
    })
}
/// 다른 가닥이 들려 나가는 한 칸: 가운데 전주, 나가는 쪽, 굴 어귀의 둘째 줄인지.
pub(super) fn leaving(c: &Course, d: f64) -> Option<(f64, f64, bool)> {
    if let Some(m) = change_near(c, d, 1.) {
        return Some((m, if d < m { -1. } else { 1. }, false));
    }
    let on = |[m, j]: &[f64; 2]| {
        let u = (d - m) * js::sign(m - j);
        u >= -0.01 && u <= span(c) + 0.01
    };
    pairs_near(c, d, d).find(on).map(|[m, j]| (m, js::sign(m - j), true))
}
/// 이 전주에 가닥이 묶이면 그 가운데 전주.
pub(super) fn tied(c: &Course, d: f64) -> Option<f64> {
    let far = 2. * span(c);
    let pair = || pairs_near(c, d, d).find(|[m, j]| js::abs(m + js::sign(m - j) * far - d) < 0.02).map(|p| p[0]);
    change_near(c, d, 2.).filter(|m| js::abs(js::abs(d - m) - far) < 0.02).or_else(pair)
}
/// 제 선로 둘 가운데 하나면 전선이 묶이는 바깥쪽. 옆 노선의 선로와 측선은 이 셈에 들지 않는다.
pub(super) fn outward(c: &Course, d: f64, axis: f64) -> Option<f64> {
    let gap = gap_at(c, d);
    if js::abs(gap) < 0.05 {
        // 단선의 전주는 한쪽에 줄지어 선다.
        return (js::abs(axis) < 0.05).then_some(-c.dir);
    }
    if js::abs(axis) < 0.05 {
        Some(-js::sign(gap))
    } else if js::abs(axis - gap) < 0.05 {
        Some(js::sign(gap))
    } else {
        None
    }
}
/// 바퀴와 추로 당기는 교류 구간인지. 직류의 2호선은 전주에 원통이 보인다(#54450, #54473, #54484).
/// 바퀴는 병점~서동탄(#55990, #55992, #56044)에서만 보았고 나머지는 추정이다.
pub(super) fn weighted(c: &Course, d: f64) -> bool {
    let code = &*c.line.code;
    !(k_line(code, "2356789a") || code == "K4" && number(&c.nearest(d).stop.code) < 435.)
}
