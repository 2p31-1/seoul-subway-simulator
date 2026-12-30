//! 분기기가 지금 어느 쪽인가. 신호가 아는 열차의 진로에서 나온다. docs/driving-signals.md
//!
//! 텅레일(`scene/points.rs`)과 진로표시기가 같은 값을 읽는다.
use super::*;
use crate::scene::turnout::{Road, Turnout, turnouts};

/// `Turnout`의 두 선로 가운데 하나.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Main,
    Side,
}
/// 주신호기 앞에서 갈라지는 진로. 가는 방향의 왼쪽부터 센다.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Route {
    pub way: usize,
    pub ways: usize,
}
/// 분기기를 옮기는 시간(초). 그동안 신호는 정지다. 추정.
pub const SECONDS: f64 = 5.;
/// 플레이어나 열차에서 이보다 먼 분기기는 세지 않는다. 신호가 열린 만큼은 멀리서도 진로를
/// 잡아야 보이는 신호가 진행에서 정지로 돌아가지 않는다.
const SEEN: f64 = 4000.;

/// `turnouts(c)`의 차례대로 지금 쪽과 그쪽으로 옮기기 시작한 때.
#[derive(Clone, Debug, Default)]
pub(super) struct Points(Vec<Option<(Way, f64)>>);

/// 진로를 가진 열차 하나.
struct Taker {
    front: f64,
    rear: f64,
    /// 신호가 허락한 끝.
    to: f64,
    side: bool,
}

fn span(t: &Turnout) -> [f64; 2] {
    [t.start.min(t.end), t.start.max(t.end)]
}
/// 같은 방향 열차의 선로에 있고 대피선으로 갈라지는 분기기. 나머지는 신호가 모른다.
fn own(t: &Turnout) -> bool {
    t.main == Road::Own && t.branch == Road::Siding
}

