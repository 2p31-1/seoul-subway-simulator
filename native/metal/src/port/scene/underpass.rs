//! 철길 밑을 지나는 지하차도.
//!
//! 지도 자료는 터널 도로를 빼고 만들어, 도로가 철길 앞에서 끊기고 차가 그 앞에서 사라졌다. 빠진 토막은
//! scripts/seoul/road-underpasses.py가 OSM에서 뽑는다. 여기서는 그 토막을 도로망에 넣고, 내려가는 길의
//! 땅을 도로 폭만큼만 파내 옹벽을 세우고, 철길 밑에는 벽과 천장과 등을 놓는다.
//!
//! 벽의 두께와 난간의 높이는 실제로 잰 값이 아니다. 깊이는 버스가 지나는 높이에 맞춘 어림이고, OSM에 더 낮은
//! 통과 높이가 적힌 굴(`LIMITS`)만 그 값을 따른다.
use super::bore_room::Room;
use super::geometry::Batch;
use super::rail_ground::{YARD, on_bank, within};
use super::road_bank::{Banks, Brink};
use super::road_corner::footway;
use super::road_grade::{Ground, RoadGrade};
use super::road_network::{Edit, Road, RoadId, RoadKind, RoadNetwork};
use super::road_over::{DOWN, under};
use super::stair_pit::{LAMPS, STONE, Sheet, materials};
use super::subway_entrances::to_entrance;
use crate::geom::{Color, Vector3, rgb, v3};
use crate::js;
use crate::lines::mix;
use crate::model::Draw;
use crate::seoul::map::l1::on_viaduct;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

/// 도로면에서 천장까지.
const ROOM: f64 = 4.55;
/// OSM의 maxheight가 여느 굴보다 낮은 지하차도(m). 줄기의 번호와 이름이다.
const LIMITS: &[(f64, &str, f64)] = &[
    (900041., "백범로", 4.),
    (900050., "행당지하보차도", 2.2),
    (900057., "도봉로150길", 2.),
    (900062., "대림로", 3.5),
    (900070., "이촌로", 4.1),
    (900071., "답십리굴다리지하차도", 2.8),
    (900076., "흥선지하차도", 3.8),
    (900090., "성정지하도", 2.1),
    (900183., "삼성지하차도", 4.),
    (900222., "답십리굴다리지하차도", 2.8),
    (900223., "답십리굴다리지하차도", 2.8),
    (900224., "답십리굴다리지하차도", 2.8),
    (900241., "삼성지하차도", 4.),
];
/// 제한 높이보다 천장이 이만큼 높다. 어림이다.
const SPARE: f64 = 0.15;
/// 지붕 위에서 나무가 서는 가장 얕은 흙(m). 지하철 역 위의 길에 가로수를 세우는 깊이와 같고, 어림이다.
const ROOTS: f64 = 1.5;
/// 도로면에서 천장까지의 가장 낮은 값.
pub fn headroom(r: &Road) -> f64 {
    let limit = LIMITS.iter().find(|l| buried(r) && l.0 == r.salt);
    limit.map_or(LOW, |l| js::min(LOW, l.2 + SPARE))
}
/// 천장 위의 바닥판.
const SLAB: f64 = 0.5;
/// 차도 가장자리에서 벽까지. 낮은 턱이 있는 좁은 점검 통로다.
const LEDGE: f64 = 0.85;
const KERB: f64 = 0.2;
/// 옹벽 위 난간의 두께와 높이.
const THICK: f64 = 0.28;
const PARAPET: f64 = 0.65;
/// 나란한 두 굴이 가까워 벽을 나누는 데서, 두 굴의 가운데에서 벽의 면까지. 벽의 두께는 이 두 배이고, 어림이다.
const MIDDLE: f64 = 0.06;
/// 내려가는 길이 땅보다 이만큼 낮으면 옹벽이 있다.
const LEAST: f64 = 0.35;
/// 어귀에서 옹벽을 찾아 나가는 거리.
const REACH: f64 = 230.;
const STEP: f64 = 4.;
/// 굴 위의 땅이 얕으면 천장을 여기까지 낮추고 지붕을 얇게 한다. 그래도 땅이 더 낮으면 지붕이 드러난다.
pub const LOW: f64 = 4.42;
const LID: f64 = 0.1;
/// 비우는 굴의 바닥이 도로면 밑으로 들어가는 깊이. 턱의 밑과 같다.
const UNDER: f64 = 0.1;
/// 지붕이 땅 위로 이보다 많이 드러나고 그 위에 아무것도 없으면 지붕을 놓지 않는다.
const BARE: f64 = 0.5;
/// 측선까지 닿지 않게 적힌 굴: 줄기, 지도의 어귀, 옮긴 어귀. 어귀 앞의 길이 측선을 가로질러 건널목의 높이로
/// 들리고, 굴이 열차 자리를 막았다(안양 북쪽의 청원지하차도, 측선은 어귀에서 2.8 m 앞). 옮긴 8 m는 추정이다.
const SHORT: (f64, [f64; 2], [f64; 2]) = (900054., [-5174., 17796.], [-5181.2, 17799.4]);
/// 철길이 아니라 다른 길 밑을 지나서 road-underpasses.json에 없는 굴: 줄기, 이름, 차가 달리는 차례의 두 어귀.
/// 병점 북쪽의 봉영로. 철길 밑에서 올라오던 두 차도가 앞의 길에 못 미쳐 끊기고, 138 m와 132 m 앞에서 폭과 차로가
/// 같은 두 차도로 다시 나온다. 굴이라는 것과 그 비탈은 추정이다.
const HIDDEN: [(f64, &str, [[f64; 2]; 2]); 2] = [
    (900301., "봉영로", [[4685.2, 38830.3], [4632.5, 38959.3]]),
    (900302., "봉영로", [[4659.5, 38966.8], [4709.9, 38844.5]]),
];
/// 지도의 줄이 빠져 지하차도 앞에서 끊긴 길. 40 m가 넘는 토막은 넣을 때 나눈다(`nodes`).
struct Join {
    salt: f64,
    width: f64,
    /// 앞으로 가는 차로와 돌아오는 차로.
    lanes: [f64; 2],
    name: &'static str,
    /// 이것도 굴인가. 두 어귀는 첫 마디와 끝 마디다.
    under: bool,
    points: &'static [[f64; 2]],
}
const JOINS: [Join; 7] = [
    // 세평지하차도의 두 길이 덕영대로에 10~18 m 못 미쳐 1.9 m 깊이에서 끊겼다. 마디는 지도의 길이 이미 가진 끝점이고
    // (2236.9, 33731.6)만 덕영대로와 만나는 곳을 셈한 것이다. 이어진다는 것과 그 선은 추정이고, 폭과 차로 수는 앞뒤의 길과 같다.
    Join { salt: 900303., width: 7., lanes: [2., 0.], name: "", under: false, points: &[[2240., 33730.], [2236.9, 33731.6], [2226.9, 33736.8]] },
    Join {
        salt: 900304.,
        width: 7.,
        lanes: [2., 0.],
        name: "",
        under: false,
        points: &[[2231.1, 33744.], [2241.1, 33740.9], [2245., 33741.7], [2248.4, 33740.4]],
    },
    // 남위례의 북쪽 굴. 자료에 공사 중인 길(OSM 1472778024, 1472778028)이 빠져 양쪽이 3.2 m와 3.5 m 깊이에서 끊겼다. 선은 OSM을
    // 따르고, 남쪽 끝만 6 m 옮겨 헌릉로의 마디에 잇는다. 지금 길이 놓였다는 것과 폭은 추정이다.
    Join { salt: 900305., width: 5., lanes: [1., 1.], name: "", under: false, points: &[[14093., 11457.], [14127., 11401.]] },
    Join { salt: 900306., width: 5., lanes: [1., 1.], name: "", under: false, points: &[[14142., 11376.], [14182., 11301.]] },
    // 곤지암 동쪽의 굴에서 나와 선로와 나란히 가는 농로(OSM 584256525). 2.2 m 깊이에서 끊겼다. OSM에서는 어귀 앞에서 한 번에
    // 꺾이지만 옹벽이 이어지도록 모서리를 (33071.6, 24118.8)로 깎았다. 깎은 자리와 폭은 추정이다.
    Join {
        salt: 900307.,
        width: 5.,
        lanes: [1., 1.],
        name: "",
        under: false,
        points: &[[33068., 24115.], [33071.6, 24118.8], [33101., 24128.4], [33156.6, 24145.5], [33244.7, 24176.9], [33284., 24186.]],
    },
    // 상천과 가평 사이의 달전제3 B함(OSM 980755817, layer -1)과 이어지는 달전천벚꽃길(980446696). 둘 다 자료에 없어 앞의 길이
    // 2.8 m 깊이에서 끊겼다. 선과 이름은 OSM을 따르고 폭은 이웃한 달전제2 B함과 같다고 추정했다.
    Join {
        salt: 900308.,
        width: 5.,
        lanes: [1., 1.],
        name: "달전제3 B함",
        under: true,
        points: &[[45446., -25652.], [45443.4, -25659.9], [45441.2, -25668.6]],
    },
    Join {
        salt: 900309.,
        width: 5.,
        lanes: [1., 1.],
        name: "달전천벚꽃길",
        under: false,
        points: &[
            [45441.2, -25668.6],
            [45440.7, -25678.2],
            [45443.5, -25693.4],
            [45447.5, -25703.9],
            [45453.3, -25730.4],
            [45463.9, -25781.3],
            [45471.5, -25818.5],
            [45481.2, -25857.3],
            [45492., -25900.5],
        ],
    },
];
/// 이음의 마디. 40 m가 넘는 토막은 나눈다. 이웃한 토막의 끝이 비트까지 같도록 마디를 먼저 정한다.
fn nodes(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut out = vec![points[0]];
    for w in points.windows(2) {
        let n = js::ceil(js::hypot(&[w[1][0] - w[0][0], w[1][1] - w[0][1]]) / 40.);
        for i in js::range(1., n) {
            out.push([0, 1].map(|k| js::round(mix(w[0][k], w[1][k], i / n) * 10.) / 10.));
        }
        out.push(w[1]);
    }
    out
}
/// 신도림과 구로 사이 공원로의 굴을 1호선의 장면에서 다시 나눈 마디: 줄기, 마디, 굴로 남는 마디의 차례. 지도(OSM 468577893)의
/// 굴은 144.6 m로 네거리 밑까지 이어지지만, 1호선의 레일에서 잰 깊이는 1 m 안팎이라 네거리의 길과 같은 땅에 놓인다. 굴로 두면 3%로밖에
/// 오르지 못해 네거리의 길보다 2 m 낮고, 그 길의 풀 비탈이 차도를 덮었다. 둑 밑의 43 m만 굴로 두고 나머지는 땅 위의 길로 잇는다. 굴의 두
/// 끝은 선로의 바깥에서 8~9 m 떨어진 자리로 잡은 추정이다. (-8067.1, 6722.1)은 유턴하는 길의 가운데 줄과 만나는 곳을 셈한 것이다.
/// 2호선과 신정지선의 장면에서도 1호선의 배경 선로가 같은 높이에 있으므로(line_one_beside.rs) 똑같이 나눈다.
const GONGWON: (f64, [[f64; 2]; 7], [usize; 2]) = (
    900079.,
    [[-8142., 6619.], [-8119.6, 6649.9], [-8107., 6667.2], [-8094.4, 6684.5], [-8080.8, 6703.3], [-8067.1, 6722.1], [-8057., 6736.]],
    [1, 3],
);
/// 공원로의 굴을 `GONGWON`대로 나눈다.
pub fn split_gongwon(roads: &mut RoadNetwork) {
    let (salt, points, [from, to]) = GONGWON;
    let mut old = None;
    for cell in (-34..=-32).flat_map(|i| (25..=27).map(move |j| (i, j))) {
        roads.edit(cell, |r| {
            if r.salt != salt || !buried(r) {
                return Edit::Keep;
            }
            old.get_or_insert_with(|| r.clone());
            Edit::Drop
        });
    }
    let Some(old) = old else { return };
    let mut chain = 0.;
    for (i, w) in points.windows(2).enumerate() {
        let ([x, z], [u, v]) = (w[0], w[1]);
        let kind = if (from..to).contains(&i) { RoadKind::Under { mouths: [points[from], points[to]] } } else { RoadKind::Mapped };
        let road = Road { x, z, u, v, chain: js::round(chain * 10.), kind, mapped: None, ..old.clone() };
        chain += road.length();
        roads.push(road.cell(), road);
    }
}
/// 세평지하차도의 이음(`JOINS`)에 이어지는 지도의 두 길이 시작하는 마디.
const APPROACHES: [[f64; 2]; 2] = [[2226.9, 33736.8], [2216.1, 33751.]];
/// 큰길까지 짧게 올라와야 해서 좁은 길의 비탈(11.5%)을 쓰는 길. 여느 폭의 8.5%로는 덕영대로가 1 m 넘게 꺼진다. 추정이다.
pub fn steep(r: &Road) -> bool {
    JOINS.iter().any(|j| j.salt == r.salt) || r.width == 7. && !r.bridge && APPROACHES.contains(&[r.x, r.z])
}
fn hidden(r: &Road) -> bool {
    buried(r) && HIDDEN.iter().any(|h| h.0 == r.salt)
}
/// 굴에서 1 m에 오를 수 있는 높이. 길 밑의 굴은 앞뒤의 자동차길과 같은 비탈로 오른다.
pub fn climb(r: &Road) -> f64 {
    if hidden(r) { 0.055 } else { 0.03 }
}

/// 빠진 토막을 도로망에 넣는다.
pub fn underpasses(roads: &mut RoadNetwork) {
    let rows: Vec<([f64; 16], String)> = serde_json::from_str(include_str!("../data/road-underpasses.json")).unwrap();
    let mut added = Vec::with_capacity(rows.len());
    // 차로를 고친 길의 어귀는 그 길과 함께 옮긴다.
    let mut moved = HashMap::new();
    let point = |x: f64, z: f64| [x, z].map(|v| js::round(v * 10.) as i32);
    for ([x, z, u, v, a, b, c, d, width, forward, back, salt, chain, begin, end, speed], name) in rows {
        let mut road = Road {
            x,
            z,
            u,
            v,
            width,
            chained: true,
            forward,
            back,
            salt,
            chain,
            begin,
            end,
            speed,
            name: (!name.is_empty()).then(|| name.into()),
            kind: RoadKind::Under { mouths: [[a, b], [c, d]] },
            ..Road::default()
        };
        super::road_lanes::relane(&mut road);
        moved.insert((salt as i64, point(x, z)), [road.x, road.z]);
        moved.insert((salt as i64, point(u, v)), [road.u, road.v]);
        added.push(road);
    }
    // 차로는 그대로여도 어귀에 닿는 거리의 길만 옮겨진 곳이 있다(도농로, 답십리).
    let at = |road: &Road, [x, z]: [f64; 2]| (road.salt as i64, point(x, z));
    let mouths = added.iter().filter_map(|r| if let RoadKind::Under { mouths } = r.kind { Some(mouths.map(|p| at(r, p))) } else { None });
    let mouths: Vec<_> = mouths.flatten().collect();
    let streets = super::road_lanes::moved_ends(&mouths.iter().map(|m| m.1).collect());
    for m in mouths {
        if let (Some(to), Some(street)) = (moved.get_mut(&m), streets.get(&m.1)) && point(to[0], to[1]) == m.1 {
            *to = *street;
        }
    }
    let mut placed = Vec::with_capacity(added.len());
    for mut road in added {
        let place = |p: [f64; 2]| moved.get(&at(&road, p)).copied().unwrap_or(p);
        if road.mapped.is_none() {
            let [a, b] = [[road.x, road.z], [road.u, road.v]].map(place);
            ([road.x, road.z], [road.u, road.v]) = (a, b);
        }
        if let RoadKind::Under { mouths } = road.kind {
            let mouths = mouths.map(|[x, z]| moved.get(&(road.salt as i64, point(x, z))).copied().unwrap_or([x, z]));
            road.kind = RoadKind::Under { mouths };
        }
        if road.salt == SHORT.0 && [road.x, road.z] == SHORT.1 {
            lengthen(roads, &mut road);
        }
        placed.push(road);
    }
    if !crate::material::WEB_LOOK {
        pair_nodes(&mut placed);
    }
    for road in placed {
        roads.push(road.cell(), road);
    }
    for (salt, name, mouths) in HIDDEN {
        let [a, b] = mouths;
        let n = js::ceil(js::hypot(&[b[0] - a[0], b[1] - a[1]]) / 40.);
        // 이웃한 토막의 끝이 비트까지 같도록 마디를 먼저 정한다. 양 끝은 지도의 길과 같은 값이다.
        let node = |i: f64| if i == n { b } else { [0, 1].map(|k| js::round(mix(a[k], b[k], i / n) * 10.) / 10.) };
        let mut chain = 0.;
        for i in js::range(0., n) {
            let ([x, z], [u, v]) = (node(i), node(i + 1.));
            let kind = RoadKind::Under { mouths };
            let road = Road { x, z, u, v, width: 27., chained: true, forward: 8., salt, chain: js::round(chain * 10.), name: Some(name.into()), kind, ..Road::default() };
            chain += road.length();
            roads.push(road.cell(), road);
        }
    }
    for &Join { salt, width, lanes: [forward, back], name, under, points } in &JOINS {
        let points = nodes(points);
        let yaw = |w: &[[f64; 2]]| js::atan2(w[1][0] - w[0][0], w[0][1] - w[1][1]);
        // 이음 안에서 꺾이는 각(1/100 rad).
        let turns: Vec<f64> = points.windows(3).map(|w| js::round(100. * (yaw(&w[1..]) - yaw(w)))).collect();
        let mut chain = 0.;
        for (i, w) in points.windows(2).enumerate() {
            let ([x, z], [u, v]) = (w[0], w[1]);
            let begin = if i == 0 { 0. } else { turns[i - 1] };
            let end = turns.get(i).copied().unwrap_or(0.);
            let mut road = Road { x, z, u, v, width, forward, back, salt, chain: js::round(chain * 10.), begin, end, ..Road::default() };
            // 지도의 좁은 길에는 차가 다니지 않는다.
            road.chained = width >= 6. || under;
            road.name = (!name.is_empty()).then(|| name.into());
            if under {
                road.kind = RoadKind::Under { mouths: [points[0], points[points.len() - 1]] };
            }
            chain += road.length();
            roads.push(road.cell(), road);
        }
    }
}
/// `SHORT`의 어귀를 옮긴다. 앞의 길을 그만큼 줄이고 굴에 한 토막을 더한다.
fn lengthen(roads: &mut RoadNetwork, road: &mut Road) {
    let (_, [x, z], to) = SHORT;
    let cells = |q: f64| ((q - 60.) / 250.).floor() as i32..=((q + 60.) / 250.).floor() as i32;
    for cell in cells(x).flat_map(|i| cells(z).map(move |j| (i, j))) {
        roads.edit(cell, |r| match [r.u, r.v] == [x, z] && !buried(r) {
            true => Edit::Replace(Box::new(Road { u: to[0], v: to[1], ..r.clone() })),
            false => Edit::Keep,
        });
    }
    let RoadKind::Under { mouths } = &mut road.kind else { return };
    mouths[0] = to;
    let first = Road { x: to[0], z: to[1], u: x, v: z, ..road.clone() };
    road.chain = js::round(first.length() * 10.);
    roads.push(first.cell(), first);
}

