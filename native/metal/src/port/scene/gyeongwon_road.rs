//! src/scene/gyeongwon-road.ts
use crate::course::Course;
use crate::geom::*;
use crate::js;
use crate::lines::smoothstep;
use crate::material::Mat;
use crate::scene::geometry::*;
use crate::scene::land::{TerrainNodes, TunnelNode};
use crate::scene::road_network::{Cell, Edit, Road, RoadNetwork};
use std::sync::LazyLock;

// OSM motorway grade separation and filmed crossings along the Gyeongwon
// line. Only promote bridge rows in the immediate track corridor. Neighbouring
// paths, the parallel riverside motorway and level crossings keep their DEM.
pub fn gyeongwon_overpass(c: &Course, r: &Road) -> bool {
    let line = &*c.line.code;
    if line != "Kc" && line != "Kd" || !r.bridge {
        return false;
    }
    let (x, z) = ((r.x + r.u) * 0.5, (r.z + r.v) * 0.5);
    // Wangsimni-ro 392612075/72. The Bundang ramp passes under it as well.
    if x > 5350. && x < 5465. && z > 835. && z < 930. {
        return true;
    }
    if line != "Kc" {
        return false;
    }
    x > -1440. && x < -1380. && z > 4730. && z < 4820. // Hangang-daero 1507882818/19
        || LINKS.iter().any(|l| !l.level && l.id == r.salt)
        || x > 1380. && x < 1450. && z > 5050. && z < 5180. // Noksapyeong-daero 1091571409/10
        || x > 4410. && x < 4620. && z > 2160. && z < 2260. // Ttukseom-ro 59079366/47
        || x > 5040. && x < 5110. && z > 1580. && z < 1730. // Eungbong bridge 26965302/967697621
}

/// 이촌에서 서빙고로로 내려오는 램프의 way 번호.
pub const SEOBINGGO_RAMP: f64 = 1571298739.;
/// A way restored to the map: its OSM id, lanes and course. `level` ways
/// lie at grade, the others on viaducts.
struct Link {
    id: f64,
    lanes: f64,
    points: &'static [[f64; 2]],
    level: bool,
}
const fn link(id: f64, lanes: f64, points: &'static [[f64; 2]], level: bool) -> Link {
    Link { id, lanes, points, level }
}
// The road export omits *_link. Reinstate the one-way branches whose
// viaducts cross the tracks in the two Seobinggo approaches. Terminal
// vertices snap to the pre-existing carriageway nodes of seoul-streets.
// OSM coordinates simplified in metres. Width and lift are estimates.
const LINKS: &[Link] = &[
    link(
        246253109.,
        2.,
        &[
            [146., 5022.],
            [174., 5043.],
            [239., 5070.],
            [352., 5115.],
            [403., 5136.],
            [421., 5146.],
            [432., 5160.],
            [440., 5178.],
            [456., 5257.],
        ],
        false,
    ),
    link(
        246253100.,
        2.,
        &[
            [753.8, 5089.5],
            [707., 5096.],
            [643., 5109.],
            [601., 5117.],
            [542., 5120.],
            [490., 5117.],
            [480., 5120.],
            [470., 5126.],
            [462., 5136.],
            [459., 5146.],
            [456., 5257.],
        ],
        false,
    ),
    link(
        SEOBINGGO_RAMP,
        3.,
        &[
            [481., 5270.],
            [497., 5201.],
            [503., 5185.],
            [516., 5169.],
            [528., 5160.],
            [554., 5151.],
            [675., 5137.],
            [703., 5131.],
        ],
        false,
    ),
    // 위성 사진에서 램프의 난간은 x 700쯤에서 끝나고, 세 차로는 서빙고로의 남쪽에 붙어 땅 위를 간다.
    link(SEOBINGGO_RAMP, 3., &[[703., 5131.], [814., 5104.]], true),
    link(
        183272556.,
        1.,
        &[
            [2345.5, 4325.2],
            [2303., 4361.7],
            [2277., 4384.],
            [2232., 4429.],
            [2207., 4462.],
            [2169., 4523.],
            [2044., 4775.],
            [2025., 4805.],
            [2009., 4828.],
            [1962., 4879.],
            [1911., 4911.],
            [1867., 4934.],
            [1848., 4953.],
            [1828., 4973.],
        ],
        false,
    ),
    link(
        183272645.,
        1.,
        &[
            [1751., 5050.],
            [1802., 5007.],
            [1948., 4932.],
            [1982., 4895.],
            [2033., 4808.],
            [2172., 4525.],
            [2211., 4465.],
            [2251., 4418.],
            [2298., 4372.5],
            [2346., 4326.],
        ],
        false,
    ),
    // At street level the missing links are the drop-off loop and two
    // turns flanking the red diagonal crosswalk on Wangsimni Plaza.
    link(
        247789680.,
        2.,
        &[
            [5290., 472.],
            [5288., 435.],
            [5292., 390.],
            [5290., 373.5],
            [5284., 368.],
            [5278., 369.],
            [5273., 369.],
            [5268.3, 371.6],
            [5266.7, 376.8],
            [5267., 388.],
            [5268., 440.],
            [5268.7, 443.],
            [5276., 475.],
        ],
        true,
    ),
    link(247789700., 1., &[[5281., 501.], [5280.7, 508.5], [5277.6, 516.6], [5271., 523.]], true),
    link(188174592., 1., &[[5264., 531.], [5275.7, 540.3], [5291.2, 554.1], [5301., 563.]], true),
];