impl Signals {
    pub(super) fn turn_points(&mut self, c: &Course) {
        let list = turnouts(c);
        let mut points = std::mem::take(&mut self.points);
        points.0.resize(list.len(), None);
        for (t, now) in list.iter().zip(&mut points.0).filter(|(t, _)| own(t) && (t.start - self.others[ME].at).abs() < SEEN) {
            let Some(way) = self.taken(c, t) else { continue };
            match now {
                Some((w, _)) if *w == way => {}
                // 운행을 시작할 때의 진로는 이미 잡혀 있다.
                None => *now = Some((way, f64::NEG_INFINITY)),
                Some(_) => *now = Some((way, self.clock)),
            }
        }
        self.points = points;
    }
    /// 이 분기기 위에 있거나, 진로를 받아 가장 먼저 닿을 열차의 쪽.
    fn taken(&self, c: &Course, t: &Turnout) -> Option<Way> {
        let [a, z] = span(t);
        let station = c.nearest(t.start).index;
        let rows = (0..self.others.len()).filter(|&r| {
            let o = &self.others[r];
            (r == ME || matches!(o.state, State::Running | State::Standing)) && (o.at - a).abs() < SEEN
        });
        let rows = rows.filter_map(|r| {
            let at = self.others[r].at;
            let (front, to) = (at + self.plan.half, self.free_to(r));
            // 대피선에 서서 남을 먼저 보내는 열차는 진로가 없다. 그 열차에 맞춰 두면
            // 먼저 갈 열차와 서로 기다린다.
            let waits = r != ME && self.others[r].state == State::Standing && self.aside(r) && self.kept(at, to);
            (!waits).then(|| Taker { front, rear: at - self.plan.half, to, side: r != ME && self.sided(r, station) })
        });
        let me = &self.others[ME];
        let left = self.plan.d.get(station).is_some_and(|d| me.at > d + 2.) && me.at + self.plan.half <= a;
        // 옆 선로의 간선열차는 승강장을 먼저 떠난 플레이어를 기다린다. 그 열차에 분기기를 맞추면 서로 기다린다.
        let first = Some(Body { at: me.at, half: self.plan.half }).filter(|_| left && !self.refuged(ME));
        // 경부 본선의 열차는 완행의 대피선을 지나지 않는다.
        let guests = self.guests.iter().filter(|g| !g.mains()).flat_map(|g| g.takers(a, z, first)).map(|(front, rear, to, side)| Taker { front, rear, to, side });
        let all: Vec<Taker> = rows.chain(guests).filter(|x| x.rear < z).collect();
        let on = all.iter().find(|x| x.front > a);
        // 옆 선로의 열차는 승강장을 먼저 떠난 플레이어를 기다린다. 분기기도 그 차례를 따른다.
        if on.is_none() && left {
            return Some(Way::Main);
        }
        // 나란히 선 열차 가운데서는 본선의 열차가 먼저다.
        let next = || all.iter().filter(|x| x.front <= a && x.to > a).max_by(|x, y| x.front.total_cmp(&y.front).then(y.side.cmp(&x.side)));
        Some(if on.or_else(next)?.side { Way::Side } else { Way::Main })
    }
    /// 이 역에서 열차 `r`이 대피선을 쓰는가. 플레이어의 열차는 늘 제 선로로 간다.
    fn sided(&self, r: usize, s: usize) -> bool {
        let plan = &*self.plan;
        if s >= plan.lists.len() {
            return false;
        }
        // 여기서 시작하는 열차는 측선에서 나온다.
        plan.rows[r].first == s && s > 0
            || plan.passed(r, s)
            || plan.refuge[s] && plan.waits(r, s)
            // 서 있는 플레이어를 앞지르는 열차는 옆 선로로 지난다.
            || self.near(self.others[ME].at) == Some(s) && self.aside(ME) && plan.passed(ME, s)
    }
    /// 분기기가 어느 쪽인가. 신호가 모르는 분기기이거나 아직 아무도 지나지 않았으면 없음.
    pub fn points(&self, c: &Course, t: &Turnout) -> Option<Way> {
        let i = turnouts(c).iter().position(|x| x == t)?;
        self.points.0.get(i).copied().flatten().map(|p| p.0)
    }
    /// 두 자리 사이에서 다른 쪽을 가리키거나 아직 옮기는 중인 첫 분기기. 플레이어의 열차가 묻는다.
    pub(super) fn turning(&self, c: &Course, from: f64, to: f64) -> Option<f64> {
        let list = turnouts(c).iter().zip(&self.points.0).map(|(t, p)| (t, span(t)[0], p));
        // 열린 마지막 신호기 너머의 분기기도 그 신호기가 지킨다.
        let to = self.plan.heads.iter().map(|h| h.d).find(|d| *d > to).unwrap_or(to);
        let list = list.filter(|(t, a, _)| own(t) && *a > from && *a < to.min(from + SEEN));
        let moving = list.filter(|(.., p)| p.is_some_and(|(way, since)| way == Way::Side || self.clock - since < SECONDS));
        moving.map(|x| x.1).min_by(f64::total_cmp)
    }
    /// 플레이어가 갈 진로. `post`는 주신호기의 자리다. 신호가 정지이거나 제 열차의 신호기가 아니면 없음.
    pub fn route(&self, c: &Course, post: f64) -> Option<Route> {
        if self.own_at(post)? == 0. {
            return None;
        }
        let next = self.plan.heads.iter().map(|h| h.post).find(|p| *p > post + 1.).unwrap_or(c.length);
        let leaves = turnouts(c).iter().filter(|t| t.main == Road::Own && t.end > t.start && t.start > post && t.start < next);
        // `Course::place`에서 음수가 왼쪽이다.
        let sides: Vec<f64> = leaves.map(|t| t.branch.at(c, t.end) * c.layout_sign(t.end)).collect();
        Some(Route { way: sides.iter().filter(|x| **x < 0.).count(), ways: sides.len() + 1 })
    }
}
