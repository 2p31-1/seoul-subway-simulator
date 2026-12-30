//! `src/scene/sidetrack-support.ts`.
use super::ballast::beside::{self, Edge};
use super::clearance::Adjacent;
use super::geometry::Batch;
use super::geumjeong::gyeongbu_rail;
use super::guro_junction::{depot_rail, run_level};
use super::guro_yard::{guro_player, guro_station};
use super::land::{Surface, Yards};
use super::other_lines::partners;
use super::pits::platforms;
use super::siding_forks::{Place, fork_at};
use super::siding_leads::{beside_line_one, by_line_one};
use super::split_side::split_aprons;
use super::way::{gap_at, side_roads};
use super::wide_yards::four_aprons;
use super::yongsan_tracks::yongsan_tracks;
use crate::course::{Course, Platform};
use crate::geom::{BoxGeometry, Geometry, Matrix4, v3};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::{Mat, WEB_LOOK};
use crate::seoul::map::l1::{north_end, north_end_level, toward_seoul};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

struct Link {
    to: usize,
    drop: f64,
}
struct Node {
    x: f64,
    z: f64,
    y: f64,
    /// 줄기가 그리는 본선의 높이를 받은 점, 천안의 경부 본선과 부본선의 점, 구로기지로 가는 모형의 선로를 이어받는 점. 갈래를
    /// 맞출 때 움직이지 않는다.
    held: bool,
    edges: Vec<Link>,
}
/// Coordinates as bits, with one zero.
type Key = (u64, u64);
fn key(x: f64, z: f64) -> Key {
    ((x + 0.).to_bits(), (z + 0.).to_bits())
}

// Check mapped neighbours as well as the player's clearance. The owner
// of an 18 m section is at most 9.1 m from either end, even across tiles.
pub fn sidetrack_clear(yards: &Yards, x: f64, z: f64, room: f64) -> bool {
    let cells = |q: f64| ((q - 11.) / 250.).floor() as i32..=((q + 11.) / 250.).floor() as i32;
    let tiles = cells(x).flat_map(|i| cells(z).filter_map(move |j| yards.get(&(i, j))));
    !tiles.flat_map(|rows| rows.iter()).any(|&[a, b, u, v]| {
        if (x - (a + u) / 2.).abs() > 11. || (z - (b + v) / 2.).abs() > 11. {
            return false;
        }
        let (dx, dz) = (u - a, v - b);
        let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / js::or(dx * dx + dz * dz, 1.)));
        let (p, q) = (x - a - dx * t, z - b - dz * t);
        p * p + q * q < room * room
    })
}

/// How the side tracks of a yard are fed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Feed {
    Wire,
    /// A conductor rail beside the track, without wires or masts.
    Rail,
    /// Guide bars of a rubber-tyred line. Neither is drawn.
    Guide,
}
/// Yards of the lines with a conductor rail: x and z from, x and z to. The boxes
/// hold every side track with electrified=rail in OpenStreetMap and no other.
const RAIL_FED: [([f64; 4], Feed); 7] = [
    ([15904., 35793., 16578., 35910.], Feed::Rail),     // 용인경전철 삼가
    ([-31507., -3546., -31391., -3356.], Feed::Rail),   // 인천2호선 검단오류
    ([-29255., -3490., -29195., -3448.], Feed::Rail),   // 인천2호선 왕길
    ([-19338., 13628., -19259., 13928.], Feed::Rail),   // 인천2호선 운연 앞
    ([-19465., 14177., -19242., 14762.], Feed::Rail),   // 인천2호선 운연
    ([-32141., -8517., -31872., -8035.], Feed::Rail),   // 김포골드라인 김포한강
    ([10043., -18260., 10431., -18038.], Feed::Guide),  // 의정부경전철
];
pub fn yard_feed(x: f64, z: f64) -> Feed {
    let inside = |&&([a, b, u, v], _): &&([f64; 4], Feed)| x > a && x < u && z > b && z < v;
    RAIL_FED.iter().find(inside).map_or(Feed::Wire, |yard| yard.1)
}

/// 지도의 이 칸 위에 전차선이 걸리는지.
pub fn wire_fed([x, z, u, v]: [f64; 4]) -> bool {
    let (x, z) = ((x + u) / 2., (z + v) / 2.);
    !super::siding_map::unwired(x, z) && yard_feed(x, z) == Feed::Wire
}

