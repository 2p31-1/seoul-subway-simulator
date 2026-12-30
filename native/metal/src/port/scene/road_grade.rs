//! `src/scene/road-grade.ts`. The network itself is in road_network.rs.
use super::arex_road::gyeyang_overpass;
use super::cheongdam::cheongdam_road;
use super::gyeongwon_road::gyeongwon_overpass;
use super::han_crossings::{dongho_approach, hallim_level, han_deck_floor};
use super::magok::banghwa_deck;
use super::oksu_bank::oksu_road_level;
use super::other_lines::dug;
use super::rail_ground::project;
pub use super::road_network::*;
use super::road_layers::{STOREY, beneath, storeys, unjoined};
use super::road_over::{DOWN, FLUSH, OVER, ROOF_END, ROOF_ROOM, SideTracks, under};
use super::road_rail::{at_crossing, level_node, rail_crossing};
use super::seoul_bridges::metro_deck_level;
use super::stations::hall_stands::plain_halls;
use super::subway_entrances::to_entrance;
use super::teal_overpass::{TEAL_DEPTH, teal_span};
use super::underpass::{FACING, LOW, Trench, buried, climb, doubled, facing, headroom, mouth_level, sinks, steep, trenches, uncovered};
use super::ttukseom::ttukseom_road_level;
use crate::course::Course;
use crate::js;
use crate::material::KeyMap;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Arc, OnceLock};

/// The DEM is coarser than a carriageway. Account for the high side of a
/// hillside and river-bank cuts. Use an isotropic sample at shared nodes so
/// even across a change of heading the next segment starts at the same Y.
fn road_level(ground: &Ground, x: f64, z: f64, width: f64, c: &Course) -> f64 {
    let y = ground(x, z);
    // 출구는 땅 위에 서므로 그 둘레의 도로도 땅에 붙인다. 멀어지며 서서히 되돌린다.
    let ease = if plain_halls() { 0. } else { js::max(0., js::min(1., (140. - to_entrance(x, z)) / 80.)) };
    let toward = |far: f64, near: f64| far + (near - far) * ease;
    if width < 6. {
        return y + toward(0.16, 0.07);
    }
    let r = width * 0.56 + 2.2;
    let high = [ground(x - r, z), ground(x + r, z), ground(x, z - r), ground(x, z + r)].into_iter().fold(y, js::max);
    let level = js::min(y + toward(3.4, 1.), high) + toward(0.29, 0.13);
    if level >= 6.21 {
        return level;
    }
    // Only raise roads in a rendered river rectangle. Reclaimed land in
    // Incheon can be below the Han waterline without touching any river.
    for [start, end] in c.track.water.iter().flatten().copied() {
        let p = c.frame((start + end) / 2.);
        let (dx, dz) = (x - p.x, z - p.z);
        if js::abs(dx * p.dx + dz * p.dz) < (end - start) / 2. + 550. && js::abs(dz * p.dx - dx * p.dz) < 1800. {
            return js::max(level, js::min(js::min(6.21, c.frame(start).y - 2.34), c.frame(end).y - 2.34));
        }
    }
    level
}

/// OSM 315423463/1506939316 (Ichon-ro) and 315423445 (Noryangjin-ro
/// 17-gil). The DEM contains the rail cut. The generic 3.8 m lift leaves
/// gaps when the centre segments are rejected by railway clearance.
/// Estimate a shared deck height above the portals and taper to road grade
/// using the existing ramp weights at each node, even across tile borders.
pub fn han_overpass(c: &Course, x: f64, z: f64, lift: f64) -> Option<f64> {
    // The road curves around the west corner of Yeongdeungpo station.
    // The ordinary 3.8 m uplift would send cars through the low islands.
    // Follow the two approach spans out to where the divided roads meet.
    if js::truthy(lift) && (-6639. ..=-6163.).contains(&x) && (5625. ..=5762.).contains(&z) && c.line.code.starts_with("K1") {
        let level = 25.9 - 0.052 * js::max(js::max(0., x + 6236.), -6457. - x);
        if level > 19.2 {
            return Some(level);
        }
    }
    let h = c.track.han.as_ref()?;
    if !js::truthy(lift) {
        return None;
    }
    // Start the descent beyond the outer running tracks, while still
    // on the long approach spans. Horizontal distances are map estimates.
    let dir = c.dir as f64;
    if (-1840. ..=-1680.).contains(&x) && (4522. ..=4658.).contains(&z) {
        return Some(c.frame(h.north - dir * 177.).y + 9.6 - 0.14 * js::max(js::max(0., -1808. - x), x + 1751.));
    }
    if (-3018. ..=-2787.).contains(&x) && (5603. ..=5737.).contains(&z) {
        return Some(c.frame(h.south + dir * 350.).y + 9.6 - 0.14 * js::max(js::max(0., -2960. - x), x + 2891.));
    }
    None
}

#[derive(Clone)]
struct Point {
    local: bool,
    base: f64,
    cap: f64,
    fixed: Option<f64>,
    floor: f64,
    y: f64,
    /// Level over a shallow tunnel mouth, which replaces the ceiling.
    portal: Option<f64>,
    /// A bridge over tracks that keep to the ground. The deck stays above
    /// them whatever ceiling its neighbours have.
    over: bool,
}
impl Default for Point {
    fn default() -> Self {
        Self {
            local: true,
            base: f64::NEG_INFINITY,
            cap: f64::INFINITY,
            fixed: None,
            floor: f64::NEG_INFINITY,
            y: f64::NEG_INFINITY,
            portal: None,
            over: false,
        }
    }
}
/// The levels of a road before its neighbours are considered, and the
/// limits it puts on its two ends.
struct Edge {
    initial: Grade,
    ends: [Point; 2],
    /// Level difference the road can climb over its length.
    drop: f64,
    /// 측선을 같은 높이로 건너는 길인가.
    crossing: bool,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grade {
    pub a: f64,
    pub b: f64,
    pub upper: bool,
    pub overpass: bool,
    pub roof: f64,
}
impl Grade {
    /// Whether the span would cross the clearance of the trains.
    pub fn blocked(&self) -> bool {
        self.roof > js::min(self.a, self.b) - 0.7 && self.roof < js::max(self.a, self.b) + 9.1 - 1e-6
    }
}

/// The terrain before roads are cut into it, at (x, z).
pub type Ground = dyn Fn(f64, f64) -> f64 + Send + Sync;
/// `Clearance::floor`: the top of the train clearance under a footprint
/// (x, z, width, length, rotation), -∞ when no track is near.
pub type Clear = dyn Fn(f64, f64, f64, f64, f64) -> f64 + Send + Sync;

/// A place where roads meet. -0 and 0 are the same.
type Node = (u64, u64);
fn node(x: f64, z: f64) -> Node {
    ((x + 0.).to_bits(), (z + 0.).to_bits())
}

/// 선로에서 옆으로 떨어진 거리. 오른쪽이 양수다. 60 m 안에 선로가 없으면 없다.
fn offset(c: &Course, x: f64, z: f64) -> Option<f64> {
    let (mut best, mut out) = (60., None);
    for pair in c.track.path.windows(2) {
        let ([a, b, _], [u, v, _]) = (pair[0], pair[1]);
        let (dx, dz) = (u - a, v - b);
        let square = js::or(dx * dx + dz * dz, 1.);
        let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / square));
        let (p, q) = (x - a - dx * t, z - b - dz * t);
        let far = js::hypot(&[p, q]);
        if far < best {
            (best, out) = (far, Some(far * js::or(js::sign(dx * q - dz * p), 1.)));
        }
    }
    out
}

