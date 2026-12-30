//! src/scene/subway-entrances.ts
use crate::scene::props::priority_models_kr;
use super::stations::line2_exits::{at_viaduct_stairs, more_entrances, viaduct_stairs};
use super::stations::line2_houses::bridge_flights;
use super::stations::line2_mouths::{hood_roof, lining, own_hood, shelter_plate};
use super::stations::line2_yongdap::yongdap_doors;
use super::exit_shape::{Shape, board, curved, exit_shape, frame_roof, gate, hood, portal, ramp, wedge};
use super::geometry::Batch;
use super::land::Land;
use super::stair_pit::{beam, edge_over, lid, rim, stair_pit};
use super::stairwell::{STAIRWELL, stairwell_materials};
use super::seoul_facades::SeoulBlock;
use super::stations::chowol_hall::chowol_hall;
use super::stations::exit_court::{exit_court, walk};
use super::stations::exit_floor::{Apron, ExitFloor, Flight, WIDER};
use super::stations::lean_exits::lean_roof;
use super::stations::shell_roof::{shell_height, shell_roof, under_shell};
use super::stations::station_front::front_mouth;
use super::stations::hall_stands::plain_halls;
use super::stations::street_lifts::at_street_lift;
use super::stations::suin_exit::{front_parts, sheet, suin};
use super::stations::exit_form::{
    PANE, RISER, Site, barrel_roof, cap_roof, escalator_heads, exit_form, facility_plate, exit_pole, flare_roof, front_flight, front_steps, front_visor, guide_blocks, iron_rail, lanes,
    pier_roof, pier_signs, roof_head, round_walls, sand_bin, sloped_roof, plated_posts, truss_roof, lean_side, steps_reach, studs,
};
use crate::canvas::{Align, Baseline, Font, canvas_map, css, hex};
use super::campus::TRIANGLE;
use super::street_finish::{SIDEWALK, street_materials};
use crate::geom::{Matrix4, Vector3, v3};
use crate::lines::mix;
use crate::js;
use crate::material::{KeyMap, Mat, mat};
use serde::Deserialize;
use std::sync::Arc;
use std::sync::LazyLock;

#[derive(Debug, Deserialize)]
pub struct Entrance<'a> {
    pub x: f64,
    pub z: f64,
    pub yaw: f64,
    pub width: f64,
    pub length: f64,
    pub roof: &'a str,
    pub wall: &'a str,
    pub exit: &'a str,
    pub node: &'a str,
    pub station: &'a str,
    pub en: &'a str,
    pub tint: u32,
    pub above: bool,
    pub curb: bool,
    pub apron: [f64; 4],
}

type Tile = (i32, i32);

pub type Entry = Entrance<'static>;

/// In the order of the file.
static ENTRANCES: LazyLock<Vec<Entry>> =
    LazyLock::new(|| {
        let mut all: Vec<Entry> = serde_json::from_str(include_str!("../data/subway-entrances.json")).unwrap();
        all.extend(more_entrances());
        for e in &mut all {
            if let Some(row) = super::exit_seen::seen(e) {
                (e.roof, e.wall) = (row.roof.unwrap_or(e.roof), row.wall.unwrap_or(e.wall));
            }
        }
        super::stations::k5_river::cover(&mut all);
        super::stations::house_doors_korail::settle(&mut all);
        super::stations::k5_hanam::cover(&mut all);
        super::stations::maglev_exit::settle(&mut all);
        super::stations::house_doors_metro::settle(&mut all);
        super::stations::house_doors_rest::settle(&mut all);
        all
    });
static TILES: LazyLock<KeyMap<Tile, Vec<&'static Entry>>> = LazyLock::new(|| {
    let mut tiles = KeyMap::<Tile, Vec<&'static Entry>>::default();
    for e in ENTRANCES.iter() {
        tiles.entry(tile(e.x, e.z)).or_default().push(e)
    }
    tiles
});
fn tile(x: f64, z: f64) -> Tile {
    ((x / 176.).floor() as i32, (z / 176.).floor() as i32)
}

