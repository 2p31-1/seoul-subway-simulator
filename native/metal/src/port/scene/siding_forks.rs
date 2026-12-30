//! 측선끼리 갈리고 만나는 자리. 지도의 측선은 선로마다 따로 그려져, 분기기에서 두 선로의 침목이 서로 뚫고 크로싱과
//! 전철기가 없었다. 침목이 겹치는 선로들에는 모두를 받치는 긴 침목 하나를 놓고, 크로싱과 가드레일, 전철기를 세운다.
//! 텅레일의 폭과 전철기의 꼴은 본선의 분기기(turnout.rs)를 따른다. 구내의 분기기가 모두 전동이라고 본 것은 추정이다.
use super::geometry::Batch;
use super::land::Yards;
use super::sidetrack_support::joined;
use super::siding_curve::{Curve, way_out};
use super::siding_map::spans;
use super::turnout::{TIP, rail_centre};
use crate::geom::{Geometry, Matrix4, Quaternion, v3};
use crate::js;
use crate::lines::mix;
use crate::material::Mat;
use std::sync::Arc;

type P2 = [f64; 2];
type Row = [f64; 4];
/// 침목의 반길이.
pub const TIE: f64 = 1.235;
/// 이보다 크게 엇갈리는 두 선로는 분기기의 두 갈래가 아니다. 추정.
const ALONG: f64 = 0.94;
/// 긴 침목을 함께 쓰는 두 선로의 높이 차.
pub const LEVEL: f64 = 0.06;
/// 표준궤의 레일 두 줄 가운데에서 선로 중심까지.
const GAUGE: f64 = 1.435;
/// 옮겨 그린 두 칸의 끝이 만난 것으로 보는 거리. 칸마다 따로 셈해 아주 조금 다를 수 있다.
const MEETS: f64 = 0.02;
/// 분기기에서 크로싱을 찾는 거리.
const LONGEST: f64 = 60.;
/// 측선의 받침 높이에서 레일 윗면까지.
pub const RAIL: f64 = 0.593;

fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn less(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}

/// 그려진 측선 한 칸.
pub struct Road {
    pub row: Row,
    pub curve: Curve,
    /// 두 끝의 받침 높이.
    pub rise: [f64; 2],
}
/// 한 자리의 직각 방향에서 만난 선로.
#[derive(Clone, Copy, Debug)]
struct Beside {
    /// 옆으로 떨어진 거리(`Curve::beside`의 방향).
    off: f64,
    way: P2,
    y: f64,
    /// 선로 한 칸에서의 몫.
    t: f64,
}
impl Road {
    /// `at`에서 `way`에 직각인 선이 이 선로를 지나는 자리.
    fn beside(&self, at: P2, way: P2) -> Option<Beside> {
        let ahead = |t: f64| dot(less(self.curve.at(t), at), way);
        let (first, last) = (ahead(0.), ahead(1.));
        if first * last > 0. || first == last {
            return None;
        }
        let (mut a, mut z) = (0., 1.);
        for _ in 0..40 {
            let t = (a + z) / 2.;
            if (ahead(t) > 0.) == (last > first) {
                z = t;
            } else {
                a = t;
            }
        }
        let t = (a + z) / 2.;
        let own = self.curve.way(t);
        let along = dot(own, way);
        if js::abs(along) < ALONG {
            return None;
        }
        let off = less(self.curve.at(t), at);
        let on = if along < 0. { [-own[0], -own[1]] } else { own };
        Some(Beside { off: off[0] * way[1] - off[1] * way[0], way: on, y: mix(self.rise[0], self.rise[1], t), t })
    }
    /// `t`의 직각 방향에서 만나는, 높이가 같은 선로들.
    fn level_with<'a>(&self, t: f64, others: impl Iterator<Item = &'a Road>) -> Vec<(Beside, &'a Road)> {
        let (at, way, y) = (self.curve.at(t), self.curve.way(t), mix(self.rise[0], self.rise[1], t));
        others.filter_map(|road| Some((road.beside(at, way)?, road))).filter(|(p, _)| js::abs(p.y - y) < LEVEL).collect()
    }
    /// `t`의 침목이 겹치는 자리에서 긴 침목을 맡는 쪽. 선로들이 저마다 셈해도 같은 쪽을 고르도록, 방향을 더해 한쪽으로 맞춘다.
    /// 제 침목에 바로 겹치는 선로만 더하면 셋 넘게 이어진 데서 선로마다 다른 짝을 더한다. 남영 북쪽의 완행 장면에서는 거의 남북으로
    /// 뻗은 본선 둘과 건넘선 두 갈래가 서로 다른 쪽을 골라 넷이 모두 물러나, 17 m에 침목이 하나도 없었다. 이어서 겹치는 선로를 모두 더한다.
    fn hand(&self, t: f64, beside: &[(Beside, &Road)]) -> f64 {
        let mut sum = self.curve.way(t);
        for side in [-1., 1.] {
            let mut chain: Vec<&Beside> = beside.iter().map(|(p, _)| p).filter(|p| p.off * side > 0. || p.off == 0. && side > 0.).collect();
            js::sort_by(&mut chain, |p, q| js::abs(p.off) - js::abs(q.off));
            let mut far = 0.;
            for p in chain {
                if js::abs(p.off) >= far + 2. * TIE {
                    break;
                }
                far = js::abs(p.off);
                sum = [sum[0] + p.way[0], sum[1] + p.way[1]];
            }
        }
        if sum[0] < 0. || sum[0] == 0. && sum[1] < 0. { -1. } else { 1. }
    }
    /// `t`의 침목을 옆 선로에 맡기고 물러나는가. 같은 자리에 겹친 선로는 토막의 값으로 가린다.
    fn yields(&self, hand: f64, beside: &[(Beside, &Road)]) -> bool {
        let mut over = beside.iter().filter(|(p, _)| js::abs(p.off) < 2. * TIE);
        over.any(|(p, road)| p.off * hand > 1e-6 || js::abs(p.off) <= 1e-6 && road.row < self.row)
    }
}
/// 길이가 `long`인 칸에 놓는 침목의 수. 칸을 고르게 나눈 가운데마다 하나다.
pub fn ties(long: f64) -> f64 {
    js::max(1., js::round(long / 0.625))
}
/// `at`에서 `way`에 직각인 선이 이 측선을 지나는 자리: 거리(`Curve::beside`의 방향)와 레일 윗면의 높이.
pub fn across(road: &Road, at: P2, way: P2) -> Option<[f64; 2]> {
    road.beside(at, way).map(|p| [p.off, p.y + RAIL])
}
/// `at`에서 `way`에 직각인 선에서 받침 높이가 `y`인 이 측선까지의 거리(`Curve::beside`의 방향). 높이가 다르면 없다.
pub fn level_beside(road: &Road, at: P2, way: P2, y: f64) -> Option<f64> {
    road.beside(at, way).filter(|p| js::abs(p.y - y) < LEVEL).map(|p| p.off)
}

