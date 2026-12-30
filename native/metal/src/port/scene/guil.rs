//! src/scene/guil.ts
use super::platform_details::platform_details;
use super::station_survey::{Survey, station_survey};
use crate::canvas::{canvas_map, css, Align, Font, Pen, Stack};
use crate::course::{Course, Platform};
use crate::geom::{v3, BoxGeometry, Geometry, Matrix4, Vector3};
use crate::js;
use crate::lines::smoothstep;
use crate::material::{mat, Mat, WEB_LOOK};
use crate::scene::ballast::beside::{self, Edge};
use crate::scene::gates::Gates;
use crate::scene::geometry::{random, Batch, HALF, P, PI, WHITE};
use crate::scene::open_station::station_doors;
use crate::scene::signs::Signs;
use crate::scene::track_boards::hang_boards_of;
use crate::scene::verge::{Barrier, barriers, foot_face};
use crate::scene::way::{gap_at, siding_at};
use crate::seoul::map::l1::{fast, reference};
use crate::seoul::trunk::beside_view;
use std::sync::{Arc, LazyLock};

const SANS: Stack = &["sans-serif"];

// OSM ways 311725617, 311725621, 311725620, 311725670, south to north.
// Indices 0..3 correspond to platforms 4..1, independently of direction.
// The Incheon local crosses over the express pair on the Guro approach.
pub const CENTRES: [f64; 4] = [0., 5.1, 15.6, 20.4];
const APPROACH: [f64; 4] = [0., -7.5, -2.5, 9.4];
/// 바깥 선로의 가운데에서 난간의 가운데까지. 턱의 안쪽 면은 2.485 m로, 다른 고가의 턱(2.48 m)과 같다. 열차의 자리는 2.35 m다
/// (`off_tracks::ROOM`). 구일의 난간을 가까이서 찍은 사진이 없어 거리는 추정이다.
pub const RAILING: f64 = if WEB_LOOK { 2.03 } else { 2.58 };
/// 선로마다 놓는 바닥판의 반너비와, 난간이 서는 쪽의 가장자리. 다른 고가의 난간 바깥 면(`chowol_viaduct::RAILING`)과 같다.
pub const DECK: [f64; 2] = [2.04, 2.78];
/// 바깥 선로의 가운데에서 난간 뒤의 전주까지.
pub const MAST: f64 = if WEB_LOOK { 2.46 } else { 2.94 };
fn index(c: &Course, st: &Platform) -> f64 {
    if st.side == 1. {
        if c.dir == 1. {
            1.
        } else {
            2.
        }
    } else {
        if c.dir == 1. {
            0.
        } else {
            3.
        }
    }
}
#[derive(Clone, Copy)]
pub struct Guil<'a> {
    pub a: f64,
    pub b: f64,
    pub st: &'a Platform,
    pub entry: f64,
    pub active: f64,
}
pub fn guil_limits(c: &Course) -> Option<Guil<'_>> {
    if &*c.line.code != "K1" {
        return None;
    }
    let st = c.stations.iter().find(|p| &*p.stop.code == "142")?;
    let guro = c.stations.iter().find(|p| &*p.stop.code == "141")?;
    let entry = guro.d + c.dir * 1100.;
    let exit = st.d + c.dir * 855.;
    Some(Guil { a: js::min(entry, exit), b: js::max(entry, exit), st, entry, active: index(c, st) })
}

/// 난간 뒤의 표지가 전주와 그 밑의 턱을 비켜 설 자리. 전주는 역에서 15 m, 그다음부터 30 m마다 선다(`guil_track`).
pub fn off_masts(g: &Guil, d: f64) -> f64 {
    const KEEP: f64 = 0.8;
    let u = d - g.st.d - 15.;
    let near = u - js::round(u / 30.) * 30.;
    if js::abs(near) < KEEP { d + (if near < 0. { -1. } else { 1. }) * (KEEP - js::abs(near)) } else { d }
}

/// Lateral offset and height of a road.
#[derive(Clone, Copy, Debug)]
pub struct Offset {
    pub x: f64,
    pub y: f64,
}
/// The four roads of the reference course as this one sees them, from the road
/// to Incheon on. `None` for a course with an alignment of its own.
fn guil_roads(c: &Course, d: f64) -> Option<[f64; 4]> {
    if let Some(lane) = &c.track.lane {
        let (map, d) = (&lane.course, lane.reference(d));
        let gap = gap_at(map, d);
        return Some(guil_roads(map, d)?.map(|x| gap - x));
    }
    if let Some((trunk, at, own)) = beside_view(c, d) {
        return Some(guil_roads(trunk, at)?.map(|x| x - own));
    }
    let [down, up] = reference(c).then(|| fast(c, d))?;
    Some([0., down, up, gap_at(c, d)])
}
/// 낮은 세 선로가 고가의 하행보다 얼마나 낮은가. 줄기의 상행 높이에서 읽는다.
fn low_roads(c: &Course, d: f64) -> Option<f64> {
    if let Some(lane) = &c.track.lane {
        return low_roads(&lane.course, lane.reference(d));
    }
    if let Some((trunk, at, _)) = beside_view(c, d) {
        return low_roads(trunk, at);
    }
    reference(c).then(|| -c.beside(d))
}
/// The four roads of the Gyeongin Line anywhere on its map, in the order of `CENTRES`,
/// with the heights of their rails above those of this one. `None` without the map.
pub fn gyeongin_axes(c: &Course, d: f64) -> Option<[Offset; 4]> {
    let (roads, level) = (guil_roads(c, d)?, low_roads(c, d)?);
    let high = |i: usize| if i == 0 { level } else { 0. };
    let own = (0..4).min_by(|a, b| roads[*a].abs().total_cmp(&roads[*b].abs()))?;
    Some(std::array::from_fn(|i| Offset { x: roads[i], y: high(i) - high(own) }))
}
pub fn guil_axis(c: &Course, g: &Guil, d: f64, i: f64) -> Offset {
    let t = (d - g.st.d) * c.dir;
    let fade = smoothstep(105., js::abs(g.st.d - g.entry), -t);
    // 한 지도에서는 낮은 세 선로가 상행이 달리는 높이에 있다.
    let level = low_roads(c, d).unwrap_or_else(|| 8.8 * (1. - smoothstep(500., 855., t)));
    let y = ((if i == 0. { 1. } else { 0. }) - (if g.active == 0. { 1. } else { 0. })) * level;
    if let Some(roads) = guil_roads(c, d) {
        return Offset { x: roads[i as usize], y };
    }
    let centre = |j: f64| CENTRES[j as usize] + fade * (APPROACH[j as usize] - CENTRES[j as usize]);
    let mut x = c.dir * (centre(i) - centre(g.active));
    if t > 160. {
        let gap = gap_at(c, d);
        let s = siding_at(c, d);
        let other = if c.dir == 1. { i } else { 3. - i };
        let target = if g.active == 0. || g.active == 3. { [0., s, gap - s, gap] } else { [s, 0., gap, gap - s] };
        x += (target[other as usize] - x) * smoothstep(160., 705., t);
    }
    Offset { x, y }
}