pub fn entrances() -> impl Iterator<Item = &'static Entry> {
    ENTRANCES.iter()
}
/// The entrances of the tiles around a point.
pub fn entrances_near(x: f64, z: f64) -> impl Iterator<Item = &'static Entry> {
    let (u, v) = tile(x, z);
    (u - 1..=u + 1).flat_map(move |i| (v - 1..=v + 1).filter_map(move |j| TILES.get(&(i, j)))).flatten().copied()
}
/// How far the nearest entrance is, up to the 176 m that `entrances_near` covers.
pub fn to_entrance(x: f64, z: f64) -> f64 {
    entrances_near(x, z).map(|e| js::hypot(&[x - e.x, z - e.z])).fold(176., js::min)
}
/// Whether a post of this radius stands in an entrance or on the paving
/// people cross to reach its first step.
pub fn at_entrance(x: f64, z: f64, radius: f64) -> bool {
    let inside = entrances_near(x, z).any(|e| {
        let (dx, dz) = (x - e.x, z - e.z);
        let (s, c) = js::sin_cos(e.yaw);
        let (u, v) = (dx * c - dz * s, dx * s + dz * c);
        let ahead = js::min(3., js::max(1.6, e.apron[2]));
        js::abs(u) < e.width / 2. + radius && v < e.length / 2. + radius && v > -e.length / 2. - ahead - radius
            || e.station == "진접" && exit_form(e).shell && under_shell(u, v, radius)
            || super::stations::line1_rest::under_oval(e, u, v, radius)
            || super::stations::k6_west::in_house(e, u, v, radius)
            || super::stations::kw_ui::in_house(e, u, v, radius)
            || super::stations::maglev_exit::on_court(e, u, v, radius)
    });
    inside || at_street_lift(x, z, radius) || at_viaduct_stairs(x, z, radius) || super::stations::line2_frame::at_shoe_shops(x, z, radius) || super::stations::line2_sindorim::at_garden_front(x, z, radius) || super::stations::stair_plots::at_stairs(x, z, radius)
}
/// 출구에서 곧장 걸어 나오는 길. 보도를 가로막는 지붕 달린 정류장은 여기에 세우지 않는다.
pub fn before_entrance(x: f64, z: f64, radius: f64) -> bool {
    const FAR: f64 = 14.;
    entrances_near(x, z).any(|e| {
        let (dx, dz) = (x - e.x, z - e.z);
        let (s, c) = js::sin_cos(e.yaw);
        let (u, v) = (dx * c - dz * s, dx * s + dz * c);
        !e.above && js::abs(u) < e.width / 2. + radius && v < 0. && v > -e.length / 2. - FAR
    })
}
/// Move a building that the records put on an entrance, or in front of it, to
/// the side by the shortest way. Outlines are off by a metre or two. One that
/// lies further over an entrance is left alone.
pub fn clear_entrances(b: &mut SeoulBlock) {
    const MOST: f64 = 2.;
    const FRONT: f64 = 2.2;
    let size = match &b.outline {
        Some(ring) => ring.iter().fold(0., |far, q| js::max(far, js::abs(*q))) * 1.5,
        None => (b.w + b.l) / 2.,
    };
    let reach = |q: f64| ((q - size - 8.) / 176.).floor() as i32..=((q + size + 8.) / 176.).floor() as i32;
    let (across, along) = (reach(b.x), reach(b.z));
    for e in across.flat_map(|i| along.clone().filter_map(move |j| TILES.get(&(i, j)))).flatten() {
        if e.above || e.roof == "wall" || (b.x - e.x).hypot(b.z - e.z) > size + 8. {
            continue;
        }
        let (s, c) = js::sin_cos(e.yaw);
        let corner = |x: f64, z: f64| {
            let (dx, dz) = (b.x + x - e.x, b.z + z - e.z);
            [dx * c - dz * s, dx * s + dz * c]
        };
        let ring: Vec<[f64; 2]> = match &b.outline {
            Some(ring) => ring.chunks_exact(2).map(|p| corner(p[0], p[1])).collect(),
            None => {
                let (k, q) = (js::cos(b.yaw * 0.001), js::sin(b.yaw * 0.001));
                [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]]
                    .map(|[u, v]| (u * b.w / 2., v * b.l / 2.))
                    .map(|(u, v)| corner(u * k - v * q, u * q + v * k))
                    .to_vec()
            }
        };
        let (w, l) = (e.width / 2. + 0.1, e.length / 2.);
        let own = [[-w, -l - FRONT], [w, -l - FRONT], [w, l + 0.1], [-w, l + 0.1]];
        let sides = (0..ring.len()).map(|i| {
            let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
            [p[1] - q[1], q[0] - p[0]]
        });
        // The shortest way out along the sides of either outline.
        let mut way = Some([0.; 2]);
        let mut least = f64::INFINITY;
        for [u, v] in [[1., 0.], [0., 1.]].into_iter().chain(sides) {
            let n = u.hypot(v);
            if n < 0.01 {
                continue;
            }
            let (u, v) = (u / n, v / n);
            let span = |points: &[[f64; 2]]| {
                points.iter().map(|p| p[0] * u + p[1] * v).fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], q| [js::min(a, q), js::max(b, q)])
            };
            let ([a, b], [from, to]) = (span(&ring), span(&own));
            let (up, down) = (to - a, b - from);
            if up <= 0. || down <= 0. {
                way = None;
                break;
            }
            let step = if up < down { up } else { -down };
            if js::abs(step) < least {
                least = js::abs(step);
                way = Some([u * step, v * step]);
            }
        }
        if let Some([u, v]) = way.filter(|_| least <= MOST) {
            b.x += u * c + v * s;
            b.z += v * c - u * s;
        }
    }
}
/// The lowest and the highest ground under an entrance. Nothing where none
/// can be built: on a track, a cliff or beyond the map.
pub fn entrance_levels(land: &(impl Land + ?Sized), e: &Entry) -> Option<[f64; 2]> {
    let [low, high] = ground_levels(land, e, land.dug(e))?;
    Some([low, landing(land, e, high, land.dug(e)).unwrap_or(high)])
}
/// 바닥의 너비. 높은 길 옆으로 올린 출구는 그 길까지 넓다.
pub fn entrance_apron(land: &(impl Land + ?Sized), e: &Entry) -> [f64; 4] {
    let dug = land.dug(e);
    ground_levels(land, e, dug).and_then(|[_, high]| lifted(land, e, high, dug)).map_or(e.apron, |(_, apron)| apron)
}
/// The threshold of an entrance above the highest ground under it.
fn sill(e: &Entry, raised: bool) -> f64 {
    let steps = exit_form(e).steps;
    match steps > 0. {
        true => steps * RISER + 0.02,
        // 앞바닥이 없으면 이 턱을 비탈로 받아 줄 데가 없다(개화산 1, 노원 3).
        false if e.curb && !raised && e.apron[2] > 0.3 => 0.52,
        false => 0.12,
    }
}
/// The level of the threshold of an entrance that `opens`.
pub fn threshold(land: &(impl Land + ?Sized), e: &Entry) -> Option<f64> {
    threshold_if(land, e, land.dug(e))
}
/// 땅에 계단 구멍을 냈을 때(`dug`)와 내지 못했을 때의 문턱.
pub fn threshold_if(land: &(impl Land + ?Sized), e: &Entry, dug: bool) -> Option<f64> {
    let [_, highest] = ground_levels(land, e, dug)?;
    let raised = landing(land, e, highest, dug);
    Some(raised.unwrap_or(highest) + sill(e, raised.is_some()))
}
/// Entrances that other modules build whole.
fn elsewhere(e: &Entry) -> bool {
    yongdap_doors(e.station) || super::stations::house_doors_korail::own(e) || super::stations::house_doors_rest::own(e) || viaduct_stairs(e.station, e.exit) || bridge_flights(e.station, e.exit) || super::stations::line2_sindorim::garden_door(e.station, e.exit) || super::stations::maglev_exit::porch(e)
}
/// Whether an entrance is built here, and not as a part of a station.
pub fn opens(land: &(impl Land + ?Sized), line: &str, e: &Entry) -> bool {
    !front_mouth(line, e.station, e.exit) && !super::stations::house_doors_metro::hall_door(line, e) && !elsewhere(e) && ground_levels(land, e, false).is_some()
}
/// 사진에서 본 출구의 문턱은 앞의 보도보다 한 단에서 세 단 높다. 비탈에서는 문턱을 뒤의 높은 땅이 아니라
/// 앞의 땅에 맞춘다. 뒤의 땅은 옆벽이 막는데, 벽이 이만큼까지만 막는다.
const HELD: f64 = 0.9;
/// `dug`: 계단 구멍이 있어 뒤의 땅이 출구 안으로 솟지 않는다.
pub(crate) fn ground_levels(land: &(impl Land + ?Sized), e: &Entry, dug: bool) -> Option<[f64; 2]> {
    let (x, z, w, l) = (e.x, e.z, e.width, e.length);
    if land.on_track(x, z, w, l, -e.yaw) {
        return None;
    }
    let (s, c) = js::sin_cos(e.yaw);
    let edge = w / 2. - 0.13;
    let mut low = land.ground(x, z);
    let mut high = low;
    for u in [-edge, edge] {
        for v in [-l / 2., l / 2.] {
            let y = land.ground(x + c * u + s * v, z - s * u + c * v);
            low = js::min(low, y);
            high = js::max(high, y);
        }
    }
    if !(low + high).is_finite() || high - low > 2.5 {
        return None;
    }
    if dug {
        let before = [-edge, 0., edge].into_iter().flat_map(|u| [0., 0.6].map(|d| (u, -l / 2. - d)));
        let front = before.map(|(u, v)| land.ground(x + c * u + s * v, z - s * u + c * v)).filter(|y| y.is_finite()).fold(low, js::max);
        high = js::min(high, js::max(front, high - HELD));
    }
    Some([low, high])
}
/// A pavement higher than this above the ground would cover the threshold.
const COVER: f64 = 0.15;
/// A drop beside an entrance that needs a landing with rails. The paving
/// slopes down to anything nearer.
const DROP: f64 = 0.6;
/// The deepest drop from a landing to a pavement that gets steps.
const STEPS: f64 = 1.5;
/// The new canopies keep their forecourt on a pavement up to this far above
/// the ground. See `Flight::settle`.
const REACH: f64 = 1.6;
/// The wide canopies and the arch of exit 8 of Seongnam stand on the pavement
/// itself, which must not run through them.
const LEAN_REACH: f64 = 0.35;
/// Depth of the landing before a mouth beside a street.
const LANDING: f64 = 1.8;
/// How far beside the mouth the pavement may begin.
const SIDEWAYS: f64 = 5.;
/// Tread of the steps between a landing and a pavement too high for a ramp.
const TREAD: f64 = 0.3;
/// 그 계단 옆 경사 턱의 두께. 추정이다.
const CHEEK: f64 = 0.14;
/// The pavement an entrance opens to, where it lies so high above the ground
/// that it would bury the entrance: exit 5 of City Hall. `high` is the highest
/// ground under the entrance.
fn landing(land: &(impl Land + ?Sized), e: &Entry, high: f64, dug: bool) -> Option<f64> {
    lifted(land, e, high, dug).map(|(top, _)| top)
}
/// 보도의 높이로 올린 출구의 바닥 높이와, 그 보도까지 닿는 앞바닥.
fn lifted(land: &(impl Land + ?Sized), e: &Entry, high: f64, dug: bool) -> Option<(f64, [f64; 4])> {
    let (top, apron) = covered(land, e, high, dug).map(|top| (top, e.apron)).or_else(|| beside_high_street(land, e, high))?;
    Some((top, [apron[0], apron[1], up_to_pavement(land, e, top, apron[2]), apron[3]]))
}
/// 올린 앞바닥이 보도 조금 앞에서 끝나면 그 끝에 난간이 서서 입구로 가는 길을 막는다(노량진 8). 난간이 이미
/// 열리는 거리보다 멀고 이만큼 안에 같은 높이의 보도가 있으면 앞바닥을 거기까지 늘린다.
const SHORT_OF_STREET: [f64; 2] = [0.8, 2.];
fn up_to_pavement(land: &(impl Land + ?Sized), e: &Entry, level: f64, ahead: f64) -> f64 {
    if ahead <= 0.3 {
        return ahead;
    }
    let paving = paving_of(land, e);
    let [near, far] = SHORT_OF_STREET.map(|d| ahead + d);
    // 좁은 보도는 입구의 가운데를 비켜 지나기도 한다.
    let found = [0., -0.25, 0.25, -0.5, 0.5].into_iter().filter_map(|k| {
        let on = |d: f64| js::abs(paving(e.width * k, -e.length / 2. - d) - level) < DROP;
        js::upto(near, far, 0.15).find(|d| on(*d))
    });
    found.min_by(f64::total_cmp).map_or(ahead, |d| d + 0.3)
}
/// 발자국 밖의 가까운 보도가 땅보다 이만큼까지 높으면 출구를 그 높이에 세운다. 고도 자료로는 도로와 출구의
/// 땅이 1 m 안팎으로 비슷한데, 앱의 도로가 옆의 땅보다 3~4 m 높게 놓인 곳이 있다(강일, 금호 2, 독립문 4).
const HIGH_STREET: f64 = 4.2;
/// 그런 보도를 입구에서 찾는 거리. 천왕 3번은 보도가 조금 더 멀고, 다른 쪽으로도 걸어 나갈 길이 없다.
const NEAR_STREET: f64 = 4.;
const FAR_STREET: f64 = 5.5;
/// 보도가 입구 가까이에 있으나 걸어서 오르지 못할 만큼 높은 곳. 땅 자료의 비탈 밑에 선 출구들이다(노량진 5, 사당 7).
fn beside_high_street(land: &(impl Land + ?Sized), e: &Entry, high: f64) -> Option<(f64, [f64; 4])> {
    if plain_halls() || matches!(exit_shape(e).shape, Shape::Lean(_)) {
        return None;
    }
    let (to_street, beside) = joined(land, e, high, high + sill(e, false));
    if to_street.is_some() || beside.is_some() {
        return None;
    }
    let paving = paving_of(land, e);
    let (front, edge) = (-e.length / 2., e.width / 2.);
    let middle = front - LANDING / 2.;
    let ways = [([0., front], [0., -1.]), ([-edge, front], [0., -1.]), ([edge, front], [0., -1.]), ([-edge, middle], [-1., 0.]), ([edge, middle], [1., 0.])];
    let near = if (e.station, e.exit) == ("천왕", "3") { FAR_STREET } else { NEAR_STREET };
    let found = ways.into_iter().filter_map(|(from, out)| meet(&paving, from, out, near).map(|[d, top]| (d, top, out)));
    let (d, top, out) = found.min_by(|a, b| a.0.total_cmp(&b.0))?;
    if !(COVER..HIGH_STREET).contains(&(top - high)) {
        return None;
    }
    // 보도 위로 조금 들어가 틈이 없게 한다.
    let [left, right, ahead, rear] = e.apron;
    let reach = d + 0.3;
    let apron = match out {
        [_, -1.] => [left, right, js::max(ahead, reach), rear],
        [-1., _] => [js::max(left, reach), right, js::max(ahead, LANDING), rear],
        _ => [left, js::max(right, reach), js::max(ahead, LANDING), rear],
    };
    // 넓힌 앞바닥 밑의 보도가 바닥을 뚫고 나오지 않게 가장 높은 곳에 맞춘다.
    let (from, to, near) = (-edge - apron[0], edge + apron[1], front - apron[2]);
    let mut level = top;
    for i in 0..=4 {
        for j in 0..=4 {
            let y = paving(from + (to - from) * f64::from(i) / 4., near + (front - near) * f64::from(j) / 4.);
            if y - high < HIGH_STREET {
                level = js::max(level, y);
            }
        }
    }
    Some((level, apron))
}
/// 출구의 자리에서 본 보도의 높이.
fn paving_of<'a>(land: &'a (impl Land + ?Sized), e: &'a Entry) -> impl Fn(f64, f64) -> f64 + 'a {
    let (s, c) = js::sin_cos(e.yaw);
    move |u, v| land.paving(e.x + c * u + s * v, e.z - s * u + c * v)
}
/// How far along `out` the pavement of the street begins, and its level.
fn meet(paving: &dyn Fn(f64, f64) -> f64, from: [f64; 2], out: [f64; 2], reach: f64) -> Option<[f64; 2]> {
    let at = |d: f64| paving(from[0] + out[0] * d, from[1] + out[1] * d);
    let d = js::upto(0., reach, 0.15).find(|d| at(*d).is_finite())?;
    Some([d, at(d)])
}
/// How an entrance on the ground, its threshold at `y`, is joined to the pavement: straight
/// ahead (distance, level) or over a level landing to one side (side, distance, level).
#[allow(clippy::type_complexity)]
fn joined(land: &(impl Land + ?Sized), e: &Entry, high: f64, y: f64) -> (Option<[f64; 2]>, Option<[f64; 3]>) {
    let paving = paving_of(land, e);
    let form = exit_form(e);
    let stepped = form.steps > 0.;
    let (w, front, ahead) = (e.width, -e.length / 2., e.apron[2]);
    // Straight ahead the paving runs on to the pavement and rises to it.
    let step = if stepped { steps_reach(e, form.steps) + 0.4 } else { 0.3 };
    let to_street = (ahead > 0.)
        .then(|| meet(&paving, [0., front], [0., -1.], ahead + 6.))
        .flatten()
        .filter(|[d, top]| *d >= step && js::abs(top - if stepped { high } else { y }) <= d * 0.3 + 0.1);
    // Beside a street people step out onto a level landing before the mouth
    // and turn to the pavement. What is left of the drop lies beyond it.
    let middle = front - LANDING / 2.;
    let beside = (to_street.is_none() && paving(0., middle) == f64::NEG_INFINITY)
        .then(|| {
            let sides = [1., -1.].map(|side| meet(&paving, [side * w / 2., middle], [side, 0.], SIDEWAYS).map(|[d, top]| [side, d, top]));
            // A ramp or steps take up the difference, from the middle of the landing on.
            let sides = sides.into_iter().flatten().filter(|[_, d, top]| js::abs(top - y) <= (d + w / 2.) * 0.45);
            sides.min_by(|a, b| a[1].total_cmp(&b[1]))
        })
        .flatten();
    (to_street, beside)
}
/// 옆 보도로 나가는 길의 양옆을 둘레의 바닥까지 비탈로 메운다. `line`은 길을 따라 적은 자리와 입구 쪽, 바깥쪽 가장자리의
/// 높이다. 사진의 출구 둘레에는 이런 턱이 없다. 비탈의 길이는 추정이고, 높은 턱은 벽으로 남긴다.
///
/// 바깥쪽은 `before`의 자리(입구의 가운데에서 잼)부터 메우고, 거기서는 비탈의 길이가 그 앞의 계단이나 앞바닥과 같다.
/// 더 가까이서 시작하면 비탈이 계단의 모서리를 덮고(신방화 3, 이수 10), 아예 메우지 않으면 계단 옆부터 보도까지 턱이
/// 남으며(잠실새내 7, 서울대입구 2), 길이가 다르면 비탈의 옆이 앞바닥 위에 뜬다(강남 1). `closed`이면 길이 보도에 닿기
/// 전에 계단으로 바뀌므로, 비탈도 그 끝에서 짧아진다.
pub(super) fn shoulders(line: &[[f64; 3]], ground: &dyn Fn(f64, f64) -> f64, front: f64, before: [f64; 2], closed: bool) -> Vec<[[f64; 3]; 4]> {
    const HIGH: f64 = 0.8;
    /// 바닥의 굽은 곳을 따라가도록 비탈을 이 길이로 나눈다.
    const LONG: f64 = 0.6;
    let (Some(first), Some(last)) = (line.first(), line.last()) else { return vec![] };
    let side = js::sign(last[0] - first[0]);
    let mut out = vec![];
    for (v, way, k) in [(front, 1., 1), (front - LANDING, -1., 2)] {
        let from = if way < 0. { js::max(before[0], first[0] * side) } else { first[0] * side };
        let mut places: Vec<[f64; 3]> = vec![];
        for w in line.windows(2) {
            let (a, b) = (w[0][0] * side, w[1][0] * side);
            if b <= from + 0.05 || b - a < 1e-6 {
                continue;
            }
            let start = js::max(a, from);
            let n = js::max(1., js::ceil((b - start) / LONG));
            places.extend(js::range_to(0., n).map(|i| (start + (b - start) * i / n - a) / (b - a)).map(|t| [0, 1, 2].map(|m| w[0][m] + (w[1][m] - w[0][m]) * t)));
        }
        places.dedup_by(|a, b| js::abs(a[0] - b[0]) < 1e-6);
        let drop = |p: &[f64; 3]| p[k] - ground(p[0], v);
        let foot = |p: &[f64; 3]| {
            let mut run = js::max(0.3, js::min(2.4, drop(p) * 5.));
            if way < 0. {
                run = mix(before[1], run, js::min(1., p[0] * side - from));
            }
            if closed {
                run = js::min(run, 0.3 + (last[0] - p[0]) * side * 2.);
            }
            let v = v + way * run;
            [p[0], ground(p[0], v) + 0.03, v]
        };
        for w in places.windows(2) {
            let most = js::max(drop(&w[0]), drop(&w[1]));
            if js::abs(w[1][0] - w[0][0]) > 0.05 && most > 0.03 && most < HIGH {
                out.push([[w[0][0], w[0][k], v], [w[1][0], w[1][k], v], foot(&w[1]), foot(&w[0])]);
            }
        }
    }
    out
}
/// 옆 보도로 나가는 길의 바깥쪽 비탈이 시작하는 자리와 거기서의 길이. 입구 앞의 계단이나 앞바닥에 맞춘다.
pub(super) fn shoulder_start(e: &Entry, floor: &ExitFloor) -> [f64; 2] {
    if floor.steps > 0. {
        let steps = mouth_steps(e, floor.steps, floor.apron.brink, 0.);
        return [steps.half + 0.02, js::max(0.3, steps.long)];
    }
    [e.width / 2., floor.apron.out[2]]
}
/// 발자국 안의 보도가 출구를 덮는 높이.
fn covered(land: &(impl Land + ?Sized), e: &Entry, high: f64, dug: bool) -> Option<f64> {
    if plain_halls() {
        return None;
    }
    let (s, c) = js::sin_cos(e.yaw);
    let mut top = f64::NEG_INFINITY;
    for u in [-e.width / 2., 0., e.width / 2.] {
        for v in [-e.length / 2. - 1.3, -e.length / 2., 0., e.length / 2.] {
            // 구멍이 있으면 뒤의 높은 보도도 옆벽이 막는다.
            let held = if dug && v >= 0. { HELD } else { 0. };
            top = js::max(top, land.paving(e.x + c * u + s * v, e.z - s * u + c * v) - held);
        }
    }
    // These stand on the pavement with their own forecourt.
    if !matches!(exit_shape(e).shape, Shape::Lean(_)) && (e.station, e.exit) != ("석남", "8") {
        return (top - high > COVER).then_some(top);
    }
    let on_walk = land.paving(e.x, e.z).is_finite();
    (top - high > REACH || top - high > LEAN_REACH && on_walk).then_some(top)
}
/// The floor round an entrance that `opens`: its apron and the walk beyond it.
pub(crate) fn exit_floor<'a>(land: &'a dyn Land, e: &Entry) -> Option<ExitFloor<'a>> {
    let dug = land.dug(e);
    let [_, highest] = ground_levels(land, e, dug)?;
    let lifted = lifted(land, e, highest, dug);
    let raised = lifted.map(|(top, _)| top);
    let high = raised.unwrap_or(highest);
    let y = high + sill(e, raised.is_some());
    let [left, right, ahead, rear] = lifted.map_or(e.apron, |(_, apron)| apron);
    let (half, front, back) = (e.width / 2., -e.length / 2., e.length / 2.);
    let (s, c) = js::sin_cos(e.yaw);
    let around = |u: f64, v: f64| {
        let (x, z) = (e.x + c * u + s * v, e.z - s * u + c * v);
        js::max(land.ground(x, z), land.paving(x, z))
    };
    // A landing carries the paving around an entrance that was lifted to the
    // pavement of a high street, if the land beside it is far below.
    let steep = |h: f64| [-half - left, half + right].into_iter().any(|u| [front - ahead, back + rear].into_iter().any(|v| h - around(u, v) > DROP));
    let flat = raised.filter(|h| steep(*h));
    // The newest exits stand on a paved forecourt.
    let court = (matches!(exit_shape(e).shape, Shape::Lean(_)) || walk(e).is_some()) && raised.is_none() && !plain_halls();
    let joins = !(court || raised.is_some() || plain_halls());
    let (to_street, beside) = if joins { joined(land, e, high, y) } else { (None, None) };
    // On under the edge of the pavement ahead.
    let ahead = to_street.map_or(ahead, |m| m[0] + 0.3);
    // The edge of the landing beside a street, or of the entrance itself.
    let (brink, ahead) = if beside.is_some() { (front - LANDING, js::max(1.2, ahead - LANDING)) } else { (front, ahead) };
    let apron = Apron {
        brink,
        out: if court { [3.6, 3.6, 6.2, 2.4] } else { [left, right, ahead, rear] },
        sill: (exit_form(e).steps <= 0. && !court).then_some(y),
        flat,
        raised: raised.is_some(),
        rear: if dug { y + 0.05 - beam(e) } else { f64::NEG_INFINITY },
        court,
        to_street,
        beside,
    };
    let mut floor = ExitFloor::new(land, e, apron);
    let steps = exit_form(e).steps;
    if steps > 0. {
        floor.steps = fitted(e, &floor, steps, y);
        if (e.node, e.station, e.exit) == ("3404838217", "수서", "4")
            && steps == 1. && floor.steps > 1. && joins && beside.is_none() && to_street.is_none()
        {
            suseo_approach(e, &mut floor, y);
        }
    }
    let mut flights = beside_steps(e, &floor, y);
    if steps > 0. {
        flights.push(mouth_steps(e, floor.steps, floor.apron.brink, y));
    }
    if let Some(high) = flat {
        flights.extend(landing_cells(land, e, high, floor.apron.out).iter().filter_map(|cell| cell.steps(high)));
    }
    floor.flights = flights;
    Some(floor)
}