// The mapped sidings run past the platforms, whose floors reach beyond the
// swept space of the player's roads. No mast stands on them.
pub fn on_platform(c: &Course, x: f64, z: f64) -> bool {
    let room = 0.4;
    if !WEB_LOOK && on_partner_platform(c, x, z, room) {
        return true;
    }
    c.stations.iter().any(|st| {
        let reach = st.half + room;
        let (p, q) = (x - st.stop.x, z - st.stop.y);
        if st.absent || p * p + q * q > (reach + 60.) * (reach + 60.) {
            return false;
        }
        let mut d = st.d;
        let mut f = c.frame(d);
        for _ in 0..3 {
            d += (x - f.x) * f.dx + (z - f.z) * f.dz;
            f = c.frame(d);
        }
        if js::abs(d - st.d) > reach {
            return false;
        }
        let v = (z - f.z) * f.dx - (x - f.x) * f.dz;
        if let Some(four) = four_aprons(c, st) {
            return v > four[0].left - room && v < four[1].right + room;
        }
        if let Some(own) = split_aprons(c, st)
            && own.iter().any(|p| v > p.left - room && v < p.right + room)
        {
            return true;
        }
        let roads = || [0., gap_at(c, d)].into_iter().chain(side_roads(c, d));
        let out = if st.layout.as_deref() == Some("side") { st.edge + st.width.unwrap_or(0.) + room } else { 0. };
        v > js::min_of(roads()) - out && v < js::max_of(roads()) + out
    })
}

/// 함께 짓는 옆 노선의 승강장(`partners`) 위인가. 광운대에서는 측선 425374187이 망우선 승강장에 붙어 있어, 1호선 장면에서
/// 그 계단에 자갈 바닥이 덮이고 전주가 섰다.
fn on_partner_platform(c: &Course, x: f64, z: f64, room: f64) -> bool {
    // 두 노선의 정차점은 한 역에서 이만큼까지 떨어져 있을 수 있다(광운대 약 73 m).
    const APART: f64 = 300.;
    c.stations.iter().filter(|st| js::hypot(&[x - st.stop.x, z - st.stop.y]) < APART).any(|st| {
        // 층이 다른 승강장은 이 측선을 막지 않는다.
        let level = |o: &Course, at: &Platform| js::abs(o.frame(at.d).y - c.frame(st.d).y) < 4.;
        partners(c, &st.stop.name).into_iter().filter(|(o, at)| at.outside && !at.absent && level(o, at)).any(|(o, at)| {
            let mut d = at.d;
            let mut f = o.frame(d);
            for _ in 0..3 {
                d += (x - f.x) * f.dx + (z - f.z) * f.dz;
                f = o.frame(d);
            }
            let v = f.flat((z - f.z) * f.dx - (x - f.x) * f.dz) * o.layout_sign(d);
            js::abs(d - at.d) < at.half + room && platforms(o, at).iter().any(|[l, r]| v > l - room && v < r + room)
        })
    })
}

// On the Yongsan Line, a fan of ground-level roads runs under the
// player's flyover and the KTX approach. Use the lower Line 1 alignment
// for parallel roads. Matching by proximity alone hides the crossings.
fn yongsan_level(ground: &dyn Surface, c: &Course, nodes: &mut [Node]) {
    let Some(hub) = yongsan_tracks(c) else { return };
    let road = &hub.one_down;
    let origin = road.point(-580.);
    for n in 0..nodes.len() {
        let p = &nodes[n];
        if js::hypot(&[origin.x - p.x, origin.z - p.z]) > 185. {
            continue;
        }
        let mut q = origin;
        for _ in 0..2 {
            q = road.point(q.s + (p.x - q.x) * q.dx + (p.z - q.z) * q.dz);
        }
        let distance = js::hypot(&[p.x - q.x, p.z - q.z]);
        let blend = js::max(smoothstep(51., 76., distance), smoothstep(80., 165., (q.s - origin.s).abs()));
        if blend == 1.
            || !p.edges.iter().any(|e| {
                let to = &nodes[e.to];
                let (dx, dz) = (to.x - p.x, to.z - p.z);
                (dx * q.dx + dz * q.dz).abs() > 0.97 * js::hypot(&[dx, dz])
            })
        {
            continue;
        }
        let y = js::max(ground.ground(p.x, p.z), mix(q.y - 0.58, p.y, blend));
        nodes[n].y = y;
    }
}