// The stacked portion of Seobinggo-ro is squeezed between the embankment
// and the hillside. Aerial imagery shows the upper two-lane road 175357600
// over 921806374 and their flare into Ttukseom-ro 1491915091 / 1395426736.
// Correct the default 17 m width and align both decks with the west bank
// of the simulated Kc pair. Neighbouring chains share their shifted nodes.
/// How far west the upper road moves at each easting so that its axis falls
/// within a metre of that of the lower one. The map draws them side by side.
/// Both have two lanes in a box 9.9 m wide (Dumugae Bridge, Seoul's 2017
/// inspection, opengov.seoul.go.kr/public/14410138).
const UPPER: [[f64; 2]; 12] = [
    [2979., 0.], [3000., 3.], [3021., 4.65], [3051., 4.05], [3089., 3.6], [3127., 3.75],
    [3166., 3.], [3204., 2.45], [3242., 2.7], [3281., 2.65], [3320., 2.7], [3363., 2.8],
];
fn oksu_approach(row: &Road) -> Option<Road> {
    let &Road { x, z, u, v, salt: id, .. } = row;
    let upper = id == 5232. || id == 1077.;
    if !upper && id != 1250. && id != 3779. || x < 2500. || x > 3480. || z < 2850. || z > 4200. {
        return None;
    }
    let shift = |x: f64, z: f64| {
        if upper {
            // Directly above the lower road as far as the east end of the box,
            // where the two part before their levels meet.
            let n = UPPER.windows(2).position(|k| x <= k[1][0]);
            let a = match n {
                _ if x <= UPPER[0][0] => 0.,
                Some(n) => {
                    let ([p, q], [r, s]) = (UPPER[n], UPPER[n + 1]);
                    q + (s - q) * (x - p) / (r - p)
                }
                None => UPPER[UPPER.len() - 1][1],
            };
            let dx = (a + 11.158 * smoothstep(3363., 3385., x)) * (1. - smoothstep(3385., 3449., x));
            return [x - dx, z - dx * 0.5];
        }
        // Keep the two one-way roads apart in front of Hannam station.
        // The lower one returns under the upper one at its bridge start.
        let separated = smoothstep(2720., 2790., x) * (1. - smoothstep(2954., 2994., x));
        let w = smoothstep(2526., 2550., x) * (1. - 0.82 * separated);
        let mix = smoothstep(2955., 3065., x);
        let dx = (4.4 + 1.61 * mix + 1.73 * smoothstep(3377., 3402., x)) * w * (1. - smoothstep(3414., 3464., x));
        [x - dx, z - 7.7 * w * (1. - mix) - 0.5 * dx * mix]
    };
    let ([x1, z1], [u1, v1]) = (shift(x, z), shift(u, v));
    let mut r = Road { x: x1, z: z1, u: u1, v: v1, ..row.clone() };
    let mid = (x + u) / 2.;
    if !upper || mid >= 3363. {
        // Start the two-lane section at the bend by Hannam's east end.
        // Extending the taper one segment further clips the platform buffer.
        let lanes = if mid < 2745. || mid >= 3377. && mid < 3396. { 3. } else { if mid < 3377. { 2. } else { 4. } };
        r.width = if lanes == 2. { 7. } else { if lanes == 3. { 10. } else { 14. } };
        r.forward = lanes;
    }
    Some(r)
}

