//! src/scene/guro-junction.ts
use crate::course::{Course, elevation};
use crate::geom::{v3, BoxGeometry, Geometry, Matrix4, Vector3};
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::material::{Mat, WEB_LOOK};
use crate::scene::ballast::ballast;
use crate::scene::ballast::beside::{self, Edge};
use crate::scene::catenary::{supports_on, suspension};
use crate::scene::geometry::{BESIDE, Batch, PI, random};
use crate::scene::guil::{self, DECK, MAST, RAILING};
use crate::scene::guro_links::{LAP, TIE, axes, exposed, guro_links, lead_level, link_nodes, switch_gear};
use crate::scene::guro_yard::{guro_layout, guro_mapped_yard, guro_player, guro_station, GURO_OFFSETS};
use crate::scene::off_tracks::ROOM;
use crate::scene::other_lines::settle;
use crate::scene::season::turf;
use crate::scene::turnout::rail_centre;
use crate::scene::verge::grass_tuft;
use crate::scene::way::{gap_at, rails};
use crate::seoul::map::l1::{fast, fast_levels, trunk_of};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

// Metres SW along the Guro platforms and metres to the right, sampled
// from OSM in platform order. Lengths are measured along each road.
// Roads 0 to 3, 5, 7, 9 and 10 are to the centimetre, as the trains run on
// them (seoul.json). The others are to the metre.
// 311725639/666: the two Gyeongbu flyovers over 315014331/311725625.
// 314992663: only the Incheon-bound local climbs a second time at Guil.
// 311725637, 311747037, 311747022, 311725619, 311725692, 311747036,
// 589960561, 772081521: bypasses, express roads, depot and main lines.
// Heights and pier positions are estimates. See railroad.tistory.com/11021484.
// Gyeongbu approach footage: https://www.youtube.com/watch?v=S9hQu2RW5nw&t=1970s
const KNOTS: [f64; 16] = [145., 245., 315., 365., 410., 450., 490., 530., 575., 625., 675., 740., 810., 900., 1000., 1100.];
const ATLAS: [&[[f64; 2]]; 12] = [
    &[
        [145.00, 15.39],
        [244.92, 19.40],
        [314.89, 21.32],
        [364.88, 22.50],
        [409.73, 19.68],
        [449.13, 13.03],
        [487.32, 1.35],
        [523.78, -15.02],
        [560.99, -40.19],
        [597.89, -73.79],
        [629.63, -112.36],
        [666.29, -166.03],
        [705.31, -224.15],
        [754.61, -299.43],
        [814.98, -378.97],
        [882.87, -452.34],
    ],
    &[
        [145.00, 11.01],
        [245.00, 11.58],
        [314.97, 13.40],
        [364.94, 15.03],
        [409.88, 17.11],
        [449.50, 22.50],
        [488.75, 30.20],
        [527.52, 39.99],
        [570.79, 52.25],
        [618.09, 68.46],
        [665.39, 84.68],
        [726.88, 105.75],
        [793.12, 128.38],
        [878.29, 157.48],
        [973.02, 189.51],
        [1068.10, 220.49],
    ],
    &[
        [145.00, 0.43],
        [244.93, 4.04],
        [314.91, 5.87],
        [364.90, 7.07],
        [409.85, 5.89],
        [449.24, -0.50],
        [487.33, -12.55],
        [523.76, -28.99],
        [561.98, -52.65],
        [598.66, -86.49],
        [630.37, -125.06],
        [665.88, -179.46],
        [702.74, -238.97],
        [749.54, -315.84],
        [805.27, -398.83],
        [871.66, -473.45],
    ],
    &[
        [145.00, -4.09],
        [244.99, -2.95],
        [314.99, -2.16],
        [364.95, -0.70],
        [409.83, 2.46],
        [449.39, 8.36],
        [488.03, 18.68],
        [526.30, 30.28],
        [569.18, 43.94],
        [616.56, 59.89],
        [663.74, 76.47],
        [725.08, 97.96],
        [791.44, 120.23],
        [876.76, 148.87],
        [971.57, 180.69],
        [1067.04, 210.34],
    ],
    &[
        [145.00, -16.00],
        [245.00, -13.00],
        [315.00, -12.00],
        [365.00, -11.00],
        [410.00, -13.00],
        [449.00, -20.00],
        [488.00, -31.00],
        [524.00, -48.00],
        [562.00, -72.00],
        [599.00, -105.00],
        [631.00, -144.00],
        [670.00, -196.00],
        [712.00, -251.00],
        [765.00, -324.00],
        [828.00, -402.00],
        [898.00, -473.00],
    ],
    &[
        [145.00, -19.68],
        [244.98, -21.91],
        [314.97, -22.21],
        [364.97, -22.26],
        [409.95, -20.77],
        [449.76, -17.20],
        [489.18, -10.50],
        [527.75, -0.12],
        [570.28, 14.55],
        [616.29, 34.00],
        [661.65, 55.05],
        [720.61, 82.42],
        [785.37, 108.98],
        [869.96, 139.64],
        [964.30, 172.83],
        [1058.91, 205.18],
    ],
    &[
        [145.00, -31.00],
        [245.00, -30.00],
        [314.00, -36.00],
        [364.00, -40.00],
        [409.00, -42.00],
        [449.00, -44.00],
        [489.00, -46.00],
        [528.00, -51.00],
        [572.00, -64.00],
        [618.00, -83.00],
        [659.00, -110.00],
        [708.00, -154.00],
    ],
    &[
        [145.00, -34.41],
        [244.97, -36.16],
        [314.96, -35.84],
        [364.96, -35.55],
        [409.94, -34.17],
        [449.55, -29.05],
        [488.43, -19.82],
        [526.57, -7.86],
        [568.48, 8.46],
        [614.26, 28.56],
        [659.69, 49.44],
        [718.76, 76.57],
        [783.44, 103.32],
        [868.03, 133.98],
        [962.45, 166.93],
        [1057.08, 199.23],
    ],
    &[
        [145.00, -46.00],
        [245.00, -49.00],
        [315.00, -54.00],
        [364.00, -59.00],
        [409.00, -63.00],
        [449.00, -69.00],
        [487.00, -78.00],
        [525.00, -92.00],
        [565.00, -114.00],
        [605.00, -143.00],
        [641.00, -178.00],
        [679.00, -230.00],
        [714.00, -291.00],
        [763.00, -366.00],
        [829.00, -441.00],
        [900.00, -511.00],
    ],
    &[
        [145.00, -50.77],
        [244.67, -57.17],
        [313.36, -70.49],
        [361.61, -83.55],
        [404.25, -97.89],
        [441.69, -111.90],
        [477.80, -129.10],
        [513.17, -147.76],
        [552.44, -169.70],
        [594.64, -196.51],
        [634.04, -227.30],
        [683.66, -269.18],
        [734.15, -317.66],
        [798.01, -381.08],
        [868.99, -451.51],
        [939.98, -521.95],
    ],
    &[
        [145.00, -55.34],
        [244.57, -62.23],
        [313.37, -74.80],
        [361.72, -87.51],
        [404.36, -101.80],
        [441.75, -115.94],
        [477.99, -132.87],
        [513.13, -151.94],
        [552.11, -174.40],
        [594.13, -201.47],
        [633.42, -232.39],
        [683.07, -274.28],
        [733.01, -323.27],
        [796.06, -387.48],
        [867.84, -457.11],
        [939.60, -526.74],
    ],
    &[
        [145.00, -46.00],
        [245.00, -40.00],
        [315.00, -44.00],
        [365.00, -45.00],
        [410.00, -47.00],
        [450.00, -48.00],
        [489.00, -51.00],
        [529.00, -56.00],
        [572.00, -69.00],
        [618.00, -88.00],
        [659.00, -116.00],
        [708.00, -159.00],
    ],
];
// The south leg of the Guro triangle (311725616 / 187632629).
const TRIANGLE: [[f64; 2]; 20] = [
    [927., 154.],
    [872., 131.],
    [844., 118.],
    [817., 104.],
    [788., 85.],
    [764., 64.],
    [746., 44.],
    [729., 21.],
    [711., -12.],
    [702., -37.],
    [693., -72.],
    [689., -105.],
    [692., -143.],
    [698., -176.],
    [713., -217.],
    [733., -252.],
    [783., -329.],
    [816., -370.],
    [837., -395.],
    [898., -473.],
];
/// `roads`에서 삼각선의 번호.
const LEG_ID: f64 = ATLAS.len() as f64;
/// 삼각선이 상행 옆을 나란히 달리다 구로 1400 m에서 붙기까지의 지도 마디. 세계 좌표이고 첫 마디는 `TRIANGLE`의 끝에서 둘째와
/// 같은 곳이다(OSM 187632629의 끝, 311747045, 890924390). `TRIANGLE`의 마지막 줄은 옛 모형처럼 1100 m에서 붙일 때만 쓴다.
const LEG: [Pair; 5] = [[-8720.9, 7827.4], [-8711.4, 7963.8], [-8704.7, 8083.6], [-8699., 8150.2], [-8691.1, 8205.8]];
/// 삼각선에서 갈라지는 유치선(OSM 311747053)의 첫 칸들.
const STABLING: [Pair; 3] = [[-8699., 8150.2], [-8699.1, 8181.1], [-8700.8, 8237.9]];
/// 삼각선의 고가가 끝나는 곳(OSM 187632629의 끝)을 상행의 거리로 적은 것.
const LANDING: f64 = 1277.;
/// 삼각선이 급행에서 갈라지는 첫 두 칸(OSM 311725616)의 마디. `ATLAS`와 같은 좌표다. 첫 마디는 급행(311725619)의 마디이기도 하다.
const START: [Pair; 3] = [[926.86, 154.48], [871.84, 130.61], [844.39, 117.88]];
/// 고가가 시작하는 곳(OSM 187632629의 첫 마디)을 `LANDING`처럼 적은 것. 그 앞의 두 칸에는 지도에 다리 표시가 없다. 그 마디는
/// 405.5 m와 409.8 m 사이에 있다. 399로 두었을 때 상판이 두 칸 더 놓인 것과 칸의 길이(4.32 m, 4.38 m)로 셈한 범위이고, 이 값은
/// 그 안의 어디라도 앞뒤 칸의 가운데 사이에 든다. 시험 `the_triangle_has_a_deck_all_the_way`가 칸마다 본다.
const LIFT: f64 = 407.66;
type Pair = [f64; 2];
const DEPOT_END: f64 = 740.;
/// Where the two depot roads run into the mapped tracks of the yard:
/// OSM 311725619 and 311725692 in world coordinates.
const DEPOT: [(f64, Pair); 2] = [(6., [-8815.2, 7573.2]), (11., [-8811.5, 7572.8])];
/// Middles of the near half of the scissors between the two, whose far half
/// is mapped yard as well.
const DEPOT_SCISSORS: [Pair; 2] = [[-8814.55, 7567.15], [-8812.5, 7567.1]];
/// 모형의 두 선로 위에 놓이는 지도의 마디: 두 이음(`DEPOT`)과, 그 앞에서 갈라지는 X자 건넘선의 두 끝과 가운데.
const DEPOT_NODES: [Pair; 5] = [DEPOT[0].1, DEPOT[1].1, [-8815.8, 7559.8], [-8811.7, 7559.7], [-8813.3, 7574.5]];
/// 이 마디에서 모형의 레일 높이. 두 선로는 440 m부터 기지까지 한 높이로 평평하다. 지도의 측선이 이 높이에서 이어받는다.
pub fn depot_rail(c: &Course, x: f64, z: f64) -> Option<f64> {
    // 삼각선에서 갈라지는 유치선과 그 곁가지(OSM 311747053, 311747041)는 땅에 내려온 삼각선, 상행과 한 높이다. 경부 본선의 높이를
    // 받으면 1 m쯤 낮아 삼각선의 자갈에 묻힌다. 경인선의 장면에서는 멀어서 땅을 따르게 둔다.
    let stabled = || near_path(&STABLING, x, z, 0.2) || near_path(&[STABLING[1], [-8695.7, 8225.8]], x, z, 0.2);
    if !WEB_LOOK && &*c.line.code != "K1" && stabled() && guro_station(c).is_some() && forked(c) {
        return run_level(0., LANDING);
    }
    let on = !WEB_LOOK && DEPOT_NODES.iter().any(|p| js::hypot(&[p[0] - x, p[1] - z]) < 0.05);
    (on && guro_station(c).is_some()).then(|| grade(6., DEPOT_END))
}
// The two upper roads run on as twin viaducts towards Gasan Digital Complex
// (OSM 311725666, 311747037), join (625513373, 311725641) and come down to the
// other tracks on 773670504. Cab window footage 1,016-1,177 m after Gasan
// (#54175-#54177) shows the plain concrete side. Heights are estimates.
const BEYOND: [(f64, &[Pair]); 2] = [
    (2., &[
        [871., -473.], [891., -493.], [1129., -728.], [1231., -827.], [1272., -867.], [1381., -971.],
        [1438., -1029.], [1470., -1068.], [1499., -1111.], [1539., -1180.], [1605., -1297.], [1690., -1453.],
    ]),
    (8., &[[900., -511.], [1124., -733.], [1164., -770.], [1231., -827.]]),
];
/// Players on the low roads, who pass beside the viaducts.
fn low_road(id: f64) -> bool {
    id == 0. || id == 4. || id == 9. || id == 10.
}
const DECK_END: f64 = 1950.;
const FALL: [Pair; 8] =
    [[0., 27.3], [300., 26.4], [400., 26.2], [505., 25.4], [800., 22.8], [1000., 21.], [1100., 20.55], [9999., 20.55]];
fn height_at(s: f64) -> f64 {
    let i = (1..FALL.len()).find(|&i| FALL[i][0] >= s).unwrap();
    let ([a, p], [b, q]) = (FALL[i - 1], FALL[i]);
    mix(p, q, (s - a) / (b - a))
}
fn near_path(row: &[Pair], u: f64, q: f64, room: f64) -> bool {
    row.windows(2).any(|w| {
        let [[a, l], [b, r]] = [w[0], w[1]];
        let (dx, dz) = (b - a, r - l);
        let f = js::max(0., js::min(1., ((u - a) * dx + (q - l) * dz) / (dx * dx + dz * dz)));
        js::hypot(&[a + f * dx - u, l + f * dz - q]) < room
    })
}
/// `ATLAS`의 자리를 세계 좌표로. 높이는 0이다.
fn world([u, q]: Pair) -> Vector3 {
    v3(-8460.7 - 0.663 * u - 0.748 * q, 0., 6938.5 + 0.748 * u - 0.663 * q)
}
/// 경부선의 선로들이 저마다의 선형으로 놓이는 한 지도의 장면인가.
fn forked(c: &Course) -> bool {
    trunk_of(c).is_some_and(|t| t.track.fork.is_some())
}
pub fn guro_right_of_way(c: &Course, x: f64, z: f64) -> bool {
    if guro_station(c).is_none() || DEPOT_SCISSORS.iter().any(|p| js::hypot(&[p[0] - x, p[1] - z]) < 0.4) {
        return false;
    }
    if guro_mapped_yard(c, x, z) {
        return true;
    }
    // 삼각선에서 갈라지는 유치선의 첫 칸은 1.1 m 옆이라, 모형이 놓는 칸만 숨게 좁게 본다.
    if (7820. ..8210.).contains(&z) && near_path(&LEG, x, z, 0.6) && forked(c) {
        return true;
    }
    let u = -0.663 * (x + 8460.7) + 0.748 * (z - 6938.5);
    let q = -0.748 * (x + 8460.7) - 0.663 * (z - 6938.5);
    let beside = u > 865. && u < 1700. && q < -465. && low_road(guro_player(c));
    if beside && BEYOND.iter().any(|(_, row)| near_path(row, u, q, 3.1)) {
        return true;
    }
    if u < 143. || u > 1090. || q < -550. || q > 245. {
        return false;
    }
    for p in ATLAS.into_iter().chain([&TRIANGLE[..]]) {
        for i in js::range(1., p.len() as f64) {
            let [a, l] = p[(i - 1.) as usize];
            let [b, r] = p[i as usize];
            let dx = b - a;
            let dz = r - l;
            if js::abs(u - a) > js::abs(dx) + 5. {
                continue;
            }
            let f = js::max(0., js::min(1., ((u - a) * dx + (q - l) * dz) / (dx * dx + dz * dz)));
            if js::hypot(&[a + f * dx - u, l + f * dz - q]) < 5. {
                return true;
            }
        }
    }
    false
}