/// `own`의 `t`에 놓일 침목이 옆으로 덮는 폭. 옆 선로의 침목과 겹치면 하나가 모두를 받치고, 그 몫을 맡지 않은
/// 선로에서는 없다. 한쪽에 겹치는 선로가 있으면 물러나고, 맡은 선로는 다른 쪽으로 겹치는 데까지 이어 덮는다.
/// 다리 위에서도 같다.
/// `others`는 `around`로 모은 선로다.
pub fn tie(own: &Road, t: f64, others: &[Road]) -> Option<[f64; 2]> {
    // 직각 방향이 선로마다 조금씩 달라, 맡은 쪽에서는 이만큼 더 먼 선로까지 본다. 측선 자료의 1/8에서
    // 세어, 아무도 맡지 않는 침목이 5 %에서 0.2 %로 줄어드는 값이다. 그 선로가 제 쪽에서 재어 물러날 때만 덮는다.
    // 보지 않고 덮으면 물러나지 않은 선로의 침목이 긴 침목에 통째로 겹친다.
    const SPARE: f64 = 0.2;
    let beside = own.level_with(t, others.iter());
    let hand = own.hand(t, &beside);
    if own.yields(hand, &beside) {
        return None;
    }
    // 두 선로의 침목은 0.3 m까지 앞뒤로 어긋난다. 벌어지는 데서는 그 사이에 겹침이 끝나기도 하므로, 물러나는지를 이 자리가 아니라
    // 그 선로가 실제로 침목을 놓는 가장 가까운 자리에서 본다(의정부에서는 온전한 침목이 긴 침목 속에 하나 남았다).
    let gives_way = |p: &Beside, road: &Road| {
        let n = ties(js::hypot(&[road.row[2] - road.row[0], road.rise[1] - road.rise[0], road.row[3] - road.row[1]]));
        let t = (js::min(n - 1., js::floor(p.t * n)) + 0.5) / n;
        let near = road.level_with(t, others.iter().filter(|o| !std::ptr::eq(*o, road)).chain([own]));
        road.yields(road.hand(t, &near), &near)
    };
    let mut outer: Vec<&(Beside, &Road)> = beside.iter().filter(|(p, _)| p.off * hand < 0.).collect();
    js::sort_by(&mut outer, |(p, _), (q, _)| js::abs(p.off) - js::abs(q.off));
    let mut far = 0.;
    for (p, road) in outer {
        let q = js::abs(p.off);
        if q >= far + 2. * TIE + SPARE || !gives_way(p, *road) {
            break;
        }
        far = q;
    }
    Some(if hand > 0. { [-far - TIE, TIE] } else { [-TIE, far + TIE] })
}
/// 두 토막이 침목이 겹칠 만큼 가깝고 나란한가. 이어진 앞뒤 토막은 직각 방향에서 만나지 않으므로 골라도 된다.
fn close(a: Row, b: Row) -> bool {
    // 토막의 곡선이 곧은 줄에서 벗어나는 몫까지 더한다.
    const ROOM: f64 = 2. * TIE + 0.9;
    if a == b || js::abs(a[0] + a[2] - b[0] - b[2]) > 48. || js::abs(a[1] + a[3] - b[1] - b[3]) > 48. {
        return false;
    }
    let (u, v) = ([a[2] - a[0], a[3] - a[1]], [b[2] - b[0], b[3] - b[1]]);
    if js::abs(dot(u, v)) < 0.9 * js::sqrt(dot(u, u) * dot(v, v)) {
        return false;
    }
    let away = |[x, z]: P2, [a, b, u, v]: Row| {
        let d = [u - a, v - b];
        let t = js::max(0., js::min(1., dot([x - a, z - b], d) / js::or(dot(d, d), 1.)));
        let off = [a + d[0] * t - x, b + d[1] * t - z];
        // 빗변은 두 변보다 짧지 않다. `js::hypot`은 반올림해도 그렇다.
        js::abs(off[0]) < ROOM && js::abs(off[1]) < ROOM && js::hypot(&off) < ROOM
    };
    let ends = |r: Row| [[r[0], r[1]], [r[2], r[3]]];
    ends(a).into_iter().any(|p| away(p, b)) || ends(b).into_iter().any(|p| away(p, a))
}
/// `own`의 침목과 이어서 겹칠 수 있는 토막들: 가까운 토막과, 거기서 다시 가까운 토막. 한 바퀴에 옆 선로 하나를 건너므로, 다섯
/// 선로가 이어 겹치는 데서 양 끝이 서로를 보려면 네 바퀴가 든다. 셋이던 때는 긴 침목이 넷째 선로에서 끝나고, 거기에 맡기고
/// 물러난 다섯째 선로에는 침목이 없었다.
pub fn around(own: Row, rows: &[Row]) -> Vec<Row> {
    const ROUNDS: usize = 4;
    let mut out = vec![own];
    // 한 번 든 토막은 다시 들지 않으므로 더 재지 않는다. 남은 토막의 차례는 그대로다.
    let mut left: Vec<&Row> = rows.iter().collect();
    let mut from = 0;
    for _ in 0..ROUNDS {
        let upto = out.len();
        for i in from..upto {
            let here = out[i];
            left.retain(|row| {
                let near = close(here, **row);
                if near && !out.contains(*row) {
                    out.push(**row);
                }
                !near
            });
        }
        from = upto;
    }
    out.remove(0);
    out
}

