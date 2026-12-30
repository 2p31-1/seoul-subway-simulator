//! 배치의 옆 좌표를 땅 위의 옆 거리로 옮긴다.
//!
//! 역 모형은 승강장을 따라 선로의 간격이 한결같다고 보고 그린다. 실제 선로는 저마다의 중심선을 달리므로
//! (seoul/map/centre.rs) 승강장 옆에서도 간격이 1 m 넘게 바뀐다. 모형을 거리마다 다시 짓는 대신, 배치의 좌표를 땅에
//! 놓을 때 선로마다 제 중심선으로 옮긴다. 선로와 그 옆의 승강장 끝은 모양 그대로 옮겨 가고, 섬의 가운데만 늘거나 준다.
//! 선로, 승강장, 문, 바닥, 열차가 모두 `Frame`으로 놓이므로 서로 어긋나지 않는다.
use crate::js;
use crate::lines::{mix, smoothstep};

/// 한 단면에서 옮길 수 있는 선로의 수.
pub const ROADS: usize = 9;
/// 선로에서 이 안에 있는 것은 모양 그대로 옮긴다. 승강장 끝, 안전선, 안전문이 들어간다.
const HOLD: f64 = 2.6;
/// 두 선로가 가까우면 사이의 이만큼까지만.
const SHARE: f64 = 0.3;
/// 두 선로가 더 가까워도 레일은 제 선로와 함께 옮긴다. 레일의 바깥 면까지의 거리와, 선로가 한 선로로 모이는 곳에서 둘 사이의 몫이다.
const RAILS: [f64; 2] = [0.82, 0.45];
/// 원점이 선로에서 이 안에 있으면 그 선로를 달리는 것이다.
const ON: f64 = 0.05;
/// 바깥 선로 너머로 함께 옮기는 폭과, 그 뒤로 옮기지 않게 되는 거리.
const BEYOND: [f64; 2] = [12., 30.];
/// 두 선로가 이보다 가까우면 함께 옮기고, 이만큼 떨어지면 따로 옮긴다.
const TOGETHER: [f64; 2] = [0.5, 2.5];
/// 두 선로의 사이를 배치의 이만큼보다 좁히지 않는다.
const LEAST: f64 = 0.4;

/// 안쪽 선로에서 배치로 `apart`, 땅에서 `there` 떨어진 선로를 제자리로 옮기는 몫. 나머지는 안쪽 선로와 함께 옮긴다.
pub fn own_share(apart: f64, there: f64) -> f64 {
    // 땅에서 더 벌어져 있으면 배치의 두 배까지는 그만큼 떨어진 것으로 본다.
    smoothstep(TOGETHER[0], TOGETHER[1], js::max(apart, js::min(2. * apart, there)))
}