/// 길의 두 끝이나 가운데가 굴 위에 있는지.
fn over_bore(c: &Course, r: &Road) -> bool {
    [0., 0.5, 1.].iter().any(|t| project(c, r.x + (r.u - r.x) * t, r.z + (r.v - r.z) * t).is_some_and(|d| c.tunnel(d)))
}
/// 이 노선이나 옹벽 사이로 내려가는 옆 노선의 굴 위에 놓인 다리인지. 그 자리에서 가장 높은 선로는 고가가
/// 아니라 굴 위의 땅에 있으므로, 다리는 그 밑이 아니라 위를 지난다. 금정 북쪽의 산본고가교
/// (OSM 1583209697, 682371044, layer 2)는 경부선(layer -1)과 4호선 굴(layer -2)을 함께 넘는다.
fn spans_bore(c: &Course, r: &Road) -> bool {
    r.bridge && (over_bore(c, r) || dug(c).iter().any(|(o, _)| over_bore(o, r)))
}
/// 높이가 다른 선로들을 한꺼번에 넘는 도로의 다리: 줄기 둘과 자리(x와 z의 범위). 가장 높은 선로가 다리보다 많이 높으면
/// 그 고가의 밑을 지나는 길로 보아 누르는데, 그러면 낮은 선로의 열차를 가로막거나 두 선로 사이에 끼어 길이 끊긴다.
/// 도로가 모두의 위라는 것은 지도에서 읽었고 사진은 찾지 못했다. 높이는 추정이다.
const OVER_ALL: [([f64; 2], [f64; 4]); 4] = [
    // 두정 남쪽의 동서대로. 천안직결선의 두 선로와 경부 본선을 넘는다. 지도에 layer가 없다. 직결선 상행(OSM 571156274)은
    // 이 길과 만나는 자리에서 다리가 아니고, 두 다리는 선로보다 높은 서쪽 땅에서 280 m 앞부터 이어진다.
    ([3943., 5858.], [15070., 15290., 82230., 82270.]),
    // 천안 북쪽의 백석로(OSM 186708520은 layer 1, 480549896). 같은 선로들을 넘고, 그 자리의 선로는 모두 다리가 아니다.
    ([8058., 1145.], [15040., 15140., 82930., 82970.]),
    // 구일의 안양천로(OSM 71701174, 481311996, layer 4). 경인선의 높은 하행 완행(311725617)은 layer 2다.
    ([6298., 5927.], [-9740., -9680., 7775., 7905.]),
    // 강매 동쪽의 수원문산고속도로(OSM 1432360209, 1432360210, layer 1). 그 자리의 경의선(405794206)은 다리가 아닌데, 측선이 놓인
    // 낮은 땅에서 재어 고가의 밑을 지나는 길로 보았다. 레일보다 7.6 m 높은 도로면은 양 끝의 표고 30~32 m와 맞는다.
    ([2259., 6630.], [-10995., -10958., -5059., -5015.]),
];
fn spans_all(r: &Road) -> bool {
    let &Road { x, z, u, v, bridge, salt, .. } = r;
    let here = |[x0, x1, z0, z1]: [f64; 4]| x.min(u) >= x0 && x.max(u) <= x1 && z.min(v) >= z0 && z.max(v) <= z1;
    !crate::material::WEB_LOOK && bridge && OVER_ALL.iter().any(|(salts, place)| salts.contains(&salt) && here(*place))
}
/// 철교 밑으로 내린 길 `lowered`가 그 위를 지나는 다리에 매달리지 않게 한다. 마디를 나누지 않고 만나는 길로 센 짝
/// `loose`에서, 그 자리를 지나 계속되는 다리와 내린 길의 줄기를 묶은 것을 뺀다. 석계의 화랑로는 7.3 m 옆을 지나는
/// 북부간선도로 램프(도로면 약 29.5 m)에 묶여, 내린 뒤에도 그 비탈만큼 들려 있었다.
fn part(roads: &RoadNetwork, ids: &[RoadId], lowered: &[&Road], loose: &mut Vec<([(usize, usize); 2], f64)>) {
    const NEAR: f64 = 150.;
    if lowered.is_empty() {
        return;
    }
    let ends = |r: &Road| [node(r.x, r.z), node(r.u, r.v)];
    let apart = |(n, end): (usize, usize), m: usize| {
        let (deck, street) = (&roads[ids[n]], &roads[ids[m]]);
        let near = |r: &&Road| r.salt == street.salt && js::hypot(&[r.x - street.x, r.z - street.z]) < NEAR;
        if !deck.bridge || street.bridge || street.salt == 0. || !lowered.iter().any(near) {
            return false;
        }
        let at = ends(deck)[end];
        ids.iter().any(|id| *id != ids[n] && roads[*id].bridge && roads[*id].salt == deck.salt && ends(&roads[*id]).contains(&at))
    };
    loose.retain(|([a, b], _)| !apart(*a, b.0) && !apart(*b, a.0));
}
/// 끊긴 길을 잇는 높이.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Mend {
    /// 이보다 낮추지 않는다.
    Over(f64),
    /// 이보다 높이지 않는다.
    Under(f64),
}
/// 열차 자리의 꼭대기 `roof`에 막힌 길을 이을 높이. `level`은 두 끝의 도로면이고, `bridge`와 `tunnel`은 그 끝이 다리나
/// 지하차도에 닿는지, `across`는 선로를 가로지르는지다. 굴 위의 길은 두 끝을 모두 다리에 닿은 것으로 본다. 한 끝이 이미
/// 선로의 위나 밑으로 비켜 있으면 다른 끝도 그만큼만 옮긴다. `under`는 꼭대기에서 철교 밑의 도로면까지다. 선로와 나란한 길은 높이로 비킬 수 없어 그대로 둔다.
fn mend(roof: f64, level: [f64; 2], bridge: [bool; 2], tunnel: [bool; 2], under: f64, across: impl FnOnce() -> bool) -> Option<Mend> {
    /// 열차 자리의 꼭대기에서 레일까지.
    const RAIL: f64 = 6.69;
    let end = |marks: [bool; 2], clear: &dyn Fn(f64) -> bool| marks.iter().zip(level).any(|(mark, y)| *mark && clear(y));
    if end(bridge, &|y| y >= roof + 0.7) {
        return Some(Mend::Over(roof + 0.86));
    }
    if end(tunnel, &|y| y <= roof - 9.1) {
        return Some(Mend::Under(roof - 9.11));
    }
    (js::min(level[0], level[1]) < roof - RAIL && across()).then_some(Mend::Under(roof - under))
}