#[derive(Clone, Copy, Debug)]
pub struct Junction {
    pub start: f64,
    pub a: f64,
    pub b: f64,
    pub player: f64,
}
pub fn guro_bounds(c: &Course) -> Option<Junction> {
    let start = guro_station(c)?;
    let u = start + 145. * c.dir;
    let z = start + 1100. * c.dir;
    Some(Junction { start, a: js::min(u, z), b: js::max(u, z), player: guro_player(c) })
}

const GUIL: [(f64, f64); 4] = [(3., 0.), (1., 9.4), (5., -2.5), (7., -7.5)];
fn guil(id: f64) -> Option<f64> {
    GUIL.iter().find(|g| g.0 == id).map(|g| g.1)
}
// From the low roads the neighbour is the other low road; the upper pair keeps
// its own place beside them.
const MATES: [f64; 11] = [4., 3., 0., 1., 9., 7., 7., 5., 4., 10., 9.];
fn sample(row: &[Pair], t: f64) -> Pair {
    let mut i = 1.;
    while i < row.len() as f64 - 1. && KNOTS[i as usize] < t {
        i += 1.;
    }
    let a = KNOTS[(i - 1.) as usize];
    let z = KNOTS[i as usize];
    let f = (t - a) / (z - a);
    let component = |k: f64| {
        let slope = |j: f64| {
            let l = js::max(j - 1., 0.);
            let r = js::min(row.len() as f64 - 1., j + 1.);
            (row[r as usize][k as usize] - row[l as usize][k as usize]) / (KNOTS[r as usize] - KNOTS[l as usize])
        };
        mix(row[(i - 1.) as usize][k as usize], row[i as usize][k as usize], f * f * (3. - 2. * f))
            + (z - a) * f * (1. - f) * ((1. - f) * slope(i - 1.) - f * slope(i))
    };
    [component(0.), component(1.)]
}