// Orient a rectangular cross-section to both the grade and the local
// tangent. The other three roads can have a different grade from the cab.
static BEAM_SHAPE: LazyLock<Arc<Geometry>> = LazyLock::new(|| Arc::new(BoxGeometry(&[]).bound()));
fn beam(b: &Batch, key: Mat, a: Vector3, z: Vector3, width: f64, height: f64, color: u32) {
    let mut axis = *z.clone().sub(a);
    let length = axis.length();
    axis.normalize();
    let across = *v3(axis.z, 0., -axis.x).normalize();
    let mut basis = *Matrix4::new().make_basis(across, *Vector3::default().cross_vectors(axis, across), axis);
    let middle = *a.clone().lerp(z, 0.5);
    basis.scale(v3(width, height, length + 0.02)).set_position(middle.x, middle.y, middle.z);
    b.add(&BEAM_SHAPE, key, &basis, color);
}

/// 첫 교각의 두 기둥이 서는 자리(땅의 좌표, 왼쪽과 오른쪽). `roads`의 첫째가 고가의 완행 하행이고 나머지는 밑의 세 선로다. 기둥은 받치는
/// 고가의 양쪽에 서고, 밑의 선로에 닿으면 그 선로 너머로 비킨다. 급행 상행과 완행 상행은 여기서 11 m와 16 m 옆이라 보가 넘을 까닭이
/// 없는데, 네 선로를 모두 넘기면 24 m의 보가 오른쪽 선로들 위에 걸렸다. 이 자리를 찍은 사진이 없어 기둥의 꼴과 자리는 추정이다.
fn portal(roads: [f64; 4]) -> [f64; 2] {
    /// 선로에서 기둥의 가운데까지.
    const NEED: f64 = 3.85;
    [-1., 1.].map(|way| {
        let mut x = roads[0] + way * NEED;
        // 한 선로를 비킨 자리가 다음 선로에 닿을 수 있다.
        for r in [&roads[1..]; 3].into_iter().flatten() {
            if js::abs(r - x) < NEED - 1e-6 {
                x = r + way * NEED;
            }
        }
        x
    })
}
/// 고가의 끝 `end`에서 `side` 쪽으로 이어지는 표의 벽의 가운데. 없으면 None.
fn wall_beyond(c: &Course, end: f64, side: f64) -> Option<f64> {
    /// `foot_face`가 주는 면에서 벽의 가운데까지.
    const KERB: f64 = 0.17;
    if WEB_LOOK {
        return None;
    }
    let meets = |r: &Barrier| (r.side == 0. || r.side == side) && js::min(js::abs(r.first - end), js::abs(r.last - end)) < 0.05;
    let run = barriers(c, end - 0.1, end + 0.1).into_iter().find(meets)?;
    foot_face(c, &run, side, end, 0.).map(|x| x + side * KERB)
}
pub fn guil_track(b: &Batch, a: f64, z: f64, g: &Guil) {
    let c = &b.course;
    let n = js::ceil((z - a) / 5.);
    for i in (0..4).map(f64::from) {
        let at = |d: f64, x: f64, y: f64| {
            let q = guil_axis(c, g, d, i);
            b.coord(d, q.x + x, q.y + y)
        };
        let elevated = i == 0.;
        // 난간이 서는 쪽. 가운데의 두 선로에는 난간이 없다.
        let out = if elevated { -c.dir } else { c.dir };
        for j in js::range(0., n) {
            let s = a + (z - a) * j / n;
            let t = a + (z - a) * (j + 1.) / n;
            let slab = |key: Mat, x: f64, y: f64, w: f64, h: f64, color: u32| beam(b, key, at(s, x, y), at(t, x, y), w, h, color);
            // 승강장의 옆에는 난간이 없고, 바닥판이 승강장의 몸통에 닿는다.
            let railed = !WEB_LOOK && (i == 0. || i == 3.) && js::abs((s + t) / 2. - g.st.d) > g.st.half;
            let edge = if railed { DECK[1] } else { DECK[0] };
            slab(Mat::CEMENT, out * (edge - DECK[0]) / 2., -0.85, DECK[0] + edge, 1.02, 0x92918e);
            slab(Mat::PAINT, 0., -1.56, 3.6, 0.47, if elevated { 0x729394 } else { 0x6d7379 });
            if i == g.active {
                continue;
            }
            if !WEB_LOOK {
                let g = c.line.train.gauge / 2. + 0.0335;
                let ends = [s, t].map(|d| [-g, g].map(|x| at(d, x, 0.)));
                beside::piece(b, ends[0], ends[1], [Edge::Deck; 2]);
                for y in [5.2, 6.02] {
                    slab(Mat::STEEL, 0., y, 0.024, 0.028, 0x57585a);
                }
                continue;
            }
            slab(Mat::STONE, 0., -0.37, 3.38, 0.19, 0x817971);
            for side in [-1., 1.] {
                let x = side * (c.line.train.gauge + 0.067) * 0.5;
                slab(Mat::GRIME, x, -0.095, 0.079, 0.135, 0x6c4531);
                slab(Mat::CHROME, x, -0.02, 0.067, 0.04, 0xdadada);
            }
            for y in [5.2, 6.02] {
                slab(Mat::STEEL, 0., y, 0.024, 0.028, 0x57585a);
            }
        }
        if i == 0. || i == 3. {
            let x = |d: f64| guil_axis(c, g, d, i).x + out * RAILING;
            let y = |d: f64| guil_axis(c, g, d, i).y;
            for sign in [-1., 1.] {
                let s = js::max(a, g.st.d + (if sign > 0. { g.st.half } else { f64::NEG_INFINITY }));
                let t = js::min(z, g.st.d + (if sign < 0. { -g.st.half } else { f64::INFINITY }));
                if t <= s {
                    continue;
                }
                let upper_wall = i == 0. && (s - g.st.d) * c.dir < 0.;
                let offset = |d: f64, h: f64| b.coord(d, x(d), y(d) + h);
                let steps = js::ceil((t - s) / 4.);
                for k in js::range(0., steps) {
                    let p = s + (t - s) * k / steps;
                    let r = s + (t - s) * (k + 1.) / steps;
                    beam(b, Mat::CEMENT, offset(p, -0.45), offset(r, -0.45), 0.19, 1.26, 0xb1afa5);
                    beam(b, Mat::STEEL, offset(p, 1.16), offset(r, 1.16), 0.073, 0.066, 0xa3b3b1);
                    if !upper_wall {
                        beam(b, Mat::PAINT, offset(p, 0.63), offset(r, 0.63), 0.096, 1.01, 0x7da29b);
                    }
                    for m in js::range(0., if upper_wall { 8. } else { 2. }) {
                        let u = p + (r - p) * m / (if upper_wall { 8. } else { 2. });
                        b.box_(Mat::STEEL, u, x(u), y(u) + 0.64, 0.046, 1.11, 0.053, 0x91a197);
                    }
                }
            }
            // 개봉 쪽 끝에서 난간은 선로에서 2.58 m, 이어지는 표의 벽은 3.16 m에 선다. 그 사이로 바닥이
            // 들여다보이므로 난간과 같은 턱과 판으로 막는다. 이 자리를 찍은 사진이 없어 막은 꼴은 추정이다.
            let end = g.st.d + c.dir * 855.;
            if let Some(to) = [a, z].into_iter().find(|d| js::abs(d - end) < 1e-6).and_then(|_| wall_beyond(c, end, out)) {
                let (from, up) = (x(end), y(end));
                let (mid, wide) = ((from + to) / 2., js::abs(to - from));
                if (0.2..2.).contains(&wide) {
                    b.box_(Mat::CEMENT, end, mid, up - 0.7, wide, 1.76, 0.19, 0xb1afa5);
                    b.box_(Mat::PAINT, end, mid, up + 0.63, wide, 1.01, 0.096, 0x7da29b);
                    b.box_(Mat::STEEL, end, mid, up + 1.16, wide, 0.066, 0.073, 0xa3b3b1);
                }
            }
        }
        if WEB_LOOK && i != g.active {
            for d in js::upto(js::ceil(a / 0.625) * 0.625, z, 0.625) {
                let q = guil_axis(c, g, d, i);
                b.box_(Mat::SLEEPER, d, q.x, q.y - 0.21, 2.45, 0.126, 0.236, 0x998f80);
            }
        }
    }
    // East abutment, Kakao Roadview 1212851820 (2026-07). Chamfered
    // openings face the highway on the south side. Span the crossing
    // wherever an express track is too close for another column.
    for d in js::upto(g.st.d + js::ceil((a - g.st.d) / 8.) * 8., z, 8.) {
        let t = (d - g.st.d) * c.dir;
        if t > -112. {
            continue;
        }
        let top = guil_axis(c, g, d, 0.);
        let loc = top.x - 1.42 * c.dir;
        if [1., 2., 3.].into_iter().any(|i| js::abs(guil_axis(c, g, d, i).x - loc) < 3.45) {
            continue;
        }
        b.box_(Mat::CEMENT, d, loc, top.y - 9.21, 1.91, 1.59, 8.45, 0xadaba4);
        b.box_(Mat::CEMENT, d, loc, top.y - 4.92, 1.21, 7.42, 2.03, 0xc1b59e);
        for sign in [-1., 1.] {
            b.box_r(Mat::CEMENT, d + sign * 1.1, loc, top.y - 1.74, 1.21, 1.64, 1.64, 0xc1b59e, 0., PI / 4., 0.);
        }
    }
    // Columns on the upper road straddle the express crossover. Never put
    // a pier under the upper centre line while a lower track passes below.
    for d in js::upto(g.st.d + js::ceil((a - g.st.d - 15.) / 30.) * 30. + 15., z, 30.) {
        let t = (d - g.st.d) * c.dir;
        let tracks = [0., 1., 2., 3.].map(|i| guil_axis(c, g, d, i));
        let lower = tracks[1].y;
        let upper = tracks[0].y;
        let bed =
            (if js::abs(t) < 118. { 6.2 } else { js::min(c.surface_level(d) - 1., c.frame(d).y + lower - 3.5) }) - c.frame(d).y;
        let pier = |x: f64, y: f64, w: f64| {
            let h = y - 1.92 - bed;
            if h <= 0. {
                return;
            }
            b.box_(Mat::CEMENT, d, x, y - 2.1, w + 0.95, 0.74, 2.46, 0xb4b2a8);
            b.box_(Mat::COLUMN, d, x, bed + h / 2., w, h, 1.7, 0xa9a9a0);
            if js::abs(t) < 118. {
                b.box_(Mat::CEMENT, d, x, bed + 2.96, w + 0.75, 1.15, 2.43, 0x6c706b);
            }
        };
        for q in &tracks[1..] {
            pier(q.x, lower, 1.91);
        }
        if js::abs(t) <= 105. {
            for [i, drift] in [[0., -4.05], [1., 5.25], [3., 4.05]] {
                let q = tracks[i as usize];
                let x = q.x + drift * c.dir;
                pier(x, q.y, 1.58);
                b.box_(Mat::CEMENT, d, x, q.y - 1.16, 5.65, 1.29, 1.72, 0xaba9a1);
            }
        }
        let suspended = upper - lower > 7.;
        if suspended && c.line.shared && (t + 105.).abs() < 1e-6 {
            // 구일 구로 쪽 첫 교각 아래로 급행선이 지난다. 승강장 끝의 기둥·전주와
            // 겹치지 않게 윗선 받침만 구로 쪽 3 m에 둔다(모형의 이격 추정).
            let at = d - 3. * c.dir;
            let p = b.frame(at);
            let axes = [0., 1., 2., 3.].map(|i| guil_axis(c, g, at, i));
            // 배치 순서와 실제 좌우가 다른 건넘부다. 네 축을 땅에 한 번만 옮긴 뒤
            // 기둥과 횡보는 월드 좌표로 놓는다.
            let roads = axes.map(|q| p.onto(q.x * b.layout_sign(at)));
            let [lo, hi] = portal(roads);
            let top = p.y + axes[0].y;
            let h = top - 1.92 - 6.2;
            let block = |key, x: f64, y, w, height, depth, color: u32| {
                b.block(key, p.x - p.dz * x, y, p.z + p.dx * x, w, height, depth, color, p.yaw);
            };
            for x in [lo, hi] {
                block(Mat::CEMENT, x, top - 2.1, 2.31, 0.74, 2.46, 0xb4b2a8);
                block(Mat::COLUMN, x, 6.2 + h / 2., 1.36, h, 1.7, 0xa9a9a0);
                block(Mat::CEMENT, x, 6.2 + 2.96, 2.11, 1.15, 2.43, 0x6c706b);
            }
            block(Mat::CEMENT, (lo + hi) / 2., top - 2.04, hi - lo + 0.9, 0.71, 1.88, 0xb3b1a9);
        } else if suspended && t < -105. {
            let lo = js::min_of(tracks.map(|q| q.x)) - 3.85;
            let hi = js::max_of(tracks.map(|q| q.x)) + 3.85;
            for x in [lo, hi] {
                pier(x, upper, 1.36);
            }
            b.box_(Mat::CEMENT, d, (lo + hi) / 2., upper - 2.04, hi - lo + 0.9, 0.71, 1.88, 0xb3b1a9);
        } else {
            pier(tracks[0].x, upper, 1.82);
        }
        for (i, q) in tracks.iter().enumerate() {
            let i = i as f64;
            let sign = if i == 0. || i == 1. { -c.dir } else { c.dir };
            let near = js::abs(t) <= 105.;
            // 개봉 쪽 끝의 전주는 난간과 표의 벽 사이를 막은 판에서 1 m 앞에 선다.
            let moved = !WEB_LOOK && (i == 0. || i == 3.) && js::abs(t - 855.) < 0.5;
            let (d, q) = if moved { (d - c.dir, guil_axis(c, g, d - c.dir, i)) } else { (d, *q) };
            if i == 1. || i == 2. {
                let x = (tracks[1].x + tracks[2].x) / 2.;
                if i == 1. {
                    b.pole(Mat::STEEL, d, x, lower + 3.56, 0.14, 7.24, 0x5f7278);
                }
                b.box_(Mat::STEEL, d, (q.x + x) / 2., lower + 6.33, js::abs(q.x - x) + 0.24, 0.12, 0.17, 0x53646a);
            } else {
                let x = q.x + sign * (if near { 4.13 } else { MAST });
                if !WEB_LOOK && !near {
                    // 난간 뒤의 전주는 바닥판의 옆에 낸 콘크리트 턱에 선다. 꼴은 추정이다.
                    b.box_(Mat::CEMENT, d, q.x + sign * (MAST - 0.04), q.y - 0.55, 0.6, 0.9, 0.6, 0x92918e);
                }
                b.pole(Mat::STEEL, d, x, q.y + 3.46, 0.14, 7.16, 0x65757a);
                b.box_(Mat::STEEL, d, (q.x + x) / 2., q.y + 6.4, js::abs(q.x - x) + 0.3, 0.12, 0.15, 0x6c7777);
                b.rod(Mat::STEEL, b.coord(d, x, q.y + 5.1), b.coord(d, q.x + sign * 0.64, q.y + 6.36), 0.056, 0x6d7c80, 0.);
            }
            b.pole(Mat::STEEL, d, q.x, q.y + 5.77, 0.036, 1.18, 0x535553);
        }
    }
}