// Only the riverside roads are also visible from the Line 3 bridge.
pub fn oksu_approach_roads(roads: &mut RoadNetwork) {
    for i in 10..=13 {
        for j in 11..=16 {
            roads.edit((i, j), |r| oksu_approach(r).map_or(Edit::Keep, |r| Edit::Replace(Box::new(r))));
        }
    }
    // Dongho-ro climbs beside Line 3 to the north of Oksu, its middle some 9 m
    // from that of the tracks. The 17 m of five lanes reached over the rails.
    // Three lanes are an estimate: what fits between the two.
    for cell in [(13, 9), (13, 10)] {
        roads.edit(cell, |r| match r.salt == 1884. && r.width == 17. && r.z + r.v < 5210. {
            true => Edit::Replace(Box::new(Road { width: 10., forward: 3., ..r.clone() })),
            false => Edit::Keep,
        });
    }
}

pub fn gyeongwon_roads(roads: &mut RoadNetwork) {
    oksu_approach_roads(roads);
    // Extend both short Hangang-daero spans to the outside of the skew deck.
    for cell in [(-6, 19), (-6, 18)] {
        roads.edit(cell, |r| {
            if !(r.x == -1410. && r.z == 4816. || r.x == -1420. && r.z == 4784.) {
                return Edit::Keep;
            }
            Edit::Replace(Box::new(Road { bridge: true, ..r.clone() }))
        });
    }
    // The default two-way widths were assigned to *each* side in the old
    // export. Pull the shoulder away from the rails without detaching joins.
    for i in 4..=18 {
        for j in 8..=21 {
            roads.edit((i, j), |r| {
                let &Road { x, z, u, v, width: w, salt: chain, .. } = r;
                let ttuk = chain == 4876. && x > 4060. && x < 4610. && z > 2150. && z < 2470.;
                let seob = chain == 2343. && x > 1370. && x < 2320. && z > 4310. && z < 5150.;
                let median = (chain == 2343. || chain == 6764.) && x >= 1089. && x <= 1405. && z >= 5050. && z <= 5130.;
                if !ttuk && !seob && !median {
                    return if portal_strip(r) { Edit::Drop } else { Edit::Keep };
                }
                let mut row = r.clone();
                if ttuk {
                    let t = |x: f64| smoothstep(4120., 4240., x) * (1. - smoothstep(4380., 4500., x));
                    row.z = z - 4.8 * t(x);
                    row.v = v - 4.8 * t(u);
                    row.width = js::min(w, 10.);
                    row.forward = 3.;
                } else if median {
                    // OSM 544047341 and 218959283 flank the underpass. Leave the
                    // sunken lanes visible in the median, especially at their mouth.
                    row.width = 10.;
                    row.forward = 3.;
                } else if seob {
                    let t = |x: f64| smoothstep(1540., 1770., x) * (1. - smoothstep(2110., 2280., x));
                    row.x = x - 4. * t(x);
                    row.z = z - 5.1 * t(x);
                    row.u = u - 4. * t(u);
                    row.v = v - 5.1 * t(u);
                    row.width = 10.;
                    row.forward = 3.;
                }
                if portal_strip(&row) { Edit::Drop } else { Edit::Replace(Box::new(row)) }
            });
        }
    }
    for link in LINKS {
        add_link(roads, link);
    }
}
// The Seobinggo underpass portals are drawn with their ramps below.
// Omit the level access strips that would cover the sunken pavement.
fn portal_strip(r: &Road) -> bool {
    const ENDS: [[f64; 2]; 6] = [[1154., 5090.], [1182., 5093.], [1209., 5096.], [1257., 5096.], [1217., 5091.], [1176., 5086.]];
    r.width == 4. && (r.x >= 1204. && r.x <= 1302. && r.z >= 5184. && r.z <= 5280. || ENDS.contains(&[r.x, r.z]))
}
/// Where the two ramps of Banpo Bridge leave their viaducts and where they lie on
/// the road beside them, as eastings. OSM ends `bridge` at the first (1414486713,
/// 1029222090 and 1414486734), and the window view Xh5pBU8MKYw shows a wall of
/// concrete blocks there, some 4.5 m high, at 395 s. The feet are where the lanes
/// of the map begin to overlap. The west end of 183272645 joins a viaduct.
/// 서빙고로로 내려오는 램프는 위성 사진의 그림자가 x 555에서 695까지 고르게 줄어든다.
const FILLS: [(f64, f64, f64); 4] =
    [(183272556., 1911., 1848.), (183272556., 2207., 2303.), (183272645., 2211., 2298.), (SEOBINGGO_RAMP, 555., 695.)];
