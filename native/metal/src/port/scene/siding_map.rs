//! 지도의 측선 가운데 `seoul-yards.bin`의 토막이 담지 못한 것: 다리, 막힌 끝, 전차선이 없는 선로.
//! `scripts/seoul/sidings.py`가 OpenStreetMap에서 뽑는다. Map data © OpenStreetMap contributors, ODbL.
use super::asan_viaduct;
use super::clearance::Adjacent;
use super::siding_leads::{self, around, aside, crossing, is_lead, near_aside};
use crate::js;
use crate::lines::mix;
use std::collections::HashMap;
use std::sync::LazyLock;

type Cell = (i32, i32);
type P2 = [f64; 2];
const NO_WIRE: u16 = 1;
const BRIDGE: u16 = 4;
const TUNNEL: u16 = 8;
/// 종류 가운데 어느 노선의 열차도 달리지 않는 화물 지선(scripts/seoul/sidings.py의 `FREIGHT`).
const FREIGHT: u16 = 5;
/// 첫 점과 마지막 점에 지도가 차막이를 적었는가.
const STOPS: [u16; 2] = [128, 256];
/// 이보다 긴 다리는 옆 선로의 것이 아니라 따로 그리는 고가다. 기지 인입선과 본선 옆에 따로 선 고가(`siding_leads`), 아산의 고속선
/// (`asan_viaduct`)만 다르다.
const LONGEST: f64 = 250.;
/// `seoul-yards.bin`에도 든 짧은 다리의 두 끝(0.1 m): 남영 철교의 선로(OSM 380059556, scripts/seoul/yards.py의 `BRIDGES`). 1호선의
/// 장면은 두 본선 사이의 이 선로를 구내의 토막으로만 그린다(`between_mains`). 여기서도 내면 본선이 없는 4호선의 장면에 두 벌이 놓인다.
const IN_YARDS: [[[i32; 2]; 2]; 1] = [[[-6044, 27065], [-6047, 26746]]];

/// 막힌 끝.
#[derive(Clone, Copy, Debug)]
pub struct End {
    pub at: P2,
    /// 선로가 들어가는 쪽.
    pub inward: P2,
    /// 지도에 차막이가 적혀 있는가.
    pub stop: bool,
}
/// 분기기에서 만나는 다리들. 하나뿐일 때가 많다.
#[derive(Default)]
pub struct Bridges {
    nodes: Vec<P2>,
    /// 양 끝 마디의 번호와 선로의 점들.
    ways: Vec<([usize; 2], Vec<P2>)>,
}
/// 다리를 `SPAN` 이하로 자른 토막. 이웃한 토막은 끝점의 값이 똑같다.
#[derive(Clone, Copy, Debug)]
pub struct Span {
    pub row: [f64; 4],
    /// 다리의 무리와 그 안의 번호.
    pub group: usize,
    pub way: usize,
    /// 다리의 길이에서 두 끝이 놓인 몫.
    pub part: [f64; 2],
}
const SPAN: f64 = 18.;
#[derive(Default)]
struct SidingMap {
    ends: HashMap<Cell, Vec<End>>,
    bridges: Vec<Bridges>,
    /// 칸마다 가운데가 그 안에 있는 다리의 토막.
    spans: HashMap<Cell, Vec<Span>>,
    /// 아산의 고속선 고가에 놓인 선로들.
    high: Vec<Vec<P2>>,
    /// 전철화하지 않은 선로의 토막, 20 m 칸으로 나눈 것.
    bare: HashMap<Cell, Vec<[f64; 4]>>,
    /// 지도에 대피선, 유치선, 지선으로 적힌 선로와 화물 지선의 토막. 나눈 칸은 `bare`와 같다.
    side: HashMap<Cell, Vec<[f64; 4]>>,
}
fn cell([x, z]: P2, size: f64) -> Cell {
    (js::floor(x / size) as i32, js::floor(z / size) as i32)
}
fn far([x, z]: P2, [u, v]: P2) -> f64 {
    js::hypot(&[u - x, v - z])
}
const BARE: f64 = 20.;

