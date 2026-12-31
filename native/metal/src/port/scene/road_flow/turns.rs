//! 길에서 길로 옮겨 가는 차와, 다른 길의 차에 부딪치지 않게 하는 셈.
use super::{Driver, FLUSH, Path, Watch};
use crate::geom::{Vector3, v3};
use crate::js;
use crate::material::KeyMap;
use std::collections::{HashMap, HashSet};

/// 카메라에서 이 안쪽에서는 차를 지우거나 새로 내지 않는다. 거리의 조각은 적어도 500 m까지 있다.
pub(super) const SIGHT: f64 = 500.;
/// 도는 차의 반지름: 오른쪽, 왼쪽(어림).
const RADIUS: [f64; 2] = [6., 9.];
/// 굽은 길에서 차가 도는 가장 큰 빠르기(rad/s)와, 아무리 굽어도 이보다는 느려지지 않는 빠르기(m/s). 어림이다.
/// 6 m로 우회전하는 차가 0.76 rad/s로 돈다.
const YAW: f64 = 1.;
const CRAWL: f64 = 0.4;
/// 끝에서 옮겨 드는 자리가 이만큼 안이면 같은 틈을 두고 다투는 길이다(m, 어림).
const NEARBY: f64 = 12.;
/// 앞의 길이 막혀 이만큼 서 있으면 서로 기다리는 것으로 보고, 잠시 다른 차를 보지 않고 빠져나간다.
const PATIENCE: f64 = 20.;
const RELEASE: f64 = -6.;
/// 움직이거나 비켜 가려는 차가 곧 지나갈 자리로 치는 가장 짧은 거리(m, 어림).
const AHEAD: f64 = 8.;
/// 서로 앞을 막은 두 차 가운데 먼저 난 차와 나중에 난 차가 참는 시간, 그 뒤 상대를 보지 않고 빠져나가는 시간(초, 어림).
pub(super) const LOCKED: [f64; 2] = [1., 3.];
pub(super) const SLIP: f64 = 6.;
/// 막은 차가 이만큼 나아가면 이 차에 닿을 때 서로 막은 것으로 본다(m, 어림).
const NUDGE: f64 = 2.;
/// 마주 오는 차가 이보다 느리면 그 차를 기다리지 않는다(m/s, 어림). 선 차와 서로 기다리지 않게 한다.
const ONCOMING: f64 = 1.;
/// 거울을 접은 만큼. 나란한 차로의 두 버스가 서로를 막지 않는다.
const MIRROR: f64 = 0.15;

fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
/// 양이면 `b`가 `a`의 오른쪽을 본다. 지도는 동쪽이 +X, 남쪽이 +Z다.
fn cross(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
/// 길 위의 자리와 가는 방향.
#[derive(Clone, Copy, Debug)]
pub(super) struct Spot {
    pub at: Vector3,
    pub dir: [f64; 2],
}
/// 다른 길로 옮겨 가는 굽은 길. 새 길의 `to - arc`에서 들어서 `to`에서 차로에 오른다. 그동안의 거리는 굽은 길의 길이다.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Bend {
    pub p: [[f64; 2]; 4],
    pub y: [f64; 2],
    pub to: f64,
    pub arc: f64,
    pub speed: f64,
    /// 나란한 차로로 옮긴다. 거리의 기준이 새 길과 같다.
    pub along: bool,
    /// 열두 토막으로 나눈 데까지의 길이. 굽은 길 위에서도 빠르기대로 가게 한다.
    pub lengths: [f64; 13],
}
impl Bend {
    fn new(p: Spot, q: Spot, to: f64, speed: f64) -> Self {
        let (a, b) = ([p.at.x, p.at.z], [q.at.x, q.at.z]);
        let gap = [b[0] - a[0], b[1] - a[1]];
        let (cos, sin, far) = (dot(p.dir, q.dir), cross(p.dir, q.dir), js::hypot(&gap));
        let hands = if cos < -0.8 {
            // 돌아 나간다. 차로 사이가 좁으면 길 끝 너머로 조금 부푼다.
            [js::max(js::abs(cross(p.dir, gap)) * 0.67, 6.); 2]
        } else {
            // 두 차로가 만나는 점까지의 거리.
            let (t, u) = if cos < 0.8 { (cross(gap, q.dir) / sin, cross(p.dir, gap) / sin) } else { (0., 0.) };
            if t > 0.5 && u > 0.5 { [t * 0.55, u * 0.55] } else { [far * 0.4; 2] }
        };
        let c = [a[0] + p.dir[0] * hands[0], a[1] + p.dir[1] * hands[0]];
        let d = [b[0] - q.dir[0] * hands[1], b[1] - q.dir[1] * hands[1]];
        let mut out = Self { p: [a, c, d, b], y: [p.at.y, q.at.y], to, arc: 1., speed, along: cos > 0.8, lengths: [0.; 13] };
        let mut length = 0.;
        let mut last = a;
        for i in 1..=12 {
            let next = out.point(i as f64 / 12.);
            length += js::hypot(&[next[0] - last[0], next[1] - last[1]]);
            last = next;
            out.lengths[i] = length;
        }
        out.arc = js::max(length, 1.);
        out
    }
    fn point(&self, k: f64) -> [f64; 2] {
        let (j, [a, b, c, d]) = (1. - k, self.p);
        let w = [j * j * j, 3. * j * j * k, 3. * j * k * k, k * k * k];
        [0, 1].map(|i| a[i] * w[0] + b[i] * w[1] + c[i] * w[2] + d[i] * w[3])
    }
    /// 이 자리에서 낼 빠르기. 좁은 두 차로 사이에서 돌아 나가면 굽이가 1 m보다 작아, 한 빠르기로 돌던 때에는 초에
    /// 5 rad를 돌았다. 굽이에 맞춰 미리 줄인다.
    pub fn pace(&self, s: f64) -> f64 {
        let ahead = (0..9).map(|i| i as f64 * 0.5).take_while(|d| !self.along && s + d < self.to);
        ahead.fold(self.speed, |out, d| {
            let (a, b) = (self.spot(s + d - 0.25).dir, self.spot(s + d + 0.25).dir);
            let bent = js::abs(js::atan2(cross(a, b), dot(a, b))) / 0.5;
            let v = js::max(CRAWL, YAW / js::max(bent, 1e-6));
            js::min(out, js::sqrt(v * v + 4.4 * d))
        })
    }
    pub fn from(&self) -> f64 {
        self.to - self.arc
    }
    pub fn spot(&self, s: f64) -> Spot {
        let gone = js::max(0., js::min(self.arc, s - self.from()));
        let i = self.lengths[1..12].partition_point(|l| *l < gone);
        let piece = self.lengths[i + 1] - self.lengths[i];
        let part = if piece > 1e-9 { js::max(0., js::min(1., (gone - self.lengths[i]) / piece)) } else { 0. };
        let k = (i as f64 + part) / 12.;
        let (j, [a, b, c, d]) = (1. - k, self.p);
        let v = [0, 1].map(|i| j * j * (b[i] - a[i]) + 2. * j * k * (c[i] - b[i]) + k * k * (d[i] - c[i]));
        let n = js::max(js::hypot(&v), 1e-6);
        let [x, z] = self.point(k);
        Spot { at: v3(x, self.y[0] + (self.y[1] - self.y[0]) * k, z), dir: [v[0] / n, v[1] / n] }
    }
    pub fn pitch(&self) -> f64 {
        -js::atan2(self.y[1] - self.y[0], self.arc)
    }
}
/// 한 길의 `at`에서 다른 길의 `to`로 옮겨 갈 수 있는 자리.
#[derive(Clone, Copy, Debug)]
pub(super) struct Turn {
    pub at: f64,
    pub path: usize,
    pub to: f64,
    pub arc: f64,
    pub speed: f64,
    /// 길의 끝이라 모두 옮겨 간다. 아니면 몇 대만 돈다.
    pub end: bool,
    /// 가로지르는 길로 돌 때 두 차로가 만나는 점에서 물러난 거리. 나란한 길이면 없다.
    pub radius: Option<f64>,
    /// 길의 끝에서 같은 쪽으로 가는 옆 차로에 합친다.
    pub side: bool,
}
impl Turn {
    /// 자리를 기다리는 곳. 긴 차는 들어갈 차로에 앞을 내밀지 않게 물러선다.
    pub fn waits(&self, half: f64) -> f64 {
        self.at - self.radius.map_or(0., |_| js::max(0., half - 2.7))
    }
    /// 나란한 차로로 합칠 자리를 이미 지났으면 지난 만큼 앞에서 합친다.
    pub fn shifted(&self, d: &Driver) -> Self {
        let past = if self.end && self.radius.is_none() { js::max(0., d.s - self.at) } else { 0. };
        Self { to: self.to + past, ..*self }
    }
    pub fn takes(&self, d: &Driver, live: bool) -> bool {
        if self.end { live } else { (d.name.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 40).wrapping_add(self.path as u64 * 7) % 4 == 0 }
    }
}