// yards.py splits mapped surface railways into sections at most 18 m long.
// Solve one connected component at a time, including its neighbours across
// tile boundaries. A junction must have the same level whichever tile loads
// first. Only the scenery is adjusted, never the playable track profile.
/// The sections meeting at a mapped point, whichever tiles own them.
pub(super) fn joined(yards: &Yards, x: f64, z: f64) -> impl Iterator<Item = &[f64; 4]> {
    let cells = |q: f64| ((q - 11.) / 250.).floor() as i32..=((q + 11.) / 250.).floor() as i32;
    let rows = cells(x).flat_map(move |i| cells(z).filter_map(move |j| yards.get(&(i, j)))).flat_map(|rows| rows.iter());
    rows.filter(move |&&[a, b, u, v]| a == x && b == z || u == x && v == z)
}
/// `Clearance::adjacent`.
pub type Near<'a> = &'a dyn Fn(f64, f64) -> Adjacent;
/// The levels are the lowest that keep every slope, so they do not depend
/// on where a component is entered, nor on the thread that solves it.
#[derive(Default)]
pub struct SidetrackLevels(Mutex<HashMap<Key, f64>>);
impl SidetrackLevels {
    pub fn at(&self, yards: &Yards, ground: &dyn Surface, adjacent: Near, c: &Course, x: f64, z: f64) -> f64 {
        if let Some(y) = self.0.lock().unwrap().get(&key(x, z)) {
            return *y;
        }
        let nodes = component(yards, ground, adjacent, c, x, z);
        let mut levels = self.0.lock().unwrap();
        levels.extend(nodes.iter().map(|p| (key(p.x, p.z), p.y)));
        nodes[0].y
    }
}
fn component(yards: &Yards, ground: &dyn Surface, adjacent: Near, c: &Course, x: f64, z: f64) -> Vec<Node> {
    let mut nodes: Vec<Node> = vec![];
    let mut known: HashMap<Key, usize> = HashMap::new();
    let follow = ["K1", "Kc", "Kd", "Ke", "Kf", "Kh", "Ki"].iter().any(|k| c.line.code.starts_with(k))
        // The leads of the depot at Jangam meet Line 7 on its own bank, 2 m above the field.
        || c.line.code == "K7" && c.line.shared
        // 신내기지의 인입선도 6호선의 둑에서 갈라진다. 사진 45537에서 승강장의 선로와 기지의 선로는 한 높이다.
        || !WEB_LOOK && c.line.code == "K6" && c.line.shared;
    let mut point = |nodes: &mut Vec<Node>, x: f64, z: f64| -> usize {
        *known.entry(key(x, z)).or_insert_with(|| {
            let level = ground.ground(x, z);
            let mut y = level;
            let main = gyeongbu_rail(c, x, z);
            // Line 4 shares the Ansan line's embankments south of Geumjeong. 처음 물은 점이 아니라 점마다 가른다. 시흥 기지는 이 선의
            // 남북에 걸쳐 있어, 북쪽의 타일이 먼저 물으면 오이도의 측선까지 땅으로 내려앉았다.
            let follow = follow || c.line.code == "K4" && z > 21000.;
            // 1호선의 본선이 없는 장면에서도 가능과 의정부 사이의 측선은 그 높이에 있다.
            if (follow || by_line_one(c, x, z)) && (main.is_none() || c.line.code != "K4") {
                let Adjacent { height, distance } = beside_line_one(c, x, z, adjacent(x, z));
                let height = low_mains(c, x, z).map_or(height, |rail| js::min(height, rail));
                // A deep road cutting below the railway must not make one endpoint
                // fall to the street. Conversely, never pull a surface yard underground.
                let from = if !WEB_LOOK && c.line.code.starts_with("K1") && js::hypot(&[x - SEONGJEONG[0], z - SEONGJEONG[1]]) < SEONGJEONG[2] { 48. } else { 23. };
                y = mix(js::max(level, height - 0.58), level, smoothstep(from, 58., distance));
            }
            if let Some((rail, part)) = main {
                // The Gyeongbu line keeps its own level where Line 4 goes under and over it.
                y = mix(y, js::max(level, rail - 0.58), part);
            }
            // 인천2호선 밑의 공항철도는 제 선형의 높이에 있다. 여기서 올려야 그 위를 건너는 도로의 다리도 함께 오른다.
            if let Some(bed) = super::airport_beside::bed(c, x, z) {
                y = js::max(y, bed);
            }
            // 2호선의 장면에서 신도림과 구로 사이의 1호선도 제 선형의 높이에 있다.
            if let Some(bed) = super::line_one_beside::bed(c, x, z) {
                y = js::max(y, bed);
            }
            // 모형의 레일이 끝나는 높이에서 이어받는다. 여기서 묶어야 그 너머의 측선이 완만한 비탈로 따라온다.
            let joint = depot_rail(c, x, z);
            if let Some(rail) = joint {
                y = rail - RAIL_TOP;
            }
            nodes.push(Node { x, z, y, held: joint.is_some(), edges: vec![] });
            nodes.len() - 1
        })
    };
    point(&mut nodes, x, z);
    let mut n = 0;
    while n < nodes.len() {
        let (px, pz) = (nodes[n].x, nodes[n].z);
        for &[x, z, u, v] in joined(yards, px, pz) {
            let to = if px == x && pz == z { point(&mut nodes, u, v) } else { point(&mut nodes, x, z) };
            let grade = js::max(steepest(c, px, pz), steepest(c, nodes[to].x, nodes[to].z));
            let drop = grade * js::hypot(&[px - nodes[to].x, pz - nodes[to].z]);
            nodes[n].edges.push(Link { to, drop });
        }
        n += 1;
    }
    if c.line.code == "Kc" {
        yongsan_level(ground, c, &mut nodes);
    }
    let all = (0..nodes.len()).collect();
    carry(&mut nodes, all);
    // 갈래보다 먼저 한다. 서울역 승강장의 북쪽은 땅이 본선보다 4~10 m 높아, 나중에 하면 맞춘 점을 저마다의 땅으로 되돌린다.
    meet_mains(ground, c, &mut nodes);
    // 간선 열차는 이 선로의 높이를 표에서 바로 읽는다. 갈래를 맞추며 점을 옮기면 레일이 바퀴에서 떨어진다.
    for p in &mut nodes {
        p.held |= super::dujeong_flyover::on_road(c, p.x, p.z);
    }
    let forks: Vec<usize> = (0..nodes.len()).filter(|n| nodes[*n].edges.len() == 3 && forks_level(c, nodes[*n].x, nodes[*n].z)).collect();
    let mut pairs: Vec<([f64; 2], Vec<[Place; 2]>)> = vec![];
    for n in forks {
        let at = [nodes[n].x, nodes[n].z];
        pairs.extend(fork_at(yards, at).map(|fork| (at, fork.level_places())));
    }
    level_forks(&mut nodes, &|[x, z]| known.get(&key(x, z)).copied(), pairs);
    nodes
}
/// Carry high points out along the rails, raising only the lower end
/// of a steep segment. 8% is a scenery limit, not a surveyed gradient.
/// 고른 구내에서는 `GENTLE`이다.
/// `queue`에는 높이가 바뀐 점과 그 이웃만 넣어도 된다. 나머지는 이미 비탈 한도 안이다. 결과는 한도를 지키는 가장 낮은
/// 높이라 큐의 차례에 매이지 않는다.
fn carry(nodes: &mut [Node], mut queue: Vec<usize>) {
    let mut n = 0;
    while n < queue.len() {
        let p = queue[n];
        for e in 0..nodes[p].edges.len() {
            let Link { to, drop } = nodes[p].edges[e];
            if !nodes[to].held && nodes[to].y < nodes[p].y - drop {
                nodes[to].y = nodes[p].y - drop;
                queue.push(to);
            }
        }
        n += 1;
    }
}
/// 측선의 비탈을 `GENTLE` 안에 두는 구내: 용산, 영등포, 구로. 땅의 높이가 64 m마다 달라, 그대로 두면 갈래의 앞뒤가 50~80‰로
/// 기운다. 용산은 남쪽의 건널목(-1535, 4548)이 돋워지지 않게 좁게 잡았다. 반지름은 추정이다.
const EVEN_YARDS: [[f64; 3]; 3] = [[-1120., 3900., 600.], [-6365., 5637., 900.], [-8535., 7029., 1000.]];
/// 그 구내에서 측선의 가장 급한 비탈. 추정이다.
const GENTLE: f64 = 0.025;
/// 천안역 북쪽의 성정지하도 둘레. 지도의 측선이 여덟 남짓 나란히 굴 위의 다리를 건너는데, 본선에서 가장 먼 하나(40 m쯤)만 땅으로
/// 1.6 m 내려가 도로를 3 m 가까이 눌렀다. 이 안에서는 거기까지 본선의 높이로 편다. 반지름과 폭은 추정이다.
const SEONGJEONG: [f64; 3] = [15045., 83280., 100.];
/// 이 점에서 측선의 가장 급한 비탈. 두 끝이 모두 고른 구내에 든 칸만 완만하다.
fn steepest(c: &Course, x: f64, z: f64) -> f64 {
    let even = !WEB_LOOK && c.line.code.starts_with("K1") && EVEN_YARDS.iter().any(|[a, b, r]| js::hypot(&[x - a, z - b]) <= *r);
    if even { GENTLE } else { 0.08 }
}
/// 구로 남쪽에서 완행과 광명셔틀이 고가(26~28 m)를 달리는 동안 그 옆의 땅을 달리는 경부 본선의 레일. 지상의 측선은 고가가 아니라
/// 이 높이를 따른다. 고가의 높이를 받으면 측선이 땅에서 5 m 넘게 떠오르고, 완만한 비탈을 따라 기지까지 퍼진다. 셔틀은 구로에서
/// 63 m 남쪽에 서지만 `guro_station`이 그만큼 되돌린 승강장의 자리를 준다.
fn low_mains(c: &Course, x: f64, z: f64) -> Option<f64> {
    /// 역에서 잰 거리. 고가에서 내려온 레일은 가산디지털단지 400 m 앞, 여기서 2190 m쯤(셔틀은 2150 m쯤)부터 본선과 같은 20.5 m다
    /// (seoul/guro_profile.rs).
    const LAST: f64 = 2200.;
    const STEP: f64 = 50.;
    if WEB_LOOK || !matches!(&*c.line.code, "K1S" | "K1D" | "K1G") || js::hypot(&[x + 8535., z - 7029.]) > LAST {
        return None;
    }
    let start = guro_station(c)?;
    let away = |t: f64| {
        let p = c.frame(start + t * c.dir);
        js::hypot(&[p.x - x, p.z - z])
    };
    let mut t = js::through(0., LAST, STEP).min_by(|a, b| away(*a).total_cmp(&away(*b)))?;
    for _ in 0..2 {
        let p = c.frame(start + t * c.dir);
        t += ((x - p.x) * p.dx + (z - p.z) * p.dz) * c.dir;
    }
    if t > 0. && t < LAST { run_level(9., t).map(|rail| by_the_leg(c, [x, z], start, t, rail)) } else { None }
}
/// 완행 상행은 하행보다 먼저 땅으로 내려와 1148 m부터 20.5 m다. 거기서 상행의 바깥에 붙는 구로삼각선과 그 유치선(OSM 890924390,
/// 311747053)도 상행과 같은 높이다(guro_junction.rs). 유치선이 경부 본선의 높이를 받으면 1.4 m 낮아져 삼각선의 자갈에 묻힌다.
/// `t`는 역에서 잰 거리, `low`는 거기서 경부 본선의 레일이다. 더 바깥의 구내는 낮은 채로 둔다. 네 폭은 추정이다.
fn by_the_leg(c: &Course, [x, z]: [f64; 2], start: f64, t: f64, low: f64) -> f64 {
    /// 상행이 다 내려온 높이.
    const LANDED: f64 = 20.5;
    let Some(up) = run_level(0., t).filter(|up| t > 865. && *up < LANDED + 0.01) else { return low };
    // 하행의 선형에서만 옆 선로가 상행이다. 땅은 상행 열차에서도 하행의 장면으로 짓는다.
    if !matches!(guro_player(c), 2. | 8.) {
        return low;
    }
    let d = start + t * c.dir;
    let (p, q) = (c.frame(d), c.place(d, gap_at(c, d) * c.layout_sign(d), 0.));
    let gap = js::hypot(&[q.x - p.x, q.z - p.z]);
    if gap < 1. {
        return low;
    }
    // 상행에서 바깥으로 잰 거리. 안쪽은 음수이고 경부 본선이 거기 있다.
    let aside = ((x - p.x) * (q.x - p.x) + (z - p.z) * (q.z - p.z)) / gap - gap;
    mix(low, up, smoothstep(-5., -1., aside) * (1. - smoothstep(12., 20., aside)))
}
/// 이 점에서 갈라지는 두 측선의 높이를 크로싱까지 맞추는가. 다른 노선에서는 5 cm 넘게 바뀌는 자리가 있어 1호선에만 듣는다.
/// 1호선에서는 자리를 가리지 않는다.
pub fn forks_level(c: &Course, _x: f64, _z: f64) -> bool {
    !WEB_LOOK && c.line.code.starts_with("K1")
}
/// 한 점에서 갈라진 두 측선은 크로싱까지 같은 침목에 놓인다. 두 갈래의 높이는 저마다 다음 점까지 곧게 변해, 점의
/// 자리가 다르면 그 사이에서 어긋난다. 어긋난 몫을 두 갈래의 점에 나누어 없애기를 되풀이한다. 점의 좌표 차례로 풀므로
/// 묶음의 어느 점에서 들어왔는지에 매이지 않는다.
fn level_forks(nodes: &mut [Node], index: &dyn Fn([f64; 2]) -> Option<usize>, mut forks: Vec<([f64; 2], Vec<[Place; 2]>)>) {
    /// 풀린 것으로 보는 높이 차.
    const EVEN: f64 = 0.002;
    /// 처음 높이에서 이보다 더 낮추지 않아 자갈이 땅에 묻히지 않는다. 추정.
    const SINK: f64 = 0.1;
    /// 이어진 분기기가 많은 구내도 빨리 풀리게 어긋난 몫보다 더 옮긴다.
    const OVER: f64 = 1.5;
    const ROUNDS: usize = 600;
    js::sort_by(&mut forks, |(p, _), (q, _)| if p[0] == q[0] { p[1] - q[1] } else { p[0] - q[0] });
    // 짝마다, 두 자리의 높이 차를 이루는 점과 그 몫.
    let mut even: Vec<Vec<(usize, f64)>> = vec![];
    for pair in forks.iter().flat_map(|f| &f.1) {
        let mut parts: Vec<(usize, f64)> = vec![];
        for (Place { ends, t }, sign) in pair.iter().zip([1., -1.]) {
            for (at, part) in ends.iter().zip([1. - t, *t]) {
                let Some(n) = index(*at) else { continue };
                match parts.iter_mut().find(|p| p.0 == n) {
                    Some(p) => p.1 += sign * part,
                    None => parts.push((n, sign * part)),
                }
            }
        }
        // 두 자리가 모두 묶음의 점에 매여 있으면 몫의 합이 0이다.
        if parts.iter().map(|p| p.1).sum::<f64>().abs() < 1e-9 && parts.iter().any(|p| js::abs(p.1) > 1e-6) {
            even.push(parts);
        }
    }
    let low: Vec<f64> = nodes.iter().map(|p| p.y - SINK).collect();
    for _ in 0..ROUNDS {
        let (mut still, mut moved) = (true, vec![]);
        for parts in &even {
            let off: f64 = parts.iter().map(|(n, part)| nodes[*n].y * part).sum();
            if js::abs(off) < EVEN {
                continue;
            }
            let free: Vec<(usize, f64)> = parts.iter().copied().filter(|p| !nodes[p.0].held).collect();
            let sum: f64 = free.iter().map(|(_, part)| part * part).sum();
            // 두 갈래가 모두 본선의 높이에 있다.
            if sum < 1e-9 {
                continue;
            }
            still = false;
            for (n, part) in &free {
                let y = js::max(nodes[*n].y - OVER * off * part / sum, low[*n]);
                if y != nodes[*n].y {
                    nodes[*n].y = y;
                    moved.push(*n);
                }
            }
        }
        if still {
            break;
        }
        // 오른 점은 이웃을 끌어올리고, 내린 점은 이웃이 끌어올린다.
        let mut queue: Vec<usize> = moved.iter().flat_map(|n| nodes[*n].edges.iter().map(|e| e.to).chain([*n])).collect();
        queue.sort_unstable();
        queue.dedup();
        carry(nodes, queue);
    }
}
/// 줄기가 그리는 경부 본선은 남영 북쪽에서 끝나고 배경 선로가 이어받는다. 그 끝에서 두 선로의 높이를 맞추고,
/// 옆으로 45 m에 걸쳐 배경 선로의 높이로 돌아간다. 서울역 쪽으로는 서울 급행이 달리는 높이를 승강장까지 따른다.
/// 그래야 1호선에서 보는 선로와 급행이 달리는 선로가 같은 높이에 있다. 서울역의 서쪽 유치선도 본선과 한 높이의 구내다.
fn meet_mains(ground: &dyn Surface, c: &Course, nodes: &mut [Node]) {
    /// 본선의 가운데에서 그 구내의 서쪽 끝(x -725쯤)까지. 땅은 `level_seoul_yard`가 고른다. 여유를 조금 둔 추정이다.
    const YARD: f64 = 125.;
    let west = if WEB_LOOK { 0. } else { YARD };
    let Some(([x, z], [dx, dz], rail)) = north_end(c) else { return };
    for p in nodes {
        let (u, v) = (p.x - x, p.z - z);
        let t = u * dx + v * dz;
        // 급행의 선로는 서울역 쪽에서 동쪽으로 비켜난다. 본선의 연장선과 그 선로 사이는 같은 높이다.
        let (east, bay) = (v * dx - u * dz, js::max(toward_seoul(p.z) - x - t * dx, 0.));
        let q = js::max(0., js::max(east - bay, -east - west));
        let away = js::max(smoothstep(12., 45., q), js::max(smoothstep(850., 1050., t), smoothstep(20., 80., -t)));
        if away < 1. {
            let rail = north_end_level(c, t).filter(|_| t > 0.).unwrap_or(rail);
            let level = ground.ground(p.x, p.z);
            p.y = js::max(level, mix(rail - 0.58, p.y, away));
            p.held = away == 0. && p.y > level;
        }
    }
}