const BLOCK: f64 = 1024.;
const NODES: usize = 32;
/// 땅보다 높은 길 밑으로 땅을 돋우는 높이의 한도. 이만큼까지는 길 바로 밑까지 돋우고, 더 높이 뜬 길은 고가로
/// 오르는 비탈이라 점점 덜 돋운다. 어림이다.
const FILL: f64 = 2.4;
/// `gap`만큼 뜬 길 밑의 땅을 돋울 높이. `gap`을 넘지 않으므로 땅이 길을 뚫지 않는다.
fn filled(gap: f64) -> f64 {
    js::max(0., js::min(gap, 2. * FILL - gap))
}
/// Levels that the roads allow the 32 m terrain vertices of one 1024 m block. Below the
/// terrain it is dug away, above it earth is filled in. ∞ where it stays as it is.
type Cuts = Box<[f64; NODES * NODES]>;
/// Road levels of one line, solved when it is made. Reading is free of
/// locks, so tiles can be built on several threads.
pub struct RoadGrade {
    pub course: Arc<Course>,
    pub clearance: Arc<Clear>,
    /// The side tracks of the map.
    pub tracks: SideTracks,
    pub roads: Arc<RoadNetwork>,
    /// Before the roads are cut into it.
    pub ground: Arc<Ground>,
    heights: HashMap<Node, f64>,
    solved: KeyMap<RoadId, Grade>,
    cuts: KeyMap<Cell, OnceLock<Cuts>>,
    /// 지하차도와 그리로 내려가는 토막. 땅을 넓게 깎는 대신 옹벽 사이만 판다.
    pub trenches: HashMap<RoadId, Trench>,
    /// 건널목과 굴 위를 지나는 측선의 마디와 그 노반.
    crossings: HashMap<Node, f64>,
}
impl RoadGrade {
    pub fn new(course: Arc<Course>, ground: Arc<Ground>, clearance: Arc<Clear>, roads: Arc<RoadNetwork>) -> Self {
        Self::over(course, ground, clearance, SideTracks::default(), roads)
    }
    /// The same with the side tracks of the map, which the bridges span too.
    pub fn over(course: Arc<Course>, ground: Arc<Ground>, clearance: Arc<Clear>, tracks: SideTracks, roads: Arc<RoadNetwork>) -> Self {
        // Solving reads every road near the whole line. A ride looks at few of them again.
        let once = Arc::new(roads.fresh());
        let mut grade = Self { course, clearance, tracks, roads: once, ground, heights: HashMap::new(), solved: KeyMap::default(), cuts: KeyMap::default(), trenches: HashMap::new(), crossings: HashMap::new() };
        grade.solve();
        grade.roads = roads;
        grade
    }
    /// Whether the middle of the road runs across the line, not along it.
    fn crosses(&self, r: &Road) -> bool {
        let length = r.length();
        let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
        let near = |t: f64| (self.clearance)(r.x + dx * t, r.z + dz * t, 0.5, 0.5, 0.) != f64::NEG_INFINITY;
        // Look on past the ends: the map cuts streets into short pieces.
        let n = js::ceil(length / 2.);
        let inside = js::upto(0., n, 1.).any(|i| near(length * i / n));
        if !inside {
            return false;
        }
        if js::upto(-20., length + 20., 2.).filter(|t| near(*t)).count() <= 14 {
            return true;
        }
        // 비스듬히 건너는 길은 열차 자리 안에 오래 머문다. 앞뒤로 늘인 두 끝이 선로의
        // 서로 다른 쪽에 있으면 건너는 길이다(관악역 남쪽의 만안로).
        let side = |t: f64| offset(&self.course, r.x + dx * t, r.z + dz * t);
        let half = js::max(0., 80. - length / 2.);
        matches!((side(-half), side(length + half)), (Some(a), Some(b)) if a * b < 0. && js::min(js::abs(a), js::abs(b)) > 6.)
    }
    /// 길을 앞뒤로 늘인 두 끝이 선로의 서로 다른 쪽에 있는가. `crosses`는 80 m 앞만 보는데, 선로에 거의 직각인 길은
    /// 거기서 `offset`이 재는 60 m를 벗어난다. 여기서는 잴 수 있는 데까지 다가가며 찾는다.
    fn reaches_across(&self, r: &Road) -> bool {
        let length = r.length();
        let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
        let far = js::max(0., 80. - length / 2.);
        let side = |end: f64, way: f64| {
            (0..=16).map(|i| end + way * js::max(0., far - f64::from(i) * 5.)).find_map(|t| offset(&self.course, r.x + dx * t, r.z + dz * t))
        };
        matches!((side(0., -1.), side(length, 1.)), (Some(a), Some(b)) if a * b < 0. && js::min(js::abs(a), js::abs(b)) > 6.)
    }
    /// 한 번 푼 높이로도 열차 자리에 막혀 그려지지 않는 길들을 이을 높이. 1호선이 아닌 노선에서는 한 끝이 지하차도에 닿아
    /// 이미 충분히 낮은 길과, 굴 위에 있고 한 끝이 이미 충분히 높은 길만 잇는다(왕십리와 청량리 사이의 마장로는 0.23 m가 모자라
    /// 끊겼다). 굴 어귀 뒤의 땅이 레일보다 낮게 깎이면 굴 위의 길을 고가 밑의 길로 잘못 보아 누른다. 옥수 북쪽의 독서당로는
    /// 그래서 0.36 m가 모자라 끊겼다. 다른 까닭으로 막힌 길은 살펴보지 않았다.
    fn mends(&self, ids: &[RoadId], edges: &[Edge]) -> Vec<Option<Mend>> {
        if crate::material::WEB_LOOK {
            return vec![None; ids.len()];
        }
        let first = self.course.line.code.starts_with("K1");
        let ends = |r: &Road| [node(r.x, r.z), node(r.u, r.v)];
        let nodes = |kind: fn(&Road) -> bool| -> HashSet<Node> { ids.iter().map(|id| &self.roads[*id]).filter(|r| kind(r)).flat_map(ends).collect() };
        let (bridges, tunnels) = (nodes(|r| r.bridge), nodes(buried));
        ids.par_iter()
            .zip(edges)
            .map(|(id, edge)| {
                let (r, g) = (&self.roads[*id], self.solved[id]);
                let street = !r.bridge && !buried(r) && r.width >= 6. && r.length() >= 1.;
                // 건널목은 스스로 포장한다.
                if !street || !g.blocked() || edge.ends.iter().any(|p| p.fixed.is_some()) || rail_crossing(&self.course, r).is_some() {
                    return None;
                }
                let at = |set: &HashSet<Node>| ends(r).map(|n| set.contains(&n));
                let bridged = match over_bore(&self.course, r) {
                    true => [true; 2],
                    false if first => at(&bridges),
                    false => [false; 2],
                };
                mend(g.roof, [g.a, g.b], bridged, at(&tunnels), under(&self.course), || first && self.reaches_across(r))
            })
            .collect()
    }
    /// The levels of one road alone.
    fn edge(&self, r: &Road) -> Edge {
        let &Road { x, z, u, v, width: w, bridge, freeway, .. } = r;
        let c = &*self.course;
        let length = r.length();
        let mut roof = (self.clearance)((x + u) / 2., (z + v) / 2., w, length, -js::atan2(u - x, v - z));
        if buried(r) {
            return self.beneath_rails(r, roof);
        }
        // Streets that really cross the line at grade.
        let level = if bridge { [None; 2] } else { [level_node(c, x, z), level_node(c, u, v)] };
        if level.iter().any(Option::is_some) {
            roof = f64::NEG_INFINITY;
        }
        let banghwa = if c.line.code == "Ke" {
            banghwa_deck(&[r.x, r.z, r.u, r.v, r.width, r.bridge as u32 as f64, r.forward, r.back, r.freeway as u32 as f64])
        } else {
            None
        };
        let (mut upper, mut deck) = (false, 0);
        let mut ends = [Point::default(), Point::default()];
        let mut initial = |i: usize, x: f64, z: f64| {
            let lift = r.lift[i];
            let level = road_level(&*self.ground, x, z, w, c);
            let han = han_overpass(c, x, z, lift);
            let boxed = cheongdam_road(c, r, x, z, level + 0.1 * lift);
            deck += han.is_some() as u32;
            upper |= boxed.is_some() && i == 0;
            let local = boxed.unwrap_or_else(|| match han {
                None => level + 0.1 * lift,
                Some(han) => level + (han - level) * lift / 38.,
            });
            let y = if bridge { js::max(local, han_deck_floor(c, r, x, z).unwrap_or(local)) } else { local };
            let metro = metro_deck_level(c, r, x, z)
                .or_else(|| dongho_approach(c, r, x, z))
                .or_else(|| oksu_road_level(c, r, x, z))
                .or_else(|| ttukseom_road_level(c, r, x, z));
            if metro.is_some() {
                roof = f64::NEG_INFINITY;
            }
            let fixed = metro.or_else(|| hallim_level(r, x, z)).or_else(|| match &banghwa {
                Some(b) => Some(if i != 0 { b.end } else { b.y }),
                None if (3950. ..=4780.).contains(&z) => boxed,
                None => None,
            });
            let p = &mut ends[i];
            if let Some(fixed) = fixed {
                p.cap = fixed;
                p.fixed = Some(fixed);
            }
            if (bridge || han.is_some()) && lift == 38. {
                p.floor = y;
            }
            p.base = fixed.unwrap_or(y);
            y
        };
        let (a, b) = (initial(0, x, z), initial(1, u, v));
        for (p, level) in ends.iter_mut().zip(level) {
            if let Some(y) = level {
                (p.fixed, p.cap, p.base, p.floor) = (Some(y), y, y, f64::NEG_INFINITY);
            }
        }
        let gyeyang = gyeyang_overpass(c, r);
        let gw = gyeyang || gyeongwon_overpass(c, r);
        let overpass = bridge && (deck == 2 || gw);
        if roof != f64::NEG_INFINITY {
            // The wide street and its side roads east of Sinnae run over a
            // shallow tunnel. The low DEM south of the portal would otherwise
            // put the approach on the wrong side of the vault. Allow roughly
            // 12 m above rail level for the bore, soil cover and roadway slab.
            // OSM 1227652835 west of Maseok's east portal. In November 2025
            // the lane ran across the field above the bore, open to the sky.
            // https://map.kakao.com/?panoid=1202946488&pan=354.6&map_attribute=ROADVIEW
            let gyeongchun = c.line.code.starts_with("Kf");
            // Line 1 and the Gyeongui and Jungang mains keep to the ground. A
            // road bridge there spans the tracks unless they stand on a tall
            // viaduct. The overpass beside Sinimun station is one of them.
            let level = gyeongchun || c.line.code.starts_with("Kc") || c.line.code.starts_with("K1");
            let headroom = match bridge && !overpass && !upper {
                true if level => 10.5,
                true => 5.5,
                false => 9.1,
            };
            let maseok = gyeongchun && x == 31118. && z == -10086. && u == 31119. && v == -10112.;
            if maseok || gyeongchun && (11310. ..=11460.).contains(&x) && (-6188. ..=-6020.).contains(&z) {
                for p in &mut ends {
                    p.portal = Some(roof + if maseok { 4. } else { 5.65 });
                }
            } else if !gw && !teal_span(r) && roof >= js::max(a, b) + headroom && !spans_bore(c, r) && !spans_all(r) {
                // A road under a viaduct must not be promoted onto the tracks.
                for p in &mut ends {
                    p.cap = js::min(p.cap, roof - under(c));
                }
            } else if bridge || js::min(a, b) >= roof || js::min(a, b) >= roof - 4. && self.crosses(r) {
                let floor = roof
                    + if gyeyang {
                        4.2
                    } else if overpass || upper {
                        1.88
                    } else if teal_span(r) {
                        TEAL_DEPTH
                    } else {
                        0.86
                    };
                let spans = spans_bore(c, r);
                for p in &mut ends {
                    p.floor = js::max(p.floor, floor);
                    p.over = level && bridge || spans;
                }
            } else if !at_crossing(c, r) && over_bore(c, r) {
                // 굴 어귀 바로 뒤에서는 열린 선로 때문에 땅이 레일 높이까지 깎여 있다.
                // 길은 굴 밑이 아니라 위를 지난다(구파발 북쪽의 진관3로). 어귀 옆의 낮은 길이
                // 끌어내리지 못하게 한다.
                for p in &mut ends {
                    (p.floor, p.over) = (js::max(p.floor, roof + 0.86), true);
                }
            } else if !at_crossing(c, r) && self.crosses(r) {
                // A street that meets the line below its rails goes under it.
                for p in &mut ends {
                    p.cap = js::min(p.cap, roof - under(c));
                }
            }
        }
        // Over another road, on the ground or on a bridge of its own. 청담대교의 도로는 전철 위의 높이가 이미 정해져 있다.
        if bridge && !upper && ends.iter().all(|p| p.fixed.is_none()) {
            let up = storeys(r);
            let below = beneath(&self.roads, r).into_iter().map(|[x, z]| (self.ground)(x, z) + 0.29 + STOREY);
            let least = below.fold(f64::NEG_INFINITY, js::max);
            for (p, y) in ends.iter_mut().zip([a, b]) {
                p.floor = js::max(p.floor, js::max(least, if up > 0. { y + up * STOREY } else { least }));
            }
        }
        // The map leaves out tracks on viaducts and in tunnels, so a bridge
        // always passes over a side track. Surveyed decks keep their level.
        if bridge && ends.iter().all(|p| p.fixed.is_none()) {
            let bed = self.tracks.below((x + u) / 2., (z + v) / 2., w, length, -js::atan2(u - x, v - z));
            // Clear of the line of the player as well: below its viaduct, or
            // above both when little is missing.
            let level = match bed + OVER {
                y if roof == f64::NEG_INFINITY || y <= roof - under(c) || y >= roof + 0.86 => y,
                y if y >= roof - 3. && ends[0].cap == f64::INFINITY => roof + 0.86,
                _ => f64::NEG_INFINITY,
            };
            if bed != f64::NEG_INFINITY && level != f64::NEG_INFINITY {
                for p in &mut ends {
                    p.floor = js::max(p.floor, level);
                    p.over = true;
                }
            }
        }
        let below = self.tracks.cap(r);
        if let Some(cap) = below {
            for p in &mut ends {
                p.cap = js::min(p.cap, cap);
            }
        }
        let mut crossing = false;
        // A street on the ground meets a side track at a level crossing.
        if below.is_none() && !bridge && roof == f64::NEG_INFINITY && ends.iter().all(|p| p.fixed.is_none()) {
            let bed = self.tracks.crossed(r);
            if bed != f64::NEG_INFINITY {
                crossing = true;
                for p in &mut ends {
                    (p.fixed, p.cap, p.base) = (Some(bed + FLUSH), bed + FLUSH, bed + FLUSH);
                }
            }
        }
        if w >= 6. || bridge || roof != f64::NEG_INFINITY {
            ends.iter_mut().for_each(|p| p.local = false);
        }
        // Ease the climb where the narrow field lane levels off at the T.
        let crest = w == 5. && (31100. ..=31135.).contains(&x) && (-10140. ..=-10025.).contains(&z) && c.line.code.starts_with("Kf");
        let rate = if freeway {
            0.055
        } else if bridge || w >= 12. || crest {
            0.07
        } else if w >= 6. && !steep(r) {
            0.085
        } else {
            0.115
        };
        Edge { initial: Grade { a, b, upper, overpass, roof }, ends, drop: length * rate, crossing }
    }
    /// 철길 밑의 지하차도. 레일과 옆 선로에서 버스와 천장이 들어갈 만큼 내려간다.
    fn beneath_rails(&self, r: &Road, roof: f64) -> Edge {
        // 천장과 그 위의 흙에 더 내줄 깊이. 어림이다.
        const MORE: f64 = 0.55;
        // 구목포지하차도에서 서동탄 상행은 하행보다 0.21 m 낮다. `lower_track`이 보는 0.4 m가 안 되어 도로가 0.07 m 모자랐다.
        // 여유 5 cm를 더한 셈이다.
        const GUMOKPO: (&str, f64, f64) = ("K1D", 900046., 0.12);
        // 버스가 지나지 못하는 낮은 굴은 그만큼 얕다.
        let more = MORE - (LOW - headroom(r));
        let length = r.length();
        let (x, z, turn) = ((r.x + r.u) / 2., (r.z + r.v) / 2., -js::atan2(r.u - r.x, r.v - r.z));
        let bed = self.tracks.below(x, z, r.width, length, turn);
        let mut cap = f64::INFINITY;
        if roof != f64::NEG_INFINITY {
            // 두 선로의 높이가 다르면 낮은 쪽에 맞춘다. 높은 쪽에 맞추면 지붕이 낮은 선로의 자갈까지 올라온다.
            let low = self.tracks.lower(x, z, r.width, length, turn).unwrap_or(roof);
            cap = js::min(roof, low) - under(&self.course) - more;
            if self.course.line.code == GUMOKPO.0 && r.salt == GUMOKPO.1 {
                cap -= GUMOKPO.2;
            }
        }
        if bed != f64::NEG_INFINITY {
            cap = js::min(cap, bed - DOWN - more);
        }
        cap = js::min(cap, self.tracks.over_bore(r, headroom(r), bed));
        let level = |x: f64, z: f64| mouth_level(&*self.ground, r, x, z).unwrap_or(0.);
        let (a, b) = (level(r.x, r.z), level(r.u, r.v));
        let ends = [a, b].map(|y| Point { local: false, base: y, cap, ..Point::default() });
        Edge { initial: Grade { a: js::min(a, cap), b: js::min(b, cap), upper: false, overpass: false, roof }, ends, drop: length * climb(r), crossing: false }
    }
    /// The roads near the line, each once, in a fixed order: bridges far
    /// from the track first, then the cells along it.
    fn nearby(&self) -> Vec<RoadId> {
        let (c, roads) = (&*self.course, &*self.roads);
        let mut cells: Vec<Cell> = vec![];
        let mut bridges: Vec<Cell> = vec![];
        if c.length > 0. {
            // Only 5x5 cells are rendered at street level. Include a one-cell
            // margin for camera offsets and ramps beyond the visible boundary.
            let (mut near, mut far) = (HashSet::new(), HashSet::new());
            let mut last = None;
            for step in 0..=(c.length / 50.) as usize {
                let d = step as f64 * 50.;
                if c.tunnel(d) {
                    continue;
                }
                let p = c.frame(d);
                let here = ((p.x / 250.).floor() as i32, (p.z / 250.).floor() as i32);
                if last.replace(here) == Some(here) {
                    continue;
                }
                let around = |r: i32, seen: &mut HashSet<Cell>, list: &mut Vec<Cell>| {
                    for i in here.0 - r..=here.0 + r {
                        for j in here.1 - r..=here.1 + r {
                            if seen.insert((i, j)) {
                                list.push((i, j));
                            }
                        }
                    }
                };
                around(3, &mut near, &mut cells);
                around(9, &mut far, &mut bridges);
            }
            bridges.retain(|cell| !near.contains(cell));
        } else {
            cells.extend(roads.cells());
            cells.sort_unstable();
        }
        let far = bridges.into_iter().flat_map(|cell| roads.cell(cell)).filter(|id| roads[*id].bridge && roads[*id].width >= 7.);
        let near = cells.into_iter().flat_map(|cell| roads.corrected(cell)).filter(|id| !roads[*id].is_campus());
        far.chain(near).collect()
    }
    fn solve(&mut self) {
        let ids = self.nearby();
        let mut edges: Vec<Edge> = ids.par_iter().map(|id| self.edge(&self.roads[*id])).collect();
        let crossed = ids.par_iter().zip(&edges).filter(|(_, edge)| edge.crossing);
        let over = ids.par_iter().filter(|id| buried(&self.roads[**id])).flat_map_iter(|id| self.tracks.held_over(&self.roads[*id]));
        self.crossings = crossed.flat_map_iter(|(id, _)| self.tracks.held(&self.roads[*id])).chain(over).map(|([x, z], y)| (node(x, z), y)).collect();
        let mut loose = unjoined(&self.roads, &ids);
        for (edge, drop) in edges.iter_mut().zip(level_junctions(&self.roads, &ids, &loose)) {
            edge.drop = js::min(edge.drop, js::max(drop, edge.drop - LOSS));
        }
        let twins = abreast(&self.roads, &ids);
        for n in forked(&self.roads, &ids, &twins) {
            edges[n].drop = 0.;
        }
        loose.extend(facing_ends(&self.roads, &ids));
        self.settle(&ids, &edges, &loose);
        // Ramps show only now where they lie low over a side track.
        let lifts: Vec<Option<f64>> = ids
            .par_iter()
            .zip(&edges)
            .map(|(id, edge)| {
                let g = self.solved[id];
                let free = edge.initial.roof == f64::NEG_INFINITY && edge.ends.iter().all(|p| p.fixed.is_none());
                free.then(|| self.tracks.lift(&self.roads[*id], (g.a + g.b) / 2.)).flatten()
            })
            .collect();
        let tilts: Vec<f64> = ids.iter().zip(&edges).map(|(id, edge)| self.tilt(&self.roads[*id], edge, self.solved[id])).collect();
        let sinks = sinks(self, &ids);
        let mends = self.mends(&ids, &edges);
        if lifts.iter().chain(&sinks).all(Option::is_none) && tilts.iter().all(|y| *y == 0.) && mends.iter().all(Option::is_none) {
            return self.uncover(&ids, &mut edges, &loose);
        }
        let lowered = |n: &usize| matches!(mends[*n], Some(Mend::Under(_)));
        let lowered: Vec<&Road> = (0..ids.len()).filter(lowered).map(|n| &self.roads[ids[n]]).collect();
        part(&self.roads, &ids, &lowered, &mut loose);
        for (edge, mend) in edges.iter_mut().zip(mends) {
            for p in &mut edge.ends {
                match mend {
                    Some(Mend::Over(y)) => (p.floor, p.over) = (js::max(p.floor, y), true),
                    Some(Mend::Under(y)) => p.cap = js::min(p.cap, y),
                    None => {}
                }
            }
        }
        for (((edge, lift), tilt), sink) in edges.iter_mut().zip(lifts).zip(tilts).zip(sinks) {
            if let Some(y) = sink {
                edge.ends.iter_mut().for_each(|p| p.cap = js::min(p.cap, y));
            }
            if tilt > 0. {
                edge.ends.iter_mut().for_each(|p| p.cap -= tilt);
            }
            if let Some(y) = lift {
                for p in &mut edge.ends {
                    (p.floor, p.over) = (js::max(p.floor, y), true);
                }
            }
        }
        self.settle(&ids, &edges, &loose);
        self.uncover(&ids, &mut edges, &loose);
    }
    /// 지붕이 길 위로 드러난 지하차도를 그만큼 내린다. 한 토막이 내려가면 이웃도 따라 내려가 다른 곳이 드러날 수 있어
    /// 몇 번 되풀이한다. 1호선이 아닌 노선에서 이촌로는 뺀다. 더 내려갈 근거를 찾지 못했다. 끝나면 `trenches`는 마지막에 푼
    /// 높이에서 찾은 것이다.
    fn uncover(&mut self, ids: &[RoadId], edges: &mut [Edge], loose: &[([(usize, usize); 2], f64)]) {
        const ICHON: f64 = 900070.;
        if crate::material::WEB_LOOK {
            self.trenches = trenches(self, ids);
            return;
        }
        let first = self.course.line.code.starts_with("K1");
        for _ in 0..4 {
            self.trenches = trenches(self, ids);
            let mut deeper = uncovered(self);
            deeper.retain(|id, _| first || self.roads[*id].salt != ICHON);
            if deeper.is_empty() {
                return;
            }
            for (id, edge) in ids.iter().zip(&mut *edges) {
                let Some(more) = deeper.get(id) else { continue };
                let g = self.solved[id];
                for (p, y) in edge.ends.iter_mut().zip([g.a, g.b]) {
                    p.cap = js::min(p.cap, y - more);
                }
            }
            self.settle(ids, edges, loose);
        }
        // 마지막으로 내린 높이에서는 아직 찾지 않았다.
        self.trenches = trenches(self, ids);
    }
    /// How much lower a sloping road under the line has to lie: the roof of a
    /// bus reaches past its axles, so on a slope one end of it stands higher.
    fn tilt(&self, r: &Road, edge: &Edge, g: Grade) -> f64 {
        let cap = edge.initial.roof - under(&self.course);
        let held = edge.ends.iter().all(|p| p.fixed.is_none() && p.cap == cap);
        let lean = (g.b - g.a).abs() / js::max(r.length(), 1.) * ROOF_END - ROOF_ROOM;
        match held && r.width >= 6. && js::max(g.a, g.b) > cap - lean {
            true => js::max(0., lean),
            false => 0.,
        }
    }
    /// `loose`: ends of roads that meet without sharing a node. They keep to
    /// one level like the rest of the junction.
    fn settle(&mut self, ids: &[RoadId], edges: &[Edge], loose: &[([(usize, usize); 2], f64)]) {
        let mut names: HashMap<Node, u32> = HashMap::with_capacity(ids.len() * 2);
        let mut points: Vec<Point> = vec![];
        let mut ends: Vec<[u32; 2]> = Vec::with_capacity(ids.len());
        for (id, edge) in ids.iter().zip(edges) {
            let r = &self.roads[*id];
            ends.push([0, 1].map(|i| {
                let at = if i == 0 { node(r.x, r.z) } else { node(r.u, r.v) };
                *names.entry(at).or_insert_with(|| {
                    points.push(Point::default());
                    points.len() as u32 - 1
                })
            }));
            let [first, last] = ends[ends.len() - 1].map(|i| i as usize);
            for (i, e) in [first, last].into_iter().zip(&edge.ends) {
                let p = &mut points[i];
                p.local &= e.local;
                p.over |= e.over;
                p.base = js::max(p.base, e.base);
                p.floor = js::max(p.floor, e.floor);
                if e.fixed.is_some() {
                    p.fixed = e.fixed;
                }
                p.cap = js::min(p.cap, e.cap);
            }
            if edge.ends[0].portal.is_some() {
                // Both ends share the level of the portal.
                for (i, e) in [first, last].into_iter().zip(&edge.ends) {
                    let top = js::max(points[i].fixed.unwrap_or(f64::NEG_INFINITY), e.portal.unwrap());
                    points[i].fixed = Some(top);
                    points[i].cap = top;
                }
            }
        }
        // Neighbours of a point in the order of the roads.
        let mut pairs: Vec<([u32; 2], f64)> = ends.iter().zip(edges).map(|(e, edge)| (*e, edge.drop)).collect();
        pairs.extend(loose.iter().map(|(at, gap)| (at.map(|(n, end)| ends[n][end]), gap * 0.015)));
        let links = Links::new(points.len(), &pairs);
        // Solve the two grade envelopes across the connected roads. Carry
        // ceilings down from underpasses first, then extend each climb from
        // the high end so it can never displace that ceiling further away.
        for p in &mut points {
            // Local streets contour the hillside. A full arterial fill here
            // creates a false viaduct across every low point in a village.
            p.cap = js::min(p.cap, js::max(js::max(3., p.base), p.floor) + if p.local { 0.5 } else { 11. });
            if p.over {
                p.cap = js::max(p.cap, p.floor);
            }
        }
        links.spread(|to, from, drop| {
            let limit = points[from].cap + drop;
            let limit = if points[to].over { js::max(limit, points[to].floor) } else { limit };
            let lower = points[to].cap > limit;
            if lower {
                points[to].cap = limit;
            }
            lower
        });
        for p in &mut points {
            p.y = p.fixed.unwrap_or_else(|| js::min(p.cap, js::max(p.base, p.floor)));
        }
        links.spread(|to, from, drop| {
            let limit = points[from].y - drop;
            let higher = points[to].fixed.is_none() && points[to].y < limit;
            if higher {
                points[to].y = limit;
            }
            higher
        });
        // Ease slope changes at shared nodes. Move at most halfway to a
        // feasible neighbour average so that moving both ends together
        // cannot exceed the grade limit. Keep surveyed deck anchors fixed.
        let eased: Vec<f64> = (0..points.len())
            .into_par_iter()
            .map(|i| {
                let p = &points[i];
                let near = links.of(i);
                if p.fixed.is_some() || near.len() < 2 {
                    return p.y;
                }
                let (mut lo, mut hi, mut sum, mut weight) = (p.floor, p.cap, 0., 0.);
                for &(to, drop) in near {
                    let y = points[to as usize].y;
                    lo = js::max(lo, y - drop);
                    hi = js::min(hi, y + drop);
                    let w = 1. / js::max(0.05, drop);
                    sum += w * y;
                    weight += w;
                }
                if lo < hi {
                    0.5 * (p.y + js::min(hi, js::max(lo, sum / weight)))
                } else {
                    p.y
                }
            })
            .collect();
        for ((id, edge), [first, last]) in ids.iter().zip(edges).zip(ends) {
            self.solved.insert(*id, Grade { a: eased[first as usize], b: eased[last as usize], ..edge.initial });
        }
        self.heights = names.into_iter().map(|(at, i)| (at, eased[i as usize])).collect();
        // Every block a solved road can reach.
        let mut blocks = HashSet::new();
        for id in ids {
            let (i, j) = self.roads[*id].cell();
            for x in [i as f64 * 250. - 96., i as f64 * 250. + 346.] {
                for z in [j as f64 * 250. - 96., j as f64 * 250. + 346.] {
                    blocks.insert(((x / BLOCK).floor() as i32, (z / BLOCK).floor() as i32));
                }
            }
        }
        self.cuts = blocks.into_iter().map(|b| (b, OnceLock::new())).collect();
    }
    /// The levels of a road before the network is solved.
    pub fn original(&self, road: &Road) -> Grade {
        self.edge(road).initial
    }
    /// The levels of a road near the line.
    pub fn known(&self, id: RoadId) -> Option<Grade> {
        self.solved.get(&self.roads.correct(id)).copied()
    }
    /// 높이를 푼 지하차도의 토막. 옹벽을 파지 않고 땅 위에 놓인 것도 든다.
    pub fn bored(&self) -> Vec<RoadId> {
        let mut ids: Vec<_> = self.solved.keys().copied().filter(|id| buried(&self.roads[*id])).collect();
        ids.sort_unstable();
        ids
    }
    pub fn known_height(&self, x: f64, z: f64) -> Option<f64> {
        self.heights.get(&node(x, z)).copied()
    }
    /// 건널목을 지나는 측선의 마디라면 그 노반의 높이. 아니면 -∞.
    pub fn crossing_bed(&self, x: f64, z: f64) -> f64 {
        self.crossings.get(&node(x, z)).copied().unwrap_or(f64::NEG_INFINITY)
    }
    /// The levels of any road. Beyond the solved cells it meets the solved
    /// network where they share a node.
    pub fn profile(&self, id: RoadId) -> Grade {
        self.known(id).unwrap_or_else(|| {
            let r = &self.roads[id];
            let g = self.original(r);
            Grade { a: self.known_height(r.x, r.z).unwrap_or(g.a), b: self.known_height(r.u, r.v).unwrap_or(g.b), ..g }
        })
    }
    /// 그릴 높이. 굴 위라 풀이에 들지 않은 골목은 끝마다 `lane_end`까지 올린다. 그 밖의 길은 `profile`과 같다.
    pub fn drawn(&self, id: RoadId) -> Grade {
        let g = self.profile(id);
        if crate::material::WEB_LOOK || plain_halls() || !self.is_lane(id) {
            return g;
        }
        let r = &self.roads[id];
        Grade { a: js::max(g.a, self.lane_end(r.x, r.z)), b: js::max(g.b, self.lane_end(r.u, r.v)), ..g }
    }
    /// 풀이에 들지 않은, 땅에 놓이는 폭 6 m 미만의 길.
    fn is_lane(&self, id: RoadId) -> bool {
        let r = &self.roads[id];
        r.width < 6. && !r.bridge && !r.freeway && r.kind == RoadKind::Mapped && r.lift == [0.; 2] && r.length() >= 1. && self.known(id).is_none()
    }
    /// 골목의 끝이 놓일 높이. 올리지 않을 곳은 -∞.
    ///
    /// 지하역의 둘레는 도로를 풀지 않아 마디의 높이를 맞추지 않고 땅도 깎지 않는다. 큰길은 둘레의 높은 쪽에, 골목은
    /// 표고에 7 cm만 얹어 놓이므로 골목의 어귀가 큰길 밑으로 꺼지고, 32 m 삼각형으로 그린 땅이 골목을 덮었다. 마두역 앞
    /// 강석로의 어귀에서는 횡단보도가 0.7 m 낮고 골목이 세모로만 드러났다(셈).
    fn lane_end(&self, x: f64, z: f64) -> f64 {
        /// 표고 위로 올리는 한도와, 출구의 계단 앞이라 그대로 두는 거리. 둘 다 추정이다.
        const MOST: f64 = 0.5;
        const EXIT: f64 = 15.;
        /// 토막의 가운데가 이 안에 든다. 토막은 48 m쯤까지다.
        const REACH: f64 = 30.;
        if self.known_height(x, z).is_some() || to_entrance(x, z) < EXIT {
            return f64::NEG_INFINITY;
        }
        let cells = |v: f64| ((v - REACH) / 250.).floor() as i32..=((v + REACH) / 250.).floor() as i32;
        let (mut street, mut short) = (f64::NEG_INFINITY, 0.);
        for id in cells(x).flat_map(|i| cells(z).map(move |j| (i, j))).flat_map(|cell| self.roads.corrected(cell)) {
            let r = &self.roads[id];
            if self.is_lane(id) {
                if [node(r.x, r.z), node(r.u, r.v)].contains(&node(x, z)) {
                    short = js::max(short, self.under_soil(r, self.profile(id)));
                }
                continue;
            }
            let length = r.length();
            if r.width < 6. || r.bridge || r.freeway || r.is_campus() || buried(r) || length < 1. {
                continue;
            }
            // 큰길의 가운데에서 갈라진 골목은 첫 토막의 끝도 아직 큰길 안일 수 있다.
            let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
            let (t, q) = ((x - r.x) * dx + (z - r.z) * dz, (z - r.z) * dx - (x - r.x) * dz);
            if (-0.5..=length + 0.5).contains(&t) && js::abs(q) < r.width / 2. {
                let g = self.profile(id);
                if !g.blocked() {
                    street = js::max(street, g.a + (g.b - g.a) * js::max(0., js::min(1., t / length)));
                }
            }
        }
        // 폭 6 m 미만은 모두 같은 높이에 놓인다.
        let own = road_level(&*self.ground, x, z, 5., &self.course) + short;
        js::min(js::max(street, own), (self.ground)(x, z) + MOST)
    }
    /// 그려진 땅 위로 드러나려면 이 길을 얼마나 올려야 하는가.
    fn under_soil(&self, r: &Road, g: Grade) -> f64 {
        /// 땅에서 띄울 틈과, 길 가장자리 밖으로 더 보는 폭. 추정이다.
        const ABOVE: f64 = 0.02;
        const BESIDE: f64 = 0.1;
        let length = r.length();
        let soil = |k: i32, l: i32| {
            let (x, z) = (f64::from(k) * 32., f64::from(l) * 32.);
            self.cut(x, z, (self.ground)(x, z))
        };
        let short = footprint(r, length, BESIDE).into_iter().map(|(x, z, corners)| {
            let t = ((x - r.x) * (r.u - r.x) + (z - r.z) * (r.v - r.z)) / (length * length);
            let land = corners.iter().filter(|c| c.2 > 0.).map(|&(k, l, part)| part * soil(k, l)).sum::<f64>();
            land + ABOVE - (g.a + (g.b - g.a) * t)
        });
        short.fold(0., js::max)
    }
    /// A tilted road over the 32 m terrain triangles may intersect the
    /// high side even with both endpoints above the sampled DEM. Lower the
    /// corners of a triangle no further than the road on it asks for, and
    /// never lift terrain to a deck. Carrying the slope of a short ramp on to
    /// corners 30 m away dug trenches of 3 to 4 m beside the streets.
    ///
    /// 거친 땅의 높은 쪽에 맞춘 길은 둘레의 땅보다 1~2 m 높아, 역 앞의 차도가 회색 벽 위에 올라앉았다(안양역 앞).
    /// 모든 길이 허락하는 만큼 그 밑의 땅을 돋운다. 다리와 고가로 오르는 길만 지나는 곳은 그대로 둔다.
    fn block(&self, u: i32, v: i32) -> Cuts {
        let mut cuts: Cuts = Box::new([f64::INFINITY; NODES * NODES]);
        // Vertices under a street that lies on the ground.
        let mut street = [false; NODES * NODES];
        let (left, top) = (u * NODES as i32, v * NODES as i32);
        // The terrain at the corners of the block and of the triangles around it.
        const WIDE: usize = NODES + 2;
        // Cache the bank floor with each ground level, including the one-cell border.
        let mut levels = vec![(f64::NAN, f64::NEG_INFINITY); WIDE * WIDE];
        // Include roads in the adjoining cell.
        let cells = |n: i32| {
            let edge = n as f64 * BLOCK;
            ((edge - 96.) / 250.).floor() as i32..=((edge + 1120.) / 250.).floor() as i32
        };
        for id in cells(u).flat_map(|i| cells(v).map(move |j| (i, j))).flat_map(|cell| self.roads.corrected(cell)) {
            let Some(grade) = self.solved.get(&id) else { continue };
            if grade.blocked() || self.trenches.contains_key(&id) {
                continue;
            }
            let r = &self.roads[id];
            let length = r.length();
            if length < 1. {
                continue;
            }
            let low = !r.bridge && !r.freeway && r.lift == [0.; 2];
            for (px, pz, corners) in footprint(r, length, FOOTWAY) {
                let t = ((px - r.x) * (r.u - r.x) + (pz - r.z) * (r.v - r.z)) / (length * length);
                let y = grade.a + (grade.b - grade.a) * t - 0.12;
                let inside = |k: i32, l: i32| (0..NODES as i32).contains(&(k - left)) && (0..NODES as i32).contains(&(l - top));
                if !corners.iter().any(|&(k, l, part)| part > 0. && inside(k, l)) {
                    continue;
                }
                let nodes = corners.map(|(k, l, _)| {
                    // One corner lies in the block, so the others are at most one step away.
                    let level = &mut levels[(k - left + 1) as usize * WIDE + (l - top + 1) as usize];
                    if level.0.is_nan() {
                        let (x, z) = (k as f64 * 32., l as f64 * 32.);
                        level.0 = (self.ground)(x, z);
                        if !crate::material::WEB_LOOK && super::streams::has_levee(x, z) {
                            level.1 = super::streams::levee(x, z).unwrap_or(f64::NEG_INFINITY);
                        }
                    }
                    *level
                });
                let limits = cut_triangle(corners.map(|c| c.2), nodes.map(|n| n.0), nodes.map(|n| n.1), y);
                for (&(k, l, part), limit) in corners.iter().zip(limits) {
                    if part > 0. && inside(k, l) {
                        let at = (k - left) as usize * NODES + (l - top) as usize;
                        street[at] |= low;
                        let cut = &mut cuts[at];
                        *cut = js::min(*cut, limit);
                    }
                }
            }
        }
        for (at, cut) in cuts.iter_mut().enumerate().filter(|(_, cut)| cut.is_finite()) {
            let (k, l) = (left + (at / NODES) as i32, top + (at % NODES) as i32);
            let base = (self.ground)(k as f64 * 32., l as f64 * 32.);
            if *cut > base {
                let rise = if street[at] && !plain_halls() { filled(*cut - base) } else { 0. };
                *cut = if rise > 0.02 && self.may_fill(k as f64 * 32., l as f64 * 32., base, rise) { base + rise } else { f64::INFINITY };
            }
        }
        cuts
    }
    /// 이 격자점의 땅 `base`를 `rise`만큼 돋워도 선로에 닿지 않는가. 점이 움직이는 삼각형은 32 m까지 닿는다. 고가 밑과
    /// 굴 위는 괜찮다. 측선은 땅에 놓이므로 그 둘레의 땅은 건드리지 않는다.
    fn may_fill(&self, x: f64, z: f64, base: f64, rise: f64) -> bool {
        const AROUND: f64 = 66.;
        // 역 앞 광장의 바닥은 거친 땅과 따로 평평하게 깔린다. 그 둘레의 격자점 하나만 돋우면 풀 덮인 뿔이 바닥을
        // 뚫고 선다(안양역 앞 로터리). 거리는 어림이다.
        const SQUARE: f64 = 50.;
        if to_entrance(x, z) < SQUARE {
            return false;
        }
        let c = &*self.course;
        let roof = (self.clearance)(x, z, AROUND, AROUND, 0.);
        let below = || roof < base - 3. && project(c, x, z).is_none_or(|d| c.tunnel(d));
        (roof == f64::NEG_INFINITY || base + rise < roof - under(c) || below()) && self.tracks.below(x, z, AROUND, AROUND, 0.) == f64::NEG_INFINITY
    }
    /// The terrain level at a 32 m vertex, lowered or filled up under the roads.
    pub fn cut(&self, x: f64, z: f64, base: f64) -> f64 {
        let mut base = base;
        // Restore the field flattened by the coarse portal cut. Follow the
        // lane's maximum grade to either side, keeping the mouth exposed.
        // The same road ceiling as elsewhere trims the 32 m triangles.
        if js::abs(x - 31119.) < 180. && js::abs(z + 10100.) < 180. && self.course.line.code.starts_with("Kf") {
            let field = 95.5 - 0.13 * js::max(0., js::hypot(&[x - 31119., z + 10100.]) - 30.);
            let (dx, dz) = (x - 31167., z + 10131.);
            let (across, inside) = (js::abs(0.588 * dx + 0.809 * dz), 0.588 * dz - 0.809 * dx);
            let mouth = 76. + 0.84 * js::max(0., js::max(across, inside) - 12.);
            base = js::max(base, js::min(field, mouth));
        }
        let (i, j) = ((x / 32.) as i32, (z / 32.) as i32);
        let vertex = i as f64 * 32. == x && j as f64 * 32. == z;
        let (u, v) = (i.div_euclid(NODES as i32), j.div_euclid(NODES as i32));
        let carved = match self.cuts.get(&(u, v)) {
            Some(block) if vertex => {
                let (a, b) = (i.rem_euclid(NODES as i32) as usize, j.rem_euclid(NODES as i32) as usize);
                let level = block.get_or_init(|| self.block(u, v))[a * NODES + b];
                // 강바닥처럼 따로 높이를 정한 땅은 돋우지 않는다.
                let own = base != (self.ground)(x, z);
                if level.is_infinite() || level > base && own { base } else { level }
            }
            _ => base,
        };
        // Do not extend the adjacent hillside's street grade below the
        // six level Oksu apron vertices. It cuts a false trench up to 4 m
        // deep through the steps and through Hallimmal-gil itself.
        if (3456. ..=3520.).contains(&x) && (2688. ..=2752.).contains(&z) {
            let line = &*self.course.line.code;
            if x <= 3488. && (line == "K3" || line == "Kc") {
                return js::min(base, 13.14);
            }
            // The Line 3 cut reaches the east end of the street in two cells.
            if x == 3520. && z >= 2720. && line == "K3" {
                return js::max(carved, 12.45);
            }
        }
        carved
    }
}