/// How much of the full height a ramp has at this easting.
fn raised(id: f64, x: f64) -> f64 {
    // The landed part keeps 2 cm below the road that carries it.
    FILLS.iter().filter(|f| f.0 == id).map(|(_, top, foot)| js::max(-0.005, js::min(1., (x - foot) / (top - foot)))).fold(1., js::min)
}
/// What carries a piece of the ramps of Banpo Bridge.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Bearing {
    Piers,
    /// Earth between block walls.
    Fill,
    /// The road that it has joined.
    Road,
}
pub fn banpo_ramp(r: &Road) -> Option<Bearing> {
    // 낮은 쪽 절반은 흙을 채운 벽으로 본다. 벽의 모양은 추정이다.
    if r.salt == SEOBINGGO_RAMP {
        let t = raised(r.salt, (r.x + r.u) / 2.);
        return (r.bridge && t < 0.5).then_some(if t > 0. { Bearing::Fill } else { Bearing::Road });
    }
    if r.salt != 183272556. && r.salt != 183272645. {
        return None;
    }
    let x = (r.x + r.u) / 2.;
    Some(match raised(r.salt, x) {
        1. if r.salt == 183272645. && x < 1790. => Bearing::Road,
        1. => Bearing::Piers,
        t if t > 0. => Bearing::Fill,
        _ => Bearing::Road,
    })
}
/// A wall of stained concrete blocks from the ground up to a sloping edge. It faces the
/// right hand of someone who walks from `a` to `b`.
fn block_face(b: &Batch, ground: &dyn Fn(f64, f64) -> f64, from: Vector3, to: Vector3) {
    const COURSE: f64 = 0.5;
    const JOINT: f64 = 0.035;
    // 바탕이 갈색인 `CEMENT`로는 나무판처럼 보였다.
    let key = Mat::BASE;
    let n = js::max(1., js::round(js::hypot(&[to.x - from.x, to.z - from.z]) / 3.));
    let at = |t: f64| *from.clone().lerp(to, t);
    for i in js::range(0., n) {
        let (p, q) = (at(i / n), at((i + 1.) / n));
        let low = js::min(ground(p.x, p.z), ground(q.x, q.z)) - 0.3;
        let first = (low / COURSE).floor();
        for k in js::range(first, (js::max(p.y, q.y) / COURSE).ceil()) {
            let strip = |lo: f64, hi: f64, shade: u32| {
                let [a, z] = [p, q].map(|p| js::min(hi, p.y));
                if js::max(a, z) - lo < 0.005 {
                    return;
                }
                let corner = |p: Vector3, y: f64| Vector3::new(p.x, js::max(lo, y), p.z);
                b.quad(key, corner(p, lo), corner(q, lo), corner(q, z), corner(p, a), shade, 3.);
            };
            let y = k * COURSE;
            // Every block has its own tone, and water has run down some of the joints.
            let tone = js::abs(js::sin(p.x * 12.99 + p.z * 78.23 + k * 37.72) * 43758.55) % 1.;
            let wet = js::abs(js::sin(p.x * 3.17 + p.z * 5.31) * 9151.7) % 1. < 0.22;
            let grey = (1. - 0.12 * tone) * if wet { 0.92 } else { 1. };
            let shade = [0xbd, 0xb8, 0xac].into_iter().fold(0, |all, c| all << 8 | (f64::from(c) * grey) as u32);
            strip(y, y + JOINT, 0x7d786d);
            strip(y + JOINT, y + COURSE, shade);
        }
    }
}
/// The edges of a ramp of Banpo Bridge: a kerb with a tube on short posts, and below it the
/// block walls where the ramp stands on earth.
pub fn banpo_ramp_edges(b: &Batch, r: &Road, level: [f64; 2], ground: &dyn Fn(f64, f64) -> f64) {
    let bearing = banpo_ramp(r);
    if bearing.is_none_or(|kind| kind == Bearing::Road) {
        return;
    }
    let length = r.length();
    let (dx, dz) = ((r.u - r.x) / length, (r.v - r.z) / length);
    let at = |t: f64, q: f64, y: f64| Vector3::new(r.x + dx * t - dz * q, level[0] + (level[1] - level[0]) * t / length + y, r.z + dz * t + dx * q);
    let half = r.width / 2.;
    for side in [-1., 1.] {
        // Both pieces of a bend end on the line that halves it.
        let miter = |turn: f64| side * half * js::tan(turn * 0.01 / 2.);
        let (lo, hi) = (-miter(r.begin), length + miter(r.end));
        let line = side * (half - 0.15);
        b.rod(Mat::CEMENT, at(lo, line, 0.13), at(hi, line, 0.13), 0.3, 0xa7a196, 0.34);
        b.rod(Mat::STEEL, at(lo, line, 0.78), at(hi, line, 0.78), 0.11, 0xa9aeac, 0.);
        let n = js::max(1., js::round((hi - lo) / 3.));
        for i in js::range(0., n) {
            let t = lo + (hi - lo) * (i + 0.5) / n;
            b.rod(Mat::STEEL, at(t, line, 0.25), at(t, line, 0.8), 0.1, 0x8d9290, 0.);
        }
        if bearing == Some(Bearing::Fill) {
            let edge = side * (half + 0.02);
            let ends = [at(lo, edge, -0.04), at(hi, edge, -0.04)];
            let [from, to] = if side > 0. { ends } else { [ends[1], ends[0]] };
            block_face(b, ground, from, to);
        }
    }
    // The abutment under the first beam of the viaduct.
    let first = |x: f64| FILLS.iter().any(|f| f.0 == r.salt && f.1 == x) || r.salt == SEOBINGGO_RAMP && x == 614.5;
    if bearing == Some(Bearing::Fill) {
        if first(r.x) {
            block_face(b, ground, at(-0.02, -half, -0.7), at(-0.02, half, -0.7));
        }
        if first(r.u) {
            block_face(b, ground, at(length + 0.02, half, -0.7), at(length + 0.02, -half, -0.7));
        }
    }
}
fn add_link(roads: &mut RoadNetwork, link: &Link) {
    let &Link { id, lanes, points, level } = link;
    let width = if lanes == 3. {
        10.
    } else if lanes == 2. {
        7.
    } else {
        4.24
    };
    let bridge = !level;
    let mut chain = 0.;
    let mut rows: Vec<(Cell, Road)> = vec![];
    for pair in points.windows(2) {
        let ([ax, az], [bx, bz]) = (pair[0], pair[1]);
        let length = js::hypot(&[bx - ax, bz - az]);
        let parts = (length / 36.).ceil();
        for i in js::range(0., parts) {
            let x = ax + (bx - ax) * i / parts;
            let z = az + (bz - az) * i / parts;
            let u = if i + 1. == parts { bx } else { ax + (bx - ax) * (i + 1.) / parts };
            let v = if i + 1. == parts { bz } else { az + (bz - az) * (i + 1.) / parts };
            let mut row = Road {
                x,
                z,
                u,
                v,
                width,
                bridge,
                freeway: bridge,
                chained: true,
                forward: lanes,
                salt: id,
                chain: js::round(chain * 10.),
                lift: if bridge { [x, u].map(|x| 38. * raised(id, x)) } else { [0.; 2] },
                ..Road::default()
            };
            // Extend the parapet on the outside at both ends of each bend.
            // The local right vector of a street is (-dz, dx).
            if let Some((_, previous)) = rows.last_mut() {
                let (dx, dz) = (x - previous.x, z - previous.z);
                let turn = js::atan2(dz * (u - x) - dx * (v - z), dx * (u - x) + dz * (v - z));
                previous.end = js::round(100. * turn);
                row.begin = previous.end;
            }
            rows.push((row.cell(), row));
            chain += length / parts;
        }
    }
    for (cell, row) in rows {
        roads.push(cell, row);
    }
}