/// 한 단면의 옮김. 좌우는 레일의 오른쪽이 +인 좌표이고, `axis`와 `turn`은 이 자리의 원점과 앞쪽이 단면의
/// 어디에서 어느 쪽을 보는가이다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Warp {
    roads: u8,
    /// 높이가 다른 선로가 비껴 지나는 단면(`crossing`)인가.
    crosses: bool,
    turn: f64,
    axis: f64,
    /// 배치에서 선로의 자리. 작은 값부터.
    at: [f32; ROADS],
    /// 그 선로를 옮기는 거리.
    by: [f32; ROADS],
}
impl Default for Warp {
    fn default() -> Self {
        Self { roads: 0, crosses: false, turn: 1., axis: 0., at: [0.; ROADS], by: [0.; ROADS] }
    }
}
impl Warp {
    /// 선로마다 `[배치의 자리, 땅 위의 자리]`. 첫째가 이 선형 자신의 선로다. 한 선로로 모이는 곳에서는 바깥 선로가 안쪽
    /// 선로와 함께 옮겨지고, 땅에서 두 선로의 순서가 뒤집히지는 않는다. 배치에서 겹친 선로는 먼저 적은 것이 안쪽이다.
    pub fn new(roads: &mut [[f64; 2]]) -> Self {
        Self::laid(roads, LEAST)
    }
    /// 높이가 다른 선로가 위아래로 비껴 지나는 곳. 땅에서는 두 선로가 얼마든지 가까워지므로 사이의 하한을 두지 않는다.
    pub fn crossing(roads: &mut [[f64; 2]]) -> Self {
        Self { crosses: true, ..Self::laid(roads, 0.) }
    }
    fn laid(roads: &mut [[f64; 2]], least: f64) -> Self {
        let Some(&own) = roads.first() else { return Self::default() };
        assert!(roads.len() <= ROADS, "too many roads in one section");
        roads[1..].sort_by(|a, b| (a[0] - own[0]).abs().total_cmp(&(b[0] - own[0]).abs()));
        // 왼쪽은 먼 것부터, 오른쪽은 가까운 것부터 놓인다.
        let left = roads.iter().filter(|r| r[0] < own[0]).count();
        let side = |r: &[f64; 2]| u8::from(r[0] >= own[0]);
        roads.sort_by(|a, b| side(a).cmp(&side(b)));
        roads[..left].reverse();
        let k = left;
        let beside = |[at, to]: [f64; 2], [near, there]: [f64; 2], side: f64| {
            let apart = (at - near) * side;
            let by = mix(there - near, to - at, own_share(apart, (to - there) * side));
            [at, there + side * js::max((at + by - there) * side, least * apart)]
        };
        for i in k + 1..roads.len() {
            roads[i] = beside(roads[i], roads[i - 1], 1.);
        }
        for i in (0..k).rev() {
            roads[i] = beside(roads[i], roads[i + 1], -1.);
        }
        let mut out = Self { roads: roads.len() as u8, ..Self::default() };
        for (i, [at, to]) in roads.iter().enumerate() {
            (out.at[i], out.by[i]) = (*at as f32, (to - at) as f32);
        }
        out
    }
    /// 옮기는 것이 있는가.
    pub fn moves(&self) -> bool {
        self.by[..self.roads as usize].iter().any(|by| by.abs() > 1e-4)
    }
    /// 선로가 더 많은 단면 `more`에 맞춰, 여기에 없는 선로를 그 자리의 옮김 그대로 더한다. 짝은 배치의 자리가 가장 가깝게
    /// 짓는다. 차례가 어긋나면 None이다.
    fn filled(&self, more: &Self) -> Option<Self> {
        let (n, m) = (self.roads as usize, more.roads as usize);
        // cost[i][j]: 앞의 선로 i개를 저쪽의 앞 j개에 짝지은 가장 작은 어긋남.
        let mut cost = [[f32::INFINITY; ROADS + 1]; ROADS + 1];
        cost[0] = [0.; ROADS + 1];
        for i in 1..=n {
            for j in i..=m {
                cost[i][j] = cost[i][j - 1].min(cost[i - 1][j - 1] + (self.at[i - 1] - more.at[j - 1]).abs());
            }
        }
        let (mut out, mut i) = (Self { roads: more.roads, ..*self }, n);
        for j in (0..m).rev() {
            if i > 0 && cost[i][j + 1] < cost[i][j] {
                i -= 1;
                (out.at[j], out.by[j]) = (self.at[i], self.by[i]);
            } else {
                let at = f64::from(more.at[j]);
                (out.at[j], out.by[j]) = (more.at[j], if n == 0 { 0. } else { (self.read(at) - at) as f32 });
            }
        }
        out.at[..m].windows(2).all(|w| w[0] <= w[1]).then_some(out)
    }
    /// 두 단면의 사이. 선로가 새로 나오는 칸에서도 나머지 선로는 이어서 옮긴다.
    pub fn between(&self, next: &Self, f: f64) -> Self {
        if self.turn != next.turn {
            return if f < 0.5 { *self } else { *next };
        }
        if self.roads != next.roads {
            let both = if self.roads < next.roads { self.filled(next).map(|a| (a, *next)) } else { next.filled(self).map(|b| (*self, b)) };
            return both.map_or(if f < 0.5 { *self } else { *next }, |(a, b)| a.between(&b, f));
        }
        let part = |a: &[f32; ROADS], b: &[f32; ROADS]| std::array::from_fn(|i| mix(f64::from(a[i]), f64::from(b[i]), f) as f32);
        Self { axis: mix(self.axis, next.axis, f), at: part(&self.at, &next.at), by: part(&self.by, &next.by), ..*self }
    }
    /// 원점을 오른쪽으로 `x`만큼(배치의 좌표) 옮긴다.
    pub fn aside(self, x: f64) -> Self {
        Self { axis: self.axis + self.turn * x, ..self }
    }
    /// 반대쪽을 본다.
    pub fn back(self) -> Self {
        Self { turn: -self.turn, ..self }
    }
    /// 옮기는 거리에 `w`를 곱한다.
    pub fn eased(mut self, w: f64) -> Self {
        for by in &mut self.by {
            *by = (f64::from(*by) * w) as f32;
        }
        self
    }
    /// 꺾은선의 점 `[배치, 땅]`을 차례로 준다.
    fn points(&self) -> impl Iterator<Item = [f64; 2]> + '_ {
        let n = self.roads as usize;
        let road = move |i: usize| [f64::from(self.at[i]), f64::from(self.by[i])];
        // 이웃한 두 선로가 저마다 함께 옮기는 폭: 왼쪽 선로의 오른편과 오른쪽 선로의 왼편.
        let hold = move |i: usize| {
            let apart = f64::from(self.at[i + 1] - self.at[i]);
            let share = js::max(js::min(HOLD, SHARE * apart), js::min(RAILS[0], RAILS[1] * apart));
            let [p, q] = [self.by[i], self.by[i + 1]];
            // 급행이 제자리에 있는 완행 밑으로 들어오면 두 몫이 땅에서 겹치고, 완행의 레일까지 급행을 따라간다. 구일에서는 거기 놓인
            // 체결구가 레일에서 0.15 m 벗어났다. 높이가 다르므로 레일을 나눌 것이 없다. 완행의 레일까지를 먼저 떼어 준다.
            if !self.crosses || apart < RAILS[0] || (p == 0.) == (q == 0.) {
                return [share; 2];
            }
            let kept = js::max(share, RAILS[0]);
            let rest = js::min(share, apart - kept);
            if p == 0. { [kept, rest] } else { [rest, kept] }
        };
        (0..2 * n + 2).map(move |k| match k {
            0 => [road(0)[0] - BEYOND[1]; 2],
            k if k == 2 * n + 1 => [road(n - 1)[0] + BEYOND[1]; 2],
            k => {
                let i = (k - 1) / 2;
                let [at, by] = road(i);
                let x = match k % 2 {
                    1 if i == 0 => at - BEYOND[0],
                    1 => at - hold(i - 1)[1],
                    _ if i + 1 == n => at + BEYOND[0],
                    _ => at + hold(i)[0],
                };
                [x, x + by]
            }
        })
    }
    /// 배치의 자리 `v`가 땅에서 놓이는 자리.
    fn read(&self, v: f64) -> f64 {
        let mut last: Option<[f64; 2]> = None;
        for p in self.points() {
            if v <= p[0] {
                let Some(q) = last else { return v };
                let run = p[0] - q[0];
                return if run > 1e-9 { mix(q[1], p[1], (v - q[0]) / run) } else { p[1] };
            }
            last = Some(p);
        }
        v
    }
    /// 원점이 선로 위에 있는가.
    fn on_road(&self) -> bool {
        self.at[..self.roads as usize].iter().any(|at| js::abs(f64::from(*at) - self.axis) < ON)
    }
    /// 배치의 오른쪽 거리 `x`가 땅 위에서 이 원점의 오른쪽 몇 m인가.
    pub fn onto(&self, x: f64) -> f64 {
        // 완행 밑으로 들어온 급행의 몫은 완행의 레일까지를 떼어 주고 나면(`points`) 제 레일에 못 미친다. 구일의 급행 장면에서는 거기 놓인
        // 체결구가 레일에서 0.48 m 벗어났다. 달리는 선로의 레일은 언제나 제자리다.
        if self.roads == 0 || self.crosses && js::abs(x) <= RAILS[0] && self.on_road() {
            return x;
        }
        self.turn * (self.read(self.axis + self.turn * x) - self.read(self.axis))
    }
    /// 땅의 자리 `v`를 배치의 자리로. 두 선로가 위아래로 겹친 곳에서는 답이 여럿이라, 제 선로에 가장 가까운 것을 쓴다.
    fn unfold(&self, v: f64) -> f64 {
        let roads = &self.at[..self.roads as usize];
        let away = |x: f64| roads.iter().map(|at| (x - f64::from(*at)).abs()).fold(f64::INFINITY, js::min);
        let (mut best, mut last) = (None::<f64>, None::<[f64; 2]>);
        for p in self.points() {
            if let Some(q) = last.filter(|q| q[1] < p[1] && q[1] <= v && v <= p[1]) {
                let x = mix(q[0], p[0], (v - q[1]) / (p[1] - q[1]));
                if best.is_none_or(|y| away(x) < away(y) - 1e-9) {
                    best = Some(x);
                }
            }
            last = Some(p);
        }
        best.unwrap_or(v)
    }
    /// `onto`의 반대. 땅에서 잰 거리를 배치의 좌표로 되돌린다.
    pub fn flat(&self, x: f64) -> f64 {
        // 옆 선로가 제 레일 위까지 다가와 답이 여럿이어도, 제 레일은 제 선로의 것이다.
        if self.roads == 0 || js::abs(x) <= RAILS[0] && js::abs(self.onto(x) - x) < 1e-6 {
            return x;
        }
        self.turn * (self.unfold(self.read(self.axis) + self.turn * x) - self.axis)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hall() -> Warp {
        Warp::new(&mut [[0., 0.], [9.5, 10.3], [13.5, 14.4], [23., 22.1]])
    }
    #[test]
    fn a_road_and_the_edge_beside_it_move_together() {
        let w = hall();
        for (at, by) in [(0., 0.), (9.5, 0.8), (13.5, 0.9), (23., -0.9)] {
            for off in [-1., 0., 1.] {
                assert!((w.onto(at + off) - at - off - by).abs() < 1e-5, "{at} {off}: {}", w.onto(at + off));
            }
        }
        // 승강장 끝은 섬 쪽으로 1.7 m에 있다.
        assert!((w.onto(1.7) - 1.7).abs() < 1e-5 && (w.onto(9.5 - 1.7) - 8.6).abs() < 1e-5);
        assert!((w.onto(80.) - 80.).abs() < 1e-9 && (w.onto(-60.) + 60.).abs() < 1e-9);
    }
    #[test]
    fn going_there_and_back_ends_at_the_same_place() {
        for w in [hall(), hall().aside(13.5), hall().aside(23.).back(), hall().back().aside(4.)] {
            let mut last = f64::NEG_INFINITY;
            for x in js::through(-50., 50., 0.37) {
                let y = w.onto(x);
                assert!(y > last, "{x}: {y}");
                assert!((w.flat(y) - x).abs() < 1e-5, "{x}: {}", w.flat(y));
                last = y;
            }
        }
    }
    /// 구일의 승강장 끝에서 급행 하행은 고가의 완행 밑으로 1 m까지 다가간다.
    #[test]
    fn a_road_under_another_keeps_to_its_own_line() {
        let roads = [[0., 0.], [5.1, 1.03], [15.6, 11.5], [20.4, 16.]];
        let w = Warp::crossing(&mut roads.clone());
        for [at, to] in roads {
            assert!((w.onto(at) - to).abs() < 1e-5 && (w.flat(to) - at).abs() < 1e-5, "{at}: {} {}", w.onto(at), w.flat(to));
            for rail in [-0.75, 0.75] {
                assert!((w.onto(at + rail) - to - rail).abs() < 1e-5, "{at} {rail}");
            }
        }
        assert!((Warp::new(&mut roads.clone()).onto(5.1) - LEAST * 5.1).abs() < 1e-5);
    }
    /// 구일의 승강장 끝에서 급행의 배치는 표본 한 칸(2 m)에 1.05 m에서 5.1 m로 바뀐다. 그 칸의 어디에서도 완행의 레일과
    /// 체결구는 제자리다.
    #[test]
    fn the_upper_road_keeps_its_rails_while_the_lower_one_moves_away() {
        for side in [1., -1.] {
            let section = |roads: [[f64; 2]; 4]| Warp::crossing(&mut roads.map(|r| r.map(|x| x * side)));
            let a = section([[0., 0.], [1.054, 1.054], [11.546, 11.546], [20.382, 16.127]]);
            let b = section([[0., 0.], [5.098, 1.223], [15.598, 11.75], [20.398, 16.306]]);
            for f in js::through(0., 1., 0.0125) {
                let w = a.between(&b, f);
                for rail in [-0.784, -0.751, -0.717, 0.717, 0.751, 0.784] {
                    assert!((w.onto(rail) - rail).abs() < 1e-6, "{side} {f} {rail}: {}", w.onto(rail));
                }
            }
            // 침목이 놓이는 자리에서는 급행의 가운데도 제 선로에 있다.
            let w = a.between(&b, 0.125);
            let at = [1.054, 5.098].map(|x| x * side);
            let to = [1.054, 1.223].map(|x| x * side);
            assert!((w.onto(mix(at[0], at[1], 0.125)) - mix(to[0], to[1], 0.125)).abs() < 1e-5);
        }
    }
    /// 같은 칸을 급행을 타고 지날 때에도 급행의 레일과 체결구는 제자리이고, 완행은 제 선로에 보인다.
    #[test]
    fn the_lower_road_keeps_its_rails_when_the_train_runs_on_it() {
        for side in [1., -1.] {
            let section = |roads: [[f64; 2]; 4], own: f64| Warp::crossing(&mut roads.map(|r| r.map(|x| x * side))).aside(own * side);
            let a = section([[0., 0.], [1.054, 1.054], [11.546, 11.546], [20.382, 16.127]], 1.054);
            let b = section([[0., 0.], [5.098, 1.223], [15.598, 11.75], [20.398, 16.306]], 5.098);
            for f in js::through(0., 1., 0.0125) {
                let w = a.between(&b, f);
                for rail in [-0.784, -0.751, -0.717, 0.717, 0.751, 0.784] {
                    for w in [w, w.back()] {
                        assert!((w.onto(rail) - rail).abs() < 1e-6 && (w.flat(rail) - rail).abs() < 1e-6, "{side} {f} {rail}: {}", w.onto(rail));
                    }
                }
                let [at, to] = [mix(1.054, 5.098, f), mix(1.054, 1.223, f)].map(|x| -x * side);
                assert!((w.onto(at) - to).abs() < 1e-5, "{side} {f}: {} {to}", w.onto(at));
            }
        }
    }
    /// 지도의 분기기가 배치보다 앞에 있어 대피선이 배치보다 가까이 와도, 제 선로의 두 레일은 제자리에 있다.
    #[test]
    fn a_loop_that_joins_early_does_not_push_the_rails() {
        for [at, to] in [[-2.4, -1.4], [-2.8, -1.5], [-1.9, -1.6], [4.15, 0.3]] {
            let w = Warp::crossing(&mut [[0., 0.], [at, to]]);
            for rail in [-0.784, -0.717, 0.717, 0.784] {
                assert!((w.onto(rail) - rail).abs() < 1e-6 && (w.flat(rail) - rail).abs() < 1e-6, "{at} {rail}: {} {}", w.onto(rail), w.flat(rail));
            }
        }
    }
    #[test]
    fn a_road_that_joins_another_moves_without_a_step() {
        let mut last: Option<f64> = None;
        for apart in js::through(0., 4., 0.05) {
            let w = Warp::new(&mut [[0., 0.], [-apart, -apart - 0.9], [4., 5.]]);
            assert!(w.onto(0.) == 0. && (w.onto(4.) - 5.).abs() < 1e-5);
            let at = w.onto(-apart);
            assert!(last.is_none_or(|q| at < q && q - at < 0.12), "{apart}: {last:?} {at}");
            last = Some(at);
        }
    }
    /// 옆에 선로가 새로 나오는 칸에서도 원래 있던 선로는 반 칸에서 뛰지 않는다.
    #[test]
    fn a_new_road_does_not_make_the_others_step() {
        let few = Warp::new(&mut [[0., 0.], [13.4, 14.1], [64.3, 64.6]]);
        let more = Warp::new(&mut [[0., 0.], [13.4, 14.3], [30., 30.], [38., 38.1], [64.3, 64.7]]);
        for (a, b) in [(few, more), (more, few)] {
            for (x, from, to) in [(13.4, a.onto(13.4), b.onto(13.4)), (64.3, a.onto(64.3), b.onto(64.3)), (0., 0., 0.)] {
                for f in js::through(0., 1., 0.1) {
                    let at = a.between(&b, f).onto(x);
                    assert!((at - mix(from, to, f)).abs() < 1e-4, "{x} {f}: {at}");
                }
            }
        }
        let none = Warp::default();
        assert!((none.between(&few, 0.5).onto(13.4) - 13.75).abs() < 1e-4);
    }
    #[test]
    fn a_train_on_the_other_road_sees_the_same_ground() {
        let (own, other) = (hall(), hall().aside(23.).back());
        let gap = own.onto(23.);
        for x in js::through(-5., 28., 0.9) {
            assert!((gap - other.onto(23. - x) - own.onto(x)).abs() < 1e-5, "{x}");
        }
    }
}