/// Beside the lanes the pavement needs room too.
/// 넓은 길과 만나는 토막이 그 길의 가장자리에서 어긋나도 되는 높이. 토막은 곧은 비탈이라
/// 가파르면 끝이 가로지르는 길 위로 판처럼 튀어나온다(회기역 앞 이문로).
const STEP_UP: f64 = 0.15;
/// 그러느라 교차로에 넘기는 높이의 한도.
const LOSS: f64 = 1.5;
/// 첫 끝이 다른 끝보다 `o`에 가까운가.
fn near_end(r: &Road, o: &Road) -> bool {
    let (x, z) = ((o.x + o.u) / 2., (o.z + o.v) / 2.);
    js::hypot(&[r.x - x, r.z - z]) < js::hypot(&[r.u - x, r.v - z])
}
/// 나란히 겹친 두 굴(`doubled`)의 토막: 차례와, 두 토막이 같은 쪽으로 적혀 있는가.
fn abreast(roads: &RoadNetwork, ids: &[RoadId]) -> Vec<([usize; 2], bool)> {
    /// 한 토막은 40 m쯤이라 첫 끝이 이보다 멀면 겹치지 않는다.
    const FAR: f64 = 120.;
    if crate::material::WEB_LOOK {
        return vec![];
    }
    let bores: Vec<(usize, &Road)> = ids.iter().map(|id| &roads[*id]).enumerate().filter(|(_, r)| buried(r)).collect();
    let mut out = vec![];
    for (i, &(n, r)) in bores.iter().enumerate() {
        for &(m, o) in &bores[i + 1..] {
            if js::abs(r.x - o.x) < FAR && js::abs(r.z - o.z) < FAR && (doubled(r, o) || doubled(o, r)) {
                out.push(([n, m], (r.u - r.x) * (o.u - o.x) + (r.v - r.z) * (o.v - o.z) > 0.));
            }
        }
    }
    out
}
/// 차도가 겹친 두 굴에서 마주 보는 끝의 짝: (차례, 끝)과 0. 높이를 한 값으로 묶는다. 굴마다 제 위의 선로와 제 어귀에서 잰 높이로 두면
/// 한 차도 위에 턱이 섰다(양원역 남쪽, 농심로, 강변북로, 숙곡지하차도, 봉영로). 묶인 끝은 낮은 쪽의 한도를 따르므로 어느 굴도 제 위의
/// 선로에 더 다가가지 않는다. 마디는 `underpass.rs`의 `pair_nodes`가 미리 맞추어 둔다.
///
/// 어귀에서 나란히 이어지는 두 길도 끝이 마주 보는 동안은 묶는다. 답십리굴다리의 서쪽에서는 폭 14 m의 길 위에 겹친 폭 7 m의 길이 저마다의
/// 비탈로 올라 0.4 m 어긋났다(셈).
fn facing_ends(roads: &RoadNetwork, ids: &[RoadId]) -> Vec<([(usize, usize); 2], f64)> {
    /// 나눈 마디는 0.1 m로 반올림한다.
    const NEAR: f64 = FACING + 0.1;
    /// 이만큼 떨어진 두 끝은 방향이 달라도 한 자리다(답십리 서쪽의 (5920, -1260.1)과 (5920, -1260)).
    const SAME: f64 = 1.;
    if crate::material::WEB_LOOK {
        return vec![];
    }
    let road = |n: usize| &roads[ids[n]];
    let place = |(n, i): (usize, usize)| {
        let r = road(n);
        if i == 0 { [r.x, r.z] } else { [r.u, r.v] }
    };
    let key = |end: (usize, usize)| {
        let [x, z] = place(end);
        node(x, z)
    };
    // 한 길의 끝이 다른 길의 끝과 마주 보는가.
    let faced = |a: (usize, usize), b: (usize, usize)| {
        let o = road(b.0);
        let at = if b.1 == 0 { 0. } else { o.length() };
        facing(road(a.0), o, place(a)).is_some_and(|t| js::abs(t - at) <= NEAR)
    };
    let (mut out, mut open, mut seen) = (vec![], vec![], HashSet::new());
    let mut tie = |a: (usize, usize), b: (usize, usize), open: &mut Vec<[Node; 2]>| {
        let (p, q) = (key(a), key(b));
        if p != q && seen.insert([p.min(q), p.max(q)]) {
            out.push(([a, b], 0.));
            open.push([p, q]);
        }
    };
    let bores: Vec<usize> = (0..ids.len()).filter(|n| buried(road(*n))).collect();
    for &n in &bores {
        for &m in &bores {
            for (a, b) in [(0, 0), (0, 1), (1, 0), (1, 1)].map(|(i, j)| ((n, i), (m, j))) {
                if faced(a, b) {
                    tie(a, b, &mut open);
                }
            }
        }
    }
    if open.is_empty() {
        return vec![];
    }
    let mut leads: HashMap<Node, Vec<(usize, usize)>> = HashMap::new();
    for n in 0..ids.len() {
        let r = road(n);
        if !buried(r) && !r.bridge && r.chained && r.width >= 6. && r.length() >= 1. {
            (0..2).for_each(|i| leads.entry(key((n, i))).or_default().push((n, i)));
        }
    }
    while let Some([p, q]) = open.pop() {
        let (Some(own), Some(far)) = (leads.get(&p), leads.get(&q)) else { continue };
        for &(n, i) in own {
            for &(m, j) in far.iter().filter(|(m, _)| road(*m).salt != road(n).salt) {
                let (a, b) = ((n, 1 - i), (m, 1 - j));
                let ([x, z], [u, v], [s, t], [k, l]) = (place((n, i)), place(a), place((m, j)), place(b));
                let along = (u - x) * (k - s) + (v - z) * (l - t) > 0.;
                if along && (js::hypot(&[u - k, v - l]) < SAME || faced(a, b) || faced(b, a)) {
                    tie(a, b, &mut open);
                }
            }
        }
    }
    out
}
/// 한 마디에서 갈라져 겹친 두 굴의 어귀로 가는 짧은 길들. 저마다 비탈지면 두 길이 겹친 자리에 쐐기 모양의 턱이 서므로 평평하게
/// 둔다. 비탈은 갈라지기 앞의 길이 맡는다.
fn forked(roads: &RoadNetwork, ids: &[RoadId], twins: &[([usize; 2], bool)]) -> Vec<usize> {
    /// 이보다 긴 길은 갈라진 뒤에 겹치지 않는 데가 많다. 어림이다.
    const SHORT: f64 = 12.;
    let ends = |n: usize| {
        let r = &roads[ids[n]];
        [node(r.x, r.z), node(r.u, r.v)]
    };
    let mut leads: HashMap<Node, Vec<(usize, Node)>> = HashMap::new();
    if !twins.is_empty() {
        for n in 0..ids.len() {
            let (r, [a, b]) = (&roads[ids[n]], ends(n));
            if !buried(r) && !r.bridge && r.length() <= SHORT {
                leads.entry(a).or_default().push((n, b));
                leads.entry(b).or_default().push((n, a));
            }
        }
    }
    let mut out = vec![];
    for &([n, m], along) in twins {
        for i in 0..2 {
            let (Some(own), Some(far)) = (leads.get(&ends(n)[i]), leads.get(&ends(m)[if along { i } else { 1 - i }])) else { continue };
            for (a, fork) in own {
                for (b, _) in far.iter().filter(|(b, to)| b != a && to == fork) {
                    out.extend([*a, *b]);
                }
            }
        }
    }
    out
}
/// 토막마다 교차로를 평평하게 두려면 넘지 말아야 할 높이차. 넓은 길과 만나지 않으면 ∞.
fn level_junctions(roads: &RoadNetwork, ids: &[RoadId], loose: &[([(usize, usize); 2], f64)]) -> Vec<f64> {
    let mut meets: HashMap<Node, Vec<usize>> = HashMap::new();
    for (n, id) in ids.iter().enumerate() {
        let r = &roads[*id];
        meets.entry(node(r.x, r.z)).or_default().push(n);
        meets.entry(node(r.u, r.v)).or_default().push(n);
    }
    let mut out = vec![f64::INFINITY; ids.len()];
    let mut join = |n: usize, m: usize| {
        let (r, o) = (&roads[ids[n]], &roads[ids[m]]);
        let (l, k) = (r.length(), o.length());
        if n == m || l < 1. || k < 1. || o.width < 10. || r.width < 6. {
            return;
        }
        let sine = js::abs((r.u - r.x) * (o.v - o.z) - (r.v - r.z) * (o.u - o.x)) / (l * k);
        if sine <= 0.6 {
            return;
        }
        // 비스듬히 만나면 이 길의 한쪽 가장자리가 더 멀리까지 겹친다.
        let reach = (o.width / 2. + r.width / 2. * js::sqrt(1. - js::min(1., sine * sine))) / sine;
        let ends = [node(o.x, o.z), node(o.u, o.v)];
        let begin = ends.contains(&node(r.x, r.z)) || !ends.contains(&node(r.u, r.v)) && near_end(r, o);
        // 토막이 짧으면 같은 길의 다음 토막까지 이어진다.
        let (mut at, mut from, mut left) = (n, begin, reach);
        for _ in 0..6 {
            let r = &roads[ids[at]];
            let l = r.length();
            out[at] = js::min(out[at], STEP_UP / reach * l);
            left -= l;
            let end = if from { node(r.u, r.v) } else { node(r.x, r.z) };
            let next = meets[&end].iter().copied().find(|k| *k != at && roads[ids[*k]].salt == r.salt && r.salt != 0.);
            let Some(next) = next.filter(|_| left > 1.) else { break };
            let o = &roads[ids[next]];
            (at, from) = (next, node(o.x, o.z) == end);
        }
    };
    for list in meets.values() {
        for &n in list {
            for &m in list {
                join(n, m);
            }
        }
    }
    for ([(n, _), (m, _)], _) in loose {
        join(*n, *m);
        join(*m, *n);
    }
    out
}