/// 겹친 두 굴에서 마주 보는 두 마디가 길을 따라 어긋나도 되는 거리(m). 굴의 비탈이 3%라 턱은 5 cm를 넘지 않는다.
pub const FACING: f64 = 1.5;
/// 길 `r`의 끝 `p`를 나란히 겹친 다른 길 `o`의 첫 끝에서 길을 따라 잰 것. `o`의 끝을 넘으면 음수이거나 길이보다 크다. 거슬러 달리는
/// 길도 센다. 두 차도 사이에 나누는 벽이 설 틈(`Walls::add`)이 있거나 30도 넘게 엇갈리면 없다.
pub fn facing(r: &Road, o: &Road, [x, z]: [f64; 2]) -> Option<f64> {
    const SLANT: f64 = 0.5;
    const WALL: f64 = 0.22;
    let (l, n) = (r.length(), o.length());
    if r.salt == o.salt || l < 0.01 || n < 0.01 {
        return None;
    }
    let (dx, dz) = ((o.u - o.x) / n, (o.v - o.z) / n);
    let sine = ((r.u - r.x) * dz - (r.v - r.z) * dx) / l;
    let (t, q) = ((x - o.x) * dx + (z - o.z) * dz, (z - o.z) * dx - (x - o.x) * dz);
    (js::abs(sine) < SLANT && js::abs(q) < (r.width + o.width) / 2. + WALL).then_some(t)
}
/// 차도가 겹친 두 굴의 토막을 서로의 마디에서 나눈다. 높이는 마디에서만 정해지고 그 사이는 곧은 비탈이므로, 마디가 어긋나 있으면 두 굴의
/// 높이를 어떻게 맞추어도 그 사이에 턱이 남는다(농심로, 강변북로, 숙곡지하차도, 봉영로). 나눈 마디는 본래의 선 위에 있어 길의 자리는
/// 그대로다. 높이는 `road_grade.rs`가 묶는다.
fn pair_nodes(bores: &mut Vec<Road>) {
    let first: Vec<(Road, [f64; 2])> = bores.iter().flat_map(|r| ends(r).map(|p| (r.clone(), p))).collect();
    for (r, p) in &first {
        let mut i = 0;
        while i < bores.len() {
            let inner = FACING..=bores[i].length() - FACING;
            if let Some(t) = facing(r, &bores[i], *p).filter(|t| inner.contains(t)) {
                let rest = divide(&mut bores[i], t);
                bores.insert(i + 1, rest);
                i += 1;
            }
            i += 1;
        }
    }
}
/// 길을 첫 끝에서 `t`만큼 간 자리에서 자르고 나머지를 준다. 지도에 있던 두 끝도 같은 몫에서 나눈다.
fn divide(road: &mut Road, t: f64) -> Road {
    let share = t / road.length();
    let middle = |[x, z, u, v]: [f64; 4]| [mix(x, u, share), mix(z, v, share)].map(|v| js::round(v * 10.) / 10.);
    let [x, z] = middle([road.x, road.z, road.u, road.v]);
    let mut rest = Road { x, z, chain: road.chain + js::round(t * 10.), begin: 0., ..road.clone() };
    (road.u, road.v, road.end) = (x, z, 0.);
    if let (Some(from), Some(to)) = (road.mapped.as_deref_mut(), rest.mapped.as_deref_mut()) {
        let [x, z] = middle(from.0);
        (from.0[2], from.0[3], to.0[0], to.0[1]) = (x, z, x, z);
    }
    rest
}

/// 차도까지 크게 겹치는 나란한 두 굴의 토막인가. 어귀의 윗벽과 그 앞의 짧은 길을 맞출 때 쓰고, 높이는 `facing`인 마디끼리 묶는다.
/// 양원역 남쪽의 두 차도는 폭이 7 m인데 가운데가 4.5 m 떨어져 있다. `OVER`보다 적게 겹치면 세지 않으며, 그 값은 어림이다.
/// 가로지르는 굴과, 서로 거슬러 달리는 일방통행의 두 굴은 세지 않는다. 한 어귀에서 들어가 굴 안에서 갈라지는 두 길(농심로)도 뺀다.
/// 어귀가 하나라 윗벽을 나눌 자리가 없다.
pub fn doubled(r: &Road, o: &Road) -> bool {
    const OVER: f64 = 2.;
    const SPOTS: i32 = 8;
    let (l, n) = (r.length(), o.length());
    let (RoadKind::Under { mouths }, RoadKind::Under { mouths: others }) = (r.kind, o.kind) else { return false };
    if r.salt == o.salt || l < 1. || n < 1. || mouths.iter().any(|p| others.contains(p)) {
        return false;
    }
    let (own, way) = ([(r.u - r.x) / l, (r.v - r.z) / l], [(o.u - o.x) / n, (o.v - o.z) / n]);
    let (cos, sine) = (own[0] * way[0] + own[1] * way[1], own[0] * way[1] - own[1] * way[0]);
    if js::abs(sine) > 0.1 || cos < 0. && r.back == 0. && o.back == 0. {
        return false;
    }
    let over = |i: &i32| {
        let t = l * f64::from(*i) / f64::from(SPOTS);
        let (a, b) = (r.x + own[0] * t - o.x, r.z + own[1] * t - o.z);
        (0. ..=n).contains(&(a * way[0] + b * way[1])) && js::abs(b * way[0] - a * way[1]) < (r.width + o.width) / 2. - OVER
    };
    (0..=SPOTS).filter(over).count() > 1
}

/// 땅보다 낮게 지나는 토막.
#[derive(Clone, Debug)]
pub struct Trench {
    /// 철길 밑이라 천장이 있다.
    pub covered: bool,
    /// 두 끝에서 옆으로 1 m 나간 자리를 왼쪽(`q`가 음수)과 오른쪽에 따로 둔다. 꺾이는 곳에서 이웃 토막의 벽과 만난다.
    across: [[[f64; 2]; 2]; 2],
    /// 더 좁은 길로 이어지는 끝에서 폭이 줄어드는 자리를 막는 벽이 시작하는 거리. 왼쪽과 오른쪽.
    shoulder: [Option<[f64; 2]>; 2],
    /// 곧게 이어지는 토막.
    next: [Option<RoadId>; 2],
    /// 천장이 시작하거나 끝나는 끝.
    mouth: [bool; 2],
    /// `Run::steps`의 칸마다, 굴로 적혀 있어도 하늘이 열린 칸인가.
    open: Vec<bool>,
}
impl Trench {
    /// 길이의 `share`만큼(0~1) 간 자리에 천장이 있는가.
    fn roofed_at(&self, share: f64) -> bool {
        let last = self.open.len().max(1) - 1;
        let step = (js::max(0., share) * self.open.len() as f64) as usize;
        self.covered && !self.open.get(step.min(last)).is_some_and(|open| *open)
    }
}
fn ends(r: &Road) -> [[f64; 2]; 2] {
    [[r.x, r.z], [r.u, r.v]]
}
/// 길이 꺾여 이어지는 끝에서 옆으로 1 m 나간 자리(왼쪽, 오른쪽)와, 폭이 줄어드는 자리를 막는 벽이 시작하는 거리.
/// `own`은 길의 방향, `away`는 이 끝에서 바깥, `q`는 이어지는 길의 방향이다. `narrower`는 두 길의 반폭.
fn bend(own: [f64; 2], away: [f64; 2], q: [f64; 2], first: bool, narrower: Option<[f64; 2]>) -> ([[f64; 2]; 2], Option<[f64; 2]>) {
    let cos = q[0] * away[0] + q[1] * away[1];
    // 두 방향의 가운데에 수직인 쪽으로, 벽이 도로와 나란하도록 늘인다.
    let on = if first { [-away[0] - q[0], -away[1] - q[1]] } else { [q[0] + away[0], q[1] + away[1]] };
    let n = js::or(js::hypot(&on), 1.);
    let grow = 1. / js::max(0.8, js::sqrt((1. + cos) / 2.));
    let mitre = [-on[1] / n * grow, on[0] / n * grow];
    let Some([wide, small]) = narrower.filter(|[wide, small]| small / cos + 0.3 < *wide) else { return ([mitre; 2], None) };
    // 넓은 길의 꺾이는 안쪽은 비스듬히 자르면 제 모서리가 땅에 덮인다. 좁은 길의 벽은 거기까지 닿지 않으므로 곧게 자른다.
    let square = [-own[1], own[0]];
    let inner = square[0] * q[0] + square[1] * q[1];
    let (mut across, mut from) = ([mitre; 2], [small; 2]);
    if inner != 0. {
        let side = usize::from(inner > 0.);
        (across[side], from[side]) = (square, small / cos);
    }
    (across, Some(from))
}
pub fn half(r: &Road) -> f64 {
    r.width / 2. + LEDGE
}

/// 토막 위의 땅에 난 다른 길이나 역의 출구. `y`는 지하차도의 도로면이다.
fn carries(grade: &RoadGrade, r: &Road, [from, to]: [f64; 2], y: f64) -> bool {
    let (l, w) = (r.length(), half(r));
    let (dx, dz) = ((r.u - r.x) / l, (r.v - r.z) / l);
    let at = |t: f64, q: f64| [r.x + dx * t - dz * q, r.z + dz * t + dx * q];
    let middle = (from + to) / 2.;
    let [x, z] = at(middle, 0.);
    if to_entrance(x, z) < w + 6. {
        return true;
    }
    let cells = |q: f64| ((q - 60.) / 250.).floor() as i32..=((q + 60.) / 250.).floor() as i32;
    let around = cells(x).flat_map(|i| cells(z).map(move |j| (i, j))).flat_map(|c| grade.roads.corrected(c));
    let points: Vec<_> = [from, middle, to].into_iter().flat_map(|t| [-w, 0., w].map(|q| at(t, q))).collect();
    around.filter(|o| !buried(&grade.roads[*o])).any(|id| {
        let o = &grade.roads[id];
        let (n, Some(g)) = (o.length(), grade.known(id)) else { return false };
        if o.bridge || n < 1. || js::min(g.a, g.b) < y + 2. {
            return false;
        }
        let (ex, ez) = ((o.u - o.x) / n, (o.v - o.z) / n);
        points.iter().any(|[x, z]| {
            let (s, q) = ((x - o.x) * ex + (z - o.z) * ez, (z - o.z) * ex - (x - o.x) * ez);
            (0. ..=n).contains(&s) && js::abs(q) < o.width / 2. + 1.
        })
    })
}
/// 칸 위나 바로 옆에 선로가 있는가. 높은 고가의 선로는 세지 않는다.
///
/// 달리는 선로는 레일이 아니라 열차 자리의 꼭대기(레일 위 6.7 m)로 재므로, 레일이 도로보다 7.3 m 넘게 높으면 고가로 보게 된다.
/// 용산 북쪽의 새창로는 레일이 8.3 m쯤 높아 둑 밑인데도 굴이 되지 못했고, 둑의 비탈이 길을 막았다. 흙둑이면 더 높은 데까지 센다.
fn railed(grade: &RoadGrade, r: &Road, [from, to]: [f64; 2], y: f64) -> bool {
    let (l, t) = (r.length(), (from + to) / 2.);
    let (x, z) = (mix(r.x, r.u, t / l), mix(r.z, r.v, t / l));
    let turn = -js::atan2(r.u - r.x, r.v - r.z);
    // 노반의 비탈까지 덮는다.
    let (w, long) = (r.width + 4., to - from + 8.);
    /// 도로면에서 잰 한도와, 흙둑에서 더 세는 높이. 어림이다.
    const HIGH: f64 = 14.;
    const BANK: f64 = 3.;
    let near = |top: f64, most: f64| top != f64::NEG_INFINITY && top < y + most;
    let own = (grade.clearance)(x, z, w, long, turn);
    let c = &*grade.course;
    let bank = || on_bank(c, x, z) && !within(c, x, z, YARD).is_some_and(|d| on_viaduct(c, d));
    near(own, HIGH) || near(own, HIGH + BANK) && bank() || near(grade.tracks.below(x, z, w, long, turn), HIGH)
}
/// 칸을 건너는 선로 가운데 지붕보다 낮게 깔린 것이 있는가. 굴의 깊이는 토막에서 가장 높은 선로에 맞추는데, 달리는 선로에서 23 m
/// 넘게 떨어진 측선은 둘레의 땅까지 내려온다. 거기에 지붕을 놓으면 구내의 선로 위로 상자가 솟는다(용산의 새창로).
fn low_tracks(grade: &RoadGrade, r: &Road, [from, to]: [f64; 2], y: f64) -> bool {
    /// 지붕이 자갈 속으로 이만큼 들어가는 것은 보이지 않는다. 어림이다.
    const SUNK: f64 = 0.3;
    let (l, roof) = (r.length(), y + headroom(r) + LID);
    let turn = -js::atan2(r.u - r.x, r.v - r.z);
    [from, (from + to) / 2., to].into_iter().any(|t| {
        let (x, z) = (mix(r.x, r.u, t / l), mix(r.z, r.v, t / l));
        // 레일에서 노반까지는 달리는 선로도 측선과 같다.
        let own = (grade.clearance)(x, z, r.width, 0., turn) - under(&grade.course) + DOWN;
        let bed = js::max(own, grade.tracks.below(x, z, r.width, 0., turn));
        bed != f64::NEG_INFINITY && bed < roof - SUNK
    })
}
/// 토막을 길이를 따라 나눈 칸의 두 끝.
fn pieces(length: f64) -> Vec<[f64; 2]> {
    let n = js::max(1., js::ceil(length / STEP));
    js::range(0., n).map(|i| [length * i / n, length * (i + 1.) / n]).collect()
}
/// 둘레의 땅에서는 얕아도 선로를 받친 흙둑을 뚫고 지나는 굴의 토막. 지붕과 어귀가 없으면 길이 둑에 박힌다(신도림과 구로 사이의
/// 공원로). 달리는 선로가 다리나 고가로 건너는 굴은 한 칸이라도 있으면 통째로 빼서 땅 위의 길로 둔다(대림로). 선로가 위에 없는
/// 토막과 지붕보다 낮은 측선만 지나는 토막도 땅 위의 길로 남는다.
fn banked(grade: &RoadGrade, ids: &[RoadId]) -> HashSet<RoadId> {
    /// 승강장이 바로 위까지 뻗었지만 흙둑과 옹벽을 뚫고 지나는 굴의 줄기. `on_bank`는 승강장 옆을 둑으로 치지 않으므로 어귀의 틀이
    /// 없이 옹벽에 구멍만 났다. 배방역 옆의 한내로 두 차도다. 둑이라는 것은 장면에서 보았고 사진으로 확인하지는 않았다.
    const PLATFORMS: [i64; 2] = [900128, 900155];
    // 굴마다 달리는 선로가 건너는 칸이 모두 둑인가.
    let mut banks: HashMap<i64, bool> = HashMap::new();
    let mut under = vec![];
    for &id in ids.iter().filter(|id| buried(&grade.roads[**id]) && !hidden(&grade.roads[**id])) {
        let (r, Some(g)) = (&grade.roads[id], grade.known(id)) else { continue };
        let l = r.length();
        let turn = -js::atan2(r.u - r.x, r.v - r.z);
        let mut seen = false;
        for step in pieces(l) {
            let t = (step[0] + step[1]) / 2. / l;
            let (x, z) = (mix(r.x, r.u, t), mix(r.z, r.v, t));
            if !railed(grade, r, step, mix(g.a, g.b, t)) {
                continue;
            }
            seen |= !low_tracks(grade, r, step, mix(g.a, g.b, t));
            if (grade.clearance)(x, z, r.width, step[1] - step[0], turn) != f64::NEG_INFINITY {
                *banks.entry(r.salt as i64).or_insert(true) &= PLATFORMS.contains(&(r.salt as i64)) || on_bank(&grade.course, x, z);
            } else if super::line_one_beside::bed(&grade.course, x, z).is_some() {
                // 2호선의 장면에서는 달리는 선로가 아니라 배경으로 그리는 1호선이 그 둑 위에 있다.
                banks.entry(r.salt as i64).or_insert(true);
            }
        }
        if seen {
            under.push(id);
        }
    }
    under.into_iter().filter(|id| banks.get(&(grade.roads[*id].salt as i64)) == Some(&true)).collect()
}
/// 토막이 차지하는 자리에서 가장 낮은 땅.
fn lowest(grade: &RoadGrade, r: &Road) -> f64 {
    let (l, w) = (r.length(), half(r) + THICK);
    let (dx, dz) = ((r.u - r.x) / l, (r.v - r.z) / l);
    let points = [0., 0.25, 0.5, 0.75, 1.].into_iter().flat_map(|t| [-w, 0., w].map(|q| (t * l, q)));
    points.map(|(t, q)| (grade.ground)(r.x + dx * t - dz * q, r.z + dz * t + dx * q)).fold(f64::INFINITY, js::min)
}
/// 위로 다른 길이 지나거나 출구가 선 지하차도의 토막이 넘지 못할 도로면. 레일에 맞춘 깊이로는 땅이 낮아지는
/// 곳에서 지붕이 길과 보도를 덮는다(녹천지하차도, 대방지하차도). 더 파는 깊이의 한도는 어림이다.
pub fn sinks(grade: &RoadGrade, ids: &[RoadId]) -> Vec<Option<f64>> {
    const MOST: f64 = 3.2;
    let under = |id: RoadId| buried(&grade.roads[id]).then(|| grade.known(id)).flatten().map(|g| (&grade.roads[id], g));
    let soil = |r: &Road, t: f64| (grade.ground)(mix(r.x, r.u, t), mix(r.z, r.v, t));
    // 정말 땅 밑으로 내려가는 굴의 번호.
    let deep = |r: &Road, a: f64, b: f64| [0., 0.5, 1.].iter().any(|t| soil(r, *t) - mix(a, b, *t) > 2.5 - (LOW - headroom(r)));
    let salts: HashSet<i64> = ids.iter().filter_map(|id| under(*id)).filter(|(r, g)| deep(r, g.a, g.b)).map(|(r, _)| r.salt as i64).collect();
    let sink = |id: &RoadId| {
        let (r, g) = under(*id).filter(|(r, _)| salts.contains(&(r.salt as i64)) && r.length() >= 1.)?;
        let land = lowest(grade, r);
        let most = land - headroom(r) - LID - 0.06;
        let short = js::max(g.a, g.b) - most;
        let known = land - js::min(g.a, g.b) >= 1.5 && short > 0.05 && short < MOST;
        (known && carries(grade, r, [0., r.length()], js::min(g.a, g.b))).then_some(most)
    };
    ids.iter().map(sink).collect()
}
/// 지붕이 아직 다른 길이나 출구 앞의 땅 위로 드러난 토막과 더 내릴 깊이. `sinks`는 토막의 세 자리와 처음 푼
/// 높이만 보아서, 긴 토막의 사이를 건너는 좁은 길(방학지하차도)과 이웃이 내려가며 함께 얕아진 굴(덕영대로)을
/// 놓친다. 여기서는 그려지는 칸마다 본다. 더 파는 깊이의 한도는 어림이다.
pub fn uncovered(grade: &RoadGrade) -> HashMap<RoadId, f64> {
    const MOST: f64 = 5.;
    let mut out = HashMap::new();
    for (id, _, over) in bare_lids(grade) {
        let most = out.entry(id).or_insert(0.);
        *most = js::max(*most, over + 0.03);
    }
    out.retain(|_, over| *over < MOST);
    out
}