/// `around`의 토막을 그린 `roads`에서 `own` 자신을 뺀다. `around`는 지도의 토막을 주므로, 자르거나 옮겨 그린 토막은 거기에 제 지도의
/// 토막으로 한 번 더 든다. 제 자신은 물러나지 않는 옆 선로로 보여 긴 침목이 거기서 멈춘다. 남영 북쪽의 하행 본선이 끝나는 z 1874에서
/// 건넘선의 안쪽 두 레일 밑에 침목이 없었다. 셈의 꼬리가 어느 쪽으로 어긋나는지에 달려 어떤 침목만 그랬다.
pub fn apart_from(own: Row, roads: impl Iterator<Item = Road>) -> Vec<Road> {
    roads.filter(|road| road.row != own).collect()
}

/// 선로의 한 자리: 가운데, 나아가는 방향, 받침 높이.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub at: P2,
    pub way: P2,
    pub y: f64,
}
impl Spot {
    /// 옆으로 `q`만큼 떨어진 자리.
    pub fn beside(&self, q: f64) -> P2 {
        [self.at[0] + self.way[1] * q, self.at[1] - self.way[0] * q]
    }
}
/// 측선끼리의 분기기.
#[derive(Debug)]
pub struct Fork {
    /// 갈라지는 선로가 있는 쪽.
    pub side: f64,
    /// 텅레일의 끝, 곧은 선로에서.
    pub toe: Spot,
    /// 크로싱의 옆, 곧은 선로와 갈라지는 선로에서.
    pub crossing: [Spot; 2],
    /// 마디에서 크로싱까지, 곧은 선로와 갈라지는 선로.
    legs: [Leg; 2],
}
/// 분기기의 한 갈래.
#[derive(Debug)]
struct Leg {
    /// 지나는 지도의 점과 마디에서 잰 거리. 첫 점은 마디다.
    points: Vec<(P2, f64)>,
    /// 마디에서 크로싱까지.
    reach: f64,
}
/// 지도의 두 점 사이의 한 자리: 두 점과 첫 점에서 잰 몫.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub ends: [P2; 2],
    pub t: f64,
}
impl Leg {
    fn place(&self, s: f64) -> Option<Place> {
        let span = self.points.windows(2).find(|w| s <= w[1].1)?;
        Some(Place { ends: [span[0].0, span[1].0], t: (s - span[0].1) / (span[1].1 - span[0].1) })
    }
}
impl Fork {
    /// 두 갈래에서 높이가 같아야 하는 자리의 짝: 크로싱과, 거기까지 두 갈래가 저마다 지나는 지도의 점. 갈래의
    /// 높이는 점 사이에서 곧게 변하므로 이 자리들이 같으면 그 사이도 모두 같다.
    pub fn level_places(&self) -> Vec<[Place; 2]> {
        let [main, branch] = &self.legs;
        let mut out: Vec<[Place; 2]> = main.place(main.reach).zip(branch.place(branch.reach)).map(|(p, q)| [p, q]).into_iter().collect();
        let least = js::min(main.reach, branch.reach);
        for (_, s) in main.points.iter().chain(&branch.points).filter(|p| p.1 > 0. && p.1 < least) {
            out.extend(main.place(*s).zip(branch.place(*s)).map(|(p, q)| [p, q]));
        }
        out
    }
}
/// 마디에서 나가는 선로: 토막들과, 저마다 마디에서 가까운 끝.
struct Lane(Vec<(Road, usize)>);
impl Lane {
    fn at(&self, mut s: f64) -> Option<Spot> {
        for (road, near) in &self.0 {
            let long = js::hypot(&[road.row[2] - road.row[0], road.row[3] - road.row[1]]);
            if s <= long {
                let t = if *near == 0 { s / long } else { 1. - s / long };
                let [u, v] = road.curve.way(t);
                let way = if *near == 0 { [u, v] } else { [-u, -v] };
                return Some(Spot { at: road.curve.at(t), way, y: mix(road.rise[0], road.rise[1], t) });
            }
            s -= long;
        }
        None
    }
    fn beside(&self, p: &Spot) -> Option<Beside> {
        self.0.iter().filter_map(|(road, _)| road.beside(p.at, p.way)).min_by(|a, b| js::abs(a.off).total_cmp(&js::abs(b.off)))
    }
    /// 마디에서 `reach`까지의 갈래.
    fn leg(&self, reach: f64) -> Leg {
        let (mut points, mut s) = (vec![], 0.);
        for (Road { row, .. }, near) in &self.0 {
            let ends = [[row[0], row[1]], [row[2], row[3]]];
            if points.is_empty() {
                points.push((ends[*near], 0.));
            }
            s += js::hypot(&less(ends[1], ends[0]));
            points.push((ends[1 - *near], s));
        }
        Leg { points, reach }
    }
    /// `p`의 옆에서 이 선로가 마디에서 떨어진 거리.
    fn along(&self, p: &Spot) -> Option<f64> {
        let mut s = 0.;
        let mut best: Option<(f64, f64)> = None;
        for (road, near) in &self.0 {
            let long = js::hypot(&[road.row[2] - road.row[0], road.row[3] - road.row[1]]);
            if let Some(q) = road.beside(p.at, p.way).filter(|q| best.is_none_or(|b| js::abs(q.off) < b.0)) {
                best = Some((js::abs(q.off), s + long * if *near == 0 { q.t } else { 1. - q.t }));
            }
            s += long;
        }
        best.map(|b| b.1)
    }
}
/// 토막의 `end` 쪽 끝에서 안쪽으로 향하는 방향.
fn out(row: Row, end: usize) -> P2 {
    let d = [row[2 - 2 * end] - row[2 * end], row[3 - 2 * end] - row[2 * end + 1]];
    let long = js::hypot(&d);
    [d[0] / long, d[1] / long]
}
/// 마디에서 만나는 다른 토막들과 그 끝.
fn meeting(yards: &Yards, row: Row, end: usize) -> Vec<(Row, usize)> {
    let node = [row[2 * end], row[2 * end + 1]];
    let others = joined(yards, node[0], node[1]).filter(|r| **r != row);
    others.map(|r| (*r, usize::from([r[0], r[1]] != node))).collect()
}
/// `meeting`에 짧은 다리의 토막을 더한 것. 다리는 지도의 칸에 없어, 분기기 바로 뒤에 다리가 있으면 크로싱까지 따라가지 못했다.
fn going_on(yards: &Yards, row: Row, end: usize) -> Vec<(Row, usize)> {
    // 토막의 가운데는 끝에서 9 m를 넘지 않는다.
    let cells = |q: f64| js::floor((q - 10.) / 250.) as i32..=js::floor((q + 10.) / 250.) as i32;
    let node = tip(row, end);
    let mut out = meeting(yards, row, end);
    for span in cells(node[0]).flat_map(|i| cells(node[1]).flat_map(move |j| spans((i, j)))).filter(|s| s.row != row) {
        out.extend((0..2).filter(|e| tip(span.row, *e) == node).map(|e| (span.row, e)));
    }
    out
}
/// 토막의 `end` 쪽 끝.
fn tip(row: Row, end: usize) -> P2 {
    [row[2 * end], row[2 * end + 1]]
}
/// 두 방향이 한 선로로 곧게 이어지는 정도. 1이면 곧다.
fn through(a: P2, b: P2) -> f64 {
    -dot(a, b)
}
/// 지도의 토막 `row`의 `end` 쪽 끝이 두 갈래로 갈리는 분기기이면 그 자리. `road`는 지도의 토막이 그려진 칸이고, 그리지 않는
/// 칸에서는 없다. 이웃은 지도의 마디로 찾고 자리는 그린 칸에서 재므로, 옮겨 그린 칸에서도 크로싱이 레일 위에 선다.
/// 갈래의 끝에서 물을 때만 나오므로 분기기마다 하나다.
pub fn fork(yards: &Yards, road: &dyn Fn(Row) -> Option<Road>, row: Row, end: usize) -> Option<Fork> {
    let own = out(row, end);
    let mut legs = meeting(yards, row, end);
    if legs.len() != 2 || legs.iter().any(|(r, e)| through(own, out(*r, *e)) < ALONG) {
        return None;
    }
    js::sort_by(&mut legs, |p, q| through(own, out(q.0, q.1)) - through(own, out(p.0, p.1)));
    let stem = tip(road(row)?.row, end);
    // 갈래를 따라 가장 곧은 쪽으로 간다.
    let lane = |(mut row, mut near): (Row, usize)| {
        let (mut roads, mut s, mut at) = (vec![], 0., stem);
        while s < LONGEST {
            // 그린 끝이 앞 칸의 끝에서 떨어진 칸은 이어진 레일이 아니다.
            let meets = |r: &Road| js::hypot(&less(tip(r.row, near), at)) < MEETS;
            let Some(here) = road(row).filter(meets) else { break };
            at = tip(here.row, 1 - near);
            s += js::hypot(&less(tip(here.row, 1), tip(here.row, 0)));
            roads.push((here, near));
            let back = out(row, 1 - near);
            let on = going_on(yards, row, 1 - near).into_iter().map(|(r, e)| (through(back, out(r, e)), r, e));
            let Some((_, next, e)) = on.filter(|p| p.0 > ALONG).max_by(|p, q| p.0.total_cmp(&q.0)) else { break };
            (row, near) = (next, e);
        }
        Lane(roads)
    };
    let (main, branch) = (lane(legs[0]), lane(legs[1]));
    let half = rail_centre(GAUGE);
    let mut toe = None;
    for s in js::through(0.25, LONGEST, 0.25) {
        let p = main.at(s)?;
        let other = branch.beside(&p)?;
        let apart = js::abs(other.off);
        if apart >= TIP && toe.is_none() {
            toe = Some(p);
        }
        if apart >= 2. * half {
            let side = js::sign(other.off);
            let crossing = Spot { at: p.beside(other.off), way: other.way, y: other.y };
            let legs = [main.leg(s), branch.leg(branch.along(&p)?)];
            return Some(Fork { side, toe: toe?, crossing: [p, crossing], legs });
        }
    }
    None
}
/// 지도의 점에서 갈라지는 분기기. 높이를 풀기 전이라 받침의 높이는 모두 0이고, 장면이 숨기는 토막도 센다.
pub fn fork_at(yards: &Yards, [x, z]: P2) -> Option<Fork> {
    let mapped = |row: Row| {
        let ways = [0, 1].map(|end| {
            let others: Vec<P2> = meeting(yards, row, end).into_iter().map(|(r, e)| out(r, e)).collect();
            way_out(out(row, end), &others)
        });
        Some(Road { row, curve: Curve::new([[row[0], row[1]], [row[2], row[3]]], ways), rise: [0.; 2] })
    };
    joined(yards, x, z).find_map(|row| fork(yards, &mapped, *row, usize::from([row[0], row[1]] != [x, z])))
}