pub const WIDTH: f64 = 4.88;
pub const STONE_WIDTH: f64 = 3.85;
static WALL: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
    let mut wall = BoxGeometry(&[]);
    for v in &mut wall.vertices {
        if v.position[1] > 0. {
            v.position[0] = (v.position[0] as f64 * 4.13 / WIDTH) as f32;
        }
    }
    Arc::new(wall.compute_vertex_normals().bound())
});

// The cut ground is piecewise linear on 32 m triangles. The largest drop
// below a straight bed occurs at a corner, a mesh edge crossing or an
// enclosed grid vertex. Keep the footing centred vertically under the ramp.
pub fn sidetrack_bed(ground: &dyn Surface, row: [f64; 4], y: f64, h: f64) -> Matrix4 {
    bed_of(ground, row, y, h, WIDTH)
}
pub fn bed_of(ground: &dyn Surface, [x, z, u, v]: [f64; 4], y: f64, h: f64, width: f64) -> Matrix4 {
    let (dx, dz, dy, length) = (u - x, v - z, h - y, js::hypot(&[u - x, v - z]));
    let (nx, nz) = (dz / length, -dx / length);
    let extend = js::min(0.1, 0.13 / js::hypot(&[length, dy]));
    let mut drop = 0.;
    let mut check = |a: f64, b: f64| {
        let t = ((a - x) * dx + (b - z) * dz) / (length * length);
        drop = js::max(drop, y + dy * t - ground.ground(a, b));
    };
    let corner = |t: f64, r: f64| [x + t * dx + nx * r, z + t * dz + nz * r];
    let corners =
        [corner(-extend, -width / 2.), corner(-extend, width / 2.), corner(1. + extend, width / 2.), corner(1. + extend, -width / 2.)];
    for i in 0..4 {
        let ([a, b], [c, d]) = (corners[i], corners[(i + 1) % 4]);
        check(a, b);
        for [s, t] in [[a, c], [b, d], [a + b, c + d]] {
            let grid = (js::min(s, t) / 32.).ceil() * 32.;
            if grid > js::min(s, t) && grid < js::max(s, t) {
                let f = (grid - s) / (t - s);
                check(mix(a, c, f), mix(b, d, f));
            }
        }
    }
    let (a, b) = (js::round((x + u) / 64.) * 32., js::round((z + v) / 64.) * 32.);
    if ((a - x) * nx + (b - z) * nz).abs() <= width / 2.
        && ((a - (x + u) / 2.) * dx + (b - (z + v) / 2.) * dz).abs() <= length * length * (0.5 + extend)
    {
        check(a, b);
    }
    let scale = 1. + 2. * extend;
    *Matrix4::new().set([
        width * nx,
        0.,
        dx * scale,
        (x + u) / 2.,
        0.,
        0.61 + drop,
        dy * scale,
        (y + h) / 2. + 0.035 - drop / 2.,
        width * nz,
        0.,
        dz * scale,
        (z + v) / 2.,
        0.,
        0.,
        0.,
        1.,
    ])
}

