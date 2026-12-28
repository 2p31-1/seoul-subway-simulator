//! src/seoul/rail-map.ts
//!
//! One map of the rails. A road is a line of points in world coordinates,
//! from north to south, and belongs to no service. A service lists the roads
//! it runs over, and takes the roads beside it from the same place. Made by
//! scripts/seoul/rail-map.mjs and gwangmyeong-yard.py, see docs/rail-map.md.
use super::network::{Legs, XY};
use crate::course::Course;
use crate::js;
use crate::lines::{Dir, mix};
use crate::scene::way::{far_siding_at, gap_at, siding_at};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Map {
    /// x, z and rail level of every point.
    roads: HashMap<String, Vec<[f64; 3]>>,
    /// Levels at the grade changes of a road, by point.
    grades: HashMap<String, Vec<(usize, f64)>>,
    /// The point where a road enters its tunnel.
    mouths: HashMap<String, usize>,
}
static MAP: LazyLock<Map> = LazyLock::new(|| {
    let mut map: Map = serde_json::from_str(include_str!("../data/rail-map.json")).expect("rail-map.json");
    for (name, on) in CARRIED {
        for on in on {
            let road = laid_on(&map.roads[name], &map.roads[*on]);
            map.roads.insert(name.into(), road);
        }
    }
    map
});
/// 광명셔틀이 금천구청 남쪽에서 건넘선 사이에 그대로 달리는 1호선과 경부 본선의 선로. 하행이 완행 선로를 떠나는
/// 자리는 map/mod.rs의 줄이 맞춘다.
const CARRIED: [(&str, &[&str]); 2] =
    [("gwangmyeong-down", &["gyeongbu-main-down"]), ("gwangmyeong-up", &["gyeongbu-local-up", "gyeongbu-main-up"])];
/// 자료의 셔틀 선로는 따로 다듬은 것이라, 갈라지기 앞에서 반대쪽으로 5 cm까지 불룩하다. 그만큼은 `on`에 붙이고, 붙인
/// 자리와 건넘선이 꺾이지 않게 이웃 점과 한 번 고른다.
fn laid_on(road: &[[f64; 3]], on: &[[f64; 3]]) -> Vec<[f64; 3]> {
    const BULGE: [f64; 2] = [0.05, 0.1];
    const NEAR: f64 = 1.;
    // 더 남쪽에서 셔틀이 위아래로 엇갈려 지나는 선로는 뺀다.
    const LEVEL: f64 = 1.;
    // 선로에서 벗어난 거리와 그 방향.
    let off = |p: &[f64; 3]| {
        let feet = on.windows(2).filter_map(|w| {
            let (u, v) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            let long = js::hypot(&[u, v]);
            let (x, z) = (p[0] - w[0][0], p[1] - w[0][1]);
            let t = (x * u + z * v) / (long * long);
            let level = (w[0][2] - p[2]).abs() < LEVEL;
            (level && (-0.01..=1.01).contains(&t)).then_some(((z * u - x * v) / long, [-v / long, u / long]))
        });
        feet.min_by(|a, b| a.0.abs().total_cmp(&b.0.abs()))
    };
    let at: Vec<_> = road.iter().map(off).collect();
    let flat = |x: f64| x * crate::lines::smoothstep(BULGE[0], BULGE[1], x.abs());
    let level = |i: usize| at[i].map(|(x, _)| flat(x));
    let mut out = road.to_vec();
    for i in 1..road.len() - 1 {
        let Some((x, [nx, nz])) = at[i].filter(|(x, _)| x.abs() < NEAR) else { continue };
        let (Some(a), Some(b), Some(z)) = (level(i - 1), level(i), level(i + 1)) else { continue };
        let by = (a + 2. * b + z) / 4. - x;
        out[i][0] += nx * by;
        out[i][1] += nz * by;
    }
    out
}

/// x, z and rail level along a road, from north to south.
pub fn road_points(name: &str) -> &'static [[f64; 3]] {
    &MAP.roads[name]
}

/// The part of a track that runs over roads of the map.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rails {
    pub from: f64,
    pub to: f64,
    /// Distance and rail level.
    pub level: Vec<[f64; 2]>,
}