/// 수서 4번(#20841, 2018-11-23)은 점자 띠 뒤의 낮은 문턱 하나다. 비탈에 단을 더 쌓기 전에
/// 앞바닥을 바깥 경계에서 문턱 아래까지 기울여 본다. 10 cm는 디딤판 아래 여유를 따른 추정값이다.
fn suseo_approach(e: &Entry, floor: &mut ExitFloor, y: f64) {
    let brink = floor.apron.brink;
    let reach = steps_reach(e, 1.);
    let original = floor.apron.sill;
    floor.apron.sill = Some(y - 0.10);
    // 가운데뿐 아니라 양끝에서도 지면이 단을 덮지 않고, 첫 발 높이가 fitted의 한계 안이어야 한다.
    let clear = [-0.5, -0.25, 0., 0.25, 0.5].into_iter().all(|k| {
        let u = e.width * k;
        let rise = y - floor.top(u, brink - reach - 0.1);
        (0.05..=2. * RISER - 0.05).contains(&rise)
            && [0., 0.5, 1.].into_iter().all(|t| floor.least(u, brink - t * reach) <= y - 0.05)
    });
    if clear && fitted(e, floor, 1., y) == 1. {
        floor.steps = 1.;
    } else {
        floor.apron.sill = original;
    }
}

/// How many steps lead from the mouth at `y` down to the floor. Nobody climbs a first step higher
/// than two risers, and none of them lies under the pavement or the ground.
fn fitted(e: &Entry, floor: &ExitFloor, steps: f64, y: f64) -> f64 {
    let brink = floor.apron.brink;
    let lowest = |steps: f64| y - RISER * (steps - 1.);
    let foot = |steps: f64| floor.top(0., brink - steps_reach(e, steps) - 0.1);
    let high = |steps: f64| lowest(steps) - foot(steps) + 0.05 > 2. * RISER;
    let mut steps = steps;
    while steps < 24. && high(steps) {
        steps += 1.;
    }
    let sunk = |steps: f64| {
        let reach = steps_reach(e, steps);
        let places = [-0.5, -0.25, 0., 0.25, 0.5].into_iter().flat_map(|k| [0.1, 0.5, 1.].map(|t| [e.width * k, brink - reach * t]));
        foot(steps) > lowest(steps) - 0.05 || places.map(|[u, v]| floor.least(u, v)).fold(f64::NEG_INFINITY, js::max) > lowest(steps)
    };
    while steps > 1. && sunk(steps) && !high(steps - 1.) {
        steps -= 1.;
    }
    steps
}
/// Those steps on the floor, which shows a part of the lowest riser.
fn mouth_steps(e: &Entry, steps: f64, brink: f64, y: f64) -> Flight {
    let [left, right, ahead, _] = e.apron;
    let [tread, landing] = front_flight(ahead, steps);
    let end = |i: f64| landing + tread * i;
    let treads: Vec<_> = js::range(0., steps).map(|i| [if i > 0. { end(i - 1.) } else { 0. }, end(i), y - RISER * i]).collect();
    let half = e.width / 2. + js::min(WIDER * (steps - 1.), js::min(js::min(left, right), 0.45));
    Flight { from: [0., brink], way: [0., -1.], long: end(steps - 1.), half, top: e.width / 2., under: [y - RISER * (steps - 1.) - 0.07; 2], treads }
}
/// The way out over a landing to one side: a ramp or steps to the pavement there.
fn beside_steps(e: &Entry, floor: &ExitFloor, y: f64) -> Vec<Flight> {
    let Apron { beside: Some([side, d, top]), brink, .. } = floor.apron else { return vec![] };
    let (half, front) = (e.width / 2., -e.length / 2.);
    let (middle, wide) = ((front + brink) / 2., (front - brink) / 2.);
    let (edge, out) = (side * half, side * (half + d));
    let rise = floor.paving(out, middle).unwrap_or(top) + 0.01 - y;
    let part = |from: f64, to: f64, under: [f64; 2], treads: Vec<[f64; 3]>| Flight {
        from: [from, middle], way: [side, 0.], long: js::max(0., (to - from) * side), half: wide, top: wide, under, treads,
    };
    let ramp = js::abs(rise) * 6.;
    if ramp <= d + half {
        let start = out - side * js::max(d, ramp);
        // It may begin on the landing itself.
        let first = if (start - edge) * side > 0. { start } else { edge };
        let at = y + rise * (first - start) / (out - start);
        return vec![part(edge, first, [y; 2], vec![]), part(first, out, [at, y + rise], vec![])];
    }
    let count = js::ceil(js::abs(rise) / RISER);
    let flat = out - side * count * TREAD;
    let treads = js::range(0., count).map(|i| [TREAD * i, TREAD * (i + 1.), y + rise * (i + 1.) / count]).collect();
    // Up along the inner corners of the treads, down along the same.
    let (long, first) = if rise > 0. { (count * TREAD, 0.) } else { ((count - 1.) * TREAD, rise / count) };
    vec![part(edge, flat, [y; 2], vec![]), Flight { long, ..part(flat, out, [y + first, y + rise], treads) }]
}
/// A piece of the edge of a landing with rails.
struct Cell {
    /// Its middle and its ends.
    at: [f64; 2],
    ends: [[f64; 2]; 2],
    out: [f64; 2],
    size: [f64; 2],
    /// Down to what lies before it.
    drop: f64,
    /// People walk out here, and there is no rail.
    open: bool,
    /// Steps have room on one kind of ground.
    room: bool,
}
impl Cell {
    /// Steps down to a pavement not far below the landing at `high`.
    fn steps(&self, high: f64) -> Option<Flight> {
        if !(self.open && self.room && self.drop > 0.22 && self.drop < STEPS) {
            return None;
        }
        let count = landing_treads(self.drop);
        let (fall, [u, v], [p, q]) = (self.drop / (count + 1.), self.at, self.out);
        // The last one is the pavement itself.
        let treads = js::range(0., count).map(|k| [0.3 * k, 0.3 * (k + 1.), high - fall * (k + 1.)]).collect();
        let half = js::max(0.3, js::abs(self.size[0] * q) + js::abs(self.size[1] * p)) / 2.;
        Some(Flight { from: [u + p * 0.12, v + q * 0.12], way: self.out, long: count * 0.3, half, top: half, under: [high - fall, high - self.drop], treads })
    }
}
fn landing_treads(drop: f64) -> f64 {
    js::ceil(drop / 0.18) - 1.
}
/// 석계 3번. 올린 앞바닥은 화랑로의 보도와 나란하고, 사진 42059에서는 입구의 다른 쪽이 방음벽이다.
fn seokgye_three(e: &Entry) -> bool {
    !crate::material::WEB_LOOK && e.node == "3401296539"
}
/// 석계 7번. 옆 보도의 높이로 올린 앞바닥의 둘레는 2 m 낮은 땅이고, 왼쪽 옆은 1 m 낮은 보도의 끝과 차도다. 보도가 없는 칸
/// 몇이 그리로 열려 사람이 떨어졌다. 그런 칸은 난간으로 막고 보도가 있는 칸으로만 나간다. 난간의 모양은 추정이다.
fn seokgye_seven(e: &Entry) -> bool {
    !crate::material::WEB_LOOK && e.node == "3401296542"
}
/// The edge of a landing at `high`, piece by piece. Rails stand where it ends in a drop, none where
/// it meets the pavement or the slope.
fn landing_cells(land: &(impl Land + ?Sized), e: &Entry, high: f64, [left, right, ahead, rear]: [f64; 4]) -> Vec<Cell> {
    let (w, front, back) = (e.width, -e.length / 2., e.length / 2.);
    let paving = paving_of(land, e);
    let (s, c) = js::sin_cos(e.yaw);
    let around = |u: f64, v: f64| js::max(land.ground(e.x + c * u + s * v, e.z - s * u + c * v), paving(u, v));
    let (from, to, before) = (-w / 2. - left, w / 2. + right, front - ahead);
    let open = |[u, v]: [f64; 2], out: [f64; 2]| {
        [0.1, 0.4, 0.8].into_iter().any(|d| {
            let (u, v) = (u + out[0] * d, v + out[1] * d);
            // Steps lead down to a pavement that is not far below.
            around(u, v) > high - DROP || paving(u, v) > high - STEPS
        })
    };
    let edges = [
        ([from, before], [from, back + rear], [-1., 0.], left),
        ([to, before], [to, back + rear], [1., 0.], right),
        ([from, before], [to, before], [0., -1.], ahead),
        ([from, back + rear], [to, back + rear], [0., 1.], rear),
    ];
    // 앞바닥에 붙은 보도가 0.5 m 앞에서 끊기고 차도가 되면 `drop`은 차도 밑의 땅까지라, 거기로 내는 단이 보도에 묻힌다
    // (화계 2, 중화 3, 길음 8). 첫 단의 자리가 거의 다 길 위면 단을 덮는 가장 높은 면까지만 내려간다.
    let onto_walk = |flight: &Flight| {
        /// 이보다 깊이 덮인 단을 묻힌 것으로 본다.
        const HIDDEN: f64 = 0.03;
        let places = flight.places();
        let street = |p: &&[f64; 3]| paving(p[0], p[2]).is_finite() || land.rounded_off(e.x + c * p[0] + s * p[2], e.z - s * p[0] + c * p[2]);
        let beside = places.iter().take(5).filter(street).count() >= 3;
        let sunk = places.iter().any(|p| around(p[0], p[2]) > p[1] + HIDDEN);
        (beside && sunk).then(|| high - places.iter().map(|p| around(p[0], p[2])).fold(f64::NEG_INFINITY, js::max))
    };
    let mut cells = vec![];
    for ([u0, v0], [u1, v1], out, _) in edges.into_iter().filter(|edge| edge.3 > 0.3) {
        let (wide, deep) = (u1 - u0, v1 - v0);
        let n = js::max(1., js::round((wide + deep) / 1.2));
        let at = |i: f64| [u0 + wide * i / n - out[0] * 0.12, v0 + deep * i / n - out[1] * 0.12];
        for i in js::range_to(0., n) {
            let [u, v] = at(i + 0.5);
            // A lift that stands on the edge closes it.
            if at_street_lift(e.x + c * u + s * v, e.z - s * u + c * v, -0.6) {
                continue;
            }
            let drop = high - around(u + out[0] * 0.5, v + out[1] * 0.5);
            // Never across the way to the mouth itself (exit 3 of Singeumho, exit 4 of Seokchongobun).
            let before_mouth = out[1] < 0. && at(i)[0] < w / 2. && at(i + 1.)[0] > -w / 2.;
            // Nor where the way in comes from a pavement a little farther on (exit 8 of Noryangjin).
            let reached = || {
                [-0.5, -0.25, 0., 0.25, 0.5].into_iter().any(|k| {
                    js::upto(0.1, SHORT_OF_STREET[1], 0.2).any(|d| js::abs(paving(w * k, before - d) - high) < DROP)
                })
            };
            let mouth = before_mouth && (drop < STEPS || reached());
            // Not where they would end on the roadway beside a narrow pavement.
            let paved = [0.5, 0.5 + landing_treads(drop) * 0.3].map(|d| paving(u + out[0] * d, v + out[1] * d).is_finite());
            // 석계 3번의 보도는 앞뒤 가장자리에 걸친다. 보도 밖의 낮은 땅으로 계단을 내면 그 옆이 오르막의 보도에
            // 묻힌다. 사람은 옆의 보도로 나가므로 그런 칸은 난간으로 막는다. 난간의 모양은 추정이다.
            let shut = seokgye_three(e) && drop > 0.22 && !paved[0];
            // 보도는 앞바닥과 화랑로 사이에 있으므로, 화랑로 쪽에 보도가 더 없는 칸은 차도 위다. 거기에는 아무것도 세우지 않는다.
            if shut && !js::upto(u + js::max(out[0], 0.) * 0.5, to + 4., 0.2).any(|u| paving(u, v + out[1] * 0.5).is_finite()) {
                continue;
            }
            let mut cell = Cell {
                at: [u, v],
                ends: [at(i), at(i + 1.)],
                out,
                size: [wide / n, deep / n],
                drop,
                open: !shut && (mouth || [0.1, 0.5, 0.9].into_iter().any(|k| open(at(i + k), out))),
                room: paved[0] == paved[1],
            };
            if let Some(drop) = cell.steps(high).and_then(|flight| onto_walk(&flight)) {
                cell.drop = drop;
            }
            // 보도가 없는 칸은 낮은 땅으로 열지 않는다. 앞의 규칙이 보도까지로 줄인 칸은 낙차가 작아 그대로 열려 있다.
            if seokgye_seven(e) && cell.drop > 0.22 && !paved[0] {
                cell.open = false;
            }
            cells.push(cell);
        }
    }
    cells
}
/// Places on the treads of the steps outside an exit that `opens`, on the map.
pub fn exit_treads(land: &dyn Land, e: &Entry) -> Vec<Vector3> {
    exit_floor(land, e).map_or(vec![], |floor| floor.flights.iter().flat_map(Flight::places).map(|[u, y, v]| {
        let [x, z] = floor.at(u, v);
        v3(x, y, z)
    }).collect())
}
/// Places on the plates in the floor before the moving steps of an exit that `opens`, on the map.
pub fn exit_plates(land: &dyn Land, e: &Entry) -> Vec<Vector3> {
    let form = exit_form(e);
    let (Some(mouth), Some(level)) = (form.mouth, threshold_if(land, e, land.dug(e))) else { return vec![] };
    let y = level + 0.024;
    let (s, c) = js::sin_cos(e.yaw);
    let lifts = lanes(e.width, mouth).into_iter().filter(|l| l.lift);
    lifts.flat_map(|l| [-0.4, 0., 0.4].map(|k| l.u + l.width * k)).flat_map(|u| [0.7, 1.4, 2.1].map(|v| {
        let v = v - e.length / 2.;
        v3(e.x + c * u + s * v, y, e.z - s * u + c * v)
    })).collect()
}
/// Where somebody stands who has just left an entrance.
pub fn doorstep(land: &(impl Land + ?Sized), e: &Entry, x: f64, z: f64) -> f64 {
    ground_levels(land, e, land.dug(e)).and_then(|[_, high]| landing(land, e, high, land.dug(e))).unwrap_or_else(|| land.ground(x, z))
}