// WorldCover 16 m water cells either side of the bridge.
pub fn anyang_x(z: f64) -> f64 {
    -9579. + js::max(0., 7540. - z) * 0.36 + js::max(0., z - 7750.) * 0.23
}
// The land-cover mask records the station footprint across the stream.
// Match the cut in SeoulLand and carry both towpaths under the bridge.
type Ribbon = (Arc<Geometry>, Mat, u32);
static CHANNEL: LazyLock<Vec<Ribbon>> = LazyLock::new(|| {
    // The app lays real water here instead (`guil_water`).
    let water = ribbon(1., &[[-36., 9.33, 0.], [36., 9.33, 0.]], Mat::PAINT, 0x466373);
    let mut out = if WEB_LOOK { vec![water] } else { vec![] };
    for side in [-1., 1.] {
        let bank = [[30., 9.1, 1.], [33., 9.68, 1.], [35., 9.84, 0.7], [39., 10., 0.], [46., 10., 0.], [67., 7.4, 0.]];
        out.push(ribbon(side, &bank, Mat::STONE, 0x8baa67));
        out.push(ribbon(side, &[[39., 10.03, 0.], [43.4, 10.03, 0.]], Mat::RUBBER, 0x758682));
        for u in [39.1, 43.2] {
            out.push(ribbon(side, &[[u, 10.05, 0.], [u + 0.12, 10.05, 0.]], Mat::PAINT, 0xd2ccba));
        }
    }
    out
});
/// A point is the offset, the height and the drift with the bank.
fn ribbon(side: f64, profile: &[[f64; 3]], key: Mat, color: u32) -> Ribbon {
    let n = profile.len();
    let (mut pos, mut uv, mut tri) = (vec![], vec![], vec![]);
    let seed = random(142. + side);
    for j in 0..=150 {
        let z = 7450. + j as f64 * 4.;
        let x = anyang_x(z);
        let r = 0.86 * js::sin(z * 0.15) + 0.88 * js::sin(z * 0.05) + seed.next() * 0.41;
        for (i, &[u, h, drift]) in profile.iter().enumerate() {
            let k = j * n + i;
            pos.extend([x + side * (u + r * drift), h, z]);
            uv.extend([u / 3., z / 3.]);
            if i > 0 && j > 0 {
                if side > 0. {
                    tri.extend([k - n - 1, k - 1, k, k - n - 1, k, k - n]);
                } else {
                    tri.extend([k - n - 1, k, k - 1, k - n - 1, k - n, k]);
                }
            }
        }
    }
    let shape = Geometry::from_lists(&tri, &pos, None, Some(&uv), None).compute_vertex_normals().bound();
    (Arc::new(shape), key, color)
}
/// The surface of the Anyangcheon for the water shader, in world coordinates.
pub fn guil_water() -> Geometry {
    (*ribbon(1., &[[-36., 9.33, 0.], [36., 9.33, 0.]], Mat::PAINT, 0).0).clone()
}
fn anyangcheon(b: &Batch) {
    for (shape, key, color) in CHANNEL.iter() {
        let key = if *key == Mat::STONE { super::season::turf(b, *key) } else { *key };
        b.add(shape, key, &Matrix4::new(), *color);
    }
}

