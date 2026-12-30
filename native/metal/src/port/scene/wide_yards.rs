//! `src/scene/wide-yards.ts`.
use crate::scene::open_concrete;
use super::ballast::ballast;
use super::geometry::{Batch, P, P3, PI, ProfilePoint, Sweep, WHITE, random};
use super::off_tracks::{ROOM as ASIDE, on_siding};
use super::open_station::Apron;
use super::platform_finish::{BLOCK_PAVING, OPEN_PAVING, ROOF_DECK};
use super::seoul_facades::{FOLIAGE, tree};
use super::suwon_mains;
use super::way::{far_siding_at, gap_at, siding_at};
use crate::seoul::map::l1::{crossovers, mains_to_suwon, near_refuge, open_roads, suwon_mains, suwon_yard};
use super::siding_curve::way_along;
use crate::course::{Course, Frame, Platform};
use crate::js;
use crate::lines::{clamp, smoothstep};
use crate::canvas::{Align, Font, Pen, Stack, canvas_map, css};
use crate::material::{Mat, WEB_LOOK, mat};
use std::sync::Arc;

const SANS: Stack = &["sans-serif"];

// Suwon has four islands. Line 1 uses the outer two (#28003, #798). Between
// them are two low ones for the Gyeongbu line, with four roads (#29933).
// Offsets are from the road for Cheonan towards the west, read from the OSM
// tracks. t is in metres from the stopping centre away from Seoul.
#[rustfmt::skip]
const SUWON: &[&[f64]] = &[
    &[-300., 14.5, 23.8, 28.7, 35.4], &[-250., 15.9, 28.3, 33.2, 42.7], &[-200., 17.3, 31.4, 36.9, 49.3], &[-150., 18.9, 32.6, 38.1, 50.6],
    &[-100., 19.1, 32.5, 37.9, 50.], &[-50., 18.9, 31.9, 37.3, 48.9], &[0., 18.8, 31.4, 36.8, 47.9], &[50., 18.9, 31.1, 36.4, 47.],
    &[100., 19.1, 31., 36.2, 46.3], &[150., 19.4, 30.9, 36., 45.6], &[200., 19.6, 30.8, 35.9, 45.], &[250., 19.9, 30.8, 35.7, 44.4],
    &[300., 20.2, 30.7, 35.6, 43.7],
];
// Dujeong (#18861): three roads of the Gyeongbu line between the two islands,
// whose outer roads are 40 m apart.
#[rustfmt::skip]
const DUJEONG: &[&[f64]] = &[
    &[-150., 15.8, 20.5, 23.8], &[-100., 15.9, 20.7, 23.9], &[-50., 15.5, 20.5, 24.1], &[0., 15.1, 20.3, 24.], &[50., 15., 20.2, 24.],
    &[100., 15., 20.1, 24.1], &[150., 15., 20., 24.2],
];
// Byeongjeom (#800, #29204): the two main roads pass between the islands, whose
// outer roads are 37 m apart. Trains from Cheonan use the inner face, platform 3.
// The outer road, platform 4, leads to Seodongtan.
#[rustfmt::skip]
const BYEONGJEOM: &[&[f64]] = &[
    &[-182.5, 13.4, 18.], &[-132.5, 14.5, 19.2], &[-82.5, 15.2, 19.9], &[-32.5, 15.2, 20.], &[17.5, 15.1, 20.], &[67.5, 15., 20.],
    &[117.5, 14.2, 19.3],
];
/// 두정의 섬 사이에서 하행 쪽 대피선과 경부 본선 사이를 달리는 측선(OSM 624334366). 양옆과 3.3~5.3 m 떨어져 본선의
/// 여유 안이지만 실제로 있는 선로라, 지도의 자리에 그대로 놓는다. 북쪽 끝은 하행 쪽 대피선에서, 남쪽 끝은 옆의 측선에서 갈라진다.
const DUJEONG_MIDDLE: [P2; 8] = [
    [15070., 80713.1], [15075.4, 80773.1], [15086.5, 80872.], [15097.9, 81004.], [15103.8, 81096.4], [15112.6, 81214.4], [15129., 81449.6],
    [15140.1, 81625.6],
];
/// 그대로 놓는 두 끝의 z. 북쪽은 대피선에서 갈라지는 첫 칸부터다. 줄기는 거기서 대피선만 그리므로 갈라지는 쪽을 빼면 측선이
/// 대피선에서 3.7 m 떨어진 데서 시작한다. 대피선 위에 온전히 놓이는 칸은 `loop_row`가 가린다. 남쪽 끝의 너머는 여유 밖이다.
const DUJEONG_APART: P2 = [80713.1, 81592.];
/// 하행 쪽 대피선이 건넘선(OSM 624334359)으로 완행에 돌아가는 분기에서, 남쪽으로 곧게 가는 측선(770547913). 대피선에서 갈라져
/// 여유를 벗어나는 데까지 약 60 m다.
const DUJEONG_STRAIGHT: [P2; 2] = [[15129.8, 81403.8], [15135.5, 81482.9]];
/// 두정의 상행 쪽 대피선이 줄기의 끝에서 경부1선의 상행으로 가는 길(OSM 571156272). 상행의 완행과 4.8~6.5 m 떨어져 나란하다.
/// 두 열차가 닿지 않는 간격이지만 배경 선로를 가리는 여유(5.77 m)보다 좁아, 지도의 자리에 그대로 놓는다. 북쪽은 줄기가 그리므로
/// `after_passing`이 이어받는 칸부터이고, 남쪽은 여유를 벗어나는 데까지다.
const DUJEONG_LEAVING: [P2; 3] = [[15120.5, 81524.6], [15132.8, 81691.2], [15135., 81716.3]];
type P2 = [f64; 2];
/// 조각의 두 끝이 모두 이 꺾은선 위인가. 꺾은선은 z가 커지는 차례다.
fn on_path(path: &[P2], [x, z, u, v]: [f64; 4]) -> bool {
    let on = |x: f64, z: f64| {
        path.windows(2).any(|w| {
            let t = (z - w[0][1]) / (w[1][1] - w[0][1]);
            (-0.01..=1.01).contains(&t) && js::abs(w[0][0] + (w[1][0] - w[0][0]) * t - x) < 0.3
        })
    };
    on(x, z) && on(u, v)
}
fn on_dujeong_middle(row: [f64; 4]) -> bool {
    let apart = |z: f64| z > DUJEONG_APART[0] - 0.1 && z < DUJEONG_APART[1] + 0.1;
    apart(row[1]) && apart(row[3]) && on_path(&DUJEONG_MIDDLE, row)
}
struct Plan {
    roads: &'static [&'static [f64]],
    // Outer roads: the open-line spacing, the station's, and where it changes.
    open: f64,
    gap: f64,
    rise: [f64; 2],
    fall: [f64; 2],
}
static AT_SUWON: Plan = Plan { roads: SUWON, open: 4.3, gap: 64.2, rise: [-540., -195.], fall: [290., 760.] };
static AT_BYEONGJEOM: Plan = Plan { roads: BYEONGJEOM, open: 4.3, gap: 37.1, rise: [-452.5, -142.5], fall: [117.5, 507.5] };
static AT_DUJEONG: Plan = Plan { roads: DUJEONG, open: 27.7, gap: 40.7, rise: [-260., -110.], fall: [90., 340.] };
// The two middle roads at Suwon are the Gyeongbu main line. South of the station they
// close up to the inner pair of the four-track line, every 25 m from 300 m.
// Distances from the player's own road: the nearer main road, then the other.
#[rustfmt::skip]
const THROAT: [[[f64; 15]; 2]; 2] = [
    [
        [30.7, 30.1, 29.2, 28., 26.8, 25.1, 23.2, 20.9, 18.1, 14.8, 11.5, 8.3, 6.5, 5.4, 4.6],
        [35.6, 35.1, 34.2, 33.2, 31.9, 30.4, 28.6, 26.5, 24.1, 21.7, 19.1, 16.7, 14.7, 13.2, 12.1],
    ],
    [
        [28.6, 27.6, 26., 24.1, 22., 19.8, 17.6, 15.5, 13.3, 11.1, 9.1, 7.4, 6.2, 5.5, 5.1],
        [33.5, 32.5, 31.1, 29.3, 27.1, 25.1, 23., 21., 19.3, 18., 16.7, 15.8, 14.4, 13.3, 13.1],
    ],
];
const JOINED: f64 = 650.;
/// 상행 본선은 급행이 건너오는 건넘선(OSM 495578267)보다 남쪽까지 제 선로를 달린다. 그 앞에서 급행 쪽 자리로 옮기면
/// 7 m를 한 번에 건너뛰어 완행 상행 위를 달린다.
const UP_JOINED: f64 = 780.;
const FIRST: f64 = -300.;
const LAST: f64 = 300.;
/// 수원의 낮은 섬 4·5번과 6·7번의 두 끝(OSM 624413020, 624413022). 정차점에서 서울의 반대쪽으로 잰다.
const SUWON_LOW: [[f64; 2]; 2] = [[-137., 286.], [-137., 260.]];
const HEIGHT: f64 = 0.5;
const RIM: f64 = 1.72;
/// Room for a mast.
const ROOM: f64 = 0.4;

fn plan_of(c: &Course, st: &Platform) -> Option<&'static Plan> {
    if !c.line.code.starts_with("K1") {
        return None;
    }
    match &*st.stop.code {
        "P155" => Some(&AT_SUWON),
        "P157" => Some(&AT_BYEONGJEOM),
        "P168" => Some(&AT_DUJEONG),
        _ => None,
    }
}

