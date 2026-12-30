//! 교차로. 지도에서 만나는 두 도로의 끝점은 늘 같지 않다. 양방향으로 나뉜 도로는 가운데 띠의 양쪽으로
//! 옮겨 놓았고, 11 m 안쪽의 점은 지웠다. 끝점이 같은 도로만 교차로로 보던 때에는 만나는 곳의 12%에서
//! 차선, 연석, 정지선이 교차로 안까지 들어왔다. 여기서는 포장이 겹치는 자리에서 교차로를 찾고, 그 안을
//! 비울 구간과 신호의 축, 정지선과 횡단보도의 자리를 정한다.
//!
//! 이웃 칸까지 같은 순서로 보므로 어느 칸을 먼저 만들어도 답이 같다.
use super::road_features::{Control, control};
use super::road_grade::{Cell, Grade, Road, RoadGrade, RoadId};
use super::sidetrack_support::RAIL_TOP;
use super::siding_crossing::LEVEL;
use crate::material::{KeyMap, WEB_LOOK};
use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

/// 이 토막에 이어지는 길이 있으면 끝에서 이만큼 더 내다본다. 정지선은 교차로에서 8 m 안에 있다.
const REACH: f64 = 14.;
/// 두 도로가 만나는 것으로 볼 각의 사인. 이보다 작으면 나란히 합치는 길이다.
const ACROSS: f64 = 0.38;
/// 횡단보도의 반폭.
pub const ZEBRA: f64 = 1.99;
/// 교차로 가장자리에서 횡단보도 한가운데까지.
const WALK: f64 = 3.;
/// 횡단보도 한가운데에서 정지선 한가운데까지. 그 사이는 2.5 m를 띄운다.
pub const LINE: f64 = ZEBRA + 2.5 + LINE_WIDTH / 2.;
/// 정지선의 폭. 30~60 cm로 긋는다.
pub const LINE_WIDTH: f64 = 0.45;
/// 횡단보도가 없으면 교차로 가장자리에서 정지선까지.
const BARE: f64 = 1.6;

/// 포장된 도로 한 토막.
pub struct Way {
    pub id: RoadId,
    pub x: f64,
    pub z: f64,
    pub dx: f64,
    pub dz: f64,
    pub length: f64,
    pub width: f64,
    /// 양 끝의 높이.
    pub a: f64,
    pub b: f64,
    pub salt: f64,
    pub forward: f64,
    pub back: f64,
    /// 차선이 있고 차가 다니는 길.
    pub main: bool,
    pub divided: bool,
    pub bridge: bool,
    pub freeway: bool,
    crossing: f64,
    control: Option<Control>,
}
impl Way {
    pub fn at(&self, s: f64, q: f64) -> [f64; 2] {
        [self.x + self.dx * s - self.dz * q, self.z + self.dz * s + self.dx * q]
    }
    /// 따라간 거리와 오른쪽으로 벗어난 거리.
    pub fn local(&self, [x, z]: [f64; 2]) -> [f64; 2] {
        let (x, z) = (x - self.x, z - self.z);
        [x * self.dx + z * self.dz, z * self.dx - x * self.dz]
    }
    pub fn level(&self, s: f64) -> f64 {
        self.a + (self.b - self.a) * (s / self.length).clamp(0., 1.)
    }
    pub fn sine(&self, o: &Way) -> f64 {
        (self.dx * o.dz - self.dz * o.dx).abs()
    }
    fn end(&self, last: bool) -> [f64; 2] {
        self.at(if last { self.length } else { 0. }, 0.)
    }
    /// 옆자리 `low..high`에서 `o`의 포장이 덮는 구간. `grow`만큼 넓혀 본다.
    pub fn cover(&self, o: &Way, low: f64, high: f64, grow: f64) -> Option<[f64; 2]> {
        let h = o.width / 2. + grow;
        let mut shape = [[0., -h], [o.length, -h], [o.length, h], [0., h]].map(|[s, q]| self.local(o.at(s, q))).to_vec();
        for (limit, sign) in [(low, 1.), (high, -1.)] {
            let mut next = vec![];
            for (i, a) in shape.iter().enumerate() {
                let b = &shape[(i + 1) % shape.len()];
                let (u, v) = ((a[1] - limit) * sign, (b[1] - limit) * sign);
                if u >= 0. {
                    next.push(*a);
                }
                if (u >= 0.) != (v >= 0.) {
                    let t = u / (u - v);
                    next.push([a[0] + (b[0] - a[0]) * t, limit]);
                }
            }
            shape = next;
        }
        let range = shape.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], p| [a.min(p[0]), b.max(p[0])]);
        (range[1] - range[0] > 0.05).then_some(range)
    }
}

