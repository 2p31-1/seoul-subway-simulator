//! `src/scene/sidetrack-support.ts`.
use super::ballast::beside::{self, Edge};
use super::clearance::Adjacent;
use super::geometry::Batch;
use super::geumjeong::gyeongbu_rail;
use super::land::{Surface, Yards};
use super::other_lines::partners;
use super::pits::platforms;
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
        // Line 4 shares the Ansan line's embankments south of Geumjeong.
        || c.line.code == "K4" && z > 21000.
        // The leads of the depot at Jangam meet Line 7 on its own bank, 2 m above the field.
        || c.line.code == "K7" && c.line.shared;
    let mut point = |nodes: &mut Vec<Node>, x: f64, z: f64| -> usize {
        *known.entry(key(x, z)).or_insert_with(|| {
            let level = ground.ground(x, z);
            let mut y = level;
            let main = gyeongbu_rail(c, x, z);
            if follow && (main.is_none() || c.line.code != "K4") {
                let Adjacent { height, distance } = adjacent(x, z);
                // A deep road cutting below the railway must not make one endpoint
                // fall to the street. Conversely, never pull a surface yard underground.
                y = mix(js::max(level, height - 0.58), level, smoothstep(23., 58., distance));
            }
            if let Some((rail, part)) = main {
                // The Gyeongbu line keeps its own level where Line 4 goes under and over it.
                y = mix(y, js::max(level, rail - 0.58), part);
            }
            // 인천2호선 밑의 공항철도는 제 선형의 높이에 있다. 여기서 올려야 그 위를 건너는 도로의 다리도 함께 오른다.
            if let Some(bed) = super::airport_beside::bed(c, x, z) {
                y = js::max(y, bed);
            }
            nodes.push(Node { x, z, y, edges: vec![] });
            nodes.len() - 1
        })
    };
    point(&mut nodes, x, z);
    let mut n = 0;
    while n < nodes.len() {
        let (px, pz) = (nodes[n].x, nodes[n].z);
        for &[x, z, u, v] in joined(yards, px, pz) {
            let to = if px == x && pz == z { point(&mut nodes, u, v) } else { point(&mut nodes, x, z) };
            let drop = 0.08 * js::hypot(&[px - nodes[to].x, pz - nodes[to].z]);
            nodes[n].edges.push(Link { to, drop });
        }
        n += 1;
    }
    if c.line.code == "Kc" {
        yongsan_level(ground, c, &mut nodes);
    }
    // Carry high points out along the rails, raising only the lower end
    // of a steep segment. 8% is a scenery limit, not a surveyed gradient.
    let mut queue: Vec<usize> = (0..nodes.len()).collect();
    let mut n = 0;
    while n < queue.len() {
        let p = queue[n];
        for e in 0..nodes[p].edges.len() {
            let Link { to, drop } = nodes[p].edges[e];
            if nodes[to].y < nodes[p].y - drop {
                nodes[to].y = nodes[p].y - drop;
                queue.push(to);
            }
        }
        n += 1;
    }
    meet_mains(ground, c, &mut nodes);
    nodes
}
/// 줄기가 그리는 경부 본선은 남영 북쪽에서 끝나고 배경 선로가 이어받는다. 그 끝에서 두 선로의 높이를 맞추고,
/// 옆으로 45 m에 걸쳐 배경 선로의 높이로 돌아간다. 서울역 쪽으로는 서울 급행이 달리는 높이를 승강장까지 따른다.
/// 그래야 1호선에서 보는 선로와 급행이 달리는 선로가 같은 높이에 있다.
fn meet_mains(ground: &dyn Surface, c: &Course, nodes: &mut [Node]) {
    let Some(([x, z], [dx, dz], rail)) = north_end(c) else { return };
    for p in nodes {
        let (u, v) = (p.x - x, p.z - z);
        let t = u * dx + v * dz;
        // 급행의 선로는 서울역 쪽에서 동쪽으로 비켜난다. 본선의 연장선과 그 선로 사이는 같은 높이다.
        let (east, bay) = (v * dx - u * dz, js::max(toward_seoul(p.z) - x - t * dx, 0.));
        let q = js::max(0., js::max(east - bay, -east));
        let away = js::max(smoothstep(12., 45., q), js::max(smoothstep(850., 1050., t), smoothstep(20., 80., -t)));
        if away < 1. {
            let rail = north_end_level(c, t).filter(|_| t > 0.).unwrap_or(rail);
            p.y = js::max(ground.ground(p.x, p.z), mix(rail - 0.58, p.y, away));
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

    #[test]
    fn rail_fed_yards_hold_their_side_tracks() {
        let yards = crate::seoul::pack::yards();
        let middles: Vec<_> = yards.values().flat_map(|rows| rows.iter()).map(|&[a, b, u, v]| ((a + u) / 2., (b + v) / 2.)).collect();
        let count = |feed: Feed| middles.iter().filter(|p| yard_feed(p.0, p.1) == feed).count();
        assert_eq!((count(Feed::Rail), count(Feed::Guide)), (1022, 175));
    }
}