// Osan, Seojeongni, Pyeongtaek and Seonghwan have two high islands for Line 1
// and two low ones in between (#20279, #24952, #24564, #46927). The routes in
// OSM run on the inner faces, platforms 2 and 7, beside the low islands. The
// outer faces belong to loops, which are mapped side tracks here.
struct Four {
    /// From the Line 1 road to the Gyeongbu road beyond the low island.
    near: f64,
    /// To the loop beyond the high island, for trains leaving Seoul and back.
    loops: [f64; 2],
    /// Mapped distances every 50 m from -250: that loop, the opposite Line 1
    /// road, and the loop beyond it.
    mapped: [[f64; 3]; 11],
    paving: u32,
    /// Both ends of the low islands, away from Seoul from the middle of the high ones (OSM
    /// 624401448, 528933603, 624370796 and 624352365). They are longer than those and reach
    /// past them mostly on one side.
    low: [f64; 2],
}
impl Four {
    /// Loops on the player's side and beyond the opposite road.
    fn sides(&self, c: &Course) -> [f64; 2] {
        let [out, back] = self.loops;
        if c.dir == 1. { [out, back] } else { [back, out] }
    }
}
#[rustfmt::skip]
static OSAN: Four = Four { near: 8.35, loops: [11.2, 10.], paving: 0x847570, low: [-118., 135.], mapped: [
    [8.9, 13., 7.8], [10., 16.1, 9.1], [10.6, 17.4, 9.5], [11.2, 18.7, 9.8], [11.8, 19.8, 10.1], [11.4, 20.9, 10.6],
    [11.2, 21.8, 10.], [11., 22.9, 9.1], [10.6, 23.8, 8.4], [9.5, 21.8, 9.7], [6.6, 20.5, 10.3],
] };
#[rustfmt::skip]
static SEOJEONGNI: Four = Four { near: 7.7, loops: [11.9, 12.5], paving: 0x9a8d72, low: [-160., 137.], mapped: [
    [10.1, 15.8, 9.3], [12.4, 17.5, 12.3], [12.4, 19.5, 11.8], [11.6, 20.3, 11.9], [11.7, 20.1, 12.2], [11.8, 19.7, 12.5],
    [12., 19.5, 12.7], [12.2, 19.1, 13.], [12.4, 17.3, 10.4], [9., 15.2, 7.9], [4.7, 14., 4.7],
] };
#[rustfmt::skip]
static PYEONGTAEK: Four = Four { near: 10.75, loops: [11.2, 10.2], paving: 0x74706c, low: [-128., 233.], mapped: [
    [6.7, 16.1, 8.6], [8.8, 20.3, 9.6], [10.5, 23.5, 10.6], [10.9, 24.1, 10.9], [11.2, 24.7, 10.6], [11.3, 25.5, 10.2],
    [11.4, 26.2, 9.9], [11.2, 26.8, 9.6], [10.5, 27., 10.2], [9.8, 27.4, 10.1], [10.5, 26.5, 9.4],
] };
#[rustfmt::skip]
static SEONGHWAN: Four = Four { near: 9.65, loops: [9.5, 9.8], paving: 0x7d7a76, low: [-108., 132.], mapped: [
    [7.8, 17.8, 8.9], [9.6, 19.9, 11.], [9.9, 21.9, 10.5], [9.5, 23.4, 9.9], [9.5, 23.4, 9.9], [9.4, 23.6, 9.8],
    [9.4, 23.7, 9.7], [9.4, 23.8, 9.6], [9.5, 23.8, 9.6], [9.6, 23.7, 9.1], [10., 23.1, 8.9],
] };
fn four_of(c: &Course, st: &Platform) -> Option<&'static Four> {
    if !c.line.code.starts_with("K1") || st.absent {
        return None;
    }
    match &*st.stop.code {
        "P160" => Some(&OSAN),
        "P163" => Some(&SEOJEONGNI),
        "P165" => Some(&PYEONGTAEK),
        "P166" => Some(&SEONGHWAN),
        _ => None,
    }
}
/// From the two Line 1 roads to the loops beyond the high islands, as drawn along the platforms.
pub fn outer_loops(c: &Course, st: &Platform) -> Option<[f64; 2]> {
    four_of(c, st).map(|plan| plan.loops)
}
/// How far from the middle of the station the loops leave that place, and where they are back on the map.
pub const LOOP_FADE: [f64; 2] = [129., 269.];
/// Distance to the Gyeongbu road next to the player's, for scaling the usual one.
pub fn near_road(c: &Course, st: &Platform) -> f64 {
    four_of(c, st).map_or(4.15, |plan| plan.near)
}
/// The high islands, with the player's road at the right-hand face of the first.
pub fn four_aprons(c: &Course, st: &Platform) -> Option<Vec<Apron>> {
    let plan = four_of(c, st)?;
    let (e, gap) = (st.edge, gap_at(c, st.d));
    let [own, far] = plan.sides(c);
    Some(vec![Apron { left: e - own, right: -e, fence: 0. }, Apron { left: gap + e, right: gap + far - e, fence: 0. }])
}

// Hwaseo (#797, #46459): a disused platform between the two Gyeongbu roads,
// now a bed of grass and round shrubs. The Line 1 roads are 21 m apart.
struct Garden {
    gap: f64,
    open: f64,
    from: f64,
    to: f64,
}
const GARDEN: Garden = Garden { gap: 21.1, open: 12.6, from: -134.5, to: 117.5 };
fn has_garden(c: &Course, st: &Platform) -> bool {
    st.stop.code == "P154" && c.line.code.starts_with("K1")
}

// Cheonan (#25340, #27916, #27933): two low islands for the Gyeongbu line east of
// the Line 1 ones. Offsets of their four roads from the road for Sinchang, and
// that of the opposite Line 1 road, read from the OSM tracks every 50 m, starting at
// `CHEONAN_FIRST`, measured from the stop.
#[rustfmt::skip]
const CHEONAN: [[f64; 5]; 7] = [
    [-35.5, -46., -50.8, -62., 32.1], [-35.8, -46.3, -50.6, -62.2, 32.1], [-35.9, -46.1, -50.3, -62.4, 32.1], [-35.5, -45.9, -49.9, -62.8, 32.4],
    [-34.9, -45.6, -49.9, -62.8, 32.3], [-34.6, -45.5, -50., -62.5, 32.1], [-34.4, -45.5, -50.1, -62.3, 31.7],
];
const CHEONAN_FIRST: f64 = -213.;
// The four roads south of the Line 1 platforms, every 10 m from 87 m, where the road for
// Sinchang closes up to them.
#[rustfmt::skip]
const CHEONAN_SOUTH: [[f64; 4]; 18] = [
    [-32.9, -44.4, -48.8, -60.8], [-32.1, -43.6, -48., -60.1], [-31., -42.5, -46.9, -59.], [-29.9, -41.5, -45.9, -57.9],
    [-28.8, -40.4, -44.8, -56.8], [-27.6, -39.3, -43.6, -55.5], [-27.7, -39.4, -43.6, -55.6], [-27.7, -39.5, -43.7, -55.6],
    [-27.8, -39.6, -43.8, -55.7], [-27.9, -39.7, -43.9, -55.8], [-27.9, -39.8, -44., -55.8], [-28., -40., -44., -55.9],
    [-28., -40., -44.1, -55.9], [-28., -40., -44.1, -55.9], [-28., -40., -44.1, -55.3], [-28., -40., -44.2, -54.3],
    [-28.1, -40., -44.3, -53.2], [-28.1, -40., -44.4, -52.2],
];
/// Both ends of the low islands there (OSM 624352454 and 624352457). 정차점에서 잰다.
const CHEONAN_LOW: [f64; 2] = [-83., 317.];
/// 그 섬들의 자갈 바닥이 섬의 끝을 지나 뻗는 길이. 수원의 바닥(정차점에서 -330 m까지)을 따른 추정이다.
const CHEONAN_BED: f64 = 30.;
/// 천안의 낮은 섬과 그 끝 너머에 깐 자갈 바닥의 높이. 섬의 몸통은 레일 밑 0.6 m에서 끝나는데 땅은 1.8~2.4 m 밑이라, 바닥이 없으면
/// 섬의 끝이 떠 있다. 사진 26866에서는 끝 너머가 레일과 비슷한 높이의 평평한 자갈이다. 바깥 끝은 땅속까지 비탈로 내린다(길이와 깊이는
/// 추정).
fn cheonan_floor(t: f64) -> f64 {
    const FALL: [f64; 2] = [6., 2.];
    let out = js::max(CHEONAN_LOW[0] - t, t - CHEONAN_LOW[1]);
    -0.6 - FALL[1] * smoothstep(CHEONAN_BED - FALL[0], CHEONAN_BED, out)
}
fn beside_road(c: &Course, st: &Platform, d: f64, n: usize) -> f64 {
    // 섬은 배경 선로와 열차가 놓이는 지도의 마디에 맞춘다. 웹의 표는 남쪽에서 5 m, 북쪽 끝에서 2 m까지 벗어나 본선이 섬을 지난다.
    if !WEB_LOOK && let Some(x) = super::dujeong_flyover::road_at_cheonan(c, n - 1, d) {
        return x;
    }
    let t = (d - st.d) * c.dir;
    let u = clamp((t - CHEONAN_FIRST) / 50., 0., 6.);
    let at = |n: usize| between(|k| CHEONAN[k][n - 1], CHEONAN.len(), u);
    let v = clamp((t - 87.) / 10., 0., CHEONAN_SOUTH.len() as f64 - 1.);
    let south = between(|k| CHEONAN_SOUTH[k][n - 1], CHEONAN_SOUTH.len(), v);
    let x = at(n) + (south - at(n)) * smoothstep(37., 87., t);
    // The opposite Line 1 road closes up as well.
    if c.dir == 1. { x } else { at(5) + (gap_at(c, d) - at(5)) * smoothstep(37., 87., t) - x }
}
/// Distance between the two Line 1 roads near a station with other roads in
/// between.
pub fn wide_spread(c: &Course, st: &Platform, d: f64) -> Option<f64> {
    let t = (d - st.d) * c.dir;
    if has_garden(c, st) {
        return Some(GARDEN.open + (GARDEN.gap - GARDEN.open) * (1. - smoothstep(150., 360., js::abs(t + 22.5))));
    }
    let Plan { open, gap, rise, fall, .. } = plan_of(c, st)?;
    Some(open + (gap - open) * smoothstep(rise[0], rise[1], t) * (1. - smoothstep(fall[0], fall[1], t)))
}
/// The value at `u` between the neighbours in a row.
fn between(at: impl Fn(usize) -> f64, len: usize, u: f64) -> f64 {
    let k = js::min(len as f64 - 2., js::floor(u));
    let n = k as usize;
    at(n) + (at(n + 1) - at(n)) * (u - k)
}
fn mapped(plan: &Plan, t: f64, n: usize) -> f64 {
    let len = plan.roads.len();
    between(|k| plan.roads[k][n], len, clamp((t - plan.roads[0][0]) / 50., 0., len as f64 - 1.))
}
/// One of the roads in between, from 1 in the east, in the player's frame. All
/// of them keep clear of the inner roads of the two islands.
fn wide_road(c: &Course, st: &Platform, plan: &Plan, d: f64, n: usize) -> f64 {
    if let Some(x) = on_the_map(c, st, d) {
        return x[n - 1];
    }
    let suwon = c.line.shared && st.stop.code == "P155";
    if suwon && matches!(n, 2 | 3) && let Some(mains) = suwon_mains(c, d) {
        return mains[n - 2];
    }
    let t = (d - st.d) * c.dir;
    let gap = gap_at(c, d);
    // The two islands at Suwon part from the main line at different rates. `at` counts from the road for Cheonan.
    let [near, far] = if suwon { [siding_at(c, d), gap - far_siding_at(c, d)] } else { [siding_at(c, d); 2] };
    let [near, far] = if c.dir == 1. { [near, far] } else { [far, near] };
    let inner = near + 4.3;
    // At Byeongjeom the opposite road is on the inner face of its island.
    let outer = if st.siding.as_deref() == Some("beside") { 4.3 } else { far + 4.3 };
    // Two roads leave each other room where the islands are drawn wider than mapped.
    let pair = plan.roads[0].len() == 3;
    let at = |n: usize| {
        let room = |k: usize| if pair { k as f64 * 4.2 } else { 0. };
        clamp(mapped(plan, t, n), inner + room(n - 1), gap - outer - if pair { (2. - n as f64) * 4.2 } else { 0. })
    };
    let mut x = at(n);
    // Three roads: the middle one is centred along the platforms.
    if n == 2 && plan.roads[0].len() == 4 {
        x += ((at(1) + at(3)) / 2. - x) * (1. - smoothstep(112., 150., js::abs(t)));
    }
    if c.dir == 1. { x } else { gap - x }
}