// Western glass footbridge, connecting the end of all three platforms.
fn west_exit(b: &Batch, g: &Guil, f: f64) {
    let dir = b.course.dir;
    let d = g.st.d + dir * 95.;
    let origin = guil_axis(&b.course, g, g.st.d, 0.);
    let x = |u: f64| origin.x + u * dir;
    let floor = origin.y + 7.9;
    let white = 0xe0dfd9;
    let frame = 0x929fa4;
    b.box_(Mat::CEMENT, d, x(10.5), floor - 0.31, 34.4, 0.62, 6.4, white);
    b.box_(Mat::PAINT, d, x(10.5), floor + 3.47, 35.2, 0.33, 7., white);
    for side in [-1., 1.] {
        let u = d + 3.08 * side;
        b.box_(Mat::PAINT, u, x(10.5), floor + 0.54, 34.4, 1.08, 0.23, white);
        b.box_(Mat::GLASS, u, x(10.5), floor + 2.19, 34.4, 2.22, 0.19, 0xb4d7df);
        b.box_(Mat::PAINT, u, x(10.5), floor + 0.95, 34.4, 0.26, 0.32, 0x285187);
        b.box_(Mat::STEEL, u, x(10.5), floor + 2.84, 34.4, 0.092, 0.25, frame);
        for j in (0..25).map(f64::from) {
            let post = -6.55 + j * 1.42;
            b.box_(Mat::STEEL, u, x(post), floor + 2.2, 0.09, 2.35, 0.24, frame);
            // One pair of diagonal braces per four glazing bays, outside the glass.
            if j % 4. == 2. {
                for k in [-1., 1.] {
                    b.box_r(
                        Mat::STEEL,
                        u + side * 0.17,
                        x(post + k * 1.42),
                        floor + 2.19,
                        js::hypot(&[2.84, 2.22]),
                        0.15,
                        0.12,
                        white,
                        0.,
                        0.,
                        k * dir * js::atan2(2.22, 2.84),
                    );
                }
            }
        }
    }
    for [u, h] in [[-4.62, 0.], [10.35, -8.8], [24.9, -8.8]] {
        let y = origin.y + f + h;
        let height = floor - y;
        b.box_(Mat::BASE, d, x(u), y + height / 2., 2.73, height, 4.33, white);
        for s in [-1., 1.] {
            b.box_(Mat::PAINT, d + 2.19 * s, x(u), y + height / 2., 2.42, height, 0.11, 0x729098);
            for k in [-1., 1.] {
                b.box_(Mat::STEEL, d + 2.23 * s, x(u + k * 1.16), y + height / 2., 0.11, height, 0.11, frame);
            }
            for j in js::upto(0., height, 1.3) {
                b.box_(Mat::STEEL, d + 2.23 * s, x(u), y + j, 2.43, 0.065, 0.13, frame);
            }
        }
        b.box_(Mat::PAINT, d, x(u), floor + 3.83, 3.78, 0.63, 4.84, white);
    }
}