/// 지하차도와 거기로 내려가는 토막들. 높이가 정해진 뒤에 부른다.
pub fn trenches(grade: &RoadGrade, ids: &[RoadId]) -> HashMap<RoadId, Trench> {
    let roads = &*grade.roads;
    let key = |[x, z]: [f64; 2]| ((x + 0.).to_bits(), (z + 0.).to_bits());
    let level = |id: RoadId, i: usize| grade.known(id).map(|g| [g.a, g.b][i]);
    // 토막의 두 끝과 가운데 가운데 땅이 도로보다 가장 높은 만큼.
    let depth = |id: RoadId| {
        let (r, Some(g)) = (&roads[id], grade.known(id)) else { return f64::NEG_INFINITY };
        let at = |t: f64| (grade.ground)(mix(r.x, r.u, t), mix(r.z, r.v, t)) - mix(g.a, g.b, t);
        [0., 0.5, 1.].map(at).into_iter().fold(f64::NEG_INFINITY, js::max)
    };
    // 땅속 깊이 지나는 굴에서는 비탈이 길어 옹벽을 더 멀리까지 찾는다.
    let start = |id: RoadId| if hidden(&roads[id]) { -70. } else { 0. };
    let mut found = HashSet::new();
    let mut open = VecDeque::new();
    for &id in ids.iter().filter(|id| matches!(roads[**id].kind, RoadKind::Under { .. })) {
        if depth(id) > 2.5 - (LOW - headroom(&roads[id])) && found.insert(id) {
            open.push_back((id, start(id)));
        }
    }
    let mut shallow = banked(grade, ids);
    if found.is_empty() && shallow.is_empty() {
        return HashMap::new();
    }
    let mut meets: HashMap<(u64, u64), Vec<RoadId>> = HashMap::new();
    for &id in ids {
        let r = &roads[id];
        // 지하차도는 1 m보다 짧은 토막(양평의 시민로)도 앞뒤를 잇는다.
        let long = r.length() >= 1. || matches!(r.kind, RoadKind::Under { .. });
        if !r.bridge && !r.is_campus() && long {
            ends(r).into_iter().for_each(|p| meets.entry(key(p)).or_default().push(id));
        }
    }
    let heading = |id: RoadId, from: usize| {
        let (r, e) = (&roads[id], ends(&roads[id]));
        let (p, q, l) = (e[from], e[1 - from], r.length());
        [(q[0] - p[0]) / l, (q[1] - p[1]) / l]
    };
    // `id`의 끝 `i`에서 나가는 길 `o`가 곧게 이어지는 만큼(1이면 일직선).
    let ahead = |id: RoadId, i: usize, o: RoadId| {
        let (p, away) = (ends(&roads[id])[i], heading(id, i));
        let q = heading(o, usize::from(key(ends(&roads[o])[0]) != key(p)));
        -(q[0] * away[0] + q[1] * away[1])
    };
    // 같은 터널의 토막은 땅이 낮은 곳에서도 이어진다. 옹벽은 굴로 곧게 내려가는 길에만 있고, 다른 큰길을
    // 만나는 곳에서 끝난다. 가로지르는 길에는 여느 길처럼 둘레의 땅이 맞춰 내려온다(갈월동의 한강대로).
    while let Some((id, far)) = open.pop_front() {
        let salt = matches!(roads[id].kind, RoadKind::Under { .. }).then_some(roads[id].salt);
        for (i, p) in ends(&roads[id]).into_iter().enumerate() {
            let list = meets.get(&key(p)).map_or(&[][..], Vec::as_slice);
            let under = |o: RoadId| matches!(roads[o].kind, RoadKind::Under { .. });
            let crossed = !under(id) && list.iter().any(|o| *o != id && !under(*o) && roads[*o].width >= 6. && ahead(id, i, *o) <= 0.5);
            for &o in list {
                let r = &roads[o];
                if o != id && !under(o) && (crossed || ahead(id, i, o) <= 0.5) {
                    continue;
                }
                let far = if matches!(r.kind, RoadKind::Under { .. }) { start(o) } else { far + r.length() };
                if !found.contains(&o) && (Some(r.salt) == salt || far < REACH && depth(o) > LEAST) {
                    found.insert(o);
                    open.push_back((o, far));
                }
            }
        }
    }
    // 얕은 굴은 앞뒤의 길이 땅 위에 있으므로 거기까지 옹벽을 찾아 나가지 않는다.
    shallow.retain(|id| !found.contains(id));
    found.extend(&shallow);
    let covered = |id: RoadId| matches!(roads[id].kind, RoadKind::Under { .. });
    let of = |id: RoadId| {
        let r = &roads[id];
        let own = heading(id, 0);
        let mut out = Trench { covered: covered(id), across: [[[-own[1], own[0]]; 2]; 2], shoulder: [None; 2], next: [None; 2], mouth: [covered(id); 2], open: vec![] };
        for (i, p) in ends(r).into_iter().enumerate() {
            // 이 끝에서 곧게 이어지는 토막.
            let away = heading(id, i);
            let others = meets.get(&key(p)).into_iter().flatten().copied().filter(|o| *o != id);
            let straight = others.filter_map(|o| {
                let q = heading(o, usize::from(key(ends(&roads[o])[0]) != key(p)));
                let cos = -(q[0] * away[0] + q[1] * away[1]);
                (cos > 0.5).then_some((o, q, cos))
            });
            let Some((o, q, _)) = straight.max_by(|a, b| a.2.total_cmp(&b.2)) else { continue };
            out.next[i] = Some(o);
            if found.contains(&o) {
                out.mouth[i] &= !covered(o);
            }
            // 굴의 어귀에는 윗벽이 있으므로 하늘이 열린 두 길 사이에서만 폭의 차이를 막는다.
            let narrower = (found.contains(&o) && !covered(id) && !covered(o)).then(|| [half(r), half(&roads[o])]);
            (out.across[i], out.shoulder[i]) = bend(own, away.map(|v| -v), q, i == 0, narrower);
        }
        // 이 토막의 높이가 없는 이웃은 벽을 세울 근거가 없다.
        for i in 0..2 {
            out.next[i] = out.next[i].filter(|o| level(*o, 0).is_some());
        }
        out
    };
    let mut out: HashMap<_, _> = found.iter().map(|&id| (id, of(id))).collect();
    // 지붕이 땅 위로 드러나고 위에 아무것도 없는 칸은 옹벽만 세워 하늘을 연다. 얕은 굴은 선로 밑의 칸만 덮고, 지붕보다
    // 낮은 측선이 지나는 칸은 연다. 위로 길이 지난다고 덮으면 그 길에 맞춰 굴을 4 m 넘게 내리게 된다.
    let open = |id: RoadId| {
        let (r, g, trench) = (&roads[id], grade.known(id)?, out.get(&id)?);
        let run = Run { row: r, trench, ends: [g.a, g.b], length: r.length() };
        let bare = |step: [f64; 2]| {
            let t = (step[0] + step[1]) / 2.;
            let over = run.roof(t, &*grade.ground)[1] - run.soil(t, &*grade.ground);
            let (y, rails) = (run.level(t), railed(grade, r, step, run.level(t)));
            if shallow.contains(&id) { !rails || low_tracks(grade, r, step, y) } else { !rails && over > BARE && !carries(grade, r, step, y) }
        };
        Some(run.steps().into_iter().map(bare).collect::<Vec<_>>())
    };
    let opened: HashMap<RoadId, Vec<bool>> = found.iter().filter(|id| covered(**id)).filter_map(|&id| Some((id, open(id)?))).collect();
    // `id`의 끝 `i`에 닿은 칸이 열려 있는가.
    let bare = |id: RoadId, i: usize| opened.get(&id).is_some_and(|o| if i == 0 { o[0] } else { o[o.len() - 1] });
    let facing = |id: RoadId, i: usize, o: RoadId| bare(o, usize::from(key(ends(&roads[o])[0]) != key(ends(&roads[id])[i])));
    for (&id, trench) in &mut out {
        for i in 0..2 {
            let beyond = trench.next[i].is_some_and(|o| facing(id, i, o));
            trench.mouth[i] = covered(id) && !bare(id, i) && (trench.mouth[i] || beyond);
        }
    }
    for (id, open) in opened {
        out.get_mut(&id).unwrap().open = open;
    }
    out
}

/// 지붕이 다른 길이나 출구 앞의 땅 위로 0.3 m 넘게 드러난 칸: 토막, 가운데 자리, 드러난 높이.
pub fn bare_lids(grade: &RoadGrade) -> Vec<(RoadId, [f64; 2], f64)> {
    let mut ids: Vec<_> = grade.trenches.keys().copied().collect();
    ids.sort_unstable();
    let mut out = vec![];
    for id in ids {
        let Some(run) = Run::new(grade, id) else { continue };
        for (_, step) in run.steps().into_iter().enumerate().filter(|(i, _)| run.roofed(*i)) {
            let t = (step[0] + step[1]) / 2.;
            let over = run.roof(t, &*grade.ground)[1] - run.soil(t, &*grade.ground);
            if over > 0.3 && !railed(grade, run.row, step, run.level(t)) && carries(grade, run.row, step, run.level(t)) {
                out.push((id, run.place(t, 0.), over));
            }
        }
    }
    out
}

/// 한 토막을 길이를 따라 나눈 칸.
struct Run<'a> {
    row: &'a Road,
    trench: &'a Trench,
    ends: [f64; 2],
    length: f64,
}
impl<'a> Run<'a> {
    fn new(grade: &'a RoadGrade, id: RoadId) -> Option<Self> {
        let (row, trench) = (&grade.roads[id], grade.trenches.get(&id)?);
        let g = grade.known(id)?;
        Some(Self { row, trench, ends: [g.a, g.b], length: row.length() })
    }
    fn level(&self, t: f64) -> f64 {
        mix(self.ends[0], self.ends[1], t / self.length)
    }
    fn place(&self, t: f64, q: f64) -> [f64; 2] {
        let (r, k, [a, b]) = (self.row, t / self.length, self.trench.across.map(|end| end[usize::from(q > 0.)]));
        [mix(r.x + a[0] * q, r.u + b[0] * q, k), mix(r.z + a[1] * q, r.v + b[1] * q, k)]
    }
    fn at(&self, t: f64, q: f64, y: f64) -> Vector3 {
        let [x, z] = self.place(t, q);
        v3(x, y, z)
    }
    /// 길을 곧게 잰 구간 `span`이 옆 `q`의 줄에서 차지하는 구간. 두 끝을 비스듬히 자른 토막에서는 옆 줄의 길이가 길과 다르다.
    fn beside(&self, q: f64, span: [f64; 2]) -> [f64; 2] {
        let r = self.row;
        let [a, b] = [0., self.length].map(|t| {
            let [x, z] = self.place(t, q);
            ((x - r.x) * (r.u - r.x) + (z - r.z) * (r.v - r.z)) / self.length
        });
        span.map(|s| (s - a) / js::max(b - a, 0.01) * self.length)
    }
    fn steps(&self) -> Vec<[f64; 2]> {
        pieces(self.length)
    }
    /// 천장이 있는 칸인가.
    fn roofed(&self, step: usize) -> bool {
        self.trench.covered && !self.trench.open.get(step).is_some_and(|open| *open)
    }
    /// 도로면에서 가장 낮은 땅까지.
    fn soil(&self, t: f64, ground: &dyn Fn(f64, f64) -> f64) -> f64 {
        let w = half(self.row) + THICK;
        let soil = [-1., -0.5, 0., 0.5, 1.].map(|q| {
            let [x, z] = self.place(t, q * w);
            ground(x, z) - self.level(t)
        });
        soil.into_iter().fold(f64::INFINITY, js::min)
    }
    /// 도로면에서 천장과 지붕까지.
    fn roof(&self, t: f64, ground: &dyn Fn(f64, f64) -> f64) -> [f64; 2] {
        let soil = self.soil(t, ground) - 0.03;
        let low = headroom(self.row);
        let room = low + ROOM - LOW;
        let top = js::max(low + LID, js::min(room + SLAB, soil));
        [js::min(room, js::max(low, top - SLAB)), top]
    }
    /// 이 칸의 땅을 비워야 하는가.
    fn cut(&self, roofed: bool, [from, to]: [f64; 2], ground: &dyn Fn(f64, f64) -> f64) -> bool {
        let w = half(self.row) + THICK;
        let points = [from, (from + to) / 2., to].into_iter().flat_map(|t| [-1., -0.5, 0., 0.5, 1.].map(|q| (t, q * w)));
        let rise = points.map(|(t, q)| {
            let [x, z] = self.place(t, q);
            ground(x, z) - self.level(t)
        });
        // 점마다 보면, 도로보다 낮은 땅에서 지붕보다 높은 땅으로 한 칸 안에 뛰어오르는 둑의 옆면을 놓친다. 그 면이 굴을 막는다.
        let [low, high] = rise.fold([f64::INFINITY, f64::NEG_INFINITY], |[low, high], h| [js::min(low, h), js::max(high, h)]);
        high > -0.3 && (!roofed || low < headroom(self.row) + LID + 0.03)
    }
    /// 굴의 한 칸에서 도로면보다 `low` 높은 데부터 천장까지. 옆은 벽의 두께 속에서, 위는 지붕(두께 `LID` 이상)의 속에서 끝나 자른
    /// 모서리가 숨는다.
    fn room(&self, [from, to]: [f64; 2], low: f64, ground: &dyn Fn(f64, f64) -> f64) -> Room {
        let w = half(self.row) + THICK / 2.;
        let quad = [self.place(from, -w), self.place(from, w), self.place(to, w), self.place(to, -w)];
        let ends = [from, to];
        Room::new(quad, ends.map(|t| self.level(t) + low), ends.map(|t| self.level(t) + self.roof(t, ground)[0] + LID / 2.))
    }
}