/// The four roads of the low islands at Suwon as mapped, where the lines share one map.
fn on_the_map(c: &Course, st: &Platform, d: f64) -> Option<[f64; 4]> {
    (c.line.shared && st.stop.code == "P155").then(|| suwon_yard(c, d)).flatten()
}

fn in_throat(c: &Course, t: f64, far: usize) -> f64 {
    let row = &THROAT[if c.dir > 0. { 0 } else { 1 }][far];
    between(|k| row[k], row.len(), clamp((t - LAST) / 25., 0., row.len() as f64 - 1.))
}
/// The main road for one direction, or nothing where it is not modelled.
pub fn suwon_main(c: &Course, st: &Platform, d: f64, down: bool) -> Option<f64> {
    let plan = plan_of(c, st)?;
    let t = (d - st.d) * c.dir;
    let near = down == (c.dir == 1.);
    let inner = siding_at(c, d);
    if t < FIRST {
        return mains_to_suwon(c, d).filter(|_| c.line.shared).map(|mains| mains[usize::from(!down)]);
    }
    let join = if near { inner } else { far_siding_at(c, d) };
    if t >= if down { JOINED } else { UP_JOINED } {
        return Some(join);
    }
    if let Some(x) = on_the_map(c, st, d) {
        let x = x[if down { 1 } else { 2 }];
        // South of the station the main road runs into the express one, which
        // carries the rails from where the two are about 1.5 m apart.
        let apart = if t > LAST { smoothstep(0.9, 1.9, js::abs(x - join)) } else { 1. };
        return Some(join + (x - join) * apart);
    }
    let road = || wide_road(c, st, plan, d, if down { 2 } else { 3 });
    if t <= LAST - 30. {
        return Some(road());
    }
    let x = in_throat(c, t, if near { 0 } else { 1 });
    Some(if t < LAST {
        road() * (LAST - t) / 30. + x * (1. - (LAST - t) / 30.)
    } else {
        x + (join - x) * smoothstep(JOINED - 90., JOINED, t)
    })
}

/// The Gyeongbu roads between the two Line 1 roads of Suwon, Byeongjeom or
/// Dujeong, from the player's side. Beyond the mapped rows they keep the last
/// offsets, which is an estimate.
pub fn between_roads(c: &Course, d: f64) -> Vec<f64> {
    let st = c.nearest(d);
    let Some(plan) = plan_of(c, st).filter(|_| !st.absent) else { return vec![] };
    let t = (d - st.d) * c.dir;
    let mut roads: Vec<f64> = if st.stop.code == "P155" && t > LAST {
        [true, false].iter().filter_map(|&down| suwon_main(c, st, d, down)).collect()
    } else {
        (1..plan.roads[0].len()).map(|n| wide_road(c, st, plan, d, n)).collect()
    };
    js::sort_by(&mut roads, |a, b| a - b);
    roads
}
/// Where a mast may stand between two tracks: halfway, or halfway between two
/// of the roads in between that leave it room on both sides.
/// 위의 표에는 지도의 측선이 없다. 두정의 남쪽에서는 그 한가운데로 측선이 지나 기초가 레일 사이에 섰다. 그런 자리에서는 가장 가까운
/// 빈자리로 옮기고, 없으면 세우지 않는다.
pub fn mast_between(c: &Course, d: f64, lo: f64, hi: f64) -> Option<f64> {
    const APART: f64 = 4.6;
    let middle = (lo + hi) / 2.;
    let mut roads = vec![lo];
    roads.extend(between_roads(c, d).into_iter().filter(|x| *x > lo + 0.1 && *x < hi - 0.1));
    roads.push(hi);
    let usual = if roads.len() == 2 {
        middle
    } else {
        let free = roads.windows(2).filter(|w| w[1] - w[0] >= APART).map(|w| (w[0] + w[1]) / 2.);
        free.min_by(|a, b| js::abs(a - middle).total_cmp(&js::abs(b - middle)))?
    };
    // 대피선에서 갈라지는 첫 칸은 지도의 측선이 아니라 줄기가 그린다.
    let leads = crossovers(c, d);
    let taken = |x: f64| leads.iter().flatten().any(|r| js::abs(r - x) < ASIDE) || on_siding(c, d, x);
    if WEB_LOOK || !taken(usual) {
        return Some(usual);
    }
    /// 열차 너비의 반과 받침의 반은 1.93 m다(catenary.rs의 `off_roads`).
    const LEAST: f64 = 2.;
    const STEP: f64 = 0.1;
    let room = |x: f64| js::min_of(roads.iter().map(|r| js::abs(r - x)));
    let beside = || js::through(1., js::floor((hi - lo) / STEP), 1.).flat_map(move |k| [usual - k * STEP, usual + k * STEP]).filter(move |x| *x > lo && *x < hi);
    [APART / 2., LEAST].into_iter().find_map(|least| beside().find(|x| room(*x) >= least && !taken(*x)))
}