// Ichon-ro descends into the two portals of Seobinggo underpass, OSM
// 246253102 and 1571298742. The southern U-turn follows 1571298741.
// Portal positions come from the map. Ramp heights are visual estimates.
#[derive(Clone, Copy)]
struct Approach {
    x: f64,
    z: f64,
    y: f64,
    length: f64,
    dx: f64,
    dz: f64,
}
static APPROACHES: LazyLock<[Approach; 2]> = LazyLock::new(|| {
    [[1145., 5085.4, 1257., 5098.5, 20.01], [1204.5, 5279.1, 1300., 5186.2, 16.93]].map(|[x, z, u, v, y]| {
        let length = js::hypot(&[u - x, v - z]);
        Approach { x, z, y, length, dx: (u - x) / length, dz: (v - z) / length }
    })
});

// The capped central deck at the north end of Dongjak Bridge is tagged
// construction and access=no (857690348). It shares the splayed abutment
// with 1571298739 and ends above the storage-yard crossing. Its cap and
// physical barricade are visible from above. Never route traffic onto it.
pub fn dongjak_deck(b: &Batch, d: f64) {
    let y = |z: f64| {
        if z <= 5179. {
            28.95
        } else {
            if z <= 5201. {
                28.95 - 0.94 * (z - 5179.) / 22.
            } else {
                if z < 5235.5 { 28.01 - 1.7 * (z - 5201.) / 34.5 } else { 26.31 - 0.59 * (z - 5235.5) / 34.5 }
            }
        }
    };
    let west = |z: f64| 477.55 - 0.0211 * (z - 5148.43);
    let east = |z: f64| js::min(west(z) + 11.43, 476. + (5270. - z) * 16. / 69.);
    let p = |z: f64, x: f64, h: f64| Vector3::new(x, y(z) + h, z);
    let section = [5148.43, 5158., 5179., 5191., 5201., 5214., 5221., 5235.5, 5249., 5270.];
    for pair in section.windows(2) {
        let (l, r) = (pair[0], pair[1]);
        let a = |t: f64, h: f64| p(l, west(l) + (east(l) - west(l)) * t, h);
        let z = |t: f64, h: f64| p(r, west(r) + (east(r) - west(r)) * t, h);
        b.quad(Mat::BASE, a(0., 0.), z(0., 0.), z(1., 0.), a(1., 0.), 0x494747, 3.);
        b.quad(Mat::CEMENT, a(0., -0.47), a(1., -0.47), z(1., -0.47), z(0., -0.47), 0x959186, 3.);
        for t in [0., 1.] {
            b.quad(Mat::CEMENT, a(t, -0.49), a(t, 0.), z(t, 0.), z(t, -0.49), 0x88837a, 3.);
            if t == 1. && l >= 5221. {
                continue;
            }
            b.rod(Mat::CEMENT, a(t, 0.32), z(t, 0.32), 0.34, 0xb4b0a6, 0.36);
            b.rod(Mat::STEEL, a(t, 0.75), z(t, 0.75), 0.052, 0x888a88, 0.);
            b.rod(Mat::STEEL, a(t, 0.59), a(t, 0.79), 0.053, 0x797d7e, 0.);
        }
        for t in [0.12, 0.4, 0.62, 0.88] {
            b.rod(Mat::STEEL, a(t, -1.04), z(t, -1.04), 0.625, 0x345c79, 0.16);
            b.rod(Mat::STEEL, a(t, -1.68), z(t, -1.68), 0.069, 0x2e4c63, 0.57);
        }
        if l > 5236. {
            continue;
        }
        b.rod(Mat::STEEL, a(0.1, -1.07), a(0.9, -1.07), 0.36, 0x385d75, 0.24);
        b.rod(Mat::STEEL, a(0.12, -1.59), z(0.88, -1.59), 0.09, 0x38708f, 0.17);
        b.rod(Mat::STEEL, a(0.88, -1.59), z(0.12, -1.59), 0.09, 0x38708f, 0.17);
    }
    for z in [5149., 5187., 5222.] {
        let x = (west(z) + east(z)) * 0.5;
        let h = y(z) - 1.75;
        let w = east(z) - west(z);
        b.block(Mat::CEMENT, x, (h + 15.) / 2., z, 3.47, h - 15., 2.08, 0x918b7c, 0.);
        b.block(Mat::CEMENT, x, h - 0.73, z, w - 0.65, 1.43, 2.32, 0xada999, 0.);
        b.block(Mat::STEEL, x, h - 0.06, z, w - 0.96, 0.19, 1.33, 0x4f5755, 0.);
    }
    let start = section[0];
    b.block(Mat::CEMENT, (west(start) + east(start)) * 0.5, y(start) - 0.37, start, 11.74, 2.37, 0.7, 0xa49f94, 0.);
    for where_ in [5148.04, 5235.5] {
        let w = east(where_) - west(where_);
        b.block(Mat::CEMENT, west(where_) + w * 0.5, y(where_) + 0.38, where_, w, 0.82, 0.46, 0xb5ada2, 0.);
        for i in js::range(0., 14.) {
            b.block(
                Mat::PAINT,
                west(where_) + (i + 0.5) * w / 14.,
                y(where_) + 0.6,
                where_,
                w / 14.,
                0.32,
                0.48,
                if i % 2. != 0. { 0x3e3d35 } else { 0xeeb841 },
                0.,
            );
        }
    }
    // The private crossing feeds a pair of parking aisles to the south
    // (622707265 / 1571979559), omitted by the public street export.
    let h = b.frame(d).y - 0.59;
    for [x, z, u, v] in [
        [469., 5202., 469., 5228.],
        [469., 5227., 498., 5227.],
        [498., 5227., 524., 5217.],
        [524., 5217., 618., 5217.],
        [469., 5207., 618., 5206.],
        [618., 5206., 618., 5217.],
        [618., 5212., 659., 5212.],
    ] {
        let l = js::hypot(&[u - x, v - z]);
        let dx = (u - x) / l;
        let dz = (v - z) / l;
        let pos = |a: f64, t: f64, q: f64| Vector3::new(a + q * dz, h + (a - 469.) * 0.00188, t - q * dx);
        b.quad(Mat::BASE, pos(x, z, -2.82), pos(u, v, -2.82), pos(u, v, 2.82), pos(x, z, 2.82), 0x5e5f5b, 3.1);
    }
}