/// 하늘이 열린 길의 칸을 둥근 모퉁이의 두 끝에서도 나눈다. `rounded`는 왼쪽과 오른쪽 턱의 줄에서 모퉁이가 차지하는 구간이다.
fn parts(steps: Vec<[f64; 2]>, rounded: &[Vec<[f64; 2]>; 2]) -> Vec<[f64; 2]> {
    /// 이보다 짧은 칸은 만들지 않는다.
    const SHORT: f64 = 0.05;
    let mut out = steps;
    for t in rounded.iter().flatten().flatten().copied() {
        out = out.into_iter().flat_map(|[a, b]| if t > a + SHORT && t < b - SHORT { vec![[a, t], [t, b]] } else { vec![[a, b]] }).collect();
    }
    out
}
/// 굴에 닿는 이음마다, 꺾인 각의 반의 탄젠트. 지도에는 이 이음의 꺾임이 적혀 있지 않다. 다른 이음에서는 0이다.
pub fn turns(grade: &RoadGrade, id: RoadId) -> [f64; 2] {
    let (r, Some(trench)) = (&grade.roads[id], grade.trenches.get(&id)) else { return [0.; 2] };
    [0, 1].map(|i| {
        let bored = buried(r) || trench.next[i].is_some_and(|o| buried(&grade.roads[o]));
        if bored { half_turn([r.u - r.x, r.v - r.z], trench.across[i]) } else { 0. }
    })
}
/// `way`로 가는 길의 끝에서 두 옆의 벽이 향하는 줄이 길에 직각인 줄에서 벗어난 만큼.
fn half_turn(way: [f64; 2], across: [[f64; 2]; 2]) -> f64 {
    let lean = across.map(|[x, z]| js::abs((x * way[0] + z * way[1]) / js::or(z * way[0] - x * way[1], 1.)));
    js::max(lean[0], lean[1])
}

/// 가운데에서 나눈 두 자리가 겹치는 반폭(m). 꼭 맞닿게 두면 꼭짓점을 줄여 적을 때의 오차로 그 사이에 0.1 mm쯤의 땅이 줄로 남는다.
const LAP: f64 = 0.02;
/// 땅에서 비우는 자리.
pub fn wells(grade: &RoadGrade, ground: &dyn Fn(f64, f64) -> f64) -> Vec<[[f64; 2]; 4]> {
    /// 가운데에서 나눈 두 쪽이 겹치는 폭의 절반. 꼭 맞대면 땅의 꼭짓점을 f32로 반올림한 만큼(0.1 mm) 가운데 줄에 흙이 실처럼 남는다.
    const LAP: f64 = 0.02;
    let mut out = vec![];
    let mut ids: Vec<_> = grade.trenches.keys().copied().collect();
    ids.sort_unstable();
    for run in ids.into_iter().filter_map(|id| Run::new(grade, id)) {
        let w = half(run.row) + THICK - 0.06;
        // 두 옆을 달리 자른 토막은 가운데에서 나눠야 폭의 차이를 막는 벽 뒤까지 비지 않는다.
        let split = run.trench.across.iter().any(|[a, b]| a != b);
        let sides: &[[f64; 2]] = if split { &[[-w, LAP], [-LAP, w]] } else { &[[-w, w]] };
        for (_, step) in run.steps().into_iter().enumerate().filter(|(i, s)| run.cut(run.roofed(*i), *s, ground)) {
            out.extend(sides.iter().map(|[a, b]| [run.place(step[0], *a), run.place(step[0], *b), run.place(step[1], *b), run.place(step[1], *a)]));
        }
    }
    out
}

/// 지하차도나 그리로 내려가는 길의 한 토막이 차지하는 자리. 둑의 비탈이 비켜 간다.
#[derive(Clone, Debug)]
pub struct Bore {
    ends: [[f64; 2]; 2],
    /// 두 끝에서 `rooms`의 옆까지 나간 자리(왼쪽, 오른쪽). 길이 꺾이는 끝에서는 어귀의 벽처럼 비스듬하다.
    sides: [[[f64; 2]; 2]; 2],
    half: f64,
    /// 두 끝의 지붕. 하늘이 열린 길이면 없다.
    roof: Option<[f64; 2]>,
    /// 지붕 밑의 칸마다 비워 둘 자리(bore_room.rs). 하늘이 열린 길이면 없다.
    pub(super) rooms: Arc<[Room]>,
    /// 그 칸마다 도로에서 `ABOVE`만큼 뜬 데부터의 자리.
    above: Arc<[Room]>,
    /// 두 끝의 도로면.
    level: [f64; 2],
}
impl Bore {
    /// 바깥 벽까지의 거리(안쪽은 음수)와 그 옆의 지붕 높이.
    pub fn near(&self, x: f64, z: f64) -> (f64, Option<f64>) {
        let [[a, b], [u, v]] = self.ends;
        let (dx, dz) = (u - a, v - b);
        let t = js::max(0., js::min(1., ((x - a) * dx + (z - b) * dz) / js::max(dx * dx + dz * dz, 1e-9)));
        (js::hypot(&[x - a - dx * t, z - b - dz * t]) - self.half, self.roof.map(|[p, q]| mix(p, q, t)))
    }
    /// 이 자리가 지붕의 밑인가. `near`는 두 끝을 둥글게 재어 어귀의 앞까지 굴로 치지만, 여기서는 어귀에서 끝난다. 옆은 벽의 두께 속까지다.
    pub fn roofs(&self, x: f64, z: f64) -> bool {
        let [[a, b], [u, v]] = self.ends;
        let (dx, dz) = (u - a, v - b);
        let l = js::max(js::hypot(&[dx, dz]), 1e-9);
        let (t, q) = (((x - a) * dx + (z - b) * dz) / l, ((z - b) * dx - (x - a) * dz) / l);
        self.roof.is_some() && (0. ..=l).contains(&t) && js::abs(q) < self.half - THICK / 2.
    }
}
/// 폭이 `width`인 나무나 풀이 지하차도에 걸리지 않는가. 하늘이 열린 길과, 지붕 위의 흙이 뿌리보다 얕은 자리에는 심지
/// 않는다. 나무보다 좁은 것은 제 폭만큼의 흙이면 된다. `ground`는 그 자리의 땅이다.
pub fn rooted(bores: &[Bore], ground: f64, x: f64, z: f64, width: f64) -> bool {
    bores.iter().all(|bore| {
        let (gap, roof) = bore.near(x, z);
        gap >= 0.3 * width || roof.is_some_and(|roof| ground - roof >= js::min(ROOTS, width))
    })
}
pub fn bores(grade: &RoadGrade, ground: &dyn Fn(f64, f64) -> f64) -> Vec<Bore> {
    let mut ids: Vec<_> = grade.trenches.keys().copied().collect();
    ids.sort_unstable();
    let mut out = vec![];
    for run in ids.into_iter().filter_map(|id| Run::new(grade, id)) {
        let steps = run.steps();
        // 천장이 있는 칸과 없는 칸을 나누어 잇는다.
        let mut from = 0;
        for i in 1..=steps.len() {
            if i < steps.len() && run.roofed(i) == run.roofed(from) {
                continue;
            }
            let span = [steps[from][0], steps[i - 1][1]];
            let roof = run.roofed(from).then(|| span.map(|t| run.level(t) + run.roof(t, ground)[1]));
            let rooms = |low: f64| steps[from..i].iter().filter(|_| roof.is_some()).map(|step| run.room(*step, low, ground)).collect();
            let (rooms, above) = (rooms(-UNDER), rooms(ABOVE));
            let w = half(run.row) + THICK / 2.;
            let sides = span.map(|t| [run.place(t, -w), run.place(t, w)]);
            out.push(Bore { ends: span.map(|t| run.place(t, 0.)), sides, half: half(run.row) + THICK, roof, rooms, above, level: span.map(|t| run.level(t)) });
            from = i;
        }
    }
    out
}
/// 굴에 같은 높이로 들어오는 길은 남기고 위를 지나는 길만 자르는 높이(m). `Walls::add`에서 들어오는 길로 보는 1.4 m보다 조금 높다.
const ABOVE: f64 = 1.5;
/// 굴 위를 지나는 길의 두꺼운 포장이 내려오면 안 되는 자리: 지붕 밑.
pub fn soffits(bores: &[Bore]) -> Vec<Room> {
    bores.iter().flat_map(|bore| bore.above.iter().cloned()).collect()
}
/// 하늘이 열린 어귀마다 그 굴과 끝, 거기서 앞으로 `out`까지의 네모. 어귀의 줄은 윗벽과 같이 비스듬하고, 앞으로는 내려오는 길을
/// 따라간다. 굴에 직각으로 두면 꺾인 어귀에서 줄과 네모 사이에 쐐기가 남아, 골목의 흙이 띠로 걸렸다(흥선지하차도).
fn aprons(bores: &[Bore], out: f64) -> Vec<(&Bore, usize, [[f64; 2]; 4])> {
    let mut found = vec![];
    for (i, bore) in bores.iter().enumerate().filter(|(_, bore)| bore.roof.is_some()) {
        for end in 0..2 {
            let ([x, z], [u, v]) = (bore.ends[end], bore.ends[1 - end]);
            // 이 끝에 닿는 다른 토막과, 거기서 그 토막을 따라가는 방향.
            let met = |o: &Bore| (0..2usize).find(|k| js::hypot(&[o.ends[*k][0] - x, o.ends[*k][1] - z]) < 0.5);
            let next: Vec<(bool, [f64; 2])> = bores
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .filter_map(|(_, o)| {
                    let ([a, b], [c, d]) = met(o).map(|k| (o.ends[k], o.ends[1 - k]))?;
                    Some((o.roof.is_some(), [c - a, d - b]))
                })
                .collect();
            let own = [x - u, z - v];
            if next.iter().any(|(roofed, _)| *roofed) || js::hypot(&own) < 0.01 {
                continue;
            }
            // 두 길 사이의 각의 코사인.
            let ahead = |w: &[f64; 2]| (w[0] * own[0] + w[1] * own[1]) / js::max(js::hypot(w) * js::hypot(&own), 1e-9);
            let way = next.iter().map(|(_, w)| *w).filter(|w| ahead(w) > 0.5).max_by(|a, b| ahead(a).total_cmp(&ahead(b))).unwrap_or(own);
            let l = js::hypot(&way);
            let [a, b] = bore.sides[end];
            let far = |p: [f64; 2]| [p[0] + way[0] / l * out, p[1] + way[1] / l * out];
            found.push((bore, end, [a, b, far(b), far(a)]));
        }
    }
    found
}
/// 굴 위를 지나는 골목의 흙이 내려오면 안 되는 자리 가운데 지붕 밑이 아닌 것: 하늘이 열린 어귀의 앞. `bores`에는 이어지는 토막이 함께
/// 있어야 한다. 흙의 상자는 밑이 길보다 넓어, 어귀 가까이의 골목에서는 윗벽의 앞까지 나와 빗금을 가렸다(흥선지하차도).
pub fn fronts(bores: &[Bore]) -> Vec<Room> {
    /// 어귀에서 이만큼 앞까지. 폭 6 m가 안 되는 골목의 흙은 가운데에서 5.3 m까지 퍼진다.
    const OUT: f64 = 6.;
    /// 지붕에서 이만큼 위까지.
    const OVER: f64 = 8.;
    let room = |(bore, end, quad): (&Bore, usize, [[f64; 2]; 4])| Some(Room::new(quad, [bore.level[end] + ABOVE; 2], [bore.roof?[end] + OVER; 2]));
    aprons(bores, OUT).into_iter().filter_map(room).collect()
}
/// 굴 위를 지나는 길의 포장이 어귀의 앞으로 조금 내민 자리. 흙처럼 넓게 자르면 길에 구멍이 나므로, 그 길이 `OUT`보다 더 나가는
/// 어귀에서는 자르지 않는다. 흥선지하차도의 서쪽 어귀에서는 골목의 가장자리가 0.5 m쯤 나와 윗벽의 빗금 끝에 판으로 걸렸다(셈).
pub fn lips(grade: &RoadGrade, bores: &[Bore]) -> Vec<Room> {
    const OUT: f64 = 0.6;
    /// 지붕에서 이만큼 위까지. 포장은 지붕에 거의 닿아 있다.
    const OVER: f64 = 0.5;
    // 이 자리를 `y`보다 `ABOVE` 넘게 높이 지나는 길이 있는가.
    let covered = |[x, z]: [f64; 2], y: f64| {
        let cells = |q: f64| ((q - 60.) / 250.).floor() as i32..=((q + 60.) / 250.).floor() as i32;
        cells(x).flat_map(|i| cells(z).map(move |j| (i, j))).flat_map(|c| grade.roads.corrected(c)).any(|id| {
            let o = &grade.roads[id];
            let l = o.length();
            if o.bridge || buried(o) || l < 1. {
                return false;
            }
            let (ex, ez) = ((o.u - o.x) / l, (o.v - o.z) / l);
            let (s, q) = ((x - o.x) * ex + (z - o.z) * ez, (z - o.z) * ex - (x - o.x) * ez);
            if !(0. ..=l).contains(&s) || js::abs(q) >= o.width / 2. {
                return false;
            }
            let g = grade.profile(id);
            mix(g.a, g.b, s / l) > y + ABOVE
        })
    };
    let room = |(bore, end, quad): (&Bore, usize, [[f64; 2]; 4])| {
        let (y, top) = (bore.level[end], bore.roof?[end]);
        let [_, _, b, a] = quad;
        let goes_on = (0..=8).map(|i| f64::from(i) / 8.).any(|k| covered([mix(a[0], b[0], k), mix(a[1], b[1], k)], y));
        (!goes_on).then(|| Room::new(quad, [y + ABOVE; 2], [top + OVER; 2]))
    };
    aprons(bores, OUT).into_iter().filter_map(room).collect()
}
/// 새창로에서 굴로 적혀 있어도 하늘이 열린 칸의 가운데 줄: x, 도로면, z. 칸은 4 m를 넘지 않고, 칸마다 두 끝과 가운데를 준다. 여기에
/// 걸친 건물은 통째로 빠지므로, 길을 막고 선 집을 확인한 길에서만 본다.
pub fn daylit(grade: &RoadGrade) -> Vec<[f64; 3]> {
    const BLOCKED: [f64; 2] = [900013., 900044.];
    let mut ids: Vec<_> = grade.trenches.keys().copied().filter(|id| BLOCKED.contains(&grade.roads[*id].salt)).collect();
    ids.sort_unstable();
    let mut out = vec![];
    for run in ids.into_iter().filter_map(|id| Run::new(grade, id)).filter(|run| run.trench.covered) {
        for (_, [from, to]) in run.steps().into_iter().enumerate().filter(|(i, _)| !run.roofed(*i)) {
            out.extend([from, (from + to) / 2., to].map(|t| {
                let [x, z] = run.place(t, 0.);
                [x, run.level(t), z]
            }));
        }
    }
    // 옹벽 없이 땅 위의 길로 둔 토막에는 지붕이 없다. 새창로의 서쪽 끝이 그렇다(그림).
    for id in grade.bored().into_iter().filter(|id| BLOCKED.contains(&grade.roads[*id].salt) && !grade.trenches.contains_key(id)) {
        let (r, Some(g)) = (&grade.roads[id], grade.known(id)) else { continue };
        let l = r.length();
        if l < 0.01 {
            continue;
        }
        out.extend(pieces(l).into_iter().flat_map(|[a, z]| [a, (a + z) / 2., z]).map(|t| {
            let share = t / l;
            [mix(r.x, r.u, share), mix(g.a, g.b, share), mix(r.z, r.v, share)]
        }));
    }
    out
}
/// 옹벽과 지붕을 놓지 않고 땅 위의 길로 둔 지하차도에서 비워 둘 자리. 본선은 다리나 고가로 건너도, 지도의 측선은 다리를 모르고
/// 옹벽을 땅까지 내려 차도를 막는다. 측선이 낮게 깔려 길을 막지 않고는 지날 수 없는 칸은 뺀다.
pub fn passes(grade: &RoadGrade) -> Vec<Room> {
    /// 천장으로 친 높이에서 측선의 노반이 이만큼 내려오기도 한다(`low_tracks`). 노반은 자르지 않는다.
    const BED: f64 = 0.2;
    let mut out = vec![];
    for id in grade.bored().into_iter().filter(|id| !grade.trenches.contains_key(id)) {
        let (r, Some(g)) = (&grade.roads[id], grade.known(id)) else { continue };
        let (l, w) = (r.length(), half(r));
        if l < 0.01 {
            continue;
        }
        let (dx, dz) = ((r.u - r.x) / l, (r.v - r.z) / l);
        let level = |t: f64| mix(g.a, g.b, t / l);
        let place = |t: f64, q: f64| [r.x + dx * t - dz * q, r.z + dz * t + dx * q];
        for step in pieces(l) {
            if low_tracks(grade, r, step, level((step[0] + step[1]) / 2.)) {
                continue;
            }
            let [from, to] = step;
            let quad = [place(from, -w), place(from, w), place(to, w), place(to, -w)];
            out.push(Room::new(quad, step.map(|t| level(t) - UNDER), step.map(|t| level(t) + headroom(r) - BED)));
        }
    }
    out
}