/// The shuttle's last leg, on the outside of Geumcheon-gu Office, over the
/// crossover south of it, the Gyeongbu main and the Siheung link.
pub fn mapped_roads(key: &str, dir: Dir) -> Option<&'static str> {
    (key == "K1G").then_some(if dir == 1. { "gwangmyeong-down" } else { "gwangmyeong-up" })
}
/// Replace the legs between two stops by the roads of the map.
pub fn over_roads(key: &str, forward: &mut Legs, back: &mut Legs) {
    let (Some(down), Some(up)) = (mapped_roads(key, 1.), mapped_roads(key, -1.)) else { return };
    let plan = |name: &str| MAP.roads[name].iter().map(|&[x, z, _]| -> XY { [x, z] });
    let ends = |leg: &[XY]| (leg[0], *leg.last().unwrap());
    let last = forward.last_mut().expect("no legs");
    let (a, z) = ends(last);
    *last = std::iter::once(a).chain(plan(down)).chain([z]).collect();
    let (a, z) = ends(&back[0]);
    back[0] = std::iter::once(a).chain(plan(up).rev()).chain([z]).collect();
}
/// Rail levels along the mapped part of a path. Its grades and its tunnel
/// mouth replace the generic ones between the two stations.
pub fn fit_roads(key: &str, dir: Dir, path: &[[f64; 3]], profile: &mut Vec<[f64; 3]>, zones: &mut [[f64; 3]]) -> Option<Rails> {
    let name = mapped_roads(key, dir)?;
    let road = &MAP.roads[name];
    let n = road.len();
    let turn = |i: usize| if dir == 1. { i } else { n - 1 - i };
    let [x, z, _] = road[turn(0)];
    let at = path.iter().position(|p| p[0] == x && p[1] == z).expect("the path leaves the map");
    let level: Vec<[f64; 2]> = (0..n).map(|i| [path[at + i][2], road[turn(i)][2]]).collect();
    let (from, to) = (level[0][0], level[n - 1][0]);
    // Stations have a length and keep their level.
    profile.retain(|p| !(p[0] > from && p[0] < to && p[2] == 0.));
    zones.iter_mut().find(|z| z[0] > from && z[0] < to).expect("no tunnel mouth")[0] = level[turn(MAP.mouths[name])][0];
    Some(Rails { from, to, level })
}

/// The grades of the map, once those of the other legs are bounded.
pub fn grade_roads(key: &str, dir: Dir, rails: &Rails, profile: &mut Vec<[f64; 3]>) {
    let Some(name) = mapped_roads(key, dir) else { return };
    let n = rails.level.len();
    let at = |i: usize| rails.level[if dir == 1. { i } else { n - 1 - i }][0];
    profile.extend(MAP.grades[name].iter().map(|&(i, y)| [at(i), y, 0.]));
    js::sort_by(profile, |a, b| a[0] - b[0]);
}

const STEP: f64 = 2.;
/// A road beside the train: its offset in the layout and its level above the
/// player's rails, on a grid of 2 m between two distances.
struct Beside {
    first: f64,
    x: Vec<f64>,
    y: Vec<f64>,
}
/// `layout`이면 배치의 좌표로, 아니면 땅에서 잰 거리로 적는다.
fn beside(c: &Course, name: &str, a: f64, z: f64, layout: bool) -> Beside {
    let mut road = on_line_one(c, name).unwrap_or_else(|| MAP.roads[name].clone());
    if c.dir != 1. {
        road.reverse();
    }
    let first = js::floor(a / STEP);
    let n = (js::ceil(z / STEP) - first + 1.) as usize;
    let (mut x, mut y) = (vec![f64::NAN; n], vec![f64::NAN; n]);
    let mut j = 1;
    for i in 0..n {
        let d = (first + i as f64) * STEP;
        let p = c.frame(d);
        let along = |q: [f64; 3]| (q[0] - p.x) * p.dx + (q[1] - p.z) * p.dz;
        while j < road.len() && along(road[j]) < 0. {
            j += 1;
        }
        if j == road.len() {
            break;
        }
        let (q, r) = (road[j - 1], road[j]);
        let (u, v) = (along(q), along(r));
        if u > 0. {
            continue;
        }
        let t = u / (u - v);
        let (px, pz) = (mix(q[0], r[0], t), mix(q[1], r[1], t));
        let right = (pz - p.z) * p.dx - (px - p.x) * p.dz;
        x[i] = if layout { p.flat(right) } else { right } * c.layout_sign(d);
        y[i] = mix(q[2], r[2], t) - p.y;
    }
    Beside { first, x, y }
}