impl Path {
    /// 이 거리의 자리. 길의 밖이면 가까운 끝이다.
    pub(super) fn spot(&self, s: f64) -> Spot {
        let i = self.links.partition_point(|l| l.start <= s).max(1) - 1;
        let link = &self.links[i];
        let lane = &link.lane;
        let t = js::max(0., js::min(1. + super::OVER / lane.length, (s - link.start) / lane.length));
        let mut at = super::super::road_traffic::lane_position(lane, if lane.sign > 0. { t } else { 1. - t });
        let [x, z] = self.aside(s);
        (at.x, at.z) = (at.x + x, at.z + z);
        Spot { at, dir: [lane.dx * lane.sign, lane.dz * lane.sign] }
    }
    pub(super) fn place(&self, d: &Driver, s: f64) -> Spot {
        if let Some(b) = d.bend.filter(|b| s < b.to) {
            return b.spot(s);
        }
        let (mut spot, [x, z]) = (self.spot(s), d.drift(s));
        (spot.at.x, spot.at.z) = (spot.at.x + x, spot.at.z + z);
        spot
    }
    /// 철길 건널목이 이 구간에 걸리는가.
    fn on_rails(&self, a: f64, b: f64) -> bool {
        self.gates.iter().any(|g| matches!(g.watch, Watch::Rail(_)) && g.stop < b && g.clear > a)
    }
    /// 이 구간에 건널목의 정지선이 있는가.
    fn crosses(&self, a: f64, b: f64) -> bool {
        self.gates.iter().any(|g| matches!(g.watch, Watch::Rail(_)) && g.stop >= a && g.stop < b)
    }
    /// 이 길의 끝에 닿은 차가 `to`로 합칠 수 있는 자리에 있는가. 그사이 건널목의 정지선을 넘었거나 새 길이 거기서
    /// 끝나면 합치지 않는다.
    pub(super) fn fits(&self, turn: &Turn, d: &Driver, to: &Path) -> bool {
        let there = turn.shifted(d);
        let from = there.to - there.arc;
        !turn.end
            || d.s <= turn.at + 0.05
            || there.to < to.end - 2. && !self.crosses(turn.at, d.s + d.half - 0.05) && !to.crosses(from - (d.s - turn.at), from + d.half - 0.05)
    }
    /// 옆 차로에 합치는 끝.
    pub(super) fn merge(&self) -> Option<&Turn> {
        self.turns.iter().find(|t| t.end && t.side)
    }
    /// 막다른 길의 끝이 카메라에서 가까운가. 거기에는 새 차를 들이지 않는다.
    pub(super) fn closed_off(&self, eye: Option<[f64; 2]>) -> bool {
        self.dead && eye.is_some_and(|e| {
            let at = self.spot(self.end).at;
            js::hypot(&[at.x - e[0], at.z - e[1]]) < SIGHT + FLUSH
        })
    }
    /// 이 구간에 걸리는 첫 건널목의 정지선. 없으면 무한대다.
    fn barred(&self, a: f64, b: f64) -> f64 {
        self.gates.iter().filter(|g| matches!(g.watch, Watch::Rail(_)) && g.stop < b && g.clear > a).map(|g| g.stop).fold(f64::INFINITY, js::min)
    }
    /// 이 길의 `turn`으로 들어설 자리가 비었는가.
    pub(super) fn room(&self, turn: &Turn, half: f64) -> bool {
        let from = turn.to - turn.arc;
        // 정지선에 선 차는 굽은 길의 시작이 아니라 두 차로가 만나는 자리 앞에만 있으면 된다.
        let still = turn.radius.map_or(from - 1., |r| turn.to - r - 1.7);
        self.drivers.iter().all(|d| {
            let front = d.s + d.half;
            let behind = if d.v < 0.1 { front <= still } else { front + d.v * d.v / 6.6 + 1. <= from };
            behind || d.s - d.half >= from + half + super::GAP
        })
    }
    /// 이 차가 교차로 안에 있는가.
    pub(super) fn boxed(&self, d: &Driver) -> bool {
        self.gates.iter().any(|g| g.junction.is_some() && g.stop < d.s + d.half - 0.5 && d.s - d.half < g.clear)
    }
    /// 이 차와 돌 자리 사이에 교차로의 정지선이 남았는가.
    pub(super) fn outside(&self, turn: &Turn, d: &Driver) -> bool {
        self.gates.iter().any(|g| g.junction.is_some() && g.stop >= d.s + d.half - 0.01 && g.stop < turn.at)
    }
    /// 돌아 든 차가 교차로를 다 비울 자리가 이 길에 있는가. 오를 자리만 보던 때에는 다음 신호의 줄 뒤에서 교차로 안에
    /// 서서 가로지르는 길을 막았다(4호선 옆 x 630, z 7320).
    pub(super) fn drains(&self, turn: &Turn, half: f64) -> bool {
        let inside = self.gates.iter().filter(|g| g.junction.is_some() && g.stop < turn.to && turn.to < g.clear);
        let need = inside.map(|g| g.clear).fold(f64::NEG_INFINITY, js::max) + 2. * half + 2.;
        let last = self.drivers.iter().take_while(|d| d.s > turn.to - turn.arc).last();
        need == f64::NEG_INFINITY || last.is_none_or(|d| (d.s - d.half >= need || d.v >= 3.) && d.rear >= need)
    }
    /// 이 자리를 `d`보다 오래 기다린 차가 이 길의 정지선에 없는가. 있으면 틈은 그 차의 것이다.
    pub(super) fn yields(&self, turn: &Turn, d: &Driver) -> bool {
        let waited = js::max(js::max(d.idle, d.starved), 1.);
        !self.drivers.iter().any(|o| o.need.is_finite() && o.starved > waited && o.s < turn.to && o.need > turn.to - turn.arc - d.half)
    }
    /// 맨 앞의 차가 자리를 기다리며 틈을 청할 돌기. 교차로 안에 선 차와, 나란히 합치거나 되돌아 드는 차다.
    pub(super) fn asking(&self, d: &Driver) -> Option<&Turn> {
        self.turns.iter().find(|t| t.end).filter(|t| t.radius.is_none() || self.boxed(d))
    }
    /// 차가 `from`에서 굽은 길에 들어선다.
    pub(super) fn bend(&self, from: Spot, turn: &Turn) -> Bend {
        Bend::new(from, self.spot(turn.to), turn.to, turn.speed)
    }
}