/// 가운데가 `apart`만큼 떨어진 나란한 굴과 나누는 벽의 면까지. `w`와 `o`는 두 굴의 반너비다. 저마다의 벽이 설 만큼
/// 멀거나, 두 차도 사이에 벽이 설 자리가 없으면 없다.
fn shared(apart: f64, w: f64, o: f64) -> Option<f64> {
    let over = w + o + 2. * MIDDLE - apart;
    let face = w - over / 2.;
    (over > 0. && face >= w - LEDGE + 0.05).then_some(face)
}
/// 나란한 굴의 한 자리에서 나누는 벽의 면까지. `roofed`는 두 굴 모두 거기에 천장이 있는가다. 한쪽이라도 하늘이 열렸으면 저마다의
/// 벽을 세우지만, 그 벽이 이웃한 굴의 차도에 들 만큼 가까우면 거기서도 나눈다. 나누지 않으면 두 굴이 모두 벽을 빼서 옆이 뚫린다.
fn parted(apart: f64, w: f64, o: f64, roofed: bool) -> Option<f64> {
    // `Walls::add`가 다른 길이 들어오는 쪽의 벽을 빼는 거리와 같다.
    let tight = apart < w + o - LEDGE + 0.15;
    shared(apart, w, o).filter(|_| roofed || tight)
}

/// 한 타일의 옹벽과 굴.
#[derive(Default)]
pub struct Walls {
    stone: Option<Sheet>,
    lamps: Option<Sheet>,
    /// 땅 위로 드러난 지붕에서 길과 보도와 출구 앞에 드는 자리.
    lids: Vec<[Vector3; 4]>,
}
const CONCRETE: u32 = 0xb3b0a8;
const COPING: u32 = 0xc3c0b8;
const PANEL: u32 = 0xd6d5cd;
const SOFFIT: u32 = 0x77756f;
const PIPE: u32 = 0x8f9698;

/// 굴 안의 벽을 이루는 띠: 밑, 두 끝의 위, 빛깔. 천장이 흰 판보다 낮은 굴(행당지하보차도, 답십리굴다리)에서는 판이 천장에서 끝난다.
fn bands(ceiling: [f64; 2]) -> impl Iterator<Item = (f64, [f64; 2], u32)> {
    const TOP: f64 = 3.1;
    let rows = [(KERB, [1.1; 2], CONCRETE), (1.1, ceiling.map(|c| js::min(TOP, c)), PANEL), (TOP, ceiling, CONCRETE)];
    rows.into_iter().filter(|(low, high, _)| js::max(high[0], high[1]) > *low)
}
/// 바라보는 쪽이 `toward`인 사각형.
fn face(sheet: &mut Sheet, p: [Vector3; 4], toward: Vector3, light: [f64; 4], tint: u32) {
    let [a, b, c, d] = p;
    let (u, v) = (v3(c.x - a.x, c.y - a.y, c.z - a.z), v3(d.x - b.x, d.y - b.y, d.z - b.z));
    let n = v3(u.y * v.z - u.z * v.y, u.z * v.x - u.x * v.z, u.x * v.y - u.y * v.x);
    let k = |i: usize| (p[i], [0., 0.], light[i]);
    let turned = n.x * toward.x + n.y * toward.y + n.z * toward.z < 0.;
    let corners = if turned { [k(3), k(2), k(1), k(0)] } else { [k(0), k(1), k(2), k(3)] };
    sheet.quad(corners, Color::of(tint));
}

impl Walls {
    /// 드러난 지붕을 덮는 흙과 그 옆의 비탈은 `banks`에 놓는다. `taken`은 비탈을 놓을 수 없는 자리다. `rounded`는 둥근 모퉁이가 대신하는
    /// 연석의 구간(왼쪽, 오른쪽)이다. 거기에는 점검 통로의 턱을 놓지 않는다. 놓으면 곧은 턱의 모서리가 둥근 보도와 차도로 삐져나온다(양원역 남쪽).
    pub fn add(&mut self, grade: &RoadGrade, id: RoadId, ground: &dyn Fn(f64, f64) -> f64, taken: &dyn Fn(f64, f64) -> bool, banks: &mut Banks, rounded: &[Vec<[f64; 2]>; 2]) {
        let Some(run) = Run::new(grade, id) else { return };
        let stone = self.stone.get_or_insert_with(Sheet::new);
        let lamps = self.lamps.get_or_insert_with(Sheet::new);
        let (r, w) = (run.row, half(run.row));
        let (dx, dz) = ((r.u - r.x) / run.length, (r.v - r.z) / run.length);
        let up = v3(0., 1., 0.);
        // 굴 안은 어귀에서 멀수록 어둡고, 등이 있어 아주 어두워지지는 않는다.
        let light = |covered: bool, t: f64, h: f64| {
            let mouths = match r.kind {
                RoadKind::Under { mouths } if covered => mouths,
                _ => return js::max(0.62, 1. - 0.05 * js::max(0., -h)),
            };
            let [x, z] = run.place(t, 0.);
            let far = mouths.map(|p| js::hypot(&[p[0] - x, p[1] - z])).into_iter().fold(f64::INFINITY, js::min);
            js::max(0.34, 0.74 * js::exp(-0.07 * far))
        };
        // 다른 도로가 들어오는 쪽에는 벽이 없다.
        let near = near_roads(grade, id);
        // 높이가 비슷한 길 `o`의 옆이면 그 가운데 줄에서 잰 자리(왼쪽은 음수).
        let across = |o: &Road, g: &[f64; 2], [x, z]: [f64; 2], y: f64| {
            let l = o.length();
            let (ex, ez) = ((o.u - o.x) / l, (o.v - o.z) / l);
            let (s, q) = ((x - o.x) * ex + (z - o.z) * ez, (z - o.z) * ex - (x - o.x) * ez);
            ((-0.5..=l + 0.5).contains(&s) && js::abs(mix(g[0], g[1], js::min(1., js::max(0., s / l))) - y) < 1.4).then_some([s / l, q])
        };
        let entered = |p: [f64; 2], y: f64, but: &dyn Fn(RoadId) -> bool| {
            near.iter().any(|(k, o, g)| !but(*k) && across(o, g, p, y).is_some_and(|[_, q]| js::abs(q) < o.width / 2. + 0.3))
        };
        let met = |p: [f64; 2], y: f64| entered(p, y, &|_| false);
        let vaulted = |k: RoadId| grade.trenches.get(&k).is_some_and(|o| o.covered);
        // 나란한 다른 굴. 도감로처럼 두 굴이 저마다의 벽이 설 자리보다 가까운 데가 많다.
        let twin = |k: RoadId, o: &Road| {
            let l = o.length();
            vaulted(k) && o.salt != r.salt && js::abs(dx * (o.v - o.z) / l - dz * (o.u - o.x) / l) < 0.26
        };
        // `side` 쪽의 가장 가까운 나란한 굴과 나누는 벽의 면까지. `roofed`는 이 굴의 그 칸에 천장이 있는가다.
        let party = |t: f64, side: f64, roofed: bool| {
            let p = run.place(t, 0.);
            let beside = near.iter().filter(|(k, o, _)| twin(*k, o)).filter_map(|(k, o, g)| {
                let [share, q] = across(o, g, p, run.level(t))?;
                // 그 굴이 이쪽에 있는가. 두 굴의 방향은 서로 반대이기도 하다.
                let along = dx * (o.u - o.x) + dz * (o.v - o.z);
                (q * along * side < 0.).then(|| (js::abs(q), half(o), grade.trenches[k].roofed_at(share)))
            });
            beside.min_by(|a, b| a.0.total_cmp(&b.0)).and_then(|(apart, o, other)| parted(apart, w, o, roofed && other))
        };
        let rounded = [0usize, 1].map(|hand| {
            let q = (hand as f64 * 2. - 1.) * r.width / 2.;
            let spans = rounded[hand].iter().filter(|_| !run.trench.covered);
            spans.map(|span| run.beside(q, *span)).collect::<Vec<_>>()
        });
        let steps = parts(run.steps(), &rounded);
        // 이 칸의 그 옆이 둥근 모퉁이인가.
        let curved = |i: usize, hand: usize| {
            let middle = (steps[i][0] + steps[i][1]) / 2.;
            rounded[hand].iter().any(|[a, b]| (*a..=*b).contains(&middle))
        };
        // 칸마다 왼쪽과 오른쪽에서 이웃한 굴과 나누는 벽의 면까지, 두 끝의 거리. 이웃이 칸의 한쪽 끝에만 있어도 벽은 길과 나란하다.
        // 없는 끝을 제 벽의 자리로 두면 벽이 비스듬히 이웃한 굴의 어귀로 들어간다.
        let walls: Vec<[Option<[f64; 2]>; 2]> = steps
            .iter()
            .enumerate()
            .map(|(i, [from, to])| {
                [-1., 1.].map(|side| {
                    let at = |t: f64| if run.trench.covered { party(t, side, run.roofed(i)) } else { None };
                    let ends = [at(*from), at(*to)];
                    let any = at((from + to) / 2.).or(ends[0]).or(ends[1])?;
                    Some(ends.map(|q| q.unwrap_or(any)))
                })
            })
            .collect();
        // 바깥 면이 다른 길의 차도나 이웃한 굴 안에 서는가.
        let astray = |t: f64, side: f64| {
            let (p, y) = (run.place(t, side * (w + THICK)), run.level(t));
            met(p, y) || near.iter().any(|(k, o, g)| vaulted(*k) && across(o, g, p, y).is_some_and(|[_, q]| js::abs(q) < half(o)))
        };
        // 바깥 면의 밑. 땅이 도로보다 낮은 둑의 굴에서도 벽이 땅에 묻힌다.
        let sill = |y: f64, soil: f64| js::min(y - 0.5, soil - 0.3);
        let over = streets_over(grade, &run);
        for (i, [from, to]) in steps.iter().copied().enumerate() {
            let covered = run.roofed(i);
            let (y0, y1) = (run.level(from), run.level(to));
            let [[c0, b0], [c1, b1]] = [from, to].map(|t| run.roof(t, ground));
            let middle = (from + to) / 2.;
            // 두 옆의 두 끝에서 벽의 면까지. 이웃한 굴과 벽을 나누는 데서만 `w`보다 좁다.
            let common = walls[i].map(|wall| wall.is_some());
            let faces = walls[i].map(|wall| wall.unwrap_or([w; 2]));
            for side in [-1., 1.] {
                let hand = usize::from(side > 0.);
                // 벽을 나누는 이웃은 들어오는 길이 아니다.
                let but = |o: RoadId| common[hand] && twin(o, &grade.roads[o]);
                if entered(run.place(middle, side * (w - 0.15)), run.level(middle), &but) {
                    continue;
                }
                let [q0, q1] = faces[hand].map(|q| side * q);
                let inward = v3(dz * side, 0., -dx * side);
                let outward = v3(-inward.x, 0., -inward.z);
                let [g0, g1] = [from, to].map(|t| {
                    let [x, z] = run.place(t, side * (w + THICK + 0.3));
                    ground(x, z)
                });
                let (k0, k1) = (light(covered, from, y0 - g0), light(covered, to, y1 - g1));
                let bare = curved(i, hand);
                // 둥근 모퉁이 옆의 땅이 턱보다 낮으면 옹벽이 막을 것도 없다.
                if bare && g0 < y0 + KERB && g1 < y1 + KERB {
                    continue;
                }
                // 점검 통로의 턱.
                let k = side * r.width / 2.;
                if !bare {
                    face(stone, [run.at(from, k, y0 - 0.1), run.at(to, k, y1 - 0.1), run.at(to, k, y1 + KERB), run.at(from, k, y0 + KERB)], inward, [k0, k1, k1, k0], COPING);
                    face(stone, [run.at(from, k, y0 + KERB), run.at(to, k, y1 + KERB), run.at(to, q1, y1 + KERB), run.at(from, q0, y0 + KERB)], up, [k0, k1, k1, k0], CONCRETE);
                    // 모퉁이에서 끊긴 턱의 끝. 막지 않으면 속이 비어 보인다.
                    for (cut, t, q, y, sign) in [(i > 0 && curved(i - 1, hand), from, q0, y0, -1.), (i + 1 < steps.len() && curved(i + 1, hand), to, q1, y1, 1.)] {
                        if cut {
                            face(stone, [run.at(t, k, y - 0.1), run.at(t, q, y - 0.1), run.at(t, q, y + KERB), run.at(t, k, y + KERB)], v3(dx * sign, 0., dz * sign), [0.9; 4], COPING);
                        }
                    }
                }
                if covered {
                    let band = |sheet: &mut Sheet, low: f64, [h0, h1]: [f64; 2], tint: u32| {
                        face(sheet, [run.at(from, q0, y0 + low), run.at(to, q1, y1 + low), run.at(to, q1, y1 + h1), run.at(from, q0, y0 + h0)], inward, [k0, k1, k1, k0], tint);
                    };
                    for (low, high, tint) in bands([c0, c1]) {
                        band(stone, low, high, tint);
                    }
                }
                // 나눈 벽의 끝. 어귀의 나머지 반은 이웃한 굴이 막는다. 이웃이 먼저 끝난 데서는 다음 칸의 벽이 물러난 만큼을 막는다.
                for (end, t, q, y, c, sign) in [(0, from, q0, y0, c0, -1.), (1, to, q1, y1, c1, 1.)] {
                    if !common[hand] {
                        break;
                    }
                    let last = if end == 0 { i == 0 } else { i + 1 == steps.len() };
                    let alone = || party(t, side, covered).is_none();
                    let next = if !last {
                        let next = if end == 0 { walls[i - 1] } else { walls[i + 1] };
                        next[hand].map_or(w, |wall| wall[1 - end])
                    } else if alone() {
                        w
                    } else if covered && run.trench.mouth[end] {
                        side * q + MIDDLE
                    } else {
                        continue;
                    };
                    if next < side * q + 0.01 {
                        continue;
                    }
                    let (o, top) = (side * next, if covered { y + c } else { js::max([g0, g1][end], y + KERB) });
                    face(stone, [run.at(t, q, y - 0.1), run.at(t, o, y - 0.1), run.at(t, o, top), run.at(t, q, top)], v3(dx * sign, 0., dz * sign), [0.9; 4], CONCRETE);
                }
                if covered {
                    if side > 0. || r.width >= 6. {
                        let (a, b) = (mix(from, to, 0.3), mix(from, to, 0.68));
                        let y = |t: f64| run.level(t) + mix(c0, c1, (t - from) / (to - from)) - 0.03;
                        let u = side * (w - 1.);
                        let p = [run.at(a, u, y(a)), run.at(b, u, y(b)), run.at(b, u - side * 0.22, y(b)), run.at(a, u - side * 0.22, y(a))];
                        let turned = side > 0.;
                        let c = |i: usize| (p[i], [0., 0.], 1.);
                        lamps.quad(if turned { [c(3), c(2), c(1), c(0)] } else { [c(0), c(1), c(2), c(3)] }, rgb(1., 0.98, 0.92));
                    }
                    continue;
                }
                let (h0, h1) = (js::max(g0, y0 + KERB), js::max(g1, y1 + KERB));
                let foot = if bare { -0.1 } else { KERB };
                face(stone, [run.at(from, q0, y0 + foot), run.at(to, q1, y1 + foot), run.at(to, q1, h1), run.at(from, q0, h0)], inward, [k0, k1, 1., 1.], CONCRETE);
                // 얕은 곳에는 난간이 없다.
                let rail = |g: f64, y: f64| js::min(PARAPET, js::max(0.04, (g - y) * 0.9));
                let (t0, t1) = (h0 + rail(g0, y0), h1 + rail(g1, y1));
                // 나눈 벽의 두께는 두 굴이 반씩 갖는다.
                let thick = side * if common[hand] { MIDDLE } else { THICK };
                let (o0, o1) = (q0 + thick, q1 + thick);
                face(stone, [run.at(from, q0, h0), run.at(to, q1, h1), run.at(to, q1, t1), run.at(from, q0, t0)], inward, [1.; 4], COPING);
                face(stone, [run.at(from, q0, t0), run.at(to, q1, t1), run.at(to, o1, t1), run.at(from, o0, t0)], up, [1.; 4], COPING);
                face(stone, [run.at(from, o0, sill(h0, g0)), run.at(to, o1, sill(h1, g1)), run.at(to, o1, t1), run.at(from, o0, t0)], outward, [0.9, 0.9, 1., 1.], COPING);
                // 둥근 모퉁이에서 끊긴 옹벽의 끝.
                for (cut, t, q, o, y, top, sign) in
                    [(i > 0 && curved(i - 1, hand) != bare, from, q0, o0, y0, t0, -1.), (i + 1 < steps.len() && curved(i + 1, hand) != bare, to, q1, o1, y1, t1, 1.)]
                {
                    if cut {
                        face(stone, [run.at(t, q, y - 0.1), run.at(t, o, y - 0.1), run.at(t, o, top), run.at(t, q, top)], v3(dx * sign, 0., dz * sign), [0.9; 4], COPING);
                    }
                }
                if js::min(g0 - y0, g1 - y1) > 0.8 {
                    let m = (q0 + q1 + thick) / 2.;
                    beam(stone, &run, [from, to], m, [t0 + 0.42, t1 + 0.42], [0.035, 0.05]);
                    beam(stone, &run, [from, to], m, [t0 + 0.2, t1 + 0.2], [0.025, 0.04]);
                    beam(stone, &run, [from, from + 0.07], m, [t0 + 0.2, t0 + 0.2], [0.035, 0.42]);
                }
            }
            if covered {
                let (k0, k1, o) = (light(true, from, 0.) * 0.8, light(true, to, 0.) * 0.8, w + THICK);
                // 나눈 벽의 속에서 이웃한 굴의 천장과 만난다.
                let [[l0, l1], [r0, r1]] = faces.map(|face| face.map(|q| js::min(w, q + MIDDLE)));
                let ceiling = [run.at(from, -l0, y0 + c0), run.at(to, -l1, y1 + c1), run.at(to, r1, y1 + c1), run.at(from, r0, y0 + c0)];
                face(stone, ceiling, v3(0., -1., 0.), [k0, k1, k1, k0], SOFFIT);
                // 땅이 낮아 드러난 자리의 지붕.
                let (a, b) = (y0 + b0, y1 + b1);
                let soil = js::min(run.soil(from, ground), run.soil(to, ground));
                // 땅이 비지 않은 칸에서는 지붕이 땅속에 있다.
                if soil < js::max(b0, b1) + 0.3 && (soil < 0. || run.cut(true, [from, to], ground)) {
                    cover(banks, &mut self.lids, &run, [[from, a], [to, b]], ground, &|x, z| trodden(&over, w, x, z));
                }
                for side in [-1., 1.].into_iter().filter(|side| !astray(middle, *side)) {
                    let q = side * o;
                    let [g0, g1] = [from, to].map(|t| {
                        let [x, z] = run.place(t, side * (o + 0.3));
                        ground(x, z)
                    });
                    face(stone, [run.at(from, q, sill(y0, g0)), run.at(to, q, sill(y1, g1)), run.at(to, q, b), run.at(from, q, a)], v3(-dz * side, 0., dx * side), [0.85, 0.85, 1., 1.], CONCRETE);
                }
            }
        }
        // 지붕이 둘레의 땅보다 높은 자리의 옆은 흙 비탈로 잇는다. 이웃한 굴과 하늘이 열린 길에는 놓지 않는다.
        let tops: Vec<f64> = steps.iter().map(|s| s[0]).chain([run.length]).map(|t| run.level(t) + run.roof(t, ground)[1]).collect();
        let top = |t: f64| {
            let k = js::max(0., js::min(1., t / run.length)) * steps.len() as f64;
            let i = (k as usize).min(steps.len() - 1);
            mix(tops[i], tops[i + 1], k - i as f64)
        };
        let shut = |x: f64, z: f64| taken(x, z) || near.iter().any(|(_, o, _)| buried(o) && beside(o, x, z) < half(o) + THICK);
        let at = |t: f64, q: f64, y: f64| run.at(t, q, top(t) + y);
        let mut from = 0;
        for i in 1..=steps.len() {
            if i < steps.len() && run.roofed(i) == run.roofed(from) {
                continue;
            }
            if run.roofed(from) {
                for sign in [-1., 1.] {
                    banks.add(&Brink { at: &at, edge: sign * (w + THICK), sign, top: 0., ground, taken: &shut }, steps[from][0], steps[i - 1][1]);
                }
            }
            from = i;
        }
        for (i, t) in [0., run.length].into_iter().enumerate() {
            if run.trench.mouth[i] {
                let (heights, reach) = head(grade, id, &run, i, ground);
                portal(stone, &run, t, if i == 0 { 1. } else { -1. }, heights, reach);
            }
        }
        // 더 좁은 길로 이어지는 끝에서 폭이 줄어드는 자리를 가로막는 벽. 옆의 옹벽과 같은 꼴이다.
        for (i, t) in [0., run.length].into_iter().enumerate() {
            let Some(from) = run.trench.shoulder[i] else { continue };
            let sign = if i == 0 { -1. } else { 1. };
            let (y, out, back) = (run.level(t), v3(dx * sign, 0., dz * sign), v3(-dx * sign, 0., -dz * sign));
            for side in [-1., 1.] {
                let a = from[usize::from(side > 0.)];
                let p = |q: f64, y: f64, far: f64| {
                    let [x, z] = run.place(t, side * q);
                    v3(x + out.x * far, y, z + out.z * far)
                };
                if [0.25, 0.5, 0.75].iter().any(|k| met(run.place(t, side * mix(a, w, *k)), y)) {
                    continue;
                }
                let [g0, g1] = [a, w].map(|q| {
                    let p = p(q, 0., THICK + 0.3);
                    ground(p.x, p.z)
                });
                if js::max(g0, g1) - y <= LEAST {
                    continue;
                }
                let [h0, h1] = [g0, g1].map(|g| js::max(g, y + KERB));
                let [t0, t1] = [(g0, h0), (g1, h1)].map(|(g, h)| h + js::min(PARAPET, js::max(0.04, (g - y) * 0.9)));
                let k = light(false, t, y - js::max(g0, g1));
                face(stone, [p(a, y - 0.1, 0.), p(w, y - 0.1, 0.), p(w, h1, 0.), p(a, h0, 0.)], back, [k, k, 1., 1.], CONCRETE);
                face(stone, [p(a, h0, 0.), p(w, h1, 0.), p(w, t1, 0.), p(a, t0, 0.)], back, [1.; 4], COPING);
                face(stone, [p(a, t0, 0.), p(w, t1, 0.), p(w, t1, THICK), p(a, t0, THICK)], up, [1.; 4], COPING);
                face(stone, [p(a, h0 - 0.5, THICK), p(w, h1 - 0.5, THICK), p(w, t1, THICK), p(a, t0, THICK)], out, [0.9, 0.9, 1., 1.], COPING);
            }
        }
        for i in 1..steps.len() {
            if run.roofed(i - 1) != run.roofed(i) {
                let (t, sign) = (steps[i][0], if run.roofed(i) { 1. } else { -1. });
                portal(stone, &run, t, sign, lintel(&run, t, sign, ground, bed_over(grade, &run, t)), [-w - THICK, w + THICK]);
            }
        }
    }
    /// 다 모은 뒤에 한 번 부른다.
    pub fn place(self, b: &Batch) {
        if self.stone.is_none() {
            return;
        }
        materials(&b.kit);
        for lid in self.lids {
            let tone = super::props::placing::paving(lid[0]).blocks;
            super::subway_entrances::pave(b, tone, lid);
        }
        for (key, sheet) in [(STONE, self.stone), (LAMPS, self.lamps)] {
            let Some(sheet) = sheet.filter(|s| !s.0.indices.is_empty()) else { continue };
            b.kit.vertex_material(key);
            let mut draw = Draw::new(sheet.0.compute_vertex_normals().bound(), key);
            (draw.vertex_colors, draw.receive_shadow, draw.cast_shadow) = (true, key == STONE, key == STONE);
            b.push(draw);
        }
    }
}