// Only the running road follows the simulation profile. Match its
// neighbours to the same vertical datum at the two section boundaries.
fn grade(i: f64, t: f64) -> f64 {
    let climb = smoothstep(145., 345., t);
    match i {
        0. => {
            return 21.9 + 4.4 * climb - 5.8 * smoothstep(865., 1148., t);
        }
        2. => {
            return 21.9 + 4.4 * climb + 1.7 * (smoothstep(550., 780., t) - smoothstep(835., 1462., t));
        }
        3. => {
            return 21.9 - 4.4 * climb + 8.8 * smoothstep(620., 1000., t);
        }
        4. => {
            return 21.9 + 4.4 * climb - 7.1 * smoothstep(473., 773., t) + 1.3 * smoothstep(818., 1123., t);
        }
        8. => {
            return 21.9 - 1.4 * smoothstep(145., 510., t) + 5.8 * smoothstep(510., 808., t);
        }
        // Level with the low roads beside them: photographs of the main lines
        // show one bed of ballast across.
        9. | 10. => {
            return 21.9 - 4.4 * climb + 3. * smoothstep(970., 1450., t);
        }
        11. => {
            return lead_level(t);
        }
        _ => {
            return 21.9 - 4.4 * climb;
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Axis {
    /// 장면의 열차에서 잰 거리. 어느 토막이 그릴지를 정한다.
    pub t: f64,
    /// 그 선로의 거리. 고가가 끝나는 자리처럼 어느 장면에서나 한곳에 있어야 하는 것은 이것으로 잰다.
    pub own: f64,
    pub p: Vector3,
}
pub struct Road {
    pub id: f64,
    pub nodes: Vec<Axis>,
}
/// The levels of the Gyeongbu roads as the trains on them run
/// (seoul/guro_profile.rs). None for the others.
pub fn run_level(id: f64, t: f64) -> Option<f64> {
    const UP: [[f64; 3]; 5] = [[145., 21.9, 0.], [345., 26.3, 0.], [865., 26.3, 0.], [1148., 20.5, 0.], [1600., 20.5, 0.]];
    const DOWN: [[f64; 3]; 6] = [[145., 21.9, 0.], [345., 26.3, 0.], [550., 26.3, 0.], [780., 28., 0.], [835., 28., 0.], [1462., 26.3, 0.]];
    const MAIN: [[f64; 3]; 4] = [[145., 21.9, 0.], [400., 17.5, 0.], [970., 17.5, 0.], [1450., 20.5, 0.]];
    let profile: &[[f64; 3]] = match id {
        0. => &UP,
        2. => &DOWN,
        9. | 10. => &MAIN,
        _ => return None,
    };
    Some(elevation(profile, t))
}
/// Where a road lies for every train of the shared map. The Gyeongin roads
/// are those of the trunk (seoul/map/l1.rs), the others lie where OSM has them
/// and leave the yard as the trains on them do.
fn on_shared_map(c: &Course, id: f64, t: f64) -> Option<Vector3> {
    let trunk = trunk_of(c)?;
    let d = guro_station(trunk)? + t;
    let p = trunk.frame(d);
    let y = run_level(id, t).unwrap_or_else(|| grade(id, t));
    let beside = |x: f64, y: f64| {
        let q = trunk.place(d, x * trunk.layout_sign(d), 0.);
        v3(q.x, y, q.z)
    };
    match id {
        3. => return Some(v3(p.x, p.y, p.z)),
        1. => return Some(beside(gap_at(trunk, d), p.y + trunk.beside(d))),
        5. | 7. => {
            let i = if id == 7. { 0 } else { 1 };
            let level = fast_levels(trunk, d).map_or(p.y, |y| y[i]);
            return Some(beside(fast(trunk, d)[i], level));
        }
        _ => {}
    }
    // 경부선의 네 선로는 거기를 달리는 열차의 선형 그대로다. 표의 매듭 사이는 2 m까지 달랐다.
    if let (0. | 2. | 9. | 10., Some(fork)) = (id, &trunk.track.fork) {
        let road = &fork.courses()[if id > 2. { 1 } else { 0 }];
        let d = guro_station(road)? + t;
        let up = id == 0. || id == 9.;
        let x = if up { gap_at(road, d) * road.layout_sign(d) } else { 0. };
        let (p, rise) = (road.place(d, x, 0.), if up { road.beside(d) } else { 0. });
        return Some(v3(p.x, road.frame(d).y + rise, p.z));
    }
    // So are those of the Gwangmyeong shuttle.
    let shuttle = trunk.track.fork.as_ref().and_then(|fork| fork.courses().get(2));
    if let (4. | 8., Some(road)) = (id, shuttle) {
        let d = guro_station(road)? + t;
        let up = id == 4.;
        let p = road.place(d, if up { gap_at(road, d) * road.layout_sign(d) } else { 0. }, 0.);
        return Some(v3(p.x, road.frame(d).y + if up { road.beside(d) } else { 0. }, p.z));
    }
    let [u, q] = sample(ATLAS[id as usize], t);
    let mapped = v3(-8460.7 - 0.663 * u - 0.748 * q, y, 6938.5 + 0.748 * u - 0.663 * q);
    let row = guro_layout(trunk, guro_station(trunk)? + 145.)?.positions;
    Some(*mapped.clone().lerp(beside(row.get(id as usize).copied().unwrap_or(row[8]), y), 1. - smoothstep(145., 218., t)))
}
/// The roads of the junction in the cross section at `d`: offset and height
/// above the player's rails.
pub fn guro_beside(c: &Course, d: f64) -> Vec<[f64; 2]> {
    guro_roads(c, d).into_iter().map(|(_, q)| q).collect()
}
/// The same with the number of each road in `ATLAS`.
pub fn guro_roads(c: &Course, d: f64) -> Vec<(f64, [f64; 2])> {
    let Some(j) = guro_bounds(c).filter(|j| d > j.a && d < j.b) else { return vec![] };
    let plan = layout(c, &j);
    let mut out = cuts(c, d, plan.roads.iter().filter(|r| r.id != j.player));
    // 신창과 광명셔틀의 상행은 제 길이로 1100 m에서 끝나, 본선 열차의 1100 m에는 80 m쯤 못 미친다. 거기서부터는 이어지는 토막이 그린다.
    let on = cuts(c, d, plan.beyond.iter()).into_iter().map(|(id, q)| (id - 100., q));
    let on: Vec<_> = on.filter(|(id, _)| out.iter().all(|r| r.0 != *id)).collect();
    out.extend(on);
    out
}
/// 갈림이 끝난 뒤 낮은 선로의 장면에 `guro_viaducts`가 잇는 위쪽 선로들.
pub fn guro_beyond(c: &Course, d: f64) -> Vec<[f64; 2]> {
    let Some(j) = guro_bounds(c) else { return vec![] };
    let t = (d - j.start) * c.dir;
    // 선로마다 길이가 달라, 이 단면의 거리가 1100 m가 되기 전에 이미 이어지는 토막에 든 선로가 있다.
    if t < 750. || t >= if c.line.shared { JOINED } else { 2200. } {
        return vec![];
    }
    let plan = layout(c, &j);
    let late = plan.roads.iter().filter(|r| t >= 1100. && t < 1150. && r.id != j.player && plan.beyond.iter().any(|b| b.id == 100. + r.id));
    cuts(c, d, plan.beyond.iter().chain(late)).into_iter().map(|(_, q)| q).collect()
}
/// 고가에서 내려온 뒤 상행 옆을 달리는 삼각선이 이 단면을 지나는 자리. 상행과 같은 높이다.
pub fn landed_leg(c: &Course, d: f64) -> Option<f64> {
    if !c.line.shared || !c.line.code.starts_with("K1") {
        return None;
    }
    let j = guro_bounds(c)?;
    // 열차마다 거리가 조금 달라 넉넉히 거른다.
    if !(1150. ..1550.).contains(&((d - j.start) * c.dir)) {
        return None;
    }
    let plan = layout(c, &j);
    let road = plan.beyond.iter().find(|r| r.id == 100. + LEG_ID)?;
    let nodes = &road.nodes[road.nodes.partition_point(|q| q.own < LANDING)..];
    let ground = Road { id: road.id, nodes: nodes.to_vec() };
    cuts(c, d, std::iter::once(&ground)).first().map(|(_, q)| q[0])
}
fn cuts<'a>(c: &Course, d: f64, roads: impl Iterator<Item = &'a Road>) -> Vec<(f64, [f64; 2])> {
    let p = c.frame(d);
    let cut = |road: &Road| {
        let along = |q: Vector3| (q.x - p.x) * p.dx + (q.z - p.z) * p.dz;
        let across = |q: Vector3| p.flat((q.z - p.z) * p.dx - (q.x - p.x) * p.dz) * c.layout_sign(d);
        let cuts = road.nodes.windows(2).filter_map(|w| {
            let (u, v) = (along(w[0].p), along(w[1].p));
            let at = |f: f64| [mix(across(w[0].p), across(w[1].p), f), mix(w[0].p.y, w[1].p.y, f) - p.y];
            (u * v <= 0. && u != v).then(|| at(u / (u - v))).filter(|q| js::abs(q[0]) < 60.)
        });
        cuts.min_by(|a, b| js::abs(a[0]).total_cmp(&js::abs(b[0])))
    };
    roads.filter_map(|r| Some((r.id, cut(r)?))).collect()
}
/// 갈림의 끝에서 이어지는 위쪽 선로가 옆 노선의 하행에 들어가는 곳(seoul/map/l1.rs의 SHUTTLE_DOWN).
const JOINED: f64 = 1628.;
/// 네 위쪽 선로를 이 열차의 거리로 고쳐 적기 시작하는 곳. 두 거리는 여기서도 수십 m 다르지만, 장면이 줄기로 넘어가는
/// 단면보다 한참 앞이라 앞뒤가 모두 그려진다.
const RETOLD: f64 = 860.;
/// `c`의 장면을 구로 남쪽에서 이어받는 경부선 줄기와, 거기서의 거리에서 이 선형의 기준 거리를 뺀 값.
fn heir(c: &Course) -> Option<(&Arc<Course>, f64)> {
    let down = c.track.lane.as_ref().map_or(c, |lane| &*lane.course);
    down.track.trunks.iter().find(|on| on.course.line.code == "K1S").map(|on| (&on.course, on.at(0.)))
}
/// 이 점이 갈림의 거리로 어디인가. 장면이 줄기로 넘어가는 단면은 줄기의 것이라, 줄기가 있으면 거기서 잰다.
fn abreast(c: &Course, j: &Junction, near: f64, p: Vector3) -> f64 {
    let d = match heir(c) {
        Some((trunk, shift)) => {
            let guess = guro_station(trunk).map_or(0., |at| at + near);
            let d = settle(trunk, guess, p.x, p.z) - shift;
            c.track.lane.as_ref().map_or(d, |lane| lane.reference(d))
        }
        None => settle(c, j.start + near * c.dir, p.x, p.z),
    };
    (d - j.start) * c.dir
}
/// 갈림을 나가는 선로 `id`. 네 선로는 저마다의 길이로 재어, 같은 1100 m라도 이 열차의 1100 m보다 80 m까지 못 미친다.
/// 거기를 달리는 열차의 선형을 따라 이 열차의 1100 m를 지나서까지 잇고, 마디의 거리는 이 열차의 것으로 적어 이 열차의
/// 단면에서 끊기게 한다. 상행(0, 4)은 1100 m부터 옆 노선의 선로로 놓인다.
fn run_on(c: &Course, j: &Junction, id: f64, position: impl Fn(f64) -> Vector3) -> Vec<Axis> {
    let end = if id == 0. || id == 4. { 1100. } else { JOINED };
    let first = position(RETOLD);
    let mut nodes = vec![Axis { t: abreast(c, j, RETOLD, first), own: RETOLD, p: first }];
    for i in 1..=200 {
        let from = nodes[nodes.len() - 1];
        if end - from.t < 0.05 {
            break;
        }
        let own = RETOLD + f64::from(i) * 5.;
        let p = position(own);
        let t = abreast(c, j, own, p);
        let f = js::min(1., (end - from.t) / (t - from.t));
        nodes.push(Axis { t: mix(from.t, t, f), own: mix(from.own, own, f), p: *from.p.clone().lerp(p, f) });
    }
    nodes
}
pub struct Plan {
    pub roads: Vec<Road>,
    /// The upper roads past the end of the fork.
    pub beyond: Vec<Road>,
    cells: HashMap<i64, Vec<(f64, Vector3)>>,
    /// 삼각선 옆에서 줄기와 땅이 그리는 두 선로: 1100 m 뒤의 상행과 유치선. 2 m마다의 점이다.
    joined: [Vec<Vector3>; 2],
    /// 삼각선이 갈라져 나온 급행의 레일. 2 m마다의 점이고, 한 지도의 장면에만 있다.
    express: Vec<Vector3>,
}
/// `points`를 지나는 매끄러운 선을 5 m가 넘지 않게 나눈 마디들. 점 사이가 고르지 않으므로 점에서의 방향은 앞뒤의 길이로 나누어 잡는다.
fn smooth(points: &[Vector3]) -> Vec<Vector3> {
    let run: Vec<f64> = points.windows(2).map(|w| w[0].distance_to(w[1])).collect();
    let slope: Vec<Vector3> = points.windows(2).zip(&run).map(|(w, h)| *w[1].clone().sub(w[0]).multiply_scalar(1. / h)).collect();
    let way = |i: usize| match i {
        0 => slope[0],
        i if i == slope.len() => slope[i - 1],
        i => *slope[i - 1].clone().lerp(slope[i], run[i - 1] / (run[i - 1] + run[i])),
    };
    let mut out = vec![points[0]];
    for (i, h) in run.iter().enumerate() {
        let n = js::ceil(h / 5.);
        for k in js::range_to(1., n) {
            let (u, v) = (k / n, 1. - k / n);
            let mut p = *points[i].clone().multiply_scalar(v * v * (1. + 2. * u));
            p.add_scaled_vector(points[i + 1], u * u * (3. - 2. * u));
            p.add_scaled_vector(way(i), h * u * v * v).add_scaled_vector(way(i + 1), -h * u * u * v);
            out.push(p);
        }
    }
    out
}
/// 삼각선이 급행을 떠나는 분기기의 첨단(급행의 거리)과 호의 길이. 갈라지는 마디와 각(4.3도)은 지도의 것이고, 지도의 꺾인 곳을
/// 가운데에 둔 호의 반지름(416 m쯤)은 `guro_links`의 식으로 얻은 추정이다.
fn leg_toe(c: &Course) -> Option<[f64; 2]> {
    let trunk = trunk_of(c)?;
    let start = guro_station(trunk)?;
    let time = |p: Vector3| settle(trunk, start + 900., p.x, p.z) - start;
    let [node, next] = [START[0], START[1]].map(world);
    let (from, to) = (time(node), time(next));
    let aside = |p: Vector3, t: f64| on_shared_map(c, 7., t).map(|by| [p.x - by.x, p.z - by.z]);
    let ([a, b], [u, v]) = (aside(node, from)?, aside(next, to)?);
    // 지도의 첫 마디는 급행의 가운데에서 8 cm쯤 벗어나 있다. 곧은 선이 급행의 가운데를 지나는 자리를 꺾인 곳으로 본다.
    let wide = js::hypot(&[u, v]);
    let near = (a * u + b * v) / wide;
    let slope = (wide - near) / (from - to);
    let arc = 2.3 / slope;
    Some([from + near / slope + arc / 2., arc])
}
/// 한 지도의 삼각선 전체. 급행에서 갈라져 상행에 붙는다. `first`는 `TRIANGLE`의 첫 마디가 놓일 급행의 자리다. `t`는 갈라진
/// 곳에서 잰 길이이고, `own`은 붙는 곳에서 상행의 거리와 같아지게 거꾸로 잰 거리다. 자리는 지도의 것이고 높이는 추정이다. 지도에는
/// 고가의 두 끝만 있어, 크로싱 앞까지 급행과 같은 높이로 가다가 기지선을 건널 만큼 445 m까지 올라가고,
/// 고가의 끝에서 상행과 같은 높이가 되게 357 m에 내려온다. 가장 급한 곳이 25‰ 안이다.
fn leg(c: &Course, first: Vector3) -> Option<Vec<Axis>> {
    /// 상행에 붙는 분기기의 반지름. 추정이다.
    const RADIUS: f64 = 250.;
    const TOP: f64 = 26.3;
    let main = trunk_of(c)?.track.fork.as_ref()?.courses().first()?;
    let start = guro_station(main)?;
    let up = |t: f64| on_shared_map(c, 0., t);
    let time = |[x, z]: Pair| settle(main, start + 1350., x, z) - start;
    // 지도는 곧은 선으로 붙는다. 같은 각으로 상행을 떠나는 호로 바꾼다.
    let (side, end) = (time(LEG[3]), time(LEG[4]));
    let by = up(side)?;
    let arc = RADIUS * js::hypot(&[by.x - LEG[3][0], by.z - LEG[3][1]]) / (end - side);
    let toe = end + arc / 2.;
    let mut begin = *first.clone().sub(world(TRIANGLE[0]));
    begin.y = 0.;
    let n = TRIANGLE.len() - 2;
    let express = |t: f64| on_shared_map(c, 7., t);
    let [tip, bend] = leg_toe(c)?;
    let low = express(tip)?.y;
    let next = world(START[1]);
    let mut points: Vec<Vector3> = vec![];
    // 급행에 접하는 호로 떠나 지도의 둘째 칸으로 간다.
    for k in js::range_to(0., 5.) {
        let off = bend * k / 5.;
        let mut p = express(tip - off)?;
        let right = axes(|t| express(t).unwrap_or(p), tip - off).1;
        let s = js::sign((next.x - p.x) * right.x + (next.z - p.z) * right.z);
        // 반지름은 2.3 / 각의 제곱이고 호는 2.3 / 각이다.
        p.add_scaled_vector(right, s * off * off * 2.3 / (2. * bend * bend));
        p.y = 0.;
        points.push(p);
    }
    points.extend([next, world(START[2])]);
    points.extend((START.len()..n).map(|i| *world(TRIANGLE[i]).add_scaled_vector(begin, 1. - i as f64 / n as f64)));
    points.extend(LEG[..4].iter().map(|[x, z]| v3(*x, 0., *z)));
    for k in js::range_to(0., 5.) {
        let off = arc * (1. - k / 5.);
        let mut p = up(toe - off)?;
        let right = axes(|t| up(t).unwrap_or(p), toe - off).1;
        let s = js::sign((LEG[3][0] - p.x) * right.x + (LEG[3][1] - p.z) * right.z);
        p.add_scaled_vector(right, s * off * off / (2. * RADIUS));
        p.y = 0.;
        points.push(p);
    }
    let mut nodes: Vec<Axis> = vec![];
    let mut run = 0.;
    for p in smooth(&points) {
        run += nodes.last().map_or(0., |q| q.p.distance_to(p));
        nodes.push(Axis { t: run, own: 0., p });
    }
    let down = LANDING - toe + run;
    let profile = [[0., low, 0.], [28., low, 0.], [445., TOP, 0.], [down - 357., TOP, 0.], [down, up(LANDING)?.y, 0.]];
    for q in &mut nodes {
        q.own = toe - run + q.t;
        q.p.y = if q.t < down { elevation(&profile, q.t) } else { up(q.own)?.y };
    }
    Some(nodes)
}
fn build(c: &Course, j: &Junction) -> Plan {
    let Junction { player, start, .. } = *j;
    fn position(c: &Course, player: f64, start: f64, id: f64, t: f64) -> Vector3 {
        let dir = c.dir;
        let p = c.frame(start + t * dir);
        if id == player {
            return v3(p.x, p.y, p.z);
        }
        let [u, q] = sample(ATLAS[id as usize], t);
        let [a, r] = sample(ATLAS[player as usize], t);
        let mut delta = v3(-0.663 * (u - a) - 0.748 * (q - r), grade(id, t) - p.y, 0.748 * (u - a) - 0.663 * (q - r));
        let normal = |x: f64, h: f64| v3(-p.dz * x * dir, h - p.y, p.dx * x * dir);
        if let Some(mut place) = on_shared_map(c, id, t) {
            // The other road of the pair runs on beside the player's own.
            if id == MATES[player as usize] && id != 3. && id != 1. && !forked(c) {
                let at = start + t * dir;
                let mate = c.place(at, gap_at(c, at) * c.layout_sign(at), 0.);
                place.lerp(v3(mate.x, place.y, mate.z), smoothstep(890., 1100., t));
            }
            // 기지로 가는 두 선로의 끝은 지도의 측선이 시작하는 마디에 맞춘다. 표대로 두면 6번이 3 m 못 미쳐 레일이 끊긴다.
            if !WEB_LOOK
                && let Some((_, [x, z])) = DEPOT.iter().find(|d| d.0 == id)
                && let Some(end) = on_shared_map(c, id, DEPOT_END)
            {
                let share = smoothstep(560., DEPOT_END, t);
                place.x += (x - end.x) * share;
                place.z += (z - end.z) * share;
            }
            return place;
        }
        let entry = GURO_OFFSETS.get(id as usize).copied().unwrap_or(GURO_OFFSETS[8]) - GURO_OFFSETS[player as usize];
        delta.lerp(normal(entry, p.y), 1. - smoothstep(145., 218., t));
        if let (Some(local), Some(reference)) = (guil(id), guil(player)) {
            delta.lerp(normal(local - reference, if id == 3. { 26.3 } else { 17.5 }), smoothstep(913., 1100., t));
        } else if id == MATES[player as usize] {
            delta.lerp(normal(dir * 4.3, p.y), smoothstep(890., 1100., t));
        }
        let mut point = *delta.add(v3(p.x, p.y, p.z));
        // The player's road gives way to the map at the entrance of the yard.
        if let Some((_, [x, z])) = DEPOT.iter().find(|d| d.0 == id) {
            let [e, r] = sample(ATLAS[id as usize], DEPOT_END);
            let mapped = v3(x - 0.663 * (u - e) - 0.748 * (q - r), point.y, z + 0.748 * (u - e) - 0.663 * (q - r));
            point.lerp(mapped, smoothstep(560., DEPOT_END, t));
        }
        // One set of rails until the depot lead splits from platform 9.
        if id == 11. && t < 215. {
            return *point.lerp(position(c, player, start, 8., t), 1. - smoothstep(150., 215., t));
        }
        point
    }
    let position = |id: f64, t: f64| position(c, player, start, id, t);
    let mut roads: Vec<Road> = js::range(0., ATLAS.len() as f64)
        .map(|id| {
            let mut nodes = vec![];
            let end = if id == 6. || id == 11. { DEPOT_END } else { 1100. };
            for t in js::through(if id == 11. { 150. } else { 145. }, end, 5.) {
                nodes.push(Axis { t, own: t, p: position(id, t) });
            }
            Road { id, nodes }
        })
        .collect();
    // The triangle leaves the down express and climbs over the two depot
    // leads. Tie both ends to the rendered rails, not just the OSM datum.
    let first = position(7., 960.);
    let last = position(0., 1100.);
    let begin = *first.clone().sub(world(TRIANGLE[0]));
    let end = *last.clone().sub(world(TRIANGLE[TRIANGLE.len() - 1]));
    let controls: Vec<Axis> = TRIANGLE
        .iter()
        .zip(js::range(0., f64::INFINITY))
        .map(|(&pair, i)| {
            let f = i / (TRIANGLE.len() as f64 - 1.);
            let mut p = *world(pair).add(*begin.clone().lerp(end, f));
            p.y = mix(first.y, 26.3, smoothstep(0., 0.6, f)) + (last.y - 26.3) * smoothstep(0.77, 1., f);
            let t = 960. - 300. * js::sin(PI * f) + 140. * f;
            Axis { t, own: t, p }
        })
        .collect();
    let mut nodes = vec![controls[0]];
    for i in js::range(1., controls.len() as f64) {
        let u = controls[(i - 1.) as usize];
        let z = controls[i as usize];
        let n = js::ceil(u.p.distance_to(z.p) / 5.);
        for k in js::range_to(1., n) {
            let t = mix(u.t, z.t, k / n);
            nodes.push(Axis { t, own: t, p: *u.p.clone().lerp(z.p, k / n) });
        }
    }
    // 한 지도에서는 지도처럼 1400 m까지 간다. 상행의 1100 m 옆에서 앞뒤로 나누어, 앞은 갈림의 장면이 모두 그린 뒤 줄기로 넘어가게
    // 1030 m까지의 거리로 적고, 뒤는 `beyond`에 이 열차의 거리로 적는다.
    let whole = leg(c, first).unwrap_or_default();
    let split = whole.iter().position(|q| q.own >= 1100.);
    if let Some(split) = split {
        let front = whole[..=split].iter().map(|q| {
            let f = q.t / whole[split].t;
            let t = 960. - 300. * js::sin(PI * f) + 70. * f;
            Axis { t, ..*q }
        });
        nodes = front.collect();
    }
    roads.push(Road { id: LEG_ID, nodes });
    // Beyond the fork the mapped points take over within sixty metres.
    let carry_on = |&(id, row): &(f64, &[Pair])| {
        let from = *roads[id as usize].nodes.last().unwrap();
        let mut nodes = vec![from];
        let points: Vec<Vector3> = row.iter().map(|&pair| world(pair)).collect();
        let mut off = *from.p.clone().sub(points[0]);
        off.y = 0.;
        let mut s = 0.;
        for pair in points.windows(2) {
            if s >= 1100. {
                break;
            }
            let (u, v) = (pair[0], pair[1]);
            let n = js::ceil(u.distance_to(v) / 5.);
            let step = u.distance_to(v) / n;
            for k in js::range_to(1., n) {
                if s >= 1100. {
                    break;
                }
                s += step;
                let mut p = *u.clone().lerp(v, k / n).add_scaled_vector(off, 1. - smoothstep(0., 60., s));
                p.y = mix(from.p.y, height_at(s), smoothstep(0., 120., s));
                nodes.push(Axis { t: 1100. + s, own: 1100. + s, p });
            }
        }
        Road { id: 100. + id, nodes }
    };
    let mut beyond: Vec<Road> = match low_road(player) {
        false => vec![],
        true if forked(c) => {
            let rest = |id: f64| Road { id: 100. + id, nodes: run_on(c, j, id, |t| position(id, t)) };
            [0., 2., 4., 8.].into_iter().filter(|id| *id != player).map(rest).filter(|r| r.nodes.len() > 1).collect()
        }
        true => BEYOND.iter().map(carry_on).collect(),
    };
    let (mut joined, mut express) = ([vec![], vec![]], vec![]);
    if let Some(split) = split {
        express = js::upto(840., 1000., 2.).filter_map(|t| on_shared_map(c, 7., t)).collect();
        let rest = &whole[split..];
        let ends = [rest[0].own, rest[rest.len() - 1].own];
        // 경인선은 삼각선에서 수백 m 떨어져 잴 단면이 없다. 갈림의 마지막 토막에서 모두 그린다.
        let along = |q: &Axis| match guil(player) {
            Some(_) => mix(1040., 1095., (q.own - ends[0]) / (ends[1] - ends[0])),
            None => abreast(c, j, q.own, q.p),
        };
        beyond.push(Road { id: 100. + LEG_ID, nodes: rest.iter().map(|q| Axis { t: along(q), ..*q }).collect() });
        joined[0] = js::upto(1106., ends[1] + 30., 2.).filter_map(|t| on_shared_map(c, 0., t)).collect();
        // 유치선은 땅이 놓는다. 높이는 옆의 상행과 같다고 본다.
        let level = rest[rest.len() - 1].p.y;
        joined[1] = js::upto(0., 86., 2.).map(|s| stabling(s, level)).collect();
    }
    // A small metric grid keeps piers and catenary posts out of the lower
    // routes, including the diagonal crossings between survey samples.
    let mut cells: HashMap<i64, Vec<(f64, Vector3)>> = HashMap::new();
    for Road { id, nodes } in roads.iter().chain(&beyond) {
        for i in js::range(1., nodes.len() as f64) {
            let a = nodes[(i - 1.) as usize].p;
            let z = nodes[i as usize].p;
            let n = js::ceil(a.distance_to(z) / 1.4);
            for k in js::range_to(0., n) {
                let p = *a.clone().lerp(z, k / n);
                cells.entry(key(p)).or_default().push((*id, p));
            }
        }
    }
    // 삼각선의 기둥과 전주와 비탈이 비켜야 할 선로다. 번호는 어느 선로와도, 건넘선의 점과도 겹치지 않는다.
    for p in joined.iter().flatten() {
        cells.entry(key(*p)).or_default().push((-9999., *p));
    }
    let mut plan = Plan { roads, beyond, cells, joined, express };
    for (n, p) in link_nodes(&plan, c, start).into_iter().enumerate() {
        plan.cells.entry(key(p)).or_default().push((-2. - n as f64, p));
    }
    plan
}
/// 유치선을 갈라진 곳에서 `s` m 간 자리.
fn stabling(s: f64, level: f64) -> Vector3 {
    let [a, m, z] = STABLING.map(|[x, z]| v3(x, level, z));
    let near = a.distance_to(m);
    let (p, q, s) = if s < near { (a, m, s) } else { (m, z, s - near) };
    *p.clone().lerp(q, s / p.distance_to(q))
}
/// `p`에서 `normal` 쪽으로 잰 단면에서 `row`의 선로까지의 거리.
fn across(row: &[Vector3], p: Vector3, normal: Vector3) -> Option<f64> {
    let along = |q: Vector3| (q.x - p.x) * normal.z - (q.z - p.z) * normal.x;
    let aside = |q: Vector3| (q.x - p.x) * normal.x + (q.z - p.z) * normal.z;
    row.windows(2).find_map(|w| {
        let (u, v) = (along(w[0]), along(w[1]));
        let x = (u * v <= 0. && u != v).then(|| mix(aside(w[0]), aside(w[1]), u / (u - v)))?;
        (js::abs(x) < 20.).then_some(x)
    })
}
fn key(p: Vector3) -> i64 {
    (js::floor(p.x / 8.) * 65536. + js::floor(p.z / 8.)) as i64
}
/// The road an entry shares its rails with: platform 7 runs into 8 for a
/// few metres, and the depot lead leaves 9.
fn twin(id: f64) -> Option<usize> {
    match id {
        6. => Some(7),
        11. => Some(8),
        _ => None,
    }
}
/// 마른 흙과 풀. 바탕 그림(stone)이 붉은 갈색이라 푸른 쪽으로 물들여야 영상의 빛깔이 된다.
const DRY: u32 = 0xb0bda1;
impl Plan {
    /// 갈림의 선로 `id`를 여기부터는 `beyond`가 그리는가.
    pub fn retold(&self, id: f64, t: f64) -> bool {
        // 삼각선의 앞뒤는 거리가 아니라 마디로 나뉜다.
        id != LEG_ID && t > RETOLD && self.beyond.iter().any(|r| r.id == 100. + id && r.nodes[0].t < 1000.)
    }
    /// 삼각선의 `u`에서 `v`까지가 갈라져 나온 급행의 자갈에 걸치는가. 토막 안에서도 벌어지므로 0.3 m를 더 본다.
    pub fn on_express(&self, id: f64, u: Vector3, v: Vector3) -> bool {
        let normal = *v3(u.z - v.z, 0., v.x - u.x).normalize();
        id == LEG_ID && across(&self.express, *u.clone().lerp(v, 0.5), normal).is_some_and(|x| js::abs(x) < 2. * beside::HALF + 0.3)
    }
    /// 고가의 `i`번째 토막을 받치는 기둥의 자리. 30 m마다 서고, 밑으로 선로가 지나면 없다.
    fn pier(&self, id: f64, nodes: &[Axis], i: usize) -> Option<Vector3> {
        let (u, own) = (nodes[i - 1].p, (nodes[i - 1].own + nodes[i].own) / 2.);
        (i % 6 == 0 && guro_upper_road(id, own) && self.clear(u, 10., u.y - 1.7, 1.48, -1.)).then_some(u)
    }
    /// `p`에서 `room` 안에 있는 가장 가까운 고가 기둥의 자리와 고가의 높이.
    fn near_pier(&self, p: Vector3, room: f64) -> Option<Vector3> {
        let far = |q: &Vector3| js::hypot(&[p.x - q.x, p.z - q.z]);
        let piers = self.roads.iter().flat_map(|r| (1..r.nodes.len()).filter_map(|i| self.pier(r.id, &r.nodes, i)));
        piers.filter(|q| far(q) < room).min_by(|a, b| far(a).total_cmp(&far(b)))
    }
    /// A road between its nodes, which are five metres apart. Not for the
    /// triangle.
    pub fn at(&self, id: usize, t: f64) -> Vector3 {
        let nodes = &self.roads[id].nodes;
        let u = (t - nodes[0].t) / 5.;
        let i = js::max(0., js::min(nodes.len() as f64 - 2., js::floor(u)));
        let k = i as usize;
        *nodes[k].p.clone().lerp(nodes[k + 1].p, js::max(0., js::min(1., u - i)))
    }
    /// How far the deck of road `id` may reach to the side `s` of `p` before it hangs in the way
    /// of the trains on a road beside it that lies less than their height lower. Looks where the
    /// roads are: the distance `t` of the triangle is not that of the roads beside it.
    fn room(&self, id: f64, p: Vector3, normal: Vector3, s: f64) -> f64 {
        const TRAIN: f64 = 1.7;
        let cell = key(p);
        let near = [-65536, 0, 65536].into_iter().flat_map(|i| (-1..=1).map(move |k| cell + i + k)).filter_map(|i| self.cells.get(&i)).flatten();
        let others = near.filter(|(o, _)| *o != id && js::abs(o - id) != 100.).map(|(_, q)| *q.clone().sub(p));
        let abreast = others.filter(|q| (-6. ..-0.3).contains(&q.y) && js::abs(q.x * normal.z - q.z * normal.x) < 0.8);
        abreast.map(|q| q.dot(normal) * s).filter(|x| *x > 2.4).fold(f64::INFINITY, js::min) - TRAIN
    }
    /// 고가의 한 토막에서 왼쪽과 오른쪽의 난간을 구일의 고가처럼 열차의 자리 밖(`RAILING`)에 둘 수 있는가. 옆 선로의 열차에
    /// 닿거나, 바닥판이 낮은 선로의 위나 높이가 비슷한 옆 고가에 걸리는 쪽은 옛 자리에 남긴다.
    fn wide(&self, id: f64, first: &Axis, last: &Axis, shared: bool) -> [bool; 2] {
        /// 턱의 반너비.
        const KERB: f64 = 0.105;
        /// `clear`가 재는 반지름에 더하는 것.
        const TRAIN: f64 = 1.99;
        /// 두 고가가 모두 넓은 바닥판을 갖는 가장 좁은 간격.
        const TWIN: f64 = 5.6;
        /// 턱은 바닥판 위에 있어, 밑으로 지나는 선로와는 바닥판만 닿을 수 있다. 6 m까지 낮은 선로는 `room`이 바닥판의 끝을 정한다. 그보다
        /// 낮으면 열차에는 닿지 않고 조가선(레일에서 5.69 m 위)만 본다. 바닥판의 밑면은 레일에서 0.9 m 아래라 6.6 m까지다. `clear`는 6.64 m
        /// 높이까지 본다.
        const UNDER: [f64; 2] = [6.64 - 6., 6.64 - 6.6];
        if WEB_LOOK {
            return [false; 2];
        }
        let (u, v) = (first.p, last.p);
        let normal = *v3(u.z - v.z, 0., v.x - u.x).normalize();
        let at = |f: f64, x: f64| *u.clone().lerp(v, f).add_scaled_vector(normal, x);
        [-1., 1.].map(|s| {
            let clear = |f: f64| self.clear(at(f, s * RAILING), u.y + UNDER[0], u.y + 1.08, KERB + ROOM - TRAIN, id);
            let wires = |f: f64| self.clear(at(f, s * DECK[1]), u.y + UNDER[1], u.y + 1.08, 0.5 - TRAIN, id);
            // 레일의 높이가 1.2 m 아래에서 1.4 m 위까지인 선로만 본다.
            let alone = |f: f64| self.clear(at(f, s * DECK[1]), u.y + 5.4, u.y + 1., TWIN - DECK[1] - TRAIN, id);
            let over = |f: f64| shared && self.room(id, at(f, 0.), normal, s) < DECK[1];
            [0., 0.5, 1.].into_iter().all(|f| clear(f) && wires(f) && alone(f)) && ![-0.2, 0.5, 1.].into_iter().any(over)
        })
    }
    /// 이 열차의 선로가 `d`에서 고가 위인가, 그렇다면 `s` 쪽의 난간이 `RAILING`에 서는가. 그리는 토막과 같은 마디로 잰다.
    fn own_wide(&self, c: &Course, j: &Junction, d: f64, s: f64) -> bool {
        let t = (d - j.start) * c.dir;
        let nodes = &self.roads[j.player as usize].nodes;
        let i = nodes.partition_point(|q| q.t <= t).clamp(1, nodes.len() - 1);
        let (first, last) = (&nodes[i - 1], &nodes[i]);
        // 마디의 오른쪽은 거리 `t`가 느는 쪽을 보고 잰 것이다.
        let k = usize::from(s * c.dir * c.layout_sign(d) > 0.);
        guro_upper_road(j.player, (first.own + last.own) * 0.5) && self.wide(j.player, first, last, c.line.shared)[k]
    }
    /// Pass -1 for `skip` to test every road.
    pub fn clear(&self, p: Vector3, bottom: f64, top: f64, r: f64, skip: f64) -> bool {
        let cell = key(p);
        for i in [-65536, 0, 65536] {
            for k in -1..=1 {
                if let Some(points) = self.cells.get(&(cell + i + k)) {
                    for (id, q) in points {
                        // 갈림 너머로 이어지는 길(100번대)은 같은 선로다.
                        if *id == skip || skip >= 0. && js::abs(*id - skip) == 100. || bottom > q.y + 6.64 || top < q.y - 0.41 {
                            continue;
                        }
                        if js::pow(p.x - q.x, 2.) + js::pow(p.z - q.z, 2.) < js::pow(r + 1.99, 2.) {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }
}

/// `p`에 심은 나무의 가지가 갈림의 선로와 고가의 상판에 닿지 않는가. 나무 자리를 고르는 검사들은 줄기 둘레의
/// 땅만 보아서, 위로 지나는 고가를 모른다.
pub fn tree_clear(c: &Course, p: Vector3, height: f64, radius: f64) -> bool {
    /// 레일에서 상판의 밑면까지.
    const DECK: f64 = 1.5;
    // `clear`는 선로에서 1.99 m까지를 본다. 난간 쪽의 바닥판은 그보다 넓다.
    let wide = if WEB_LOOK { 0. } else { guil::DECK[1] - 1.99 };
    guro_bounds(c).is_none_or(|j| layout(c, &j).clear(p, p.y, p.y + height + DECK, radius + wide, -1.))
}

/// 이 열차의 선로가 `d`에서 갈림의 고가 위이고 `s` 쪽 난간이 열차의 자리 밖(`guil::RAILING`)에 서는가.
pub fn railed(c: &Course, d: f64, s: f64) -> bool {
    guro_bounds(c).filter(|j| d > j.a && d < j.b).is_some_and(|j| layout(c, &j).own_wide(c, &j, d, s))
}

pub fn layout(c: &Course, j: &Junction) -> Arc<Plan> {
    c.memo.get(|| build(c, j))
}
pub use layout as guro_junction_layout;

/// 선로 `id`가 그 선로의 거리 `t`에서 고가 위에 있는가.
pub fn guro_upper_road(id: f64, t: f64) -> bool {
    // 두 상행의 다리(OSM 311725639, 311725637)는 790 m와 730 m쯤에서 끝난다. 레일의 높이는 추정이라 거기서 아직 땅보다
    // 높으므로, 땅에 내려온 데부터 자갈 노반으로 짓는다.
    let landed = |road: f64| road == 0. && t > 1030. || road == 4. && t > 773. || road == LEG_ID && !(LIFT..=LANDING).contains(&t);
    if id >= 100. {
        return t < DECK_END && !landed(id - 100.);
    }
    if landed(id) {
        return false;
    }
    (id == 0. || id == 2. || id == 4.) && t > 262. || id == 3. && t > 620. || id == 8. && t > 515. || id == LEG_ID
}

/// How far the ballast under the player's own road may reach to the left and right between `a` and `z`.
/// As with the beds of the others it ends short of the trains on a lower road close by.
pub fn own_bed(c: &Course, a: f64, z: f64) -> Option<[f64; 2]> {
    bed_room(c, a, z, false)
}
/// 자세히 놓는 반대 선로(`laid_mate`)의 자갈도 그렇다. `axis`가 그 선로의 자리일 때만 답한다.
pub fn mate_bed(c: &Course, a: f64, z: f64, axis: impl Fn(f64) -> f64) -> Option<[f64; 2]> {
    let d = (a + z) / 2.;
    guro_bounds(c).filter(|j| d > j.a && d < j.b && js::abs(axis(d) - gap_at(c, d)) < 0.05)?;
    bed_room(c, a, z, true)
}
fn bed_room(c: &Course, a: f64, z: f64, mate: bool) -> Option<[f64; 2]> {
    if !c.line.shared || !c.line.code.starts_with("K1") {
        return None;
    }
    let j = guro_bounds(c).filter(|j| z > j.a && a < j.b)?;
    let plan = layout(c, &j);
    let id = if mate { MATES[j.player as usize] } else { j.player };
    let room = |s: f64| {
        let reach = |d: f64| {
            let (p, sign) = (c.frame(d), c.layout_sign(d));
            let side = v3(-p.dz, 0., p.dx);
            let (x, up) = if mate { (gap_at(c, d) * sign, c.beside(d)) } else { (0., 0.) };
            plan.room(id, v3(p.x + side.x * x, p.y + up, p.z + side.z * x), side, s * sign)
        };
        let inside = |d: &f64| *d > j.a && *d < j.b;
        js::through(0., js::ceil((z - a) / 2.), 1.).map(|i| js::min(z, a + 2. * i)).filter(inside).map(reach).fold(f64::INFINITY, js::min)
    };
    Some([room(-1.), room(1.)])
}

// Interpolate on the same five-metre chords used to draw the rails.
pub fn guro_traffic(c: &Course, d: f64, inner: bool) -> Option<Vector3> {
    if &*c.line.code != "K1" {
        return None;
    }
    let j = guro_bounds(c)?;
    if d < j.a || d > j.b {
        return None;
    }
    let id = if c.dir > 0. {
        if inner {
            5.
        } else {
            1.
        }
    } else {
        if inner {
            7.
        } else {
            3.
        }
    };
    let plan = layout(c, &j);
    let nodes = &plan.roads[id as usize].nodes;
    let index = ((d - j.start) * c.dir - 145.) / 5.;
    let i = js::min(nodes.len() as f64 - 2., js::max(0., js::floor(index)));
    Some(*nodes[i as usize].p.clone().lerp(nodes[(i + 1.) as usize].p, index - i))
}

static GIRDER: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
const UP: Vector3 = v3(0., 1., 0.);
const STEEL: u32 = 0x648584;
const EDGE: u32 = 0x9db3aa;
fn beams(b: &Batch) -> impl Fn(Vector3, Vector3, Mat, f64, f64, u32, f64) + '_ {
    move |u, v, key, width, h, color, roll| {
        let mut axis = *v.clone().sub(u);
        let length = axis.length();
        axis.normalize();
        let side = *Vector3::default().cross_vectors(UP, axis).normalize();
        let mut m = *Matrix4::new().make_basis(side, *Vector3::default().cross_vectors(axis, side), axis);
        if roll != 0. {
            m.multiply(*Matrix4::new().make_rotation_z(roll));
        }
        let middle = *u.clone().lerp(v, 0.5);
        m.scale(v3(width, h, length + 0.048)).set_position(middle.x, middle.y, middle.z);
        b.add(&GIRDER, key, &m, color);
    }
}
pub fn guro_junction(b: &Batch, a: f64, z: f64, j: &Junction) {
    let c = &b.course;
    let plan = layout(c, j);
    let clear = |p: Vector3, bottom: f64, top: f64, r: f64, skip: f64| plan.clear(p, bottom, top, r, skip);
    // These supports follow the actual wire grid, even in the reverse
    // direction. Where an overpass is close, use a suspended arm.
    supports_on(&b.course, a, z, |d, _| {
        // 난간이 물러선 고가에서는 전주가 그 뒤에 선다.
        let off = |d: f64, s: f64| if plan.own_wide(c, j, d, s) { MAST } else { 2.43 };
        // 고가 기둥 바로 옆에 전주가 붙는 자리에서는 9 m 안에서 앞뒤로 비켜 세운다. 상판이 높으면
        // 기둥에 가로대를 단다.
        let at = |d: f64, s: f64| b.coord(d, s * off(d, s), 0.);
        let rail = |d: f64| b.coord(d, 0., 0.).y;
        let stands = |d: f64| {
            let y = rail(d);
            let free = |s: f64| clear(at(d, s), y - 0.56, y + 6.5, 0.21, -1.);
            let hangs = |q: &Vector3| q.y - 1.9 > y + 6.7;
            [-1., 1.].into_iter().any(|s| free(s) && plan.near_pier(at(d, s), 4.).as_ref().is_none_or(hangs))
        };
        let d = [0., 3., -3., 6., -6., 9., -9.].into_iter().map(|e| d + e * c.dir).find(|d| stands(*d)).unwrap_or(d);
        let t = (d - j.start) * c.dir;
        let under = guil(j.player).is_some() && t > 358. && t < 560.;
        let p = b.coord(d, 0., 0.);
        // 고가의 기둥과 겹치지 않는 쪽을 먼저 고른다.
        let free = |s: &f64| clear(b.coord(d, s * off(d, *s), 0.), p.y - 0.56, p.y + 6.5, 0.21, -1.);
        let open = |s: &f64| free(s) && plan.near_pier(b.coord(d, s * off(d, *s), 0.), 4.).is_none();
        let hangs = |s: &f64| free(s) && plan.near_pier(b.coord(d, s * off(d, *s), 0.), 4.).is_some_and(|q| q.y - 1.9 > p.y + 6.7);
        let pick = |f: &dyn Fn(&f64) -> bool| [-1., 1.].into_iter().find(f);
        let side = pick(&open).or_else(|| pick(&hangs)).or_else(|| pick(&free));
        if under && side.is_none() {
            suspension(b, d, 0., 1., 6.7, None);
            return;
        }
        let Some(side) = side else { return };
        let post = side * off(d, side);
        let more = js::abs(post) - 2.43;
        // 양쪽 모두 여의치 않으면 전주를 따로 세우지 않고 고가 기둥에 가로대를 단다.
        if let Some(pier) = plan.near_pier(b.coord(d, post, 0.), 4.).filter(|q| q.y - 1.9 > p.y + 6.7) {
            let root = |h: f64| {
                let mut q = b.coord(d, 0., h);
                (q.x, q.z) = (pier.x, pier.z);
                q
            };
            b.rod(Mat::STEEL, root(6.44), b.coord(d, -side * 0.33, 6.44), 0.08, 0x929593, 0.);
            b.rod(Mat::STEEL, root(5.3), b.coord(d, side * 1.1, 6.4), 0.04, 0x858580, 0.);
            suspension(b, d, 0., side, 6.4, None);
            return;
        }
        b.box_(Mat::CEMENT, d, post, -0.08, 0.49, 0.99, 0.52, 0x999890);
        b.box_(Mat::STEEL, d, post, 3.34, 0.21, 6.4, 0.23, 0x929593);
        b.box_(Mat::STEEL, d, side * (2.43 * 0.36 + more / 2.), 6.44, 3.27 + more, 0.14, 0.17, 0x929593);
        b.rod(Mat::STEEL, b.coord(d, post, 5.41), b.coord(d, post * 0.6, 6.44), 0.035, 0x858580, 0.);
        suspension(b, d, 0., side, 6.4, None);
    });
    let laid = laid_mate(c, a, z, j, &plan);
    if laid.is_some() {
        b.raised((BESIDE, |c, _, d| c.beside(d)), || rails(b, a, z, true, 0, None));
    }
    draw_roads(b, a, z, j, &plan.roads, &plan, laid);
    leg_start(b, a, z, j, &plan);
    guro_links(b, a, z);
}
/// 삼각선이 급행에서 갈라지는 분기기. 급행의 거리로 재고, 삼각선은 거기서 거꾸로 간다.
fn leg_start(b: &Batch, a: f64, z: f64, j: &Junction, plan: &Plan) {
    let c = &b.course;
    if plan.express.is_empty() {
        return;
    }
    let Some(nodes) = plan.roads.iter().find(|r| r.id == LEG_ID).map(|r| &r.nodes) else { return };
    let Some([toe, _]) = leg_toe(c) else { return };
    let run = |t: f64| nodes[0].own + toe - t;
    let pair = |t: f64| {
        let i = nodes.partition_point(|q| q.own <= run(t)).clamp(1, nodes.len() - 1);
        (nodes[i - 1], nodes[i])
    };
    // 그 자리의 마디 사이를 그리는 토막이 분기기도 그린다.
    let inside = |t: f64| {
        let (u, v) = pair(t);
        (a..z).contains(&(j.start + c.dir * (u.t + v.t) * 0.5))
    };
    if !js::upto(toe - 60., toe, 2.).any(inside) {
        return;
    }
    let express = |t: f64| on_shared_map(c, 7., t).unwrap_or(nodes[0].p);
    let own = |t: f64| {
        let (u, v) = pair(t);
        if t > toe { express(t) } else { *u.p.clone().lerp(v.p, (run(t) - u.own) / (v.own - u.own)) }
    };
    switch_gear(b, [toe, -1.], &express, &own, &inside);
}
/// 한 지도의 장면은 하행의 선형으로 그려지므로 상행 열차에게는 제 선로가 이 갈림의 옆 선로다. 땅 위에 있고 그 자리와
/// 높이가 선형의 반대 선로와 같은 토막에서는 다른 곳의 반대 선로처럼 자세히 놓는다. 그 선로의 번호를 준다.
fn laid_mate(c: &Course, a: f64, z: f64, j: &Junction, plan: &Plan) -> Option<f64> {
    if !c.line.shared || !matches!(j.player as usize, 2 | 3 | 7 | 8 | 10) {
        return None;
    }
    let mate = MATES[j.player as usize];
    let same = |d: f64| {
        let row = cuts(c, d, plan.roads.iter().filter(|r| r.id == mate));
        let low = !guro_upper_road(mate, (d - j.start) * c.dir);
        low && row.first().is_some_and(|(_, [x, y])| js::abs(x - gap_at(c, d)) < 0.05 && js::abs(y - c.beside(d)) < 0.05)
    };
    [0.001, 0.25, 0.5, 0.75, 0.999].into_iter().all(|f| same(mix(a, z, f))).then_some(mate)
}
/// The upper roads after the fork, beside the player's low road.
pub fn guro_viaducts(b: &Batch, a: f64, z: f64, j: &Junction) {
    let dir = b.course.dir;
    let far = js::max((a - j.start) * dir, (z - j.start) * dir);
    if far < 750. {
        return;
    }
    // 한 지도에서는 1628 m에서 광명셔틀이 신창 하행에 들어가고(seoul/map/l1.rs의 SHUTTLE_DOWN), 거기부터
    // 그 한 선로를 반대 선로로 이미 그린다.
    if b.course.line.shared && js::min((a - j.start) * dir, (z - j.start) * dir) >= JOINED {
        return;
    }
    let plan = layout(&b.course, j);
    if plan.beyond.iter().all(|r| r.nodes[0].t >= far + LAP) {
        return;
    }
    draw_roads(b, a, z, j, &plan.beyond, &plan, None);
    leg_switches(b, a, z, j, &plan);
}
/// 삼각선이 상행에 붙는 분기기와, 그 앞에서 유치선이 갈라지는 분기기.
fn leg_switches(b: &Batch, a: f64, z: f64, j: &Junction, plan: &Plan) {
    let c = &b.course;
    let Some(nodes) = plan.beyond.iter().find(|r| r.id == 100. + LEG_ID).map(|r| &r.nodes) else { return };
    let last = nodes[nodes.len() - 1];
    let pair = |t: f64| {
        let i = nodes.partition_point(|q| q.own <= t).clamp(1, nodes.len() - 1);
        (nodes[i - 1], nodes[i])
    };
    // 그 자리의 마디 사이를 그리는 토막이 분기기도 그린다.
    let inside = |t: f64| {
        let (u, v) = pair(t);
        (a..z).contains(&(j.start + c.dir * (u.t + v.t) * 0.5))
    };
    if !js::upto(1330., last.own, 5.).any(inside) {
        return;
    }
    let up = |t: f64| on_shared_map(c, 0., t).unwrap_or(last.p);
    let own = |t: f64| {
        let (u, v) = pair(t);
        if t > last.own { up(t) } else { *u.p.clone().lerp(v.p, (t - u.own) / (v.own - u.own)) }
    };
    switch_gear(b, [last.own, -1.], &up, &own, &inside);
    let from = |q: &Axis| js::hypot(&[q.p.x - STABLING[0][0], q.p.z - STABLING[0][1]]);
    if let Some(node) = nodes.iter().min_by(|p, q| from(p).total_cmp(&from(q))) {
        switch_gear(b, [node.own, 1.], &own, &|t| stabling(js::max(0., t - node.own), last.p.y), &inside);
    }
}

// 광명셔틀의 구로 정차점은 갈림 원점에서 63 m 앞이다. 그 뒤 약 317 m에서
// 아래 본선 두 가닥의 장식선이 셔틀을 가로지른다. 양쪽 끝을 모두 고정할 수
// 있을 때만 두 토막을 끊는다. 실제 주행선의 contact_run은 여기서 그리지 않는다.
const WIRE_ENDS: [f64; 2] = [375., 385.];
fn shuttle_wire_ends(plan: &Plan) -> Option<[[Vector3; 3]; 2]> {
    let middle = (WIRE_ENDS[0] + WIRE_ENDS[1]) * 0.5;
    let shuttle = plan.at(8, middle);
    for id in [9, 10] {
        let p = plan.at(id, middle);
        if (p.x - shuttle.x).hypot(p.z - shuttle.z) > 2. || !(2.5..4.).contains(&(shuttle.y - p.y)) {
            return None;
        }
    }
    let end = |t: f64| {
        let [u, v] = [9, 10].map(|id| plan.at(id, t));
        if u.distance_to(v) > 0.5 {
            return None;
        }
        let delta = *plan.at(9, t + 5.).sub(u);
        let normal = *v3(-delta.z, 0., delta.x).normalize();
        // 맞붙는 두 본선이 한 전주를 쓴다. 셔틀 쪽으로 팔이 튀어나오지 않게 바깥을 먼저 본다.
        let side = if plan.at(8, t).sub(u).dot(normal) > 0. { -1. } else { 1. };
        let post = [u, v]
            .map(|mut p| *p.add_scaled_vector(normal, side * 2.34))
            .into_iter()
            .find(|p| plan.clear(*p, p.y - 0.4, p.y + 6.28, 0.2, -1.))?;
        Some([post, u, v])
    };
    Some([end(WIRE_ENDS[0])?, end(WIRE_ENDS[1])?])
}
/// `laid`는 레일과 침목과 자갈을 이미 놓은 선로다.
fn draw_roads(b: &Batch, a: f64, z: f64, j: &Junction, roads: &[Road], plan: &Plan, laid: Option<f64>) {
    let c = &b.course;
    let clear = |p: Vector3, bottom: f64, top: f64, r: f64, skip: f64| plan.clear(p, bottom, top, r, skip);
    let gauge = rail_centre(c.line.train.gauge);
    let beam = beams(b);
    let stone = ballast(&b.kit);
    let [from, to] = [(a - j.start) * c.dir, (z - j.start) * c.dir];
    let [from, to] = [js::min(from, to) - LAP, js::max(from, to) + LAP];
    // 원래 전주는 다음 5 m 토막의 중점이 속한 배치에서 나온다.
    let shuttle = c.line.shared && c.line.code == "K1G" && j.player == 8. && from <= WIRE_ENDS[1] + 2.5 && to >= WIRE_ENDS[0];
    let terminate = shuttle.then(|| shuttle_wire_ends(plan)).flatten();
    if let Some(ends) = terminate {
        for (t, [post, u, v]) in WIRE_ENDS.into_iter().zip(ends) {
            let d = j.start + t * c.dir;
            if d < a || d >= z {
                continue;
            }
            let top = |mut q: Vector3, h| *q.add_scaled_vector(UP, h);
            let head = top(*u.clone().lerp(v, 0.5), 6.19);
            b.block(Mat::STEEL, post.x, post.y + 2.97, post.z, 0.18, 6.74, 0.18, 0x89918e, 0.);
            beam(top(post, 6.19), head, Mat::STEEL, 0.115, 0.156, 0x89918e, 0.);
            for q in [u, v] {
                b.rod(Mat::STEEL, head, top(q, 5.69), 0.035, 0x5c4940, 0.);
                b.rod(Mat::STEEL, top(q, 5.69), top(q, 4.6), 0.013, 0x64615a, 0.);
            }
        }
    }
    for Road { id, nodes } in roads {
        let id = *id;
        let player = id == j.player;
        let bare = !player && laid != Some(id);
        for i in js::range(1., nodes.len() as f64) {
            let first = nodes[(i - 1.) as usize];
            let last = nodes[i as usize];
            let t = (first.t + last.t) * 0.5;
            let d = j.start + c.dir * t;
            // 삼각선의 거리는 옆 선로의 것이라 앞의 300 m에서는 거꾸로 간다. 토막의 끝에서 자르지 않고 가운데가 든 토막이 모두 그린다.
            let beside_up = id == 100. + LEG_ID;
            let whole = beside_up || id == LEG_ID;
            let part = if whole { [first.t, last.t] } else { [js::max(first.t, from), js::min(last.t, to)] };
            let away = if whole { d < a || d >= z } else { part[1] - part[0] < 0.01 };
            if away || plan.retold(id, t) {
                continue;
            }
            let u = first.p;
            let v = last.p;
            let delta = *v.clone().sub(u);
            let length = delta.length();
            let normal = *v3(-delta.z, 0., delta.x).normalize();
            let at = |f: f64, x: f64, h: f64| *u.clone().lerp(v, f).add_scaled_vector(normal, x).add_scaled_vector(UP, h);
            let slab = |key: Mat, x: f64, y: f64, w: f64, h: f64, col: u32| beam(at(0., x, y), at(1., x, y), key, w, h, col, 0.);
            let high = guro_upper_road(id, (first.own + last.own) * 0.5);
            let railed = if high { plan.wide(id, &first, &last, c.line.shared) } else { [false; 2] };
            // Across to the road it runs into, and one set of rails there.
            let mate = twin(id).map(|m| plan.at(m, t).sub(at(0.5, 0., 0.)).dot(normal));
            let [up, yard] = [0, 1].map(|k| if beside_up { across(&plan.joined[k], at(0.5, 0., 0.), normal) } else { None });
            // 줄기나 땅이 놓은 노반과 겹치면 조금 낮은 자갈만 깔고, 그 침목이 있는 자리는 비운다.
            let shared = plan.on_express(id, u, v);
            let crowded = shared || up.into_iter().chain(yard).any(|x| js::abs(x) < 2. * beside::HALF);
            // 상행의 문형이 삼각선 너머까지 건너는 데서는(neighbour.rs의 `mast_beside`) 그 기둥과 겹치므로 전주를 따로 세우지 않는다.
            let spanned = up.is_some_and(|x| js::abs(x) < 4.39);
            // 삼각선이 갈라져 나온 급행까지의 거리.
            let express = |f: f64| if id == LEG_ID { across(&plan.express, at(f, 0., 0.), normal) } else { None };
            let mate = mate.or(up).filter(|x| js::abs(*x) < 2. * TIE);
            if mate.is_some_and(|x| js::abs(x) < 0.05) {
                continue;
            }
            // All rails go on to the end of the stretch, as those of the links
            // do, and meet the next one there. The rest belongs to the stretch that
            // holds its middle.
            if bare {
                let [f, g] = part.map(|t| (t - first.t) / (last.t - first.t));
                // 텅레일의 끝은 급행의 레일에 붙어 조금 낮다. 두 레일의 머리가 떨어지면 같은 높이다.
                let tip = |f: f64| express(f).map_or(0., |x| -0.015 * js::max(0., 1. - js::abs(x) / 0.07));
                for x in [-gauge, gauge] {
                    if !WEB_LOOK {
                        beside::rail(b, at(f, x, tip(f)), at(g, x, tip(g)));
                        continue;
                    }
                    beam(at(f, x, -0.085), at(g, x, -0.085), Mat::RAIL_WEB, 0.092, 0.142, 0x724c36, 0.);
                    beam(at(f, x, -0.012), at(g, x, -0.012), Mat::CHROME, 0.067, 0.027, 0xd7c9b5, 0.);
                }
            }
            if d < a || d >= z {
                continue;
            }
            // Towards Gasan the spans are grey concrete boxes on round piers (#54176,
            // #54177, #54178). Green girders cross the stream only (#54179).
            let concrete = t > 860. || id >= 100.;
            let (key, girder, flange) = if concrete { (Mat::CEMENT, 0xa3a099, 0x96938c) } else { (Mat::IRON, STEEL, EDGE) };
            // The deck ends short of the trains on a lower road close by, and so does the bed of a
            // road that has come down to the ground but still lies higher than the mains beside it.
            // The other road closes in along the five metres, so both ends count, with the
            // half of a pier head that stands out behind the first.
            let room = |s: f64| [-0.2, 0.5, 1.].map(|f| plan.room(id, at(f, 0., 0.), normal, s)).into_iter().fold(f64::INFINITY, js::min);
            let half = if c.line.shared { [room(-1.), room(1.)] } else { [f64::INFINITY; 2] };
            let within = |own: f64| half.map(|x| js::min(own, x));
            // 급행과 겹치는 데서는 급행의 자갈이 끝나는 데부터만 짧게 나누어 깐다. 두 노반의 면이 겹치지 않는다.
            let layer = |key: Mat, reach: f64, y: f64, h: f64, color: u32| {
                let n = if shared { 4. } else { 1. };
                for k in js::range(0., n) {
                    let (f, g) = (k / n, (k + 1.) / n);
                    let mut ends = within(reach);
                    if let Some(x) = express((f + g) / 2.).filter(|_| shared) {
                        let k = usize::from(x > 0.);
                        ends[k] = js::min(ends[k], js::abs(x) - beside::HALF + 0.045);
                    }
                    let [left, right] = ends;
                    if !shared || left + right > 0.2 {
                        let x = (right - left) / 2.;
                        beam(at(f, x, y), at(g, x, y), key, left + right, h, color, 0.);
                    }
                }
            };
            // 이웃과 침목을 나누지 않고 자갈의 폭이 다 들면 본선과 같은 단면이다.
            let full = !WEB_LOOK && bare && mate.is_none() && !crowded && half.iter().all(|x| *x >= beside::HALF);
            if full {
                let edges = [if high { Edge::Deck } else { Edge::Mound }; 2];
                let way = *v.clone().sub(u);
                beside::bed(b, at(0., 0., 0.), at(1., 0., 0.), edges, 0.05);
                let n = js::max(1., js::round(length / 0.625));
                let lie = |f: f64| (at(f, 0., 0.), way);
                js::range(0., n).for_each(|k| beside::tie(b, lie((k + 0.5) / n).0, way));
                let places: Vec<_> = js::range(0., n).map(|k| lie(k / n)).collect();
                beside::stones(b, &places, edges);
            } else if bare {
                let (level, pitch) = if WEB_LOOK { (-0.345, 0.74) } else { (if crowded { -0.3 } else { -0.288 }, 0.625) };
                let ties: Vec<f64> = mate.into_iter().chain(yard).collect();
                layer(stone, 1.745, level, 0.18, 0xb6ada1);
                let n = js::ceil(length / pitch);
                for k in js::range(0., n) {
                    let f = (k + 0.5) / n;
                    let ties: Vec<f64> = ties.iter().copied().chain(express(f)).collect();
                    for [u, v] in exposed([-1.19, 1.19], &ties) {
                        beam(at(f, u, -0.241), at(f, v, -0.241), Mat::SLEEPER, 0.26, 0.18, 0x8c857a, 0.);
                    }
                }
            }
            let terminal = terminate.is_some() && matches!(id, 9. | 10.);
            if !player && !(terminal && t > WIRE_ENDS[0] && t < WIRE_ENDS[1]) {
                for h in [4.6, 5.69] {
                    slab(Mat::STEEL, 0., h, 0.033, 0.034, 0x4f4941);
                }
                b.rod(Mat::STEEL, at(0.5, 0., 4.6), at(0.5, 0., 5.69), 0.013, 0x64615a, 0.);
                if i % 6. == 1. && !spanned && !(terminal && WIRE_ENDS.contains(&first.t)) {
                    let off = |s: f64| if railed[usize::from(s > 0.)] { MAST } else { 2.34 };
                    if let Some(s) = [1., -1.].into_iter().find(|k| clear(at(0., off(*k) * k, 0.), u.y - 0.4, u.y + 6.28, 0.2, -1.))
                    {
                        let post = at(0., s * off(s), 0.);
                        if railed[usize::from(s > 0.)] {
                            // 구일의 고가처럼 바닥판의 옆에 낸 턱에 선다. 꼴은 추정이다.
                            let foot = at(0., s * (MAST - 0.04), -0.55);
                            b.block(Mat::CEMENT, foot.x, foot.y, foot.z, 0.6, 0.9, 0.6, 0xb0aba1, js::atan2(delta.x, delta.z));
                        }
                        b.block(Mat::STEEL, post.x, post.y + 2.97, post.z, 0.18, 6.74, 0.18, 0x89918e, 0.);
                        beam(at(0., s * off(s), 6.19), at(0., -s * 0.41, 6.19), Mat::STEEL, 0.115, 0.156, 0x89918e, 0.);
                        b.rod(Mat::STEEL, at(0., 0., 6.19), at(0., 0., 5.69), 0.049, 0x5c4940, 0.);
                    }
                }
            }
            if !high {
                layer(stone, 1.97, if shared { -0.74 } else { -0.73 }, 0.6, 0xa59d8d);
                layer(Mat::CEMENT, 1.9, -3.78, 5.5, 0xb7b6b0);
                if id == LEG_ID {
                    // 고가가 시작하기 전의 둑. 바깥쪽을 급행의 둑과 같은 꼴로 메우고, 밑은 급행의 것과 같은 높이까지 내린다.
                    // 첫 토막은 급행의 메움이 이 선로를 비켜 끊긴 데까지 뒤로 늘린다. 겹치는 데서는 조금 낮고 좁다.
                    let Some(x) = express(0.5) else { continue };
                    let s = if x > 0. { -1. } else { 1. };
                    if [0., 0.5, 1.].into_iter().all(|f| clear(at(f, s * 3.93, 0.), u.y - 4.98, u.y - 0.2, 1.9, id)) {
                        let tall = 5.99 + at(0.5, 0., 0.).y - plan.express[0].y;
                        let back = if i == 1. { -8. / length } else { 0. };
                        let y = -0.665 - tall / 2.;
                        beam(at(back, s * 3.89, y), at(1., s * 3.89, y), stone, 4., tall, 0xa59d8d, 0.);
                    }
                    continue;
                }
                if t > 615. && guil(id).is_some() {
                    // Flat fill between the low roads on the approach to the
                    // Guil bridge. The vertical end of the fill is its abutment.
                    for s in [-1., 1.] {
                        if [0., 0.5, 1.].into_iter().all(|f| clear(at(f, s * 3.93, 0.), u.y - 4.98, u.y - 0.2, 2.6, id)) {
                            slab(stone, s * 3.92, -3.65, 4.06, 6.01, 0xa59d8d);
                        }
                    }
                    continue;
                }
                // One bed of ballast between neighbours. Where they part in
                // height, a concrete wall stands in the middle.
                for s in [-1., 1.] {
                    let beside = |f: f64| {
                        let own = at(f, 0., 0.);
                        let level = |m: usize| {
                            let q = *plan.at(m, mix(first.t, last.t, f)).sub(own);
                            (q.dot(normal) * s, q.y)
                        };
                        // 땅에 내려온 두 상행은 거리를 달리 재므로 그 사이를 메우지 않고 제 비탈만 둔다.
                        let lone = |m: f64| (m == 0. || m == 4.) && t > 262.;
                        if lone(id) || id >= 100. {
                            return None;
                        }
                        let low = |m: &usize| *m as f64 != id && !lone(*m as f64) && !guro_upper_road(*m as f64, t) && t <= plan.roads[*m].nodes[plan.roads[*m].nodes.len() - 1].t;
                        (0..ATLAS.len()).filter(low).map(level).filter(|q| q.0 > 0.6).min_by(|a, b| a.0.total_cmp(&b.0))
                    };
                    let edge = |f: f64| beside(f).filter(|q| q.0 < 18.);
                    let put = |f: f64, x: f64, h: f64| at(f, s * x, h);
                    let face = |key: Mat, mut p: [Vector3; 4], color: u32| {
                        if s < 0. {
                            p.reverse();
                        }
                        b.quad(key, p[0], p[1], p[2], p[3], color, 1.);
                    };
                    if let (Some((w, h)), Some((x, y))) = (edge(0.), edge(1.)) {
                        let (w, x) = (w / 2., x / 2.);
                        if w < 1.98 || x < 1.98 {
                            continue;
                        }
                        // The higher one keeps its level up to the wall.
                        let fill = |h: f64| -0.47 + if js::abs(h) < 0.7 { h / 2. } else { 0. };
                        // 넓게 벌어진 사이는 자갈이 선로 둘레에서 끝나고 마른 풀과 흙이다. 가산에서 구로로 오는
                        // 영상(7IZCumA9B_c 222~228초)에서 보았다. 자갈의 폭은 추정이다.
                        let bed = js::min(3.2, js::min(w, x));
                        let level = |w: f64, h: f64| mix(-0.44, fill(h), (bed - 1.9) / (w - 1.9));
                        face(stone, [put(0., 1.9, -0.44), put(0., bed, level(w, h)), put(1., bed, level(x, y)), put(1., 1.9, -0.44)], 0xafa797);
                        if js::max(w, x) > bed {
                            // 굽은 곳에서 토막 사이가 부챗살로 벌어지므로, 조금 낮은 판을 앞뒤와 옆으로 겹쳐 댄다.
                            let more = |h: f64| if js::abs(h) < 0.7 { 0.4 } else { 0. };
                            let under = |f: f64, x: f64, h: f64| *put(f, x, h).add_scaled_vector(UP, -0.03);
                            let (p, q) = (-0.05, 1.05);
                            face(Mat::STONE, [under(p, 1.9, -0.44), under(p, w + more(h), fill(h)), under(q, x + more(y), fill(y)), under(q, 1.9, -0.44)], DRY);
                            face(Mat::STONE, [put(0., bed, level(w, h)), put(0., w, fill(h)), put(1., x, fill(y)), put(1., bed, level(x, y))], DRY);
                            let rng = random(i * 97. + id * 7919. + s * 13.);
                            for _ in 0..js::floor((w + x - 2. * bed) * 0.9) as usize {
                                let (f, k) = (rng.next(), rng.next());
                                let u = mix(bed, mix(w, x, f), 0.06 + 0.94 * k);
                                let g = put(f, u, mix(mix(level(w, h), level(x, y), f), mix(fill(h), fill(y), f), k));
                                let (height, tint, turn) = (0.12 + 0.3 * rng.next(), rng.next() * 0.5, rng.next() * 6.);
                                // A road that has only begun to climb still lies in the bed.
                                // 건넘선의 점은 2.5 m마다 있고 큰 풀은 0.8 m까지 퍼진다.
                                if clear(g, g.y - 0.3, g.y + 0.6, 0.7, id) {
                                    grass_tuft(b, g.x, g.y, g.z, height, tint, turn);
                                }
                            }
                        }
                        if h < -0.7 && y < -0.7 {
                            let wall = [put(0., w, h - 0.6), put(1., x, y - 0.6), put(1., x, -0.3), put(0., w, -0.3)];
                            face(Mat::CEMENT, [wall[3], wall[0], wall[1], wall[2]], 0xb7b6b0);
                            face(Mat::CEMENT, [put(0., w - 0.25, -0.3), put(0., w, -0.3), put(1., x, -0.3), put(1., x - 0.25, -0.3)], 0xc0bfb9);
                        }
                        continue;
                    }
                    // The outer edge: a shoulder, a slope of ballast and weeds
                    // on the earth below. Clear of whatever passes there.
                    let room = |x: f64| [0., 0.5, 1.].into_iter().all(|f| clear(put(f, x, 0.), u.y - 4.98, u.y - 0.2, 1.4, id));
                    if !room(3.4) {
                        continue;
                    }
                    let steps: &[[f64; 3]] = if room(7.) {
                        &[[1.9, -0.44, 0.], [2.9, -0.5, 0.], [4.4, -1.4, 0.], [9.4, -4.7, 1.]]
                    } else {
                        &[[1.9, -0.44, 0.], [2.9, -0.5, 0.], [3.6, -0.9, 0.], [3.7, -5.6, 2.]]
                    };
                    for p in steps.windows(2) {
                        let ([x, h, _], [v, k, what]) = (p[0], p[1]);
                        let (key, color) = match what {
                            0. => (stone, 0xafa797),
                            1. => (turf(b, Mat::STONE), 0x97b085),
                            _ => (Mat::CEMENT, 0xb7b6b0),
                        };
                        face(key, [put(0., x, h), put(0., v, k), put(1., v, k), put(1., x, h)], color);
                    }
                }
                continue;
            }
            let [left, right] = railed.map(|out| if out { DECK[1] } else { 2.09 });
            let wide = [within(left)[0], within(right)[1]];
            slab(Mat::CEMENT, (wide[1] - wide[0]) / 2., -0.655, wide[0] + wide[1], 0.487, 0xb0aba1);
            for (s, wide, out) in [(-1., wide[0], railed[0]), (1., wide[1], railed[1])] {
                slab(key, s * js::min(1.52, wide - 0.215), -1.11, 0.43, 1.09, girder);
                slab(key, s * js::min(1.52, wide - 0.355), -1.65, 0.71, 0.095, flange);
                let x = s * if out { RAILING } else { 2.02 };
                if !clear(at(0.5, x, 0.), u.y - 0.2, u.y + 1.08, 0.14, id) {
                    continue;
                }
                slab(Mat::CEMENT, x, -0.29, 0.21, 0.54, 0x9b9b91);
                for h in [0.42, 0.95] {
                    slab(Mat::STEEL, x, h, 0.072, 0.065, EDGE);
                }
                for f in [0., 0.5] {
                    let p = at(f, x, 0.43);
                    b.block(Mat::STEEL, p.x, p.y, p.z, 0.075, 1.11, 0.075, EDGE, 0.);
                }
            }
            if plan.pier(id, nodes, i as usize).is_some() {
                let h = u.y - 11.75;
                if concrete {
                    for k in js::range(0., 12.) {
                        let side = |k: f64, y: f64| {
                            let q = k / 12. * 2. * PI;
                            v3(u.x + 0.92 * js::cos(q), y, u.z + 0.92 * js::sin(q))
                        };
                        b.quad(Mat::COLUMN, side(k, 10.), side(k, 10. + h), side(k + 1., 10. + h), side(k + 1., 10.), 0xb5b0a3, 1.);
                    }
                } else {
                    b.block(Mat::COLUMN, u.x, 10. + h / 2., u.z, 1.95, h, 1.95, 0x9a9891, 0.);
                }
                let cap = at(0., 0., -2.11);
                b.block(Mat::CEMENT, cap.x, cap.y, cap.z, js::min(4.17, 2. * js::min(wide[0], wide[1])), 0.87, 1.81, 0xa5a29b, js::atan2(delta.x, delta.z));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::way::common;
    use crate::seoul::network::Database;
    use crate::seoul::trunk::Home;
    /// 서울 급행이 구로를 지나 장면이 줄기로 넘어가는 단면까지, 갈림의 네 위쪽 선로가 끊기지 않고 이어진다.
    #[test]
    fn the_upper_roads_reach_the_trunk() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [k1, _] = db.trunk("K1");
        let express = k1.track.fork.as_ref().unwrap().courses()[1].clone();
        // 상행의 토막은 모두 하행의 선형이나 줄기가 짓는다. 상행이 따로 짓는 토막이 있으면 아래에서 재지 않은 것이다.
        let up = express.track.facing.as_ref().map(|f| f.0.clone()).unwrap();
        let guro = up.stations.iter().find(|s| s.stop.code == "141").unwrap().d;
        // 여기서 재는 구로 남쪽만 본다. 남영 북쪽의 건넘선은 상행이 제 토막을 짓는다.
        for n in (0..(up.length / 60.) as usize).filter(|n| (0. ..1700.).contains(&(guro - *n as f64 * 60.))) {
            let home = Home::of(&up, n as f64 * 60., (n + 1) as f64 * 60., common);
            assert!(!Arc::ptr_eq(&home.course, &up), "상행이 짓는 토막 {n}");
        }
        for c in [express] {
            let j = guro_bounds(&c).unwrap();
            assert!(low_road(j.player), "{}", j.player);
            let plan = layout(&c, &j);
            let mut cells = 0;
            for n in 0..(c.length / 60.) as usize {
                let (a, z) = (n as f64 * 60., (n + 1) as f64 * 60.);
                let [near, far] = [a, z].map(|d| (d - j.start) * c.dir);
                let far = js::max(near, far);
                if !(RETOLD..1700.).contains(&far) || !Arc::ptr_eq(&Home::of(&c, a, z, common).course, &c) {
                    continue;
                }
                cells += 1;
                for id in [0., 2., 4., 8.] {
                    let rest = plan.beyond.iter().find(|r| r.id == 100. + id).unwrap();
                    let [first, last] = [rest.nodes[0].t, rest.nodes[rest.nodes.len() - 1].t];
                    assert!(first < far && last >= far - 0.1, "{}쪽 {far:.1} m에서 {id}번이 {first:.1}..{last:.1} m뿐", c.dir);
                    let gap = rest.nodes.windows(2).map(|w| js::hypot(&[w[1].p.x - w[0].p.x, w[1].p.z - w[0].p.z])).fold(0., js::max);
                    assert!(gap < 6.5, "{id}번의 마디가 {gap:.1} m 벌어짐");
                }
            }
            println!("급행의 장면이 짓는 토막 {cells}개");
            assert!(cells > 1, "{cells}");
        }
    }
    /// 본선 열차의 갈림 끝까지 네 위쪽 선로가 모두 답에 있다. 상행의 표는 80 m쯤 앞에서 끝난다.
    #[test]
    fn the_express_knows_every_upper_road_to_the_end_of_the_fork() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [k1, _] = db.trunk("K1");
        let express = &k1.track.fork.as_ref().unwrap().courses()[1];
        let j = guro_bounds(express).unwrap();
        for t in js::through(RETOLD, 1098., 2.) {
            let roads = guro_roads(express, j.start + t * express.dir);
            for id in [0., 2., 4., 8.] {
                assert_eq!(roads.iter().filter(|r| r.0 == id).count(), 1, "{t} m의 {id}번: {roads:?}");
            }
        }
    }
    /// 구로삼각선은 고가가 시작하는 데(OSM 187632629의 첫 마디)부터 모든 마디 사이에 상판이 하나씩 있다. 거리가 거꾸로 가는 앞의
    /// 300 m도 그렇다. 급행에서 갈라져 거기까지는 둑이라 하나도 없다.
    #[test]
    fn the_triangle_has_a_deck_all_the_way() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [k1, _] = db.trunk("K1");
        let kit = crate::material::Surfaces::open();
        let main = k1.track.fork.as_ref().unwrap().courses()[0].clone();
        for c in [k1.clone(), main] {
            let j = guro_bounds(&c).unwrap();
            let plan = layout(&c, &j);
            let road = plan.roads.iter().find(|r| r.id == ATLAS.len() as f64).unwrap();
            let mut decks: Vec<[f64; 3]> = vec![];
            for n in 0..(c.length / 60.) as usize {
                let (a, z) = (n as f64 * 60., (n + 1) as f64 * 60.);
                if z <= j.a || a >= j.b {
                    continue;
                }
                let b = Batch::new(&c, &kit, "");
                draw_roads(&b, a, z, &j, std::slice::from_ref(road), &plan, None);
                let model = b.finish();
                let slabs = model.draws.iter().filter(|d| d.material == Mat::CEMENT).flat_map(|d| &d.instances);
                decks.extend(slabs.map(|i| i.columns[3].map(f64::from)));
            }
            let mut bare = vec![];
            let lift = world(START[2]);
            let from = |q: &Axis| js::hypot(&[q.p.x - lift.x, q.p.z - lift.z]);
            let first = (0..road.nodes.len()).min_by(|i, k| from(&road.nodes[*i]).total_cmp(&from(&road.nodes[*k]))).unwrap();
            assert!(from(&road.nodes[first]) < 0.3 && (15..40).contains(&first), "고가의 시작 {first}");
            for (i, w) in road.nodes.windows(2).enumerate() {
                let p = *w[0].p.clone().lerp(w[1].p, 0.5);
                let on = |q: &&[f64; 3]| js::hypot(&[q[0] - p.x, q[2] - p.z]) < 0.8 && js::abs(q[1] - p.y + 0.655) < 0.02;
                let count = decks.iter().filter(on).count();
                if count != usize::from(i >= first) {
                    bare.push(format!("{:.0}, {:.0}: 상판 {count}개", p.x, p.z));
                }
            }
            assert!(road.nodes.len() > 150 && bare.is_empty(), "{} {}: {bare:#?}", c.line.code, road.nodes.len());
        }
    }
    /// 갈림의 고가에서 난간의 턱은 제 선로의 열차 자리 밖에 선다. 경부1 상행의 왼쪽이 내려온 셔틀 상행에 붙는 곳과, 셔틀 하행이
    /// 경부1 하행에 들어가는 곳만 옛 자리에 남는다.
    #[test]
    fn the_railings_of_the_upper_roads_stand_clear_of_the_trains() {
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [c, _] = db.trunk("K1");
        let kit = crate::material::Surfaces::open();
        let j = guro_bounds(&c).unwrap();
        let plan = layout(&c, &j);
        for id in [0., 2., 3., 4., 8., LEG_ID] {
            let road = plan.roads.iter().find(|r| r.id == id).unwrap();
            let b = Batch::new(&c, &kit, "");
            draw_roads(&b, j.a, j.b, &j, std::slice::from_ref(road), &plan, None);
            let model = b.finish();
            let boxes = model.draws.iter().filter(|d| d.material == Mat::CEMENT).flat_map(|d| &d.instances);
            let kerbs = boxes.map(|i| i.columns.map(|p| p.map(f64::from))).filter(|m| js::abs(js::hypot(&m[1]) - 0.54) < 0.001);
            let from = |p: [f64; 3]| {
                let off = road.nodes.windows(2).map(|w| {
                    let (u, v) = (w[0].p, w[1].p);
                    let (dx, dz) = (v.x - u.x, v.z - u.z);
                    let f = (((p[0] - u.x) * dx + (p[2] - u.z) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                    js::hypot(&[u.x + f * dx - p[0], u.z + f * dz - p[2]])
                });
                off.fold(f64::INFINITY, js::min) - 0.105
            };
            let faces: Vec<(f64, [f64; 3])> = kerbs.map(|m| (from(m[3]), m[3])).collect();
            let inside: Vec<_> = faces.iter().filter(|x| x.0 < ROOM).collect();
            let near = inside.len();
            println!("{id}번: 턱 {}개, 열차의 자리 안 {near}개 {inside:.2?}", faces.len());
            assert!(faces.len() > 100, "{id}번: 턱 {}개", faces.len());
            // 셈으로는 70 m, 14개다.
            assert!(near <= if id == 0. { 24 } else { 0 }, "{id}번: {near}개 {inside:.2?}");
        }
    }
    /// 갈림을 지나는 모든 열차의 두 방향 선형.
    fn every_train(k1: &Arc<Course>) -> Vec<Arc<Course>> {
        let forks = k1.track.fork.as_ref().unwrap().courses()[..3].to_vec();
        let both = |c: Arc<Course>| [Some(c.clone()), c.track.facing.as_ref().map(|f| f.0.clone())];
        std::iter::once(k1.clone()).chain(forks).flat_map(both).flatten().collect()
    }
    /// 삼각선은 어느 열차의 장면에서도 같은 자리로 이어져, 지도처럼 구로 1400 m에서 상행에 붙는다.
    #[test]
    fn the_triangle_runs_on_to_the_up_road() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [k1, _] = db.trunk("K1");
        let trains = every_train(&k1);
        assert!(trains.len() > 4 && trains.iter().any(|c| c.dir < 0.));
        let mut same: Option<Vec<Vector3>> = None;
        for c in &trains {
            let (name, j) = (format!("{} {}", c.line.code, c.dir), guro_bounds(c).unwrap());
            let plan = layout(c, &j);
            let [near, far] = [(&plan.roads, LEG_ID), (&plan.beyond, 100. + LEG_ID)].map(|(rows, id)| {
                let mut found = rows.iter().filter(|r| r.id == id);
                let road = found.next().unwrap_or_else(|| panic!("{name}: {id}번이 없음"));
                assert!(found.next().is_none(), "{name}: {id}번이 둘");
                &road.nodes
            });
            assert!(near[near.len() - 1].p.distance_to(far[0].p) < 1e-6, "{name}: 앞뒤가 떨어짐");
            assert!(far[0].t >= 1000. && far.windows(2).all(|w| w[1].t > w[0].t), "{name}");
            let all: Vec<Vector3> = near.iter().chain(&far[1..]).map(|q| q.p).collect();
            for w in all.windows(2) {
                let run = js::hypot(&[w[1].x - w[0].x, w[1].z - w[0].z]);
                let steep = js::abs(w[1].y - w[0].y) / run;
                assert!(run < 6.5 && steep <= 0.025, "{name} {:.0} {:.0}: {run:.1} m에 {:.1}‰", w[0].x, w[0].z, steep * 1000.);
            }
            let end = far[far.len() - 1];
            let off = end.p.distance_to(on_shared_map(c, 0., end.own).unwrap());
            assert!(off < 0.05 && (1395. ..1425.).contains(&end.own), "{name}: {:.1} m에서 상행과 {off:.3} m", end.own);
            for [x, z] in &LEG[3..] {
                let off = |w: &[Vector3]| {
                    let (dx, dz) = (w[1].x - w[0].x, w[1].z - w[0].z);
                    let f = (((x - w[0].x) * dx + (z - w[0].z) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                    js::hypot(&[w[0].x + f * dx - x, w[0].z + f * dz - z])
                };
                let off = all.windows(2).map(off).fold(f64::INFINITY, js::min);
                assert!(off < 0.3, "{name}: 지도의 {x} {z}에서 {off:.2} m");
            }
            let first = same.get_or_insert_with(|| all.clone());
            assert_eq!(first.len(), all.len(), "{name}");
            let apart = first.iter().zip(&all).map(|(p, q)| p.distance_to(*q)).fold(0., js::max);
            assert!(apart < 0.05, "{name}: 다른 열차의 장면과 {apart:.2} m 다름");
        }
    }
    /// 삼각선은 지도의 마디에서 급행에 접하는 호로 떠나, 크로싱을 지날 때까지 급행과 같은 높이로 간다. 전철기는 모든 열차에 하나다.
    #[test]
    fn the_triangle_leaves_the_express_at_a_switch() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [k1, _] = db.trunk("K1");
        let kit = crate::material::Surfaces::open();
        for c in every_train(&k1) {
            let (name, j) = (format!("{} {}", c.line.code, c.dir), guro_bounds(&c).unwrap());
            let plan = layout(&c, &j);
            let nodes = &plan.roads.iter().find(|r| r.id == LEG_ID).unwrap().nodes;
            let [toe, arc] = leg_toe(&c).unwrap();
            // 거리는 굽이의 안쪽인 완행 하행을 따라 잰다. 거기서 셈한 첨단은 965 m쯤이다(급행을 따라 재면 978 m).
            assert!((957.5..972.5).contains(&toe) && (25. ..37.).contains(&arc), "{name}: {toe:.1} {arc:.1}");
            // 호는 지도에서 급행과 만나는 마디를 가운데에 둔다. 그 마디는 급행의 가운데에서 8 cm 벗어나 1 m쯤 어긋난다.
            let bend = world(START[0]);
            let before = js::hypot(&[nodes[0].p.x - bend.x, nodes[0].p.z - bend.z]);
            assert!(js::abs(before - arc / 2.) < 2., "{name}: 첨단 {toe:.1} m, 호 {arc:.1} m, 마디까지 {before:.1} m");
            assert!(nodes[0].p.distance_to(on_shared_map(&c, 7., toe).unwrap()) < 0.01, "{name}");
            for w in nodes.windows(2).take(30) {
                let normal = *v3(w[0].p.z - w[1].p.z, 0., w[1].p.x - w[0].p.x).normalize();
                let x = js::abs(across(&plan.express, w[1].p, normal).unwrap());
                let run = w[1].own - nodes[0].own;
                let rise = js::abs(w[1].p.y - plan.express[0].y);
                assert!(run > 10. || x < 0.2, "{name}: {run:.1} m에서 벌써 {x:.2} m 옆");
                assert!(x > 1.52 || rise < 0.03, "{name}: {x:.2} m 옆에서 {rise:.2} m 높음");
            }
            for [x, z] in START.map(world).map(|p| [p.x, p.z]) {
                let off = |w: &[Axis]| {
                    let (u, v) = (w[0].p, w[1].p);
                    let (dx, dz) = (v.x - u.x, v.z - u.z);
                    let f = (((x - u.x) * dx + (z - u.z) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                    js::hypot(&[u.x + f * dx - x, u.z + f * dz - z])
                };
                let off = nodes.windows(2).map(off).fold(f64::INFINITY, js::min);
                assert!(off < 0.35, "{name}: 지도의 {x:.1} {z:.1}에서 {off:.2} m");
            }
            let mut boxes = 0;
            for n in 0..(c.length / 60.) as usize {
                let (a, z) = (n as f64 * 60., (n + 1) as f64 * 60.);
                if !(400. ..1700.).contains(&(((a + z) / 2. - j.start) * c.dir)) {
                    continue;
                }
                let home = Home::of(&c, a, z, common);
                let [from, to] = home.span(a, z);
                let Some(fork) = guro_bounds(&home.course).filter(|f| from < f.b && to > f.a) else { continue };
                let b = Batch::new(&home.course, &kit, "");
                leg_start(&b, from, to, &fork, &layout(&home.course, &fork));
                let model = b.finish();
                boxes += model.draws.iter().filter(|d| d.material == Mat::BASE).map(|d| d.instances.len()).sum::<usize>();
            }
            assert_eq!(boxes, 1, "{name}: 전철기");
        }
    }
    /// 갈라지는 동안 삼각선의 노반은 급행의 자갈 밖에서, 침목은 급행의 침목 밖에서 시작한다.
    #[test]
    fn the_bed_of_the_triangle_stays_off_the_express() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [k1, _] = db.trunk("K1");
        let kit = crate::material::Surfaces::open();
        let c = k1;
        let j = guro_bounds(&c).unwrap();
        let plan = layout(&c, &j);
        let road = plan.roads.iter().find(|r| r.id == LEG_ID).unwrap();
        let b = Batch::new(&c, &kit, "");
        draw_roads(&b, j.a, j.b, &j, std::slice::from_ref(road), &plan, None);
        let stone = ballast(&kit);
        let model = b.finish();
        let [toe, _] = leg_toe(&c).unwrap();
        let near = on_shared_map(&c, 7., toe - 30.).unwrap();
        let (mut wrong, mut seen) = (vec![], [0; 2]);
        for d in &model.draws {
            let (kind, room) = if d.material == Mat::SLEEPER {
                (1, 1.17)
            } else if d.material == stone || d.material == Mat::CEMENT {
                (0, 1.8)
            } else {
                continue;
            };
            for i in &d.instances {
                let [across, _, along, at] = i.columns.map(|p| p.map(f64::from));
                if js::hypot(&[at[0] - near.x, at[2] - near.z]) > 50. {
                    continue;
                }
                seen[kind] += 1;
                for (s, k) in [(-0.5, -0.5), (-0.5, 0.5), (0.5, -0.5), (0.5, 0.5)] {
                    let [x, z] = [0, 2].map(|n| at[n] + across[n] * s + along[n] * k);
                    let off = plan.express.windows(2).map(|w| {
                        let (dx, dz) = (w[1].x - w[0].x, w[1].z - w[0].z);
                        let f = (((x - w[0].x) * dx + (z - w[0].z) * dz) / (dx * dx + dz * dz)).clamp(0., 1.);
                        js::hypot(&[w[0].x + f * dx - x, w[0].z + f * dz - z])
                    });
                    let off = off.fold(f64::INFINITY, js::min);
                    if off < room {
                        wrong.push(format!("{x:.1}, {z:.1}: {:?} {off:.2} m", d.material));
                    }
                }
            }
        }
        assert!(seen[0] > 40 && seen[1] > 60, "{seen:?}");
        assert!(wrong.is_empty(), "{wrong:#?}");
    }
    /// 급행과 삼각선의 노반이 벌어진 뒤 고가가 시작할 때까지 그 사이는 급행의 메움이 덮어, 두 벽 사이에 도랑이 없다. 두 선로의
    /// 전주는 겹치지 않는다.
    #[test]
    fn no_ditch_is_left_between_the_express_and_the_triangle() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [k1, _] = db.trunk("K1");
        let kit = crate::material::Surfaces::open();
        for c in [k1.clone(), k1.track.fork.as_ref().unwrap().courses()[0].clone()] {
            let j = guro_bounds(&c).unwrap();
            let plan = layout(&c, &j);
            // 재료가 `key`인 상자들의 가로, 위, 세로와 가운데.
            let boxes = |id: f64, key: Mat| -> Vec<[[f64; 3]; 4]> {
                let road = plan.roads.iter().find(|r| r.id == id).unwrap();
                let b = Batch::new(&c, &kit, "");
                draw_roads(&b, j.a, j.b, &j, std::slice::from_ref(road), &plan, None);
                let model = b.finish();
                let own = model.draws.iter().filter(|d| d.material == key).flat_map(|d| &d.instances);
                own.map(|i| i.columns.map(|p| p.map(f64::from))).collect()
            };
            let fill = boxes(7., ballast(&kit));
            let covered = |p: Vector3| {
                fill.iter().any(|[across, up, along, at]| {
                    let part = |way: &[f64; 3]| ((p.x - at[0]) * way[0] + (p.z - at[2]) * way[2]) / (way[0] * way[0] + way[2] * way[2]);
                    js::abs(part(across)) < 0.51 && js::abs(part(along)) < 0.51 && js::abs(at[1] + up[1] / 2. - p.y + 0.6) < 0.3
                })
            };
            let nodes = &plan.roads.iter().find(|r| r.id == LEG_ID).unwrap().nodes;
            let (mut seen, mut open) = (0, vec![]);
            for w in nodes.windows(2).filter(|w| (w[0].own + w[1].own) / 2. < LIFT) {
                let p = *w[0].p.clone().lerp(w[1].p, 0.5);
                let normal = *v3(w[0].p.z - w[1].p.z, 0., w[1].p.x - w[0].p.x).normalize();
                let x = across(&plan.express, p, normal).unwrap();
                // 삼각선의 벽에서 급행의 벽까지 0.3 m마다.
                for off in js::upto(1.95, js::abs(x) - 1.95, 0.3) {
                    let mut q = *p.clone().add_scaled_vector(normal, js::sign(x) * off);
                    q.y = plan.express[0].y;
                    seen += 1;
                    if !covered(q) {
                        open.push(format!("{:.1}, {:.1}: 삼각선에서 {off:.2} m", q.x, q.z));
                    }
                }
            }
            assert!(seen > 20 && open.is_empty(), "{} {seen}: {open:#?}", c.line.code);
            let masts = |id: f64| boxes(id, Mat::STEEL).into_iter().filter(|m| js::abs(m[1][1] - 6.74) < 0.01).map(|m| m[3]).collect::<Vec<_>>();
            let (own, others) = (masts(LEG_ID), masts(7.));
            let near = own.iter().flat_map(|p| others.iter().map(move |q| js::hypot(&[p[0] - q[0], p[2] - q[2]]))).fold(f64::INFINITY, js::min);
            assert!(own.len() > 4 && others.len() > 4 && near > 2., "{}: 전주 사이 {near:.2} m", c.line.code);
        }
    }
    /// 장면을 짓는 선형이 바뀌는 곳을 지나면서도 삼각선의 마디 사이마다 전선이 꼭 한 벌이다.
    #[test]
    fn the_triangle_is_drawn_once_by_every_train() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [k1, _] = db.trunk("K1");
        let kit = crate::material::Surfaces::open();
        for c in every_train(&k1) {
            let j = guro_bounds(&c).unwrap();
            let plan = layout(&c, &j);
            let mut wires: Vec<[f64; 3]> = vec![];
            for n in 0..(c.length / 60.) as usize {
                let (a, z) = (n as f64 * 60., (n + 1) as f64 * 60.);
                let along = ((a + z) / 2. - j.start) * c.dir;
                if !(400. ..1700.).contains(&along) {
                    continue;
                }
                let home = Home::of(&c, a, z, common);
                let [from, to] = home.span(a, z);
                let Some(fork) = guro_bounds(&home.course) else { continue };
                let plan = layout(&home.course, &fork);
                let b = Batch::new(&home.course, &kit, "");
                let front: Vec<&Road> = plan.roads.iter().filter(|r| r.id == LEG_ID && from < fork.b && to > fork.a).collect();
                front.into_iter().for_each(|r| draw_roads(&b, from, to, &fork, std::slice::from_ref(r), &plan, None));
                guro_viaducts(&b, from, to, &fork);
                let model = b.finish();
                let steel = model.draws.iter().filter(|d| d.material == Mat::STEEL).flat_map(|d| &d.instances);
                wires.extend(steel.map(|i| i.columns[3].map(f64::from)));
            }
            let mut wrong = vec![];
            let nodes = |rows: &[Road], id: f64| rows.iter().find(|r| r.id == id).unwrap().nodes.clone();
            let (near, far) = (nodes(&plan.roads, LEG_ID), nodes(&plan.beyond, 100. + LEG_ID));
            // 끝의 몇 m는 상행과 한 선로다.
            let toe = far[far.len() - 1].own - 10.;
            for w in near.windows(2).chain(far.windows(2).filter(|w| w[1].own < toe)) {
                let p = *w[0].p.clone().lerp(w[1].p, 0.5);
                let on = |q: &&[f64; 3]| js::hypot(&[q[0] - p.x, q[2] - p.z]) < 0.1 && js::abs(q[1] - p.y - 4.6) < 0.02;
                let count = wires.iter().filter(on).count();
                if count != 1 {
                    wrong.push(format!("{:.0}, {:.0}: {count}벌", p.x, p.z));
                }
            }
            assert!(wrong.is_empty(), "{} {}: {wrong:#?}", c.line.code, c.dir);
        }
    }
    /// 상행의 동쪽에 설 전주는 땅에 내려온 삼각선을 비킨다. 30 m마다 서는 자리 가운데 어디에 서든 그렇다.
    #[test]
    fn masts_of_the_up_road_stay_off_the_triangle() {
        use crate::scene::stations::neighbour::mast_beside;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [k1, _] = db.trunk("K1");
        let mut seen = 0;
        for c in every_train(&k1) {
            let start = guro_bounds(&c).unwrap().start;
            for t in js::upto(1290., 1405., 5.) {
                let d = start + t * c.dir;
                let Some(leg) = landed_leg(&c, d) else { continue };
                // 상행은 이 열차의 두 선로 가운데 삼각선에 가까운 쪽이다.
                let gap = gap_at(&c, d);
                let up = if js::abs(leg) < js::abs(leg - gap) { 0. } else { gap };
                let side = js::sign(leg - up);
                let Some(x) = mast_beside(&c, d, &[up], up + side * 2.41, side) else { continue };
                seen += 1;
                assert!(js::abs(x - leg) >= 1.85, "{} {} {t}: 전주 {x:.2}, 삼각선 {leg:.2}, 상행 {up:.2}", c.line.code, c.dir);
            }
        }
        assert!(seen > 15, "{seen}");
    }
    /// 모형이 놓는 두 칸(OSM 311747045, 890924390)은 지도의 측선에서 숨고, 거기서 갈라지는 유치선(311747053, 311747041)은 남는다.
    #[test]
    fn the_stabling_tracks_beside_the_triangle_stay() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [k1, _] = db.trunk("K1");
        for c in every_train(&k1) {
            let hidden = |[a, b]: [Pair; 2]| guro_right_of_way(&c, (a[0] + b[0]) / 2., (a[1] + b[1]) / 2.);
            assert!(hidden([LEG[2], LEG[3]]) && hidden([LEG[3], LEG[4]]), "{}", c.line.code);
            for row in [[STABLING[0], STABLING[1]], [STABLING[1], STABLING[2]], [STABLING[1], [-8695.7, 8225.8]]] {
                assert!(!hidden(row), "{} {row:?}", c.line.code);
            }
        }
    }
    /// 두 상행의 고가는 어느 열차의 장면에서도 같은 자리에서 끝난다.
    #[test]
    fn the_viaducts_of_the_up_roads_end_at_one_place() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let [k1, _] = db.trunk("K1");
        let courses = k1.track.fork.as_ref().unwrap().courses();
        for id in [0., 4.] {
            let mut ends = vec![];
            for c in &courses[..3] {
                let j = guro_bounds(c).unwrap();
                let plan = layout(c, &j);
                let nodes = |of: f64| plan.roads.iter().chain(&plan.beyond).filter(move |r| r.id == of).flat_map(|r| r.nodes.windows(2));
                let high = |w: &&[Axis], of: f64| guro_upper_road(of, (w[0].own + w[1].own) / 2.);
                let near = nodes(id).filter(|w| high(w, id) && !plan.retold(id, (w[0].t + w[1].t) / 2.));
                let far = nodes(100. + id).filter(|w| high(w, 100. + id));
                ends.push(near.chain(far).last().unwrap()[1].p);
            }
            for p in &ends {
                let off = js::hypot(&[p.x - ends[0].x, p.z - ends[0].z]);
                assert!(off < 5.5, "{id}번의 고가가 장면마다 {off:.1} m 다른 자리에서 끝남");
            }
            assert_eq!(ends.len(), 3);
        }
    }
}