pub fn seobinggo_road_cut(nodes: &mut TerrainNodes) {
    for Approach { x, z, y, length, dx, dz } in *APPROACHES {
        for i in 33..=43 {
            for j in 156..=167 {
                let u = i as f64 * 32. - x;
                let v = j as f64 * 32. - z;
                let t = u * dx + v * dz;
                let offset = v * dx - u * dz;
                let range = js::pow(offset, 2.) + js::pow(js::max_of([-t, t - length, 0.]), 2.);
                if range >= js::pow(62., 2.) || nodes.get(&(i, j)).is_some_and(|n| range >= n.range) {
                    continue;
                }
                // Both local axes point into the tunnel. Reverse one transverse
                // coordinate so the signed distances agree on the ridge between
                // them. Otherwise interpolation cuts a third slit through the yard.
                nodes.insert(
                    (i, j),
                    TunnelNode {
                        range,
                        x: if x < 1200. { offset } else { -offset },
                        y: y - 3.,
                        inside: js::min(t - 3., length + 13. - t) / 12.,
                    },
                );
            }
        }
    }
}

pub fn seobinggo_underpass(b: &Batch, a: f64, z: f64) {
    let c = &b.course;
    let Some(st) = c.stations.iter().find(|p| p.stop.code == "K112") else { return };
    let anchor = st.d + 365. * c.dir;
    if anchor < a || anchor >= z {
        return;
    }
    for Approach { x, z, y, length, dx, dz } in *APPROACHES {
        let yaw = js::atan2(dx, dz);
        let height = |t: f64| y - (y - 14.25) * smoothstep(3., length, t);
        let point = |t: f64, q: f64, h: f64| Vector3::new(x + dx * t - dz * q, h, z + dz * t + dx * q);
        let block = |key: Mat, t: f64, q: f64, h: f64, w: f64, u: f64, l: f64, col: u32| {
            let p = point(t, q, h);
            b.block(key, p.x, h, p.z, w, u, l, col, yaw);
        };
        let cap = |t: f64| y + 0.18 + (19.89 - y - 0.18) * smoothstep(0., length, t);
        for i in js::range(0., 27.) {
            let l = length * i / 27.;
            let r = length * (i + 1.) / 27.;
            let start = height(l);
            let end = height(r);
            let top = cap((l + r) / 2.);
            let lane = |q: f64, w: f64, h: f64, color: u32| {
                b.quad(
                    Mat::BASE,
                    point(l, q, start + h),
                    point(r, q, end + h),
                    point(r, q + w, end + h),
                    point(l, q + w, start + h),
                    color,
                    2.1,
                )
            };
            lane(-5.13, 10.26, 0., 0x454546);
            block(Mat::CEMENT, (l + r) / 2., 0., js::min(start, end) - 0.66, 10.74, 1.26, r - l + 0.09, 0x77736b);
            lane(-0.07, 0.14, 0.016, 0xedc536);
            for s in [-1., 1.] {
                let q = s * 5.11;
                lane(s * 4.26, 0.12, 0.024, 0xd8d4c4);
                b.quad(Mat::CEMENT, point(l, q, start - 0.45), point(l, q, top), point(r, q, top), point(r, q, end - 0.45), 0x99958d, 2.71);
                block(Mat::CEMENT, (l + r) / 2., s * 5.99, (top + start - 1.49) / 2., 1.91, top - start + 1.49, r - l + 0.02, 0x9d9991);
                block(Mat::PAINT, (l + r) / 2., s * 5.16, top + 0.21, 0.32, 0.32, r - l + 0.03, 0xe7e0d1);
                block(Mat::STEEL, l, s * 5.14, top + 0.65, 0.065, 0.88, 0.065, 0x767879);
                block(Mat::STEEL, (l + r) / 2., s * 5.14, top + 1.04, 0.068, 0.077, r - l + 0.03, 0x7c8080);
            }
        }
        if x > 1200. {
            // The two one-way approaches turn back at a common cul-de-sac
            // below the apartment grounds. Leave the throat free of kerbs.
            block(Mat::BASE, -0.92, 0., y - 0.15, 10.45, 0.31, 2.23, 0x454546);
            for q in [-4.7, -3.1, -1.5, 0., 1.5, 3.1, 4.7] {
                block(Mat::PAINT, -2.12, q, y + 0.28, 0.14, 0.81, 0.15, 0xb68c21);
                block(Mat::PAINT, -2.12, q, y + 0.46, 0.15, 0.15, 0.16, 0xe4e1d6);
            }
        }
        block(Mat::BASE, length + 7., 0., 14.17, 11., 0.16, 14.2, 0x383b39);
        block(Mat::CEMENT, length + 7., 0., 19.12, 14.82, 0.96, 14.8, 0x9c978d);
        block(Mat::RUBBER, length + 13., 0., 16.65, 11.6, 5.56, 0.7, 0x111211);
        for s in [-1., 1.] {
            block(Mat::CEMENT, length + 7., s * 5.84, 16.78, 1.67, 5.82, 15.27, 0x9c978d);
            for d in [2., 6., 10.] {
                block(Mat::LAMP, length + d, s * 3.37, 18.63, 0.12, 0.11, 2.17, 0xe4dcc2);
            }
        }
    }
}