/// `i`의 끝에서 옮겨 갈 자리를 두고 더 오래 틈을 청한 길이 없는가. 없을 때만 들어간다. 세 차로가 한 자리에 합치는 곳에서
/// 늘 같은 차로가 밀렸다(4호선 옆 x 476, z 7635).
pub(super) fn first(paths: &[Path], i: usize) -> bool {
    let end = |p: &Path| p.turns.iter().find(|t| t.end).map(|t| (t.path, t.to - t.arc));
    let mine = paths[i].asks;
    let Some((to, at)) = end(&paths[i]) else { return true };
    !paths.iter().enumerate().any(|(j, p)| {
        let ahead = p.asks > super::SOON && (p.asks > mine || p.asks == mine && j < i);
        ahead && j != i && end(p).is_some_and(|(path, from)| path == to && js::abs(from - at) < NEARBY)
    })
}
/// 길의 끝에서 이어 갈 수 있는 자리 하나. 값이 작을수록 먼저 고른다.
struct Way {
    cost: f64,
    turn: Turn,
    /// 돌아 나간다.
    back: bool,
}
/// 끝까지 간 차가 갈 데가 없는 길을 가려, 길마다 끝에서 옮겨 갈 자리를 고른다. 자리가 없으면 참을 함께 준다.
/// 이어 갈 길이 다시 막다른 길이면 차가 거기에 갇히므로 그 길로는 보내지 않는다.
fn ends(paths: &[Path], ways: &[Vec<Way>], limits: &[(bool, f64)], spare: &[super::Lane]) -> Vec<(Option<Turn>, bool)> {
    const TILE: f64 = 250.;
    let cell = |x: f64, z: f64| ((x / TILE).floor() as i32, (z / TILE).floor() as i32);
    // 버린 조각에서 잠시 남겨 둔 토막은 그 조각이 있다는 뜻이 아니다.
    let own = |l: &&super::Link| !spare.iter().any(|s| std::sync::Arc::ptr_eq(s, &l.lane));
    let tiles: HashSet<(i32, i32)> = paths.iter().flat_map(|p| &p.links).filter(own).map(|l| cell(l.lane.x + l.lane.dx * l.lane.length * 0.5, l.lane.z + l.lane.dz * l.lane.length * 0.5)).collect();
    // 받아 둔 조각의 가장자리에서 끊긴 길은 막다른 길이 아니다. 그 너머를 아직 모른다.
    let inner = |p: &Path| {
        let Spot { at, dir } = p.spot(p.end);
        [1., 12., 24.].iter().all(|k| tiles.contains(&cell(at.x + dir[0] * k, at.z + dir[1] * k)))
    };
    let inner: Vec<bool> = paths.iter().map(inner).collect();
    let mut dead = vec![false; paths.len()];
    let choose = |i: usize, dead: &[bool]| ways[i].iter().find(|w| !dead[w.turn.path]).map(|w| (w.turn, w.back));
    let mut pick: Vec<Option<(Turn, bool)>> = vec![None; paths.len()];
    loop {
        let mut more = false;
        for i in 0..paths.len() {
            if dead[i] {
                continue;
            }
            pick[i] = choose(i, &dead);
            if pick[i].is_none() && inner[i] {
                (dead[i], more) = (true, true);
            }
        }
        if !more {
            break;
        }
    }
    // 끝이 막혔거나 돌아 나가야 하는 차로의 차는 그 앞에서, 나갈 데가 있는 옆 차로에 합친다.
    let last = |p: &Path| p.links[p.links.len() - 1].lane.clone();
    let key = |l: &super::TrafficLane, by: f64| (l.salt.to_bits(), (l.lane + by) as i32, l.sign > 0., js::round(l.offset * 10.) as i64);
    let beside: HashMap<_, usize> = paths.iter().enumerate().map(|(i, p)| (key(&last(p), 0.), i)).collect();
    let mut order: Vec<usize> = (0..paths.len()).collect();
    order.sort_by(|a, b| last(&paths[*b]).lane.total_cmp(&last(&paths[*a]).lane));
    for (by, blind) in [(1., false), (-1., true)] {
        for &i in &order {
            let path = &paths[i];
            if limits[i].0 || !(dead[i] || !blind && pick[i].is_some_and(|p| p.1)) {
                continue;
            }
            let Some(&j) = beside.get(&key(&last(path), by)) else { continue };
            let Some((next, _)) = pick[j].filter(|_| !dead[j] && !limits[j].0 && limits[j].1 >= limits[i].1) else { continue };
            let other = &paths[j];
            let (tail, end) = (path.spot(path.end), other.spot(other.end));
            let gap = [tail.at.x - end.at.x, tail.at.z - end.at.z];
            let reach = js::max(14., js::abs(cross(end.dir, gap)) * 5.);
            let foot = other.end + dot(end.dir, gap);
            let back = js::max(0., foot + reach - (next.at - 6.));
            let (at, to) = (path.end - back, foot - back + reach);
            // 교차로 안이나 건널목 위에서 자리를 기다리지 않는다.
            let boxed = path.gates.iter().any(|g| g.junction.is_some() && g.stop < at + 3. && g.clear > at - 9.);
            if at < path.start + 12. || to - reach < other.start || boxed || path.on_rails(at - 9., at + 1.) {
                continue;
            }
            let (p, q) = (path.spot(at), other.spot(to));
            let bend = Bend::new(p, q, to, path.speed);
            if !bend.along || js::hypot(&[q.at.x - p.at.x, q.at.z - p.at.z]) > 40. || js::abs(q.at.y - p.at.y) > 1.5 || other.on_rails(to - bend.arc, to + 9.) {
                continue;
            }
            dead[i] = false;
            pick[i] = Some((Turn { at, path: j, to, arc: bend.arc, speed: path.speed, end: true, radius: None, side: true }, false));
        }
        order.reverse();
    }
    // 다시 열린 차로로 이어지는 길.
    for _ in 0..3 {
        for i in 0..paths.len() {
            if dead[i] && let Some(way) = choose(i, &dead) {
                (pick[i], dead[i]) = (Some(way), false);
            }
        }
    }
    pick.into_iter().zip(dead).map(|(p, dead)| (p.map(|p| p.0).filter(|_| !dead), dead)).collect()
}