/// 한 도로에서 교차로가 차지하는 구간. 토막의 시작에서 잰 거리이며 토막 밖일 수도 있다.
#[derive(Clone, Debug)]
struct Zone {
    low: f64,
    high: f64,
    /// 여기서 만나는 토막.
    others: Vec<u32>,
    /// 왼쪽과 오른쪽으로 뻗는가.
    sides: [bool; 2],
}
/// 도로 하나가 지나는 교차로.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Junction {
    pub low: f64,
    pub high: f64,
    /// 같은 교차로의 어느 길에서 보아도 같다.
    pub id: u64,
    /// 가장 넓은 길과 나란하면 0, 가로지르면 1. 마주 보는 방향은 늘 같다.
    pub axis: usize,
    pub signal: bool,
}
/// 정지선과 횡단보도 한 벌.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    /// 횡단보도의 한가운데.
    pub walk: Option<f64>,
    /// 앞으로 가는 차와 마주 오는 차의 정지선.
    pub ahead: Option<f64>,
    pub oncoming: Option<f64>,
    /// `junctions`의 차례. 길 가운데의 횡단보도면 없다.
    pub junction: Option<usize>,
}
impl Stop {
    /// 신호등을 세우는 자리. 이 자리가 있는 토막이 신호등을 맡는다.
    pub fn post(&self) -> f64 {
        self.walk.or(self.ahead).or(self.oncoming).unwrap_or(0.)
    }
}
#[derive(Default)]
pub struct Meeting {
    pub junctions: Vec<Junction>,
    pub stops: Vec<Stop>,
}

/// 한 교차로로 묶인 구간들이 함께 쓰는 것.
#[derive(Clone, Copy)]
struct Group {
    id: u64,
    /// 가장 넓은 길.
    main: u32,
    signal: bool,
}