/// 도로 바로 밑의 높이 `y`에 맞춰 삼각형의 세 꼭짓점을 얼마나 깎을지 정한다.
/// 중랑천 둑의 낮은 쪽을 물속까지 깎게 되면 같은 단면의 높은 쪽에 절삭량을 나눠 준다.
fn cut_triangle(part: [f64; 3], base: [f64; 3], floor: [f64; 3], y: f64) -> [f64; 3] {
    let height = |values: [f64; 3]| values.iter().zip(part).map(|(v, w)| v * w).sum::<f64>();
    let over = height(base) - y;
    if over <= 0. {
        return base.map(|b| b - over);
    }
    let square = height(part);
    let cut: [f64; 3] = std::array::from_fn(|i| base[i] - over * part[i] / square);
    if !(0..3).any(|i| part[i] > 0. && cut[i] < floor[i]) {
        return cut;
    }
    // 본래 지형보다 높이지 않는다. 높은 쪽도 도로 밑이나 둑의 하한보다 더 낮추지 않는다.
    let raise = std::array::from_fn(|i| if part[i] > 0. { (floor[i].min(base[i]) - cut[i]).max(0.) } else { 0. });
    let spare = std::array::from_fn(|i| if part[i] > 0. { (cut[i] - y.max(floor[i])).max(0.) } else { 0. });
    let (need, room) = (height(raise), height(spare));
    // 격자점 하나만 밟거나 길 자체가 너무 낮아 양립할 수 없을 때에도 차도를 덮지 않는다.
    if need <= 0. || room < need {
        return cut;
    }
    let share = need / room;
    std::array::from_fn(|i| cut[i] + raise[i] - share * spare[i])
}