/// The four roads of Line 1 and the Gyeongbu main, from the west.
const GYEONGBU: [&str; 4] = ["gyeongbu-local-down", "gyeongbu-main-down", "gyeongbu-main-up", "gyeongbu-local-up"];
/// How far past Geumcheon-gu Office the four roads are those of the map.
pub const GYEONGBU_ENDS: [f64; 2] = [GATE, 1500.];
/// Where the shuttle parts from Line 1 there.
pub const GATE: f64 = 118.;
/// A road of the map as the trains of Line 1 on the shared map run over it. The
/// shuttle draws it there, so that both see the same rails.
fn on_line_one(c: &Course, name: &str) -> Option<Vec<[f64; 3]>> {
    let k = GYEONGBU.iter().position(|n| *n == name).filter(|_| c.line.code == "K1G")?;
    let home = c.track.lane.as_ref().map_or(c, |lane| &lane.course);
    let o = home.track.others.as_ref()?.courses().iter().find(|o| o.line.code == "K1S")?;
    let st = o.stations.iter().find(|s| s.stop.code == "P144")?.d;
    let point = |t: f64| {
        let d = st + t;
        let x = [0., siding_at(o, d), far_siding_at(o, d), gap_at(o, d)][k];
        let p = o.place(d, x * o.layout_sign(d), if k == 3 { o.beside(d) } else { 0. });
        [p.x, p.z, p.y]
    };
    Some(js::through(60., GYEONGBU_ENDS[1], 2.).into_iter().map(point).collect())
}
/// Whether the shuttle reads them from there.
pub fn shares_line_one(c: &Course) -> bool {
    struct Shares(bool);
    c.memo.peek(|| Shares(on_line_one(c, GYEONGBU[0]).is_some())).0
}
/// The other three roads beside the down road of Line 1.
pub fn beside_line_one(c: &Course, t: f64, d: f64) -> Option<[f64; 3]> {
    // 배치의 값을 정하는 데 쓴다. 거기서 제 중심선으로는 옮김이 데려가므로 땅에서 잰 거리 그대로다.
    struct Lines([Beside; 3]);
    let [a, z] = GYEONGBU_ENDS;
    if t < a || t > z {
        return None;
    }
    let rows = c.memo.peek(|| Lines([1, 2, 3].map(|k| beside(c, GYEONGBU[k], d - t + a - 10., d - t + z + 10., false))));
    let x = [0, 1, 2].map(|k| at(&rows.0[k], &rows.0[k].x, d));
    x.iter().all(|x| x.is_finite()).then_some(x)
}
/// Where the scenery beside the shuttle follows the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    /// Distances between which the roads come from the map.
    pub a: f64,
    pub z: f64,
    end: f64,
    dir: Dir,
    /// By `Beside` road: the pair of Line 1 and the Gyeongbu main from the
    /// player's side across, and the opposite road of the shuttle.
    names: [&'static str; 5],
}
/// The opposite road of the shuttle.
pub const BACK: usize = 4;
impl Section {
    /// Metres from the platforms of Geumcheon-gu Office, which keep the
    /// layout of the station.
    pub fn out(&self, d: f64) -> f64 {
        (d - self.end) * self.dir
    }
}
pub fn rail_section(c: &Course) -> Option<&Section> {
    struct Known(Option<Section>);
    let find = || {
        let back = mapped_roads(&c.line.code, -c.dir)?;
        let rails = c.track.rails.as_ref()?;
        let st = c.stations.iter().find(|s| s.stop.code == "P144").expect("no Geumcheon-gu Office");
        // Both roads begin a few metres past the platforms.
        let end = st.d + c.dir * if shares_line_one(c) { GATE } else { st.half + 20. };
        let far = if c.dir == 1. { rails.to } else { rails.from };
        let [out, main, inner, far_side] = GYEONGBU;
        let mut names = [out, main, inner, far_side, back];
        if c.dir != 1. {
            names[..4].reverse();
        }
        Some(Section { a: js::min(end, far), z: js::max(end, far), end, dir: c.dir, names })
    };
    c.memo.peek(|| Known(find())).0.as_ref()
}
fn read(c: &Course, road: usize, d: f64, row: impl Fn(&Beside) -> &[f64]) -> f64 {
    struct Lines([Beside; 5]);
    let Some(s) = rail_section(c) else { return f64::NAN };
    let b = &c.memo.peek(|| Lines(s.names.map(|name| beside(c, name, s.a, s.z, true)))).0[road];
    at(b, row(b), d)
}
fn at(b: &Beside, row: &[f64], d: f64) -> f64 {
    let t = d / STEP - b.first;
    let i = js::max(0., js::min((row.len() - 2) as f64, js::floor(t)));
    mix(row[i as usize], row[i as usize + 1], t - i)
}
/// Offset of a road of the section at d, or NaN past its end.
pub fn road_offset(c: &Course, road: usize, d: f64) -> f64 {
    read(c, road, d, |b| &b.x)
}
/// Its rails above the player's.
pub fn road_rise(c: &Course, road: usize, d: f64) -> f64 {
    read(c, road, d, |b| &b.y)
}