/// 길의 끝마다 이어 갈 길을, 길의 첫머리마다 들어올 길을 찾는다. 끝에서 갈 데가 없는 길이면 참을 함께 준다.
/// `spare`는 버린 조각에서 남겨 둔 토막이다.
pub(super) fn turns(paths: &[Path], spare: &[super::Lane]) -> Vec<(Vec<Turn>, bool)> {
    const BIN: f64 = 64.;
    let cell = |x: f64, z: f64| ((x / BIN).floor() as i32, (z / BIN).floor() as i32);
    let mut bins: KeyMap<(i32, i32), Vec<(u32, u32)>> = KeyMap::default();
    for (i, path) in paths.iter().enumerate() {
        for (k, link) in path.links.iter().enumerate() {
            let l = &link.lane;
            let steps = (l.length / BIN).ceil().max(1.) as usize;
            let mut last = None;
            for n in 0..=steps {
                let d = l.length * n as f64 / steps as f64;
                let at = cell(l.x + l.dx * d, l.z + l.dz * d);
                if last != Some(at) {
                    bins.entry(at).or_default().push((i as u32, k as u32));
                    last = Some(at);
                }
            }
        }
    }
    let near = |p: Vector3| {
        let (u, v) = cell(p.x, p.z);
        let mut out: Vec<(u32, u32)> = (u - 1..=u + 1).flat_map(|a| (v - 1..=v + 1).map(move |b| (a, b))).flat_map(|c| bins.get(&c).into_iter().flatten().copied()).collect();
        out.sort_unstable();
        out.dedup();
        out
    };
    let mut ways: Vec<Vec<Way>> = Vec::with_capacity(paths.len());
    // 첫머리마다 들어올 길과 그 자리.
    let mut entries: Vec<(usize, usize, Turn)> = vec![];
    // 길마다 버스전용차로인지와 가장 낮은 통과 높이.
    let limits: Vec<(bool, f64)> = paths.iter().map(|p| (p.reserved(), p.links.iter().map(|l| l.lane.height).fold(f64::INFINITY, js::min))).collect();
    for (i, path) in paths.iter().enumerate() {
        let (first, last) = (&path.links[0].lane, &path.links[path.links.len() - 1].lane);
        let (tail, head) = (path.spot(path.end), path.spot(path.start));
        let mut found: Vec<Way> = vec![];
        for (j, k) in near(tail.at) {
            let (other, link) = (&paths[j as usize], &paths[j as usize].links[k as usize]);
            let lane = &link.lane;
            // 버스만 다니는 차로와 낮은 굴로는 돌아 들어가지 않는다.
            if j as usize == i || limits[j as usize].0 || limits[j as usize].1 < limits[i].1 {
                continue;
            }
            let q = other.spot(link.start + 1e-6);
            let gap = [q.at.x - tail.at.x, q.at.z - tail.at.z];
            let (cos, sin) = (dot(tail.dir, q.dir), cross(tail.dir, q.dir));
            // 이 토막에서 끝점의 옆자리.
            let (foot, aside) = (-dot(gap, q.dir), js::abs(cross(q.dir, gap)));
            let opening = if k == 0 { 12. } else { 0. };
            let on = |u: f64| u >= -opening && u <= lane.length;
            let mut radius = None;
            let (at, to, speed, cost) = if cos > 0.8 {
                // 이음이 꺾이면 바깥쪽 옆자리는 앞 토막의 끝을 지나고 이 토막의 시작에는 못 미친다. 거기서 끝나는 차로가 곧게 이어
                // 갈 길을 두고 돌아 나가려고 줄을 섰다(경원선 옆 서빙고로 x 1089, z 5081).
                let crack = if k == 0 { 0. } else { aside * 0.6 };
                if !(on(foot) || foot < 0. && foot >= -crack) || aside > 8.5 {
                    continue;
                }
                (path.end, link.start + foot + js::max(14., aside * 5.), path.speed, aside)
            } else if cos < -0.8 {
                if !on(foot) || !(1.5..16.).contains(&aside) || lane.freeway || last.freeway {
                    continue;
                }
                (path.end, link.start + foot + 1., 3., 60. + aside)
            } else {
                // 자동차 전용 도로의 끝에서 보통 길로는 나간다.
                if lane.freeway {
                    continue;
                }
                let (t, u) = (cross(gap, q.dir) / sin, cross(gap, tail.dir) / sin);
                let left = usize::from(sin < 0.);
                let r = RADIUS[left];
                if !on(u) || !(-25. ..30.).contains(&t) {
                    continue;
                }
                radius = Some(r);
                (path.end + js::min(0., t - r), link.start + u + r, 4.5 + left as f64, 10. + js::abs(t) + 8. * left as f64)
            };
            // 길이 건널목에서 끝나면 두 길의 정지선 앞으로 물러난 자리에서 옆 차로에 합친다.
            let abeam = link.start + foot;
            let near = js::max(0., at + 1.5 - path.barred(at - 9., at + 1.));
            // 이 길이 건널목을 지나자마자 끝나면 `abeam`은 이미 옆 길의 건널목 뒤이므로, 물러난 자리부터 본다.
            let back = if cos > 0.8 { js::max(near, to + 9.5 - other.barred(abeam - near - 1., to + 9.)) } else { 0. };
            let (mut tail, mut cost) = (tail, cost);
            if back > 0. {
                if at - back < path.start + 1. || abeam - back < other.start {
                    continue;
                }
                // 거기서도 나란한가.
                tail = path.spot(at - back);
                let q = other.spot(abeam - back);
                if dot(tail.dir, q.dir) < 0.8 || js::hypot(&[q.at.x - tail.at.x, q.at.z - tail.at.z]) > 9. {
                    continue;
                }
                cost += 20.;
            }
            let (at, to) = (at - back, js::max(to - back, other.start + 0.1));
            let short = if other.end - to < 40. { 50. } else { 0. };
            if at < path.start + 1. || to > other.end - 2. {
                continue;
            }
            let q = other.spot(to);
            if js::abs(q.at.y - tail.at.y) > 1.5 {
                continue;
            }
            let arc = Bend::new(path.spot(at), q, to, speed).arc;
            // 건널목 위에서 자리를 기다리지 않는다.
            if arc > 70. || path.on_rails(at - 9., at + 1.) || other.on_rails(to - arc, to + 9.) {
                continue;
            }
            found.push(Way { cost: cost + short, turn: Turn { at, path: j as usize, to, arc, speed, end: true, radius, side: cos > 0.8 }, back: cos < -0.8 });
        }
        found.sort_by(|a, b| a.cost.total_cmp(&b.cost));
        ways.push(found);
        // 첫머리로 들어올 길. 둘까지만 고른다.
        if limits[i].0 {
            continue;
        }
        let mut feeds: Vec<(f64, usize, Turn)> = vec![];
        for (j, k) in near(head.at) {
            let (other, link) = (&paths[j as usize], &paths[j as usize].links[k as usize]);
            let lane = &link.lane;
            if j as usize == i || limits[j as usize].0 || limits[i].1 < limits[j as usize].1 {
                continue;
            }
            let p = other.spot(link.start + 1e-6);
            let gap = [head.at.x - p.at.x, head.at.z - p.at.z];
            let (cos, sin) = (dot(p.dir, head.dir), cross(p.dir, head.dir));
            let mut radius = None;
            let (at, to, speed, cost) = if cos > 0.8 {
                let (foot, aside) = (dot(gap, p.dir), js::abs(cross(p.dir, gap)));
                if !(0. ..=lane.length).contains(&foot) || aside > 8.5 {
                    continue;
                }
                (link.start + foot, path.start + js::max(14., aside * 5.), path.speed, aside)
            } else if js::abs(cos) <= 0.8 {
                if lane.freeway || first.freeway {
                    continue;
                }
                // 만나는 점까지 이 토막에서 `u`, 첫머리에서 `x`.
                let (u, x) = (cross(gap, head.dir) / sin, cross(gap, p.dir) / sin);
                let left = usize::from(sin < 0.);
                let r = RADIUS[left];
                if !(0. ..=lane.length).contains(&u) || !(-25. ..12.).contains(&x) {
                    continue;
                }
                radius = (x + r > 0.1).then_some(r);
                (link.start + u - r, path.start + js::max(x + r, 0.1), 4.5 + left as f64, 10. + js::abs(x) + 8. * left as f64)
            } else {
                continue;
            };
            if at < other.start + 1. || to > path.end - 2. {
                continue;
            }
            let (p, q) = (other.spot(at), path.spot(to));
            if js::abs(p.at.y - q.at.y) > 1.5 {
                continue;
            }
            let arc = Bend::new(p, q, to, speed).arc;
            if arc > 70. || other.on_rails(at - 9., at + 1.) || path.on_rails(to - arc, to + 9.) {
                continue;
            }
            feeds.push((cost, j as usize, Turn { at, path: i, to, arc, speed, end: false, radius, side: false }));
        }
        feeds.sort_by(|a, b| a.0.total_cmp(&b.0));
        entries.extend(feeds.into_iter().take(2).map(|(_, j, turn)| (i, j, turn)));
    }
    let mut out: Vec<(Vec<Turn>, bool)> = ends(paths, &ways, &limits, spare).into_iter().map(|(turn, dead)| (turn.into_iter().collect(), dead)).collect();
    for (i, j, turn) in entries {
        // 막다른 길로는 돌아 들지 않는다.
        if !out[i].1 {
            out[j].0.push(turn);
        }
    }
    for (list, _) in &mut out {
        list.sort_by(|a, b| a.at.total_cmp(&b.at));
    }
    out
}

