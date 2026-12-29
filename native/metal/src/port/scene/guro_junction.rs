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
use crate::scene::guro_links::{LAP, TIE, exposed, guro_links, lead_level, link_nodes};
use crate::scene::guro_yard::{guro_layout, guro_mapped_yard, guro_player, guro_station, GURO_OFFSETS};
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
type Pair = [f64; 2];
const DEPOT_END: f64 = 740.;
/// Where the two depot roads run into the mapped tracks of the yard:
/// OSM 311725619 and 311725692 in world coordinates.
const DEPOT: [(f64, Pair); 2] = [(6., [-8815.2, 7573.2]), (11., [-8811.5, 7572.8])];
/// Middles of the near half of the scissors between the two, whose far half
/// is mapped yard as well.
const DEPOT_SCISSORS: [Pair; 2] = [[-8814.55, 7567.15], [-8812.5, 7567.1]];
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
pub fn guro_right_of_way(c: &Course, x: f64, z: f64) -> bool {
    if guro_station(c).is_none() || DEPOT_SCISSORS.iter().any(|p| js::hypot(&[p[0] - x, p[1] - z]) < 0.4) {
        return false;
    }
    if guro_mapped_yard(c, x, z) {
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
            let forked = trunk_of(c).is_some_and(|t| t.track.fork.is_some());
            if id == MATES[player as usize] && id != 3. && id != 1. && !forked {
                let at = start + t * dir;
                let mate = c.place(at, gap_at(c, at) * c.layout_sign(at), 0.);
                place.lerp(v3(mate.x, place.y, mate.z), smoothstep(890., 1100., t));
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
    let world = |[u, q]: Pair| v3(-8460.7 - 0.663 * u - 0.748 * q, 0., 6938.5 + 0.748 * u - 0.663 * q);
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
    roads.push(Road { id: ATLAS.len() as f64, nodes });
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
    let forked = trunk_of(c).is_some_and(|t| t.track.fork.is_some());
    let beyond: Vec<Road> = match low_road(player) {
        false => vec![],
        true if forked => {
            let rest = |id: f64| Road { id: 100. + id, nodes: run_on(c, j, id, |t| position(id, t)) };
            [0., 2., 4., 8.].into_iter().filter(|id| *id != player).map(rest).filter(|r| r.nodes.len() > 1).collect()
        }
        true => BEYOND.iter().map(carry_on).collect(),
    };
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
    let mut plan = Plan { roads, beyond, cells };
    for (n, p) in link_nodes(&plan, c, start).into_iter().enumerate() {
        plan.cells.entry(key(p)).or_default().push((-2. - n as f64, p));
    }
    plan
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
        t > RETOLD && self.beyond.iter().any(|r| r.id == 100. + id && r.nodes[0].t < 1000.)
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
    guro_bounds(c).is_none_or(|j| layout(c, &j).clear(p, p.y, p.y + height + DECK, radius, -1.))
}

pub fn layout(c: &Course, j: &Junction) -> Arc<Plan> {
    c.memo.get(|| build(c, j))
}
pub use layout as guro_junction_layout;

/// 선로 `id`가 그 선로의 거리 `t`에서 고가 위에 있는가.
pub fn guro_upper_road(id: f64, t: f64) -> bool {
    // 두 상행의 다리(OSM 311725639, 311725637)는 790 m와 730 m쯤에서 끝난다. 레일의 높이는 추정이라 거기서 아직 땅보다
    // 높으므로, 땅에 내려온 데부터 자갈 노반으로 짓는다.
    let landed = |road: f64| road == 0. && t > 1030. || road == 4. && t > 773.;
    if id >= 100. {
        return t < DECK_END && !landed(id - 100.);
    }
    if landed(id) {
        return false;
    }
    (id == 0. || id == 2. || id == 4.) && t > 262. || id == 3. && t > 620. || id == 8. && t > 515. || id == ATLAS.len() as f64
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
        // 고가 기둥 바로 옆에 전주가 붙는 자리에서는 9 m 안에서 앞뒤로 비켜 세운다. 상판이 높으면
        // 기둥에 가로대를 단다.
        let at = |d: f64, s: f64| b.coord(d, s * 2.43, 0.);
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
        let free = |s: &f64| clear(b.coord(d, s * 2.43, 0.), p.y - 0.56, p.y + 6.5, 0.21, -1.);
        let open = |s: &f64| free(s) && plan.near_pier(b.coord(d, s * 2.43, 0.), 4.).is_none();
        let hangs = |s: &f64| free(s) && plan.near_pier(b.coord(d, s * 2.43, 0.), 4.).is_some_and(|q| q.y - 1.9 > p.y + 6.7);
        let pick = |f: &dyn Fn(&f64) -> bool| [-1., 1.].into_iter().find(f);
        let side = pick(&open).or_else(|| pick(&hangs)).or_else(|| pick(&free));
        if under && side.is_none() {
            suspension(b, d, 0., 1., 6.7, None);
            return;
        }
        let Some(side) = side else { return };
        let post = side * 2.43;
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
        b.box_(Mat::STEEL, d, post * 0.36, 6.44, 3.27, 0.14, 0.17, 0x929593);
        b.rod(Mat::STEEL, b.coord(d, post, 5.41), b.coord(d, post * 0.6, 6.44), 0.035, 0x858580, 0.);
        suspension(b, d, 0., side, 6.4, None);
    });
    let laid = laid_mate(c, a, z, j, &plan);
    if laid.is_some() {
        b.raised((BESIDE, |c, _, d| c.beside(d)), || rails(b, a, z, true, 0, None));
    }
    draw_roads(b, a, z, j, &plan.roads, &plan, laid);
    guro_links(b, a, z);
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
            let whole = id == ATLAS.len() as f64;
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
            // Across to the road it runs into, and one set of rails there.
            let mate = twin(id).map(|m| plan.at(m, t).sub(at(0.5, 0., 0.)).dot(normal)).filter(|x| js::abs(*x) < 2. * TIE);
            if mate.is_some_and(|x| js::abs(x) < 0.05) {
                continue;
            }
            // All rails go on to the end of the stretch, as those of the links
            // do, and meet the next one there. The rest belongs to the stretch that
            // holds its middle.
            if bare {
                let [f, g] = part.map(|t| (t - first.t) / (last.t - first.t));
                for x in [-gauge, gauge] {
                    if !WEB_LOOK {
                        beside::rail(b, at(f, x, 0.), at(g, x, 0.));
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
            let (key, girder, flange) = if concrete { (Mat::CEMENT, 0xa3a099, 0x96938c) } else { (Mat::PAINT, STEEL, EDGE) };
            // The deck ends short of the trains on a lower road close by, and so does the bed of a
            // road that has come down to the ground but still lies higher than the mains beside it.
            // The other road closes in along the five metres, so both ends count, with the
            // half of a pier head that stands out behind the first.
            let room = |s: f64| [-0.2, 0.5, 1.].map(|f| plan.room(id, at(f, 0., 0.), normal, s)).into_iter().fold(f64::INFINITY, js::min);
            let half = if c.line.shared { [room(-1.), room(1.)] } else { [f64::INFINITY; 2] };
            let within = |own: f64| half.map(|x| js::min(own, x));
            // 이웃과 침목을 나누지 않고 자갈의 폭이 다 들면 본선과 같은 단면이다.
            let full = !WEB_LOOK && bare && mate.is_none() && half.iter().all(|x| *x >= beside::HALF);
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
                let [left, right] = within(1.745);
                let (level, pitch) = if WEB_LOOK { (-0.345, 0.74) } else { (-0.288, 0.625) };
                slab(stone, (right - left) / 2., level, left + right, 0.18, 0xb6ada1);
                let n = js::ceil(length / pitch);
                for k in js::range(0., n) {
                    let f = (k + 0.5) / n;
                    for [u, v] in exposed([-1.19, 1.19], mate.as_slice()) {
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
                if i % 6. == 1. && !(terminal && WIRE_ENDS.contains(&first.t)) {
                    if let Some(s) = [1., -1.].into_iter().find(|k| clear(at(0., 2.34 * k, 0.), u.y - 0.4, u.y + 6.28, 0.2, -1.))
                    {
                        let post = at(0., s * 2.34, 0.);
                        b.block(Mat::STEEL, post.x, post.y + 2.97, post.z, 0.18, 6.74, 0.18, 0x89918e, 0.);
                        beam(at(0., s * 2.34, 6.19), at(0., -s * 0.41, 6.19), Mat::STEEL, 0.115, 0.156, 0x89918e, 0.);
                        b.rod(Mat::STEEL, at(0., 0., 6.19), at(0., 0., 5.69), 0.049, 0x5c4940, 0.);
                    }
                }
            }
            if !high {
                let ([l, r], [left, right]) = (within(1.97), within(1.9));
                slab(stone, (r - l) / 2., -0.73, l + r, 0.6, 0xa59d8d);
                slab(Mat::CEMENT, (right - left) / 2., -3.78, left + right, 5.5, 0xb7b6b0);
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
            let wide = within(2.09);
            slab(Mat::CEMENT, (wide[1] - wide[0]) / 2., -0.655, wide[0] + wide[1], 0.487, 0xb0aba1);
            for (s, wide) in [(-1., wide[0]), (1., wide[1])] {
                slab(key, s * js::min(1.52, wide - 0.215), -1.11, 0.43, 1.09, girder);
                slab(key, s * js::min(1.52, wide - 0.355), -1.65, 0.71, 0.095, flange);
                let x = s * 2.02;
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
    /// 구로삼각선은 급행에서 갈라져 상행에 닿을 때까지 모든 마디 사이에 상판이 하나씩 있다. 거리가 거꾸로 가는 앞의 300 m도 그렇다.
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
            for w in road.nodes.windows(2) {
                let p = *w[0].p.clone().lerp(w[1].p, 0.5);
                let on = |q: &&[f64; 3]| js::hypot(&[q[0] - p.x, q[2] - p.z]) < 0.8 && js::abs(q[1] - p.y + 0.655) < 0.02;
                let count = decks.iter().filter(on).count();
                if count != 1 {
                    bare.push(format!("{:.0}, {:.0}: 상판 {count}개", p.x, p.z));
                }
            }
            assert!(road.nodes.len() > 150 && bare.is_empty(), "{} {}: {bare:#?}", c.line.code, road.nodes.len());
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