const FOOTWAY: f64 = 3.;
/// Where a road over the terrain can stand highest or lowest against it: both
/// are flat within a triangle, so these are the corners of the pieces that the
/// triangles cut the road into. Each comes with the corners of a triangle on
/// it, in steps of 32 m, and their shares of its level. `beside` is the ground
/// taken in along either edge.
fn footprint(r: &Road, length: f64, beside: f64) -> Vec<(f64, f64, [(i32, i32, f64); 3])> {
    let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
    let half = r.width / 2. + beside;
    // Reach a little past the ends, where the next piece turns away.
    let past = js::min(half * 0.3, 3.);
    let corner = |t: f64, q: f64| [(r.x + dx * t - dz * q) / 32., (r.z + dz * t + dx * q) / 32.];
    let ring = [corner(-past, -half), corner(length + past, -half), corner(length + past, half), corner(-past, half)];
    let mut points = vec![];
    for n in 0..4 {
        let (a, b) = (ring[n], ring[(n + 1) % 4]);
        points.push(a);
        // The edges of the triangles run along x, along z and along x + z.
        for [p, q] in [[a[0], b[0]], [a[1], b[1]], [a[0] + a[1], b[0] + b[1]]] {
            let (low, high) = (js::min(p, q), js::max(p, q));
            for k in low.ceil() as i32..=high.floor() as i32 {
                if high - low > 1e-9 {
                    let s = (k as f64 - p) / (q - p);
                    points.push([a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s]);
                }
            }
        }
    }
    let range = |i: usize| {
        let (low, high) = ring.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (js::min(a, p[i]), js::max(b, p[i])));
        low.ceil() as i32..=high.floor() as i32
    };
    for k in range(0) {
        for l in range(1) {
            let (x, z) = (k as f64 * 32. - r.x, l as f64 * 32. - r.z);
            let (t, q) = (x * dx + z * dz, z * dx - x * dz);
            if (-past..=length + past).contains(&t) && q.abs() <= half {
                points.push([k as f64, l as f64]);
            }
        }
    }
    points
        .into_iter()
        .map(|[x, z]| {
            let (i, j) = (x.floor(), z.floor());
            let (u, v) = (x - i, z - j);
            let (i, j) = (i as i32, j as i32);
            // The same diagonal as `Ground::coarse`.
            let corners = match u + v <= 1. {
                true => [(i, j, 1. - u - v), (i + 1, j, u), (i, j + 1, v)],
                false => [(i + 1, j + 1, u + v - 1.), (i + 1, j, 1. - v), (i, j + 1, 1. - u)],
            };
            (x * 32., z * 32., corners)
        })
        .collect()
}