struct Spot<'a> {
    st: &'a Platform,
    plan: Option<&'static Plan>,
    four: Option<&'static Four>,
    d: f64,
    t: f64,
    p: Frame,
    x: f64,
}
/// Indices of the stations with a plan.
struct Near(Vec<usize>);
fn locate(c: &Course, x: f64, z: f64) -> Option<Spot<'_>> {
    let near = c.memo.get(|| {
        Near(c.stations.iter().enumerate().filter(|(_, st)| plan_of(c, st).is_some() || four_of(c, st).is_some()).map(|(i, _)| i).collect())
    });
    let close = |st: &&Platform| js::pow(x - st.stop.x, 2.) + js::pow(z - st.stop.y, 2.) < 760. * 760.;
    let st = near.0.iter().map(|&i| &c.stations[i]).find(close)?;
    let mut d = st.d;
    let mut p = c.frame(d);
    for _ in 0..4 {
        d += (x - p.x) * p.dx + (z - p.z) * p.dz;
        p = c.frame(d);
    }
    let across = p.flat((z - p.z) * p.dx - (x - p.x) * p.dz);
    Some(Spot { st, plan: plan_of(c, st), four: four_of(c, st), d, t: (d - st.d) * c.dir, p, x: across })
}
/// 수원 북쪽에서 완행 상행의 바깥을 나란히 달리는 측선과 거기서 이어지는 유치선(OSM)의 마디. 상행에서 3.5~6.2 m라, 5.8 m 안의
/// 조각을 가리는 보통의 여유로는 가운데의 몇 칸만 남았다.
const SUWON_SIDING: [[f64; 2]; 5] = [[1781.2, 33029.6], [1753.1, 32957.7], [1729., 32888.6], [1706.3, 32837.2], [1684.4, 32784.6]];
/// 이 자리가 그 측선 위인가.
pub fn on_suwon_siding(x: f64, z: f64) -> bool {
    SUWON_SIDING.windows(2).any(|w| {
        let ([a, b], [u, v]) = (w[0], w[1]);
        let (dx, dz) = (u - a, v - b);
        let t = clamp(((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz), 0., 1.);
        js::hypot(&[a + t * dx - x, b + t * dz - z]) < 0.8
    })
}
/// 수원 북쪽에서 급행의 안쪽 선로와 갈라져 나란히 달리는 경부 본선의 조각인가. 둘은 4~5.8 m 떨어져 있어 보통의 여유로는 가려지는데, 줄기는
/// 급행의 선로만 그려 간선열차 밑의 레일이 상행에서 220 m, 하행에서 50 m쯤 비었다. 갈라지는 자리부터 본선의 첫 칸까지는
/// 이음이 그리므로(suwon_mains.rs) 거기서 시작한다. 그보다 북쪽의 조각을 남기면 서울 급행의 장면에서 레일이 두 벌이 된다.
pub fn on_suwon_main(c: &Course, [x, z, u, v]: [f64; 4]) -> bool {
    /// 본선의 하행과 상행이 지나는 점.
    struct Mains([Vec<[f64; 2]>; 2]);
    if WEB_LOOK || !c.line.shared {
        return false;
    }
    let make = || {
        let Some(st) = c.stations.iter().find(|st| st.stop.code == "P155") else { return Mains([vec![], vec![]]) };
        let place = |t: f64, road: usize| {
            let d = st.d + t * c.dir;
            let p = c.place(d, mains_to_suwon(c, d)?[road] * c.layout_sign(d), 0.);
            Some([p.x, p.z])
        };
        Mains([0, 1].map(|road| js::upto(suwon_mains::FROM[road], -291., 10.).chain([-291.]).filter_map(|t| place(t, road)).collect()))
    };
    let on = |road: &[[f64; 2]], x: f64, z: f64| {
        road.windows(2).any(|w| {
            let ([a, b], [u, v]) = (w[0], w[1]);
            let (dx, dz) = (u - a, v - b);
            let t = clamp(((x - a) * dx + (z - b) * dz) / (dx * dx + dz * dz), 0., 1.);
            js::hypot(&[a + t * dx - x, b + t * dz - z]) < 0.8
        })
    };
    c.memo.peek(make).0.iter().any(|road| [0., 0.5, 1.].into_iter().all(|t| on(road, x + (u - x) * t, z + (v - z) * t)))
}
/// 수원 북쪽에서 두 본선의 조각을 중심선에 옮긴다. 지도의 하행은 -400~-305 m에서만 중심선과 0.62 m까지 다른데, 두 본선의 간격도
/// 거기서만 4.7 m에서 5.4 m로 부푼다. 중심선의 간격은 4.55~4.8 m로 고르고, 간선열차도 중심선을 달린다. 한 끝만 본선에 닿는
/// 조각은 그 끝만 따라 옮긴다. 구내의 표가 시작하는 데부터는 지도의 자리 그대로다.
fn onto_suwon_mains(c: &Course, row: [f64; 4], at: &Spot) -> Option<([f64; 4], bool)> {
    /// 한 선로로 볼 옆 거리.
    const SAME: f64 = 0.8;
    if WEB_LOOK || !c.line.shared || at.st.stop.code != "P155" || !(-600. ..-150.).contains(&at.t) {
        return None;
    }
    let end = |x: f64, z: f64| {
        let e = locate(c, x, z)?;
        [true, false].into_iter().find_map(|down| {
            let p = c.place(e.d, suwon_main(c, e.st, e.d, down)? * c.layout_sign(e.d), 0.);
            let to = if on_the_map(c, e.st, e.d).is_none() { [p.x, p.z] } else { [x, z] };
            (js::hypot(&[p.x - x, p.z - z]) < SAME).then_some((down, to))
        })
    };
    let (a, b) = (end(row[0], row[1]), end(row[2], row[3]));
    let ([x, z], [u, v]) = (a.map_or([row[0], row[1]], |a| a.1), b.map_or([row[2], row[3]], |b| b.1));
    match (a, b) {
        (Some(a), Some(b)) if a.0 == b.0 => Some(([x, z, u, v], true)),
        (None, None) => None,
        _ => (at.t < FIRST).then_some(([x, z, u, v], false)),
    }
}
/// A mapped side track between the Line 1 roads, and whether it is one of the
/// Gyeongbu roads. These stay and the rest give way to the modelled sidings.
pub fn wide_row(c: &Course, row: [f64; 4]) -> Option<([f64; 4], bool)> {
    let Some(at) = locate(c, (row[0] + row[2]) / 2., (row[1] + row[3]) / 2.) else { return Some((row, false)) };
    if let Some(plan) = at.four {
        return four_row(c, row, plan, &at);
    }
    let plan = at.plan?;
    if let Some(main) = onto_suwon_mains(c, row, &at) {
        return Some(main);
    }
    if at.st.stop.code == "P168" && (on_dujeong_middle(row) || on_path(&DUJEONG_LEAVING, row) || on_path(&DUJEONG_STRAIGHT, row)) {
        return Some((row, true));
    }
    if at.st.stop.code == "P155" && at.t > LAST && at.t < JOINED {
        let inner = siding_at(c, at.d);
        let (near, far) = (at.x - inner, far_siding_at(c, at.d) - at.x);
        // 상행은 8번에서 나와 두 선로의 사이를 달린다. 그 선로는 줄기가 그리므로 지도의 조각을 한 벌 더 놓지 않는다.
        let own = !WEB_LOOK && js::abs(at.x) < 1.5;
        // Roads 4 and 7 run on beside the express ones until they join them.
        return Some((row, !own && js::min(near, far) > 1.5));
    }
    if at.t < plan.roads[0][0] || at.t > plan.roads[plan.roads.len() - 1][0] {
        return Some((row, false));
    }
    if let Some(roads) = on_the_map(c, at.st, at.d) {
        // Mapped rows already lie where the roads are.
        return roads.iter().any(|x| js::abs(x - at.x) < 1.3).then_some((row, true)).or((at.x < 2.6 || at.x > gap_at(c, at.d) - 2.6).then_some((row, false)));
    }
    let gap = gap_at(c, at.d);
    let q = if c.dir == 1. { at.x } else { gap - at.x };
    if q < 2.6 || q > gap - 2.6 {
        return Some((row, false));
    }
    let n = (1..plan.roads[0].len()).find(|&n| js::abs(mapped(plan, at.t, n) - q) < 1.3)?;
    let end = |x: f64, z: f64| {
        let e = locate(c, x, z).unwrap();
        let from = mapped(plan, e.t, n);
        let shift = wide_road(c, e.st, plan, e.d, n) - if c.dir == 1. { from } else { gap_at(c, e.d) - from };
        [x - shift * e.p.dz, z + shift * e.p.dx]
    };
    let ([x, z], [u, v]) = (end(row[0], row[1]), end(row[2], row[3]));
    Some(([x, z, u, v], true))
}
/// The loops follow the high islands, which are drawn straight and evenly wide.
fn four_row(c: &Course, row: [f64; 4], plan: &Four, at: &Spot) -> Option<([f64; 4], bool)> {
    /// 지도의 조각은 20 m를 넘지 않아, 가운데가 이만큼 먼 조각의 두 끝은 옮기지 않는다.
    const HALF: f64 = 10.;
    let middle = js::abs(at.t) < 170.;
    // 옮기는 몫이 0이 되는 데까지 셈한다. 그 앞에서 끊으면 이어진 두 조각의 끝이 0.6 m까지 어긋난다.
    if js::abs(at.t) >= LOOP_FADE[1] + HALF {
        return Some((row, false));
    }
    let read = |t: f64| {
        let u = clamp((t + 250.) / 50., 0., 10.);
        let [l, m, r] = [0, 1, 2].map(|n| between(|k| plan.mapped[k][n], plan.mapped.len(), u));
        if c.dir == 1. { [l, m, r] } else { [r, m, l] }
    };
    // 반대쪽 본선은 배치의 자리에서 잰다. 지도의 간격은 승강장을 따라 4 m 넘게 바뀌는데 배치의 간격은 승강장 옆에서 한결같고, 땅에
    // 놓을 때 지도의 자리로 옮겨진다(warp.rs). 지도의 간격과 섬의 간격을 그대로 쓰면 오산 북쪽에서 레일이 대피선을 달리는 열차에서
    // 3.4 m까지 벗어났다.
    let opposite = |d: f64, web: f64| if WEB_LOOK { web } else { gap_at(c, d) };
    let across = opposite(at.d, read(at.t)[1]);
    if at.x > -2.6 && at.x < across + 2.6 {
        return (!middle).then_some((row, false));
    }
    let [own, far] = plan.sides(c);
    let end = |x: f64, z: f64| {
        let Some(e) = locate(c, x, z) else { return [x, z] };
        let [l, m, r] = read(e.t);
        let (m, gap) = (opposite(e.d, m), opposite(e.d, 4.3 + 2. * plan.near));
        // The loop itself goes exactly to its place, and roads beyond it keep
        // their distance from it.
        let (from, to) = if at.x < 0. { (-l, -own) } else { (m + r, gap + far) };
        let fade = 1. - smoothstep(LOOP_FADE[0], LOOP_FADE[1], js::abs(e.t));
        let shift = fade * if js::abs(e.x - from) < 1.3 { to - e.x } else { to - from };
        [x - shift * e.p.dz, z + shift * e.p.dx]
    };
    let ([x, z], [u, v]) = (end(row[0], row[1]), end(row[2], row[3]));
    Some(([x, z, u, v], middle))
}
/// 급행을 먼저 보내는 완행이 들어가는 대피선의 조각을, 두 끝이 그 열차가 달리는 자리에 오게 옮긴 것. 지도의 마디는 고르게 이은
/// 표에서 0.5 m까지 벗어나 있어, 병점과 오산, 평택에서 열차가 레일의 옆을 달렸다. 끝의 자리만으로 정하므로 이어진 조각은
/// 옮긴 뒤에도 이어진다.
pub fn onto_refuge_road(c: &Course, [x, z, u, v]: [f64; 4]) -> [f64; 4] {
    if WEB_LOOK {
        return [x, z, u, v];
    }
    let end = |x: f64, z: f64| on_refuge(c, [x, z]).unwrap_or([x, z]);
    let ([x, z], [u, v]) = (end(x, z), end(u, v));
    [x, z, u, v]
}
/// 그 대피선에서 0.6 m 안의 점이면, 그 옆에서 열차가 달리는 자리.
fn on_refuge(c: &Course, [x, z]: [f64; 2]) -> Option<[f64; 2]> {
    let e = locate(c, x, z).filter(|e| matches!(&*e.st.stop.code, "P157" | "P160" | "P165" | "P166"))?;
    let shift = near_refuge(c, e.d, e.x)? - e.x;
    Some([x - shift * e.p.dz, z + shift * e.p.dx])
}
/// `onto_refuge_road`가 옮긴 끝 `at`에서 `own` 쪽으로 나가는 레일의 방향. 두 끝만 옮기고 방향을 이웃 토막에서 얻으면, 분기기의
/// 둘레에서 레일이 갈라지는 선로 쪽으로 굽어 열차에서 0.18 m까지 벗어났다(셈). 대피선에 놓이지 않은 끝에서는 없다.
pub fn refuge_way(c: &Course, at: [f64; 2], own: [f64; 2]) -> Option<[f64; 2]> {
    /// 앞뒤로 이만큼 떨어진 두 자리를 잇는다.
    const HALF: f64 = 0.5;
    if WEB_LOOK {
        return None;
    }
    let beside = |s: f64| on_refuge(c, [at[0] + own[0] * s, at[1] + own[1] * s]);
    let ([x, z], [u, v]) = (beside(-HALF)?, beside(HALF)?);
    let long = js::hypot(&[u - x, v - z]);
    Some(way_along(own, [(u - x) / long, (v - z) / long]))
}
/// On one of the low platforms, with some room for a mast.
pub fn on_suwon_island(c: &Course, x: f64, z: f64) -> bool {
    let Some(at) = locate(c, x, z) else { return false };
    if at.st.stop.code != "P155" {
        return false;
    }
    let Some(plan) = at.plan else { return false };
    [1, 3].into_iter().zip(SUWON_LOW).any(|(n, [from, to])| {
        if at.t < from - ROOM || at.t > to + ROOM {
            return false;
        }
        let (a, b) = (wide_road(c, at.st, plan, at.d, n), wide_road(c, at.st, plan, at.d, n + 1));
        at.x > js::min(a, b) + 1.2 - ROOM && at.x < js::max(a, b) - 1.2 + ROOM
    })
}

/// 천안의 경부선 낮은 섬 둘 위인가. 섬은 `wide_yards`가 짓는 자리와 같다.
pub fn on_cheonan_island(c: &Course, x: f64, z: f64) -> bool {
    if !c.line.code.starts_with("K1") {
        return false;
    }
    let close = |st: &&Platform| st.stop.code == "P169" && !st.absent && (x - st.stop.x).hypot(z - st.stop.y) < 420.;
    let Some(st) = c.stations.iter().find(close) else { return false };
    let mut d = st.d;
    let mut p = c.frame(d);
    for _ in 0..4 {
        d += (x - p.x) * p.dx + (z - p.z) * p.dz;
        p = c.frame(d);
    }
    let t = (d - st.d) * c.dir;
    if t < CHEONAN_LOW[0] - ROOM || t > CHEONAN_LOW[1] + ROOM {
        return false;
    }
    let across = p.flat((z - p.z) * p.dx - (x - p.x) * p.dz);
    [1, 3].into_iter().any(|n| {
        let (a, b) = (beside_road(c, st, d, n), beside_road(c, st, d, n + 1));
        across > js::min(a, b) + RIM - ROOM && across < js::max(a, b) - RIM + ROOM
    })
}

pub fn wide_yards(b: &Batch, a: f64, z: f64) {
    let c = &*b.course;
    for st in &c.stations {
        if let Some(plan) = four_of(c, st) {
            four_yard(b, st, plan, a, z);
        }
        if has_garden(c, st) && !st.absent {
            shrub_bed(b, st, a, z);
        }
        if c.line.code.starts_with("K1") && st.stop.code == "P169" && !st.absent {
            for n in [1, 3] {
                let road = |d: f64, n: usize| beside_road(c, st, d, n);
                let axis = |d: f64| (road(d, n) + road(d, n + 1)) / 2.;
                let half = |d: f64| js::abs(road(d, n + 1) - road(d, n)) / 2. - RIM;
                let [p, q] = reach(b, st, [a, z], [CHEONAN_LOW[0] - CHEONAN_BED, CHEONAN_LOW[1] + CHEONAN_BED]);
                if q - p > 0.05 && !WEB_LOOK {
                    // 두 가장자리는 수원처럼 선로의 가운데에서 1.5 m라, 그 선로의 자갈에 묻힌다.
                    let wide = |d: f64| js::max(0.1, half(d) + RIM - 1.5);
                    let height = |d: f64, _: f64, _: f64| cheonan_floor((d - st.d) * c.dir);
                    let bed = Sweep { shift: Some(&axis), stretch: Some(&wide), height: Some(&height), ..Sweep::default() };
                    b.sweep_with(ballast(&b.kit), p, q, &[P(-1., -0.6), P(1., -0.6)], 0xb9b2a4, 1.48, 2., bed);
                }
                low_platform(
                    b,
                    st,
                    a,
                    z,
                    Low { wrap: false, closed: !WEB_LOOK, from: CHEONAN_LOW[0], to: CHEONAN_LOW[1], hall: None, paving: 0x77706b, arched: None, axis: &axis, half: &half },
                );
            }
        }
        let Some(plan) = plan_of(c, st) else { continue };
        // Ballast between the roads, where the plain between two banks would show.
        let [from, to] = [plan.roads[0][0] - 30., plan.roads[plan.roads.len() - 1][0] + 60.].map(|t| st.d + c.dir * t);
        let (s, e) = (js::max(a, js::min(from, to)), js::min(z, js::max(from, to)));
        let half = plan.gap / 2. - 1.5;
        if e - s > 0.05 {
            let axis = |d: f64| gap_at(c, d) / 2.;
            let width = |d: f64| (gap_at(c, d) / 2. - 1.5) / half;
            let bed = Sweep { shift: Some(&axis), stretch: Some(&width), ..Sweep::default() };
            b.sweep_with(ballast(&b.kit), s, e, &[P(-half, -0.6), P(half, -0.6)], 0xb9b2a4, 1.48, 2., bed);
        }
        if st.stop.code == "P155" {
            for (n, [from, to]) in [1, 3].into_iter().zip(SUWON_LOW) {
                let road = |d: f64, n: usize| wide_road(c, st, plan, d, n);
                let axis = |d: f64| (road(d, n) + road(d, n + 1)) / 2.;
                let half = |d: f64| js::abs(road(d, n + 1) - road(d, n)) / 2. - RIM;
                let hall = Some([-161., -57.]);
                low_platform(b, st, a, z, Low { wrap: false, closed: false, from, to, hall, paving: 0xbfc2b8, arched: Some([0x5d9a70, 0x557f67]), axis: &axis, half: &half });
            }
        }
    }
}
/// One of the low islands for the Gyeongbu line, between `from` and `to`.
struct Low<'a> {
    /// Yellow warning wraps round the posts.
    wrap: bool,
    /// 두 끝을 난간과 점자블록이 가로막는지. 사진으로 본 천안(26866)만 그렇다.
    closed: bool,
    from: f64,
    to: f64,
    /// Part covered by the station building.
    hall: Option<[f64; 2]>,
    paving: u32,
    /// Colours of the edge and the top of an arched canopy. With it come block paving, a pale
    /// kerb, railings and a waiting room (#26378, #25519, #37435).
    arched: Option<[u32; 2]>,
    axis: &'a dyn Fn(f64) -> f64,
    half: &'a dyn Fn(f64) -> f64,
}
fn reach(b: &Batch, st: &Platform, [a, z]: [f64; 2], [p, q]: [f64; 2]) -> [f64; 2] {
    let (u, v) = (st.d + b.course.dir * p, st.d + b.course.dir * q);
    [js::max(a, js::min(u, v)), js::min(z, js::max(u, v))]
}
/// Part of the low islands below the station building.
fn roofless(code: &str) -> Option<[f64; 2]> {
    match code {
        "P160" => Some([-126.9, -46.2]),
        "P163" => Some([-104.8, -26.]),
        "P166" => Some([-18.5, 59.3]),
        _ => None,
    }
}
fn four_yard(b: &Batch, st: &Platform, plan: &Four, a: f64, z: f64) {
    let c = &*b.course;
    let gap = gap_at(c, st.d);
    let [own, far] = plan.sides(c);
    let [p, q] = reach(b, st, [a, z], [-128., 128.]);
    if q - p >= 0.05 {
        b.sweep(ballast(&b.kit), p, q, &[P(-own - 2.6, -0.6), P(gap + far + 2.6, -0.6)], 0xb9b2a4, 1.48, 2.);
    }
    let [p, q] = reach(b, st, [a, z], plan.low);
    if q - p < 0.05 {
        return;
    }
    for away in [false, true] {
        let axis = |d: f64| low_axis(c, st, plan, away, d);
        let half = |d: f64| js::max(0.5, low_half(c, plan, d, axis(d)));
        let [from, to] = low_ends(c, st, plan, away);
        let hall = roofless(&st.stop.code);
        let pyeongtaek = st.stop.code == "P165";
        // Blue edge and blocks (#25519, #37434).
        let (paving, arched) = if pyeongtaek { (0x9a9c9a, Some([0x4f8ab5, 0x5b88a3])) } else { (plan.paving, None) };
        low_platform(b, st, a, z, Low { wrap: pyeongtaek, closed: false, from, to, hall, paving, arched, axis: &axis, half: &half });
    }
}
/// The middle of a low island. Beyond the high islands, which are drawn straight, it stays in the
/// middle between the Line 1 road and the main one next to it.
fn low_axis(c: &Course, st: &Platform, plan: &Four, away: bool, d: f64) -> f64 {
    let own = gap_at(c, st.d);
    let x = if away { own - plan.near / 2. } else { plan.near / 2. };
    let main = open_roads(c, d).map_or_else(|| [siding_at(c, d), far_siding_at(c, d)], |r| [r[2][0], r[3][0]]);
    let gap = gap_at(c, d);
    let near = main.map(|m| if away { gap - m } else { m }).into_iter().fold(f64::INFINITY, js::min);
    let middle = if away { gap - near / 2. } else { near / 2. };
    x + (middle - x) * smoothstep(110., 150., js::abs(d - st.d))
}
/// Half the width the roads around `axis` leave. They draw together again before the ends of the
/// platforms.
fn low_half(c: &Course, plan: &Four, d: f64, axis: f64) -> f64 {
    let main = open_roads(c, d).map_or_else(|| vec![siding_at(c, d), far_siding_at(c, d)], |r| r.iter().map(|r| r[0]).collect());
    let roads = main.into_iter().chain([0., gap_at(c, d)]);
    js::min(plan.near / 2., roads.map(|r| js::abs(r - axis)).fold(f64::INFINITY, js::min)) - RIM
}
/// Both ends of a low island: the mapped ones, or where the roads drawn here leave less than 2 m.
fn low_ends(c: &Course, st: &Platform, plan: &Four, away: bool) -> [f64; 2] {
    let fits = |u: f64| {
        let d = st.d + c.dir * u;
        low_half(c, plan, d, low_axis(c, st, plan, away, d)) >= 1.
    };
    plan.low.map(|end| {
        let way = js::sign(end);
        let mut u = 0.;
        while u < js::abs(end) {
            let next = js::min(u + 2., js::abs(end));
            if !fits(way * next) {
                return way * u;
            }
            u = next;
        }
        end
    })
}