const BIN: f64 = 64.;
fn bin(v: f64) -> i32 {
    (v / BIN).floor() as i32
}
/// 한 칸과 그 둘레의 도로.
pub struct Meets {
    pub ways: Vec<Way>,
    bins: KeyMap<(i32, i32), Vec<u32>>,
    index: KeyMap<RoadId, u32>,
    zones: RefCell<KeyMap<u32, Rc<Vec<Zone>>>>,
    groups: RefCell<KeyMap<(u32, u32), Group>>,
    /// 지도의 측선과, 그 마디의 노반을 답하는 것.
    sidings: Vec<[f64; 4]>,
    bed: Option<Arc<dyn Fn(f64, f64) -> f64 + Send + Sync>>,
}
/// `Meets`가 높이를 묻는 도로인가.
pub fn counts(r: &Road) -> bool {
    !(r.length() < 1. || r.is_campus())
}
impl Meets {
    pub fn new(grade: &RoadGrade, cell: Cell) -> Self {
        Self::with(grade, cell, &|id| grade.profile(id))
    }
    /// `level`은 `RoadGrade::profile`과 같은 답을 한다.
    pub fn with(grade: &RoadGrade, cell: Cell, level: &dyn Fn(RoadId) -> Grade) -> Self {
        let mut ways = vec![];
        let around = || (-1..=1).flat_map(move |i| (-1..=1).map(move |j| (cell.0 + i, cell.1 + j)));
        for id in around().flat_map(|c| grade.roads.corrected(c)) {
            let r = &grade.roads[id];
            if !counts(r) {
                continue;
            }
            let length = r.length();
            let g = level(id);
            if g.blocked() {
                continue;
            }
            ways.push(Way {
                id,
                x: r.x,
                z: r.z,
                dx: (r.u - r.x) / length,
                dz: (r.v - r.z) / length,
                length,
                width: r.width,
                a: g.a,
                b: g.b,
                salt: r.salt,
                forward: r.forward,
                back: r.back,
                main: r.chained && r.is_street(),
                divided: r.divided,
                bridge: r.bridge,
                freeway: r.freeway,
                crossing: r.crossing,
                control: control(r),
            });
        }
        let mut out = Self::of(ways);
        if let Some(yards) = grade.tracks.yards().filter(|_| !WEB_LOOK) {
            out.sidings = around().filter_map(|c| yards.get(&c)).flat_map(|rows| rows.iter().copied()).collect();
            out.bed = grade.tracks.bed();
        }
        out
    }
    fn of(ways: Vec<Way>) -> Self {
        let mut bins: KeyMap<(i32, i32), Vec<u32>> = KeyMap::default();
        for (i, w) in ways.iter().enumerate() {
            let [x, z] = w.at(w.length / 2., 0.);
            bins.entry((bin(x), bin(z))).or_default().push(i as u32);
        }
        let index = ways.iter().enumerate().map(|(i, w)| (w.id, i as u32)).collect();
        Self { ways, bins, index, zones: RefCell::default(), groups: RefCell::default(), sidings: vec![], bed: None }
    }
    pub fn find(&self, id: RoadId) -> Option<u32> {
        self.index.get(&id).copied()
    }
    /// 가운데가 이 점에서 `r` 안에 있을 수 있는 토막.
    fn near(&self, [x, z]: [f64; 2], r: f64) -> impl Iterator<Item = u32> + '_ {
        (bin(x - r)..=bin(x + r)).flat_map(move |i| (bin(z - r)..=bin(z + r)).map(move |j| (i, j))).flat_map(|b| self.bins.get(&b).into_iter().flatten().copied())
    }
    /// 이 토막에 닿을 수 있는 다른 토막. 한 토막은 48 m, 폭은 34 m까지다.
    pub fn around(&self, way: u32) -> impl Iterator<Item = u32> + '_ {
        let w = &self.ways[way as usize];
        self.near(w.at(w.length / 2., 0.), w.length / 2. + 60.).filter(move |o| *o != way)
    }
    /// 두 포장이 같은 높이에서 만나는가. 고가와 그 밑의 길은 아니다.
    fn flush(&self, r: &Way, o: &Way, s: f64) -> bool {
        let [t, _] = o.local(r.at(s.clamp(0., r.length), 0.));
        (r.level(s) - o.level(t)).abs() < 1.6
    }
    /// `r`의 끝에서 곧게 이어지는 토막.
    fn next(&self, way: u32, last: bool) -> Option<u32> {
        let r = &self.ways[way as usize];
        let end = r.end(last);
        let gap = |a: [f64; 2]| (a[0] - end[0]).hypot(a[1] - end[1]);
        let out = if last { 1. } else { -1. };
        let mut best = None;
        for i in self.near(end, 40.) {
            let o = &self.ways[i as usize];
            if i == way || !o.main || r.sine(o) > 0.45 {
                continue;
            }
            let loose = if r.divided || o.divided { 1.5 + 0.3 * r.width } else { 1.5 };
            for first in [true, false] {
                let far = r.local(o.end(first))[0] - r.local(end)[0];
                let g = gap(o.end(!first)) + if o.salt == r.salt { 0. } else { 1. };
                // 마주 오는 차로를 이어지는 길로 보지 않는다.
                let facing = (r.dx * o.dx + r.dz * o.dz) * if first == last { 1. } else { -1. };
                let one_way = r.back == 0. || o.back == 0.;
                if gap(o.end(!first)) < loose && far * out > 0. && !(one_way && facing < 0.) && best.is_none_or(|(b, _)| g < b) {
                    best = Some((g, i));
                }
            }
        }
        best.map(|b| b.1)
    }
    fn zones(&self, way: u32) -> Rc<Vec<Zone>> {
        if let Some(z) = self.zones.borrow().get(&way) {
            return z.clone();
        }
        let z = Rc::new(self.solve(way));
        self.zones.borrow_mut().insert(way, z.clone());
        z
    }
    fn reach(&self, way: u32) -> [f64; 2] {
        let past = |last: bool| if self.next(way, last).is_some() { REACH } else { 0. };
        [-past(false), self.ways[way as usize].length + past(true)]
    }
    fn solve(&self, way: u32) -> Vec<Zone> {
        let r = &self.ways[way as usize];
        if !r.main {
            return vec![];
        }
        let [first, last] = self.reach(way);
        let half = r.width / 2.;
        let mut found: Vec<Zone> = vec![];
        for i in self.around(way) {
            let o = &self.ways[i as usize];
            if !o.main || o.salt == r.salt || r.sine(o) < ACROSS {
                continue;
            }
            let Some([low, high]) = r.cover(o, -half, half, 0.) else { continue };
            if high <= first || low >= last || !self.flush(r, o, (low + high) / 2.) {
                continue;
            }
            let q = [r.local(o.end(false))[1], r.local(o.end(true))[1]];
            let sides = [q[0].min(q[1]) < -half * 0.6, q[0].max(q[1]) > half * 0.6];
            found.push(Zone { low, high, others: vec![i], sides });
        }
        found.sort_by(|a, b| a.low.total_cmp(&b.low).then(self.ways[a.others[0] as usize].id.cmp(&self.ways[b.others[0] as usize].id)));
        let mut out: Vec<Zone> = vec![];
        for z in found {
            if let Some(p) = out.last_mut() {
                // 가운데 띠를 사이에 둔 양방향 도로를 건너면 그 사이도 교차로 안이다.
                let twins = p.others.iter().any(|a| {
                    z.others.iter().any(|b| {
                        let (a, b) = (&self.ways[*a as usize], &self.ways[*b as usize]);
                        a.back == 0. && b.back == 0. && a.dx * b.dx + a.dz * b.dz < -0.9
                    })
                });
                if z.low - p.high < if twins { 30. } else { 6. } {
                    p.high = p.high.max(z.high);
                    p.others.extend(z.others);
                    p.sides = [p.sides[0] | z.sides[0], p.sides[1] | z.sides[1]];
                    continue;
                }
            }
            out.push(z);
        }
        // 넓은 길 옆으로 붙는 좁은 길에서는 넓은 길의 차선이 끊기지 않는다.
        out.retain(|z| z.sides == [true; 2] || z.others.iter().any(|o| self.ways[*o as usize].width >= 0.6 * r.width));
        out
    }
    /// 앞뒤로 곧게 이어지는 토막에서 `zones(way)[n]`과 겹치는 구간. 두 토막이 서로를 이어지는 길로 볼 때만이다.
    fn along(&self, way: u32, n: u32) -> Vec<(u32, u32)> {
        let r = &self.ways[way as usize];
        let zones = self.zones(way);
        let zone = &zones[n as usize];
        let mut out = vec![];
        for last in [false, true] {
            let mutual = |i: &u32| [false, true].iter().any(|e| self.next(*i, *e) == Some(way));
            let Some(i) = self.next(way, last).filter(mutual) else { continue };
            let o = &self.ways[i as usize];
            for (m, z) in self.zones(i).iter().enumerate() {
                // 꺾인 이음에서는 한쪽 토막에서만 겹쳐 보인다. 어느 쪽에서 물어도 답이 같게 두 쪽에서 모두 잰다.
                let [a, b] = [z.low, z.high].map(|s| r.local(o.at(s, 0.))[0]);
                let [c, d] = [zone.low, zone.high].map(|s| o.local(r.at(s, 0.))[0]);
                if a.min(b) < zone.high && a.max(b) > zone.low || c.min(d) < z.high && c.max(d) > z.low {
                    out.push((i, m as u32));
                }
            }
        }
        out
    }
    /// 이 구간이 드는 교차로. 한 교차로가 토막의 이음매에 걸치면 토막마다 만나는 길이 달라, 가로지르는 길만 따라 묶던
    /// 때에는 이름과 신호가 어긋났다(4호선 옆 x 137, z 7115). 이어지는 토막의 구간까지 묶는다.
    fn group(&self, way: u32, n: u32) -> Group {
        if let Some(g) = self.groups.borrow().get(&(way, n)) {
            return *g;
        }
        let mut todo = vec![(way, n)];
        let mut seen: HashSet<(u32, u32)> = todo.iter().copied().collect();
        let mut members: Vec<u32> = vec![];
        while let Some((i, n)) = todo.pop() {
            let zones = self.zones(i);
            let others = &zones[n as usize].others;
            members.push(i);
            members.extend(others);
            let mut near = self.along(i, n);
            for o in others {
                near.extend(self.zones(*o).iter().enumerate().filter(|(_, z)| z.others.contains(&i)).map(|(m, _)| (*o, m as u32)));
            }
            todo.extend(near.into_iter().filter(|z| seen.insert(*z)));
        }
        let rank = |i: &u32| {
            let w = &self.ways[*i as usize];
            // 한 방향 도로는 반대쪽과 합친 폭으로 본다.
            let wide = w.width * if w.back == 0. { 2. } else { 1. };
            (wide, w.freeway, -w.salt, -w.x, -w.z)
        };
        let main = *members.iter().max_by(|a, b| rank(a).partial_cmp(&rank(b)).unwrap()).unwrap();
        let side = members.iter().filter(|i| self.turned(**i, main)).map(|i| self.ways[*i as usize].width).fold(0., f64::max);
        let mapped = members.iter().any(|i| matches!(self.ways[*i as usize].control, Some(Control::Signal | Control::Junction)));
        // 한 토막에 교차로가 여럿일 수 있어 구간의 차례까지 적는다.
        let id = seen.iter().map(|(i, n)| (u64::from(self.ways[*i as usize].id) << 8) | u64::from(*n)).min().unwrap();
        // 지도에 신호가 없어도 왕복 3차로 넘는 두 길이 만나면 신호가 있는 것으로 본다(추정).
        let group = Group { id, main, signal: mapped || side >= 9.5 };
        self.groups.borrow_mut().extend(seen.into_iter().map(|z| (z, group)));
        group
    }
    fn turned(&self, way: u32, main: u32) -> bool {
        self.ways[way as usize].sine(&self.ways[main as usize]) > std::f64::consts::FRAC_1_SQRT_2
    }
    /// 이 구간이 드는 교차로의 이름, 축, 신호가 있는지.
    fn junction(&self, way: u32, n: u32) -> Junction {
        let Group { id, main, signal } = self.group(way, n);
        // 교차로 안에서 굽는 길도 한 축이다. 토막마다 다르면 들어간 신호와 다른 신호에 안에서 걸린다.
        let mut todo = vec![(way, n)];
        let mut seen: HashSet<(u32, u32)> = todo.iter().copied().collect();
        while let Some((i, n)) = todo.pop() {
            todo.extend(self.along(i, n).into_iter().filter(|z| seen.insert(*z)));
        }
        let axis = usize::from(seen.iter().all(|z| z.0 != main) && seen.iter().any(|z| self.turned(z.0, main)));
        let zones = self.zones(way);
        let zone = &zones[n as usize];
        Junction { low: zone.low, high: zone.high, id, axis, signal }
    }
    /// 이 토막에서 본 교차로, 정지선, 횡단보도.
    pub fn meeting(&self, way: u32) -> Meeting {
        let r = &self.ways[way as usize];
        let zones = self.zones(way);
        let [first, last] = self.reach(way);
        let junctions: Vec<Junction> = (0..zones.len() as u32).map(|n| self.junction(way, n)).collect();
        // 지도의 횡단보도. 토막의 끝점에 적혀 있다.
        let end = |i: u32| self.ways[i as usize].crossing == 2.;
        let (before, after) = (self.next(way, false), self.next(way, true));
        let backward = |i: u32| self.ways[i as usize].dx * r.dx + self.ways[i as usize].dz * r.dz < 0.;
        let mut marked: Vec<f64> = vec![];
        if end(way) {
            marked.push(r.length);
        }
        if before.is_some_and(|i| end(i) && !backward(i)) {
            marked.push(0.);
        }
        if after.is_some_and(|i| end(i) && !r.freeway) {
            let i = after.unwrap();
            marked.push(if backward(i) { r.length } else { r.length + self.ways[i as usize].length });
        }
        marked.sort_by(f64::total_cmp);
        marked.dedup_by(|a, b| (*a - *b).abs() < 1.);
        let mut stops = vec![];
        let mut taken = vec![false; marked.len()];
        for (n, j) in junctions.iter().enumerate() {
            let middle = (j.low + j.high) / 2.;
            for sign in [1., -1.] {
                let edge = if sign > 0. { j.low } else { j.high };
                // 이쪽으로 길이 뻗지 않는다.
                if edge <= first + 0.5 && sign > 0. || edge >= last - 0.5 && sign < 0. {
                    continue;
                }
                let mut walk = false;
                for (m, taken) in marked.iter().zip(&mut taken) {
                    if (middle - m) * sign >= 0. && (edge - m) * sign < 10. {
                        (walk, *taken) = (true, true);
                    }
                }
                // 다음 교차로와의 사이.
                let room = junctions.iter().enumerate().filter(|(k, _)| *k != n).all(|(_, o)| (edge - if sign > 0. { o.high } else { o.low }) * sign > 18. || (edge - o.low) * sign < 0.);
                let walk = walk || j.signal && r.width >= 9. && !r.freeway;
                let walk = (walk && room).then_some(edge - sign * WALK);
                let line = walk.map_or(edge - sign * BARE, |w| w - sign * LINE);
                let lanes = if sign > 0. { r.forward } else { r.back };
                // 넓은 길은 신호가 없으면 서지 않는다.
                let line = (lanes > 0. && (j.signal || j.axis == 1 || walk.is_some())).then_some(line);
                if walk.is_none() && line.is_none() {
                    continue;
                }
                let (ahead, oncoming) = if sign > 0. { (line, None) } else { (None, line) };
                stops.push(Stop { walk, ahead, oncoming, junction: Some(n) });
            }
        }
        for (m, _) in marked.iter().zip(taken).filter(|(_, t)| !t) {
            let walk = m - ZEBRA - 0.06;
            let one = |lanes: f64, s: f64| (lanes > 0.).then_some(s);
            stops.push(Stop { walk: Some(walk), ahead: one(r.forward, walk - LINE), oncoming: one(r.back, walk + LINE), junction: None });
        }
        Meeting { junctions, stops }
    }
    /// 나뉜 도로의 왼쪽 가장자리에서 마주 보는 차도까지의 거리와 그 가장자리의 높이. `s`는 따라간 거리,
    /// `lean`은 토막의 끝을 이웃 토막과 맞추려고 왼쪽으로 1 m 갈 때마다 뒤로 물리는 거리다. 두 차도 가운데
    /// 한쪽만 답을 얻으므로 그 사이를 두 번 채우지 않는다.
    pub fn median(&self, way: u32, s: f64, lean: f64) -> Option<(f64, f64)> {
        let r = &self.ways[way as usize];
        let (gap, y, i) = self.facing(way, s, lean)?;
        let o = &self.ways[i as usize];
        ((r.salt, r.x, r.z) < (o.salt, o.x, o.z)).then_some((gap, y))
    }
    /// 마주 보는 차도가 이 토막을 따라 `most` 안에 나란히 있는가. 지도에 갈라진 도로라고 적히지 않은 곳도 있다.
    pub fn parted(&self, way: u32, most: f64) -> bool {
        let length = self.ways[way as usize].length;
        [0.2, 0.5, 0.8].iter().filter(|k| self.facing(way, length * **k, 0.).is_some_and(|f| f.0 < most)).count() > 1
    }
    /// 왼쪽 가장자리에서 마주 보는 차도까지의 거리, 그 높이와 토막.
    fn facing(&self, way: u32, s: f64, lean: f64) -> Option<(f64, f64, u32)> {
        let r = &self.ways[way as usize];
        if r.back > 0. || r.bridge || r.freeway {
            return None;
        }
        let half = r.width / 2.;
        let from = r.at(s - half * lean, -half);
        let toward = [r.dz - r.dx * lean, -r.dx - r.dz * lean];
        let mut best: Option<(f64, f64, u32)> = None;
        for i in self.around(way) {
            let o = &self.ways[i as usize];
            if !o.main || o.back > 0. || o.bridge || o.freeway || r.dx * o.dx + r.dz * o.dz > -0.9 {
                continue;
            }
            let [t, q] = o.local(from);
            let gap = (-o.width / 2. - q) / (toward[1] * o.dx - toward[0] * o.dz);
            let t = t + (toward[0] * o.dx + toward[1] * o.dz) * gap;
            if gap > 0. && (-0.5..=o.length + 0.5).contains(&t) && best.is_none_or(|b| gap < b.0) {
                best = Some((gap, o.level(t.clamp(0., o.length)), i));
            }
        }
        best.filter(|b| (r.level(s) - b.1).abs() < 0.6)
    }
    /// 이 토막 말고 `at`을 덮는 포장 가운데 가장 낮은 높이. `y`에서 1 m 넘게 떨어진 길은 다른 층이다.
    pub fn beside(&self, way: u32, at: [f64; 2], y: f64) -> Option<f64> {
        let over = self.around(way).filter(|i| *i != way).map(|i| &self.ways[i as usize]).filter_map(|o| {
            let [s, q] = o.local(at);
            ((-0.3..=o.length + 0.3).contains(&s) && q.abs() < o.width / 2.).then(|| o.level(s))
        });
        over.filter(|v| (v - y).abs() < 1.).min_by(f64::total_cmp)
    }
    /// `meeting(way).junctions[n]`에서 왼쪽과 오른쪽으로 뻗는 가장 넓은 길.
    pub fn sides(&self, way: u32, n: usize) -> [Option<u32>; 2] {
        let r = &self.ways[way as usize];
        let zones = self.zones(way);
        [-1., 1.].map(|side| {
            let reaches = |o: &u32| [false, true].iter().any(|e| r.local(self.ways[*o as usize].end(*e))[1] * side > r.width * 0.3);
            let rank = |o: &u32| (self.ways[*o as usize].width, self.ways[*o as usize].id);
            zones[n].others.iter().copied().filter(reaches).max_by(|a, b| rank(a).partial_cmp(&rank(b)).unwrap())
        })
    }
    /// 옆자리 `low..high`가 다른 도로의 포장에 덮이는 구간. 연석, 보도, 가장자리 선은 여기서 끊긴다.
    pub fn openings(&self, way: u32, low: f64, high: f64) -> Vec<[f64; 2]> {
        let r = &self.ways[way as usize];
        let (low, high) = (low.min(high), low.max(high));
        let others = self.around(way).map(|i| &self.ways[i as usize]).filter(|o| o.salt != r.salt || !o.main);
        others.filter_map(|o| r.cover(o, low, high, -0.3).filter(|c| c[1] > 0. && c[0] < r.length && self.flush(r, o, (c[0] + c[1]) / 2.))).collect()
    }
    /// 비스듬히 합치는 두 도로가 겹치는 곳에서 한쪽의 차선만 남기고 지울 구간.
    pub fn merged(&self, way: u32, q: f64) -> Vec<[f64; 2]> {
        let r = &self.ways[way as usize];
        let rank = |w: &Way| (w.width, -w.salt, -w.x, -w.z);
        let others = self.around(way).map(|i| &self.ways[i as usize]);
        others
            .filter(|o| o.main && o.salt != r.salt && r.sine(o) < ACROSS && rank(o) > rank(r))
            .filter_map(|o| r.cover(o, q - 0.1, q + 0.1, -0.2).filter(|c| self.flush(r, o, (c[0] + c[1]) / 2.)))
            .collect()
    }
    /// 이 점에서 `gap` 안쪽에 포장이 있는가. `but`은 보지 않는다.
    pub fn close_to(&self, at: [f64; 2], y: f64, gap: f64, but: Option<u32>) -> bool {
        self.near(at, 48.).filter(|i| Some(*i) != but).any(|i| {
            let w = &self.ways[i as usize];
            let [s, q] = w.local(at);
            (-gap..=w.length + gap).contains(&s) && q.abs() < w.width / 2. + gap && (w.level(s) - y).abs() < 1.6
        })
    }
    /// 이 점이 옆길의 보도를 따라가는 점자 띠나 그 횡단보도 앞의 점자 블록에서 `gap` 안쪽인가.
    pub fn on_blocks(&self, at: [f64; 2], y: f64, gap: f64) -> bool {
        self.near(at, 48.).any(|i| {
            let w = &self.ways[i as usize];
            let [s, q] = w.local(at);
            let out = q.abs() - w.width / 2.;
            if !w.main || w.bridge || w.freeway || !(-gap..=w.length + gap).contains(&s) || !(0. ..1.75 + gap).contains(&out) || (w.level(s) - y).abs() > 1.6 {
                return false;
            }
            // seoul_roads.rs의 띠(1.61 m)와 횡단보도 앞의 블록(0.38~1.58 m).
            w.width >= 10. && (out - 1.61).abs() < 0.14 + gap
                || self.meeting(i).stops.iter().filter_map(|s| s.walk).any(|t| (s - t).abs() < 1.78 + gap && out < 0.94 + gap || (s - t).abs() < 0.14 + gap && out < 1.58 + gap)
        })
    }
    /// 이 선분들에서 `gap` 안으로 도로면과 같은 높이의 측선이 지나는가. `level`은 그 점에 가까운 도로면이다.
    pub fn by_siding(&self, lines: &[[[f64; 2]; 2]], level: &dyn Fn([f64; 2]) -> f64, gap: f64) -> bool {
        /// 측선을 따라 이만큼마다 본다.
        const STEP: f64 = 0.5;
        let Some(bed) = &self.bed else { return false };
        let low = [0, 1].map(|k| lines.iter().flatten().map(|p| p[k]).fold(f64::INFINITY, f64::min) - gap);
        let high = [0, 1].map(|k| lines.iter().flatten().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max) + gap);
        self.sidings.iter().any(|&[a, b, u, v]| {
            if a.max(u) < low[0] || a.min(u) > high[0] || b.max(v) < low[1] || b.min(v) > high[1] {
                return false;
            }
            let steps = ((u - a).hypot(v - b) / STEP).ceil().max(1.);
            (0..=steps as usize).map(|i| i as f64 / steps).any(|t| {
                let at = [a + (u - a) * t, b + (v - b) * t];
                let rail = || bed(a, b) + (bed(u, v) - bed(a, b)) * t + RAIL_TOP;
                lines.iter().any(|line| away(*line, at) < gap) && LEVEL.contains(&(level(at) - rail()))
            })
        })
    }
    /// 이 점을 덮는 포장이 있는가.
    pub fn paved(&self, at: [f64; 2], y: f64) -> bool {
        self.near(at, 45.).any(|i| {
            let w = &self.ways[i as usize];
            let [s, q] = w.local(at);
            (0. ..=w.length).contains(&s) && q.abs() < w.width / 2. && (w.level(s) - y).abs() < 1.6
        })
    }
}
/// 점에서 선분까지의 거리.
fn away([[a, b], [u, v]]: [[f64; 2]; 2], [x, z]: [f64; 2]) -> f64 {
    let (dx, dz) = (u - a, v - b);
    let t = (((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz).max(1e-9)).clamp(0., 1.);
    (x - a - dx * t).hypot(z - b - dz * t)
}
/// 구간에서 여러 구간을 뺀 나머지.
pub fn rest(from: f64, to: f64, cuts: &mut [[f64; 2]]) -> Vec<[f64; 2]> {
    cuts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let (mut at, mut out) = (from, vec![]);
    for [low, high] in cuts.iter().copied() {
        if low > at && at < to {
            out.push([at, low.min(to)]);
        }
        at = at.max(high);
    }
    if at < to {
        out.push([at, to]);
    }
    out.retain(|[a, b]| b - a > 0.05);
    out
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// (x, z, u, v, 폭, 앞 차로, 뒤 차로)
    pub fn meets(rows: &[[f64; 7]]) -> Meets {
        let way = |(i, &[x, z, u, v, width, forward, back]): (usize, &[f64; 7])| {
            let length = (u - x).hypot(v - z);
            Way {
                id: i as RoadId,
                x,
                z,
                dx: (u - x) / length,
                dz: (v - z) / length,
                length,
                width,
                a: 0.,
                b: 0.,
                salt: (i / 2) as f64,
                forward,
                back,
                main: width >= 6.,
                divided: false,
                bridge: false,
                freeway: false,
                crossing: 0.,
                control: None,
            }
        };
        Meets::of(rows.iter().enumerate().map(way).collect())
    }
    /// `meets`의 길 둘레에 노반의 높이가 `bed`인 측선을 놓는다.
    pub fn with_sidings(mut m: Meets, rows: &[[f64; 4]], bed: f64) -> Meets {
        m.sidings = rows.to_vec();
        m.bed = Some(Arc::new(move |_: f64, _: f64| bed));
        m
    }
    /// 끝점이 어긋난 양방향 도로 둘이 만나는 네거리. 두 토막씩 한 길이고, 차는 오른쪽으로 다닌다.
    pub fn divided() -> Meets {
        meets(&[
            [40., -4., -1., -4., 7., 2., 0.],
            [-1., -4., -40., -4., 7., 2., 0.],
            [-40., 4., -2., 4., 7., 2., 0.],
            [-2., 4., 40., 4., 7., 2., 0.],
            [-6., -40., -6., 3., 10.35, 3., 0.],
            [-6., 3., -6., 40., 10.35, 3., 0.],
            [6., 40., 6., -2., 10.35, 3., 0.],
            [6., -2., 6., -40., 10.35, 3., 0.],
        ])
    }

    #[test]
    fn every_arm_sees_the_same_junction() {
        let m = divided();
        let seen: Vec<Junction> = (0..8).flat_map(|i| m.meeting(i).junctions).collect();
        assert_eq!(seen.len(), 8, "{seen:?}");
        assert!(seen.iter().all(|j| j.id == seen[0].id));
        // 넓은 남북 길이 0, 동서 길이 1.
        for i in 0..8 {
            assert_eq!(m.meeting(i).junctions[0].axis, usize::from(i < 4), "{i}");
        }
    }
    /// 토막의 이음매에 걸친 교차로: 두 옆길이 큰길의 서로 다른 토막에 붙어도 이름, 신호가 같다.
    #[test]
    fn a_junction_across_a_joint_is_one() {
        let mut m = meets(&[[-40., 0., 0., 0., 20., 2., 2.], [0., 0., 40., 0., 20., 2., 2.], [-5., -40., -5., 40., 7., 1., 1.], [7.9, -40., 7.9, 40., 7., 1., 1.]]);
        // 신호는 한 옆길에만 적혀 있다.
        m.ways[2].control = Some(Control::Signal);
        let seen: Vec<Junction> = (0..4).flat_map(|i| m.meeting(i).junctions).collect();
        assert_eq!(seen.len(), 4, "{seen:?}");
        assert!(seen.iter().all(|j| j.id == seen[0].id && j.signal), "{seen:?}");
        assert_eq!(seen.iter().map(|j| j.axis).collect::<Vec<_>>(), [0, 0, 1, 1]);
    }
    /// 꺾인 이음에서 두 구간이 한쪽 토막에서만 겹쳐 보여도, 어느 토막을 먼저 묻든 한 교차로다.
    #[test]
    fn a_bent_joint_answers_the_same_from_both_sides() {
        let rows = [
            [-40., 0., 0., 0., 10.35, 2., 2.],
            [0., 0., 36.25, 16.9, 10.35, 2., 2.],
            [8.5, -40., 8.5, -4., 7., 1., 1.],
            [-300., 0., -260., 0., 7., 1., 1.],
            [12.4, 10.2, -2.8, 42.8, 7., 1., 1.],
        ];
        let ask = |order: [u32; 2]| {
            let mut m = meets(&rows);
            // 신호는 앞 토막에 붙는 옆길에만 있다.
            m.ways[2].control = Some(Control::Signal);
            let mut seen = order.map(|i| (i, m.meeting(i).junctions));
            seen.sort_by_key(|s| s.0);
            seen.map(|s| s.1)
        };
        let (forward, backward) = (ask([0, 1]), ask([1, 0]));
        assert!(forward.iter().all(|j| j.len() == 1), "{forward:?}");
        assert_eq!(forward, backward);
        assert!(forward[0][0].id == forward[1][0].id && forward[1][0].signal, "{forward:?}");
    }
    #[test]
    fn one_carriageway_answers_for_the_median() {
        let m = divided();
        // 남북으로 난 두 차도의 가운데는 12 m, 폭은 10.35 m다.
        let seen: Vec<(u32, f64)> = (4..8).filter_map(|i| Some((i, m.median(i, 10., 0.)?.0))).collect();
        assert!(!seen.is_empty() && seen.iter().all(|(i, gap)| (*i < 6) == (seen[0].0 < 6) && (gap - 1.65).abs() < 0.01), "{seen:?}");
        // 두 차도가 모두 안쪽을 분리대로 본다.
        assert!((4..8).all(|i| m.parted(i, 11.) && !m.parted(i, 1.)));
        // 양방향 도로에는 가운데 띠가 없다.
        let two_way = meets(&[[-40., 0., 40., 0., 14., 2., 2.], [40., 20., -40., 20., 14., 2., 2.]]);
        assert!(two_way.median(0, 10., 0.).is_none() && two_way.median(1, 10., 0.).is_none());
    }
    #[test]
    fn the_lowest_neighbour_is_found_beyond_the_end() {
        let mut m = meets(&[[-40., 0., 0., 0., 7., 1., 1.], [0., 0., 40., 0., 7., 1., 1.]]);
        // 고갯마루: 두 길이 모두 이음매에서 내려간다.
        (m.ways[0].a, m.ways[1].b) = (-2., -4.);
        assert!((m.beside(0, [2., 0.], 0.).unwrap() + 0.2).abs() < 1e-9);
        assert!(m.beside(0, [2., 5.], 0.).is_none() && m.beside(0, [2., 0.], 3.).is_none());
    }
    #[test]
    fn the_inside_of_a_junction_is_bare() {
        let m = divided();
        // 동쪽에서 오는 길: 건너는 두 차도의 바깥 가장자리 x=-11.2부터 11.2까지.
        let j = m.meeting(0).junctions[0];
        assert!((j.low - 28.8).abs() < 0.1 && (j.high - 51.2).abs() < 0.1, "{j:?}");
        // 연석도 다른 차도가 덮는 곳에서 끊긴다.
        let open = m.openings(4, 5.2, 5.4);
        assert_eq!(open.len(), 2, "{open:?}");
    }
    #[test]
    fn a_side_street_does_not_break_the_avenue() {
        // 폭 27 m 큰길 옆에 7 m 골목이 붙는다.
        let m = meets(&[[-40., 0., 0., 0., 27., 4., 4.], [0., 0., 40., 0., 27., 4., 4.], [0., 0., 0., 40., 7., 1., 1.]]);
        assert!(m.meeting(0).junctions.is_empty() && m.meeting(1).junctions.is_empty());
        let side = m.meeting(2);
        assert_eq!(side.junctions.len(), 1);
        assert_eq!(side.junctions[0].axis, 1);
        // 골목의 정지선은 큰길 가장자리 13.5 m 밖에 있다.
        assert_eq!(side.stops.len(), 1);
        assert!(side.stops[0].oncoming.unwrap() > 13.5);
    }
    #[test]
    fn rest_leaves_what_is_not_cut() {
        assert_eq!(rest(0., 10., &mut [[4., 5.], [-1., 1.], [4.5, 6.]]), [[1., 4.], [6., 10.]]);
        assert!(rest(0., 10., &mut [[-1., 11.]]).is_empty());
    }
}