pub fn has_entrance(tile: Tile) -> bool {
    TILES.contains_key(&tile)
}

/// Paving stones like those of the street, dull unless it rains. `tone` is that of the pavement there.
pub(super) fn pave(b: &Batch, tone: u32, [p, q, r, s]: [Vector3; 4]) {
    if plain_halls() {
        return b.quad(Mat::TILE, p, q, r, s, 0xbfbcb6, 1.2);
    }
    street_materials(&b.kit);
    for [a, u, v] in [[p, q, r], [p, r, s]] {
        let (mut x, mut z) = (*u.clone().sub(a), *v.clone().sub(a));
        let area = z.z * x.x - z.x * x.z;
        if js::abs(area) < 0.001 {
            continue;
        }
        if area < 0. {
            std::mem::swap(&mut x, &mut z);
        }
        let m = *Matrix4::new().make_basis(x, v3(0., 1., 0.), z).set_position(a.x, a.y, a.z);
        b.add(&TRIANGLE, SIDEWALK, &m, tone);
    }
}

/// Dark pillars beside the stairs that do not replace the board on the canopy
/// (Incheon Line 1).
fn brow(e: &Entrance) -> bool {
    !crate::material::WEB_LOOK && matches!((e.station, e.exit), ("부평시장", "2") | ("인천시청", "4") | ("지식정보단지", "4"))
}

fn sindaebang_four(e: &Entry) -> bool {
    !crate::material::WEB_LOOK && e.node == "3404818453"
}

/// 신대방 4번(#20702, #23756). 기존 문턱 앞 부채꼴 바닥만 녹색이다.
/// 횡단 점자판 바깥 중앙의 망은 사진 비례로 추정했다. 유도띠가 이어지면 그 자리를 비운다.
fn sindaebang_finish(e: &Entry, floor: &ExitFloor<'_>, shut: &dyn Fn(f64, f64) -> bool) -> Option<bool> {
    let a = &floor.apron;
    if !sindaebang_four(e)
        || (e.station, e.exit, e.above) != ("신대방", "4", true)
        || a.out != [0.35, 2.4, 4.5, 0.8]
        || a.court || a.raised || a.to_street.is_some() || a.beside.is_some()
        || a.brink != -e.length / 2. || a.sill.is_none() || !floor.flights.is_empty()
    {
        return None;
    }
    // A 4.5 m approach has 15 guide blocks. The grate spans 0.68 to 1.24 m.
    Some([0.75, 1.05, 1.35].into_iter().all(|d| {
        let [x, z] = floor.at(0., a.brink - d);
        shut(x, z)
    }))
}

fn sindaebang_uv(front: f64, grate: bool, corners: [[f64; 3]; 4]) -> Option<[[f64; 2]; 4]> {
    let [a, b, c, d] = corners;
    if a[0] >= b[0] || a[2] != b[2] || c[2] != d[2] || a[2] > front || c[2] >= a[2] {
        return None;
    }
    Some(corners.map(|[u, _, v]| {
        let t = if grate { 0.5 + (front - 0.96 - v) / 8. } else { 0.625 + (front - v) / 16. };
        [0.5 + u / 8., t]
    }))
}

fn sindaebang_surface(b: &Batch, corners: [Vector3; 4], uv: [[f64; 2]; 4]) {
    const NAME: &str = "Sindaebang exit 4 apron";
    let key = mat(NAME);
    if !b.kit.has(key) {
        let map = canvas_map(256., 256., |p, w, h| {
            p.set_fill_style(css("#508069"));
            p.fill_rect(0., 0., w, h);
            // Flush cover, about 0.50 x 0.56 m. No second plane or change to walking height.
            p.set_fill_style(css("#86918a"));
            p.fill_rect(120., 119., 16., 18.);
            p.set_fill_style(css("#4e5854"));
            p.fill_rect(121., 120., 14., 16.);
            p.set_fill_style(css("#1b2322"));
            for x in [122., 126.5, 131.] {
                for y in [121., 124., 127., 130., 133.] {
                    p.fill_rect(x, y, 3., 1.8);
                }
            }
        });
        b.kit.set(NAME, crate::material::Material { map: Some(Arc::new(map)), roughness: 0.87, ..crate::material::Material::standard() });
    }
    b.own_sign(key);
    b.quad_uv(key, [0, 1, 2, 3].map(|i| (corners[i], uv[i])), 0xffffff);
}

/// 신대방 4번(20702, 23756)은 짧은 평지붕 밑에서 바로 위로 오른다.
/// 계단 수와 치수는 추정. Passages::down이 역 안으로 넘기는 1.9 m까지는
/// 보행자 반경(0.22 m)을 더해도 바닥이 평평하도록 첫 단을 더 안에 둔다.
fn sindaebang_steps(e: &Entry, site: &Site, mut rail: impl FnMut(Vector3, Vector3)) {
    const COUNT: usize = 17;
    let (block, point) = (site.block, site.point);
    let (front, back, depth) = (-e.length / 2., e.length / 2., 2.30);
    let (foot, span) = (front + depth, e.width - 0.48);
    let run = (back - foot) / COUNT as f64;
    block(Mat::BASE, 0., 2.885, front + depth / 2., e.width, 0.235, depth, e.tint);
    for side in [-1., 1.] {
        let post = side * (e.width / 2. - 0.12);
        block(Mat::LAMP, side * 0.82, 2.758, front + 1.15, 0.21, 0.022, 0.21, 0xfff9ee);
        block(Mat::BASE, post, 0.13, front + depth / 2., 0.24, 0.26, depth, 0xa7a49f);
        for v in [front + 0.15, foot - 0.15] {
            block(Mat::STEEL, post, 1.51, v, 0.24, 2.52, 0.30, 0x74787a);
        }
        // 양옆 손잡이는 입구 쪽 수평 부분에서 마지막 단까지 끊기지 않는다.
        let u = side * (span / 2. - 0.08);
        let grip = |i: usize| point(u, 0.86 + (i + 1) as f64 * RISER, foot + i as f64 * run);
        let end = point(u, 0.86 + COUNT as f64 * RISER, back - 0.10);
        rail(point(u, 0.86 + RISER, foot - 0.55), grip(0));
        rail(point(post, 0.86 + RISER, foot - 0.15), point(u, 0.86 + RISER, foot - 0.15));
        rail(grip(0), grip(COUNT - 1));
        rail(grip(COUNT - 1), end);
        rail(end, point(u, COUNT as f64 * RISER, back - 0.10));
        for i in (0..COUNT).step_by(4) {
            rail(grip(i), point(u, (i + 1) as f64 * RISER, foot + i as f64 * run));
        }
    }
    for i in 0..COUNT {
        let v = foot + i as f64 * run;
        let h = (i + 1) as f64 * RISER;
        block(Mat::BASE, 0., h / 2., v + run / 2., span, h, run, 0xbab7af);
        block(Mat::STEEL, 0., h - 0.021, v, span, 0.03, 0.024, 0x686a68);
        for side in [-1., 1.] {
            block(Mat::BASE, side * (e.width / 2. - 0.12), (h + 0.23) / 2., v + run / 2., 0.24, h + 0.23, run, 0xcdcbc4);
        }
    }
}