/// 그 방향의 간선열차가 서는 낮은 섬의 두 끝을 그린 대로, 노선의 거리로 작은 쪽부터.
#[cfg(test)]
pub(crate) fn low_island(c: &Course, st: &Platform, down: bool) -> Option<[f64; 2]> {
    let ends = match &*st.stop.code {
        "P155" => SUWON_LOW[usize::from(!down)],
        "P169" => CHEONAN_LOW,
        _ => low_ends(c, st, four_of(c, st)?, down != (c.dir == 1.)),
    };
    let [a, z] = ends.map(|t| st.d + c.dir * t);
    Some([js::min(a, z), js::max(a, z)])
}

#[cfg(test)]
mod low_tests {
    use super::*;
    use crate::seoul::network::Database;

    /// 낮은 섬은 두 끝까지 어느 선로에도 걸리지 않는다.
    #[test]
    fn the_low_islands_end_before_the_roads_close_in() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut seen = 0;
        for key in ["K1", "K1S"] {
            for c in db.trunk(key) {
                for st in &c.stations {
                    let Some(plan) = four_of(&c, st) else { continue };
                    for away in [false, true] {
                        let [from, to] = low_ends(&c, st, plan, away);
                        println!("{key} {} {} {away}: {from}~{to}, 지도 {:?}", c.dir, st.stop.name, plan.low);
                        if st.stop.code == "P165" {
                            assert!(to == plan.low[1], "{key} {}: 평택의 섬이 {to} m에서 끊김", c.dir);
                        }
                        assert!(to - from > 150., "{key} {} {}: {from}~{to}", c.dir, st.stop.name);
                        let mut u = from;
                        while u < to {
                            let d = st.d + c.dir * u;
                            let room = low_half(&c, plan, d, low_axis(&c, st, plan, away, d));
                            assert!(room > 0.9, "{key} {} {} {u}: {room}", c.dir, st.stop.name);
                            u += 1.;
                        }
                        seen += 1;
                    }
                }
            }
        }
        assert!(seen >= 16, "{seen}");
    }

    /// 오산, 평택, 성환의 섬 너머 대피선은 옆 본선에서 지도의 거리와 승강장 옆의 거리 사이에 놓인다. 급행을 먼저 보내는 완행이
    /// 그 거리로 달리므로(l1.rs의 `held_loops`), 벗어나면 열차가 레일 밖을 달린다.
    #[test]
    fn the_loops_beyond_the_islands_keep_beside_their_own_road() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let yards = crate::seoul::pack::yards();
        let (mut seen, mut parting, mut bad) = ([0; 2], 0, vec![]);
        for c in db.trunk("K1S") {
            for st in c.stations.iter().filter(|st| matches!(&*st.stop.code, "P160" | "P165" | "P166")) {
                let sides = four_of(&c, st).unwrap().sides(&c);
                let close = |r: &[f64; 4]| js::hypot(&[r[0] - st.stop.x, r[1] - st.stop.y]) < 330.;
                // 가운데 점의 역에서 잰 거리와, 가까운 본선에서 바깥으로 잰 거리.
                let away = |r: [f64; 4]| {
                    let at = locate(&c, (r[0] + r[2]) / 2., (r[1] + r[3]) / 2.).unwrap();
                    (at.t, usize::from(at.x > 0.), if at.x > 0. { at.x - gap_at(&c, at.d) } else { -at.x })
                };
                for row in yards.values().flat_map(|r| r.iter()).copied().filter(close) {
                    let (t, side, mapped) = away(row);
                    if js::abs(t) > 200. || js::abs(mapped - sides[side]) > 1.6 {
                        continue;
                    }
                    // 대피선에서 바깥 측선으로 갈라져 나가는 분기의 칸은 한 끝만 대피선이고 다른 끝은 측선과 함께 밀린다(평택 -154 m).
                    let ends = away([row[0], row[1], row[0], row[1]]).2 - away([row[2], row[3], row[2], row[3]]).2;
                    if js::abs(ends) > 0.08 * js::hypot(&[row[2] - row[0], row[3] - row[1]]) {
                        parting += 1;
                        continue;
                    }
                    let drawn = away(wide_row(&c, row).unwrap().0).2;
                    seen[side] += 1;
                    if drawn < js::min(mapped, sides[side]) - 0.3 || drawn > js::max(mapped, sides[side]) + 0.3 {
                        bad.push(format!("{} {} {t:+.0} m: 지도 {mapped:.2}, 섬 {:.2}, 그림 {drawn:.2}", c.dir, st.stop.name, sides[side]));
                    }
                }
            }
        }
        println!("{seen:?}칸, 갈라지는 {parting}칸");
        assert!(seen.iter().all(|n| *n > 100) && parting <= 2, "{seen:?} {parting}");
        assert!(bad.is_empty(), "{}칸 {bad:#?}", bad.len());
    }

    /// 네 역에서 옮겨 그리는 측선은 지도에서 이어진 조각끼리 그린 자리에서도 만난다. 서정리에서 0.6 m까지 어긋나 있었다.
    #[test]
    fn the_moved_sidings_of_the_four_stations_meet_end_to_end() {
        /// 본선에 걸려 그리지 않는 조각의 거리.
        const FOULED: f64 = 5.8;
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let yards = crate::seoul::pack::yards();
        for c in db.trunk("K1S") {
            for st in c.stations.iter().filter(|st| four_of(&c, st).is_some()) {
                let mut nodes: std::collections::HashMap<[u64; 2], Vec<[f64; 2]>> = Default::default();
                let (mut moved, mut worst) = (0, (0., 0.));
                for row in yards.values().flat_map(|r| r.iter()).copied() {
                    let ([x, z, u, v], wide) = match wide_row(&c, row) {
                        Some(drawn) if js::hypot(&[row[0] - st.stop.x, row[1] - st.stop.y]) < 330. => drawn,
                        _ => continue,
                    };
                    let at = locate(&c, (x + u) / 2., (z + v) / 2.).unwrap();
                    if !wide && at.x > -FOULED && at.x < gap_at(&c, at.d) + FOULED {
                        continue;
                    }
                    moved += usize::from([x, z, u, v] != row);
                    for (map, end) in [([row[0], row[1]], [x, z]), ([row[2], row[3]], [u, v])] {
                        let met = nodes.entry(map.map(f64::to_bits)).or_default();
                        for q in met.iter() {
                            let apart = js::hypot(&[q[0] - end[0], q[1] - end[1]]);
                            if apart > worst.0 {
                                worst = (apart, at.t);
                            }
                        }
                        met.push(end);
                    }
                }
                println!("{:+} {}: 옮긴 조각 {moved}, 가장 어긋난 끝 {:.3} m ({:+.0} m)", c.dir, st.stop.name, worst.0, worst.1);
                assert!(moved > 80 && worst.0 < 0.02, "{:+} {}: {moved} {worst:?}", c.dir, st.stop.name);
            }
        }
    }

    /// 두정의 가운데 측선은 구내의 표가 끝나는 자리에서 끊기지 않고 두 끝의 분기기까지 이어진다.
    #[test]
    fn the_middle_siding_of_dujeong_runs_from_end_to_end() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let yards = crate::seoul::pack::yards();
        let rows: Vec<[f64; 4]> = yards.values().flat_map(|r| r.iter()).copied().filter(|r| on_dujeong_middle(*r)).collect();
        let (low, high) = rows.iter().fold((f64::INFINITY, 0.), |(l, h), r| (js::min(l, js::min(r[1], r[3])), js::max(h, js::max(r[1], r[3]))));
        let long: f64 = rows.iter().map(|r| js::hypot(&[r[2] - r[0], r[3] - r[1]])).sum();
        println!("{} 칸, z {low}~{high}, {long:.1} m", rows.len());
        assert!(low < DUJEONG_APART[0] + 20. && high > DUJEONG_APART[1] - 20., "{low} {high}");
        assert!(js::abs(long - js::hypot(&[high - low, 60.])) < 12., "빠지거나 겹친 칸: {long}");
        for c in db.trunk("K1S") {
            for row in &rows {
                assert_eq!(wide_row(&c, *row), Some((*row, true)), "{}", c.dir);
            }
        }
    }

    /// 천안의 낮은 섬 한가운데는 섬 위이고, 섬 옆의 선로와 두 끝 너머는 아니다.
    #[test]
    fn masts_keep_off_the_low_islands_at_cheonan() {
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let mut seen = 0;
        for c in db.trunk("K1S") {
            let Some(st) = c.stations.iter().find(|st| st.stop.code == "P169" && !st.absent) else { continue };
            let point = |d: f64, x: f64| {
                let p = c.frame(d);
                [p.x - p.dz * p.onto(x), p.z + p.dx * p.onto(x)]
            };
            for t in [-70., 0., 120., 200., 300.] {
                let d = st.d + c.dir * t;
                for n in [1, 3] {
                    let (a, b) = (beside_road(&c, st, d, n), beside_road(&c, st, d, n + 1));
                    let [x, z] = point(d, (a + b) / 2.);
                    assert!(on_cheonan_island(&c, x, z), "{} {t} {n}", c.dir);
                    let [x, z] = point(d, a);
                    assert!(!on_cheonan_island(&c, x, z), "{} {t} {n}", c.dir);
                    seen += 1;
                }
            }
            let d = st.d + c.dir * (CHEONAN_LOW[0] - 12.);
            let [x, z] = point(d, (beside_road(&c, st, d, 1) + beside_road(&c, st, d, 2)) / 2.);
            assert!(!on_cheonan_island(&c, x, z), "{}", c.dir);
        }
        assert!(seen == 20, "{seen}");
    }

    /// 천안의 낮은 섬은 두 끝에서도 자갈 바닥에 앉는다. 바닥은 섬의 끝을 지나 이어지다 땅속으로 내려가고, 옆 선로의 가운데는 덮지
    /// 않는다. 끝의 난간은 섬 위에 있고 선로 쪽 가장자리를 비운다. 바닥이 없던 때에는 섬의 밑이 땅에서 1.2~1.7 m 떠 있었다.
    #[test]
    fn the_low_islands_at_cheonan_rest_on_the_ballast_at_both_ends() {
        use crate::model::Shape;
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let kit = crate::material::Surfaces::open();
        crate::scene::seoul_facades::load_seoul_trees(&kit);
        let (mut seen, mut bad) = (0, vec![]);
        for c in db.trunk("K1S") {
            let Some(st) = c.stations.iter().find(|st| st.stop.code == "P169" && !st.absent) else { continue };
            for (end, out) in [(CHEONAN_LOW[0], -1.), (CHEONAN_LOW[1], 1.)] {
                let (u, v) = (st.d + c.dir * (end - 35.), st.d + c.dir * (end + 35.));
                let b = Batch::new(&c, &kit, "");
                *b.boxes.borrow_mut() = Some(vec![]);
                wide_yards(&b, js::min(u, v), js::max(u, v));
                let boxes = b.boxes.take().unwrap_or_default();
                let model = b.finish();
                // 자갈의 삼각형을 땅 위의 자리로.
                let mut faces: Vec<[[f64; 3]; 3]> = vec![];
                for draw in model.draws.iter().filter(|d| d.material == ballast(&kit) && d.instances.is_empty()) {
                    let Shape::Standard(g) = &draw.shape else { continue };
                    let world = model.world(draw.node);
                    let point = |i: u32| {
                        let mut p = g.vertices[i as usize].p();
                        p.apply_matrix4(world);
                        [p.x, p.y, p.z]
                    };
                    faces.extend(g.indices.chunks_exact(3).map(|t| [point(t[0]), point(t[1]), point(t[2])]));
                }
                // 레일에서 잰 자갈 윗면. 자갈이 없으면 None이다.
                let top = |d: f64, x: f64| {
                    let at = c.place(d, x * c.layout_sign(d), 0.);
                    let area = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
                    let heights = faces.iter().filter_map(|t| {
                        let ([u, v, w], q) = (t.map(|p| [p[0], p[2]]), [at.x, at.z]);
                        let whole = area(u, v, w);
                        let k = [area(q, v, w), area(u, q, w), area(u, v, q)].map(|k| k / whole);
                        (whole.abs() > 1e-9 && k.iter().all(|k| *k >= 0.)).then(|| k[0] * t[0][1] + k[1] * t[1][1] + k[2] * t[2][1] - at.y)
                    });
                    heights.reduce(f64::max)
                };
                for n in [1, 3] {
                    let road = |d: f64, n: usize| beside_road(&c, st, d, n);
                    let axis = |d: f64| (road(d, n) + road(d, n + 1)) / 2.;
                    let half = |d: f64| js::abs(road(d, n + 1) - road(d, n)) / 2. - RIM;
                    for past in [-3., -0.3, 0.3, 2., 8., 20.] {
                        let d = st.d + c.dir * (end + out * past);
                        for k in [-0.9, 0., 0.9] {
                            let y = top(d, axis(d) + k * half(d));
                            if y.is_none_or(|y| (y + 0.6).abs() > 0.03) {
                                bad.push(format!("{:+} {end} {n}: 끝에서 {past} m, 옆 {k}: 바닥 {y:?}", c.dir));
                            }
                        }
                        for n in [n, n + 1] {
                            if top(d, road(d, n)).is_some() {
                                bad.push(format!("{:+} {end}: 끝에서 {past} m, {n}번째 선로를 덮음", c.dir));
                            }
                        }
                        seen += 1;
                    }
                    let d = st.d + c.dir * (end + out * (CHEONAN_BED - 0.3));
                    let last = top(d, axis(d));
                    if last.is_none_or(|y| y > -2.4) {
                        bad.push(format!("{:+} {end} {n}: 바닥의 바깥 끝 {last:?}", c.dir));
                    }
                    // 난간의 가로대 셋.
                    let across = |q: &&crate::scene::geometry::BoxCall| {
                        let inside = (st.d + c.dir * end - q.d) * c.dir * out;
                        q.key == Mat::STEEL && q.w > 0.5 && q.l < 0.1 && inside > 0. && inside < 1. && js::abs(q.x - axis(q.d)) < 0.01
                    };
                    let rails: Vec<_> = boxes.iter().filter(across).collect();
                    if rails.len() != 3 || rails.iter().any(|q| q.w / 2. > half(q.d) - 0.8 || q.y < HEIGHT) {
                        bad.push(format!("{:+} {end} {n}: 끝의 난간 {}개", c.dir, rails.len()));
                    }
                }
            }
        }
        assert!(seen == 48, "{seen}");
        assert!(bad.is_empty(), "{}곳 {bad:#?}", bad.len());
    }
}
fn shrub_bed(b: &Batch, st: &Platform, a: f64, z: f64) {
    let c = &*b.course;
    let [p, q] = reach(b, st, [a, z], [GARDEN.from, GARDEN.to]);
    if q - p < 0.05 {
        return;
    }
    let axis = |d: f64| gap_at(c, d) / 2.;
    let half = |d: f64| gap_at(c, d) / 2. - siding_at(c, d) - RIM;
    let bed = |key: Mat, points: &[ProfilePoint], color: u32, u: f64| {
        b.sweep_with(key, p, q, points, color, u, 4., Sweep { shift: Some(&axis), stretch: Some(&half), ..Sweep::default() });
    };
    bed(Mat::CEMENT, &[P(-1., -0.6), P(-1., 0.5), P(-0.93, 0.5)], 0x6f6a63, 1.);
    bed(Mat::CEMENT, &[P(0.93, 0.5), P(1., 0.5), P(1., -0.6)], 0x6f6a63, 1.);
    bed(Mat::STONE, &[P(-0.93, 0.49), P(-0.4, 0.56), P(0.4, 0.56), P(0.93, 0.49)], 0x908b80, 1.6);
    if !b.kit.has(FOLIAGE) {
        return;
    }
    let n = js::floor((GARDEN.to - GARDEN.from) / 6.5);
    for i in js::range(0., n) {
        let rng = random(30119. + i * 977.);
        let t = GARDEN.from + (i + 0.3 + rng.next() * 0.5) * 6.5;
        let d = st.d + c.dir * t;
        if d < p || d >= q {
            continue;
        }
        let v = b.coord(d, axis(d) + c.dir * (rng.next() * 4.4 - 2.2), 0.5);
        // Clipped mounds (#797): a few low crowns grown into one.
        let wide = 0.8 + rng.next() * 0.5;
        for [p, q] in [[0., 0.], [1., 0.3], [-1., -0.25], [0.2, 0.8]] {
            tree(b, v.x + p * wide * 0.75, v.y, v.z + q * wide * 0.75, 1.5 + rng.next() * 0.35, &rng, wide * 1.7, true);
        }
    }
}
/// The bay of the waiting room on the low islands of Suwon and Pyeongtaek, estimated.
const ROOM_AT: f64 = 19.;
/// Glazed waiting room under a grey louvred head (#38385, #37435), open at both ends. The size is an
/// estimate.
fn waiting_room(b: &Batch, d: f64, x: f64) {
    let (long, wide, tall) = (6., 2.6, 2.35);
    let mid = HEIGHT + tall / 2.;
    b.box_(Mat::BASE, d, x, HEIGHT + tall + 0.3, wide + 0.2, 0.6, long + 0.2, 0x66707a);
    for k in js::range(0., 5.) {
        let y = HEIGHT + tall + 0.08 + k * 0.11;
        b.box_(Mat::STEEL, d, x, y, wide + 0.24, 0.025, long + 0.24, 0x4a535c);
    }
    b.box_(Mat::BASE, d, x, HEIGHT + 0.02, wide, 0.04, long, 0xc9ccca);
    b.box_(Mat::LAMP, d, x, HEIGHT + tall - 0.03, 0.2, 0.04, long - 1., 0xdce8f9);
    for s in [-1., 1.] {
        b.box_(Mat::GLASS, d, x + s * wide / 2., mid, 0.03, tall, long, 0x4f9a90);
        for k in [-1., -1. / 3., 1. / 3., 1.] {
            b.box_(Mat::STEEL, d + k * long / 2., x + s * wide / 2., mid, 0.07, tall, 0.07, 0xb9c0c0);
        }
        for o in [-1., 1.] {
            // The doorway is the middle of each end.
            b.box_(Mat::GLASS, d + o * long / 2., x + s * 0.98, mid, 0.64, tall, 0.03, 0x4f9a90);
            b.box_(Mat::STEEL, d + o * long / 2., x + s * 0.65, mid, 0.07, tall, 0.07, 0xdfe3e2);
        }
    }
}
fn railing(b: &Batch, d: f64, x: f64) {
    let (long, tall) = (2.5, 1.1);
    for y in [0.16, 0.95, tall] {
        b.box_(Mat::STEEL, d, x, HEIGHT + y, 0.045, 0.045, long, 0xb4b7b6);
    }
    for o in [-1., 1.] {
        b.box_(Mat::STEEL, d + o * long / 2., x, HEIGHT + tall / 2., 0.06, tall, 0.06, 0xb4b7b6);
    }
    for k in js::range(1., 14.) {
        b.box_(Mat::STEEL, d + (k / 14. - 0.5) * long, x, HEIGHT + 0.55, 0.022, 0.8, 0.022, 0xb4b7b6);
    }
}
/// 낮은 섬의 가장자리에서 점자블록의 가운데까지.
const STUDS: f64 = 0.95;
/// 낮은 섬의 끝을 가로막는 스테인리스 난간과 그 안쪽의 점자블록(26866, 천안). `end`는 섬의 끝이고 `inward`는 거리가 섬 안쪽으로
/// 느는 부호다. 난간은 선로 쪽 점자블록까지만 와서 가장자리를 비워 둔다. 사진은 한쪽 끝뿐이라 나머지 끝도 같다고 본 것과, 끝에서
/// 떨어진 거리, 기둥의 간격은 추정이다. 높이와 굵기는 `railing`을 따른다.
fn end_railing(b: &Batch, [a, z]: [f64; 2], end: f64, inward: f64, axis: &dyn Fn(f64) -> f64, half: &dyn Fn(f64) -> f64) {
    const TALL: f64 = 1.1;
    let d = end + inward * 0.3;
    let (x, wide) = (axis(d), 2. * (half(d) - STUDS));
    if (a..z).contains(&d) && wide > 0.5 {
        for y in [0.16, 0.95, TALL] {
            b.box_(Mat::STEEL, d, x, HEIGHT + y, wide, 0.045, 0.045, 0xb4b7b6);
        }
        let posts = js::ceil(wide / 1.8);
        for k in js::range(0., posts + 1.) {
            b.box_(Mat::STEEL, d, x + (k / posts - 0.5) * wide, HEIGHT + TALL / 2., 0.06, TALL, 0.06, 0xb4b7b6);
        }
        let bars = js::ceil(wide / 0.18);
        for k in js::range(1., bars) {
            b.box_(Mat::STEEL, d, x + (k / bars - 0.5) * wide, HEIGHT + 0.55, 0.022, 0.8, 0.022, 0xb4b7b6);
        }
    }
    // 선로 쪽 두 줄의 안쪽 모서리 사이.
    let d = end + inward * 0.75;
    let (x, wide) = (axis(d), 2. * (half(d) - STUDS - 0.15));
    let (p, q) = (js::max(a, d - 0.15), js::min(z, d + 0.15));
    if q - p > 0.01 && wide > 0.3 {
        let line = [P(x - wide / 2., HEIGHT + 0.014), P(x + wide / 2., HEIGHT + 0.014)];
        let tile = wide / js::max(1., js::round(wide / 0.6));
        let laid = Sweep { uv_origin: d - 0.15, ..Sweep::default() };
        b.sweep_with(open_concrete::tactile(b, Mat::BUMPS, true), p, q, &line, 0xffffff, tile, 4., laid);
    }
}
/// Hung across a low island of Pyeongtaek (#37434): arrow, number and where the trains go. The
/// way of 5 and 6 is read from the hall (#31567).
fn way_sign(b: &Batch, d: f64, x: f64, s: f64, number: usize) {
    let (wide, tall, y) = (2.6, 0.42, HEIGHT + 2.8);
    let q = x + s * 1.75;
    b.box_(Mat::BASE, d, q, y, wide + 0.04, tall + 0.04, 0.14, 0xb9bdbd);
    for o in [-0.9, 0.9] {
        b.rod(Mat::STEEL, b.coord(d, q + o, y + tall / 2.), b.coord(d, q + o, 4.3), 0.018, 0x4c4f52, 0.);
    }
    // Someone looking up the line has the larger offset on the right.
    for (ahead, yaw) in [(-1., 0.), (1., PI)] {
        let right = s * ahead * b.layout_sign(d) < 0.;
        let name = format!("pyeongtaek-way-{number}-{}", if right { "r" } else { "l" });
        let key = mat(&name);
        if !b.kit.has(key) {
            b.kit.sign(&name, &Arc::new(canvas_map(1040., 168., |g, w, h| paint_way(g, w, h, number, right))), 0.92);
        }
        b.own_sign(key);
        b.face(key, d + ahead * (0.075 + b.grid_gap(d)), q, y, wide, tall, yaw, WHITE, 0.);
    }
}
fn paint_way(g: &Pen, w: f64, h: f64, number: usize, right: bool) {
    let at = |x: f64| if right { w - x } else { x };
    g.set_fill_style(css("#1a4a9c"));
    g.fill_rect(0., 0., w, h);
    g.set_fill_style(css("#fff"));
    g.set_text_align(Align::Center);
    g.set_font(Font::new(SANS, 700, 110.));
    g.fill_text(if right { "→" } else { "←" }, at(90.), 122., None);
    g.fill_rect(at(225.) - 52., 32., 104., 104.);
    g.set_fill_style(css("#1a4a9c"));
    g.fill_rect(at(225.) - 46., 38., 92., 92.);
    g.set_fill_style(css("#fff"));
    g.set_font(Font::new(SANS, 700, 84.));
    g.fill_text(&number.to_string(), at(225.), 114., None);
    let [korean, english] = if number < 5 {
        ["대전·부산·여수·장항·광주·목포 방면", "To Daejeon·Busan·Yeosu·Janghang·Gwangju·Mokpo"]
    } else {
        ["서울·용산 방면", "To Seoul·Yongsan"]
    };
    g.set_font(Font::new(SANS, 700, 46.));
    g.fill_text(korean, at(660.), 80., 690.);
    g.set_font(Font::new(SANS, 400, 30.));
    g.fill_text(english, at(660.), 126., 690.);
}
fn low_platform(b: &Batch, st: &Platform, a: f64, z: f64, low: Low) {
    let c = &*b.course;
    let Low { axis, half, .. } = low;
    let arched = low.arched.is_some();
    let suwon = st.stop.code == "P155";
    let [p, q] = reach(b, st, [a, z], [low.from, low.to]);
    if q - p < 0.05 {
        return;
    }
    let hall = low.hall.map_or([p, p], |hall| reach(b, st, [a, z], hall));
    let steps = 4.;
    let paved = |d: f64| half(d) / 4.4;
    let block = [P(-1., -0.6), P(-1., HEIGHT - 0.1), P(1., HEIGHT - 0.1), P(1., -0.6)];
    b.sweep_with(Mat::CEMENT, p, q, &block, 0x9a958b, 0.5, steps, Sweep { shift: Some(axis), stretch: Some(half), ..Sweep::default() });
    let floor = [P(-4.4, HEIGHT - 0.1), P(-4.4, HEIGHT), P(4.4, HEIGHT), P(4.4, HEIGHT - 0.1)];
    let (paving, tile) = if arched { (BLOCK_PAVING, 1.6) } else { (OPEN_PAVING, 2.1) };
    b.sweep_with(paving, p, q, &floor, low.paving, tile, steps, Sweep { shift: Some(axis), stretch: Some(&paved), ..Sweep::default() });
    // The sweep leaves the body open at both ends of the island.
    for (end, inward) in [(low.from, 1.), (low.to, -1.)] {
        let d = st.d + c.dir * (end + inward * 0.08);
        if (a..z).contains(&d) {
            let top = HEIGHT - 0.02;
            b.box_(Mat::CEMENT, d, axis(d), (top - 0.6) / 2., 2. * half(d) - 0.02, top + 0.6, 0.14, 0x9a958b);
        }
        if low.closed {
            end_railing(b, [a, z], st.d + c.dir * end, c.dir * inward, axis, half);
        }
    }
    for side in [-1., 1.] {
        let edge = |d: f64| axis(d) + side * half(d);
        if arched {
            // Pale kerb between the edge and the blocks (#26378).
            let mut kerb = [P(-side * 0.48, HEIGHT + 0.008), P(0., HEIGHT + 0.008)];
            if side < 0. {
                kerb.reverse();
            }
            b.sweep_with(Mat::CEMENT, p, q, &kerb, 0xc9c2b0, 2., steps, Sweep { shift: Some(&edge), ..Sweep::default() });
        }
        let line = [P(-side * 0.02 - 0.06, HEIGHT + 0.012), P(-side * 0.02 + 0.06, HEIGHT + 0.012)];
        b.sweep_with(Mat::PAINT, p, q, &line, 0xe2ded2, 1., steps, Sweep { shift: Some(&edge), ..Sweep::default() });
        let studs = [P(-side * STUDS - 0.15, HEIGHT + 0.014), P(-side * STUDS + 0.15, HEIGHT + 0.014)];
        b.sweep_with(open_concrete::tactile(b, Mat::BUMPS, true), p, q, &studs, 0xffffff, 0.6, steps, Sweep { shift: Some(&edge), ..Sweep::default() });
    }
    // Green wings on green posts (#20279, #24564). Suwon and Pyeongtaek have wings on curved green
    // ribs, lowest over the posts (#26378, #798; #25519, #37434), whose height is an estimate. The hall
    // covers the rest.
    let [trim, top] = low.arched.unwrap_or([0x5d9a70, 0x557f67]);
    let [mid, rim] = if arched { [4.1, 4.72] } else { [4.3, 4.72] };
    let beam = 0x4d8a62;
    // The ribs of the arched ones leave the row of posts low and flatten towards the eaves.
    let height = |k: f64| if arched { mid + (rim - mid) * (1. - (1. - js::abs(k)) * (1. - js::abs(k))) } else { mid + (rim - mid) * js::abs(k) };
    let across: &[f64] = if arched { &[-1., -0.7, -0.35, 0., 0.35, 0.7, 1.] } else { &[-1., 0., 1.] };
    for [u, v] in clip([p, q], hall) {
        let w = |d: f64| half(d) - 0.25;
        let along = || Sweep { shift: Some(axis), stretch: Some(&w), ..Sweep::default() };
        let sheet = |h: f64, k: f64| -> Vec<ProfilePoint> { across.iter().map(|x| P3(*x, height(*x) + h, k)).collect() };
        b.sweep_with(ROOF_DECK, u, v, &sheet(0., 2.2), 0x77705f, 0.8, steps, along());
        b.sweep_with(open_concrete::roof(b), u, v, &sheet(0.09, 1.), top, 1., steps, along());
        for side in [-1., 1.] {
            let edge = |d: f64| axis(d) + side * w(d);
            let tube = |d: f64| axis(d) + side * w(d) * 0.6;
            let fascia = [P(-0.03, rim - 0.14), P(-0.03, rim + 0.18), P(0.03, rim + 0.18), P(0.03, rim - 0.14)];
            b.sweep_with(Mat::PAINT, u, v, &fascia, trim, 1., steps, Sweep { shift: Some(&edge), ..Sweep::default() });
            let y = height(0.6) - 0.12;
            let lamp = [P(-0.05, y + 0.04), P(-0.05, y), P(0.05, y), P(0.05, y + 0.04)];
            b.sweep_with(Mat::LAMP, u, v, &lamp, 0xdce8f9, 1., steps, Sweep { shift: Some(&tube), ..Sweep::default() });
        }
    }
    let lo = st.d + c.dir * low.from;
    let pitch = 9.6;
    // 섬의 끝 밖으로 나가는 것은 놓지 않는다.
    let fits = |d: f64, half: f64| (d - lo) * c.dir + half + 0.3 <= low.to - low.from;
    for i in js::range_to(0., js::floor((low.to - low.from - 3.) / pitch)) {
        let d = lo + c.dir * (1.5 + i * pitch);
        if d < p || d >= q {
            continue;
        }
        let under = d >= hall[0] && d < hall[1];
        let x = axis(d);
        let top = if under { 6.2 } else { mid };
        if under && suwon {
            // Mint posts with a cyan foot (#38384).
            b.box_(Mat::BASE, d, x, (top + HEIGHT) / 2., 0.52, top - HEIGHT, 0.52, 0xb4d3c4);
            b.box_(Mat::PAINT, d, x, HEIGHT + 0.55, 0.54, 1.1, 0.54, 0x4fb5c0);
            b.box_(Mat::RUBBER, d, x, HEIGHT + 0.07, 0.56, 0.14, 0.56, 0x2b2d2e);
        } else {
            b.box_(Mat::PAINT, d, x, (top + HEIGHT) / 2., 0.3, top - HEIGHT, 0.3, if under { 0xcfcabd } else { 0x5d9378 });
            b.box_(Mat::RUBBER, d, x, HEIGHT + 0.07, 0.34, 0.14, 0.34, 0x2b2d2e);
            // Yellow warning wraps at Pyeongtaek (#28842), without their lettering.
            if low.wrap && i % 2. == 0. {
                b.box_(Mat::PAINT, d, x, HEIGHT + 1.3, 0.35, 1.9, 0.35, 0xd99b27);
            }
        }
        if under {
            b.box_(Mat::LAMP, d, x + 1.2, 5., 0.15, 0.05, 1.3, 0xdce8f9);
        } else if arched {
            let rib = |k: f64| b.coord(d, x + k * (half(d) - 0.3), height(k) - 0.1);
            for pair in across.windows(2) {
                b.rod(Mat::PAINT, rib(pair[0]), rib(pair[1]), 0.06, beam, 0.18);
            }
        } else {
            for s in [-1., 1.] {
                b.rod(Mat::PAINT, b.coord(d, x, mid - 0.12), b.coord(d, x + s * (half(d) - 0.35), rim - 0.1), 0.06, beam, 0.18);
            }
        }
        if arched && i == ROOM_AT {
            waiting_room(b, d + c.dir * pitch / 2., x);
        } else if arched && !under && fits(d + c.dir * 2., 1.25) {
            // Railings along both edges (#25519, #23768). Their spacing is an estimate.
            for s in [-1., 1.] {
                railing(b, d + c.dir * 2., x + s * (half(d) - 0.72));
            }
        }
        if low.wrap && i % 6. == 2. && fits(d + c.dir * pitch / 2., 0.1) {
            let u = d + c.dir * pitch / 2.;
            // Numbered from the Line 1 road for Cheonan: 3 and 4 are down, 5 and 6 up (#31567).
            let far = axis(st.d) > gap_at(c, st.d) / 2.;
            let first = if far { 5. } else { 3. };
            for s in [-1., 1.] {
                let n = first + (s + 1.) / 2.;
                way_sign(b, u, axis(u), s, if c.dir == 1. { n } else { 9. - n } as usize);
            }
        }
        // Tall white louvred cabinet beside a post (#24564).
        if low.wrap && i % 8. == 3. {
            let o = d - c.dir * 0.72;
            b.box_(Mat::BASE, o, x, HEIGHT + 1.02, 0.86, 1.9, 0.8, 0xdcd9cf);
            for s in [-1., 1.] {
                for j in js::range(0., 9.) {
                    b.box_(Mat::BASE, o + s * 0.405, x, HEIGHT + 0.3 + j * 0.18, 0.66, 0.05, 0.012, 0x9b9a92);
                }
            }
            for s in [-1., 1.] {
                b.box_(Mat::STEEL, o, x + s * 0.3, HEIGHT + 0.04, 0.08, 0.08, 0.7, 0x6d7072);
            }
        }
        if i % 3. == 1. {
            let d = d + c.dir * if arched { 4.8 } else { 3. };
            if fits(d, 0.9) {
                let x = axis(d);
                b.box_(Mat::BASE, d, x, HEIGHT + 0.43, 0.45, 0.07, 1.8, 0x995e32);
                b.box_(Mat::STEEL, d, x, HEIGHT + 0.2, 0.3, 0.4, 1.5, 0x3f4344);
            }
        }
    }
}
/// `[a, z]` without the part between `p` and `q`.
fn clip([a, z]: [f64; 2], [p, q]: [f64; 2]) -> Vec<[f64; 2]> {
    if q <= p || q <= a || p >= z {
        return vec![[a, z]];
    }
    let mut out = vec![];
    if p - a > 0.05 {
        out.push([a, p]);
    }
    if z - q > 0.05 {
        out.push([q, z]);
    }
    out
}