const PLACARD: &str = "Guil platform ";
fn placard(b: &Batch, n: usize) -> Mat {
    let name = format!("{PLACARD}{n}");
    let key = mat(&name);
    if !b.kit.has(key) {
        b.kit.sign(&name, &Arc::new(canvas_map(768., 160., |p, w, h| paint_placard(p, w, h, n))), 0.92);
    }
    b.own_sign(key);
    key
}
fn paint_placard(p: &Pen, w: f64, h: f64, n: usize) {
    p.set_fill_style(css("#143878"));
    p.fill_rect(0., 0., w, h);
    p.set_fill_style(css("#f9f8f2"));
    p.fill_rect(12., 14., 118., 132.);
    p.set_fill_style(css("#142d5c"));
    p.set_text_align(Align::Center);
    p.set_font(Font::new(SANS, 700, 103.));
    p.fill_text(&n.to_string(), 71., 119., None);
    let text = ["", "구로 · 서울역 방면", "구로 · 용산 방면", "부평 · 동인천 방면", "개봉 · 인천 방면"];
    p.set_fill_style(css("#fff"));
    p.set_font(Font::new(SANS, 700, 51.));
    p.fill_text(text[n], 448., 77., None);
    p.set_fill_style(if n == 2 || n == 3 { css("#ffdc77") } else { css("#d9e8ff") });
    p.set_font(Font::new(SANS, 700, 28.));
    p.fill_text(
        if n == 2 || n == 3 {
            "급행 통과선  ·  Express bypass"
        } else if n == 4 {
            "Gaebong  ·  Incheon"
        } else {
            "Guro  ·  Seoul Station"
        },
        448.,
        129.,
        None,
    );
}