/// Photo 3704. The two discs on the canopy precede the station name.
/// Use just the line numbers on this small board.
fn euljiro_seven_lines(e: &Entry) -> Option<[(&'static str, u32, f64); 2]> {
    ((e.node, e.station, e.exit) == ("3403193491", "을지로4가", "7"))
        .then_some([("2", 0x258746, 29.), ("5", 0x8751a8, 78.)])
}

// Only the photographed street-facing lintels. At Hongik, the three disc colours
// are visible, but the two rail names are abbreviated and their order inferred.
fn west_transfer_lines(e: &Entry) -> &'static [(&'static str, u32, f64)] {
    match (e.node, e.station, e.exit) {
        ("3121497029", "합정", "1") => &[("2", 0x258746, 29.), ("6", 0xad6232, 78.)],
        ("3404932011", "홍대입구", "9") => &[("2", 0x258746, 26.), ("공항", 0x078aba, 70.), ("경의", 0x295baa, 114.)],
        _ => &[],
    }
}

fn transfer_name_slot(count: usize) -> (f64, f64) {
    if count == 3 { (220., 150.) } else { (201., 178.) }
}

pub fn subway_entrances(b: &Batch, land: &dyn Land, tile: Tile) {
    let Some(entries) = TILES.get(&tile) else { return };
    for &e in entries {
        super::props::placing::street_doors(b, land, e);
        super::props::forecourt_kr::draw(b, land, e, walk(e));
        if front_mouth(&b.course.line.code, e.station, e.exit) || super::stations::house_doors_metro::hall_door(&b.course.line.code, e) {
            // The things before it stand there all the same.
            if ground_levels(land, e, false).is_some() {
                super::props::placing::square(b, land, e);
            }
            continue;
        }
        if elsewhere(e) {
            super::stations::house_doors_rest::porch(b, land, e);
            continue;
        }
        if e.station == "초월" {
            chowol_hall(b, land);
        }
        let (x, z, w, l, yaw, roof, wall, tint) = (e.x, e.z, e.width, e.length, e.yaw, e.roof, e.wall, e.tint);
        let Some([low, highest]) = ground_levels(land, e, land.dug(e)) else { continue };
        super::props::placing::square(b, land, e);
        let lifted = lifted(land, e, highest, land.dug(e));
        let raised = lifted.map(|(top, _)| top);
        let high = raised.unwrap_or(highest);
        let (s, c) = js::sin_cos(yaw);
        let (front, back, edge) = (-l / 2., l / 2., w / 2. - 0.13);
        let earth = |u: f64, v: f64| land.ground(x + c * u + s * v, z - s * u + c * v);
        let [left, right, ahead, rear] = lifted.map_or(e.apron, |(_, apron)| apron);
        // What somebody walks on beside an entrance that was lifted.
        let around = |u: f64, v: f64| js::max(earth(u, v), land.paving(x + c * u + s * v, z - s * u + c * v));
        let Some(floor) = exit_floor(land, e) else { continue };
        let landing = floor.apron.flat;
        let ground = |u: f64, v: f64| floor.footing(u, v);
        let form = exit_form(e);
        let stepped = form.steps > 0.;
        let y = high + sill(e, raised.is_some());
        let point = |u: f64, h: f64, v: f64| v3(x + c * u + s * v, y + h, z - s * u + c * v);
        let block = |mat: Mat, u: f64, h: f64, v: f64, a: f64, bh: f64, d: f64, color: u32| {
            b.block(mat, x + c * u + s * v, y + h, z - s * u + c * v, a, bh, d, color, yaw)
        };
        let (frame, dark) = (0x959fa0, 0x303b40);
        let (canopy, attached, arch) = (roof != "open" || super::stations::seohae_exits::kit(e).is_some(), roof == "wall", roof == "arch");
        let kind = exit_shape(e);
        let shape = kind.shape;
        // These roofs bring their own posts and panes.
        let hooded = own_hood(e);
        let own = super::stations::k6_west::faced(e) || super::stations::k6_survey::arched(e) || super::stations::k3_survey::own_roof(e) || hooded.is_some() || shape != Shape::Plain || form.slope || form.cap || form.truss || form.barrel || form.shell || form.flare;
        let flights = lanes(w, form.mouth.unwrap_or("s"));
        let site = Site { point: &point, block: &block, ground: &|u, v| ground(u, v) - y, frame, glaze: form.glaze };
        let skirt = y - low + 0.25;
        // Exits stand on pale granite. The scanned granite map is dark brown.
        let dug = land.dug(e);
        if dug {
            rim(e, &site, skirt, 0x999991);
            if let Some(far) = land.dug_to(e) {
                lid(e, &site, far, &|u, v| around(u, v) - y, 0x999991);
            }
        } else {
            block(Mat::BASE, 0., -skirt / 2., 0., w, skirt, l, 0x999991);
        }
        if landing.is_some() {
            let (from, to, before) = (-w / 2. - left, w / 2. + right, front - ahead);
            let tall = high - low + 0.6;
            // Around the hole for the stairs, or in one piece.
            let ends = [[from, before, to, back + rear, f64::INFINITY]];
            let hole = [-w / 2. + 0.1, front + 0.7, w / 2. - 0.1, back - 0.1];
            // 계단은 출구 뒤로도 내려간다. 그 위의 판은 정면 보보다 얇다.
            let deep = f64::INFINITY;
            let thin = js::max(0.2, beam(e) + high - y);
            let parts = [
                [from, before, to, hole[1], deep],
                [from, hole[3], hole[0], back + rear, deep],
                [hole[0], hole[3], hole[2], back + rear, thin],
                [hole[2], hole[3], to, back + rear, deep],
                [from, hole[1], hole[0], hole[3], deep],
                [hole[2], hole[1], to, hole[3], deep],
            ];
            for &[a, near, z, far, most] in if dug { &parts[..] } else { &ends[..] } {
                let tall = js::min(tall, most);
                if z - a > 0.01 && far - near > 0.01 {
                    block(Mat::BASE, (a + z) / 2., high - y - tall / 2., (near + far) / 2., z - a, tall, far - near, 0x999991);
                }
            }
            for cell in landing_cells(land, e, high, [left, right, ahead, rear]) {
                let ([u, v], [wide, deep], drop) = (cell.at, cell.size, cell.drop);
                if cell.open {
                    if cell.steps(high).is_some() {
                        let treads = landing_treads(drop);
                        for k in js::range_to(0., treads) {
                            let (far, fall) = (0.27 + k * 0.3, drop * (k + 1.) / (treads + 1.));
                            let tall = drop - fall + 0.3;
                            block(Mat::BASE, u + cell.out[0] * far, high - y - fall - tall / 2., v + cell.out[1] * far, js::max(0.3, js::abs(wide)), tall, js::max(0.3, js::abs(deep)), 0xa7a7a0);
                        }
                    }
                    continue;
                }
                let base = high - y + 0.05;
                let beam = |h: f64, thick: f64, tall: f64, mat: Mat, color: u32| {
                    block(mat, u, base + h, v, js::max(thick, wide), tall, js::max(thick, deep), color);
                };
                beam(0.06, 0.2, 0.18, Mat::BASE, 0xa4a7a5);
                beam(0.62, 0.05, 0.05, Mat::STEEL, 0x797f80);
                beam(1.08, 0.07, 0.07, Mat::STEEL, 0x797f80);
                for [u, v] in cell.ends {
                    block(Mat::STEEL, u, base + 0.55, v, 0.06, 1.1, 0.06, 0x747c81);
                }
            }
        }
        let Apron { court, to_street, beside, brink, .. } = floor.apron;
        let paving = |u: f64, v: f64| land.paving(x + c * u + s * v, z - s * u + c * v);
        let middle = front - LANDING / 2.;
        // 보도의 블록이 회색이 아닌 역에서는 출구의 둘레도 같은 색이다.
        let tone = super::props::placing::paving(point(0., 0., front)).blocks;
        let ahead = to_street.map_or(ahead, |m| m[0]);
        let ahead = if beside.is_some() { js::max(1.2, ahead - LANDING) } else { ahead };
        // A slab is closed down to the ground.
        let hem_to = |[from, to]: [Vector3; 2], [a, z]: [f64; 2]| {
            let down = |p: Vector3, low: f64| v3(p.x, js::max(js::min(p.y, land.ground(p.x, p.z)) - 0.1, low), p.z);
            b.quad(Mat::BASE, from, to, down(to, z), down(from, a), 0x999991, 1.2);
        };
        let hem = |from: Vector3, to: Vector3| hem_to([from, to], [f64::NEG_INFINITY; 2]);
        if let Some([side, d, top]) = beside {
            let edge = side * w / 2.;
            let out = edge + side * d;
            let level = |v: f64| Some(paving(out, v)).filter(|y| y.is_finite()).unwrap_or(top) + 0.01 - y;
            let rise = level(middle);
            // A ramp of 1 in 6 may begin on the landing itself.
            let ramp = js::abs(rise) * 6.;
            let flight = if ramp <= d + w / 2. { 0. } else { js::ceil(js::abs(rise) / RISER) };
            let run = if flight > 0. { js::max(d, flight * TREAD) } else { js::max(d, ramp) };
            let start = out - side * run;
            // 앞에 단이 있으면 어귀부터 첫 단까지가 한 장의 돌바닥이다(19299, 30720, 40911). 보도블록을 깔면
            // 단만 어귀에서 떨어져 보인다.
            let slab = if stepped { 0xb8b5ae } else { 0x999991 };
            block(Mat::BASE, 0., -skirt / 2., middle, w, skirt, LANDING, slab);
            if !stepped {
                pave(b, tone, [point(-w / 2., 0.008, front), point(w / 2., 0.008, front), point(w / 2., 0.008, brink), point(-w / 2., 0.008, brink)]);
            }
            // The guide blocks turn with the way out, on to those of the pavement.
            let strip = |from: [f64; 3], to: [f64; 3], across: [f64; 2]| {
                let at = |p: [f64; 3], k: f64| point(p[0] + across[0] * k, p[1], p[2] + across[1] * k);
                guide_blocks(b, Mat::RIBS, [at(to, -0.15), at(to, 0.15), at(from, 0.15), at(from, -0.15)]);
            };
            // The faces of the paving look away from it, on either hand.
            let edge_of = |near: bool, from: Vector3, to: Vector3| if (side > 0.) == near { hem(to, from) } else { hem(from, to) };
            let before = shoulder_start(e, &floor);
            let slopes = |line: &[[f64; 3]], closed: bool| {
                for q in shoulders(line, &|u, v| ground(u, v) - y, front, before, closed) {
                    pave(b, tone, q.map(|[u, h, v]| point(u, h, v)));
                }
            };
            strip([0., 0.026, front], [0., 0.026, middle - 0.15], [1., 0.]);
            if flight > 0. {
                let flat = out - side * flight * TREAD;
                let foot = [front, brink].map(|v| [point(edge, 0.008, v), point(flat, 0.008, v)]);
                if (flat - edge) * side > 0.05 {
                    pave(b, tone, [foot[0][0], foot[0][1], foot[1][1], foot[1][0]]);
                    edge_of(true, foot[0][0], foot[0][1]);
                    edge_of(false, foot[1][0], foot[1][1]);
                    slopes(&[[edge, 0.008, 0.008], [flat, 0.008, 0.008]], true);
                }
                // A cheek on either side closes the steps, with a rail where they are many.
                let nose = |t: f64| js::min(rise * t + js::max(rise, 0.) / flight, js::max(rise, 0.)) + 0.06;
                let run = flight * TREAD;
                let bend = if rise > 0. { 1. - 1. / flight } else { 0.5 };
                for (near, v0, v1) in [(true, front, front + CHEEK), (false, brink - CHEEK, brink)] {
                    let from = if near { js::max(0., (w / 2. + 0.35 - flat * side) / run) } else { 0. };
                    let ts = [from, js::max(from, bend), 1.];
                    let at = |t: f64, v: f64| point(flat + side * run * t, nose(t), v);
                    for t in ts.windows(2).filter(|t| t[1] - t[0] > 0.01) {
                        let [a, b_, c_, d_] = [at(t[0], v1), at(t[1], v1), at(t[1], v0), at(t[0], v0)];
                        let top = if side > 0. { [a, b_, c_, d_] } else { [b_, a, d_, c_] };
                        b.quad(Mat::BASE, top[0], top[1], top[2], top[3], 0xb8b5ae, 1.2);
                        edge_of(true, a, b_);
                        edge_of(false, d_, c_);
                    }
                    let (low, high) = (at(from, v0), at(from, v1));
                    if side > 0. { hem(high, low) } else { hem(low, high) }
                    if flight >= 5. && from < 0.8 {
                        let v = (v0 + v1) / 2.;
                        let over = |t: f64, h: f64| {
                            let p = at(t, v);
                            v3(p.x, p.y + h, p.z)
                        };
                        for t in ts.windows(2).filter(|t| t[1] - t[0] > 0.01) {
                            b.rod(Mat::STEEL, over(t[0], 0.86), over(t[1], 0.86), 0.022, 0xb9bdbe, 0.);
                        }
                        let posts = js::max(1., js::round(run * (1. - from) / 1.3));
                        for i in js::range_to(0., posts) {
                            let t = from + (1. - from) * i / posts;
                            b.rod(Mat::STEEL, over(t, -0.02), over(t, 0.86), 0.02, 0xb9bdbe, 0.);
                        }
                    }
                }
                for i in js::range(0., flight) {
                    let h = rise * (i + 1.) / flight;
                    let u = flat + side * TREAD * (i + 0.5);
                    block(Mat::BASE, u, (h - skirt) / 2., middle, TREAD, h + skirt, LANDING, if i % 2. != 0. { 0xb1aea7 } else { 0xb8b5ae });
                }
                // Warning blocks across the whole flight at its foot and its head.
                let warning = |u: f64, h: f64| {
                    let at = |k: f64, v: f64| point(u + side * k, h, v);
                    guide_blocks(b, Mat::BUMPS, [at(0., front - 0.06), at(0., brink + 0.06), at(0.3, brink + 0.06), at(0.3, front - 0.06)]);
                };
                warning(flat - side * 0.45, 0.026);
                warning(out + side * 0.08, rise + 0.018);
                if flat * side > 0.75 {
                    strip([side * 0.15, 0.026, middle], [flat - side * 0.45, 0.026, middle], [0., 1.]);
                }
            } else {
                let [near, far] = [front, brink].map(|v| [point(start, 0.008, v), point(out, level(v), v)]);
                pave(b, tone, [near[0], near[1], far[1], far[0]]);
                edge_of(true, near[0], near[1]);
                edge_of(false, far[0], far[1]);
                let last = [out, level(front), level(brink)];
                if (start - edge) * side > 0.05 {
                    slopes(&[[edge, 0.008, 0.008], [start, 0.008, 0.008], last], false);
                } else {
                    // The ramp begins on the landing, so it is part of the way up at the edge.
                    let t = (edge - start) / (out - start);
                    slopes(&[[edge, mix(0.008, last[1], t), mix(0.008, last[2], t)], last], false);
                }
                if start * side > 0.15 {
                    strip([side * 0.15, 0.026, middle], [start, 0.026, middle], [0., 1.]);
                }
                strip([start, 0.03, middle], [out, rise + 0.022, middle], [0., 1.]);
            }
            let on = paving(out + side, middle);
            if on.is_finite() {
                strip([out, rise + 0.018, middle], [out + side, on + 0.028 - y, middle], [0., 1.]);
            }
        }
        if court {
            let paving = |u: f64, v: f64| paving(u, v) - y;
            let under = |u: f64, v: f64, base: f64| floor.under_steps(u, v, base + y) - y;
            exit_court(b, e, &site, &paving, &under, front - steps_reach(e, floor.steps), stepped, lean_side(e));
        }
        let shut = |x: f64, z: f64| b.on_street(x, z, 0.) && !land.paving(x, z).is_finite();
        let finish = sindaebang_finish(e, &floor, &shut);
        for piece in if court { vec![] } else { floor.pieces() } {
            let corners = floor.world(piece.corners);
            // 둥근 모퉁이의 차도까지 나오지 않는다. 그 안쪽은 모퉁이의 보도가 덮는다(청구 3번).
            if corners.iter().any(|p| land.rounded_off(p.x, p.z)) {
                continue;
            }
            if let Some(uv) = finish.and_then(|grate| sindaebang_uv(front, grate, piece.corners)) {
                sindaebang_surface(b, corners, uv);
            } else {
                pave(b, tone, corners);
            }
            // Where it stands above the land there is a side to it.
            let [.., near, far] = corners;
            if piece.outer && landing.is_none() && [near, far].iter().any(|p| p.y > land.ground(p.x, p.z) + 0.12) {
                // 계단 위에서는 천장까지만 내려간다.
                let [.., from, to] = piece.corners.map(|[u, _, v]| [u, v]);
                for ends in edge_over(e, land.dug_to(e), to, from) {
                    let at = |t: f64| v3(mix(far.x, near.x, t), mix(far.y, near.y, t), mix(far.z, near.z, t));
                    hem_to(ends.map(|p| at(p[0])), ends.map(|p| y + p[1]));
                }
            }
        }
        // The guide blocks end at a carriageway.
        if stepped {
            let out = brink - front;
            let below = Site {
                point: &|u, h, v| point(u, h, v + out),
                block: &|mat: Mat, u: f64, h: f64, v: f64, a: f64, bh: f64, d: f64, color: u32| block(mat, u, h, v + out, a, bh, d, color),
                ground: &|u, v| ground(u, v + out) - y,
                ..site
            };
            let foot = brink - front_steps(b, e, &below, floor.steps, skirt);
            // Warning blocks across the way 0.3 m before the lowest step (#4709, #28377),
            // on the slab in front or on the pavement beyond it.
            let half = w / 2. - 0.25;
            let ends = [(-half, foot - 0.3), (half, foot - 0.3), (half, foot - 0.6), (-half, foot - 0.6)];
            if !court && ends.iter().all(|(u, v)| floor.within(*u, *v) || floor.paving(*u, *v).is_some()) {
                floor.strip(b, Mat::BUMPS, [-half, foot - 0.45], [half, foot - 0.45], 0.15, &shut);
            }
        } else if ahead > 0. && !court && beside.is_none() {
            let v = front - ahead;
            // On to the guide blocks in the middle of the pavement.
            let on = if to_street.is_some() && paving(0., v - 1.).is_finite() { v - 1. } else { v };
            floor.strip(b, Mat::RIBS, [0., front], [0., on], 0.15, &shut);
        }
        if !stepped {
            studs(b, &|u, v| point(u, 0.028, v), [0.215 - w / 2., w / 2. - 0.215], [front + 0.19, front + 0.49]);
        }
        super::stations::k1n_survey::exit(b, e, &site);
        super::stations::k1n_far::exit(b, e, &site);
        super::stations::k8_end::exit(b, e, &site);
        super::stations::k3_north::exit(b, e, &site);
        super::stations::k6_east::exit(b, e, &site);
        if beside.is_none() {
            super::stations::kx_sillim::approach(b, e, &site, ahead);
            super::stations::kx_gtx::approach(b, e, &site);
        }
        super::stations::kn_survey::exit(b, e, &site);
        super::stations::k4_gwacheon::exit(b, e, &site);
        super::stations::kw_gimpo::exit(b, e, &site);
        let sindaebang = sindaebang_four(e);
        if sindaebang {
            sindaebang_steps(e, &site, |a, z| b.rod(Mat::STEEL, a, z, 0.033, 0xacb1b3, 0.));
        } else if attached || e.above {
            block(Mat::GLASS, 0., 1.32, back - 0.12, w - 0.32, 2.64, 0.12, 0x738e94);
            for side in [-1., 1.] {
                block(Mat::STEEL, side * 0.05, 1.33, back - 0.22, 0.055, 2.66, 0.085, frame)
            }
        } else {
            // Only the mouth is above the terrain. The opaque pavement stays
            // intact and the panel shows the stairs that go down below it.
            stairwell_materials(&b.kit);
            let lining = lining(e);
            if dug {
                stair_pit(b, e, &site, &flights);
            } else {
                block(STAIRWELL, 0., 0.015, 0.28, w - 0.31, 0.03, l - 0.96, lining);
            }
            // The same tiles go on above the ground, up to the coping or the glass.
            block(Mat::BASE, 0., 0.49, back - 0.214, w - 0.5, 0.92, 0.014, lining);
            shelter_plate(b, e, &site);
            super::stations::line1_jongno_sites::exit(b, e, &site);
            super::stations::line1_rest::exit(b, e, &site);
            super::stations::k6_survey::exit(b, e, &site);
            super::stations::k6_west::exit(b, e, &site);
            super::stations::k6_centre::exit(b, e, &site);
            if !form.round {
                let h = if wall == "glass" { 0.27 } else { 0.95 };
                for side in [-1., 1.] {
                    block(Mat::BASE, side * (edge - 0.114), 0.03 + h / 2., 0.28, 0.012, h, l - 0.96, lining);
                }
            }
            if form.mouth.is_some() {
                escalator_heads(b, e, &site, &flights, !dug);
            }
            block(Mat::BASE, 0., 0.485, back - 0.108, w - 0.25, 0.97, 0.2, 0xbdbbb3);
        }
        if form.round {
            round_walls(b, e, &site);
        }
        for sign in if form.round || sindaebang { &[][..] } else { &[-1., 1.] } {
            let u = sign * edge;
            block(Mat::BASE, u, 0.155, 0., 0.22, 0.31, l, 0x938f8b);
            let glass = wall == "glass";
            let material = match wall {
                "glass" => Mat::GLASS,
                "tile" => Mat::TILE,
                _ => Mat::BASE,
            };
            block(
                material,
                u,
                0.657,
                0.,
                if glass { 0.048 } else { 0.181 },
                0.71,
                l - 0.13,
                if glass { 0xc5dcdf } else { 0xbebdb6 },
            );
            block(Mat::STEEL, u, 1.034, 0., 0.195, 0.076, l, frame);
            b.rod(
                Mat::STEEL,
                point(u - sign * 0.14, 0.86, front),
                point(u - sign * 0.14, 0.86, back),
                0.037,
                frame,
                0.,
            );
            let n = (l / 1.97).ceil();
            for i in 0..=n as usize {
                let v = front + 0.11 + i as f64 * (l - 0.22) / n;
                block(Mat::STEEL, u, 0.679, v, 0.096, 0.78, 0.083, frame);
                block(Mat::STEEL, u - sign * 0.07, 0.86, v, 0.17, 0.04, 0.04, frame);
                if canopy && !own {
                    block(Mat::STEEL, u, 1.87, v, 0.112, 1.89, 0.112, tint)
                }
            }
            if !canopy || own {
                continue;
            }
            block(Mat::STEEL, u, 2.79, 0., 0.176, 0.167, l, tint);
            block(Mat::LAMP, u - sign * 0.098, 2.697, 0., 0.083, 0.056, l * 0.61, 0xf3f4e6);
            if !form.pier && (roof == "glass" || arch) {
                let (pane, tone) = site.pane(form.glaze.and_then(|g| g.side), PANE);
                block(pane, u, 1.91, 0., 0.029, 1.69, l - 0.22, tone)
            }
        }
        // Posts stand before the lattice beams as well (#1128, #18999).
        let posts = kind.stone || form.truss;
        if posts {
            plated_posts(b, e, &site, &form);
            facility_plate(b, e, &site, &form);
        }
        sand_bin(b, e, &site);
        if kind.iron {
            iron_rail(b, e, &site);
        }
        let fascia = form.cap.then(|| cap_roof(b, e, &site));
        let modelled = priority_models_kr::has_roof(e.station, e.exit);
        if modelled {
            priority_models_kr::exit_roof(b, e.station, e.exit, point(0., 0., front), yaw + js::PI);
        } else if super::stations::k3_survey::own_roof(e) {
            super::stations::k3_survey::roof(b, e, &site);
        } else if let Some(kind) = hooded {
            hood_roof(b, e, &site, kind);
        } else if form.shell {
            shell_roof(b, &site);
        } else if form.slope || shape == Shape::Slope {
            sloped_roof(b, e, &site, &form);
        } else if let Shape::Lean(kind) = shape {
            lean_roof(b, e, &site, kind);
        } else if shape == Shape::Curve {
            frame_roof(b, e, &site, &curved(e), front, tint);
        } else if shape == Shape::Portal {
            portal(b, e, &site);
        } else if shape == Shape::Wedge {
            wedge(b, e, &site);
        } else if shape == Shape::Ramp {
            ramp(b, e, &site);
        } else if shape == Shape::Sheet {
            sheet(b, e, &site);
        } else if shape == Shape::Gate {
            gate(b, e, &site);
        } else if shape == Shape::Hood {
            hood(b, e, &site);
        } else if form.truss {
            truss_roof(b, e, &site, form.gable);
        } else if form.barrel {
            barrel_roof(b, e, &site, &flights);
        } else if form.flare {
            flare_roof(b, e, &site);
        } else if form.pier {
            pier_roof(b, e, &site);
        } else if super::stations::k6_west::stone_front(b, e, &site) {
        } else if super::stations::k6_survey::arch(b, e, &site) {
        } else if arch {
            let hp = |i: f64, v: f64| point(w * i / 10., 3.38 - 0.022 * i * i, v);
            let (glass, over) = site.pane(form.glaze.map(|g| g.roof), tint);
            for k in -5..5 {
                let i = k as f64;
                b.quad(glass, hp(i, front), hp(i, back), hp(i + 1., back), hp(i + 1., front), over, 1.);
                for v in [front + 0.06, 0., back - 0.06] {
                    b.rod(Mat::STEEL, hp(i, v), hp(i + 1., v), 0.047, frame, 0.)
                }
            }
        } else if canopy && fascia.is_none() && !sindaebang {
            let glass = roof == "glass";
            let (key, tone) = if glass { site.pane(form.glaze.map(|g| g.roof), tint) } else { (Mat::BASE, tint) };
            block(key, 0., 2.885, 0., w, if glass { 0.065 } else { 0.235 }, l, tone);
            for v in [front + 0.06, 0., back - 0.06] {
                block(Mat::STEEL, 0., 2.83, v, w, 0.117, 0.119, frame)
            }
        }
        if form.visor {
            front_visor(e, &site);
        }
        if suin(e) && canopy {
            front_parts(b, e, &site);
        }
        if let Some(head) = form.head {
            roof_head(b, e, &site, head);
        }
        if let Some(pole) = kind.pole {
            let name = format!("Seoul exit {}{}", if canopy && !form.flare { "pole " } else { "" }, e.node);
            if exit_pole(b, e, &site, pole, &name) && !brow(e) && (!canopy || modelled || kind.bare || form.flare || super::stations::k3_survey::own_roof(e)) {
                continue;
            }
        }
        if super::stations::k1n_far::named(e) || hooded.is_some() || super::stations::k6_survey::arched(e) {
            continue;
        }
        if form.pier {
            pier_signs(b, e, &site);
            continue;
        }
        let name = format!("Seoul exit {}", e.node);
        let key = mat(&name);
        if let Some(plate) = board(e, shape) {
            let (h, v, width, height) = (plate.h, plate.v, plate.width, plate.height);
            if plate.back {
                block(Mat::RUBBER, 0., h, v, width + 0.05, height + 0.05, 0.12, dark);
            }
            if !b.kit.has(key) {
                let map = canvas_map(plate.size[0], plate.size[1], |p, w, h| {
                    let title = |text: &str, x: f64, y: f64, size: f64, width: f64, color: u32| {
                        p.set_fill_style(hex(color));
                        p.set_font(Font::new(&["Seoul", "Malgun Gothic", "sans-serif"], 700, size));
                        p.fill_text(text, x, y, width);
                    };
                    let (white, yellow) = (0xf8f7ee, 0xffca34);
                    p.set_fill_style(hex(match shape {
                        _ if plate.blue => 0x2456a8,
                        Shape::Wedge => 0x8d8a84,
                        Shape::Hood => 0x5b5e62,
                        _ => 0x26282b,
                    }));
                    p.fill_rect(0., 0., w, h);
                    p.set_text_align(Align::Center);
                    p.set_text_baseline(Baseline::Middle);
                    if plate.size[0] < 200. {
                        title(e.exit, w / 2., h * 0.46, 74., w - 14., 0xf2b92c);
                        title(e.station, w / 2., h * 0.88, 17., w - 8., white);
                    } else if plate.blue {
                        p.set_fill_style(hex(if suin(e) { 0xf5b81c } else { 0x8fc31f }));
                        p.begin_path();
                        p.arc(40., 32., 20., 0., js::PI * 2.);
                        p.fill();
                        title(e.station, 170., 33., 38., 200., white);
                        title(e.en, 350., 34., 18., 130., white);
                        title(e.exit, 478., 33., 42., 50., white);
                    } else if plate.square {
                        p.set_fill_style(hex(yellow));
                        p.fill_rect(40., 12., 44., 40.);
                        title(e.exit, 62., 33., 32., 40., 0x26282b);
                        title(e.station, 234., 33., 36., 170., white);
                        title(e.en, 384., 34., 17., 118., white);
                    } else {
                        let (ko, en) = super::stations::kw_gimpo::way_name(e).unwrap_or((e.station, e.en));
                        let seven = euljiro_seven_lines(e);
                        let lines = match &seven {
                            Some(pair) => &pair[..],
                            None => west_transfer_lines(e),
                        };
                        if !lines.is_empty() {
                            for &(number, tint, x) in lines {
                                p.save();
                                p.translate(x, h / 2.);
                                // The 512 × 64 texture is stretched to a 2.86 × 0.29 m plate.
                                p.scale(w * height / (h * width), 1.);
                                for (r, color) in [(24., white), (22., tint)] {
                                    p.set_fill_style(hex(color));
                                    p.begin_path();
                                    p.arc(0., 0., r, 0., js::PI * 2.);
                                    p.fill();
                                }
                                let size = if number.is_ascii() { 35. } else { 20. };
                                title(number, 0., 1., size, 36., white);
                                p.restore();
                            }
                            let (center, span) = transfer_name_slot(lines.len());
                            title(ko, center, 33., 40., span, white);
                        } else {
                            title(ko, 170., 33., 40., 250., white);
                        }
                        title(en, 375., 35., 20., 140., white);
                        title(e.exit, 476., 33., 42., 58., yellow);
                    }
                });
                b.kit.sign(&name, &Arc::new(map), 0.92);
            }
            b.own_sign(key);
            block(key, 0., h, v - 0.066, width, height, 0.008, 0xffffff);
            continue;
        }
        // The narrow brown board of the city's operator, on the lintel of a barrel.
        let narrow = form.city || form.barrel;
        let (u, h, v) = match &fascia {
            Some(f) => (f.u, f.h, f.v + 0.045),
            None if form.barrel => (0., 2.74, front - 0.4),
            None if narrow => (0., 2.44, front + 0.5),
            None if super::stations::k6_west::faced(e) => (0., 4.1, front - 0.13),
            None if canopy => (0., 2.526, front + 0.097),
            None => (edge - 0.1, 2.05, front + 0.097),
        };
        if !canopy {
            block(Mat::STEEL, u, 1.1, v, 0.116, 2.2, 0.125, dark)
        }
        let (width, height) = match &fascia {
            Some(_) => (0.34 * 6., 0.34),
            None if narrow => (js::min(w - 0.6, 2.7), 0.27),
            None if canopy => (js::min(w - 0.4, 3.3), 0.463),
            None => (0.465, 1.68),
        };
        let (deep, body) = if narrow { (0.09, 0x352c30) } else { (0.14, dark) };
        block(Mat::RUBBER, u, h, v, fascia.as_ref().map_or(width, |f| f.width), height, deep, body);
        if form.shell {
            for o in [-1.1, 1.1] {
                b.rod(Mat::STEEL, point(u + o, h + height / 2., v), point(u + o, shell_height(u + o, v), v), 0.02, frame, 0.);
            }
        }
        if !b.kit.has(key) {
            let (pw, ph) = if narrow {
                (512., 52.)
            } else if canopy {
                (384., 64.)
            } else {
                (96., 320.)
            };
            let map = canvas_map(pw, ph, |p, w, h| {
                p.set_fill_style(hex(if narrow { 0x3a3034 } else { 0x24353e }));
                p.fill_rect(0., 0., w, h);
                p.set_text_align(Align::Center);
                p.set_text_baseline(Baseline::Middle);
                let title = |text: &str, x: f64, y: f64, size: f64, width: f64, color: u32| {
                    p.set_fill_style(hex(color));
                    p.set_font(Font::new(&["Seoul", "Malgun Gothic", "sans-serif"], 700, size));
                    p.fill_text(text, x, y, width);
                };
                if narrow {
                    let half = js::min(95., e.station.encode_utf16().count() as f64 * 15.5);
                    title(e.station, w / 2. - 24., 27., 31., 190., 0xf8f7ee);
                    title(e.en, w / 2. + half + 22., 28., 11., 90., 0xf8f7ee);
                    title(e.exit, 470., 27., 33., 56., 0xe3a53a);
                } else if canopy {
                    title(e.station, 150., 22., 34., 270., 0xf8f7ee);
                    title(e.en, 150., 51., 18., 270., 0xf8f7ee);
                    title(e.exit, 340., 33., 46., 76., 0xffca34);
                } else {
                    title(e.exit, 48., 36., 54., 84., 0xffca34);
                    title("출입구", 48., 78., 20., 88., 0xf8f7ee);
                    let count = e.station.chars().count() as f64;
                    let pitch = 42f64.min(205. / count);
                    for (i, ch) in e.station.chars().enumerate() {
                        title(
                            &ch.to_string(),
                            48.,
                            201. + pitch * (i as f64 - (count - 1.) / 2.),
                            pitch * 0.88,
                            80.,
                            0xf8f7ee,
                        );
                    }
                }
            });
            b.kit.sign(&name, &Arc::new(map), 0.92);
        }
        b.own_sign(key);
        block(key, u, h, v - if narrow { 0.049 } else { 0.074 }, width - 0.025, height - 0.024, 0.006, 0xffffff);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Course;
    use crate::material::Surfaces;
    use crate::scene::land::Surface;
    use crate::seoul::network::{Database, departure};

    /// 석계 3번의 앞바닥에서 오르막 보도에 묻히는 계단이 나오지 않고, 옆의 보도로는 그대로 나간다.
    #[test]
    fn seokgye_three_has_no_steps_under_the_rising_pavement() {
        /// 출구 옆의 화랑로 한 토막. 두 끝의 도로면과 둘레의 땅은 셈한 값이다.
        struct Hwarangno;
        impl Surface for Hwarangno {
            fn ground(&self, _: f64, _: f64) -> f64 {
                21.8
            }
        }
        impl Land for Hwarangno {
            fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
                false
            }
            fn paving(&self, x: f64, z: f64) -> f64 {
                let (dx, dz) = (-38., 9.);
                let long = js::hypot(&[dx, dz]);
                let (x, z) = (x - 7933., z + 5489.);
                let (t, q) = ((x * dx + z * dz) / long, (z * dx - x * dz) / long);
                if (3.5..=5.24).contains(&q) { mix(23.63, 21.88, t / long) + 0.135 } else { f64::NEG_INFINITY }
            }
        }
        let e = entrances().find(|e| seokgye_three(e)).unwrap();
        assert_eq!((e.station, e.exit), ("석계", "3"));
        let floor = exit_floor(&Hwarangno, e).unwrap();
        let high = floor.apron.flat.unwrap();
        let treads = exit_treads(&Hwarangno, e);
        assert!(!treads.is_empty());
        for p in treads {
            assert!(Hwarangno.paving(p.x, p.z) - p.y < 0.03, "{p:?}");
        }
        // 둘레의 땅으로 떨어지는 칸은 모두 난간이다.
        let cells = landing_cells(&Hwarangno, e, high, floor.apron.out);
        assert!(cells.iter().any(|c| c.out[1] < 0. && c.drop > 1.));
        assert!(cells.iter().all(|c| c.drop < 1. || !c.open));
        // 난간은 보도의 바깥쪽에만 서고 차도에는 나오지 않는다. 화랑로의 가운데에서 잰 거리로 본다.
        let (s, c) = js::sin_cos(e.yaw);
        let from_road = |[u, v]: [f64; 2]| {
            let (x, z) = (e.x + c * u + s * v - 7933., e.z - s * u + c * v + 5489.);
            (z * -38. - x * 9.) / js::hypot(&[-38., 9.])
        };
        let shut: Vec<f64> = cells.iter().filter(|c| !c.open).flat_map(|c| c.ends).map(from_road).collect();
        assert!(!shut.is_empty() && shut.iter().all(|q| *q > 3.5), "{shut:?}");
        // 입구 옆의 보도는 앞바닥과 한 걸음 안의 높이로 이어진다.
        let beside = e.width / 2. + floor.apron.out[1] + 0.1;
        for d in [0.5, 1.5, 2.5] {
            assert!(js::abs(floor.paving(beside, -e.length / 2. - d).unwrap() - high - 0.05) < 0.25);
        }
    }

    /// 화계 2번처럼 앞바닥에 바로 붙은 보도가 0.3 m 앞에서 차도가 되는 곳에서는, 보도 밑으로 들어가는 계단을 놓지 않고
    /// 그대로 보도로 나간다. 보도가 없는 쪽의 계단은 남는다. 높이와 폭은 셈하기 쉽게 고른 값이다.
    #[test]
    fn a_landing_beside_a_narrow_pavement_has_no_steps_under_it() {
        struct Kerbside {
            e: &'static Entry,
        }
        impl Surface for Kerbside {
            fn ground(&self, _: f64, _: f64) -> f64 {
                19.
            }
        }
        impl Land for Kerbside {
            fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
                false
            }
            fn paving(&self, x: f64, z: f64) -> f64 {
                let (s, c) = js::sin_cos(self.e.yaw);
                let (x, z) = (x - self.e.x, z - self.e.z);
                let (u, v) = (c * x - s * z, s * x + c * z);
                if v > -1.6 && u < 2.8 { 20. - 0.08 * u } else { f64::NEG_INFINITY }
            }
        }
        let e = entrances().find(|e| e.node == "5086939515").unwrap();
        assert_eq!((e.station, e.exit), ("화계", "2"));
        let land = Kerbside { e };
        let floor = exit_floor(&land, e).unwrap();
        let high = floor.apron.flat.unwrap();
        let treads = exit_treads(&land, e);
        assert!(!treads.is_empty());
        for p in treads {
            assert!(land.paving(p.x, p.z) - p.y < 0.03, "{p:?}");
        }
        // 입구 앞의 칸에는 계단도 난간도 없고, 앞의 보도까지 한 걸음이다.
        let cells = landing_cells(&land, e, high, floor.apron.out);
        let front: Vec<&Cell> = cells.iter().filter(|c| c.out[1] < 0. && js::abs(c.at[0]) < 0.6).collect();
        assert!(!front.is_empty());
        for cell in front {
            assert!(cell.open && cell.steps(high).is_none() && cell.drop < 0.22, "{}", cell.drop);
        }
    }

    /// 석계 7번의 앞바닥에서 보도가 없는 칸은 난간이고, 낮은 땅으로 내려가는 계단도 없다. 보도로 나가는 칸은 열려 있다.
    #[test]
    fn seokgye_seven_opens_only_to_the_pavement() {
        /// 출구 앞의 오른쪽에만 보도가 있고 나머지는 `low`의 낮은 땅이다. 높이와 자리는 셈한 값이다.
        struct Hollow {
            e: &'static Entry,
            low: f64,
        }
        impl Surface for Hollow {
            fn ground(&self, _: f64, _: f64) -> f64 {
                self.low
            }
        }
        impl Land for Hollow {
            fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
                false
            }
            fn paving(&self, x: f64, z: f64) -> f64 {
                let (s, c) = js::sin_cos(self.e.yaw);
                let (x, z) = (x - self.e.x, z - self.e.z);
                let (u, v) = (c * x - s * z, s * x + c * z);
                if (0.45..2.79).contains(&u) && (-11. ..-9.2).contains(&v) { 24.15 } else { f64::NEG_INFINITY }
            }
        }
        let e = entrances().find(|e| seokgye_seven(e)).unwrap();
        assert_eq!((e.station, e.exit), ("석계", "7"));
        // 낙차가 `STEPS`보다 큰 땅과, 계단이 나오던 얕은 땅.
        for low in [22.35, 22.95] {
            let cells = landing_cells(&Hollow { e, low }, e, 24.15, [1.6, 2.4, 5.6, 2.4]);
            let ahead: Vec<&Cell> = cells.iter().filter(|c| c.out[1] < 0.).collect();
            assert!(ahead.iter().any(|c| c.open && js::abs(c.drop) < 0.01));
            assert!(cells.iter().filter(|c| c.drop > 0.22).all(|c| !c.open), "{low}");
            assert!(ahead.iter().all(|c| c.steps(24.15).is_none()), "{low}");
        }
    }
    /// 디딤판을 재는 자리는 그 단의 너비 안에 있다. 맨 아랫단의 너비로 재면 좁은 윗단에서는 허공이었다.
    #[test]
    fn the_places_on_the_steps_lie_on_their_own_treads() {
        for e in entrances() {
            let [left, right, ..] = e.apron;
            let side = js::min(js::min(left, right), 0.45);
            for steps in [1., 4., 7.] {
                let flight = mouth_steps(e, steps, -e.length / 2., 20.);
                for (i, tread) in flight.places().chunks(5).enumerate() {
                    let half = e.width / 2. + js::min(WIDER * i as f64, side);
                    assert!(tread.iter().all(|[u, ..]| js::abs(*u) <= half * 0.9 + 1e-9), "{} {} {steps} {i}", e.station, e.exit);
                }
            }
        }
    }

    #[test]
    fn suseo_four_blends_the_forecourt_only_when_one_riser_fits() {
        struct Hill {
            e: &'static Entry,
            grade: f64,
        }
        impl Surface for Hill {
            fn ground(&self, x: f64, z: f64) -> f64 {
                let (s, c) = js::sin_cos(self.e.yaw);
                let (x, z) = (x - self.e.x, z - self.e.z);
                let (u, v) = (c * x - s * z, s * x + c * z);
                20. - self.grade * (-v - self.e.length / 2.).max(0.) - 0.08 * (-u).max(0.)
            }
        }
        impl Land for Hill {
            fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
                false
            }
        }
        let e = entrances().find(|e| e.node == "3404838217").unwrap();
        assert_eq!((e.station, e.exit, exit_form(e).steps), ("수서", "4", 1.));
        let hill = Hill { e, grade: 0.18 };
        let floor = exit_floor(&hill, e).unwrap();
        let y = threshold(&hill, e).unwrap();
        assert_eq!(floor.steps, 1.);
        assert_eq!(floor.flights[0].treads.len(), 1);
        assert!((floor.flights[0].treads[0][2] - y).abs() < 1e-6);
        let brink = floor.apron.brink;
        for k in [-0.5, -0.25, 0., 0.25, 0.5] {
            let u = k * e.width;
            let rise = y - floor.top(u, brink - steps_reach(e, 1.) - 0.1);
            assert!((0.05..=2. * RISER - 0.05).contains(&rise));
            let edge = brink - floor.apron.out[2];
            assert!((floor.top(u, edge) - floor.level(u, edge)).abs() < 1e-6);
        }
        // 같은 비탈에서 다른 출구의 보정은 유지하고, 더 가파르면 수서도 단 수를 강제하지 않는다.
        let other = Entry { node: "other", ..*e };
        let unchanged = exit_floor(&hill, &other).unwrap();
        assert!(unchanged.steps > 1. && unchanged.apron.sill.is_none());
        let steep = Hill { e, grade: 0.55 };
        let fallback = exit_floor(&steep, e).unwrap();
        assert!(fallback.steps > 1. && fallback.apron.sill.is_none());
        assert_eq!(fallback.steps, exit_floor(&steep, &other).unwrap().steps);
    }

    #[test]
    fn euljiro_seven_has_two_line_numbers_clear_of_the_name() {
        let mut tagged = entrances().filter_map(|e| euljiro_seven_lines(e).map(|lines| (e, lines)));
        let (e, [(two, green, left), (five, purple, right)]) = tagged.next().unwrap();
        assert!(tagged.next().is_none());
        assert_eq!((e.node, e.station, e.exit), ("3403193491", "을지로4가", "7"));
        assert_eq!((two, five), ("2", "5"));
        assert_ne!(green, purple);
        let shape = exit_shape(e).shape;
        assert!(shape == Shape::Wedge);
        let plate = board(e, shape).unwrap();
        assert!(!plate.blue && !plate.square);
        assert_eq!(plate.size, [512., 64.]);
        let radius = 24. * plate.size[0] * plate.height / (plate.size[1] * plate.width);
        assert!(left > radius && right - left > 2. * radius);
        assert!(right + radius < 201. - 178. / 2.);
    }

    #[test]
    fn west_transfer_discs_only_on_two_confirmed_lintels() {
        assert_eq!(entrances().filter(|e| !west_transfer_lines(e).is_empty()).count(), 2);
        let pairs = [("3121497029", "합정", "1", &["2", "6"][..]), ("3404932011", "홍대입구", "9", &["2", "공항", "경의"][..])];
        for (node, station, exit, labels) in pairs {
            let e = entrances().find(|e| e.node == node).unwrap();
            assert_eq!((e.station, e.exit), (station, exit));
            let lines = west_transfer_lines(e);
            assert!(lines.iter().map(|a| a.0).eq(labels.iter().copied()));
            assert!(euljiro_seven_lines(e).is_none());
            assert!(west_transfer_lines(&Entry { node: "other", ..*e }).is_empty());
            assert!(west_transfer_lines(&Entry { station: "other", ..*e }).is_empty());
            assert!(west_transfer_lines(&Entry { exit: "8", ..*e }).is_empty());
        }
        for node in ["3404932010", "3403193491"] {
            assert!(west_transfer_lines(entrances().find(|e| e.node == node).unwrap()).is_empty());
        }
    }

    #[test]
    fn west_transfer_discs_clear_both_names_and_exit_number() {
        assert_eq!(transfer_name_slot(2), (201., 178.));
        for e in entrances().filter(|e| !west_transfer_lines(e).is_empty()) {
            let shape = exit_shape(e).shape;
            assert!(shape == Shape::Wedge);
            let plate = board(e, shape).unwrap();
            assert!(!plate.blue && !plate.square);
            assert_eq!(plate.size, [512., 64.]);
            let radius = 24. * plate.size[0] * plate.height / (plate.size[1] * plate.width);
            let lines = west_transfer_lines(e);
            assert!(lines[0].2 > radius && 24. < plate.size[1] / 2.);
            assert!(lines.windows(2).all(|w| w[0].1 != w[1].1 && w[0].2 + 2. * radius < w[1].2));
            let (center, span) = transfer_name_slot(lines.len());
            assert!(lines.last().unwrap().2 + radius < center - span / 2.);
            assert!(center + span / 2. < 375. - 140. / 2.);
            assert!(375. + 140. / 2. < 476. - 58. / 2. && 476. + 58. / 2. < plate.size[0]);
        }
    }

    #[test]
    fn sindaebang_four_colours_only_the_approach_and_keeps_guides_clear() {
        struct Flat;
        impl Surface for Flat {
            fn ground(&self, _: f64, _: f64) -> f64 {
                8.
            }
        }
        impl Land for Flat {
            fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
                false
            }
        }
        let e = entrances().find(|e| sindaebang_four(e)).unwrap();
        let front = -e.length / 2.;
        let floor = exit_floor(&Flat, e).unwrap();
        assert_eq!(sindaebang_finish(e, &floor, &|_, _| true), Some(true));
        assert_eq!(sindaebang_finish(e, &floor, &|_, _| false), Some(false));
        assert_eq!(sindaebang_finish(&Entry { exit: "1", ..*e }, &floor, &|_, _| true), None);
        let mut painted = 0;
        for piece in floor.pieces() {
            let Some(uv) = sindaebang_uv(front, true, piece.corners) else { continue };
            let plain = sindaebang_uv(front, false, piece.corners).unwrap();
            let [p, q, _, s] = floor.world(piece.corners);
            assert!((q.z - p.z) * (s.x - p.x) > (q.x - p.x) * (s.z - p.z));
            for (i, [u, _, v]) in piece.corners.into_iter().enumerate() {
                assert!(v <= front && v >= front - 4.5);
                assert!(((uv[i][0] - 0.5) * 8. - u).abs() < 1e-6);
                assert!(((uv[i][1] - 0.5) * 8. + v - front + 0.96).abs() < 1e-6);
                assert!((0.55..1.0).contains(&plain[i][1]));
            }
            painted += 1;
        }
        assert_eq!(painted, 30);
    }

    #[test]
    fn sindaebang_four_keeps_the_way_in_before_the_stairs() {
        let mut selected = entrances().filter(|e| sindaebang_four(e));
        let e = selected.next().unwrap();
        assert!(selected.next().is_none());
        assert_eq!((e.station, e.exit, e.above, e.roof), ("신대방", "4", true, "slab"));
        let steps = std::cell::RefCell::new(Vec::new());
        let block = |mat: Mat, u: f64, y: f64, v: f64, w: f64, h: f64, l: f64, _: u32| {
            let from = v + e.length / 2. - l / 2.;
            // 전환점까지 보행자 폭과 눈높이를 포함해 진입로를 비운다.
            assert!(u.abs() - w / 2. > 1. || from > 1.9 + 0.22 || y - h / 2. > 2.);
            if mat == Mat::BASE && u == 0. && w > 2.4 && y - h / 2. < 0.01 {
                steps.borrow_mut().push((from, from + l, y + h / 2.));
            }
        };
        let site = Site { point: &v3, block: &block, ground: &|_, _| 0., frame: 0, glaze: None };
        let mut rails = [false; 2];
        sindaebang_steps(e, &site, |a, z| {
            assert!(a.x * z.x > 0. && a.x.abs().min(z.x.abs()) > 1.1);
            if z.z - a.z > 4.5 && z.y - a.y > 2. {
                rails[(a.x > 0.) as usize] = true;
            }
        });
        assert_eq!(rails, [true; 2]);
        let steps = steps.into_inner();
        assert_eq!(steps.len(), 17);
        for pair in steps.windows(2) {
            assert!((pair[1].0 - pair[0].1).abs() < 1e-6);
            assert!((pair[1].2 - pair[0].2 - RISER).abs() < 1e-6);
        }
        assert!((steps.last().unwrap().1 - e.length).abs() < 1e-6);
    }

    /// The things before an exit stand there whoever builds its mouth.
    #[test]
    fn a_mouth_in_the_front_keeps_the_things_before_it() {
        struct Level;
        impl Surface for Level {
            fn ground(&self, _: f64, _: f64) -> f64 {
                5.
            }
        }
        impl Land for Level {
            fn water(&self, _: f64, _: f64) -> bool {
                false
            }
            fn on_track(&self, _: f64, _: f64, _: f64, _: f64, _: f64) -> bool {
                false
            }
            fn rail_pier_clear(&self, _: f64, _: f64, _: f64, _: bool) -> bool {
                true
            }
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let e = entrances().find(|e| e.station == "오이도" && e.exit == "2").unwrap();
        for line in ["K4", "Kd"] {
            let (plan, tracks) = departure(&db, line, 0, 1., None, None);
            let c = Arc::new(Course::new(&plan.line, 1., &tracks));
            let places = |draw: &dyn Fn(&Batch)| -> Vec<[f64; 3]> {
                let b = Batch::new(&c, &Surfaces::open(), "");
                draw(&b);
                b.finish().draws.iter().flat_map(|d| d.instances.iter().map(|i| [12, 13, 14].map(|k| i.matrix().elements[k]))).collect()
            };
            let things = places(&|b: &Batch| crate::scene::props::placing::square(b, &Level, e));
            let all = places(&|b: &Batch| subway_entrances(b, &Level, tile(e.x, e.z)));
            assert!(!things.is_empty(), "{line}");
            for p in things {
                assert!(all.iter().any(|q| (0..3).all(|k| js::abs(q[k] - p[k]) < 1e-3)), "{line}: {p:?}");
            }
        }
    }
}