#[cfg(test)]
mod banpo_tests {
    use super::*;

    fn pieces(id: f64) -> Vec<Road> {
        let mut roads = RoadNetwork::default();
        for link in LINKS.iter().filter(|l| l.id == id) {
            add_link(&mut roads, link);
        }
        let mut rows: Vec<Road> = roads.cells().flat_map(|cell| roads.cell(cell)).map(|id| roads[id].clone()).collect();
        rows.sort_by(|a, b| a.chain.total_cmp(&b.chain));
        rows
    }
    /// The ramps come down on earth without a step and cross the railway on piers.
    #[test]
    fn the_banpo_ramps_come_down_between_walls() {
        for (id, fills) in [(183272556., 2), (183272645., 1)] {
            let rows = pieces(id);
            assert!(!rows.is_empty());
            let kinds: Vec<Bearing> = rows.iter().filter_map(banpo_ramp).collect();
            let runs = kinds.iter().enumerate().filter(|(i, k)| **k == Bearing::Fill && (*i == 0 || kinds[i - 1] != Bearing::Fill)).count();
            assert_eq!(runs, fills, "{id}: {kinds:?}");
            for pair in rows.windows(2) {
                assert!(js::abs(pair[0].lift[1] - pair[1].lift[0]) < 0.01, "{id}: a step at {}", pair[1].x);
            }
            for r in &rows {
                assert!(js::abs(r.lift[1] - r.lift[0]) < 0.6 * r.length(), "{id}: too steep at {}", r.x);
                if (1950. ..=2150.).contains(&r.x) {
                    assert!(banpo_ramp(r) == Some(Bearing::Piers) && r.lift == [38.; 2]);
                }
            }
        }
    }
}