/// 선로의 높이(`SideTrack::y`)에서 레일 윗면까지.
pub const RAIL_TOP: f64 = 0.593;
/// 자갈의 겉을 본선과 같은 단면으로 놓고, `top`은 그 밑을 채우는 상자로 낮춘다.
pub fn draw_stone(b: &Batch, paving: &Arc<Geometry>, mut top: Matrix4, [x, z, u, v]: [f64; 4], y: f64, h: f64, edges: [Edge; 2]) {
    // 겉의 옆면이 상자와 4 cm 겹친다.
    let less = 0.34 - (RAIL_TOP + beside::FOOT + 0.04);
    top.elements[5] -= less;
    top.elements[13] -= less / 2.;
    b.add(paving, super::ballast::yard_stone(&b.kit), &top, super::ballast::BED_TONE);
    beside::bed(b, v3(x, y + RAIL_TOP, z), v3(u, h + RAIL_TOP, v), edges, 0.1);
}

// One gravel bed on level ground. For deep cuts let a tapered retaining
// wall take the load under the ballast, including the outside of bends.
/// `over`: the bed passes over another road, whose trains see it from below.
pub fn draw_sidetrack_bed(b: &Batch, paving: &Arc<Geometry>, ground: &dyn Surface, row: [f64; 4], y: f64, h: f64, over: bool, edges: [Edge; 2]) {
    let mut bed = sidetrack_bed(ground, row, y, h);
    let mut top = bed;
    let e = &mut top.elements;
    e[0] *= STONE_WIDTH / WIDTH;
    e[2] *= STONE_WIDTH / WIDTH;
    if e[5] > 1.25 {
        e[5] = 0.61;
        e[13] = (y + h) / 2. + 0.035;
        bed.elements[5] -= 0.55;
        bed.elements[13] -= 0.275;
        b.add(&WALL, Mat::SEOUL_PIER, &bed, 0x99968c);
    } else if over {
        // A concrete slab closes the gravel from below. Its thickness is an estimate.
        const SLAB: f64 = 0.3;
        let e = &mut bed.elements;
        e[13] += (SLAB - e[5]) / 2. - 0.02;
        e[5] = SLAB;
        b.add(paving, Mat::CEMENT, &bed, 0x99968c);
    }
    if WEB_LOOK {
        b.add(paving, Mat::STONE, &top, 0x80776d);
    } else {
        draw_stone(b, paving, top, row, y, h, edges);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 한 구내의 높이는 어느 끝을 먼저 물어도 같다. 오이도의 4호선 장면에서 가운데의 두 선로는 넘기는 자리에서 본선과 한 높이다. 전에는
    /// 시흥 기지의 북쪽 끝(z 21000 위)을 먼저 물으면 5 m 밑의 땅에 놓였다.
    #[test]
    fn the_middle_roads_of_oido_keep_the_bank_whichever_end_is_asked_first() {
        use crate::scene::clearance::Clearance;
        use crate::seoul::map::terminal_yards::handover;
        use crate::seoul::network::Database;
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let yards = crate::seoul::pack::yards();
        let node = |x: f64, z: f64| {
            let ends = yards.values().flat_map(|rows| rows.iter()).flat_map(|&[a, b, u, v]| [[a, b], [u, v]]);
            let away = |p: &[f64; 2]| js::hypot(&[p[0] - x, p[1] - z]);
            ends.min_by(|p, q| away(p).total_cmp(&away(q))).unwrap()
        };
        let north = node(-20480.9, 19816.5);
        for c in db.trunk("K4") {
            let [[x, rail, z], [u, _, v]] = handover(&c).unwrap();
            // 두 본선 사이의 5분의 2와 5분의 3은 가운데의 두 선로다.
            for share in [0.4, 0.6] {
                let own = node(mix(x, u, share), mix(z, v, share));
                for first in [north, own] {
                    let envelope = Clearance::new(&c);
                    let levels = SidetrackLevels::default();
                    let ask = |[x, z]: [f64; 2]| levels.at(&yards, &|_: f64, _: f64| 9., &|x, z| envelope.adjacent(x, z), &c, x, z);
                    ask(first);
                    let level = ask(own) + RAIL_TOP;
                    assert!(js::abs(level - rail) < 0.3, "{} {own:?} 먼저 {first:?}: 본선 {rail:.2}, 측선 {level:.2}", c.dir);
                }
            }
        }
    }

    /// 점의 간격이 다른 두 갈래. 처음에는 크로싱에서 15 cm쯤 어긋나고, 풀면 2 cm 안에서 만난다. 8 %와 낮추는
    /// 한도도 지킨다.
    #[test]
    fn the_legs_of_a_fork_are_level_up_to_the_crossing() {
        let places = [([0., 0.], 1.), ([-18., 0.], 1.), ([17.4, 0.], 1.5), ([34.8, 0.], 1.9), ([12.6, 1.6], 1.2), ([25.2, 3.2], 1.3)];
        let links = [(1, 0), (0, 2), (2, 3), (0, 4), (4, 5)];
        let solve = |order: [usize; 6]| {
            let mut nodes: Vec<Node> = order.map(|i| Node { x: places[i].0[0], z: places[i].0[1], y: places[i].1, held: false, edges: vec![] }).into();
            let of = |i: usize| order.iter().position(|k| *k == i).unwrap();
            for (a, b) in links {
                let (a, b) = (of(a), of(b));
                let drop = 0.08 * js::hypot(&[nodes[a].x - nodes[b].x, nodes[a].z - nodes[b].z]);
                nodes[a].edges.push(Link { to: b, drop });
                nodes[b].edges.push(Link { to: a, drop });
            }
            let place = |i: usize, t: f64| Place { ends: [places[0].0, places[i].0], t };
            let index = |at: [f64; 2]| order.iter().position(|i| places[*i].0 == at);
            level_forks(&mut nodes, &index, vec![(places[0].0, vec![[place(2, 11.8 / 17.4), place(4, 11.8 / 12.6)]])]);
            (0..6).map(|i| nodes[of(i)].y).collect::<Vec<f64>>()
        };
        let apart = |y: &[f64]| js::abs(mix(y[0], y[2], 11.8 / 17.4) - mix(y[0], y[4], 11.8 / 12.6));
        let before = places.map(|p| p.1);
        assert!(apart(&before) > 0.1);
        let y = solve([0, 1, 2, 3, 4, 5]);
        assert!(apart(&y) < 0.02, "{y:?}");
        for (p, q) in y.iter().zip(before) {
            assert!(*p >= q - 0.1 - 1e-9 && *p < q + 0.15, "{y:?}");
        }
        for (a, b) in links {
            let ([x, z], [u, v]) = (places[a].0, places[b].0);
            assert!(js::abs(y[a] - y[b]) <= 0.08 * js::hypot(&[x - u, z - v]) + 1e-9, "{y:?}");
        }
        // 들어온 자리가 달라도 같다.
        for (p, q) in solve([5, 3, 1, 4, 2, 0]).iter().zip(&y) {
            assert!(js::abs(p - q) < 1e-9);
        }
    }
    /// 줄기의 본선에 닿은 점은 그대로이고, 갈래의 나머지 점만 움직여 크로싱에서 만난다.
    #[test]
    fn a_fork_beside_the_mains_leaves_their_level_alone() {
        let node = |x: f64, z: f64, y: f64, held: bool, to: &[usize]| {
            let edges = to.iter().map(|to| Link { to: *to, drop: 1. }).collect();
            Node { x, z, y, held, edges }
        };
        let places = [[0., 0.], [17.4, 0.], [12.6, 1.6]];
        let mut nodes = vec![node(0., 0., 1., false, &[1, 2]), node(17.4, 0., 1.5, true, &[0]), node(12.6, 1.6, 1.2, false, &[0])];
        let place = |i: usize, t: f64| Place { ends: [places[0], places[i]], t };
        let index = |at: [f64; 2]| places.iter().position(|p| *p == at);
        level_forks(&mut nodes, &index, vec![(places[0], vec![[place(1, 11.8 / 17.4), place(2, 11.8 / 12.6)]])]);
        assert_eq!(nodes[1].y, 1.5);
        let apart = mix(nodes[0].y, nodes[1].y, 11.8 / 17.4) - mix(nodes[0].y, nodes[2].y, 11.8 / 12.6);
        assert!(js::abs(apart) < 0.02, "{apart}");
    }
    #[test]
    fn rail_fed_yards_hold_their_side_tracks() {
        let yards = crate::seoul::pack::yards();
        let middles: Vec<_> = yards.values().flat_map(|rows| rows.iter()).map(|&[a, b, u, v]| ((a + u) / 2., (b + v) / 2.)).collect();
        let count = |feed: Feed| middles.iter().filter(|p| yard_feed(p.0, p.1) == feed).count();
        assert_eq!((count(Feed::Rail), count(Feed::Guide)), (1022, 175));
    }
}