fn tracks() -> Vec<(u16, Vec<[i32; 2]>)> {
    let mut data: &[u8] = include_bytes!("../data/sidings.bin");
    let short = |b: &[u8]| i16::from_le_bytes([b[0], b[1]]);
    let wide = |b: &[u8]| i32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let mut out = vec![];
    while !data.is_empty() {
        let (head, rest) = data.split_at(12);
        let (flags, n) = (short(head) as u16, short(&head[2..]) as u16 as usize);
        let (steps, rest) = rest.split_at((n - 1) * 4);
        data = rest;
        let mut at = [wide(&head[4..]), wide(&head[8..])];
        let mut points = vec![at];
        for step in steps.chunks_exact(4) {
            at = [at[0] + short(step) as i32, at[1] + short(&step[2..]) as i32];
            points.push(at);
        }
        out.push((flags, points));
    }
    out
}
static MAP: LazyLock<SidingMap> = LazyLock::new(|| {
    let all = tracks();
    // 한 점에서 끝나는 선로의 수. 하나뿐이면 막힌 끝이다.
    let mut meet: HashMap<[i32; 2], u32> = HashMap::new();
    for (_, points) in &all {
        for p in [points[0], points[points.len() - 1]] {
            *meet.entry(p).or_default() += 1;
        }
    }
    let mut out = SidingMap::default();
    let mut decks = vec![];
    for (flags, raw) in &all {
        let points: Vec<P2> = raw.iter().map(|p| p.map(|q| q as f64 / 10.)).collect();
        let last = points.len() - 1;
        if flags & TUNNEL != 0 {
            continue;
        }
        let kind = flags >> 4 & 7;
        for (i, stop) in STOPS.into_iter().enumerate() {
            let end = if i == 0 { 0 } else { last };
            let stop = flags & stop != 0;
            // 표시가 없는 본선과 건넘선의 끝은 지도가 덜 그려진 자리다.
            if meet[&raw[end]] != 1 || !stop && !matches!(kind, 1..=3) {
                continue;
            }
            let on = |k: usize| points[if i == 0 { k } else { last - k }];
            let Some(next) = (1..=last).map(on).find(|p| far(on(0), *p) > 2.) else { continue };
            let at = on(0);
            let length = far(at, next);
            let inward = [(next[0] - at[0]) / length, (next[1] - at[1]) / length];
            out.ends.entry(cell(at, 250.)).or_default().push(End { at, inward, stop });
        }
        let ends = [points[0], points[last]];
        let high = flags & BRIDGE != 0 && asan_viaduct::high(ends);
        if high {
            out.high.push(points.clone());
        }
        let kept = high || long(&points) <= LONGEST || kind != 0 && is_lead(ends) || aside(ends).is_some();
        if flags & BRIDGE != 0 && !IN_YARDS.contains(&[raw[0], raw[last]]) && kept {
            decks.push(([raw[0], raw[last]], points.clone()));
        }
        let lists = [(flags & NO_WIRE != 0, &mut out.bare), (matches!(kind, 1..=3 | FREIGHT), &mut out.side)];
        for (_, list) in lists.into_iter().filter(|l| l.0) {
            for w in points.windows(2) {
                let ([a, b], [u, v]) = (w[0], w[1]);
                let n = js::max(1., js::ceil(far(w[0], w[1]) / BARE));
                for k in 0..n as i32 {
                    let at = |k: f64| [a + (u - a) * k / n, b + (v - b) * k / n];
                    let (p, q) = (at(k as f64), at(k as f64 + 1.));
                    list.entry(cell([(p[0] + q[0]) / 2., (p[1] + q[1]) / 2.], BARE)).or_default().push([p[0], p[1], q[0], q[1]]);
                }
            }
        }
    }
    out.bridges = grouped(decks);
    for (g, group) in out.bridges.iter().enumerate() {
        for w in 0..group.ways.len() {
            for (row, part) in cut(group.line(w)) {
                let middle = [(row[0] + row[2]) / 2., (row[1] + row[3]) / 2.];
                out.spans.entry(cell(middle, 250.)).or_default().push(Span { row, group: g, way: w, part });
            }
        }
    }
    out
});
fn long(line: &[P2]) -> f64 {
    line.windows(2).map(|w| far(w[0], w[1])).sum()
}
/// 다리의 토막들과, 저마다의 두 끝이 놓인 몫.
fn cut(line: &[P2]) -> Vec<([f64; 4], [f64; 2])> {
    let (whole, mut s, mut out) = (long(line), 0., vec![]);
    for w in line.windows(2) {
        let ([x, z], [u, v]) = (w[0], w[1]);
        let length = far(w[0], w[1]);
        let n = js::ceil(length / SPAN);
        // 마디의 값은 지도의 것 그대로여야 이어진 토막을 찾는다.
        let at = |k: f64| if k == n { [u, v] } else { [x + (u - x) * k / n, z + (v - z) * k / n] };
        for k in 0..n as i32 {
            let (k, m) = (k as f64, k as f64 + 1.);
            let ([a, b], [c, d]) = (at(k), at(m));
            out.push(([a, b, c, d], [(s + length * k / n) / whole, (s + length * m / n) / whole]));
        }
        s += length;
    }
    out
}
/// 끝점을 함께 쓰는 다리끼리 묶는다.
fn grouped(decks: Vec<([[i32; 2]; 2], Vec<P2>)>) -> Vec<Bridges> {
    let mut at: HashMap<[i32; 2], Vec<usize>> = HashMap::new();
    for (i, (ends, _)) in decks.iter().enumerate() {
        ends.iter().for_each(|p| at.entry(*p).or_default().push(i));
    }
    let (mut out, mut seen) = (vec![], vec![false; decks.len()]);
    for first in 0..decks.len() {
        let (mut group, mut nodes, mut next) = (Bridges::default(), HashMap::new(), vec![first]);
        while let Some(i) = next.pop() {
            if std::mem::replace(&mut seen[i], true) {
                continue;
            }
            let (ends, line) = &decks[i];
            let ends = [(ends[0], line[0]), (ends[1], line[line.len() - 1])].map(|(key, p)| {
                next.extend(&at[&key]);
                *nodes.entry(key).or_insert_with(|| {
                    group.nodes.push(p);
                    group.nodes.len() - 1
                })
            });
            group.ways.push((ends, line.clone()));
        }
        if !group.ways.is_empty() {
            out.push(group);
        }
    }
    out
}
impl Bridges {
    pub fn line(&self, way: usize) -> &[P2] {
        &self.ways[way].1
    }
    pub fn length(&self, way: usize) -> f64 {
        long(self.line(way))
    }
    /// 기지 인입선의 긴 다리가 든 무리인가.
    pub fn lead(&self) -> bool {
        (0..self.ways.len()).any(|w| self.long(w) && self.aside(w).is_none())
    }
    /// 본선 옆에 따로 선 긴 고가이면, 두 끝이 모두 본선 옆인가.
    pub fn aside(&self, way: usize) -> Option<bool> {
        let line = self.line(way);
        aside([line[0], line[line.len() - 1]])
    }
    /// 긴 다리인가. 인입선의 무리에서 짧은 다리는 본선과 잇는 건넘선이다. 아산의 고속선은 상판과 기둥을 따로 그리므로 세지 않는다.
    pub fn long(&self, way: usize) -> bool {
        self.length(way) > LONGEST && !self.high(way)
    }
    /// 아산의 고속선 고가 위의 선로인가.
    pub fn high(&self, way: usize) -> bool {
        let line = self.line(way);
        asan_viaduct::high([line[0], line[line.len() - 1]])
    }
    /// 다리의 끝이 측선에 닿지 않을 때, 본선의 높이에 놓이는 것으로 볼 거리.
    pub fn room(&self, p: P2) -> f64 {
        if siding_leads::aside_end(p) {
            siding_leads::ASIDE_ROOM
        } else if self.lead() {
            siding_leads::BESIDE
        } else {
            2.3
        }
    }
    /// 본선들을 넘지 않는 토막의 두 끝의 레일 높이. `ends`는 다리의 두 끝의 높이, `near`는 가까운 본선이다.
    pub fn rails(&self, span: &Span, [first, last]: [f64; 2], near: impl Fn(f64, f64) -> Adjacent) -> [f64; 2] {
        let long = self.length(span.way);
        let [x, z, u, v] = span.row;
        [(x, z, span.part[0]), (u, v, span.part[1])].map(|(x, z, t)| {
            let rail = mix(first, last, t);
            let inside = js::min(t, 1. - t) * long;
            let rail = if self.lead() { siding_leads::level(rail, near(x, z), inside) } else { rail };
            if self.aside(span.way) == Some(true) { siding_leads::aside_level(rail, near(x, z), inside) } else { rail }
        })
    }
    /// 본선들의 위를 넘는 다리이면 넘는 동안의 거리.
    pub fn crossing(&self, way: usize) -> Option<[f64; 2]> {
        crossing(self.line(way)[0])
    }
    /// 본선들의 위를 넘는 동안 약 3 m마다 놓은 점.
    pub fn over(&self, way: usize) -> Vec<P2> {
        let Some([from, to]) = self.crossing(way) else { return vec![] };
        let (mut s, mut out) = (0., vec![]);
        for w in self.line(way).windows(2) {
            let ([x, z], [u, v]) = (w[0], w[1]);
            let length = far(w[0], w[1]);
            let n = js::ceil(length / 3.);
            let at = (0..n as i32).map(|k| f64::from(k) / n).filter(|t| (from..=to).contains(&(s + t * length)));
            out.extend(at.map(|t| [x + (u - x) * t, z + (v - z) * t]));
            s += length;
        }
        out
    }
    /// 다리마다 양 끝의 높이. `ground`는 마디에 닿는 선로의 높이이고, 다리 위의 분기기는 이어진 다리들의
    /// 거리에 따라 그 사이를 잇는다. 한쪽 끝이 어디에도 닿지 않는 다리는 없다.
    pub fn levels(&self, ground: impl Fn(P2) -> Option<f64>) -> Vec<Option<[f64; 2]>> {
        let known: Vec<Option<f64>> = self.nodes.iter().map(|p| ground(*p)).collect();
        let mut kept: Vec<usize> = (0..self.ways.len()).collect();
        // 닿는 곳 없이 끝나는 가지를 끝에서부터 뺀다.
        loop {
            let mut count = vec![0; self.nodes.len()];
            kept.iter().flat_map(|w| self.ways[*w].0).for_each(|n| count[n] += 1);
            let before = kept.len();
            kept.retain(|w| self.ways[*w].0.iter().all(|n| known[*n].is_some() || count[*n] > 1));
            if kept.len() == before {
                break;
            }
        }
        let mut level = known.clone();
        for _ in 0..200 {
            for n in (0..level.len()).filter(|n| known[*n].is_none()) {
                let (mut sum, mut weight) = (0., 0.);
                for ([a, b], line) in kept.iter().map(|w| &self.ways[*w]).filter(|(ends, _)| ends[0] != ends[1] && ends.contains(&n)) {
                    if let Some(y) = level[if *a == n { *b } else { *a }] {
                        let w = 1. / js::max(long(line), 0.1);
                        sum += y * w;
                        weight += w;
                    }
                }
                if weight > 0. {
                    level[n] = Some(sum / weight);
                }
            }
        }
        let ends = |w: usize| {
            let [a, b] = self.ways[w].0;
            Some([level[a]?, level[b]?]).filter(|_| kept.contains(&w))
        };
        (0..self.ways.len()).map(ends).collect()
    }
}