/// `shape`는 한 변이 1 m인 상자다. `room`은 전철기의 자리가 비었는지 알려 준다.
pub fn draw_fork(b: &Batch, shape: &Arc<Geometry>, fork: &Fork, room: &dyn Fn(P2) -> bool) {
    let half = rail_centre(GAUGE);
    let Fork { side: s, toe, crossing, .. } = fork;
    // `u`는 나아가는 쪽, `q`는 옆, `level`은 레일 윗면에서의 높이. `turn`은 1 m마다 옆으로 비끼는 몫이다.
    let block = |p: &Spot, key: Mat, [u, q, level]: [f64; 3], size: [f64; 3], turn: f64, color: u32| {
        let long = js::hypot(&[1., turn]);
        let way = [(p.way[0] + p.way[1] * turn) / long, (p.way[1] - p.way[0] * turn) / long];
        let [x, z] = p.beside(q);
        let at = v3(x + p.way[0] * u, p.y + RAIL + level, z + p.way[1] * u);
        let (across, up) = (v3(way[1], 0., -way[0]), v3(0., 1., 0.));
        let pose = *Quaternion::default().set_from_rotation_matrix(*Matrix4::new().make_basis(across, up, v3(way[0], 0., way[1])));
        b.add(shape, key, Matrix4::new().compose(at, pose, v3(size[0], size[1], size[2])), color);
    };
    // 크로싱 밑의 받침판과, 바깥 레일 안쪽의 가드레일.
    for j in -3..=3 {
        block(&crossing[0], Mat::STEEL, [f64::from(j) * 0.625, s * half, -0.146], [0.56, 0.022, 0.176], 0., 0x57463a);
    }
    for (p, side) in [(&crossing[0], -s), (&crossing[1], *s)] {
        let q = side * (half - 0.125);
        // 두 끝은 0.8 m에 걸쳐 레일에서 벌어진다.
        for (u, more, long, turn) in [(0., 0., 4.76, 0.), (2.79, 0.036, 0.84, 0.087), (-2.79, 0.036, 0.84, -0.087)] {
            let q = q - side * more;
            block(p, Mat::GRIME, [u, q, -0.098], [0.08, 0.12, long], -side * turn, 0x694637);
            block(p, Mat::STEEL, [u, q, -0.028], [0.063, 0.02, long], -side * turn, 0xa89987);
        }
    }
    // 전철기는 갈라지지 않는 쪽에 선다. 막혔으면 반대쪽에 서고, 거기도 막혔으면 놓지 않는다.
    let Some(beside) = [-s, *s].into_iter().find(|q| room(toe.beside(q * 2.))) else { return };
    let q = beside * (half + 0.84);
    block(toe, Mat::CEMENT, [0.3, q, -0.254], [0.71, 0.19, 1.38], 0., 0x837e75);
    block(toe, Mat::GRIME, [0.3, q, -0.108], [0.604, 0.18, 1.15], 0., 0x46433c);
    block(toe, Mat::STEEL, [0.3, q, 0.011], [0.61, 0.075, 1.18], 0., 0x787774);
    for u in [0.14, 0.46] {
        block(toe, Mat::STEEL, [u, beside * 0.38, -0.102], [2. * half + 0.83, 0.043, 0.045], 0., 0x6c665f);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::siding_curve::way_out;

    /// 곧은 선로와, 20 m에서 `bend`의 기울기로 갈라지는 선로.
    fn yard(bend: f64) -> Yards {
        let main = (0..6).map(|i| [10. + 15. * f64::from(i), 50., 25. + 15. * f64::from(i), 50.]);
        let off = (0..4).map(|i| {
            let at = |i: i32| [40. + 15. * f64::from(i), 50. + 15. * f64::from(i) * bend];
            let ([x, z], [u, v]) = (at(i), at(i + 1));
            [x, z, u, v]
        });
        Yards::from_iter([((0, 0), main.chain(off).collect::<Vec<_>>().into_boxed_slice())])
    }
    fn road(yards: &Yards, row: Row) -> Option<Road> {
        let ends = [[row[0], row[1]], [row[2], row[3]]];
        let ways = [0, 1].map(|end| {
            let others: Vec<P2> = meeting(yards, row, end).into_iter().map(|(r, e)| out(r, e)).collect();
            way_out(out(row, end), &others)
        });
        Some(Road { row, curve: Curve::new(ends, ways), rise: [3., 3.] })
    }
    /// 분기기마다 하나만 나오고, 크로싱에서는 두 선로의 안쪽 레일이 만난다.
    #[test]
    fn a_fork_is_found_once_from_its_stem() {
        for bend in [0.1, -0.12] {
            let yards = yard(bend);
            let rows = yards[&(0, 0)].clone();
            let mut found = vec![];
            for row in rows.iter() {
                for end in 0..2 {
                    found.extend(fork(&yards, &|r| road(&yards, r), *row, end));
                }
            }
            let [fork] = &found[..] else { panic!("{found:?}") };
            // 앞으로 +x를 보면 z가 줄어드는 쪽이 옆의 +다.
            assert_eq!(fork.side, -js::sign(bend));
            assert!(fork.toe.at[0] > 40. && fork.toe.at[0] < 44., "{fork:?}");
            let [p, q] = fork.crossing;
            let apart = js::abs(p.at[1] - q.at[1]);
            assert!((1.5..1.54).contains(&apart) && js::abs(p.at[0] - q.at[0]) < 1e-6, "{fork:?}");
            assert!((52. ..58.).contains(&p.at[0]), "{fork:?}");
        }
    }
    /// 지도에서 옮겨 그린 칸에서도 분기기는 하나이고 크로싱은 그린 레일 위에 선다. 그린 끝이 떨어진 갈래에는 놓지 않는다.
    #[test]
    fn a_fork_of_moved_sidings_stands_where_they_are_drawn() {
        let yards = yard(0.1);
        let off = |x: f64| 0.4 + 0.005 * x;
        let find = |gap: f64| {
            // `gap`: 분기기 너머의 칸을 줄기에서 더 떼어 놓는 거리.
            let drawn = |[x, z, u, v]: Row| {
                let more = if x >= 40. { gap } else { 0. };
                let row = [x, z + off(x) + more, u, v + off(u) + more];
                Some(Road { row, curve: Curve::new([[row[0], row[1]], [row[2], row[3]]], [out(row, 0), out(row, 1)]), rise: [3.; 2] })
            };
            let rows = yards[&(0, 0)].iter().flat_map(|row| [(*row, 0), (*row, 1)]);
            rows.filter_map(|(row, end)| fork(&yards, &drawn, row, end)).collect::<Vec<_>>()
        };
        let found = find(0.);
        let [fork] = &found[..] else { panic!("{found:?}") };
        let [main, branch] = fork.crossing;
        assert!(js::abs(main.at[1] - 50. - off(main.at[0])) < 1e-6 && (52. ..58.).contains(&main.at[0]), "{fork:?}");
        assert!(js::abs(branch.at[1] - 50. - off(branch.at[0]) - 0.1 * (branch.at[0] - 40.)) < 1e-6, "{fork:?}");
        assert!(find(0.3).is_empty());
    }
    /// 두 갈래가 크로싱 앞에서 짧은 다리로 이어져도 크로싱은 다리 위에 선다. 천안의 북쪽 646 m에 있는 배경의 분기기다.
    #[test]
    fn a_fork_reaches_over_a_short_bridge() {
        let stem = [15039.1, 83219.9, 15035.8, 83236.6];
        let legs = [[15035.8, 83236.6, 15034.6, 83243.4], [15035.8, 83236.6, 15034., 83243.3]];
        let yards = Yards::from_iter([((60, 332), vec![stem, legs[0], legs[1]].into_boxed_slice())]);
        let straight = |row: Row| Some(Road { row, curve: Curve::new([tip(row, 0), tip(row, 1)], [out(row, 0), out(row, 1)]), rise: [3.; 2] });
        let fork = fork(&yards, &straight, stem, 1).expect("크로싱이 없음");
        let [x, z] = fork.crossing[0].at;
        assert!(js::hypot(&[x - 15032.2, z - 83256.3]) < 0.5, "{fork:?}");
    }
    /// 높이를 맞출 자리는 두 갈래에서 마디로부터 같은 거리에 있고, 크로싱은 곧은 갈래의 그 자리와 같다.
    #[test]
    fn the_places_to_level_run_up_to_the_crossing() {
        let yards = yard(0.1);
        assert!(fork_at(&yards, [25., 50.]).is_none());
        let fork = fork_at(&yards, [40., 50.]).unwrap();
        let places = fork.level_places();
        assert!(!places.is_empty());
        for (i, pair) in places.iter().enumerate() {
            let [p, q] = pair.map(|Place { ends: [a, b], t }| [mix(a[0], b[0], t), mix(a[1], b[1], t)]);
            assert!(js::abs(p[0] - q[0]) < 0.3 && p[0] > 40., "{pair:?}");
            if i == 0 {
                assert!(js::abs(p[0] - fork.crossing[0].at[0]) < 0.01, "{pair:?} {fork:?}");
            }
        }
    }
    /// 두 선로의 침목이 겹치는 자리마다 하나만 남고, 그 하나가 두 선로의 레일을 모두 받친다.
    #[test]
    fn one_tie_carries_both_roads() {
        for bend in [0.1, -0.12] {
            let yards = yard(bend);
            let rows = &yards[&(0, 0)];
            let near = |own: Row| around(own, rows).into_iter().filter_map(|r| road(&yards, r)).collect::<Vec<_>>();
            for x in js::through(40.63, 98., 0.71) {
                let mut kept = vec![];
                for row in rows.iter().filter(|r| r[0] < x && r[2] > x) {
                    let own = road(&yards, *row).unwrap();
                    let t = (x - row[0]) / (row[2] - row[0]);
                    kept.extend(tie(&own, t, &near(*row)));
                }
                let apart = (x - 40.) * js::abs(bend);
                let long = kept.iter().map(|[a, z]| z - a).fold(0., js::max);
                if apart < 2.2 {
                    assert!(kept.len() == 1 && long > 2. * TIE + apart - 0.4, "{x} {kept:?}");
                } else if apart > 2.8 {
                    assert!(kept.len() == 2 && js::abs(long - 2. * TIE) < 1e-9, "{x} {kept:?}");
                }
            }
        }
    }
    /// 셋이 나란히 겹치면 가장자리의 선로가 모두를 받친다. 토막의 방향이 섞여 있어도 같다.
    #[test]
    fn a_chain_of_roads_shares_one_tie() {
        let rows = [[10., 50., 28., 50.], [28., 52., 10., 52.], [10., 54., 28., 54.], [10., 58., 28., 58.]];
        let straight = |row: Row| Road { row, curve: Curve::new([[row[0], row[1]], [row[2], row[3]]], [out(row, 0), out(row, 1)]), rise: [3.; 2] };
        let ties = rows.map(|row| {
            let others: Vec<Road> = around(row, &rows).into_iter().map(straight).collect();
            tie(&straight(row), 0.5, &others)
        });
        let kept: Vec<_> = ties[..3].iter().flatten().collect();
        assert!(kept.len() == 1 && js::abs(kept[0][1] - kept[0][0] - 4. - 2. * TIE) < 1e-9, "{ties:?}");
        assert_eq!(ties[3], Some([-TIE, TIE]));
    }
    /// 다섯이 이어 겹쳐도 가장자리의 선로가 다섯을 모두 받친다.
    #[test]
    fn a_chain_of_five_roads_shares_one_tie() {
        let rows = [50., 52., 54., 56., 58.].map(|z| [10., z, 28., z]);
        let straight = |row: Row| Road { row, curve: Curve::new([[row[0], row[1]], [row[2], row[3]]], [out(row, 0), out(row, 1)]), rise: [3.; 2] };
        let ties = rows.map(|row| {
            let others: Vec<Road> = around(row, &rows).into_iter().map(straight).collect();
            tie(&straight(row), 0.5, &others)
        });
        let kept: Vec<_> = ties.iter().flatten().collect();
        assert!(kept.len() == 1 && js::abs(kept[0][1] - kept[0][0] - 8. - 2. * TIE) < 1e-9, "{ties:?}");
    }
    /// 남영 북쪽의 완행 장면에서 배경 선로로 놓이는 경부 본선 둘과 X자 건넘선 두 갈래. 거의 남북으로 뻗은 네 선로가 저마다 다른
    /// 쪽으로 물러나지 않고, 어느 자리에서나 긴 침목 하나가 넷을 모두 받친다.
    #[test]
    fn four_roads_of_a_scissors_do_not_all_give_way() {
        // 하행 본선, 건넘선의 두 갈래, 상행 본선. 토막의 방향은 지도와 같다.
        let rows = [[-603.5, 1852.8, -603.4, 1866.5], [-604.2, 1853.1, -604.8, 1867.2], [-607.2, 1853.3, -606.3, 1867.3], [-607.8, 1854.7, -607.6, 1870.1]];
        let straight = |row: Row| Road { row, curve: Curve::new([[row[0], row[1]], [row[2], row[3]]], [out(row, 0), out(row, 1)]), rise: [3.; 2] };
        for z in js::through(1859., 1866., 0.5) {
            let kept: Vec<_> = rows.iter().filter_map(|row| {
                let others: Vec<Road> = around(*row, &rows).into_iter().map(straight).collect();
                tie(&straight(*row), (z - row[1]) / (row[3] - row[1]), &others)
            }).collect();
            assert!(kept.len() == 1 && kept[0][1] - kept[0][0] > 4. + 2. * TIE, "{z}: {kept:?}");
        }
    }
    /// 그 두 본선이 z 1875에서 잘려도, 잘린 토막이 제 지도의 토막에 막히지 않고 긴 침목 하나가 넷을 모두 받친다.
    #[test]
    fn a_cut_piece_is_not_its_own_neighbour() {
        const END: f64 = 1875.;
        let map = [[-603.4, 1866.5, -603.3, 1883.1], [-604.8, 1867.2, -605.4, 1881.4], [-606.3, 1867.3, -605.4, 1881.4], [-607.6, 1870.1, -607.3, 1885.5]];
        // 본선 둘만 잘린다. 건넘선은 통째로 놓인다.
        let drawn = |row: Row| if row == map[0] || row == map[3] { [row[0], row[1], mix(row[0], row[2], (END - row[1]) / (row[3] - row[1])), END] } else { row };
        let straight = |row: Row| Road { row, curve: Curve::new([[row[0], row[1]], [row[2], row[3]]], [out(row, 0), out(row, 1)]), rise: [3.; 2] };
        for k in 0..=80 {
            let z = 1870.5 + f64::from(k) * 0.05;
            let kept: Vec<_> = map.iter().filter_map(|row| {
                let own = drawn(*row);
                let others = apart_from(own, around(own, &map).into_iter().map(|r| straight(drawn(r))));
                assert_eq!(others.len(), 3, "{z}");
                tie(&straight(own), (z - own[1]) / (own[3] - own[1]), &others)
            }).collect();
            assert!(kept.len() == 1 && kept[0][1] - kept[0][0] > 3.5 + 2. * TIE, "{z}: {kept:?}");
        }
    }
    /// 침목이 겹치지 않을 만큼 떨어진 옆 선로는 제 침목을 놓으므로, 긴 침목이 그리로 뻗지 않는다.
    #[test]
    fn a_long_tie_stops_before_a_road_with_its_own() {
        let rows = [[10., 50., 28., 50.], [10., 52.55, 28., 52.55]];
        let straight = |row: Row| Road { row, curve: Curve::new([[row[0], row[1]], [row[2], row[3]]], [out(row, 0), out(row, 1)]), rise: [3.; 2] };
        for (own, other) in [(rows[0], rows[1]), (rows[1], rows[0])] {
            assert_eq!(tie(&straight(own), 0.5, &[straight(other)]), Some([-TIE, TIE]));
        }
    }
    /// 두 선로가 침목 하나만큼 벌어지는 데서도 온전한 침목이 긴 침목 속에 남지 않는다. 벌어지는 기울기와 자리를 조금씩 바꾸어 본다.
    #[test]
    fn no_whole_tie_is_left_inside_a_long_one() {
        let straight = |row: Row| Road { row, curve: Curve::new([[row[0], row[1]], [row[2], row[3]]], [out(row, 0), out(row, 1)]), rise: [3.; 2] };
        let mut long = 0;
        for k in 0..400 {
            let (start, bend) = (1.6 + f64::from(k % 20) * 0.02, 0.06 + f64::from(k / 20) * 0.004);
            let roads = [[10., 50., 28., 50.], [10.1, 50. + start, 27.5, 50. + start + 17.4 * bend]].map(straight);
            let laid = |i: usize| {
                let (own, other) = (&roads[i], [straight(roads[1 - i].row)]);
                let n = ties(js::hypot(&[own.row[2] - own.row[0], own.row[3] - own.row[1]]));
                let at = move |j: f64| (j + 0.5) / n;
                js::range(0., n).filter_map(|j| Some((own.curve.at(at(j)), tie(own, at(j), &other)?))).collect::<Vec<_>>()
            };
            let (first, second) = (laid(0), laid(1));
            for (p, [a, z]) in first.iter().chain(&second).filter(|(_, [a, z])| z - a > 2. * TIE + 0.01) {
                long += 1;
                // 긴 침목의 반대쪽 선로에 온전한 침목이 0.2 m 안에 남았는가. 옆 자리는 z가 줄어드는 쪽이 +다.
                let others = if js::abs(p[1] - 50.) < 1e-6 { &second } else { &first };
                let inside = others.iter().find(|(q, _)| js::abs(q[0] - p[0]) < 0.2 && (*a..*z).contains(&(p[1] - q[1])));
                assert!(inside.is_none(), "{start:.2} {bend:.3}: {p:?} {inside:?}");
            }
        }
        assert!(long > 1000, "긴 침목 {long}개");
    }
    /// 든 토막을 빼며 모은 것이, 토막마다 모두 다시 잰 것과 차례까지 같다.
    #[test]
    fn rows_already_found_are_not_measured_again() {
        let close = |a: Row, b: Row| {
            const ROOM: f64 = 2. * TIE + 0.9;
            if a == b || js::abs(a[0] + a[2] - b[0] - b[2]) > 48. || js::abs(a[1] + a[3] - b[1] - b[3]) > 48. {
                return false;
            }
            let (u, v) = ([a[2] - a[0], a[3] - a[1]], [b[2] - b[0], b[3] - b[1]]);
            if js::abs(dot(u, v)) < 0.9 * js::sqrt(dot(u, u) * dot(v, v)) {
                return false;
            }
            let away = |[x, z]: P2, [a, b, u, v]: Row| {
                let d = [u - a, v - b];
                let t = js::max(0., js::min(1., dot([x - a, z - b], d) / js::or(dot(d, d), 1.)));
                js::hypot(&[a + d[0] * t - x, b + d[1] * t - z]) < ROOM
            };
            let ends = |r: Row| [[r[0], r[1]], [r[2], r[3]]];
            ends(a).into_iter().any(|p| away(p, b)) || ends(b).into_iter().any(|p| away(p, a))
        };
        let slow = |own: Row, rows: &[Row]| {
            let mut out = vec![own];
            let mut from = 0;
            for _ in 0..4 {
                let upto = out.len();
                for i in from..upto {
                    let here = out[i];
                    for row in rows {
                        if close(here, *row) && !out.contains(row) {
                            out.push(*row);
                        }
                    }
                }
                from = upto;
            }
            out.remove(0);
            out
        };
        let yards = crate::seoul::pack::yards();
        let (mut seen, mut most) = (0, 0);
        for rows in yards.values().filter(|rows| rows.len() > 250) {
            // 같은 토막이 두 번 적혀 있어도 같다.
            let twice: Vec<Row> = rows.iter().chain(rows.iter().step_by(5)).copied().collect();
            for own in rows.iter().step_by(31) {
                let found = around(*own, &twice);
                assert_eq!(found, slow(*own, &twice), "{own:?}");
                (seen, most) = (seen + usize::from(!found.is_empty()), most.max(found.len()));
            }
        }
        assert!(seen > 100 && most > 5, "{seen} {most}");
    }
    /// 높이가 다르거나 엇갈려 건너는 선로와는 침목을 나누지 않는다.
    #[test]
    fn roads_apart_keep_their_own_ties() {
        let straight = |row: Row, y: f64| Road { row, curve: Curve::new([[row[0], row[1]], [row[2], row[3]]], [out(row, 0), out(row, 1)]), rise: [y; 2] };
        let own = straight([10., 50., 28., 50.], 3.);
        for (row, y) in [([10., 51.5, 28., 51.5], 3.4), ([12., 45., 24., 55.], 3.), ([10., 54., 28., 54.], 3.)] {
            assert_eq!(tie(&own, 0.5, &[straight(row, y)]), Some([-TIE, TIE]), "{row:?}");
        }
        assert!(!close(own.row, [10., 54., 28., 54.]) && close(own.row, [10., 52., 28., 52.]));
    }
}