// 16R3CetB4Sg, 00:12, 00:37 and 05:18. The outer faces have screen
// doors. The middle island has open steel barriers with boarding gaps.
pub fn guil_station(b: &Batch, st: &Platform, labels: &Signs, f: f64) {
    let detail = platform_details(&b.course.line.code, &st.stop.code, 0.);
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let c = &b.course;
    let Some(g) = guil_limits(c) else { return };
    anyangcheon(b);
    let g = &g;
    west_exit(b, g, f);
    let a = st.d - st.half;
    let z = st.d + st.half;
    let train = &c.line.train;
    let mut positions: Vec<f64> = js::range(0., train.count as f64)
        .flat_map(|j| train.doors.iter().map(move |d| c.shift(c.car(st.d, j), -d)))
        .collect();
    js::sort_by(&mut positions, |x, y| x - y);
    // On the shared map the platforms stay where they are, whichever the train uses.
    let far_edge = if guil_roads(c, st.d).is_some() { st.edge } else { 1.69 };
    for i in [0., 1., 3.] {
        // The upper deck has its own outer cladding. Inside it shares the mint
        // steel and the blue deck of the lower one (Commons: Korail_guil_station_platform_2nd_floor.jpg).
        let upper = i == 0.;
        let lower = if upper {
            Survey { floor: Some(0xcdc9c0), beam: Some(0x8fa8a1), post_color: Some(0x86aaa3), ..Default::default() }
        } else {
            survey
        };
        // Blue sheets cover all three platforms: the island under its two-way name
        // board, platform 1 and the upper deck were each photographed.
        let lining = platform_details(&c.line.code, &st.stop.code, -1.);
        let q = guil_axis(c, g, st.d, i);
        let s = if i == 0. { -c.dir } else { c.dir };
        let edge = if i == g.active { st.edge } else { far_edge };
        let width = if i == 1. { CENTRES[2] - CENTRES[1] - edge - (if g.active == 2. { st.edge } else { far_edge }) } else { 4.75 };
        let near = q.x + s * edge;
        let centre = near + s * width / 2.;
        let y = f + q.y;
        let l = centre - width / 2.;
        let r = centre + width / 2.;
        b.sweep(
            Mat::CEMENT,
            a,
            z,
            &[P(l, q.y - 0.6), P(l, y - 0.12), P(r, y - 0.12), P(r, q.y - 0.6), P(l, q.y - 0.6)],
            0xaaa598,
            1.,
            3.2,
        );
        // 트인 끝으로 벽의 타일과 몸통의 안쪽이 한 면에 겹쳐 비쳤다. 막은 꼴은 추정이다.
        if !crate::material::WEB_LOOK {
            for d in [a + 0.06, z - 0.06] {
                b.box_(Mat::CEMENT, d, centre, (q.y + y - 0.73) / 2., width, y - q.y + 0.47, 0.12, 0xaaa598);
            }
        }
        b.sweep(Mat::GRANITE, a, z, &[P(l, y - 0.13), P(l, y), P(r, y), P(r, y - 0.13)], lower.floor.unwrap_or(0xdad8ce), 1., 3.2);
        let own = [-s];
        for &side in if i == 1. { &[-1., 1.][..] } else { &own } {
            let x = centre + side * (width / 2. - 0.63);
            b.sweep(Mat::BUMPS, a, z, &[P(x - 0.155, y + 0.012), P(x + 0.155, y + 0.012)], 0xffffff, 0.31, 3.2);
            // End posts follow their own platform elevation, even when the
            // player is on the opposite level.
            let pole = x + side * 0.27;
            for d in [a + 0.5, z - 0.5] {
                b.pole(Mat::BASE, d, pole, y + 1.32, 0.054, 2.62, 0x777875);
                for j in (0..5).map(f64::from) {
                    b.pole(Mat::PAINT, d, pole, y + 0.5 + j * 0.34, 0.061, 0.16, 0xffb535);
                }
            }
        }
        // On the shared map station.rs has the doors of both outer platforms.
        if i != 1. && g.active != i && !labels.both() {
            let row = Gates::new(b);
            station_doors(
                b,
                labels,
                &positions,
                near,
                s,
                y,
                js::max(1.96, train.door_width + 0.44),
                f64::from(0x285187),
                a,
                z,
                Some(row.both()),
                None,
            );
            row.keep(b, &positions, near, y);
        }
        let island = i == 1.;
        let back = centre + s * width / 2.;
        let roof = y + 4.03;
        let accent = if upper {
            0x86aaa3
        } else if island {
            0x3b65a6
        } else {
            0x65b3bb
        };
        let outer = if upper { 0xc3c9cd } else { lower.fascia.unwrap_or(0xabb2c2) };
        let boards: Vec<Mat> = (if island { vec![3, 2] } else { vec![4 - i as usize] }).into_iter().map(|n| placard(b, n)).collect();
        let edge_roof = width / 2. + 0.32;
        // Platform 1 has one sheet that rises from the posts by the windows towards the
        // track (#19287, #30912). The island has two rows of posts, a low gable between them
        // and wings that rise outside (#19287, an old photograph). The heights are estimates.
        let own_roof = !upper && !crate::material::WEB_LOOK;
        let row = width / 2. - 1.65;
        let top = |x: f64| {
            if !own_roof {
                return roof + 0.36 * js::max(0., 1. - js::abs(x - centre) / edge_roof);
            }
            if !island {
                return roof - 0.22 + 0.6 * (back - x) * s / width;
            }
            let q = js::abs(x - centre);
            roof - 0.05 + if q < row { 0.45 * (1. - q / row) } else { 0.4 * (q - row) / (edge_roof - row) }
        };
        let folds = match (own_roof, island) {
            (true, true) => vec![centre - edge_roof, centre - row, centre, centre + row, centre + edge_roof],
            (true, false) => vec![centre - edge_roof, centre + edge_roof],
            _ => vec![centre - edge_roof, centre, centre + edge_roof],
        };
        let [first, last] = [centre - edge_roof, centre + edge_roof];
        b.sweep(
            Mat::PAINT,
            a,
            z,
            &folds.iter().map(|&x| P(x, top(x) - 0.19)).collect::<Vec<_>>(),
            lining.ceiling.unwrap_or(outer),
            1.,
            3.2,
        );
        let mut skin = vec![P(last, top(last) - 0.19)];
        skin.extend(folds.iter().rev().map(|&x| P(x, top(x))));
        skin.push(P(first, top(first) - 0.19));
        b.sweep(Mat::PAINT, a, z, &skin, outer, 1., 3.2);
        // Return the coloured fascia across the ends, below a pale pitched cap.
        if own_roof {
            for d in [a, z] {
                for pair in folds.windows(2) {
                    let [p, q] = [pair[0], pair[1]].map(|x| b.coord(d, x, top(x) - 0.14));
                    b.rod(Mat::PAINT, p, q, 0.07, accent, 0.3);
                }
            }
        }
        for d in if own_roof { vec![] } else { vec![a, z] } {
            b.box_(Mat::PAINT, d, centre, roof - 0.29, edge_roof * 2., 0.2, 0.18, accent);
            for k in [-1., 1.] {
                b.box_r(
                    Mat::PAINT,
                    d,
                    centre + k * edge_roof / 2.,
                    roof + 0.08,
                    js::hypot(&[edge_roof, 0.36]),
                    0.26,
                    0.14,
                    0xe4e1d4,
                    0.,
                    0.,
                    -k * js::atan2(0.36, edge_roof),
                );
            }
        }
        for sign in [-1., 1.] {
            let x = centre + sign * edge_roof;
            let roof = top(x);
            b.sweep(
                Mat::PAINT,
                a,
                z,
                &[P(x, roof - 0.39), P(x, roof + 0.025), P(x + 0.05, roof + 0.025), P(x + 0.05, roof - 0.39)],
                if upper { 0xc6ccd0 } else { accent },
                1.,
                3.2,
            );
            // The orange line along the eaves of the upper roof.
            if upper {
                let line = [P(x - 0.01, roof - 0.39), P(x - 0.01, roof - 0.29), P(x + 0.06, roof - 0.29), P(x + 0.06, roof - 0.39)];
                b.sweep(Mat::PAINT, a, z, &line, 0xc9673f, 1., 3.2);
            }
            if island {
                let edge = centre + sign * (width / 2. - 0.41);
                // Guro short workings use the island. Centre each fixed railing
                // between doors, including the wider gap across the car ends.
                for j in js::range_to(0., positions.len() as f64) {
                    let d = if j == 0. {
                        positions[0] - 3.
                    } else {
                        if j == positions.len() as f64 {
                            positions[(j - 1.) as usize] + 3.
                        } else {
                            (positions[(j - 1.) as usize] + positions[j as usize]) / 2.
                        }
                    };
                    for h in [0.13, 1.06] {
                        b.box_(Mat::STEEL, d, edge, y + h, 0.049, 0.055, 2.42, 0xb2b5ae);
                    }
                    for k in (-4..=4).map(f64::from) {
                        b.box_(Mat::STEEL, d + k * 0.295, edge, y + 0.54, 0.034, 1.05, 0.037, 0xa6aca9);
                    }
                    if j % 4. == 0. {
                        b.box_(Mat::PAINT, d, edge, y + 0.49, 0.045, 0.64, 2.29, 0x466cad);
                    }
                }
            }
        }
        if !island {
            b.sweep(
                Mat::TILE,
                a,
                z,
                &[P(back, q.y - 0.72), P(back, y + 1.03), P(back + s * 0.14, y + 1.03), P(back + s * 0.14, q.y - 0.72)],
                lower.tile.unwrap_or(0xd4d1c6),
                2.,
                3.2,
            );
            for [h, w] in [[q.y - 0.13, 0.17], [y + 0.77, 0.27], [y + 3.12, 0.11]] {
                b.sweep(Mat::PAINT, a, z, &[P(back + s * 0.15, h), P(back + s * 0.15, h + w)], accent, 1., 3.2);
            }
            b.sweep(Mat::GLASS, a, z, &[P(back, y + 1.), P(back, y + 3.68)], 0x83a8b1, 1., 3.2);
            b.sweep(Mat::PAINT, a, z, &[P(back, y + 3.04), P(back, y + 4.04)], 0xe4e1d4, 1., 3.2);
            for u in js::upto(a, z, 1.56) {
                b.box_(Mat::STEEL, u, back, y + 2., 0.09, 2.12, 0.062, if upper { 0x86aaa3 } else { 0x777e80 });
            }
            for h in [1.03, 2.88, 3.61] {
                b.sweep(Mat::STEEL, a, z, &[P(back - s * 0.04, y + h), P(back - s * 0.04, y + h + 0.067)], 0x90999b, 1., 3.2);
            }
            for offset in [-64., 0., 64.] {
                let d = st.d + offset;
                // The name hangs from the roof, clear of the posts (27301). No photograph shows
                // one on the wall.
                let bay = (z - a) / 34.;
                let d = a + js::round((d - a) / bay) * bay;
                let (x, high) = (back - s * 1.05, y + 2.8);
                let roof = if own_roof { top(x) - 0.1 } else { roof };
                b.box_(Mat::STEEL, d, x, high, 0.12, 1.3, 1.62, 0x2f7d62);
                for k in [-1., 1.] {
                    b.box_(Mat::STEEL, d + k * 0.5, x, (high + roof) / 2., 0.05, roof - high, 0.05, 0x8c6b4a);
                    b.face(labels.name_for(i != g.active), d, x + k * 0.066, high, 1.6, 1.2, k * HALF, WHITE, 0.);
                }
            }
        }
        for j in (0..34).map(f64::from) {
            let d = a + (j + 0.5) * (z - a) / 34.;
            let col = if island { centre } else { back - s * 0.19 };
            let paint = lower.post_color.unwrap_or(if island { 0x8c989b } else { accent });
            if own_roof {
                let steel = lining.beam.or(lower.beam).unwrap_or(0x858b87);
                // Each row of the island stands on wide square plates.
                for x in if island { vec![centre - row, centre + row] } else { vec![col] } {
                    let high = top(x) - 0.1 - y;
                    b.box_(Mat::PAINT, d, x, y + high / 2., 0.24, high, 0.27, paint);
                    if island {
                        b.box_(Mat::STEEL, d, x, y + 0.04, 0.46, 0.08, 0.46, paint);
                    }
                }
                for pair in folds.windows(2) {
                    let [p, q] = [pair[0], pair[1]].map(|x| b.coord(d, x, top(x) - 0.3));
                    b.rod(Mat::STEEL, p, q, 0.06, steel, 0.21);
                }
            } else {
                b.box_(Mat::PAINT, d, col, y + 1.95, 0.24, 4.02, 0.27, paint);
                b.box_(Mat::STEEL, d, centre, roof - 0.31, width + 0.36, 0.21, 0.17, lining.beam.or(lower.beam).unwrap_or(0x858b87));
            }
            if !island {
                b.rod(Mat::STEEL, b.coord(d, col, roof - 1.56), b.coord(d, centre, if own_roof { top(centre) - 0.31 } else { roof - 0.31 }), 0.071, lining.beam.or(lower.beam).unwrap_or(0xabc1be), 0.12);
            }
            for &sign in if island { &[-1., 1.][..] } else { &own } {
                let x = centre + sign * (width / 2. - 1.28);
                let roof = if own_roof { top(x) } else { roof };
                b.box_(Mat::BASE, d, x, roof - 0.48, 0.26, 0.094, 2.96, 0x96978e);
                b.box_(Mat::STRIP, d, x, roof - 0.54, 0.18, 0.035, 2.87, 0xfff3d2);
                if j % 7. == 2. {
                    let board = boards[(if island && sign == c.dir { 1. } else { 0. }) as usize];
                    let at = x - sign * 0.51;
                    b.box_(Mat::PAINT, d, at, y + 2.98, 2.6, 0.64, 0.135, 0x303f59);
                    for k in [-1., 1.] {
                        b.face(board, d + k * 0.075, at, y + 2.98, 2.52, 0.54, if k < 0. { 0. } else { PI }, WHITE, 0.);
                    }
                }
            }
            // Across the platform between the columns, near the edge (30912). Every 43 m is an estimate.
            if j % 7. == 5. && j < 33. {
                let road = |way: f64| if way == s { i + 1. } else { i };
                let near = |way: f64| (road(way) < 2.) == (g.active < 2.);
                let fence = if island { 0. } else { s };
                hang_boards_of(b, st, labels, d + (z - a) / 68., [l, r, fence], y, &|u| if own_roof { top(u) - 0.3 } else { roof - 0.42 }, 0., &near);
            }
            let bay = if c.dir > 0. { j } else { 33. - j };
            if bay % 5. == 3. && bay < 33. {
                if let (true, Some(seat)) = (island, detail.bench) {
                    let at = d + c.dir * (z - a) / 68.;
                    let x = centre + c.dir * 0.44;
                    b.box_(Mat::STEEL, at, x, y + 0.366, 0.188, 0.09, 1.97, 0x757f81);
                    for k in [-0.8, 0.8] {
                        b.box_(Mat::STEEL, at + k, x, y + 0.169, 0.23, 0.336, 0.068, 0x757f81);
                    }
                    for k in [-0.75, -0.25, 0.25, 0.75] {
                        b.box_(Mat::PAINT, at + k, x, y + 0.433, 0.444, 0.063, 0.453, seat);
                        b.box_r(Mat::PAINT, at + k, x - c.dir * 0.211, y + 0.628, 0.067, 0.415, 0.453, seat, 0., 0., c.dir * 0.146);
                    }
                    continue;
                }
                b.box_(Mat::PAINT, d, col - (if island { 0. } else { s * 0.53 }), y + 0.46, 0.52, 0.11, 2.54, if island || upper || crate::material::WEB_LOOK { 0x4779a7 } else { 0x86503a });
                for k in [-0.91, 0.91] {
                    b.box_(Mat::STEEL, d + k, col - (if island { 0. } else { s * 0.53 }), y + 0.24, 0.26, 0.43, 0.12, 0x777e7e);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Surfaces;
    use crate::scene::off_tracks::ROOM;
    use crate::scene::pieces::pieces;
    use crate::scene::wayside::cross_section;
    use crate::seoul::city;
    use crate::seoul::network::{Database, departure};

    /// 고가의 난간과 판은 바깥 선로에서 열차의 자리 밖에 있고, 바닥판이 난간의 밑을 지나 뻗으며, 전주는 난간의 뒤에 선다.
    #[test]
    fn the_railings_of_the_viaduct_stand_clear_of_the_trains() {
        if WEB_LOOK {
            return;
        }
        /// 역에서 개봉 쪽으로 잰 토막의 시작과 길이. 승강장의 옆에는 난간이 없다.
        const FROM: [f64; 7] = [-290., -150., 110., 400., 510., 700., 815.];
        const LONG: f64 = 40.;
        /// 턱의 반너비.
        const KERB: f64 = 0.095;
        let data = Database::read(&city::read("data/seoul.json").unwrap()).unwrap();
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { data.route("K1").stops.len() - 1 };
            let (plan, tracks) = departure(&data, "K1", start, dir, None, None);
            let c = Arc::new(Course::new(&plan.line, dir, &tracks));
            let g = guil_limits(&c).unwrap();
            let end = g.st.d + dir * 855.;
            let mut masts = 0;
            for from in FROM {
                let ends = [from, from + LONG].map(|t| g.st.d + dir * t);
                let (a, z) = (js::min(ends[0], ends[1]), js::max(ends[0], ends[1]));
                let b = Batch::new(&c, &Surfaces::open(), "");
                guil_track(&b, a, z, &g);
                let model = b.finish();
                for (i, out) in [(0., -dir), (3., dir)] {
                    let (mut near, mut deck) = (f64::INFINITY, f64::INFINITY);
                    for p in pieces(&model) {
                        // 선로에서 바깥으로, 그 선로의 레일에서 위로.
                        let at = p.points.iter().map(|v| {
                            let (d, x) = cross_section(&c, v.x, v.z, (a + z) / 2.);
                            let q = guil_axis(&c, &g, d, i);
                            [d, (x - q.x) * out, v.y - c.frame(d).y - q.y]
                        });
                        let at: Vec<[f64; 3]> = at.collect();
                        let [low, high] = at.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[l, h], v| [l.min(v[2]), h.max(v[2])]);
                        let inner = at.iter().map(|v| v[1]).fold(f64::INFINITY, f64::min);
                        let outer = at.iter().map(|v| v[1]).fold(f64::NEG_INFINITY, f64::max);
                        for v in at.iter().filter(|v| v[1] > 0.5 && (0.1..3.5).contains(&v[2])) {
                            near = near.min(v[1]);
                        }
                        // 이 선로를 받친 바닥판.
                        if p.draw.material == Mat::CEMENT && inner < -1.9 && inner > -2.2 && (-0.45..-0.2).contains(&high) && low < -1.2 {
                            deck = deck.min(outer);
                        }
                        if p.draw.material == Mat::STEEL && inner > 2. && outer < 3.5 && low.abs() < 0.3 && high > 6. {
                            masts += 1;
                            assert!(inner > RAILING + KERB + 0.05, "{dir:+} {from} {i}: 전주 {inner:.2}");
                            assert!(at.iter().all(|v| (v[0] - end).abs() > 0.3), "{dir:+} {from} {i}: 전주가 막은 판에 섬");
                        }
                    }
                    println!("{dir:+} {from:+.0} {i}: 난간 {near:.3}, 바닥판 {deck:.3}");
                    assert!(near.is_finite() && near >= ROOM, "{dir:+} {from} {i}: {near:.3}");
                    assert!(deck.is_finite() && deck > RAILING + KERB, "{dir:+} {from} {i}: 바닥판 {deck:.3}");
                }
            }
            assert!(masts >= 2 * (FROM.len() - 1), "{dir:+}: 전주 {masts}");
        }
    }

    /// 구일 -108 m에서 완행 하행을 0으로 둔 땅의 자리(셈). 보는 완행과 그 밑의 급행 하행만 넘는다.
    #[test]
    fn the_first_portal_spans_only_the_road_it_carries() {
        let roads = [0., 0.93, 11.35, 15.97];
        let [lo, hi] = portal(roads);
        assert!((lo + 3.85).abs() < 1e-9 && (hi - 4.78).abs() < 1e-9, "{lo} {hi}");
        let [left, right] = portal(roads.map(|x| -x));
        assert!((left + hi).abs() < 1e-9 && (right + lo).abs() < 1e-9, "{left} {right}");
        // 비킨 자리가 다음 선로에 닿으면 그 너머로 간다.
        let close = [0., 0.93, 8., 12.];
        assert!((portal(close)[1] - 15.85).abs() < 1e-9);
        for roads in [roads, close] {
            assert!(portal(roads).iter().all(|x| roads.iter().all(|r| (r - x).abs() > 3.849)));
        }
    }
}