/// 땅을 비운 자리에 드러난 지붕의 윗면. 길과 보도와 출구 앞에는 보도의 블록을 깐다. 맨 콘크리트로 두면 녹천과 창동에서
/// 흰 판으로 보였다. 나머지는 둘레의 땅과 같은 흙으로 덮고, 지붕보다 높은 땅을 만나면 그 높이를 따라 잇는다. 풀밭에 깐
/// 블록은 회색 판으로 보였다(신도림 옆의 공원로). 두 끝은 자리와 지붕의 높이다.
fn cover(banks: &mut Banks, lids: &mut Vec<[Vector3; 4]>, run: &Run, [[from, a], [to, b]]: [[f64; 2]; 2], ground: &dyn Fn(f64, f64) -> f64, trodden: &dyn Fn(f64, f64) -> bool) {
    const CELL: f64 = 2.;
    let o = half(run.row) + THICK;
    let [n, m] = [to - from, o * 2.].map(|long| js::max(1., js::ceil(long / CELL)));
    let place = |i: f64, j: f64| run.place(mix(from, to, i / n), mix(-o, o, j / m));
    let corner = |i: f64, j: f64| {
        let ([x, z], top) = (place(i, j), mix(a, b, i / n));
        let soil = ground(x, z);
        v3(x, if soil > top && !trodden(x, z) { soil } else { top }, z)
    };
    for (i, j) in js::range(0., n).flat_map(|i| js::range(0., m).map(move |j| (i, j))) {
        let part = [corner(i, j), corner(i + 1., j), corner(i + 1., j + 1.), corner(i, j + 1.)];
        let [x, z] = place(i + 0.5, j + 0.5);
        if trodden(x, z) { lids.push(part) } else { banks.lay(part) }
    }
}
/// 점에서 길의 가운데 줄까지.
fn beside(r: &Road, x: f64, z: f64) -> f64 {
    let (dx, dz) = (r.u - r.x, r.v - r.z);
    let t = js::max(0., js::min(1., ((x - r.x) * dx + (z - r.z) * dz) / js::max(dx * dx + dz * dz, 1e-9)));
    js::hypot(&[x - r.x - dx * t, z - r.z - dz * t])
}
/// 굴 위의 땅을 지나는 길들.
fn streets_over<'a>(grade: &'a RoadGrade, run: &Run) -> Vec<&'a Road> {
    let [x, z] = run.place(run.length / 2., 0.);
    let low = js::min(run.ends[0], run.ends[1]) + 2.;
    let reach = run.length / 2. + half(run.row) + THICK;
    let cells = |q: f64| ((q - 60.) / 250.).floor() as i32..=((q + 60.) / 250.).floor() as i32;
    let around = cells(x).flat_map(|i| cells(z).map(move |j| (i, j))).flat_map(|c| grade.roads.corrected(c));
    let above = |id: &RoadId| {
        let o = &grade.roads[*id];
        !buried(o) && !o.bridge && o.length() >= 1. && grade.known(*id).is_some_and(|g| js::min(g.a, g.b) >= low) && beside(o, x, z) < reach + o.width / 2. + footway(o.width)
    };
    around.filter(above).map(|id| &grade.roads[id]).collect()
}
/// 굴 위의 길이나 그 보도, 또는 출구 앞의 자리인가. 출구에서 재는 거리는 `carries`와 같다.
fn trodden(over: &[&Road], half: f64, x: f64, z: f64) -> bool {
    to_entrance(x, z) < half + 6. || over.iter().any(|o| beside(o, x, z) < o.width / 2. + footway(o.width))
}

/// 길을 따라 놓인 네모난 봉. `size`는 폭과 높이다.
fn beam(sheet: &mut Sheet, run: &Run, [from, to]: [f64; 2], q: f64, [a, b]: [f64; 2], [w, h]: [f64; 2]) {
    let u = w / 2.;
    let line = |q: f64, low: f64, high: f64| [run.at(from, q, a + low), run.at(to, q, b + low), run.at(to, q, b + high), run.at(from, q, a + high)];
    face(sheet, line(q - u, 0., h), aside(run, -1.), [0.9; 4], PIPE);
    face(sheet, line(q + u, 0., h), aside(run, 1.), [0.9; 4], PIPE);
    face(sheet, [run.at(from, q - u, a + h), run.at(to, q - u, b + h), run.at(to, q + u, b + h), run.at(from, q + u, a + h)], v3(0., 1., 0.), [1.; 4], PIPE);
}
/// `q`가 커지는 쪽(1)이나 작아지는 쪽(-1).
fn aside(run: &Run, sign: f64) -> Vector3 {
    let r = run.row;
    v3(-(r.v - r.z) * sign, 0., (r.u - r.x) * sign)
}

/// 어귀의 벽 위를 지나는 달리는 선로와 측선 가운데 낮은 쪽의 노반. 없으면 무한대다. 도로 밑의 지하철은 세지 않는다.
fn bed_over(grade: &RoadGrade, run: &Run, t: f64) -> f64 {
    let (r, w, [x, z]) = (run.row, (half(run.row) + THICK) * 2., run.place(t, 0.));
    let turn = -js::atan2(r.u - r.x, r.v - r.z);
    // 레일에서 노반까지는 달리는 선로도 측선과 같다(`low_tracks`).
    let own = (grade.clearance)(x, z, w, 0., turn) - under(&grade.course) + DOWN;
    [own, grade.tracks.below(x, z, w, 0., turn)].into_iter().filter(|bed| *bed > run.level(t)).fold(f64::INFINITY, js::min)
}
/// 어귀의 윗벽이 끝나는 높이. `low`는 지붕과 그 위의 흙을 가리는 데 드는 높이이고, 그 위로 난간만큼 더 올린다. 선로가 바로
/// 위를 지나면 노반까지만 올린다. 예전에는 갓돌이 자갈 위로 0.4 m 솟아 레일 사이에 흰 막대로 보였다(가평 옆의 달전천벚꽃길).
fn coping(low: f64, bed: f64) -> f64 {
    js::max(low, js::min(low + 0.55, bed))
}
/// 어귀의 윗벽의 밑과 위. `sign`은 굴 안쪽이 `t`가 커지는 쪽이면 1이고, `bed`는 그 위를 지나는 선로의 노반이다.
fn lintel(run: &Run, t: f64, sign: f64, ground: &dyn Fn(f64, f64) -> f64, bed: f64) -> [f64; 2] {
    let (w, y) = (half(run.row) + THICK, run.level(t));
    let highest = [-1., -0.5, 0., 0.5, 1.].map(|q| {
        let [x, z] = run.place(t + sign * js::min(1.5, run.length * 0.4), q * w);
        ground(x, z)
    });
    let [ceiling, roof] = run.roof(t, ground);
    let foot = y + ceiling;
    [foot, coping(js::max(js::max(foot + 0.42, y + roof), highest.into_iter().fold(f64::NEG_INFINITY, js::max)), bed)]
}
/// 두 어귀의 윗벽이 만나는 자리를 `own`의 줄에서 잰 것. `gap`은 어귀에서 이웃한 어귀까지이고, `own`과 `far`는 어귀의 줄이 1 m에 가는
/// 만큼으로 서로 마주 본다. `w`와 `o`는 두 반너비다. 두 줄이 나란하거나 그 안에서 만나지 않으면 두 어귀의 가운데에서 나눈다.
fn seam(gap: [f64; 2], own: [f64; 2], far: [f64; 2], w: f64, o: f64) -> f64 {
    let cross = |a: [f64; 2], b: [f64; 2]| a[0] * b[1] - a[1] * b[0];
    let det = cross(own, far);
    let (at, on) = (cross(gap, far) / det, cross(gap, own) / det);
    if js::abs(det) > 0.02 && at > 0.3 && at < w && on > 0.3 && on < o {
        return at;
    }
    js::min(w, (gap[0] * own[0] + gap[1] * own[1]) / 2. / (own[0] * own[0] + own[1] * own[1]))
}
/// 끝 `i`의 어귀에서 윗벽의 밑과 위, 놓을 폭. 겹친 두 굴(`doubled`)의 어귀가 한 높이로 나란하면 만나는 자리에서 나누고 높이를
/// 맞춘다. 저마다 온 폭으로 놓으면 빗금을 칠한 두 보가 어긋나게 겹쳤다(양원역 남쪽).
fn head(grade: &RoadGrade, id: RoadId, run: &Run, i: usize, ground: &dyn Fn(f64, f64) -> f64) -> ([f64; 2], [f64; 2]) {
    /// 이만큼 높이가 다르면 다른 어귀다.
    const EVEN: f64 = 0.05;
    let own = |run: &Run, i: usize| {
        let (t, sign) = if i == 0 { (0., 1.) } else { (run.length, -1.) };
        lintel(run, t, sign, ground, bed_over(grade, run, t))
    };
    let mouth = |run: &Run, i: usize| {
        let t = if i == 0 { 0. } else { run.length };
        (run.place(t, 0.), run.level(t), half(run.row) + THICK)
    };
    // 어귀의 줄에서 `to`를 보는 쪽과, 그쪽으로 1 m에 가는 만큼.
    let toward = |run: &Run, i: usize, to: [f64; 2]| {
        let [_, right] = run.trench.across[i];
        let side = if right[0] * to[0] + right[1] * to[1] > 0. { 1. } else { -1. };
        (side, run.trench.across[i][usize::from(side > 0.)].map(|v| v * side))
    };
    let (p, y, w) = mouth(run, i);
    let (mut heights, mut reach) = (own(run, i), [-w, w]);
    for (k, o, _) in near_roads(grade, id) {
        if !doubled(run.row, o) && !doubled(o, run.row) {
            continue;
        }
        let Some(twin) = Run::new(grade, k) else { continue };
        for j in (0..2).filter(|j| twin.trench.mouth[*j]) {
            let (q, level, far) = mouth(&twin, j);
            let gap = [q[0] - p[0], q[1] - p[1]];
            if js::abs(level - y) > EVEN || js::hypot(&gap) > (w + far) / 2. {
                continue;
            }
            let ((side, along), (_, back)) = (toward(run, i, gap), toward(&twin, j, gap.map(|v| -v)));
            reach[usize::from(side > 0.)] = side * seam(gap, along, back, w, far);
            let [foot, top] = own(&twin, j);
            heights = [js::min(heights[0], foot), js::max(heights[1], top)];
        }
    }
    (heights, reach)
}
/// 굴 어귀의 윗벽. `sign`은 굴 안쪽이 `t`가 커지는 쪽이면 1이고, `low`에서 `high`까지는 길의 가운데에서 잰 자리다.
fn portal(sheet: &mut Sheet, run: &Run, t: f64, sign: f64, [foot, top]: [f64; 2], [low, high]: [f64; 2]) {
    let (r, w) = (run.row, half(run.row) + THICK);
    let deep = t + sign * js::min(0.45, run.length * 0.4);
    let out = v3(-(r.u - r.x) * sign, 0., -(r.v - r.z) * sign);
    let back = v3(-out.x, 0., -out.z);
    // 벽의 바깥 면은 옹벽의 끝보다 조금 앞에 둔다.
    let front = t - sign * 0.06;
    let wall = |t: f64, a: f64, b: f64| [run.at(t, low, a), run.at(t, high, a), run.at(t, high, b), run.at(t, low, b)];
    face(sheet, wall(front, foot + 0.42, top), out, [0.96; 4], CONCRETE);
    face(sheet, wall(deep, foot, top), back, [0.9; 4], CONCRETE);
    face(sheet, [run.at(front, low, top), run.at(front, high, top), run.at(deep, high, top), run.at(deep, low, top)], v3(0., 1., 0.), [1.; 4], COPING);
    face(sheet, [run.at(front, low, foot), run.at(front, high, foot), run.at(deep, high, foot), run.at(deep, low, foot)], v3(0., -1., 0.), [0.6; 4], SOFFIT);
    // 높이를 조심하라는 노랑과 검정의 빗금. 이웃한 어귀와 나눈 끝이 있으면 거기서부터 세어 두 보의 무늬가 이어진다.
    let step = w * 2. / js::ceil(w * 2. / 0.55);
    let from = if high < w { high } else { low };
    for i in js::range(js::floor((low - from) / step + 1e-6), js::ceil((high - from) / step - 1e-6)) {
        let [a, b] = [i, i + 1.].map(|i| js::max(low, js::min(high, from + step * i)));
        let lean = |q: f64| js::max(low, js::min(high, q + 0.3));
        let tint = if i % 2. == 0. { 0xe0b323 } else { 0x26272a };
        face(sheet, [run.at(front, a, foot), run.at(front, b, foot), run.at(front, lean(b), foot + 0.42), run.at(front, lean(a), foot + 0.42)], out, [1.; 4], tint);
    }
    face(sheet, [run.at(front, low, foot), run.at(front, low, foot), run.at(front, low + 0.3, foot + 0.42), run.at(front, low, foot + 0.42)], out, [1.; 4], 0x26272a);
}