/// The neighbours of every point in one array.
struct Links {
    first: Vec<u32>,
    links: Vec<(u32, f64)>,
}
impl Links {
    /// `pairs`: two points and the level difference allowed between them.
    fn new(points: usize, pairs: &[([u32; 2], f64)]) -> Self {
        let mut first = vec![0u32; points + 1];
        for i in pairs.iter().flat_map(|p| &p.0) {
            first[*i as usize + 1] += 1;
        }
        for i in 0..points {
            first[i + 1] += first[i];
        }
        let mut next = first.clone();
        let mut links = vec![(0, 0.); pairs.len() * 2];
        for ([a, b], drop) in pairs {
            for (from, to) in [(a, b), (b, a)] {
                links[next[*from as usize] as usize] = (*to, *drop);
                next[*from as usize] += 1;
            }
        }
        Self { first, links }
    }
    fn of(&self, i: usize) -> &[(u32, f64)] {
        &self.links[self.first[i] as usize..self.first[i + 1] as usize]
    }
    /// Visit every point, and again those that `relax(to, from, drop)` moved.
    fn spread(&self, mut relax: impl FnMut(usize, usize, f64) -> bool) {
        let n = self.first.len() - 1;
        let mut queue: VecDeque<u32> = (0..n as u32).collect();
        let mut queued = vec![true; n];
        while let Some(from) = queue.pop_front() {
            queued[from as usize] = false;
            for &(to, drop) in self.of(from as usize) {
                if relax(to as usize, from as usize, drop) && !std::mem::replace(&mut queued[to as usize], true) {
                    queue.push_back(to);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 중랑천 서안의 본선과 연결로. 32 m 표고와 연결된 도로망의 양끝 높이는 #6739 당시 값이다.
    #[test]
    fn jungnang_bank_keeps_its_floor_and_road_clearance() {
        crate::seoul::city::set_source_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../assets"));
        let roads = [
            (Road { x: 8100., z: -3638., u: 8077., v: -3599., width: 10., ..Road::default() }, 19.608349, 22.098580),
            (Road { x: 8124., z: -3676., u: 8100., v: -3638., width: 4., ..Road::default() }, 17.136406, 19.608349),
        ];
        let dem = [[37.5, 37., 35., 33.], [26.25, 26.5, 26.75, 27.], [15., 16., 18.5, 21.], [16., 18.5, 19.5, 20.5]];
        let base = |k: i32, l: i32| dem[(k - 252) as usize][(l + 115) as usize];
        let bank = |k, l| super::super::streams::levee(k as f64 * 32., l as f64 * 32.);
        let mut limits = HashMap::new();
        let mut samples = vec![];
        for (r, a, b) in roads {
            let length = r.length();
            for (x, z, corners) in footprint(&r, length, FOOTWAY) {
                let t = ((x - r.x) * (r.u - r.x) + (z - r.z) * (r.v - r.z)) / (length * length);
                let y = a + (b - a) * t - 0.12;
                let ground = corners.map(|(k, l, _)| base(k, l));
                let floor = corners.map(|(k, l, _)| bank(k, l).unwrap_or(f64::NEG_INFINITY));
                let cut = cut_triangle(corners.map(|c| c.2), ground, floor, y);
                let height = corners.iter().zip(cut).map(|(c, h)| c.2 * h).sum::<f64>();
                assert!((height - y).abs() < 1e-9, "{x} {z}: {height} / {y}");
                for ((k, l, w), h) in corners.into_iter().zip(cut) {
                    if w > 0. {
                        let level = limits.entry((k, l)).or_insert(base(k, l));
                        *level = h.min(*level);
                    }
                }
                samples.push((corners, y));
            }
        }
        for l in [-115, -114] {
            assert!((limits[&(254, l)] - bank(254, l).unwrap()).abs() < 1e-9);
        }
        for (corners, y) in samples {
            let land = corners.iter().filter(|c| c.2 > 0.).map(|&(k, l, w)| limits[&(k, l)] * w).sum::<f64>();
            assert!(land <= y + 1e-9, "{land} / {y}");
        }
    }

    #[test]
    fn a_road_on_a_triangle_edge_cannot_borrow_from_the_opposite_corner() {
        let edge = [0.5, 0.5, 0.];
        assert_eq!(cut_triangle(edge, [15., 21., 60.], [14., 13., 0.], 14.), [14., 14., 60.]);
        assert_eq!(cut_triangle(edge, [15., 17., 60.], [14.5, 15., 0.], 14.), [13., 15., 60.]);
        assert_eq!(cut_triangle([1., 0., 0.], [15., 21., 60.], [15.; 3], 14.), [14., 21., 60.]);
    }

    /// The terrain stays under every street, and is not dug away beside it.
    #[test]
    fn terrain_is_cut_no_deeper_than_the_streets_ask() {
        // Two short ramps on a hillside, one of them turning.
        let hill = |x: f64, z: f64| 30. + 0.11 * x + 0.04 * z + 1.5 * js::sin(x / 23.) * js::sin(z / 31.);
        for turn in 0..24 {
            let angle = f64::from(turn) * js::PI / 12.;
            let (dx, dz) = (js::cos(angle), js::sin(angle));
            let r = Road { x: 41., z: 77., u: 41. + dx * 13., v: 77. + dz * 13., width: 7., ..Road::default() };
            let (a, b) = (hill(r.x, r.z) - 1., hill(r.u, r.v) - 1.4);
            let mut level: HashMap<(i32, i32), f64> = HashMap::new();
            let node = |k: i32, l: i32| hill(k as f64 * 32., l as f64 * 32.);
            for (x, z, corners) in footprint(&r, 13., FOOTWAY) {
                let y = a + (b - a) * ((x - r.x) * dx + (z - r.z) * dz) / 13.;
                let over = corners.iter().map(|c| node(c.0, c.1) * c.2).sum::<f64>() - y;
                let square = corners.iter().map(|c| c.2 * c.2).sum::<f64>();
                for (k, l, part) in corners {
                    if part > 0. && over > 0. {
                        let y = level.entry((k, l)).or_insert_with(|| node(k, l));
                        *y = y.min(node(k, l) - over * part / square);
                    }
                }
            }
            for i in 0..=26 {
                for q in -6..=6 {
                    let (t, q) = (f64::from(i) * 0.5, f64::from(q));
                    let (x, z) = (r.x + dx * t - dz * q, r.z + dz * t + dx * q);
                    let (i, j) = ((x / 32.).floor(), (z / 32.).floor());
                    let (u, v) = (x / 32. - i, z / 32. - j);
                    let at = |k: i32, l: i32| level.get(&(i as i32 + k, j as i32 + l)).copied().unwrap_or(node(i as i32 + k, j as i32 + l));
                    let land = match u + v <= 1. {
                        true => (1. - u - v) * at(0, 0) + u * at(1, 0) + v * at(0, 1),
                        false => (u + v - 1.) * at(1, 1) + (1. - v) * at(1, 0) + (1. - u) * at(0, 1),
                    };
                    assert!(land <= a + (b - a) * t / 13. + 1e-6, "{turn}: 땅이 길 위로 {:.2} m", land - a - (b - a) * t / 13.);
                }
            }
            for ((k, l), y) in level {
                assert!(node(k, l) - y < 5., "{turn}: 땅을 {:.1} m 깎음", node(k, l) - y);
            }
        }
    }

    /// 길에 닿을 만큼까지만 돋우고, 높이 뜬 길 밑은 그대로 둔다.
    #[test]
    fn earth_is_filled_in_under_low_streets_only() {
        for i in 0..=80 {
            let gap = f64::from(i) * 0.1;
            assert!(filled(gap) <= gap && filled(gap) <= FILL && filled(gap) >= 0.);
        }
        assert_eq!([filled(2.), filled(5.), filled(-1.)], [2., 0., 0.]);
    }

    #[test]
    fn streets_lie_flat_where_they_cross_a_wide_one() {
        let mut roads = RoadNetwork::default();
        let road = |x: f64, z: f64, u: f64, v: f64, width: f64| Road { x, z, u, v, width, ..Road::default() };
        // 폭 20 m의 길, 그것과 만나는 길, 그 다음 토막, 좁은 골목.
        let rows = [road(10., 10., 50., 10., 20.), road(50., 10., 90., 10., 20.), road(50., 10., 50., 50., 12.), road(50., 50., 50., 90., 12.), road(90., 10., 90., 40., 6.)];
        let ids: Vec<RoadId> = rows.into_iter().map(|r| roads.push((0, 0), r)).collect();
        let drops = level_junctions(&roads, &ids, &[]);
        assert!((drops[2] - 0.6).abs() < 1e-9, "10 m에 0.15 m: {drops:?}");
        assert!(drops[3].is_infinite() && drops[4] < 1.);
        assert!((drops[0], drops[1]) != (f64::INFINITY, f64::INFINITY), "12 m 길도 넓다");
    }

    /// 막힌 길은 이미 비킨 끝을 따라가고, 이은 뒤에는 막히지 않는다. 나란한 길은 그대로 둔다.
    #[test]
    fn a_cut_street_follows_the_end_that_is_clear() {
        const NO: [bool; 2] = [false; 2];
        let grade = |a: f64, b: f64, roof: f64| Grade { a, b, upper: false, overpass: false, roof };
        // 명학의 시민대로, 소요산 북쪽의 승전로, 석계의 화랑로, 월계역 옆의 길(도로면과 꼭대기는 시험 기록의 값).
        let over = mend(45.57, [46.45, 45.98], [true, false], NO, 11.69, || false);
        let tunnel = mend(61.29, [52.45, 49.05], NO, [false, true], 11.69, || false);
        let bridge = mend(31.19, [22.59, 20.44], NO, NO, 11.69, || true);
        assert_eq!(mend(33.89, [25.32, 25.21], NO, NO, 11.69, || false), None);
        for (cut, roof, mend) in [([46.45, 45.98], 45.57, over), ([52.45, 49.05], 61.29, tunnel), ([22.59, 20.44], 31.19, bridge)] {
            assert!(grade(cut[0], cut[1], roof).blocked());
            let [a, b] = match mend.unwrap() {
                Mend::Over(y) => cut.map(|v| js::max(v, y)),
                Mend::Under(y) => cut.map(|v| js::min(v, y)),
            };
            assert!(!grade(a, b, roof).blocked(), "{a} {b} {roof}");
        }
    }

    /// 강매 동쪽의 고속도로는 선로 위의 두 토막만 넘는 다리로 적혔다. 같은 줄기의 다른 토막은 여느 다리다.
    #[test]
    fn the_expressway_at_gangmae_spans_the_line() {
        use crate::scene::road_network::tests::MAP;
        let cells = (-45..=-43).flat_map(|i| (-22..=-19).map(move |j| (i, j)));
        let rows: Vec<&Road> = cells.flat_map(|c| MAP.range(c)).map(|id| &MAP[id]).filter(|r| r.salt == 2259. || r.salt == 6630.).collect();
        let over: Vec<&&Road> = rows.iter().filter(|r| spans_all(r)).collect();
        assert!(over.len() == 2 && over[0].salt != over[1].salt && rows.len() > 4, "{over:?}");
    }

    /// 내린 길은 위로 지나는 다리에서만 떨어지고, 다리가 끝나 땅의 길과 만나는 곳은 그대로 묶인다.
    #[test]
    fn a_lowered_street_lets_go_of_the_bridge_above_it() {
        let mut roads = RoadNetwork::default();
        let road = |x: f64, z: f64, u: f64, v: f64, bridge, salt| Road { x, z, u, v, width: 7., bridge, chained: true, salt, ..Road::default() };
        // 석계의 램프 두 토막, 그 밑의 화랑로와 철교 밑으로 내린 토막.
        let rows = [
            road(7860.9, -5465.4, 7824.9, -5456.6, true, 3289.),
            road(7824.9, -5456.6, 7788.8, -5447.7, true, 3289.),
            road(7842., -5466., 7828., -5450., false, 6451.),
            road(7802., -5402., 7781., -5389., false, 6451.),
        ];
        let ids: Vec<RoadId> = rows.into_iter().map(|r| roads.push((0, 0), r)).collect();
        let pair = || vec![([(0, 1), (2, 1)], 7.29)];
        let kept = |ids: &[RoadId], lowered: &[&Road]| {
            let mut loose = pair();
            part(&roads, ids, lowered, &mut loose);
            loose.len()
        };
        assert_eq!(kept(&ids, &[&roads[ids[3]]]), 0);
        assert_eq!(kept(&ids, &[]), 1);
        // 램프의 다음 토막이 없으면 다리는 여기서 끝난다.
        assert_eq!(kept(&[ids[0], ids[3], ids[2]], &[&roads[ids[3]]]), 1);
    }

}