/// 길 위에 선 차 하나의 자리.
#[derive(Clone, Copy)]
pub(super) struct Body {
    at: Vector3,
    dir: [f64; 2],
    w: f64,
    l: f64,
    v: f64,
    /// 길의 차례와 도로. 길 위의 차가 아니면 길이 없다.
    path: Option<u32>,
    salt: f64,
    bends: bool,
    name: u64,
    /// 곧 닿을 자리와, 그리로 가고 있거나 가려고 기다리는가.
    tip: [f64; 2],
    going: bool,
    next: Option<u32>,
}
impl Body {
    pub fn still(at: Vector3, yaw: f64) -> Self {
        let (w, l) = super::super::props::road_cars::street::spec(super::RoadVehicle::Blue).claim();
        Self { at, dir: [js::sin(yaw), js::cos(yaw)], w, l, v: 0., path: None, salt: f64::NAN, bends: false, name: 0, tip: [at.x, at.z], going: false, next: None }
    }
    pub fn of(path: &Path, i: usize, d: &Driver) -> Self {
        use super::super::props::road_cars::street::{delivery_spec, spec};
        let (w, l) = if d.bike { delivery_spec().claim() } else { spec(d.kind).claim() };
        let Spot { at, dir } = path.place(d, d.s);
        let tip = path.place(d, d.s + js::max(AHEAD, d.v * d.v / 6.6 + 3.)).at;
        Self { at, dir, w: w - MIRROR, l, v: d.v, path: Some(i as u32), salt: path.links[0].lane.salt, bends: d.bend.is_some_and(|b| d.s < b.to), name: d.name, tip: [tip.x, tip.z], going: d.v > 0.3 || d.wait > 0., next: None }
    }
    /// 이 차가 곧 지나갈 자리를 감싼 네모.
    fn way(&self) -> Body {
        let gap = [self.tip[0] - self.at.x, self.tip[1] - self.at.z];
        let far = js::hypot(&gap);
        let dir = if far > 0.5 { gap.map(|v| v / far) } else { self.dir };
        Body { at: v3(self.at.x + gap[0] / 2., self.at.y, self.at.z + gap[1] / 2.), dir, l: self.l + far / 2., ..*self }
    }
    /// 가는 방향으로 `s`만큼 나아간 자리.
    fn along(&self, dir: [f64; 2], s: f64) -> Body {
        Body { at: v3(self.at.x + dir[0] * s, self.at.y, self.at.z + dir[1] * s), dir, ..*self }
    }
    /// 이 차의 방향에서 본 `o`: 앞으로의 거리, 옆으로의 거리, `o`가 차지하는 반길이와 반너비.
    fn view(&self, o: &Body) -> [f64; 4] {
        let gap = [o.at.x - self.at.x, o.at.z - self.at.z];
        let (c, s) = (js::abs(dot(self.dir, o.dir)), js::abs(cross(self.dir, o.dir)));
        [dot(gap, self.dir), js::abs(cross(self.dir, gap)), o.l * c + o.w * s, o.w * c + o.l * s]
    }
    fn meets(&self, o: &Body) -> bool {
        let inside = |a: &Body, b: &Body| {
            let [along, aside, l, w] = a.view(b);
            js::abs(along) < a.l + l && aside < a.w + w
        };
        inside(self, o) && inside(o, self)
    }
    /// 다리의 위아래가 아닌 같은 높이에서 겹쳤는가.
    pub fn covers(&self, o: &Body) -> bool {
        js::abs(o.at.y - self.at.y) < 3. && self.meets(o)
    }
}
/// 카메라 둘레의 차들. 걸음마다 새로 적고, 차가 옮겨 가면 자리만 고친다.
#[derive(Default)]
pub(super) struct Field {
    bins: KeyMap<(i32, i32), u32>,
    list: Vec<Body>,
    /// 길마다 첫 차의 자리.
    first: Vec<u32>,
    /// 서 있는 구급차들의 자리.
    still: std::ops::Range<usize>,
}
impl Field {
    const BIN: f64 = 24.;
    fn cell(p: Vector3) -> (i32, i32) {
        ((p.x / Self::BIN).floor() as i32, (p.z / Self::BIN).floor() as i32)
    }
    fn add(&mut self, mut body: Body) {
        body.next = self.bins.insert(Self::cell(body.at), self.list.len() as u32);
        self.list.push(body);
    }
    pub fn fill(&mut self, paths: &[Path], still: &[Body]) {
        self.bins.clear();
        self.list.clear();
        self.first.clear();
        for (i, path) in paths.iter().enumerate() {
            self.first.push(self.list.len() as u32);
            path.drivers.iter().for_each(|d| self.add(Body::of(path, i, d)));
        }
        self.still = self.list.len()..self.list.len() + still.len();
        still.iter().for_each(|b| self.add(*b));
    }
    fn around(&self, p: Vector3) -> impl Iterator<Item = &Body> {
        let (i, j) = Self::cell(p);
        (i - 1..=i + 1).flat_map(move |u| (j - 1..=j + 1).map(move |v| (u, v))).flat_map(move |c| {
            let mut at = self.bins.get(&c).copied();
            std::iter::from_fn(move || {
                let b = &self.list[at? as usize];
                at = b.next;
                Some(b)
            })
        })
    }
    /// 새로 놓은 차가 이미 있는 차와 겹치지 않으면 자리를 준다.
    pub fn settle(&mut self, path: &Path, i: usize, d: &Driver) -> bool {
        let body = Body::of(path, i, d);
        let free = !self.around(body.at).any(|o| body.covers(o));
        if free {
            self.add(body);
        }
        free
    }
    /// 차 `k`가 옮겨 간 자리.
    pub fn place(&mut self, path: &Path, i: usize, k: usize, d: &Driver) {
        let body = &mut self.list[self.first[i] as usize + k];
        *body = Body { next: body.next, ..Body::of(path, i, d) };
    }
    pub fn at(&self, i: usize, k: usize) -> Vector3 {
        self.list[self.first[i] as usize + k].at
    }
    /// 길 `i`의 차가 `bend`를 지나는 동안 가로지르는 차가 지금의 빠르기로 와도 부딪치지 않는가. 들어설 길의 차는
    /// `Path::room`이 본다. `facing`이면 마주 달려오는 차만 본다.
    pub fn swept(&self, path: &Path, i: usize, d: &Driver, to: usize, bend: &Bend, facing: bool) -> bool {
        const STEPS: u32 = 6;
        let me = Body::of(path, i, d);
        let piece = bend.arc / f64::from(STEPS);
        // 되돌아 드는 차는 굽이에서 느려져, 폭 6.5 m 길이면 3.4초가 아니라 5초쯤 걸린다.
        let back = dot(bend.spot(bend.from()).dir, bend.spot(bend.to).dir) < -0.8;
        let mut time = 0.;
        let spots: [(Spot, f64); STEPS as usize] = std::array::from_fn(|k| {
            let from = bend.from() + piece * k as f64;
            time += if back { [0.25f64, 0.75].iter().map(|h| piece * 0.5 / bend.pace(from + piece * h)).sum::<f64>() } else { piece / bend.speed };
            (bend.spot(from + piece), time)
        });
        let (u, v) = Self::cell(me.at);
        (u - 3..=u + 3).flat_map(|a| (v - 3..=v + 3).map(move |b| (a, b))).all(|c| {
            let mut next = self.bins.get(&c).copied();
            while let Some(n) = next {
                let o = &self.list[n as usize];
                next = o.next;
                if o.path.is_none_or(|p| p as usize == i || p as usize == to) {
                    continue;
                }
                let hit = spots.iter().any(|(spot, time)| {
                    if facing && (o.v < ONCOMING || dot(spot.dir, o.dir) > -0.7) {
                        return false;
                    }
                    let mut there = *o;
                    (there.at.x, there.at.z) = (o.at.x + o.dir[0] * o.v * time, o.at.z + o.dir[1] * o.v * time);
                    Body { at: spot.at, dir: spot.dir, ..me }.covers(&there)
                });
                if hit {
                    return false;
                }
            }
            true
        })
    }
    /// `look` 안에서 서 있는 구급차에 닿기까지 갈 수 있는 거리. 굽은 길에서도 멀리서부터 줄이도록 갈 길을 따라가 본다.
    pub fn parked(&self, path: &Path, i: usize, k: usize, d: &Driver, look: f64) -> f64 {
        let mut limit = f64::INFINITY;
        if self.still.is_empty() {
            return limit;
        }
        let me = &self.list[self.first[i] as usize + k];
        for o in &self.list[self.still.clone()] {
            // 이미 겹쳤으면 빠져나간다.
            if js::hypot(&[o.at.x - me.at.x, o.at.z - me.at.z]) > look + me.l + o.l + 3. || me.covers(o) {
                continue;
            }
            let mut s = 0.5;
            while s < js::min(look, limit + 1.) {
                let Spot { at, dir } = path.place(d, d.s + s);
                if (Body { at, dir, ..*me }).covers(o) {
                    limit = js::max(0., s - 1.);
                    break;
                }
                s += 0.5;
            }
        }
        limit
    }
    /// 가로지르거나 마주 합치는 차 `o`에게 먼저 가게 하고 설 때까지 갈 수 있는 거리. 이 차가 먼저면 없다.
    ///
    /// 전에는 앞이 막힌 뒤에야 서서, 두 차가 서로의 앞에 코를 들이민 채 맞물렸다(영등포역 앞의 그림). 지나갈 자리에 이미 든 차가,
    /// 아니면 거기에 빨리 닿는 차가 먼저다.
    fn gives_way(path: &Path, me: &Body, d: &Driver, look: f64, o: &Body) -> Option<f64> {
        let (mine, theirs) = (me.way(), o.way());
        if me.meets(&theirs) || !mine.meets(&theirs) {
            return None;
        }
        let first = |far: f64, hit: &dyn Fn(f64) -> bool| (0..).map(|n| f64::from(n) + 0.5).take_while(|s| *s < far).find(|s| hit(*s));
        let near = first(js::max(AHEAD, look), &|s| {
            let Spot { at, dir } = path.place(d, d.s + s);
            Body { at, dir, ..*me }.meets(&theirs)
        })?;
        // 못 멈추면 그대로 간다.
        if d.v * d.v / 7.6 > near {
            return None;
        }
        let ahead = !o.meets(&mine) && {
            let far = first(js::max(AHEAD, o.v * o.v / 6.6 + 3.), &|s| o.along(theirs.dir, s).meets(&mine));
            // 막 움직이려는 차는 달려오는 차 앞으로 나서지 않는다.
            far.is_none_or(|far| !(me.v < 0.3 && o.v > 2.) && (near / js::max(me.v, 2.), me.name) < (far / js::max(o.v, 2.), o.name))
        };
        (!ahead).then(|| js::max(0., near - 1.))
    }
    /// 다른 길의 차에 닿기까지 갈 수 있는 거리와, 이 차와 서로 앞을 막고 선 차.
    pub fn clear(&self, path: &Path, i: usize, k: usize, d: &Driver) -> (f64, Option<u64>) {
        let me = &self.list[self.first[i] as usize + k];
        let look = d.v * d.v / 6.6 + 3.;
        let mut limit = f64::INFINITY;
        // 앞을 막은 차.
        let mut by: Option<&Body> = None;
        for o in self.around(me.at) {
            if o.path.is_none() || o.path == me.path || js::abs(o.at.y - me.at.y) > 3. || d.past.is_some_and(|p| p.0 == o.name) {
                continue;
            }
            let cos = dot(me.dir, o.dir);
            // 한 도로의 나란한 차로.
            if o.salt == me.salt && cos > 0.9 && !o.bends && !me.bends {
                continue;
            }
            let [along, aside, l, w] = me.view(o);
            let reach = along - me.l - l;
            if along < 0. || reach > look {
                // 뒤의 차가 비킨다.
                continue;
            }
            if me.meets(o) {
                // 이미 겹쳤으면 뒤의 차가 서고, 서로 앞에 있으면 나중에 온 차가 선다.
                let facing = o.view(me)[0] > 0.;
                if !facing || me.name > o.name {
                    limit = 0.;
                }
                continue;
            }
            // 가는 차의 뒤에서는 그 차가 설 자리까지 갈 수 있다.
            let run = if cos > 0.7 { o.v * o.v / 6.6 * cos } else { 0. };
            let touch = |s: f64| {
                let Spot { at, dir } = path.place(d, d.s + s);
                Body { at, dir, ..*me }.meets(o)
            };
            let mut far = f64::INFINITY;
            if me.bends {
                let mut s = 0.5;
                while s < look {
                    if touch(s) {
                        far = js::max(0., s - 1.) + run;
                        break;
                    }
                    s += 1.;
                }
            } else if aside < me.w + w && touch(js::max(reach, 0.) + 1.) {
                far = js::max(0., reach - 0.6) + run;
            }
            if far < limit {
                (limit, by) = (far, Some(o));
            }
            if o.going
                && cos < 0.7
                && limit > 0.
                && let Some(far) = Self::gives_way(path, me, d, look, o)
            {
                limit = js::min(limit, far);
            }
        }
        let locked = by.filter(|o| limit < 0.5 && d.v < 0.1 && o.v < 0.1 && o.along(o.dir, NUDGE).meets(me));
        (limit, locked.map(|o| o.name))
    }
}
/// 다른 차를 기다린 시간. 너무 오래면 음수가 되어, 0이 될 때까지 기다리지 않는다.
pub(super) fn wait(so_far: f64, held: bool, dt: f64) -> f64 {
    if so_far < 0. {
        js::min(0., so_far + dt)
    } else if !held {
        0.
    } else if so_far + dt > PATIENCE {
        RELEASE
    } else {
        so_far + dt
    }
}