/// 둘레의 도로와 그 두 끝의 높이. 곧게 이어지는 토막과 다리는 뺀다.
fn near_roads(grade: &RoadGrade, id: RoadId) -> Vec<(RoadId, &Road, [f64; 2])> {
    let (r, own) = (&grade.roads[id], &grade.trenches[&id]);
    let (x, z) = ((r.x + r.u) / 2., (r.z + r.v) / 2.);
    let cells = |q: f64| ((q - 60.) / 250.).floor() as i32..=((q + 60.) / 250.).floor() as i32;
    let around = cells(x).flat_map(|i| cells(z).map(move |j| (i, j))).flat_map(|c| grade.roads.corrected(c));
    around
        .filter(|o| *o != id && !own.next.contains(&Some(*o)))
        .filter_map(|o| {
            let road = &grade.roads[o];
            let g = grade.known(o)?;
            (!road.bridge && road.width >= 5. && !road.is_campus() && road.length() >= 1.).then_some((o, road, [g.a, g.b]))
        })
        .collect()
}

/// 이 토막의 도로 밑이 아니라 철길 밑인가. 땅 위의 것은 그대로 둔다.
pub fn buried(r: &Road) -> bool {
    matches!(r.kind, RoadKind::Under { .. })
}
/// 지하차도 토막의 높이의 한도와 바닥. 두 어귀의 땅을 이은 선이다.
pub fn mouth_level(ground: &Ground, r: &Road, x: f64, z: f64) -> Option<f64> {
    let RoadKind::Under { mouths: [a, b] } = r.kind else { return None };
    let (far, run) = (js::hypot(&[x - a[0], z - a[1]]), js::hypot(&[x - b[0], z - b[1]]));
    Some(mix(ground(a[0], a[1]), ground(b[0], b[1]), far / js::or(far + run, 1.)) + 0.13)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::road_network::tests::MAP;

    #[test]
    fn low_underpasses_keep_their_posted_height() {
        let rows: Vec<([f64; 16], String)> = serde_json::from_str(include_str!("../data/road-underpasses.json")).unwrap();
        for (salt, name, limit) in LIMITS {
            assert!(rows.iter().any(|(r, n)| r[11] == *salt && n == name), "{name}");
            let road = Road { salt: *salt, kind: RoadKind::Under { mouths: [[0.; 2]; 2] }, ..Road::default() };
            assert!((headroom(&road) - limit - SPARE).abs() < 1e-9);
            assert_eq!(headroom(&Road { salt: *salt, ..Road::default() }), LOW);
        }
    }
    /// 벽의 띠가 턱에서 천장까지 빈틈없이 이어지고, 낮은 굴에서도 천장을 넘지 않는다.
    #[test]
    fn the_walls_of_a_bore_end_at_the_ceiling() {
        let limits = LIMITS.iter().map(|l| js::min(LOW, l.2 + SPARE));
        for c in limits.chain([LOW, ROOM]) {
            let rows: Vec<_> = bands([c; 2]).collect();
            assert!(rows[0].0 == KERB && rows[rows.len() - 1].1 == [c; 2], "{c}");
            assert!(rows.windows(2).all(|w| w[0].1 == [w[1].0; 2]), "{c}");
            assert!(rows.iter().all(|(low, high, _)| high.iter().all(|h| h > low && *h <= c)), "{c}");
        }
    }
    /// 나눈 벽의 두 면은 어느 굴에서 재어도 같은 자리에 있고, 어느 차도에도 들지 않는다.
    #[test]
    fn bores_side_by_side_share_one_wall() {
        let half = |width: f64| half(&Road { width, ..Road::default() });
        for (a, b) in [(7., 7.), (7., 14.), (17., 10.)] {
            let (w, o) = (half(a), half(b));
            let mut seen = 0;
            for apart in (0..200).map(|i| f64::from(i) * 0.1) {
                let (p, q) = (shared(apart, w, o), shared(apart, o, w));
                assert_eq!(p.is_some(), q.is_some(), "{a} {b} {apart}");
                let (Some(p), Some(q)) = (p, q) else {
                    assert!(apart >= w + o + 2. * MIDDLE - 1e-9 || apart < (a + b) / 2. + 0.3, "{a} {b} {apart}");
                    continue;
                };
                seen += 1;
                assert!((p + q + 2. * MIDDLE - apart).abs() < 1e-9 && p > a / 2. && q > b / 2. && p <= w && q <= o, "{a} {b} {apart}");
            }
            assert!(seen > 10);
        }
        // 도감로의 동쪽 어귀.
        assert!(shared(7.6, half(7.), half(7.)).is_some_and(|q| (q - 3.74).abs() < 0.01));
    }
    /// 이웃한 칸의 하늘이 열렸으면 저마다의 벽을 세우고, 그 벽이 이웃의 차도에 들 만큼 가까우면 거기서도 나눈다.
    #[test]
    fn a_bore_beside_an_open_cell_keeps_its_own_wall() {
        let half = |width: f64| half(&Road { width, ..Road::default() });
        for (a, b) in [(7., 7.), (7., 14.), (17., 10.)] {
            let (w, o) = (half(a), half(b));
            let (mut own, mut both) = (0, 0);
            for apart in (0..300).map(|i| f64::from(i) * 0.1 + 0.03) {
                let [open, roofed] = [false, true].map(|roofed| parted(apart, w, o, roofed));
                assert_eq!(roofed, shared(apart, w, o), "{a} {b} {apart}");
                // 두 굴이 같은 답을 얻는다.
                assert_eq!(open.is_some(), parted(apart, o, w, false).is_some(), "{a} {b} {apart}");
                // `Walls::add`가 이 자리의 벽을 다른 길로 알고 빼는가.
                let dropped = apart - (w - 0.15) < b / 2. + 0.3;
                if roofed.is_some() {
                    assert_eq!(open.is_some(), dropped, "{a} {b} {apart}");
                    own += usize::from(open.is_none());
                    both += usize::from(open.is_some());
                }
            }
            assert!(own > 3 && both > 3, "{a} {b}: {own} {both}");
        }
    }
    #[test]
    fn the_roof_beside_a_bore_is_read_cell_by_cell() {
        let trench = |covered: bool, open: &[bool]| Trench { covered, across: [[[-1., 0.]; 2]; 2], shoulder: [None; 2], next: [None; 2], mouth: [false; 2], open: open.to_vec() };
        let at = |t: &Trench| [-0.1, 0.1, 0.3, 0.6, 0.9, 1., 1.1].map(|share| t.roofed_at(share));
        assert_eq!(at(&trench(true, &[true, false, false, true])), [false, false, true, true, false, false, false]);
        assert_eq!(at(&trench(true, &[])), [true; 7]);
        assert_eq!(at(&trench(false, &[])), [false; 7]);
    }
    /// 어귀의 윗벽은 그 위를 지나는 선로의 자갈 위로 솟지 않지만, 지붕과 흙은 언제나 가린다.
    #[test]
    fn the_coping_of_a_mouth_stays_below_the_track_above() {
        // 달전천벚꽃길: 도로면에서 천장의 빗금 위까지 4.84 m, 노반까지 4.97 m.
        let (low, bed) = (LOW + 0.42, 5.55 - 0.58);
        assert!((coping(low, f64::INFINITY) - low - 0.55).abs() < 1e-9);
        assert!((coping(low, bed) - bed).abs() < 1e-9);
        assert_eq!(coping(low, low - 0.3), low);
        assert!((coping(low, low + 3.) - low - 0.55).abs() < 1e-9);
    }
    /// 길이 20 m, 폭 14 m인 굴. 도로면은 10 m에 있다. 도시에서 떨어져 출구가 없는 자리다.
    fn bored(test: impl Fn(&Run)) {
        let kind = RoadKind::Under { mouths: [[1e6, 0.], [1e6, 20.]] };
        let row = Road { x: 1e6, u: 1e6, v: 20., width: 14., kind, ..Road::default() };
        let trench = Trench { covered: true, across: [[[-1., 0.]; 2]; 2], shoulder: [None; 2], next: [None; 2], mouth: [true; 2], open: vec![] };
        test(&Run { row: &row, trench: &trench, ends: [10.; 2], length: 20. });
    }
    /// 양원역 남쪽의 두 굴은 겹친 것으로 보고, 가로지르거나 거슬러 달리거나 떨어진 굴은 보지 않는다.
    #[test]
    fn two_bores_over_one_another_are_told_from_neighbours() {
        let bore = |salt, [x, z]: [f64; 2], [u, v]: [f64; 2], back| {
            let kind = RoadKind::Under { mouths: [[x, z], [u, v]] };
            Road { x, z, u, v, width: 7., forward: 2., back, salt, kind, ..Road::default() }
        };
        let one = bore(1., [11321., -4457.], [11329., -4439.], 0.);
        assert!(doubled(&one, &bore(2., [11317., -4455.], [11324., -4437.], 0.)));
        assert!(!doubled(&one, &bore(1., [11317., -4455.], [11324., -4437.], 0.)), "같은 줄기");
        assert!(!doubled(&one, &bore(2., [11324., -4437.], [11317., -4455.], 0.)), "거슬러 달리는 일방통행");
        assert!(!doubled(&one, &bore(2., [11314., -4454.], [11321., -4436.], 0.)), "2 m 넘게 겹치지 않는다");
        assert!(!doubled(&one, &bore(2., [11317., -4442.], [11333., -4452.], 0.)), "가로지른다");
        assert!(!doubled(&one, &bore(2., [11321., -4457.], [11328., -4439.], 0.)), "한 어귀에서 갈라진다");
    }
    /// 농심로의 두 굴. 한 어귀에서 들어가 나란히 가는 동안에는 마디마다 마주 보는 마디가 있고, 나눈 뒤에도 길이 이어진다.
    #[test]
    fn overlapping_bores_have_facing_nodes() {
        let chain = |salt, points: &[[f64; 2]]| {
            let mouths = [points[0], points[points.len() - 1]];
            let road = |w: &[[f64; 2]]| {
                let ([x, z], [u, v]) = (w[0], w[1]);
                Road { x, z, u, v, width: 7., forward: 1., back: 1., salt, kind: RoadKind::Under { mouths }, ..Road::default() }
            };
            points.windows(2).map(road).collect::<Vec<_>>()
        };
        let south = chain(900094., &[[-2544., 22852.], [-2563.1, 22853.3], [-2593.6, 22855.8], [-2624.2, 22858.4], [-2629.5, 22857.9]]);
        let north = chain(900095., &[[-2626.8, 22861.], [-2620., 22859.2], [-2613.9, 22858.5], [-2575.9, 22855.9], [-2550.3, 22854.1], [-2544., 22852.]]);
        let mut bores: Vec<Road> = south.iter().chain(&north).cloned().collect();
        // 지도에서 옆으로 2 m 옮긴 길로 본다.
        bores[1].mapped = Some(Box::new(([-2563.1, 22855.3, -2593.6, 22857.8], 9.)));
        // 겹친 길의 옆에 있지만 마주 보는 마디가 없는 끝의 수.
        let alone = |bores: &[Road]| {
            let near = |t: f64, o: &Road| js::min(js::abs(t), js::abs(t - o.length())) <= FACING + 0.1;
            let met = |r: &Road, p: [f64; 2]| bores.iter().any(|o| facing(r, o, p).is_some_and(|t| near(t, o)));
            let over = |r: &Road, p: [f64; 2]| bores.iter().any(|o| facing(r, o, p).is_some_and(|t| (0. ..=o.length()).contains(&t)));
            bores.iter().flat_map(|r| ends(r).map(|p| (r, p))).filter(|(r, p)| over(r, *p) && !met(r, *p)).count()
        };
        assert!(alone(&bores) > 5);
        pair_nodes(&mut bores);
        assert_eq!(alone(&bores), 0);
        assert!(bores.iter().all(|r| r.length() > FACING - 0.1));
        for before in [south, north] {
            let own: Vec<&Road> = bores.iter().filter(|r| r.salt == before[0].salt).collect();
            assert!(own.len() > before.len() && own.windows(2).all(|w| [w[0].u, w[0].v] == [w[1].x, w[1].z]));
            let long = own.iter().map(|r| r.length()).sum::<f64>() - before.iter().map(Road::length).sum::<f64>();
            assert!(long.abs() < 0.1, "{long}");
        }
        // 지도의 자리도 함께 나뉘어, 옮긴 거리가 그대로다.
        let moved: Vec<f64> = bores.iter().filter(|r| r.mapped.is_some()).map(Road::drawn_in).collect();
        assert!(moved.len() > 1 && moved.iter().all(|far| (far - 3.).abs() < 0.15), "{moved:?}");
    }
    /// 두 윗벽은 줄이 만나는 자리에서 나뉘고, 어느 쪽에서 재어도 같은 점이다.
    #[test]
    fn two_lintels_share_one_seam() {
        let (own, far): ([f64; 2], [f64; 2]) = ([1., 0.05], [-1., 0.05]);
        let (a, b) = (seam([4.5, 0.], own, far, 4.6, 4.6), seam([-4.5, 0.], far, own, 4.6, 4.6));
        assert!((a - 2.25).abs() < 1e-9 && (b - 2.25).abs() < 1e-9, "{a} {b}");
        // 나란한 두 줄은 가운데에서 나눈다.
        assert!((seam([4., 1.], [1., 0.], [-1., 0.], 4.6, 4.6) - 2.).abs() < 1e-9);
    }
    #[test]
    fn bare_roofs_get_the_soil_around_them() {
        bored(|run| {
            // 왼쪽 반에는 길이 지난다. 오른쪽 끝의 땅은 지붕보다 1 m 높다.
            let (o, top) = (half(run.row) + THICK, 14.5);
            let ground = |x: f64, _: f64| if x > 1e6 + o - 0.5 { top + 1. } else { top - 0.4 };
            let (mut banks, mut lids) = (Banks::default(), vec![]);
            cover(&mut banks, &mut lids, run, [[4., top], [8., top]], &ground, &|x, _| x < 1e6);
            let paved: Vec<_> = lids.iter().flatten().collect();
            assert!(!paved.is_empty() && paved.iter().all(|p| p.y == top && p.x < 1e6 + 2.));
            let soil = banks.points();
            let edge = soil.iter().map(|p| p.x).fold(f64::NEG_INFINITY, f64::max);
            assert!((edge - 1e6 - o).abs() < 0.01, "{edge}");
            for p in &soil {
                let high = if p.x > 1e6 + o - 0.5 { top + 1. } else { top };
                assert!((p.y - high).abs() < 1e-3, "{p:?}");
            }
        });
    }
    /// 도로보다 낮은 땅에서 지붕보다 높은 둑으로 한 칸 안에 뛰어오르는 자리의 땅도 비운다. 온전히 밑이나 위에 있는 땅은 그대로다.
    #[test]
    fn a_bank_that_rises_within_one_step_is_opened() {
        bored(|run| {
            let cliff = |_: f64, z: f64| if z < 6.5 { 9. } else { 17. };
            let cut = |step, ground: &dyn Fn(f64, f64) -> f64| run.cut(true, step, ground);
            assert!(cut([4., 8.], &cliff));
            assert!(!cut([0., 4.], &cliff) && !cut([8., 12.], &cliff));
            assert!(!cut([4., 8.], &|_, _| 9.) && !cut([4., 8.], &|_, _| 17.) && cut([4., 8.], &|_, _| 12.));
        });
    }
    #[test]
    fn nothing_grows_on_thin_soil_over_a_bore() {
        let bore = |roof: Option<[f64; 2]>| [Bore { ends: [[0., 0.], [0., 20.]], sides: [[[7.86, 0.], [-7.86, 0.]], [[7.86, 20.], [-7.86, 20.]]], half: 8., roof, rooms: Arc::new([]), above: Arc::new([]), level: [10.; 2] }];
        let tree = |roof, ground: f64, x: f64| rooted(&bore(roof), ground, x, 10., 4.);
        assert!(!tree(Some([14.5; 2]), 14.1, 0.), "지붕이 드러났다");
        assert!(!tree(Some([14.5; 2]), 15.5, 0.), "흙이 얕다");
        assert!(tree(Some([14.5; 2]), 16.1, 0.));
        assert!(!tree(None, 30., 0.), "하늘이 열렸다");
        assert!(!tree(None, 30., 9.) && tree(None, 30., 9.3), "벽에서 떨어진 자리");
        assert!(rooted(&bore(Some([14.5; 2])), 14.8, 0., 10., 0.2), "작은 것은 얕은 흙에도 선다");
    }
    /// 굴 위의 골목을 받친 흙은 어귀의 앞에서 빠지고, 토막이 이어지는 데와 굴의 뒤쪽과 도로 가까이에서는 그대로다.
    #[test]
    fn the_front_of_a_mouth_is_kept_open() {
        let sides = |z: f64| [[3.86, z], [-3.86, z]];
        let bore = |a: f64, b: f64| Bore { ends: [[0., a], [0., b]], sides: [sides(a), sides(b)], half: 4., roof: Some([14.5; 2]), rooms: Arc::new([]), above: Arc::new([]), level: [10.; 2] };
        let rooms = fronts(&[bore(0., 20.), bore(20., 40.)]);
        let open = |x: f64, y: f64, z: f64| rooms.iter().any(|room| room.holds([x, y, z]));
        assert_eq!(rooms.len(), 2, "이어지는 자리는 어귀가 아니다");
        for z in [-0.1, -2.4, 40.1, 42.4] {
            assert!(open(0., 13.5, z) && open(3.5, 15., z) && open(-3.5, 15., z), "{z}");
            assert!(!open(0., 10.5, z) && !open(4.5, 13.5, z), "{z}");
        }
        assert!([0.1, 19.9, 20.1, 39.9].iter().all(|z| !open(0., 13.5, *z)));
        assert!(soffits(&[bore(0., 20.)]).is_empty());
    }
    /// 흥선지하차도의 서쪽 어귀처럼 길이 꺾이는 어귀에서도, 앞의 자리가 비스듬한 어귀의 줄에 틈 없이 닿고 내려오는 길을 따라간다.
    #[test]
    fn the_front_of_a_bent_mouth_follows_the_way_down() {
        let row = |x: f64, z: f64, u: f64, v: f64, kind| Road { x, z, u, v, width: 5., kind, ..Road::default() };
        let (way, tube) = (row(5939., -19418., 5968., -19412., RoadKind::Mapped), row(5968., -19412., 5989.5, -19405.5, RoadKind::Under { mouths: [[5968., -19412.], [5989.5, -19405.5]] }));
        let heading = |r: &Road| [(r.u - r.x) / r.length(), (r.v - r.z) / r.length()];
        let (down, into) = (heading(&way), heading(&tube));
        let square = |[x, z]: [f64; 2]| [[-z, x]; 2];
        let seam = bend(into, into.map(|v| -v), down.map(|v| -v), true, None).0;
        let trench = |covered: bool, across| Trench { covered, across, shoulder: [None; 2], next: [None; 2], mouth: [covered, false], open: vec![] };
        let (own, before) = (trench(true, [seam, square(into)]), trench(false, [square(down), seam]));
        let bore = |r: &Road, trench: &Trench| {
            let run = Run { row: r, trench, ends: [10.; 2], length: r.length() };
            let w = half(r) + THICK / 2.;
            let sides = [0., run.length].map(|t| [run.place(t, -w), run.place(t, w)]);
            Bore { ends: ends(r), sides, half: half(r) + THICK, roof: trench.covered.then_some([14.5; 2]), rooms: Arc::new([]), above: Arc::new([]), level: [10.; 2] }
        };
        let rooms = fronts(&[bore(&way, &before), bore(&tube, &own)]);
        for q in [-3.4, -2., 0., 2., 3.4] {
            for back in [0.02, 0.5, 3., 5.9] {
                let across = seam[usize::from(q > 0.)];
                let [x, z] = [0, 1].map(|k| [5968., -19412.][k] + across[k] * q - down[k] * back);
                assert!(rooms.iter().any(|room| room.holds([x, 13.5, z])), "옆 {q}, 앞 {back}");
            }
        }
    }
    /// 양원역 남쪽의 어귀로 내려가는 길. 둥근 모퉁이의 끝에서 칸을 나누고, 비스듬한 끝에서는 턱의 줄이 길보다 짧은 만큼 자리를 옮긴다.
    #[test]
    fn the_ledge_stops_where_the_corner_is_rounded() {
        let row = Road { x: 11317., z: -4460., u: 11321., v: -4457., width: 7., ..Road::default() };
        let way = [0.8, 0.6];
        let square = [[-0.6, 0.8]; 2];
        // 앞 끝의 왼쪽 턱이 1 m 앞에서 시작한다.
        let across = [[-0.6 - way[0] / 3.5, 0.8 - way[1] / 3.5]; 2];
        let trench = Trench { covered: false, across: [across, square], shoulder: [None; 2], next: [None; 2], mouth: [false; 2], open: vec![] };
        let run = Run { row: &row, trench: &trench, ends: [10.; 2], length: 5. };
        let [a, b] = run.beside(-3.5, [1., 3.]);
        assert!(js::abs(a) < 1e-9 && js::abs(b - 2.5) < 1e-9, "{a} {b}");
        assert_eq!(parts(vec![[0., 5.]], &[vec![[a, b]], vec![]]), [[0., b], [b, 5.]]);
        assert_eq!(parts(vec![[0., 5.]], &[vec![], vec![[-1., 4.98]]]), [[0., 5.]]);
        // 어귀에서 29도 꺾이는 몫. 바깥 모서리에 0.9 m의 쐐기가 빈다.
        let (own, into) = (way, [8. / 388f64.sqrt(), 18. / 388f64.sqrt()]);
        let lean = half_turn(own, bend(own, own, into, false, None).0);
        assert!((3.5 * lean - 0.9).abs() < 0.03, "{lean}");
        assert!(half_turn(own, square) < 1e-9);
    }
    /// 폭 14 m인 길이 26.7도 꺾이며 7 m로 줄어드는 자리((3716, 36956)). 넓은 길의 꺾이는 안쪽 모서리가 비운 땅 안에 든다.
    #[test]
    fn a_wide_road_keeps_its_inner_corner_where_it_narrows() {
        let row = Road { u: 27., v: -10., width: 14., ..Road::default() };
        let (l, turn) = (row.length(), 26.7f64.to_radians());
        let own = [row.u / l, row.v / l];
        let square = [-own[1], own[0]];
        // 왼쪽(`q`가 음수)으로 꺾인다.
        let next = [0, 1].map(|k| -own[k] * turn.cos() - square[k] * turn.sin());
        // 넓은 길의 모서리를 비우는가.
        let clear = |narrower: Option<[f64; 2]>| {
            let (across, shoulder) = bend(own, own.map(|v| -v), next, true, narrower);
            let trench = Trench { covered: false, across: [across, [square; 2]], shoulder: [shoulder, None], next: [None; 2], mouth: [false; 2], open: vec![] };
            let run = Run { row: &row, trench: &trench, ends: [0.; 2], length: l };
            let w = half(&row) + THICK - 0.06;
            let well = [run.place(0., -w), run.place(0., 0.), run.place(4., 0.), run.place(4., -w)];
            // 시험 `streets_pass_under_the_railway`가 보는 첫 점.
            let [x, z] = [0, 1].map(|k| own[k] * 0.75 + square[k] * (0.2 - row.width / 2.));
            let turned = [0, 1, 2, 3].map(|i| {
                let ([a, b], [c, d]) = (well[i], well[(i + 1) % 4]);
                (c - a) * (z - b) - (d - b) * (x - a)
            });
            (turned.iter().all(|v| *v >= 0.) || turned.iter().all(|v| *v <= 0.), shoulder)
        };
        assert_eq!(clear(None), (false, None));
        let small = half(&Road { width: 7., ..Road::default() });
        let (free, shoulder) = clear(Some([half(&row), small]));
        let [left, right] = shoulder.expect("폭이 줄어드는 자리의 벽");
        assert!(free && right == small && (left - small / turn.cos()).abs() < 1e-9 && left < half(&row));
        // 폭이 같으면 전처럼 두 옆을 함께 비스듬히 자른다.
        assert_eq!(clear(Some([half(&row); 2])), (false, None));
    }
    /// 세평지하차도로 들어가는 길과 나오는 길이 덕영대로까지 끊기지 않는다.
    #[test]
    fn the_roads_of_sepyeong_underpass_reach_the_avenue() {
        let mut roads = RoadNetwork::new(MAP.clone());
        underpasses(&mut roads);
        let cells: Vec<_> = (7..=9).flat_map(|i| (133..=136).map(move |j| (i, j))).collect();
        let near: Vec<&Road> = cells.into_iter().flat_map(|c| roads.cell(c)).map(|id| &roads[id]).filter(|r| !r.bridge && r.width >= 5.).collect();
        let into = |p: [f64; 2]| near.iter().filter(|r| [r.u, r.v] == p).count();
        let from = |p: [f64; 2]| near.iter().filter(|r| [r.x, r.z] == p).count();
        // 들어가는 길의 첫 마디와 나오는 길의 끝 마디.
        assert!(into([2226.9, 33736.8]) > 0 && from([2231.1, 33744.]) > 0);
        for &Join { salt, points, .. } in &JOINS[..2] {
            let own: Vec<&&Road> = near.iter().filter(|r| r.salt == salt).collect();
            assert_eq!(own.len(), points.len() - 1);
            assert!(own.iter().all(|r| steep(r) && r.length() > 3. && r.length() < 48.));
            // 마디는 셈한 교차점 하나를 빼고 모두 지도의 길이 가진 끝점이다.
            let mapped = |p: &[f64; 2]| near.iter().any(|r| r.salt != salt && ([r.x, r.z] == *p || [r.u, r.v] == *p));
            assert!(points.iter().all(|p| mapped(p) || *p == [2236.9, 33731.6]), "{salt}");
        }
        assert_eq!(near.iter().filter(|r| steep(r) && JOINS.iter().all(|j| j.salt != r.salt)).count(), 2);
    }
    /// 남위례, 곤지암, 가평의 끊겼던 길: 토막이 빠짐없이 이어지고, 첫 마디와 끝 마디가 다른 길의 끝에 닿는다.
    #[test]
    fn the_roads_cut_short_beyond_line_one_reach_the_next_street() {
        let mut roads = RoadNetwork::new(MAP.clone());
        let before = roads.len();
        underpasses(&mut roads);
        let cells: Vec<_> = roads.cells().collect();
        let all: Vec<&Road> = cells.into_iter().flat_map(|c| roads.cell(c)).map(|id| &roads[id]).collect();
        // 벚꽃길은 지도 자료의 어느 길에도 닿지 않고 땅 위에서 끝난다.
        const LAST: [f64; 2] = [45492., -25900.5];
        for Join { salt, width, under, points, .. } in &JOINS[2..] {
            let mut own: Vec<&Road> = (before..roads.len()).map(|id| &roads[id as RoadId]).filter(|r| r.salt == *salt).collect();
            own.sort_by(|a, b| a.chain.total_cmp(&b.chain));
            let nodes = nodes(points);
            assert_eq!(own.len(), nodes.len() - 1, "{salt}");
            for (r, w) in own.iter().zip(nodes.windows(2)) {
                assert!([r.x, r.z] == w[0] && [r.u, r.v] == w[1] && r.length() > 3. && r.length() < 41., "{r:?}");
                assert!(r.width == *width && buried(r) == *under && r.forward == 1. && r.back == 1., "{r:?}");
            }
            for p in [nodes[0], nodes[nodes.len() - 1]] {
                let met = all.iter().any(|r| r.salt != *salt && !r.bridge && ends(r).contains(&p));
                assert!(met || p == LAST, "{salt} {p:?}");
            }
        }
    }
    /// 1호선의 장면에서 다시 나눈 공원로: 둑 밑의 두 토막만 굴이고, 여섯 토막이 지도의 두 어귀 사이를 빠짐없이 잇는다.
    #[test]
    fn gongwon_ro_is_a_bore_only_under_the_bank() {
        let mut roads = RoadNetwork::new(MAP.clone());
        underpasses(&mut roads);
        let own = |roads: &RoadNetwork| -> Vec<Road> {
            let cells = (-34..=-32).flat_map(|i| (25..=27).map(move |j| (i, j)));
            let mut out: Vec<_> = cells.flat_map(|c| roads.cell(c)).map(|id| roads[id].clone()).filter(|r| r.salt == GONGWON.0).collect();
            out.sort_by(|a, b| a.chain.total_cmp(&b.chain));
            out
        };
        let before = own(&roads);
        assert!(before.len() == 4 && before.iter().all(buried));
        split_gongwon(&mut roads);
        let after = own(&roads);
        assert_eq!(after.iter().map(buried).collect::<Vec<_>>(), [false, true, true, false, false, false]);
        assert!(after.windows(2).all(|w| [w[0].u, w[0].v] == [w[1].x, w[1].z]));
        let (first, last) = (&after[0], &after[5]);
        assert_eq!([first.x, first.z, last.u, last.v], [before[0].x, before[0].z, before[3].u, before[3].v]);
        for r in &after {
            assert!(r.length() > 15. && r.length() < 41. && [r.width, r.forward, r.back] == [14., 2., 2.] && r.chained, "{r:?}");
            // 새 마디가 지도의 곧은 줄에서 벗어나지 않는다.
            for [x, z] in ends(r) {
                assert!(beside(&Road { u: last.u, v: last.v, ..first.clone() }, x, z) < 0.1, "{x} {z}");
            }
        }
    }
    #[test]
    fn every_underpass_joins_a_street_at_both_mouths() {
        let mut roads = RoadNetwork::new(MAP.clone());
        let before = roads.len();
        underpasses(&mut roads);
        assert!(roads.len() - before > 300);
        let mut ends_of: HashMap<(u64, u64), usize> = HashMap::new();
        let cells: Vec<_> = roads.cells().collect();
        for r in cells.into_iter().flat_map(|c| roads.cell(c)).map(|id| &roads[id]).filter(|r| !buried(r)) {
            ends(r).into_iter().for_each(|p| *ends_of.entry((p[0].to_bits(), p[1].to_bits())).or_default() += 1);
        }
        // 어귀를 옮기며 줄인 길도 새 번호를 받는다.
        for r in (before..roads.len()).map(|id| &roads[id as RoadId]).filter(|r| buried(r)) {
            let RoadKind::Under { mouths } = r.kind else { panic!() };
            assert!(r.length() > 0.4 && r.length() < 41. && r.width >= 5. && r.forward + r.back > 0., "{r:?}");
            for p in mouths {
                assert!(ends_of.contains_key(&(p[0].to_bits(), p[1].to_bits())), "{p:?}");
            }
        }
        // 옮긴 어귀의 두 토막과 길 밑의 굴 둘이 빠짐없이 들어갔다.
        let count = |salt: f64| (before..roads.len()).filter(|id| roads[*id as RoadId].salt == salt && buried(&roads[*id as RoadId])).count();
        assert_eq!([SHORT.0, HIDDEN[0].0, HIDDEN[1].0].map(count), [2, 4, 4]);
        assert!(!ends_of.contains_key(&(SHORT.1[0].to_bits(), SHORT.1[1].to_bits())));
    }
}