/// 250 m 칸 안의 막힌 끝.
pub fn ends(at: Cell) -> &'static [End] {
    MAP.ends.get(&at).map_or(&[], |v| v)
}
/// 가운데가 250 m 칸 안에 있는, 짧은 다리의 토막들.
pub fn spans(at: Cell) -> &'static [Span] {
    MAP.spans.get(&at).map_or(&[], |v| v)
}
pub fn bridges(group: usize) -> &'static Bridges {
    &MAP.bridges[group]
}
/// 아산의 고속선 고가에서 이 `z`를 지나는 선로들의 가장 서쪽과 동쪽 `x`.
pub fn high_reach(z: f64) -> Option<[f64; 2]> {
    let rows = MAP.high.iter().flat_map(|line| line.windows(2)).filter(|w| (w[0][1] - z) * (w[1][1] - z) < 0.);
    let at = rows.map(|w| w[0][0] + (w[1][0] - w[0][0]) * (z - w[0][1]) / (w[1][1] - w[0][1]));
    at.fold(None, |out, x| Some(out.map_or([x, x], |[a, b]: [f64; 2]| [js::min(a, x), js::max(b, x)])))
}
/// 이 조각이 다리의 토막이면 그것.
pub fn span_of(row: [f64; 4]) -> Option<&'static Span> {
    spans(cell([(row[0] + row[2]) / 2., (row[1] + row[3]) / 2.], 250.)).iter().find(|s| s.row == row)
}
/// 이 자리의 `room` 안을 기지 인입선이나 본선 옆에 따로 선 긴 고가가 지나는가.
pub fn on_lead(x: f64, z: f64, room: f64) -> bool {
    if !around(x, z, room) && !near_aside(x, z, room) {
        return false;
    }
    let [(a, b), (u, v)] = [-1., 1.].map(|s| cell([x + s * (room + SPAN), z + s * (room + SPAN)], 250.));
    let mut near = (a..=u).flat_map(|i| (b..=v).flat_map(move |j| spans((i, j)))).filter(|s| bridges(s.group).long(s.way));
    near.any(|s| off(s.row, x, z) < room)
}
/// 본선들의 위를 넘는 인입선의 가운데까지 거리. `room`보다 멀면 없다. 그 밑의 전선과 전주가 비킬 자리다.
pub fn over_mains(x: f64, z: f64, room: f64) -> Option<f64> {
    if !around(x, z, room) {
        return None;
    }
    let decks = MAP.bridges.iter().flat_map(|g| (0..g.ways.len()).map(move |w| g.over(w)));
    let near = decks.flat_map(|line| line.windows(2).map(|w| off([w[0][0], w[0][1], w[1][0], w[1][1]], x, z)).collect::<Vec<_>>());
    near.reduce(js::min).filter(|q| *q < room)
}
fn off([a, b, u, v]: [f64; 4], x: f64, z: f64) -> f64 {
    let (dx, dz) = (u - a, v - b);
    let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / js::or(dx * dx + dz * dz, 1.)));
    js::hypot(&[x - a - dx * t, z - b - dz * t])
}
/// 지도에 전철화하지 않았다고 적힌 선로 위인가.
pub fn unwired(x: f64, z: f64) -> bool {
    on(&MAP.bare, x, z, 0.4)
}
/// 구내의 조각이 지도에 대피선, 유치선, 지선으로 적힌 선로나 화물 지선인가. 본선과 건넘선은 아니다. 꺾인 점을 둥글린 조각(yard_curves.rs)은
/// 지도에서 조금 벗어난다.
pub fn side_way([x, z, u, v]: [f64; 4]) -> bool {
    [(x, z), ((x + u) / 2., (z + v) / 2.), (u, v)].into_iter().all(|(x, z)| on(&MAP.side, x, z, 0.6))
}
fn on(rows: &HashMap<Cell, Vec<[f64; 4]>>, x: f64, z: f64, room: f64) -> bool {
    let (i, j) = cell([x, z], BARE);
    let near = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j))).filter_map(|k| rows.get(&k)).flatten();
    near.into_iter().any(|row| off(*row, x, z) < room)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 남부화물기지선과 평택선은 어느 노선도 달리지 않아 구내의 조각으로 그린다. 망우선은 경춘선의 열차가 달려 그 노선이 그리므로,
    /// 여기에 들면 레일이 두 벌이 된다.
    #[test]
    fn only_the_branches_without_trains_are_side_tracks() {
        assert!(side_way([-2452., 25433.4, -2437.5, 25423.7]), "남부화물기지선");
        assert!(side_way([9155.1, 63386.4, 9165., 63398.5]), "평택선");
        assert!(!side_way([7741.6, -5509.5, 7736.2, -5525.3]), "망우선");
    }
    /// 다리 위의 분기기는 세 끝의 높이 사이에 놓이고, 닿는 곳 없는 가지는 그리지 않는다.
    #[test]
    fn a_switch_on_a_bridge_lies_between_its_ends() {
        let way = |a: [i32; 2], b: [i32; 2]| ([a, b], vec![a, b].into_iter().map(|p| p.map(f64::from)).collect::<Vec<P2>>());
        let (west, switch, east, north) = ([0, 0], [10, 0], [30, 0], [10, 20]);
        let groups = grouped(vec![way(west, switch), way(switch, east), way([100, 0], [120, 0]), way(switch, north)]);
        assert_eq!(groups.iter().map(|g| g.ways.len()).collect::<Vec<_>>(), [3, 1]);
        let find = |a: [i32; 2], b: [i32; 2]| groups[0].ways.iter().position(|(_, l)| *l == way(a, b).1).unwrap();
        let ground = |p: P2| if p == [0., 0.] { Some(1.) } else if p == [30., 0.] { Some(4.) } else { None };
        let levels = groups[0].levels(ground);
        let [a, b] = levels[find(west, switch)].unwrap();
        assert!((a - 1.).abs() < 1e-9 && (b - 2.).abs() < 1e-6, "{a} {b}");
        assert_eq!(levels[find(switch, north)], None);
        assert_eq!(groups[1].levels(ground), [None]);
    }
    /// 다리의 토막은 빈틈 없이 이어지고 지도의 마디에서 정확히 만난다.
    #[test]
    fn spans_of_a_bridge_share_their_ends() {
        let line = [[0.1, 0.3], [40.7, 0.9], [47.3, 9.1]];
        let spans = cut(&line);
        assert_eq!(spans.len(), 4);
        assert!(spans.windows(2).all(|s| s[0].0[2..] == s[1].0[..2] && s[0].1[1] == s[1].1[0]));
        assert_eq!((&spans[0].0[..2], &spans[2].0[2..], &spans[3].0[2..]), (&line[0][..], &line[1][..], &line[2][..]));
        assert!(spans[0].1[0] == 0. && (spans[3].1[1] - 1.).abs() < 1e-12);
    }
    /// 다리의 토막은 구내의 토막과 나란히 겹치지 않는다. 겹치면 한 선로가 두 벌 놓인다. 분기기에서 갈라지는 첫 칸은 일부만 가깝다.
    #[test]
    fn no_bridge_is_also_in_the_yards() {
        const GRID: f64 = 40.;
        let middle = |[x, z, u, v]: [f64; 4]| cell([(x + u) / 2., (z + v) / 2.], GRID);
        let yards = crate::seoul::pack::yards();
        let mut near: HashMap<Cell, Vec<[f64; 4]>> = HashMap::new();
        yards.values().flat_map(|rows| rows.iter()).for_each(|row| near.entry(middle(*row)).or_default().push(*row));
        let (mut looked, mut twice) = (0, vec![]);
        for row in MAP.spans.values().flatten().map(|s| s.row) {
            let [x, z, u, v] = row;
            let length = far([x, z], [u, v]);
            if length < 2. {
                continue;
            }
            looked += 1;
            let along = |r: &&[f64; 4]| {
                let (dx, dz) = (r[2] - r[0], r[3] - r[1]);
                js::abs(dx * (u - x) + dz * (v - z)) > 0.94 * length * js::hypot(&[dx, dz])
            };
            let (i, j) = middle(row);
            let cells = (i - 1..=i + 1).flat_map(|i| (j - 1..=j + 1).map(move |j| (i, j)));
            let beside: Vec<&[f64; 4]> = cells.filter_map(|at| near.get(&at)).flatten().filter(along).collect();
            let on = |t: f64| beside.iter().any(|r| off(**r, x + (u - x) * t, z + (v - z) * t) < 0.3);
            if (0..10).all(|k| on((f64::from(k) + 0.5) / 10.)) {
                twice.push(row);
            }
        }
        assert!(looked > 2000, "{looked}");
        assert!(twice.is_empty(), "{twice:.1?}");
    }
    /// 평내의 여섯, 용문의 둘, 부발의 둘, 강매의 둘. 그 밑에는 나무를 심지 않는다.
    #[test]
    fn the_leads_of_the_depots_are_bridges() {
        let count = MAP.bridges.iter().map(|g| (0..g.ways.len()).filter(|w| g.long(*w) && g.aside(*w).is_none()).count()).sum::<usize>();
        assert_eq!(count, 12);
        for (g, group) in MAP.bridges.iter().enumerate().filter(|(_, g)| g.lead()) {
            for w in (0..group.ways.len()).filter(|w| group.long(*w)) {
                let [x, z] = group.line(w)[0];
                assert!(on_lead(x, z, 1.), "{g} {w}");
            }
        }
        assert!(!on_lead(22700., -9400., 3.));
    }
    /// 가능과 덕정의 긴 고가 아홉은 지도에 모두 있고, 거기에 이어진 짧은 다리와 한 무리다. 그 무리는 인입선의 것이 아니라 짧은
    /// 다리도 그린다.
    #[test]
    fn the_long_decks_beside_the_mains_carry_the_short_ones() {
        let (mut long, mut short) = (0, 0);
        for g in &MAP.bridges {
            let own: Vec<usize> = (0..g.ways.len()).filter(|w| g.aside(*w).is_some()).collect();
            if own.is_empty() {
                continue;
            }
            assert!(!g.lead());
            long += own.len();
            short += g.ways.len() - own.len();
            for line in own.into_iter().map(|w| g.line(w)) {
                assert!(line.iter().all(|[x, z]| on_lead(*x, *z, 1.)), "{:?}", line[0]);
            }
        }
        println!("긴 고가 {long}, 이어진 짧은 다리 {short}");
        assert!(long == 9 && short > 7, "{long} {short}");
    }
    /// 강매의 인입선은 지도의 두 본선이 지나는 자리를 모두 위로 넘는다.
    #[test]
    fn the_leads_of_goyang_pass_over_the_mains() {
        let over: Vec<_> = MAP.bridges.iter().flat_map(|g| (0..g.ways.len()).filter_map(|w| Some((g.length(w), g.crossing(w)?)))).collect();
        assert_eq!(over.len(), 2);
        assert!(over.iter().all(|(long, [from, to])| from < to && to < long));
        for [x, z] in [[-10392., -4666.], [-10410., -4668.], [-10463., -4674.], [-10490., -4678.], [-10397., -4632.], [-10357., -4621.]] {
            assert!(over_mains(x, z, 14.).is_some_and(|q| q < 1.), "{x} {z}");
        }
        assert_eq!(over_mains(-10600., -4709., 14.), None);
    }
    #[test]
    fn the_map_has_its_ends_bridges_and_bare_tracks() {
        let ends: Vec<_> = MAP.ends.values().flatten().collect();
        let marked = ends.iter().filter(|e| e.stop).count();
        println!("막힌 끝 {}곳(차막이 {marked}), 다리 {}개, 분기기로 이어진 무리 {}개", ends.len(), MAP.bridges.iter().map(|g| g.ways.len()).sum::<usize>(), MAP.bridges.iter().filter(|g| g.ways.len() > 1).count());
        assert!(marked > 850 && ends.len() > marked + 300);
        // 용산 북서쪽 유치선의 끝(OSM 380059548).
        assert!(ends.iter().any(|e| e.stop && far(e.at, [-855.2, 3582.1]) < 0.5 && e.inward[1] > 0.9));
        for e in &ends {
            assert!((far(e.inward, [0., 0.]) - 1.).abs() < 1e-9);
        }
        // 토막이 놓이는 자리에서 비전화 선로를 찾는다.
        let rows = crate::seoul::pack::yards();
        let count = rows.values().flat_map(|r| r.iter()).filter(|[a, b, u, v]| unwired((a + u) / 2., (b + v) / 2.)).count();
        println!("전차선이 없는 토막 {count}칸");
        assert!(count > 2000);
    }
}
