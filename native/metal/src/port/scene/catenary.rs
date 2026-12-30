//! `src/scene/catenary.ts`.
use super::props::{board_kr::banded_plate, mast_kr::Mast, placing::{blue_headed, mast_fittings, mast_plates, plate_side, warned}};
use super::yard_joins::with_joins;
use super::bridges::{cheongdam_roof_end, spans};
use super::catenary_parts::{Glaze, Lod, Site, arm, fittings, supports as parts};
use super::daebang::under_the_slab;
use super::catenary_types::{SupportType, arms_from_masts, feeder_height, feeders_together, k_line, number, pair_portals, platform_columns, single_masts, solid_columns, support_type, tube_portal};
use super::geometry::Batch;
use super::gyeongbu_masts::{drop_posts, laced_portals, seoul_portals, tall_beams};
use super::gyeongwon_yard::spur_beside;
use super::han::han_position;
use super::mapped_roads::in_trough;
use super::off_tracks::on_siding;
use super::rail_ground::rail_street;
use super::rigid_ocs::rigid_section;
use super::siding_leads;
use super::siding_map::over_mains;
use super::stations::bridge_hall::under_deck_hall;
use super::stations::gyeongin::{nokcheon_support, under_slab};
use super::stations::gyeongin_halls::{SLAB, soffit_at};
use super::stations::hoegi_house::below_hoegi;
use super::stations::mainline_islands::on_mainline_island;
use super::stations::neighbour::{Neighbour, beam_end, beam_gaps, island_middle, level_roads, mains_beside, mast_beside, neighbour_roads, road_beside};
use super::stations::road_boxes::box_support;
use super::turnout::platform_reach;
use super::way::gap_at;
use super::yongsan_flyover::walls_across;
use super::wire_changes::{APART, ASIDE, LIFT, TWIN, change_near, held_still, leaving, outward, pairs_near, tied, weighted};
use super::wide_yards::mast_between;
use super::wire_height::wire_beside;
use super::wire_spans::{between, contact_point, crossing as cut, held_from, interior, met, nearest_post, piece, point as plan, post, stagger, trunk};
use crate::course::Course;
use crate::js;
use crate::lines::{mix, smoothstep};
use crate::seoul::track_spacing::shared_route;
use crate::geom::{CylinderGeometry, Geometry, LatheGeometry, Vector3, v2};
use crate::material::{Mat, WEB_LOOK};
use std::sync::{Arc, LazyLock};

// Common span grid for the station, open line and all Han River decks.
// Approximate dimensions in metres. The contact shoe is modelled in
// train/equipment.ts with its upper face exactly at train.wire.
pub const SPAN: f64 = 30.;
pub const ORIGIN: f64 = 2.;
/// 노선의 전주 간격. 경춘선은 가평 서쪽 380 m의 운전실 영상(xd6NO3G6Lh8 1005~1056초)에서 센 칸이 50~57 m이고,
/// 경강선은 난간의 칸으로 어림한 약 50 m다(y1SC3C0GhiI 1176초). 두 노선의 나머지 구간은 같다고 추정했다.
/// 다른 노선은 재지 않았다.
pub fn span(c: &Course) -> f64 {
    if !WEB_LOOK && matches!(&*c.line.code, "Kf" | "KfG" | "Kh") { 50. } else { round_the_circle(c, SPAN) }
}
/// 한 바퀴를 도는 노선에서 `pitch`에 가장 가까우면서 한 바퀴에 짝수 번 들어가는 간격. 이음을 넘을 때 받침의
/// 자리와 편위의 방향이 바뀌지 않는다.
pub(super) fn round_the_circle(c: &Course, pitch: f64) -> f64 {
    if WEB_LOOK || !c.closed_circuit() || c.length < 24. * pitch {
        return pitch;
    }
    c.length / (2. * js::round(c.length / (2. * pitch)))
}
/// 이 노선의 가장 가까운 전주까지의 거리. 급한 곡선의 가운데 전주도 센다.
pub fn from_mast(c: &Course, d: f64) -> f64 {
    let [a, z] = between(c, d);
    js::min(d - a, z - d)
}
/// 격자 사이에 더 세운 전주인지. 제 번호가 없다.
pub fn between_masts(c: &Course, d: f64) -> bool {
    nearest_post(c, d).1 > 1.
}
/// `d`의 전주가 격자에서 갖는 자리. 옮겨 세운 전주도 제 차례의 번호를 갖는다.
pub fn numbered_at(c: &Course, d: f64) -> f64 {
    nearest_post(c, d).0 * span(c) + ORIGIN
}
/// `SPAN` 간격의 자리들. 전주를 세우는 곳은 `supports_on`을 쓴다.
pub fn supports(a: f64, z: f64, mut visit: impl FnMut(f64, f64)) {
    let mut i = js::ceil((a - ORIGIN) / SPAN);
    while i * SPAN + ORIGIN < z {
        visit(i * SPAN + ORIGIN, i);
        i += 1.;
    }
}
/// 이 노선의 간격으로 선 전주들과 경간 안에 더한 받침. 한 칸 안에서도 거리 순서다.
pub fn supports_on(c: &Course, a: f64, z: f64, mut visit: impl FnMut(f64, f64)) {
    let span = span(c);
    // 옮겨 세운 전주는 제 격자의 자리와 몇 미터 다르다.
    let mut i = js::floor((a - ORIGIN) / span) - 1.;
    while (i - 1.) * span + ORIGIN < z {
        let [left, center, right] = interior(c, i);
        for (part, at) in [Some(post(c, i)), left, center, right].into_iter().enumerate() {
            if let Some(d) = at.filter(|&d| d >= a && d < z) {
                visit(d, i + part as f64 * 0.25);
            }
        }
        i += 1.;
    }
}
const ZINC: u32 = 0xaab1ac;
const SHADE: u32 = 0x6d7776;
const BRIGHT: u32 = 0xcbd0c7;
const PORCELAIN: u32 = 0x835f42;
/// 지지점에서 조가선이 전차선보다 높은 만큼. 일반철도의 표준 가고다(전철전력설비 시설지침 112조).
const RISE: f64 = 0.96;
/// 전선의 반지름. 전차선 110 mm²는 지름 12 mm, 조가선은 10 mm쯤이다. 멀리서 끊겨 보이지 않게 셋 다 조금 굵게 그린다.
const CONTACT_R: f64 = 0.008;
const MESSENGER_R: f64 = 0.007;
const FEEDER_R: f64 = 0.011;
const DROPPER_R: f64 = 0.005;
/// 길이 `long`의 칸에서 조가선이 늘어지는 곡선 `t (1 - t)`의 계수. 1 m에 1.65 kg을 1 t으로 당긴다고 셈했다.
fn droop(long: f64) -> f64 {
    js::min(3., 0.000825 * long * long)
}
const COPPER: u32 = 0x53433a;
const MESSENGER: u32 = 0x4a504f;

type Axis<'a> = &'a dyn Fn(f64) -> f64;

// End the stagger at the same section planes used by trackSection.
// The 12 m run-in is a visual estimate. The bar itself stays centred.
struct Joins(Vec<f64>);
fn joins(c: &Course) -> Joins {
    let zones = &c.track.zones;
    let mut points: Vec<f64> =
        (1..zones.len()).filter(|&i| zones[i][1] != zones[i - 1][1]).map(|i| zones[i][0]).collect();
    if c.line.code == "Ke" {
        for s in &c.stations {
            if s.stop.code == "A10" || s.stop.code == "A11" {
                points.extend([s.d - s.half, s.d + s.half]);
            }
        }
    }
    js::sort_by(&mut points, |a, b| a - b);
    Joins(points)
}
/// 전차선과 강체가 만나는 자리들. 작은 것부터.
pub(super) fn wire_joins(c: &Course) -> &[f64] {
    &c.memo.peek(|| joins(c)).0
}
pub(super) fn run_in(c: &Course, d: f64) -> f64 {
    let points = wire_joins(c);
    let lo = points.partition_point(|p| *p < d);
    let after = points.get(lo).copied().unwrap_or(f64::INFINITY);
    let before = if lo > 0 { points[lo - 1] } else { f64::NEG_INFINITY };
    js::min_of([1., (after - d) / 12., (d - before) / 12.])
}

// The lower railway deck continues after the road swings away. Only the
// tunnel mouth is an electrical transition. Include Jayang's suspended
// fittings and interpolate the last span to the portal in both directions.
#[derive(Clone, Copy)]
struct Crossing {
    north: f64,
    bridge: f64,
    roof: f64,
    south: f64,
}
struct Crossings(Option<Crossing>);
fn find_crossing(c: &Course) -> Option<Crossing> {
    let s = c.stations.iter().find(|t| t.stop.code == "728")?;
    let spans = spans(c);
    let deck = spans.first()?;
    Some(Crossing {
        north: s.d - c.dir * s.half,
        bridge: if c.dir == 1. { deck.a } else { deck.b },
        roof: cheongdam_roof_end(c, deck.a, deck.b),
        south: if c.dir == 1. { deck.b } else { deck.a },
    })
}
fn crossing(c: &Course) -> Option<Crossing> {
    if c.line.code != "K7" {
        return None;
    }
    let found = c.memo.get(|| Crossings(find_crossing(c)));
    found.0
}

struct Attachment {
    offset: f64,
    height: f64,
    return_offset: f64,
}
// The west-side poles between Dongducheon and Yeoncheon stay on the same
// physical side in both directions. Interpolate attachment coordinates between
// adjacent supports, including the spans straddling a turnout. Never switch a
// feed from one side to the other at an arbitrary chunk or turnout boundary.
fn attachment(c: &Course, d: f64, axis: f64) -> Attachment {
    if c.track.sections.is_some() && shared_route(c, d, 0.) {
        let s = -c.dir;
        // The upper suspension inboard and a second run outside the mast.
        // 추정, 확인하지 못함.
        return Attachment {
            offset: s * 1.53,
            height: 6.88,
            return_offset: s * if c.line.code.starts_with("K1") { 3.04 } else { 2.12 },
        };
    }
    // At a track fan, split the feed gradually with the second running rail.
    let side = 2. * js::min(1., js::max(0., axis / 3.6)) - 1.;
    if let Some(deck) = crossing(c) {
        if (d - deck.north) * c.dir >= 0. && (d - deck.south) * c.dir <= SPAN {
            // Keep the two auxiliary runs inboard, clear of the outer pull-offs.
            let raised = (d - deck.roof) * c.dir > 0. && (deck.south - d) * c.dir > 0.35;
            return Attachment { offset: -side * 1.12, height: if raised { 6.85 } else { 5.82 }, return_offset: 0. };
        }
    }
    if let Some(s) = jangam_masts(c, d) {
        return Attachment { offset: s * 1.75, height: 6.9, return_offset: 0. };
    }
    // Under portals the auxiliary line is suspended inboard of the
    // registration tube, clear of the diagonal stay.
    let kind = support_type(c, d);
    let reach = match kind {
        SupportType::Airport | SupportType::Tube => 1.36,
        SupportType::Concrete | SupportType::Lattice => 1.17,
        _ => 0.51,
    };
    // 높은 빔 위의 틀에 매달린 급전선. 빔 윗면에서 0.8 m쯤이라는 것은 사진에서 어림했다(26717).
    let [tall, low] = [frames_at_platform(c, d) && tall_beams(c, d), low_frames(c, d)].map(|on| on && kind == SupportType::Low);
    let height = if tall || kind == SupportType::Crossbeam && tall_beams(c, d) {
        8.6
    } else if low {
        feeder_height(SupportType::Tube)
    } else {
        feeder_height(kind)
    };
    // 외기둥에서는 전주 쪽에, 빔 위의 틀에서는 선로 위나 두 선로의 가운데에 걸린다.
    let framed = tall || low || gabled(c, d) || height > beam_level(c, d, kind) && !own_masts(c, d, kind);
    let offset = if framed { on_the_beam(c, d, axis) } else { side * reach };
    Attachment { offset, height, return_offset: 0. }
}
/// 승강장 옆에서도 급전선이 빔 위의 틀에 걸리는 역: 세류(53648), 송탄(19089), 평택지제(20280), 평택(25519). 빔은 지붕보다 높다.
/// 선로 위의 역사 가까이에서는 `tall_beams`가 거짓이라 낮은 빔 밑에 남는다.
fn frames_at_platform(c: &Course, d: f64) -> bool {
    !WEB_LOOK && c.line.code.starts_with("K1") && matches!(&*c.nearest(d).stop.code, "P156" | "P162" | "P164" | "P165")
}
/// 승강장 옆의 낮은 빔 위에도 틀이 서는 역: 신길온천(46523), 달월(5104), 대곡(24872), 개화(39367). 높이는 역 밖의 틀과 같다고
/// 두었다(추정). 선로 위의 역사로 드는 급전선은 그 밑면(6.46 m)보다 낮아야 하므로, 역사에서 한 칸 안의 빔에서는 밑에 남긴다.
fn low_frames(c: &Course, d: f64) -> bool {
    if WEB_LOOK {
        return false;
    }
    let st = c.nearest(d);
    let far = [-1., 0., 1.].map(|k| d + k * span(c));
    match &*st.stop.code {
        // 신길온천은 수인분당선에서 K256이다. 달월은 역사가 선로 밑에 있다.
        "454" | "K256" | "K259" | "K322" => !far.iter().any(|&d| under_deck_hall(c, st, d)),
        "117" => far.iter().all(|&d| gabled(c, d)),
        // 역사는 섬의 막힌 쪽 끝 위에 있다(gaehwa.rs).
        "901" => (d - st.d) * c.dir > 0.,
        _ => false,
    }
}
/// 녹천의 승강장 옆. 전주가 없고, 두 지붕을 잇는 산 모양의 초록 보가 전선을 든다(26746, 5283).
fn gabled(c: &Course, d: f64) -> bool {
    let st = c.nearest(d);
    !WEB_LOOK && st.stop.code == "117" && c.line.code.starts_with("K1") && js::abs(d - st.d) < st.half - 1. && soffit_at(c, d).is_none()
}
/// 그 보와, 용마루에서 내린 기둥, 그 위에 선 급전선 기둥. 기둥의 치수는 5283에서 어림했다.
fn gable_support(b: &Batch, d: f64, live: &[f64]) {
    let c = &b.course;
    let level = nokcheon_support(b, d, c.nearest(d).edge);
    let middle = (live[0] + live[1]) / 2.;
    double_cantilever(b, d, live[0], live[1], level);
    let feeders = [live[0], live[1]].map(|x| overhead(c, d, x));
    if feeders[0].height < level {
        // 역사 가까이에서는 `double_cantilever`가 보 밑에 이미 매달았다.
        return;
    }
    let arm = feeders[0].height + 0.62;
    for k in [-1., 1.] {
        b.rod(Mat::BASE, b.coord(d + k * 0.22, middle, level + 0.2), b.coord(d + k * 0.05, middle, arm + 0.1), 0.035, ZINC, 0.07);
    }
    b.box_(Mat::BASE, d, middle, level + 0.55, 0.05, 0.05, 0.36, ZINC);
    b.box_(Mat::BASE, d, middle, arm, js::abs(feeders[0].feed - feeders[1].feed) + 0.16, 0.06, 0.06, ZINC);
    feeders.iter().for_each(|p| underslung_feeder(b, d, p, arm));
}
/// 두 선로의 전주가 문형이 아니라 선로마다 따로 서는 꼴인지. 선로가 셋 이상이면 이 꼴이어도 문형이다.
fn own_masts(c: &Course, d: f64, kind: SupportType) -> bool {
    use SupportType::*;
    if matches!(kind, Crossbeam | Gyeongin) || pair_portals(c, d) || seoul_portals(c, d) || !WEB_LOOK && tube_portal(c, d) {
        return false;
    }
    // 신내의 역 밖에는 선로 옆에 외기둥만 있다(45529).
    let sinnae = !WEB_LOOK && kind == Tube && c.line.code == "K6";
    k_line(&c.line.code, "1cdefhi") || kind == Concrete || kind == Lattice && single_masts(c, d) || sinnae
}
/// 두 선로의 급전선이 틀 하나에 모이는 곳에서 가운데까지의 거리. 지축(55385), 응봉(28819), 회기(25504), 가능(26459), 보산(19542),
/// 원덕(1971)의 사진에서 어림했고, 같은 노선의 나머지 역은 짐작이다. 가평(26912), 용산(26717), 도봉산(28240)에서는 선로마다 틀이 하나다.
fn feeders_meet(c: &Course, d: f64) -> Option<f64> {
    match &*c.nearest(d).stop.code {
        "319" if feeders_together(c, d) => Some(0.4),
        "K115" => Some(1.2),
        // 두 줄의 사이가 틀 너비의 절반쯤이다(응봉과 같게 두었다).
        _ if three_legs(c, d) => Some(1.2),
        "102" | "109" | "116" | "118" | "120" | "121" | "123" | "K118" => Some(0.7),
        // 두 줄의 사이는 전주 사이의 5분의 1쯤이다(46523).
        "454" | "K256" => Some(1.2),
        // 용마루의 기둥 하나에서 양쪽으로 나온다고 두었다(5283에는 한쪽만 보인다).
        "117" if gabled(c, d) => Some(0.4),
        _ if tube_portal(c, d) => Some(0.7),
        _ => None,
    }
}
/// 세류에서 천안까지 나란한 네 선로의 가운데 둘. 그 급전선은 큰 틀 하나에 모이고 바깥 선로의 것은 저마다 작은 틀에 걸린다.
/// 세류(53648), 세마(52853), 송탄(19089), 평택지제(20280)에서 보았고, 그 사이는 같다고 두었다.
fn middle_roads(c: &Course, d: f64) -> Option<[f64; 2]> {
    let code = &*c.nearest(d).stop.code;
    if WEB_LOOK || !(c.line.code.starts_with("K1") && code == "P156" || laced_portals(c, d)) {
        return None;
    }
    let mut roads = [0, 1, 2, 3].map(|i| trunk(c, d, i));
    if roads.iter().any(|x| !x.is_finite()) {
        return None;
    }
    roads.sort_by(f64::total_cmp);
    roads.windows(2).all(|p| (3.55..5.9).contains(&(p[1] - p[0]))).then_some([roads[1], roads[2]])
}
/// 세류와 송탄의 승강장 옆에서는 V자 팔이 가운데 두 선로를 들고, 바깥 선로는 안쪽에 따로 내린 기둥이 든다.
fn middle_arms(c: &Course, d: f64) -> bool {
    let st = c.nearest(d);
    matches!(&*st.stop.code, "P156" | "P162") && js::abs(d - st.d) <= st.half
}
/// 빔 위의 급전선이 제 선로에서 비켜난 거리.
fn on_the_beam(c: &Course, d: f64, axis: f64) -> f64 {
    if let Some([p, q]) = middle_roads(c, d) {
        // 큰 틀의 두 줄은 1.4 m쯤 떨어져 있다. 내린 기둥의 간격에 견줘 어림했다(52853, 20280).
        let middle = (p + q) / 2.;
        let inner = js::min(js::abs(axis - p), js::abs(axis - q)) < 0.3;
        return if inner { middle + js::sign(axis - middle) * 0.7 - axis } else { 0. };
    }
    if three_legs(c, d) {
        // 내린 기둥 하나가 드는 두 선로의 급전선이 틀 하나에 모인다.
        let mut roads: Vec<f64> = (0..4).map(|i| trunk(c, d, i)).filter(|x| x.is_finite()).collect();
        roads.sort_by(f64::total_cmp);
        roads.dedup_by(|a, b| js::abs(*a - *b) < 0.3);
        let pair = drop_pairs(&roads).into_iter().find(|p| p.iter().any(|x| js::abs(x - axis) < 0.3));
        return pair.zip(feeders_meet(c, d)).map_or(0., |([p, q], half)| {
            let middle = (p + q) / 2.;
            middle + js::sign(axis - middle) * half - axis
        });
    }
    let gap = gap_at(c, d);
    let partner = if js::abs(axis) < 0.3 { gap } else { 0. };
    let paired = (3.55..5.9).contains(&js::abs(gap)) && js::min(js::abs(axis), js::abs(axis - gap)) < 0.3;
    feeders_meet(c, d).filter(|_| paired).map_or(0., |half| js::sign(partner - axis) * (js::abs(gap) / 2. - half))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Overhead {
    /// 전선이 매달린 궤도의 중심.
    pub axis: f64,
    pub x: f64,
    pub y: f64,
    pub top: f64,
    pub feed: f64,
    pub height: f64,
    pub return_x: f64,
    pub return_y: f64,
    pub paired: bool,
}
/// 두 끝 사이에 곧게 걸린 전선들. 끝의 자리는 평면 좌표다.
struct Run {
    ends: [f64; 2],
    /// 두 끝에서의 전차선 높이.
    level: [f64; 2],
    wire: [[f64; 2]; 2],
    feed: [[f64; 2]; 2],
    back: [[f64; 2]; 2],
    height: [f64; 2],
    paired: bool,
    /// 늘어짐은 경간의 제곱을 따른다. 온 칸이면 1.
    slack: f64,
    /// 본선의 조가선에 닿는 끝에서 그 늘어짐만큼 내려오는 높이.
    low: [f64; 2],
}
impl Run {
    /// `d`가 든 것.
    fn around(c: &Course, d: f64, axis: Axis) -> Self {
        let ends = piece(c, d, axis, &c.memo.peek(|| joins(c)).0);
        let held = between(c, d);
        let axes = ends.map(axis);
        let ties = [0, 1].map(|i| attachment(c, ends[i], axes[i]));
        let level = [0, 1].map(|i| wire_beside(c, ends[i], axes[i]));
        let wire = [0, 1].map(|i| {
            let (at, x) = (ends[i], axes[i]);
            // 강체와 만나거나 선로가 끊긴 자리에서는 가운데로 온다.
            let mut off = if at == held[i] { stagger(c, at, x) * run_in(c, at) } else { 0. };
            // 전선이 바뀌는 전주에서 앞 칸의 끝은 먼저 가닥, 뒤 칸의 처음은 다음 가닥이다.
            if let Some(side) = change_near(c, at, 0.).and_then(|m| outward(c, m, x)) {
                off += side * if i == 1 { APART } else { -APART };
            }
            contact_point(c, at, x, level[i], off)
        });
        let [a, z] = [0, 1].map(|i| js::or(ties[i].return_offset, ties[1 - i].return_offset));
        // 가지의 전선은 본선에 올라타는 자리에서 그 본선의 전선에 닿는다. 받침 사이의 어디라도 끝이 뜨지 않는다.
        let touched = [0, 1].map(|i| {
            let (at, inside) = (ends[i], if i == 0 { ends[0] + 1e-4 } else { ends[1] - 1e-4 });
            if at == held[i] || !axes[i].is_finite() {
                return None;
            }
            let main = met(c, at, axis)?;
            let on = |d: f64| trunk(c, d, main);
            let run = Self::around(c, inside, &on);
            Some(run.at(c, at, on(at)))
        });
        let wire = [0, 1].map(|i| touched[i].map_or(wire[i], |p| plan(c, ends[i], p.x)));
        let feed = [0, 1].map(|i| plan(c, ends[i], touched[i].map_or(axes[i] + ties[i].offset, |p| p.feed)));
        let height = [0, 1].map(|i| touched[i].map_or(ties[i].height, |p| p.height));
        let low = touched.map(|p| p.map_or(0., |p| p.y + RISE - p.top));
        Self {
            ends,
            level,
            wire,
            feed,
            back: [plan(c, ends[0], axes[0] + a), plan(c, ends[1], axes[1] + z)],
            height,
            paired: ties.iter().all(|t| js::truthy(t.return_offset)),
            // 아치를 건너는 넓은 칸은 조가선을 더 세게 당긴 것으로 보고 전차선 위에 남긴다. 한도는 추정이다.
            slack: js::min(1.8, js::pow((ends[1] - ends[0]) / span(c), 2.)),
            low,
        }
    }
    fn at(&self, c: &Course, d: f64, axis: f64) -> Overhead {
        let [a, z] = self.ends;
        let long = z - a > 0.01;
        let t = if long { (d - a) / (z - a) } else { 0. };
        let side = |line: [[f64; 2]; 2]| cut(c, d, line);
        // 높이가 바뀌는 칸에서도 전선은 받침 사이를 곧게 지난다.
        let h = mix(self.level[0], self.level[1], t);
        let roll = c.frame(d).roll * c.layout_sign(d);
        // 집전판은 차체와 함께 기운다. 전선은 드로퍼가 그 면의 높이에 맞춰 든다.
        let x = if long { side(self.wire) } else { axis - h * js::sin(roll) };
        let off = (x - axis + h * js::sin(roll)) / js::cos(roll);
        let y = h * js::cos(roll) + off * js::sin(roll);
        // Only the messenger and the feeder sag. The tensioned running
        // wire stays on the pantograph, even on a canted curve.
        let sag = t * (1. - t) * self.slack;
        // Duck the two upper conductors below the south portal lintel.
        let dip = match crossing(c) {
            Some(deck) if js::abs(deck.south - d) < 12. => 1. - run_in(c, d),
            _ => 0.,
        };
        Overhead {
            axis,
            x,
            y,
            top: y + RISE - droop(z - a) * t * (1. - t) - 0.41 * dip - mix(self.low[0], self.low[1], t),
            feed: if long { side(self.feed) } else { axis },
            height: mix(self.height[0], self.height[1], t) - 1.14 * sag - 0.51 * dip,
            return_x: if long { side(self.back) } else { axis },
            return_y: 6.25 - 0.87 * sag,
            paired: self.paired,
        }
    }
}
/// 궤도와 나란한 `axis`의 위에 걸린 전선들.
pub fn overhead(c: &Course, d: f64, axis: f64) -> Overhead {
    Run::around(c, d, &|_| axis).at(c, d, axis)
}
/// 제 꼴로 전선을 그리는 구내에서, 받침 사이를 곧게 지나는 전선이 `d`에서 놓이는 옆 거리.
pub fn strung(c: &Course, d: f64, axis: Axis) -> f64 {
    let own = axis(d);
    let x = if own.is_finite() { Run::around(c, d, axis).at(c, d, own).x } else { own };
    if js::abs(x - own) < 1. { x } else { own }
}
/// 나란하지 않은 선로의 위에 걸린 전선들.
#[cfg(test)]
pub(super) fn overhead_along(c: &Course, d: f64, axis: Axis) -> Overhead {
    Run::around(c, d, axis).at(c, d, axis(d))
}
/// 전선이 바뀌는 곳에서 이제 막 들려 나가거나 아직 내려오지 않은 다른 가닥. 가운데 전주에서 한 칸 안에만 있다.
/// 가운데 전주에서는 먼저 가닥을 준다.
pub(super) fn second(c: &Course, d: f64, axis: Axis) -> Option<Overhead> {
    let (m, way, mouth) = leaving(c, d)?;
    let side = outward(c, m, axis(m))?;
    let far = m + way * span(c);
    let inside = |at: f64, k: f64| Run::around(c, at + k * way * 1e-6, axis).at(c, at, axis(at));
    // 가운데에서는 이 칸을 지나온 쪽이 아니라 건너편에서 온 가닥이 이어진다.
    let (near, end) = (inside(m, -1.), inside(far, -1.));
    let start = near.x + if mouth { side * TWIN } else { 0. };
    let ends = [plan(c, m, start), plan(c, far, end.x + side * ASIDE)];
    let own = Run::around(c, js::max(js::min(m, far), js::min(js::max(m, far) - 1e-6, d)), axis).at(c, d, axis(d));
    let t = js::max(0., js::min(1., (d - m) / (far - m)));
    let sag = droop(js::abs(far - m)) * t * (1. - t);
    let y = own.y + LIFT * t;
    // 조가선은 덜 든다. 브래킷의 위 관에 닿지 않게.
    Some(Overhead { x: cut(c, d, ends), y, top: y + RISE - 0.12 * t - sag, paired: false, ..own })
}
/// 받침이 전선을 당기는 쪽. 곡선에서는 바깥쪽이고, 곧은 길에서는 편위를 둔 쪽이다.
fn pulled(c: &Course, d: f64, p: &Overhead) -> f64 {
    let axis = |_: f64| p.axis;
    let [before, after] = [d - 0.01, d + 0.01].map(|d| Run::around(c, d, &axis).wire);
    held_from(c, d, p.x, before[0], after[1])
}

/// Room for the deck of a road above: from its rails down to the wires.
const DECK: f64 = 1.4;
/// The height over the road at `axis`, `level` above the player's, that a flyover leaves for wires,
/// and how much of it counts on the way in and out. South and north of Hanyang Univ. at Ansan
/// Line 4 passes about 7 m above the Bundang roads at a flat angle.
fn deck_over(c: &Course, d: f64, axis: f64, level: f64) -> Option<[f64; 2]> {
    if !c.line.shared {
        return None;
    }
    let own = [[0., 0.], [gap_at(c, d), c.beside(d)]];
    let others = neighbour_roads(c, d - 0.1, d + 0.1);
    let roads = own.into_iter().chain(others.iter().map(|r| [r.axis(c, d), r.rise(c, d)]));
    let above = roads.map(|[x, up]| [js::abs(x - axis), up - level]).filter(|[x, up]| *x < 14. && (6. ..8.8).contains(up));
    let [x, up] = above.reduce(|p, q| if q[0] < p[0] { q } else { p })?;
    Some([up - DECK, 1. - smoothstep(4.8, 14., x)])
}

/// 본선들을 넘는 기지 인입선의 상판이 바로 위에 있는 선로는 상판에서 매달고, 나머지 선로는 상판을 비켜 설 자리가 있을 때만
/// 외기둥을 세운다. 넘지 않으면 거짓이다. 매다는 꼴은 추정이다.
fn under_leads(b: &Batch, d: f64, live: &[f64], [left, right]: [f64; 2], kind: SupportType) -> bool {
    let decked = |x: f64, room: f64| {
        let p = b.coord(d, x, 0.);
        !WEB_LOOK && over_mains(p.x, p.z, room).is_some()
    };
    let count = js::ceil((right - left) / 1.5) as i32;
    if !(0..=count).any(|i| decked(mix(left, right, f64::from(i) / f64::from(count)), 2.9)) {
        return false;
    }
    for &x in live {
        if decked(x, 2.4) {
            under_slab(b, d, &[x], siding_leads::RISE - DECK + 0.05);
            continue;
        }
        let free = |post: &f64| {
            !decked(*post, 2.9) && live.iter().all(|r| js::abs(r - post) > 2.2) && road_beside(&b.course, d, *post).is_none()
        };
        let sides = if x < (left + right) / 2. { [-1., 1.] } else { [1., -1.] };
        if let Some(post) = sides.map(|s| x + s * 2.41).iter().copied().find(free) {
            bracket(b, d, x, post, kind, false);
        }
    }
    true
}

// Break at every dropper, even when streaming splits a span over multiple
// batches. Never approximate the endpoints using a section's midpoint.
pub fn aerial(b: &Batch, a: f64, z: f64, axis: Axis) {
    aerial_down(b, a, z, axis, [None; 2]);
}
/// 측선의 접촉선과 조가선이 레일에서 떨어진 높이. seoul_land.rs의 `sidetrack`이 거는 자리다.
pub const SIDING_WIRES: [f64; 2] = [5.19 - 0.593, 5.98 - 0.593];
/// `aerial`과 같고, `meets`에서 측선의 전선에 닿도록 그 앞의 받침부터 곧게 내려온다.
pub fn aerial_down(b: &Batch, a: f64, z: f64, axis: Axis, meets: [Option<f64>; 2]) {
    struct Point {
        p: Overhead,
        shoe: Vector3,
        high: Vector3,
        upper: Vector3,
    }
    let c = b.course.clone();
    // 약 5 m이고, 한 칸을 나누어떨어뜨린다.
    let step = span(&b.course) / js::round(span(&b.course) / 5.);
    let point = |b: &Batch, run: &Run, d: f64| {
        // 선로가 끊긴 자리에서는 안쪽의 값을 쓴다.
        let own = axis(js::max(run.ends[0], js::min(run.ends[1], d)));
        let mut p = run.at(&c, d, own);
        for (i, end) in meets.into_iter().enumerate() {
            let [from, to] = run.ends;
            if to - from > 0.01 && end.is_some_and(|end| js::abs(end - run.ends[i]) < 0.01) {
                let w = js::max(0., js::min(1., if i == 0 { (to - d) / (to - from) } else { (d - from) / (to - from) }));
                let [wire, upper] = SIDING_WIRES;
                (p.y, p.top) = (mix(p.y, js::min(p.y, wire - 0.013), w), mix(p.top, js::min(p.top, upper), w));
            }
        }
        let level = b.coord(d, own, 0.).y - c.frame(d).y;
        if let Some([low, w]) = deck_over(&c, d, own, level) {
            // Under a low deck the messenger and the feeder come down close above the running wire.
            let under = |y: f64, room: f64| mix(y, js::min(y, js::max(p.y + room, low - 0.28 + room)), w);
            (p.top, p.height) = (under(p.top, 0.2), under(p.height, 0.28));
        }
        let rail = b.coord(d, axis(d), 0.);
        // 강매의 고양기지 인입선 밑에서도 그 상판을 비킨다.
        if let Some(q) = over_mains(rail.x, rail.z, 14.).filter(|_| !WEB_LOOK) {
            let (low, w) = (siding_leads::RISE - DECK, 1. - smoothstep(4.8, 14., q));
            let under = |y: f64, room: f64| mix(y, js::min(y, js::max(p.y + room, low - 0.28 + room)), w);
            (p.top, p.height) = (under(p.top, 0.2), under(p.height, 0.28));
        }
        // 대방의 지하도에서는 두 선 모두 천장 판 밑으로 지난다.
        if let Some([low, w]) = under_the_slab(&c, rail.x, rail.z).map(|[y, w]| [y - rail.y, w]).filter(|r| (5. ..8.).contains(&r[0])) {
            let under = |y: f64, below: f64| mix(y, js::min(y, js::max(p.y + 0.28 - below, low - 0.1 - below)), w);
            (p.top, p.height) = (under(p.top, 0.08), under(p.height, 0.));
        }
        Point {
            p,
            shoe: b.coord(d, p.x, p.y + 0.013),
            high: b.coord(d, p.x, p.top),
            upper: b.coord(d, p.feed, p.height),
        }
    };
    // Running and messenger wire clips are distinct from the vertical drop
    // wire. Make the clips once even if a stream boundary hits a dropper.
    let drop = |b: &Batch, q: &Point, d: f64| {
        if arm::dropper(&site(b, d), q.p.x, q.p.y, q.p.top) {
            return;
        }
        b.rod(Mat::BASE, q.shoe, q.high, DROPPER_R, SHADE, 2. * DROPPER_R);
        let end = b.coord(d, q.p.x, q.p.top - 0.082);
        b.rod(Mat::BASE, q.high, end, 0.025, 0x8a7457, 0.055);
        let end = b.coord(d, q.p.x, q.p.y + 0.072);
        b.rod(Mat::BASE, q.shoe, end, 0.022, 0x916842, 0.045);
    };
    // 받침에서 받침까지 한 토막씩. 묶음의 끝에서 잘려도 같은 직선 위에 있다.
    let mut from = a;
    while from < z - 1e-6 {
        let inside = js::min((from + z) / 2., from + 1e-3);
        let run = Run::around(&c, inside, axis);
        let to = js::max(js::min(z, run.ends[1]), inside);
        if !axis(inside).is_finite() {
            from = to;
            continue;
        }
        let hangs = |d: f64| d - run.ends[0] > 0.3 && run.ends[1] - d > 0.3;
        let (mut p, mut previous) = (point(b, &run, from), from);
        let mut i = js::ceil((from - ORIGIN) / step);
        if i * step + ORIGIN == from {
            if hangs(from) {
                drop(b, &p, from);
            }
            i += 1.;
        }
        while previous < to {
            let d = js::min(to, ORIGIN + step * i);
            let q = point(b, &run, d);
            b.rod(Mat::BASE, p.shoe, q.shoe, CONTACT_R, COPPER, 2. * CONTACT_R);
            b.rod(Mat::BASE, p.high, q.high, MESSENGER_R, MESSENGER, 2. * MESSENGER_R);
            if twin_feeder(&c, (previous + d) / 2.) {
                let strand = |at: f64, q: &Point, x: f64| b.coord(at, q.p.feed + x, q.p.height);
                let [l, r] = [-0.05, 0.05].map(|x| [strand(previous, &p, x), strand(d, &q, x)]);
                for [start, end] in [l, r] {
                    b.rod(Mat::BASE, start, end, FEEDER_R, 0x474740, 2. * FEEDER_R);
                }
                // 두 가닥을 묶는 물림쇠. 간격은 어림이다.
                for t in [0.25, 0.75] {
                    let on = |[start, end]: [Vector3; 2]| Vector3 { x: mix(start.x, end.x, t), y: mix(start.y, end.y, t), z: mix(start.z, end.z, t) };
                    b.rod(Mat::BASE, on(l), on(r), 0.022, SHADE, 0.044);
                }
            } else {
                b.rod(Mat::BASE, p.upper, q.upper, FEEDER_R, 0x474740, 2. * FEEDER_R);
            }
            // The second, lower wire ends on the last single-line pole.
            if p.p.paired {
                let start = b.coord(previous, p.p.return_x, p.p.return_y);
                let end = b.coord(d, q.p.return_x, q.p.return_y);
                b.rod(Mat::BASE, start, end, FEEDER_R, 0x5b5752, 2. * FEEDER_R);
            }
            if d < to && hangs(d) {
                drop(b, &q, d);
            }
            (p, previous) = (q, d);
            i += 1.;
        }
        // The flexible side owns the termination. Carry the messenger and
        // the feeder to a common lug above the incoming rigid conductor.
        for d in [from, to] {
            if (d == a || d == z) && run_in(&c, d) == 0. {
                let q = point(b, &run, d);
                let lug = b.coord(d, q.p.x, q.p.y + 0.135);
                b.rod(Mat::BASE, q.high, lug, 0.019, SHADE, 0.038);
                b.rod(Mat::BASE, q.upper, q.high, 0.019, COPPER, 0.038);
                b.box_(Mat::BASE, d, q.p.x, q.p.y + 0.079, 0.09, 0.15, 0.28, 0x987456);
            }
        }
        from = to;
    }
    change_wires(b, a, z, axis);
}
/// 선로가 끝나는 `d`에서 전선들을 그 너머의 전주에 묶는다. 전주의 자리와 꼴은 추정이다.
pub fn dead_end(b: &Batch, d: f64, dir: f64) {
    let c = b.course.clone();
    if !js::truthy(c.line.train.wire) {
        return;
    }
    let p = overhead(&c, d - dir * 0.01, 0.);
    let (post, foot, head) = (d + dir * 4.5, -0.6, p.top + 0.3);
    b.place(&SHAPES.steel_pole, Mat::BASE, post, 0., (head + foot) / 2., 0.32, head - foot, 0.32, 0xb6bdbe);
    for (x, y, hold, r, color) in [(p.x, p.y + 0.013, p.y, CONTACT_R, COPPER), (p.x, p.top, p.top, MESSENGER_R, MESSENGER), (p.feed, p.height, head - 0.1, FEEDER_R, 0x474740)] {
        let at = |t: f64| b.coord(mix(d, post - dir * 0.16, t), mix(x, 0., t), mix(y, hold, t));
        b.rod(Mat::BASE, at(0.), at(1.), r, color, r * 2.);
        // 전주 앞의 애자.
        b.rod(Mat::BASE, at(0.8), at(0.9), 0.05, 0x614632, 0.1);
    }
}
/// 나란히 가는 칸의 다른 가닥, 두 가닥을 잇는 전선, 흐름방지의 비스듬한 줄.
fn change_wires(b: &Batch, a: f64, z: f64, axis: Axis) {
    let c = b.course.clone();
    let s = span(&c);
    let at = |d: f64, p: &Overhead| (b.coord(d, p.x, p.y + 0.013), b.coord(d, p.x, p.top));
    let mut cells = vec![];
    if let Some(m) = change_near(&c, (a + z) / 2., (z - a) / 2. / s + 1.) {
        cells.extend([(m - s, m, m), (m, m + s, m)]);
    }
    for [m, j] in pairs_near(&c, a, z) {
        cells.push(if m > j { (m, m + s, m) } else { (m - s, m, m) });
        // 강체까지 나란히 가는 둘째 줄. 만나는 자리에서 한 줄이 된다.
        let Some(side) = outward(&c, m, axis(m)) else { continue };
        let (lo, hi) = (js::max(a, js::min(m, j)), js::min(z, js::max(m, j)));
        let read = |d: f64| {
            let inside = js::max(lo + 1e-6, js::min(hi - 1e-6, d));
            let p = Run::around(&c, inside, axis).at(&c, d, axis(inside));
            at(d, &Overhead { x: p.x + side * TWIN * js::min(1., js::abs(d - j) / 6.), ..p })
        };
        let mut d = lo;
        while d < hi - 1e-6 {
            let next = js::min(js::min(hi, between(&c, d + 1e-6)[1]), d + 5.);
            let (p, q) = (read(d), read(next));
            b.rod(Mat::BASE, p.0, q.0, CONTACT_R, COPPER, 2. * CONTACT_R);
            b.rod(Mat::BASE, p.1, q.1, MESSENGER_R, MESSENGER, 2. * MESSENGER_R);
            if next < hi {
                b.rod(Mat::BASE, q.0, q.1, DROPPER_R, SHADE, 2. * DROPPER_R);
            }
            d = next;
        }
    }
    for (lo, hi, middle) in cells {
        let (from, to) = (js::max(a, lo), js::min(z, hi));
        // 경계의 값은 안쪽에서 잰다.
        let read = |d: f64| second(&c, js::max(lo + 1e-5, js::min(hi - 1e-5, d)), axis);
        let mut d = from;
        while d < to - 1e-6 {
            let next = js::min(to, lo + 5. * (js::floor((d - lo) / 5. + 1e-6) + 1.));
            if let (Some(p), Some(q)) = (read(d), read(next)) {
                let ((shoe, high), (shoe_to, high_to)) = (at(d, &p), at(next, &q));
                b.rod(Mat::BASE, shoe, shoe_to, CONTACT_R, COPPER, 2. * CONTACT_R);
                b.rod(Mat::BASE, high, high_to, MESSENGER_R, MESSENGER, 2. * MESSENGER_R);
                if next < to && next < hi - 0.3 {
                    b.rod(Mat::BASE, shoe_to, high_to, DROPPER_R, SHADE, 2. * DROPPER_R);
                }
            }
            d = next;
        }
        // 두 가닥에 전기가 함께 흐르게 하는 늘어진 전선. 자리는 추정.
        let jump = if hi == middle { lo + 2.5 } else { hi - 2.5 };
        if jump >= a && jump < z {
            if let Some(q) = read(jump) {
                let p = Run::around(&c, jump, axis).at(&c, jump, axis(jump));
                let ((shoe, high), (shoe_to, high_to)) = (at(jump, &p), at(jump, &q));
                let sagging = b.coord(jump, (p.x + q.x) / 2., js::min(p.top, q.top) - 0.22);
                for [u, v] in [[high, sagging], [sagging, high_to], [high, shoe], [high_to, shoe_to]] {
                    b.rod(Mat::BASE, u, v, 0.012, COPPER, 0.024);
                }
            }
        }
    }
    let list = held_still(&c);
    for &d in &list[list.partition_point(|d| *d < a)..] {
        if d >= z {
            break;
        }
        if outward(&c, d, axis(d)).is_none() {
            continue;
        }
        // 받침의 조가선에서 앞뒤의 전차선으로 내린 줄. 길이는 추정.
        let read = |e: f64, k: f64| at(e, &Run::around(&c, e + k, axis).at(&c, e, axis(e)));
        let high = read(d, 1e-6).1;
        for k in [-1., 1.] {
            b.rod(Mat::BASE, high, read(d + k * 4.2, 0.).0, 0.009, MESSENGER, 0.018);
        }
    }
}
/// 들려 나온 가닥이 전주에 묶이는 마지막 칸. 나머지 두 칸은 `aerial`이 그린다.
/// 장력장치의 크기와 높이, 당김줄의 자리는 추정이다.
fn anchored(b: &Batch, d: f64, live: &[f64], posts: [f64; 2], beam: Option<f64>) {
    let c = b.course.clone();
    let s = span(&c);
    let Some(m) = tied(&c, d) else { return };
    let way = js::sign(d - m);
    for &x in live {
        let Some(side) = outward(&c, d, x) else { continue };
        let near = d - way * s;
        let gap = |e: f64| if js::abs(x) < 0.05 { 0. } else { gap_at(&c, e) };
        let Some(p) = second(&c, near - way * 1e-6, &gap) else { continue };
        // 가까운 바깥 전주에, 사이에 다른 선로가 있으면 빔에 묶는다.
        let post = posts.into_iter().find(|q| (q - x) * side > 1.5 && (q - x) * side < 4.6);
        let (end, level) = match (post, beam) {
            (Some(q), _) => (q, p.y + 0.62),
            (None, Some(level)) => (x + side * 1.35, level - 0.1),
            (None, None) => continue,
        };
        // 묶이는 줄을 따라 끝에서 잰 자리.
        let along = |back: f64| b.coord(d - way * back, end + (p.x - end) * back / s, level + (p.y + 0.5 - level) * back / s);
        let yoke = along(3.4);
        b.rod(Mat::BASE, b.coord(near, p.x, p.y + 0.013), yoke, CONTACT_R, COPPER, 2. * CONTACT_R);
        b.rod(Mat::BASE, b.coord(near, p.x, p.top), yoke, MESSENGER_R, MESSENGER, 2. * MESSENGER_R);
        let fixed = post.is_none();
        // 전주와 멍에 사이의 장치. 추의 장수는 2 t을 4:1로 당긴다고 셈한 값이다.
        let kind = if fixed || !weighted(&c, d) { fittings::Tension::Spring } else { fittings::Tension::Wheel { plates: 17 } };
        let hook = [d - way * 3.4, end + (p.x - end) * 3.4 / s, level + (p.y + 0.5 - level) * 3.4 / s];
        if !fittings::tensioner(&site(b, d), end, level, hook, kind) {
            b.rod(Mat::BASE, yoke, along(3.1), 0.05, SHADE, 0.1);
            b.rod(Mat::BASE, along(3.1), along(2.5), 0.052, 0x5a4a40, 0.104);
            for i in 0..5 {
                let at = 2.56 + f64::from(i) * 0.12;
                b.rod(Mat::BASE, along(at), along(at + 0.03), 0.085, 0x5a4a40, 0.17);
            }
            if fixed || !weighted(&c, d) {
                // 원통 속의 스프링이 당긴다.
                b.rod(Mat::BASE, along(2.5), along(1.9), 0.014, SHADE, 0.028);
                b.rod(Mat::STEEL, along(1.9), along(0.5), 0.1, 0x55595a, 0.2);
                b.rod(Mat::BASE, along(0.5), along(0.), 0.024, SHADE, 0.048);
            } else {
                let hub = 0.58;
                let wheel = b.coord(d - way * hub, end, level);
                b.rod(Mat::BASE, along(2.5), along(hub + 0.02), 0.012, SHADE, 0.024);
                // 전주 옆의 살 있는 바퀴와 그 받침.
                wheel_at(b, d - way * hub, end, level, 0.33);
                b.rod(Mat::BASE, wheel, b.coord(d, end, level + 0.06), 0.03, ZINC, 0.06);
                b.rod(Mat::BASE, wheel, b.coord(d, end, level - 0.5), 0.022, ZINC, 0.044);
                let hang = d - way * (hub - 0.18);
                // 400×500×19 mm의 쇠판을 겹친 추가 안내봉을 따라 오르내린다. 판의 크기와 위아래의 여유는 저자를 모르는
                // 자료 하나뿐이고, 2 t을 4:1로 당기는 17장은 셈한 값이다.
                b.rod(Mat::BASE, b.coord(hang, end, level), b.coord(hang, end, 3.85), 0.009, SHADE, 0.018);
                for i in 0..17 {
                    b.box_(Mat::STEEL, hang, end, 3.5 + f64::from(i) * 0.0205, 0.5, 0.019, 0.4, if i % 2 == 0 { 0x6f716e } else { 0x5f615f });
                }
                for q in [-0.2, 0.2] {
                    b.rod(Mat::BASE, b.coord(hang, end + q, 0.62), b.coord(hang, end + q, 5.45), 0.014, ZINC, 0.028);
                }
                for y in [0.66, 5.42] {
                    b.box_(Mat::BASE, d - way * (hub - 0.18) / 2., end, y, 0.46, 0.05, hub, SHADE);
                }
            }
            b.box_(Mat::BASE, d, end, level, 0.42, 0.13, 0.42, SHADE);
        }
        // 뒤에서 당기는 줄. 땅이 곁에 있을 때만 내린다.
        let ground = c.surface_level(d) - c.frame(d).y;
        if !fixed && ground > -1.6 && ground < 1. {
            let foot = d + way * 4.6;
            let base = js::min(ground, -0.3);
            b.rod(Mat::BASE, b.coord(d, end, level), b.coord(foot, end, base), 0.012, ZINC, 0.024);
            b.box_(Mat::CEMENT, foot, end, base - 0.12, 0.5, 0.5, 0.5, 0xa4a098);
        }
    }
}
/// 선로를 따라 선 바퀴. 테와 살 여섯.
fn wheel_at(b: &Batch, d: f64, x: f64, y: f64, r: f64) {
    let rim = |i: i32, r: f64| {
        let angle = js::PI * f64::from(i) / 8.;
        b.coord(d + r * js::cos(angle), x, y + r * js::sin(angle))
    };
    for i in 0..16 {
        b.rod(Mat::STEEL, rim(i, r), rim(i + 1, r), 0.03, 0x8d9493, 0.06);
    }
    for i in 0..3 {
        b.rod(Mat::STEEL, rim(i * 16 / 3, r), rim(i * 16 / 3 + 8, r), 0.018, 0x8d9493, 0.036);
    }
    b.rod(Mat::STEEL, b.coord(d, x - 0.09, y), b.coord(d, x + 0.09, y), 0.06, SHADE, 0.12);
}

struct Shapes {
    ribs: Arc<Geometry>,
    concrete_pole: Arc<Geometry>,
    steel_pole: Arc<Geometry>,
    discs: Arc<Geometry>,
    rod_insulator: Arc<Geometry>,
    disc_string: Arc<Geometry>,
}
static SHAPES: LazyLock<Shapes> = LazyLock::new(|| {
    let share = |g: Geometry| Arc::new(g.bound());
    // One instanced mesh per ribbed porcelain or composite insulator, with its
    // local Y axis running along the tie, including the sloping compression stay.
    let mut ribs = vec![];
    for i in 0..6 {
        let y = (i as f64 - 3.) / 6.;
        ribs.extend([v2(0.041, y), v2(0.092, y + 0.047)]);
    }
    ribs.push(v2(0.041, 0.5));
    // Cheongdam south approach, IMG_2379 and IMG_2424, https://lus-ty.com/67/.
    // Laced posts continue under the highway. Short white disc pairs, Y hangers,
    // bent pull-offs and lights on the mast faces are visible in the photographs.
    // Frame spacing, bracket bends and clearances are visual estimates.
    let discs = [
        (-0.13, 0.028), (-0.09, 0.033), (-0.078, 0.098), (-0.062, 0.098), (-0.047, 0.034),
        (0.047, 0.034), (0.062, 0.098), (0.078, 0.098), (0.09, 0.033), (0.13, 0.028),
    ];
    // 가동 브래킷의 장간애자. 정왕(55816)에서 갓이 열둘에서 열셋이고, 갓의 지름은 관의 세 배쯤이다.
    let mut sheds = vec![v2(0.04, -0.5), v2(0.04, -0.44)];
    for i in 0..12 {
        let y = -0.42 + f64::from(i) * 0.07;
        sheds.extend([v2(0.032, y), v2(0.078, y + 0.03), v2(0.036, y + 0.045)]);
    }
    sheds.extend([v2(0.04, 0.44), v2(0.04, 0.5)]);
    // 급전선의 현수애자. 지름 250 mm 넷을 146 mm마다 잇는다(시설지침 111조, 정왕 55816과 수원 26378). 길이 1로 그린다.
    let mut string = vec![];
    for i in 0..4 {
        let y = -0.5 + f64::from(i) * 0.25;
        string.extend([v2(0.02, y), v2(0.127, y + 0.05), v2(0.115, y + 0.09), v2(0.045, y + 0.13), v2(0.045, y + 0.2)]);
    }
    string.push(v2(0.02, 0.5));
    Shapes {
        rod_insulator: share(LatheGeometry(&sheds, &[7.])),
        disc_string: share(LatheGeometry(&string, &[9.])),
        ribs: share(LatheGeometry(&ribs, &[5.])),
        concrete_pole: share(CylinderGeometry(&[0.355, 0.5, 1., 12.])),
        steel_pole: share(CylinderGeometry(&[0.47, 0.5, 1., 12.])),
        discs: share(LatheGeometry(&discs.map(|(y, r)| v2(r, y)), &[9.])),
    }
});
fn insulator(b: &Batch, d: f64, x: f64, y: f64, length: f64, angle: f64, tint: u32) {
    b.place_r(&SHAPES.ribs, Mat::BASE, d, x, y, 1., length, 1., tint, 0., 0., angle);
}
fn rod_insulator(b: &Batch, d: f64, x: f64, y: f64, length: f64, angle: f64, tint: u32) {
    b.place_r(&SHAPES.rod_insulator, Mat::BASE, d, x, y, 1., length, 1., tint, 0., 0., angle);
}
/// 현수애자 넷을 이은 줄. 자리가 모자라면 갓도 함께 줄어든다.
fn disc_string(b: &Batch, d: f64, x: f64, y: f64, length: f64) {
    let k = js::max(0.4, js::min(1., length / 0.584));
    b.place(&SHAPES.disc_string, Mat::BASE, d, x, y, k, length, k, 0x5a5450);
}
fn disc_pair(b: &Batch, d: f64, x: f64, y: f64) {
    b.place_r(&SHAPES.discs, Mat::BASE, d, x, y, 1., 1., 1., 0xe3e2d6, 0., 0., js::PI / 2.);
}
#[allow(clippy::too_many_arguments)]
fn tube(b: &Batch, d: f64, x: f64, y: f64, v: f64, h: f64, r: f64, color: u32) {
    let (start, end) = (b.coord(d, x, y), b.coord(d, v, h));
    b.rod(Mat::BASE, start, end, r, color, 2. * r);
}
/// 장간애자의 빛깔. 정왕(55816, 2026년), 신도림(24837), 수원(26378)은 짙은 회색, 공항철도 계양(27361)은 붉은 갈색이고
/// 용산의 승강장(2025년)은 밝다. 직류 구간은 예전 빛깔을 남겼다.
fn glaze(c: &Course, d: f64) -> u32 {
    let line = &*c.line.code;
    if line == "Ke" {
        0x6b4a3c
    } else if line.starts_with("K1") && c.nearest(d).stop.code == "135" {
        0xdedfd4
    } else if !low_voltage(c, d) {
        0x4f4b4a
    } else if line.starts_with("K2") {
        // 강변(27345)과 신대방(27397)은 상아색이다.
        0xd9d0b8
    } else if line == "K3" && &*c.nearest(d).stop.code != "319" {
        // 옥수(28045)는 밝은 회색이고 지축역 둘레(55385)는 붉은 갈색이다.
        0xb7b8b2
    } else {
        PORCELAIN
    }
}
/// 위의 빛깔을 가진 장간애자의 꼴.
fn rod_kind(c: &Course, d: f64) -> Glaze {
    match glaze(c, d) {
        0x6b4a3c => Glaze::Airport,
        0xdedfd4 => Glaze::Pale,
        0x4f4b4a => Glaze::Ac,
        0xd9d0b8 => Glaze::Ivory,
        0xb7b8b2 => Glaze::Light,
        _ => Glaze::Brown,
    }
}
/// 급전선을 드는 애자의 꼴. 여주(19801, 27565)와 부발(682)은 잔갓이 달린 긴 막대다.
fn feeder_kind(c: &Course, d: f64) -> parts::Feeder {
    use parts::Feeder::*;
    match &*c.line.code {
        "Ke" => Airport,
        _ if twin_feeder(c, d) => DcTwin,
        _ if low_voltage(c, d) => Dc,
        "Kh" if matches!(&*c.nearest(d).stop.code, "K418" | "K420") => Polymer,
        _ => Ac,
    }
}
fn site(b: &Batch, d: f64) -> Site<'_> {
    Site { b, d, lod: Lod::Near }
}
/// 직류 1,500 V 구간인지. 장간애자가 짧고 갓이 적다(27345, 26597, 55385).
fn low_voltage(c: &Course, d: f64) -> bool {
    let line = &*c.line.code;
    k_line(line, "23456789a") && !(line == "K4" && number(&c.nearest(d).stop.code) >= 435.)
}
/// 급전선이 물림쇠로 묶은 두 가닥인 곳. 강변(27345), 신답(138), 옥수(28045), 지축(55385)에서 보았고, 당산(177)은 한 가닥으로 보인다.
fn twin_feeder(c: &Course, d: f64) -> bool {
    let line = &*c.line.code;
    !WEB_LOOK && (line.starts_with("K2") || line == "K3") && !matches!(&*c.nearest(d).stop.code, "237" | "238")
}
/// 가동 브래킷 한 벌. `root`는 기둥의 옆면, `ceiling`은 위 관이 넘지 못하는 높이다. 뿌리의 물림쇠가 놓인 [아래, 위] 높이를 돌려준다.
/// 관과 애자가 제 치수로 들어가지 않는 낮은 상판 밑에는 줄인 팔(`squeezed_arm`)을 건다.
fn cantilever(b: &Batch, d: f64, p: &Overhead, root: f64, ceiling: f64, pulled: f64) -> [f64; 2] {
    let c = &b.course;
    let (tint, site) = (rod_kind(c, d), site(b, d));
    let code = &*c.nearest(d).stop.code;
    // 용답(26597)의 조가선은 위 관에 얹혀 있다. 다른 곳은 보이지 않아 관 밑에 매단다.
    let kind = if code == "211-1" { arm::Bracket::Seated } else { arm::Bracket::Standard };
    let grips = arm::mounting_heights(p, root, ceiling, pulled, tint, kind);
    let hung = grips.is_some()
        && match kind {
            arm::Bracket::Seated => arm::seated(&site, p, root, ceiling, pulled, tint),
            _ => {
                // 여주(19801)와 부발(682)의 당김쇠는 희고 끝이 붉다.
                let painted = c.line.code == "Kh" && matches!(code, "K418" | "K420");
                arm::cantilever_with_bow(&site, p, root, ceiling, pulled, tint, if painted { arm::Bow::WhiteRed } else { arm::Bow::Silver })
            }
        };
    if let Some(grips) = grips.filter(|_| hung) {
        return grips;
    }
    let grips = [p.y - 0.17, js::min(p.top + 0.06, ceiling - 0.05)];
    for y in grips {
        b.box_(Mat::BASE, d, root + js::sign(root - p.x) * 0.02, y, 0.12, 0.11, 0.12, SHADE);
    }
    squeezed_arm(b, d, p, root, ceiling, pulled);
    grips
}
/// 자리가 모자라면 애자와 관을 함께 줄이는 팔.
///
/// 꼴과 비율은 수원(26378), 신도림(24837), 영등포(24545), 정왕(55816)의 사진에서 읽었다. 기둥에서 나온 수평관과 경사관이
/// 전차선 바로 위에서 만나고, 두 관 모두 기둥 옆에 장간애자가 있다. 경사관의 가운데에서 곡선당김 관이 수평으로 나오고 위 관에서 비스듬한
/// 관이 이것을 붙든다. 그 끝쪽에 활처럼 휜 당김쇠가 매달려 전차선을 문다. 세 관의 지름은 60, 48, 34 mm로 추정했다.
fn squeezed_arm(b: &Batch, d: f64, p: &Overhead, root: f64, ceiling: f64, pulled: f64) {
    let s = js::sign(root - p.x);
    let reach = js::abs(root - p.x);
    let (upper, lower) = (js::min(p.top + 0.06, ceiling - 0.05), p.y - 0.17);
    let (tip, join) = (p.x - s * 0.5, p.x - s * 0.12);
    tube(b, d, root, upper, tip, upper, 0.024, ZINC);
    tube(b, d, root, lower, join, upper, 0.03, ZINC);
    let tint = glaze(&b.course, d);
    let (dx, dy) = (join - root, upper - lower);
    let slope = js::hypot(&[dx, dy]);
    let long = if low_voltage(&b.course, d) { [0.45, 0.45] } else { [0.7, 0.64] };
    let [flat, steep] = [js::min(long[0], reach * 0.36), js::min(long[1], slope * 0.36)];
    let t = (0.08 + steep / 2.) / slope;
    rod_insulator(b, d, root - s * (0.08 + flat / 2.), upper, flat, s * js::PI / 2., tint);
    rod_insulator(b, d, root + dx * t, lower + dy * t, steep, -js::atan2(dx, dy), tint);
    // 조가선은 위 관에 매달린 물림쇠에 놓인다.
    b.box_(Mat::BASE, d, p.x, (upper + p.top) / 2., 0.06, js::abs(upper - p.top) + 0.07, 0.11, SHADE);
    // 낮은 상판 밑처럼 가고가 줄면 곡선당김 관도 그만큼 낮아진다.
    let rise = js::min(0.4, (upper - p.y) * 0.4);
    let level = p.y + rise;
    let from = root + dx * js::min(0.9, (level - lower) / dy);
    let side = if pulled == 0. { s } else { pulled };
    let inside = side == s;
    let bow = if inside { js::max(0.42, js::min(0.8, (from - p.x) * s - 0.05)) } else { 0.8 };
    let heel = p.x + side * bow;
    let far = if inside { p.x - s * 0.34 } else { heel - s * 0.22 };
    tube(b, d, from, level, far, level, 0.017, ZINC);
    tube(b, d, mix(root, tip, 0.6), upper, mix(from, far, 0.5), level, 0.017, ZINC);
    if !inside {
        // 길게 나간 관의 끝은 위 관의 끝에서 가는 줄로 든다(24837).
        tube(b, d, tip, upper, far, level, 0.006, SHADE);
    }
    // 당김쇠는 관 밑에서 되돌아 나와 전선 쪽으로 휘어 내려온다. 기울기의 표준은 11°다(시설지침 125조).
    let k = rise / 0.4;
    let at = |t: f64, y: f64| (heel - side * bow * t, level - y * k);
    let ends = [(heel - side * 0.17, level), at(0., 0.13), at(0.3, 0.1), at(0.68, 0.16), (p.x, p.y + 0.067)];
    for (i, pair) in ends.windows(2).enumerate() {
        tube(b, d, pair[0].0, pair[0].1, pair[1].0, pair[1].1, if i == 0 { 0.02 } else { 0.012 }, BRIGHT);
    }
    b.box_(Mat::BASE, d, heel - side * 0.17, level, 0.07, 0.06, 0.07, SHADE);
    b.box_(Mat::BASE, d, p.x, p.y + 0.041, 0.04, 0.069, 0.09, 0x9d7854);
}
/// 이 받침이 곡선당김쇠를 당기는 쪽. 다른 가닥이 있으면 `overhead`가 아는 전선이 아니므로 팔이 있는 쪽이다.
fn tug(b: &Batch, d: f64, p: &Overhead) -> f64 {
    if twin(&b.course, d, p.axis).is_some() { 0. } else { pulled(&b.course, d, p) }
}
fn clip(b: &Batch, d: f64, p: &Overhead, arm: f64, height: f64) {
    let &Overhead { x, y, top, .. } = p;
    tube(b, d, arm, height, x, y + 0.067, 0.023, BRIGHT);
    // Bronze contact-wire ear, messenger saddle and keeper.
    b.box_(Mat::BASE, d, x, y + 0.041, 0.096, 0.069, 0.14, 0x9d7854);
    b.box_(Mat::BASE, d, x, top, 0.112, 0.091, 0.16, SHADE);
    b.box_(Mat::BASE, d, arm, height, 0.112, 0.1, 0.13, SHADE);
}
/// 전주 기초의 밑. 승강장 바깥에 서는 전주는 땅까지 내린다. 용답에서는 기초가 승강장 벽의 중간에 떠 있었다.
/// 땅이 이보다 깊으면 역이 고가이므로 그대로 둔다. 깊이는 추정이다.
fn footing(c: &Course, d: f64, x: f64, bottom: f64) -> f64 {
    const DEEP: f64 = 5.;
    let st = c.nearest(d);
    if WEB_LOOK || st.absent || js::abs(st.d - d) > platform_reach(c, st, d - st.d) {
        return bottom;
    }
    let ground = rail_street(c, d, x, bottom);
    if ground < bottom && ground > -DEEP { ground - 0.3 } else { bottom }
}
fn mast_foot(b: &Batch, d: f64, x: f64, deck: bool, finish: u32) {
    // The Yongsan fan sits on fill at -0.52, falling towards the shoulder.
    // Bridge masts instead bolt through a shoe on the outer girder (top +0.396).
    if deck {
        b.box_(Mat::BASE, d, x, 0.48, 0.56, 0.2, 0.72, SHADE);
        for side in [-1., 1.] {
            b.box_(Mat::BASE, d + side * 0.27, x, 0.382, 0.41, 0.44, 0.06, finish);
        }
    } else {
        let bottom = if b.course.line.code.starts_with("K1") { -0.81 } else { -0.399 };
        let bottom = footing(&b.course, d, x, bottom);
        b.box_(Mat::CEMENT, d, x, (0.591 + bottom) / 2., 0.72, 0.591 - bottom, 0.8, 0xb7b4a6);
    }
    b.box_(Mat::BASE, d, x, 0.617, 0.62, 0.09, 0.6, SHADE);
}
/// 속 찬 H형강 전주. 살이 없고 빔 위로 조금 솟는다(52912, 41303). 굵기는 빔의 높이와 견준 어림이다.
fn solid_mast(b: &Batch, d: f64, x: f64, top: f64, deck: bool, steel: u32) {
    mast_foot(b, d, x, deck, steel);
    let (y, tall) = ((top + 0.65) / 2., top - 0.63);
    for side in [-1., 1.] {
        b.box_(Mat::BASE, d, x + side * 0.142, y, 0.018, tall, 0.3, steel);
    }
    b.box_(Mat::BASE, d, x, y, 0.27, tall, 0.014, steel);
}
/// 장암의 새 승강장(2026년 10월부터)에서 승강장의 맞은편. 도금한 H형강 외기둥이 이쪽에 선다.
fn jangam_masts(c: &Course, d: f64) -> Option<f64> {
    if WEB_LOOK || c.line.code != "K7" {
        return None;
    }
    let st = c.nearest(d);
    (st.stop.code == "709" && st.side * c.dir < 0. && js::abs(d - st.d) <= st.half).then_some(-st.side)
}
/// 도금한 H형강 외기둥 하나와 가동 브래킷, 꼭대기 가까이의 짧은 급전선 팔(장암 44960, 45016, 44997). 치수는 어림이다.
pub fn lone_mast(b: &Batch, d: f64, axis: f64, post: f64) {
    const HIGH: f64 = 7.9;
    if !js::truthy(b.course.line.train.wire) || rigid_section(&b.course, d) {
        return;
    }
    let p = overhead(&b.course, d, axis);
    let s = js::sign(post - axis);
    solid_mast(b, d, post, HIGH, false, 0xa9b0b3);
    mast_arm(b, d, &p, post, HIGH);
    // 급전선의 팔은 기둥의 꼭대기 가까이에 있다(44960).
    if parts::mast_feeder(&site(b, d), &p, post, HIGH - 0.05, feeder_kind(&b.course, d)) {
        return;
    }
    let (arm, end) = (p.height + 0.5, p.feed - 0.1 * s);
    b.box_(Mat::BASE, d, (post + end) / 2., arm, js::abs(post - end), 0.075, 0.075, ZINC);
    disc_string(b, d, p.feed, p.height + 0.25, 0.42);
    b.box_(Mat::BASE, d, p.feed, p.height, 0.122, 0.084, 0.124, ZINC);
}
#[allow(clippy::too_many_arguments)]
fn mast(b: &Batch, d: f64, x: f64, top: f64, metro: bool, deck: bool, laced: bool, finish: u32, angle: u32) {
    let leg = if metro { 0.127 } else { 0.174 };
    mast_foot(b, d, x, deck, finish);
    for s in [-1., 1.] {
        if !laced {
            b.box_(Mat::BASE, d, x + s * leg, (top + 0.65) / 2., 0.075, top - 0.63, 0.24, finish);
        }
        for sign in [-1., 1.] {
            if laced {
                // Four open angle sections instead of a solid web. Both the track
                // face and the return face have diagonal lacing.
                b.box_(Mat::BASE, d + sign * 0.146, x + s * leg, (top + 0.65) / 2., 0.083, top - 0.63, 0.036, angle);
                b.box_(Mat::BASE, d + sign * 0.121, x + s * (leg + 0.024), (top + 0.65) / 2., 0.038, top - 0.63, 0.093, finish);
            } else {
                b.box_(Mat::BASE, d + sign * 0.137, x + s * leg, (top + 0.65) / 2., 0.12, top - 0.63, 0.036, BRIGHT);
            }
            b.box_(Mat::BASE, d + sign * 0.21, x + s * 0.216, 0.7, 0.054, 0.125, 0.054, SHADE);
        }
    }
    let n = js::ceil((top - 0.66) / 0.51);
    let mut i = 0.;
    while i < n {
        let off = if i % 2. != 0. { leg } else { -leg };
        let y = 0.66 + i * (top - 0.66) / n;
        let end = y + (top - 0.66) / n;
        if laced {
            for side in [-1., 1.] {
                tube(b, d + side * 0.143, x - off, y, x + off, end, 0.022, angle);
                let p = b.coord(d - off * 0.79, x + side * leg, y);
                let q = b.coord(d + off * 0.79, x + side * leg, end);
                b.rod(Mat::BASE, p, q, 0.02, angle, 0.05);
            }
        } else if !metro {
            tube(b, d, x - off, y, x + off, end, 0.024, SHADE);
        }
        i += 1.;
    }
    if metro {
        b.box_(Mat::BASE, d, x, (top + 0.65) / 2., 0.28, top - 0.63, 0.043, SHADE);
    }
    for y in [0.87, 3.4, 5.71, top] {
        b.box_(Mat::BASE, d, x, y, 0.47, 0.089, 0.36, finish);
    }
    if laced {
        b.box_(Mat::BASE, d, x, 1.02, 0.45, 0.75, 0.36, 0x808884);
        b.box_(Mat::BASE, d, x, 0.72, 0.54, 0.14, 0.43, finish);
        if blue_headed(&b.course) {
            b.box_(Mat::BASE, d - 0.179, x, 2.24, 0.246, 0.394, 0.035, 0xe3e4d6);
            b.box_(Mat::BASE, d - 0.201, x, 2.34, 0.211, 0.094, 0.015, 0x38506b);
        }
        return;
    }
    if metro {
        // Elevated urban viaducts use narrower towers and a small inspection
        // plate instead of the broad striped yard marker.
        b.box_(Mat::BASE, d - 0.172, x, 2.23, 0.237, 0.369, 0.038, 0xe8e8dc);
        for y in [2.15, 2.23, 2.31] {
            b.box_(Mat::BASE, d - 0.195, x, y, 0.126, 0.027, 0.018, 0x3e4243);
        }
        return;
    }
    // 남영에서 수원까지의 역 사진에도 줄무늬가 없다.
    if warned(&b.course, d) || drop_posts(&b.course, d) {
        return;
    }
    b.box_(Mat::BASE, d, x, 1.67, 0.39, 0.51, 0.35, 0x6e746d);
    for i in 0..3 {
        b.box_(Mat::PAINT, d, x, 1.48 + i as f64 * 0.17, 0.407, 0.074, 0.37, 0xe4b642);
    }
}
#[allow(clippy::too_many_arguments)]
/// 빔의 끝이 비스듬한 버팀대가 아니라 네모난 판으로 전주에 붙는 역: 보산(19542), 세마(52853, 52912), 계양(41303), 대곡(24872).
fn plated_ends(c: &Course, d: f64) -> bool {
    !WEB_LOOK && matches!(&*c.nearest(d).stop.code, "102" | "P158" | "I110" | "K322")
}
fn headspan(b: &Batch, d: f64, left: f64, right: f64, y: f64, depth: f64, columns: &[f64], finish: u32, knee: [f64; 2]) {
    let (width, center) = (right - left, (left + right) / 2.);
    let count = js::max(6., js::ceil(width / (depth * 1.43)));
    for side in [-1., 1.] {
        let at = d + side * 0.18;
        for h in [y, y + depth] {
            b.box_(Mat::BASE, at, center, h, width + 0.36, 0.075, 0.097, if side == 1. { SHADE } else { finish });
        }
        let mut j = 0.;
        while j < count {
            let x = left + j * width / count;
            let odd = j % 2. != 0.;
            let p = b.coord(at, x, if odd { y + depth } else { y });
            let q = b.coord(at, x + width / count, if odd { y } else { y + depth });
            b.rod(Mat::BASE, p, q, 0.024, finish, 0.055);
            if odd {
                b.box_(Mat::BASE, at, x, y + depth / 2., 0.042, depth, 0.058, SHADE);
            }
            j += 1.;
        }
    }
    let plated = plated_ends(&b.course, d);
    for &x in columns {
        b.box_(Mat::BASE, d, x, y + depth / 2., 0.33, depth + 0.1, 0.54, SHADE);
        if plated {
            // 판의 길이는 세마의 전주 간격에 견줘 1 m쯤으로 어림했다.
            for s in [-1., 1.] {
                if x == left && s < 0. || x == right && s > 0. {
                    continue;
                }
                b.box_(Mat::BASE, d, x + s * 0.58, y + depth / 2., 0.86, depth + 0.07, 0.47, finish);
                for h in [y, y + depth] {
                    b.box_(Mat::BASE, d, x + s * 0.58, h, 0.88, 0.05, 0.5, SHADE);
                }
            }
            continue;
        }
        // Knee braces connect the portal beam back to both faces of the mast.
        for s in [-1., 1.] {
            for z in [d - 0.18, d + 0.18] {
                if x == left && s < 0. || x == right && s > 0. {
                    continue;
                }
                tube(b, z, x, y - knee[1], x + s * knee[0], y, if knee[1] < 0.6 { 0.045 } else { 0.032 }, finish);
                b.box_(Mat::BASE, z, x + s * (knee[0] - 0.03), y, 0.21, 0.121, 0.119, SHADE);
            }
        }
    }
}

/// `double_cantilever` 하나가 함께 드는 이웃한 두 선로. `axes`는 왼쪽부터다.
pub(super) fn drop_pairs(axes: &[f64]) -> Vec<[f64; 2]> {
    let at = |i: usize| axes.get(i).copied().unwrap_or(f64::INFINITY);
    let (mut pairs, mut i) = (vec![], 0);
    while i + 1 < axes.len() {
        let before = axes[i] - if i > 0 { axes[i - 1] } else { f64::NEG_INFINITY };
        let after = axes[i + 1] - axes[i];
        let held = (3.55..5.9).contains(&after) && before > 2.7 && at(i + 2) - axes[i + 1] > 2.7;
        if held {
            pairs.push([axes[i], axes[i + 1]]);
        }
        i += if held { 2 } else { 1 };
    }
    pairs
}
/// 빔에서 내린 기둥(하수강). 빔 밑에서 두 가닥으로 벌어지고 그 아래는 관 하나다(24545, 24837). 굵기는 어림이다.
fn drop_post(b: &Batch, d: f64, x: f64, level: f64, foot: f64) {
    if !parts::drop_post(&site(b, d), x, level, foot, post_kind(&b.course, d)) {
        b.box_(Mat::BASE, d, x, (level + foot) / 2., 0.2, js::max(0.05, level - foot), 0.2, SHADE);
    }
}
/// 빔에서 내린 기둥의 꼴. 사진이 있는 역 말고는 이웃에서 짐작했다.
/// - 곧은 기둥: 수원(26378), 보산(19542), 여주(27565)
/// - 위가 벌어지는 기둥: 영등포(24545), 신도림(24837), 금천구청(2534), 구로(27484), 지축(55385)
/// - 비스듬한 버팀 둘: 팔당(25830), 원덕(1971)
/// - 네모 구멍: 용답(26597), 동작(28624)과 도봉산(24578)의 지붕 안
/// - 빗살: 도원(18747, 25512), 부개(45582)
fn post_kind(c: &Course, d: f64) -> parts::Post {
    use parts::Post::*;
    let st = c.nearest(d);
    let (line, code) = (&*c.line.code, &*st.stop.code);
    let inside = js::abs(d - st.d) <= st.half;
    if tube_portal(c, d) {
        return Braced;
    }
    if code == "211-1" || inside && (line == "K4" && code == "431" || line == "K7" && code == "710") {
        return Slotted;
    }
    if line.starts_with("K1") {
        return match code {
            // 세류는 53648.
            "P155" | "P156" => Straight,
            "151" | "159" => Lattice,
            _ if drop_posts(c, d) || (142. ..=161.).contains(&number(code)) => Forked,
            _ => Straight,
        };
    }
    // 오이도(25078)와 계양(41303, 43313)도 위가 벌어진다.
    if matches!(code, "319" | "456" | "K258" | "I110") { Forked } else { Straight }
}
/// 기둥 하나가 양쪽의 선로에 가동 브래킷을 하나씩 뻗는다.
pub(super) fn double_cantilever(b: &Batch, d: f64, left: f64, right: f64, level: f64) {
    let mid = (left + right) / 2.;
    let wires = [left, right].map(|x| overhead(&b.course, d, x));
    let low = js::min(wires[0].y, wires[1].y) - 0.17;
    drop_post(b, d, mid, level, low - 0.12);
    for (p, sign) in wires.iter().zip([-1., 1.]) {
        let root = mid + sign * 0.1;
        cantilever(b, d, p, root, level, tug(b, d, p));
        if p.height < level {
            underslung_feeder(b, d, p, level);
        }
        if let Some((at, q)) = twin(&b.course, d, p.axis) {
            // 내린 기둥에서 비켜 선 둘째 팔 한 벌.
            for h in cantilever(b, at, &q, root, level, 0.) {
                b.box_(Mat::BASE, (d + at) / 2., root, h, 0.09, 0.1, js::abs(at - d) + 0.2, SHADE);
            }
        }
    }
}

// A separate inverted-U steel frame rises from the upper chord. It carries
// the insulated feeders above the beam, not between the two running wires.
// 급전선이 가까이 모이면 틀 하나에, 아니면 선로마다 하나에 건다.
fn feeder_frames(b: &Batch, d: f64, axes: &[f64], chord: f64) {
    if let [p, q] = *axes {
        let [u, v] = [p, q].map(|x| overhead(&b.course, d, x).feed);
        if js::abs(u - v) > 2.6 {
            feeder_frame(b, d, &[p], chord);
            feeder_frame(b, d, &[q], chord);
            return;
        }
    }
    feeder_frame(b, d, axes, chord);
}
/// 빔 위의 틀의 꼴. 발이 셋인 것은 응봉(28819), 여주(19801), 금천구청(2534), 오이도(25078)에서, 모서리가 둥근 것은
/// 팔당(25830)과 영종(44823)에서, 좁은 것은 지축(55385)에서 보았다.
fn frame_kind(c: &Course, d: f64) -> parts::Frame {
    use parts::Frame::*;
    match &*c.nearest(d).stop.code {
        "319" => Narrow,
        "K115" => ThirdLeg,
        _ if three_legs(c, d) => ThirdLeg,
        _ if tube_portal(c, d) || c.line.code == "Ke" => Round,
        _ => Square,
    }
}
/// 역의 구내에서만 세 발 틀을 본 곳. 같은 역의 바깥은 모른다.
pub(super) fn three_legs(c: &Course, d: f64) -> bool {
    let st = c.nearest(d);
    match &*st.stop.code {
        // 역 바로 바깥은 위로 길이 지나 빔이 낮으므로, 그 너머까지 같다고 두었다(추정).
        "P144" => js::abs(d - st.d) < st.half + 300.,
        "K258" | "456" | "K420" => js::abs(d - st.d) < st.half + 150.,
        _ => false,
    }
}
fn feeder_frame(b: &Batch, d: f64, axes: &[f64], chord: f64) {
    let c = &b.course;
    if axes.len() <= 2 && parts::feeder_frame(&site(b, d), axes, chord, frame_kind(c, d), feeder_kind(c, d)) {
        return;
    }
    let points: Vec<Overhead> = axes.iter().map(|&x| overhead(&b.course, d, x)).collect();
    // 틀의 너비는 지축 1.3, 회기 약 3, 가평 약 2.4 m로 어림했다.
    let spare = if axes.len() == 1 { 1. } else if &*b.course.nearest(d).stop.code == "319" { 0.27 } else { 0.8 };
    let (lo, hi) = (points[0].feed - spare, points[points.len() - 1].feed + spare);
    let top = points[0].height + 0.67;
    for x in [lo, hi] {
        b.box_(Mat::BASE, d, x, chord, 0.197, 0.099, 0.48, SHADE);
        tube(b, d, x, chord, x, top, 0.034, SHADE);
    }
    tube(b, d, lo - 0.055, top, hi + 0.055, top, 0.032, SHADE);
    for Overhead { feed, height, .. } in points {
        tube(b, d, feed, top, feed, height, 0.021, SHADE);
        disc_string(b, d, feed, height + 0.034 + 0.27, 0.54);
        b.box_(Mat::BASE, d, feed, height, 0.091, 0.068, 0.13, ZINC);
    }
}
/// 다른 가닥이 있으면 그것과, 그것을 드는 팔이 설 자리. 팔은 가닥이 있는 쪽으로 0.8 m 비켜 선다.
fn twin(c: &Course, d: f64, axis: f64) -> Option<(f64, Overhead)> {
    let (m, way, _) = leaving(c, d)?;
    let at = d + way * if js::abs(d - m) < 0.01 { 0.8 } else { -0.8 };
    let gap = |e: f64| if js::abs(axis) < 0.05 { axis } else { axis + gap_at(c, e) - gap_at(c, d) };
    second(c, at, &gap).map(|p| (at, p))
}
pub fn suspension(b: &Batch, d: f64, axis: f64, s: f64, top: f64, edge: Option<f64>) {
    let p = overhead(&b.course, d, axis);
    // 기둥은 `edge`를 넘지 않는다. 모르면 승강장의 지붕에 닿지 않게 차량 한계 안쪽에 세운다. 팔의 길이는 어림이다.
    let post = axis + s * edge.map_or(1.5, |edge| js::max(1.2, js::min(2.1, (edge - axis) * s - 0.12)));
    if let Some((at, q)) = twin(&b.course, d, axis) {
        // 빔에서 앞으로 뻗은 가로대가 둘째 팔을 든다.
        b.box_(Mat::BASE, (d + at) / 2., post, top, 0.3, 0.1, js::abs(at - d) + 0.3, SHADE);
        hang(b, at, &q, post, top, 0.);
    }
    hang(b, d, &p, post, top, tug(b, d, &p));
    if p.height < top {
        underslung_feeder(b, d, &p, top);
    }
}
/// 내린 기둥 하나가 한 선로만 든다(26864의 왼쪽).
fn hang(b: &Batch, d: f64, p: &Overhead, post: f64, top: f64, pulled: f64) {
    drop_post(b, d, post, top, p.y - 0.29);
    cantilever(b, d, p, post + js::sign(p.x - post) * 0.1, top, pulled);
}
fn underslung_feeder(b: &Batch, d: f64, p: &Overhead, top: f64) {
    if parts::underslung_feeder(&site(b, d), p, top, feeder_kind(&b.course, d)) {
        return;
    }
    tube(b, d, p.feed, top, p.feed, p.height, 0.022, SHADE);
    let length = js::max(0.05, js::min(0.6, top - p.height - 0.04));
    disc_string(b, d, p.feed, p.height + length / 2. + 0.015, length);
    b.box_(Mat::BASE, d, p.feed, top, 0.18, 0.065, 0.44, SHADE);
    b.box_(Mat::BASE, d, p.feed, p.height, 0.091, 0.068, 0.13, ZINC);
}

/// 전주에서 바로 나온 팔. `ceiling`은 위 관이 넘지 못하는 높이다.
fn mast_arm(b: &Batch, d: f64, p: &Overhead, post: f64, ceiling: f64) {
    let s = js::sign(post - p.axis);
    let root = post - s * 0.2;
    for y in cantilever(b, d, p, root, ceiling, tug(b, d, p)) {
        b.box_(Mat::BASE, d, post - s * 0.115, y, 0.15, 0.13, 0.108, SHADE);
    }
    if let Some((at, q)) = twin(&b.course, d, p.axis) {
        // 전주에 붙인 세로 틀에서 나란히 나온 둘째 팔.
        for y in cantilever(b, at, &q, root, ceiling, 0.) {
            b.box_(Mat::BASE, (d + at) / 2., root, y, 0.09, 0.1, js::abs(at - d) + 0.3, SHADE);
        }
    }
}
fn bracket(b: &Batch, d: f64, axis: f64, post: f64, kind: SupportType, single: bool) {
    let s = if post > axis { 1. } else { -1. };
    let p = overhead(&b.course, d, axis);
    let steel = single
        || matches!(kind, SupportType::Tube | SupportType::Airport)
        || kind == SupportType::Crossbeam && b.course.line.code.starts_with("Kc");
    let laced = kind == SupportType::Lattice || kind == SupportType::HanBank;
    let high = if single { 7.62 } else { js::max(6.87, p.height + 0.77) };
    let diameter = if steel { 0.287 } else { 0.354 };
    let pole = if steel { &SHAPES.steel_pole } else { &SHAPES.concrete_pole };
    let band = |b: &Batch, y: f64| {
        if laced {
            b.box_(Mat::BASE, d, post, y, 0.453, 0.073, 0.367, SHADE);
            return;
        }
        let width = diameter * (1. - y / high * if steel { 0.06 } else { 0.29 }) + 0.034;
        b.place(pole, Mat::BASE, d, post, y, width, 0.046, width, SHADE);
    };
    let fitted = !laced && steel && mast_fittings(b, d, post, Mast::Single, -s);
    banded_plate(b, d, axis, post);
    if laced {
        if b.course.line.code.starts_with("K2") {
            // 2호선의 고가에서는 옅은 회색 기둥이 난간 바깥의 받침턱에 선다. 당산철교는 누르스름하다.
            let tone = if b.course.frame(d).x < 0. { 0xb5a88f } else { 0xc3c6c2 };
            mast(b, d, post, high, false, false, true, tone, tone);
            if js::abs(post - axis) > 2.9 {
                b.box_(Mat::CEMENT, d, post - s * 0.24, -0.86, 1.2, 0.94, 0.9, 0xb7b4a6);
            }
        } else {
            mast(b, d, post, high, false, false, true, ZINC, SHADE);
        }
        mast_plates(b, d, post, true, -s);
    } else {
        let finish = if steel { 0xb6bdbe } else { 0xb2afa5 };
        b.place(pole, Mat::BASE, d, post, (high + 0.39) / 2., diameter, high - 0.39, diameter, finish);
        let bottom = if b.course.line.code.starts_with("K1") { -0.81 } else { -0.48 };
        b.box_(Mat::CEMENT, d, post, (0.443 + bottom) / 2., 0.596, 0.443 - bottom, 0.635, 0xa4a098);
        if !fitted {
            b.box_(Mat::BASE, d, post, 0.48, 0.51, 0.077, 0.55, SHADE);
            for x in [-0.185, 0.185] {
                for z in [-0.213, 0.213] {
                    b.box_(Mat::BASE, d + z, post + x, 0.545, 0.058, 0.072, 0.058, ZINC);
                }
            }
        }
    }
    let (upper, lower) = (p.top + 0.06, p.y - 0.17);
    for y in [lower, upper, high - 0.065, high] {
        band(b, y);
    }
    mast_arm(b, d, &p, post, high);
    // The upper feeder is fastened to the pole cap, independent of the
    // cantilever. On single track the second wire sits on a shorter arm.
    // 형강 하나가 안쪽으로 나가고 그 끝에 현수애자가 매달린다(55816, 27361). 버팀 줄은 사진에 없다.
    if !parts::mast_feeder(&site(b, d), &p, post, high, feeder_kind(&b.course, d)) {
        let end = p.feed - 0.12 * s;
        b.box_(Mat::BASE, d, (post + s * 0.16 + end) / 2., high - 0.065, js::abs(post + s * 0.16 - end), 0.075, 0.075, ZINC);
        let room = high - 0.1 - p.height;
        let string = js::min(0.584, room - 0.06);
        disc_string(b, d, p.feed, p.height + 0.04 + string / 2., string);
        tube(b, d, p.feed, high - 0.1, p.feed, p.height + 0.04 + string, 0.012, SHADE);
        b.box_(Mat::BASE, d, p.feed, p.height, 0.122, 0.084, 0.124, ZINC);
    }
    if single {
        if js::abs(p.return_x - axis) > js::abs(post - axis) {
            band(b, p.return_y - 0.18);
            tube(b, d, post, p.return_y - 0.51, p.return_x - 0.08 * s, p.return_y - 0.18, 0.021, SHADE);
        }
        tube(b, d, post, p.return_y - 0.18, p.return_x, p.return_y - 0.18, 0.029, ZINC);
        tube(b, d, p.return_x, p.return_y - 0.18, p.return_x, p.return_y, 0.033, SHADE);
        insulator(b, d, p.return_x, p.return_y - 0.09, 0.145, 0., if steel { 0x596260 } else { PORCELAIN });
    }
    // Identification plate on the driver's side of the pole and band clamps.
    if laced || fitted {
        return;
    }
    b.box_(Mat::BASE, d - 0.157, post, 2.26, 0.211, 0.313, 0.031, 0xedefea);
    for j in [-1., 0., 1.] {
        b.box_(Mat::BASE, d - 0.176, post, 2.26 + j * 0.068, 0.126, 0.026, 0.012, SHADE);
    }
    for y in [2.165, 2.353] {
        band(b, y);
    }
}

fn pull_off(b: &Batch, d: f64, p: &Overhead, arm: f64, s: f64) {
    let (low, bend) = (p.y + 0.327, p.x + s * 0.48);
    tube(b, d, arm, low, bend, low, 0.024, ZINC);
    tube(b, d, bend, low, bend - s * 0.17, low + 0.045, 0.023, BRIGHT);
    disc_pair(b, d, arm - s * 0.21, low);
    clip(b, d, p, bend - s * 0.17, low + 0.045);
}
pub fn cheongdam_suspension(b: &Batch, d: f64, axis: f64, s: f64, level: f64) {
    let p = overhead(&b.course, d, axis);
    let arm = axis + 1.26 * s;
    for sign in [-1., 1.] {
        let x = arm + sign * 0.28;
        b.box_(Mat::BASE, d, x, level, 0.159, 0.097, 0.46, SHADE);
        tube(b, d, x, level, arm, p.top - 0.12, 0.03, SHADE);
    }
    tube(b, d, arm, level, arm, p.y + 0.327, 0.037, SHADE);
    tube(b, d, arm, p.top, p.x - s * 0.16, p.top, 0.026, ZINC);
    disc_pair(b, d, arm - s * 0.21, p.top);
    pull_off(b, d, &p, arm, s);
    underslung_feeder(b, d, &p, level);
}

fn cheongdam_portal(b: &Batch, d: f64, gap: f64, remaining: f64) {
    // On the southbound grid one registration point falls inside the
    // portal lintel. Bolt the droppers to it instead of erecting a mast.
    if remaining < 0.35 {
        cheongdam_suspension(b, d, 0., -1., 5.56);
        cheongdam_suspension(b, d, gap, 1., 5.56);
        return;
    }
    // March 2025, Cheongdam road park. The central Y carries the pull-offs.
    // Two small frames rise above the truss only beyond the highway soffit.
    // https://i.ytimg.com/vi/TAHFE8Fyupc/maxresdefault.jpg
    let (level, mid, neck) = (6.04, gap / 2., 5.29);
    let (columns, finish) = ([-2.15, gap + 2.15], 0x89766a);
    headspan(b, d, columns[0], columns[1], level, 0.33, &columns, finish, [0.78, 0.81]);
    tube(b, d, mid, neck, mid, 4.86, 0.038, SHADE);
    for s in [-1., 1.] {
        let axis = if s < 0. { 0. } else { gap };
        let p = overhead(&b.course, d, axis);
        b.box_(Mat::BASE, d, mid + s * 0.29, level, 0.165, 0.082, 0.47, SHADE);
        tube(b, d, mid + s * 0.29, level, mid, neck, 0.029, ZINC);
        pull_off(b, d, &p, mid, -s);
        b.box_(Mat::BASE, d, p.x, level, 0.15, 0.077, 0.46, SHADE);
        tube(b, d, p.x, level, p.x, p.top, 0.023, SHADE);
        insulator(b, d, p.x, (level + p.top) / 2., 0.243, 0., PORCELAIN);
        if p.height > level {
            feeder_frame(b, d, &[axis], level + 0.33);
        } else {
            underslung_feeder(b, d, &p, level);
        }
        let x = axis + s * 2.15;
        mast(b, d, x, level + 0.369, false, false, true, finish, SHADE);
        b.box_(Mat::BASE, d, x - s * 0.22, 1.81, 0.21, 0.52, 0.34, 0x6e5d55);
        // Set the short inward-facing shelf above the canted roof envelope.
        b.box_(Mat::STEEL, d, x - s * 0.28, 4.19, 0.39, 0.059, 0.18, SHADE);
        b.box_r(Mat::STEEL, d, x - s * 0.42, 4.298, 0.254, 0.205, 0.34, 0x574c46, 0., 0., s * 0.47);
        let lamp = super::street_finish::after_dark(&b.kit, Mat::DIM);
        b.box_r(lamp, d, x - s * 0.534, 4.24, 0.021, 0.157, 0.298, 0xf5dfa9, 0., 0., s * 0.47);
    }
}

/// Portal shared by station roofs, yard fans, and bridge approaches.
pub fn support(b: &Batch, d: f64, rails: &[f64], mut left: f64, mut right: f64) {
    if !js::truthy(b.course.line.train.wire) || rigid_section(&b.course, d) {
        return;
    }
    let c = b.course.clone();
    // 건널목의 차도에는 기둥이 서지 않는다.
    let d = super::road_rail::off_the_road(&c, d);
    let mut rails = rails.to_vec();
    with_joins(&c, d, &mut rails, &mut left, &mut right);
    if !WEB_LOOK {
        rails.extend(inner_neighbours(&c, d, &rails));
    }
    stand(b, d, &rails, left, right);
}
/// 경의중앙선의 두 본선 사이를 지나는 다른 노선의 선로 가운데 이 장면이 이웃 선로로 그리는 것. 대곡과 능곡의 가운데에서
/// 대피선이던 두 선로를 서해선이 이어받는데, 빔은 그 위를 건너면서도 전선을 들지 않고 있었다.
fn inner_neighbours(c: &Course, d: f64, rails: &[f64]) -> Vec<f64> {
    if !c.line.shared || !c.line.code.starts_with("Kc") {
        return vec![];
    }
    let (lo, hi) = rails.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| (js::min(lo, *x), js::max(hi, *x)));
    let level = |r: &Neighbour| js::abs(r.rise(c, d)) < 0.5 && !r.self_drawn(c, d);
    let roads = neighbour_roads(c, d - 0.1, d + 0.1).into_iter().filter(level).map(|r| r.axis(c, d));
    roads.filter(|x| (lo + 2.7..hi - 2.7).contains(x) && rails.iter().all(|r| js::abs(r - x) > 2.7)).collect()
}
/// From the middle of a flight with a glazed cover to a mast beside it.
pub const FLIGHT_ROOM: f64 = 1.7;
/// The same with flights of stairs on the way, `free` metres to both sides.
/// Every group of tracks between them gets a support of its own.
pub fn support_beside(b: &Batch, d: f64, rails: &[f64], mut left: f64, mut right: f64, stairs: &[f64], free: f64) {
    if !js::truthy(b.course.line.train.wire) || rigid_section(&b.course, d) {
        return;
    }
    let c = b.course.clone();
    let mut rails = rails.to_vec();
    with_joins(&c, d, &mut rails, &mut left, &mut right);
    let mut stairs = stairs.to_vec();
    js::sort_by(&mut stairs, |p, q| p - q);
    let mut from = left;
    for (to, next) in stairs.iter().map(|x| (x - free, x + free)).chain([(right, right)]) {
        let group: Vec<f64> = rails.iter().copied().filter(|x| *x > from && *x < to).collect();
        if !group.is_empty() {
            stand(b, d, &group, from, to);
        }
        from = next;
    }
}
/// 그려진 측선을 밟지 않는 가장 가까운 전주 자리. 서울역과 남영 사이에서는 기초가 옆 측선의 레일을 끊고 섰다.
/// `side`는 선로의 바깥쪽이고, `taken`은 다른 까닭으로 설 수 없는 자리다. 빈자리가 없으면 그대로 둔다.
fn off_sidings(c: &Course, d: f64, rails: &[f64], x: f64, side: f64, taken: &dyn Fn(f64) -> bool) -> f64 {
    const STEP: f64 = 0.25;
    if !on_siding(c, d, x) {
        return x;
    }
    let free = |x: &f64| {
        rails.iter().all(|r| js::abs(r - x) >= 2.3) && !on_siding(c, d, *x) && !taken(*x) && road_beside(c, d, *x).is_none() && mains_beside(c, d, *x).is_none()
    };
    let island = |x: f64| {
        let p = c.place(d, x * c.layout_sign(d), 0.);
        on_mainline_island(p.x, p.z, 0.6)
    };
    let between = |x: f64| rails.iter().any(|r| (r - x) * side > 0.);
    let between = &between;
    let places = |a: f64, z: f64| js::through(a, z, 1.).flat_map(move |k| [x - side * k * STEP, x + side * k * STEP]).filter(move |x| !between(*x));
    // 상봉에서는 옆 선로 바로 뒤가 간선 승강장이다. 섬 위의 빈자리가 가장 가까우면 문형을 섬과 그 뒤의 선로까지 건너게 한다.
    // 그 승강장의 사진(ktx.rs)에는 전주가 없다. 건너간 자리는 추정이다.
    match places(1., 40.).find(free) {
        Some(near) if island(near) => places(1., 90.).filter(|x| !island(*x)).find(free).unwrap_or(near),
        near => near.unwrap_or(x),
    }
}
/// Where the outer mast at `x` of a portal over `rails` has to stand to be off the roads of the
/// intercity trains, `express`: the nearest place that also leaves room beside all the other roads,
/// `level`, and if there is one off the side tracks too. Between two roads it may stand closer to both.
fn off_roads(express: &[f64], level: &[f64], rails: &[f64], x: f64, side: f64, siding: &dyn Fn(f64) -> bool) -> f64 {
    const ROOM: f64 = 2.41;
    /// Half a train and half the footing of a mast come to 1.93 m.
    const LEAST: f64 = 2.;
    if express.iter().all(|r| js::abs(r - x) >= ROOM - 0.01) {
        return x;
    }
    let mut roads: Vec<f64> = express.iter().chain(level).chain(rails).copied().collect();
    js::sort_by(&mut roads, |p, q| p - q);
    let beside = roads.iter().flat_map(|r| [r - ROOM, r + ROOM]);
    let places: Vec<f64> = beside.chain(roads.windows(2).map(|w| (w[0] + w[1]) / 2.)).collect();
    let clear = |at: f64| roads.iter().map(|r| js::abs(r - at)).fold(ROOM, js::min);
    let cost = |at: f64| js::abs(at - x) + 2. * (ROOM - clear(at));
    let nearest = |sidings: bool| {
        let outside = |at: f64| rails.iter().all(|r| (at - r) * side > 0.);
        let left = places.iter().copied().filter(|at| clear(*at) >= LEAST && outside(*at) && (sidings || !siding(*at)));
        left.min_by(|p, q| cost(*p).total_cmp(&cost(*q)))
    };
    nearest(false).or_else(|| nearest(true)).unwrap_or(x)
}
/// 약 4 m 떨어진 두 선로만 기둥 하나에 매달리고, 섬을 사이에 두거나 모이는 선로는 따로 매달린다.
#[test]
fn neighbouring_roads_share_a_drop_post() {
    assert_eq!(drop_pairs(&[0., 10.9, 15.1, 26.]), vec![[10.9, 15.1]]);
    assert_eq!(drop_pairs(&[0., 4.1, 8.3, 12.4]), vec![[0., 4.1], [8.3, 12.4]]);
    assert!(drop_pairs(&[0., 1.8, 6.]).is_empty());
    assert!(drop_pairs(&[0.]).is_empty() && drop_pairs(&[]).is_empty());
}
#[test]
fn a_mast_stands_before_or_behind_the_roads_of_other_trains() {
    let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-9, "{a}, not {b}");
    let at = |express: &[f64], level: &[f64], x: f64, side: f64| off_roads(express, level, &[0., 4. * side], x, side, &|_| false);
    near(at(&[20.], &[], 6.41, 1.), 6.41);
    near(at(&[15.], &[], 15.3, 1.), 17.41);
    near(at(&[15.], &[], 14.7, 1.), 12.59);
    near(at(&[7.], &[], 6.41, 1.), 9.41);
    near(at(&[-15.], &[], -14.5, -1.), -12.59);
    // Not onto a road of the next line, but behind both.
    near(at(&[15.05], &[13.05], 14.9, 1.), 17.46);
    near(at(&[15.05], &[13.05], 13.9, 1.), 10.64);
    // Halfway between two roads, and off a side track where there is room.
    near(at(&[17.4], &[13.2], 15.9, 1.), 15.3);
    near(off_roads(&[15.], &[], &[0., 4.], 14.7, 1., &|x| x < 13.), 17.41);
}
fn stand(b: &Batch, d: f64, rails: &[f64], mut left: f64, mut right: f64) {
    let c = b.course.clone();
    // Beside the ramp of the Gwangmyeong shuttle `draw_mapped` has found the place of every mast.
    let shared = c.line.shared && !in_trough(&c, d);
    // Higher roads between those of the portal: one portal on either side of them.
    let gaps = if shared { beam_gaps(&c, d, rails) } else { vec![] };
    if !gaps.is_empty() {
        let mut from = left;
        for [end, next] in gaps.into_iter().chain([[right, right]]) {
            let group: Vec<f64> = rails.iter().copied().filter(|x| *x > from && *x < end).collect();
            if !group.is_empty() {
                stand(b, d, &group, from, end);
            }
            from = next;
        }
        return;
    }
    let ends = [left, right];
    // Where a neighbouring track leaves no room behind the platform, as at
    // Sangbong, the portal reaches over it and stands on the far side.
    let placed = c.line.shared && !shared;
    let [west, east] = [left, right].map(|x| if placed { None } else { road_beside(&c, d, x) });
    if let Some(x) = west {
        left = x - 2.41;
    }
    if let Some(x) = east {
        right = x + 2.41;
    }
    // Yards on the shared map have one more road behind the next, and Line 1 its express pair and mains.
    for _ in 0..8 {
        let road = |x: f64| if shared { road_beside(&c, d, x) } else { None };
        let (west, east) = (road(left), road(right));
        let mains = [left, right].map(|x| if placed { None } else { mains_beside(&c, d, x) });
        if west.or(east).or(mains[0]).or(mains[1]).is_none() {
            break;
        }
        left = west.map(|x| js::min(left, x)).or(mains[0]).map_or(left, |x| x - 2.41);
        right = east.map(|x| js::max(right, x)).or(mains[1]).map_or(right, |x| x + 2.41);
    }
    // Under the flyovers south of Gangmae and beyond Hanyang Univ. at Ansan the wires hang below the deck,
    // and a mast would come up through it.
    let over = |r: &Neighbour| (4. ..9.).contains(&r.rise(&c, d)) && (left - 2.2..right + 2.2).contains(&r.axis(&c, d));
    // So do those of Line 1 below the flyover of the Mangu Line north of Cheongnyangni.
    let below = matches!(&*c.line.code, "KcS" | "Kd") || c.line.code.starts_with("K1") && matches!(&*c.nearest(d).stop.name, "회기" | "청량리");
    if shared && below && neighbour_roads(&c, d - 0.1, d + 0.1).iter().any(over) {
        return;
    }
    if shared {
        // Not over a road that climbs or falls away, where there is room before it.
        let place = |x: f64, end: f64, side: f64| {
            beam_end(&c, d, rails, x, side).or_else(|| mast_beside(&c, d, rails, end, side)).unwrap_or(x)
        };
        (left, right) = (place(left, ends[0], -1.), place(right, ends[1], 1.));
        // Nor in the doors of the next line's platform, as beside the Gyeongchun Line at Sangbong.
        let clear = |x: f64| island_middle(&c, d, x).filter(|m| rails.iter().all(|r| js::abs(r - m) >= 2.41)).unwrap_or(x);
        (left, right) = (clear(left), clear(right));
        // Nor on the roads of the intercity trains between the mains and platforms 7 and 8 of Cheongnyangni.
        let express = super::cheongnyangni_yard::roads(&c, d);
        if !express.is_empty() {
            let level = level_roads(&c, d);
            let off = |x: f64, side: f64| off_roads(&express, &level, rails, x, side, &|x| on_siding(&c, d, x));
            (left, right) = (off(left, -1.), off(right, 1.));
        }
        // 남영 북쪽의 건넘선과 그 옆에 배경으로 놓인 선로 위에도 서지 않는다. 열차 너비의 반과 받침의 반에 여유를 더한 거리다.
        let mut bay = crate::seoul::map::l1::bay_roads(&c, d);
        // 건넘선을 비킨 자리가 완행 상행 위일 수 있다. 측선을 피해 다시 옮길 때도 같은 높이의 선로를 함께 본다.
        if !bay.is_empty() {
            bay.extend(level_roads(&c, d));
        }
        let beside_bay = |x: f64| bay.iter().copied().find(|r| js::abs(r - x) < 2.2);
        for (x, side) in [(&mut left, -1.), (&mut right, 1.)] {
            while let Some(road) = beside_bay(*x) {
                *x = road + side * 2.41;
            }
        }
        // 서울역 구내의 배경 선로 위에도 서지 않는다. 비킬 자리가 없으면 그대로 둔다.
        let p = c.frame(d);
        if c.line.code.starts_with("K1") && (1450. ..2825.).contains(&p.z) && js::abs(p.x + 595.) < 60. {
            let clear = |x: f64, side: f64| {
                (0..60).map(|k| x + side * 0.25 * f64::from(k)).find(|x| beside_bay(*x).is_none() && !on_siding(&c, d, *x)).unwrap_or(x)
            };
            (left, right) = (clear(left, -1.), clear(right, 1.));
        }
        // Nor on the spurs of the yard at Wangsimni beyond the Bundang mains.
        for (x, side) in [(&mut left, -1.), (&mut right, 1.)] {
            for _ in 0..40 {
                if !spur_beside(&c, d, *x) {
                    break;
                }
                *x += side * 0.25;
            }
        }
        let taken = |x: f64| express.iter().chain(&bay).any(|r| js::abs(r - x) < 2.2) || spur_beside(&c, d, x);
        (left, right) = (off_sidings(&c, d, rails, left, -1., &taken), off_sidings(&c, d, rails, right, 1., &taken));
    }
    let station = c.nearest(d);
    if let Some(deck) = crossing(&c) {
        if rails.len() == 2 && (d - deck.bridge) * c.dir >= 0. && (deck.south - d) * c.dir >= 0. {
            return cheongdam_portal(b, d, rails[1], (deck.south - d) * c.dir);
        }
    }
    let kind = support_type(&c, d);
    let mut open = js::abs(station.d - d) > platform_reach(&c, station, d - station.d) + 20.;
    // Match the merge tolerance for the Han approach rails (way.ts).
    let mut live: Vec<f64> = vec![];
    let mut sorted = rails.to_vec();
    js::sort_by(&mut sorted, |a, b| a - b);
    for x in sorted {
        if live.last().is_none_or(|last| x - last >= 0.026) {
            live.push(x);
        }
    }
    if under_leads(b, d, &live, [left, right], kind) {
        return;
    }
    if below_hoegi(&c, d) {
        return under_slab(b, d, &live, SLAB);
    }
    if c.line.code.starts_with("K1") {
        if let Some(soffit) = soffit_at(&c, d) {
            return under_slab(b, d, &live, soffit);
        }
        // The elevated Gyeongui / KTX line crosses the lower approach.
        if let Some(han) = &c.track.han {
            let f = c.frame(d);
            let (x, y, z) = (f.x, f.y, f.z);
            let north = (han.yongsan - d) * c.dir;
            if north >= 500. && north <= 630. && x >= -840. && x <= -685. && z >= 3520. && z <= 3718. {
                // The two skewed spans of the Yongsan flyover carry the lower
                // contact wires on channels bolted to their girder flanges.
                if north >= 521. && north <= 545. || north >= 551. && north <= 572. {
                    // 벽과 만나면 가로보는 벽의 옆면에서 끝난다. 벽 사이마다 따로 놓인 것으로 추정했다.
                    let walls = walls_across(&c, d);
                    let (first, last) = (live[0] - 2.4, live[live.len() - 1] + 2.4);
                    let mut from = first;
                    for [end, next] in walls.into_iter().filter(|w| w[1] > first && w[0] < last).chain([[last, last]]) {
                        let (lo, hi) = (from, end);
                        from = next;
                        let group: Vec<f64> = live.iter().copied().filter(|q| *q > lo && *q < hi).collect();
                        if group.is_empty() {
                            continue;
                        }
                        b.box_(Mat::BASE, d, (lo + hi) / 2., 6.44, hi - lo, 0.197, 0.261, SHADE);
                        for q in [-0.56, 3.78].into_iter().filter(|q| *q > lo + 0.2 && *q < hi - 0.2) {
                            let top = 30.86 - y;
                            b.box_(Mat::BASE, d, q, (6.44 + top) / 2., 0.142, top - 6.44, 0.17, ZINC);
                            b.box_(Mat::BASE, d, q, top - 0.32, 0.371, 0.098, 0.36, SHADE);
                        }
                        for q in group {
                            suspension(b, d, q, if q < (lo + hi) / 2. { -1. } else { 1. }, 6.36, None);
                        }
                    }
                }
                return;
            }
        }
        let id = station.stop.code.as_str();
        if id == "139" && js::abs(d - station.d) < 475. {
            return;
        }
        // The Guro yard supplies all axes together, including Sindorim.
        if id == "140" && js::abs(d - station.d) <= 110. {
            if rails.len() <= 2 {
                return;
            }
            open = false;
            if c.dir > 0. {
                right = js::max(right, rails[0] + 14.7);
            } else {
                left = js::min(left, rails[0] - 14.7);
            }
            let t = (d - station.d) * c.dir;
            if t >= -35.5 && t <= 16.5 {
                for &x in &live {
                    suspension(b, d, x, if x > (left + right) / 2. { 1. } else { -1. }, 7.43, None);
                }
                return;
            }
        }
        if id == "141" {
            let t = (d - station.d) * c.dir + if c.line.code == "K1G" { 63. } else { 0. };
            if t <= 145. && rails.len() <= 2 {
                return;
            }
            if js::abs(t) <= 110. {
                open = false;
                // The outer side platform extends 9.16 m beyond road 1.
                if c.dir > 0. {
                    right = js::max(right, rails[0] + 9.85);
                } else {
                    left = js::min(left, rails[0] - 9.85);
                }
            }
            // At the transfer bridge and southern concourse, use the two
            // explicit roof fixings supplied by the yard instead of a portal.
            let bridge = js::abs(t + 21.6);
            if bridge <= 3.8 || t >= 123.4 && t <= 146. {
                if bridge < 0.001 || js::abs(t - 135.) < 0.001 {
                    for (i, &x) in rails.iter().enumerate() {
                        if bridge < 0.001 && i >= 8 {
                            continue;
                        }
                        suspension(b, d, x, (if i % 2 != 0 { 1. } else { -1. }) * c.dir, 6.18, None);
                    }
                }
                return;
            }
        }
    }
    if open && box_support(b, d, &live) {
        return;
    }
    let han = c.track.han.as_ref();
    let deck = han.is_some_and(|h| han_position(h, d) >= 0. && han_position(h, d) <= 1.);
    if let Some(han) = han {
        if js::abs(d - han.noryangjin) < 106. {
            // The outer mainline siding ends beside the disused seventh platform.
            // Clear its 1.79 m setback and 5.62 m deck in either travel direction.
            let x = if c.dir == 1. { live[live.len() - 1] + 8.25 } else { live[0] - 8.25 };
            if c.dir == 1. {
                right = x;
            } else {
                left = x;
            }
            let ground = js::min(-0.86, c.surface_level(d) - c.frame(d).y - 0.3);
            b.box_(Mat::CEMENT, d, x, (ground - 0.58) / 2., 0.81, -0.58 - ground, 0.91, 0x989992);
        }
    }
    if live.len() == 1 && c.track.sections.is_some() && shared_route(&c, d, 0.) {
        bracket(b, d, live[0], if c.dir == 1. { left } else { right }, kind, true);
        anchored(b, d, &live, [left, right], None);
        return;
    }
    if kind == SupportType::HanBank {
        // Each separate deck retains its own support line until the roads
        // converge. Never straddle the open space between the three formations.
        let mut i = 0;
        while i < live.len() {
            let mut j = i + 1;
            while j < live.len() && live[j] - live[j - 1] < 7.1 {
                j += 1;
            }
            let (lo, hi) = (live[i] - 2.94, live[j - 1] + 2.94);
            if j == i + 1 {
                bracket(b, d, live[i], if i == 0 { lo } else { hi }, kind, false);
            } else {
                portal(b, d, &live[i..j], lo, hi, kind, open, deck);
            }
            i = j;
        }
        return;
    }
    if open
        && live.len() == 2
        && right - left < 11.
        && own_masts(&c, d, kind)
        && !deck
    {
        bracket(b, d, live[0], left, kind, false);
        bracket(b, d, live[1], right, kind, false);
        anchored(b, d, &live, [left, right], None);
        return;
    }
    if !WEB_LOOK && open && live.len() == 1 && c.line.code == "K6" && kind == SupportType::Tube {
        // 옆 선로 때문에 밀려나지 않은 쪽에 세운다. 어느 쪽인지는 사진의 방향을 몰라 짐작이다.
        let post = if js::abs(left - live[0]) <= js::abs(right - live[0]) { left } else { right };
        bracket(b, d, live[0], post, kind, false);
        anchored(b, d, &live, [left, right], None);
        return;
    }
    if let Some(masts) = dowon_masts(&c, d, &live, [left, right]).filter(|_| open && !deck) {
        for [x, post] in masts {
            bracket(b, d, x, post, SupportType::Tube, false);
        }
        anchored(b, d, &live, [left, right], None);
        return;
    }
    if live.len() == 2 && gabled(&c, d) {
        return gable_support(b, d, &live);
    }
    portal(b, d, &live, left, right, kind, open, deck);
    anchored(b, d, &live, [left, right], Some(beam_level(&c, d, kind)));
}

/// 도원의 바로 밖에서는 네 선로를 한 문형이 넘지 않고, 선로마다 바깥에 외기둥이 선다(25512). 어디까지 그런지는 사진에 없어,
/// 벌어진 선로 사이에 기둥 둘이 들어가는 곳까지로 짐작했다. 돌려주는 것은 선로와 그 기둥의 자리다.
fn dowon_masts(c: &Course, d: f64, live: &[f64], [left, right]: [f64; 2]) -> Option<Vec<[f64; 2]>> {
    if WEB_LOOK || !c.line.code.starts_with("K1") || &*c.nearest(d).stop.code != "159" || live.len() < 3 {
        return None;
    }
    let wide = |i: usize| i + 1 < live.len() && live[i + 1] - live[i] > 6.4;
    if !(0..live.len()).any(wide) {
        return None;
    }
    let mut masts = vec![];
    for (i, &x) in live.iter().enumerate() {
        // 틈의 옆이나 맨 바깥에 자리가 있다. 셋이 붙어 있으면 가운데 선로의 자리가 없어 문형을 둔다.
        let before = if i == 0 { Some(left) } else { wide(i - 1).then_some(x - 2.41) };
        let after = if i + 1 == live.len() { Some(right) } else { wide(i).then_some(x + 2.41) };
        let post = if i * 2 < live.len() { before.or(after) } else { after.or(before) }?;
        let outer = post == left || post == right;
        if !outer && (road_beside(c, d, post).is_some() || mains_beside(c, d, post).is_some()) {
            return None;
        }
        masts.push([x, post]);
    }
    Some(masts)
}

/// Airport Railroad: one round beam in flanged lengths between round posts
/// that stand a little above it. Yeongjong 44823, 44844, 44845 and Geomam 42454.
fn flanged_portal(b: &Batch, d: f64, columns: &[f64], y: f64) {
    let mut posts = columns.to_vec();
    js::sort_by(&mut posts, |p, q| p - q);
    let r = 0.16;
    let round = |l: f64, h: f64, k: f64, color: u32| b.rod(Mat::BASE, b.coord(d, l, y), b.coord(d, h, y), k, color, 0.);
    for &x in &posts {
        b.box_(Mat::CEMENT, d, x, 0.096, 0.72, 0.99, 0.8, 0xb7b4a6);
        b.box_(Mat::BASE, d, x, 0.617, 0.5, 0.05, 0.5, SHADE);
        b.pole(Mat::STEEL, d, x, (y + 0.62 + 0.6) / 2., 0.15, y + 0.62 - 0.6, ZINC);
        b.pole(Mat::BASE, d, x, y + 0.63, 0.165, 0.03, SHADE);
        b.pole(Mat::BASE, d, x, y - 0.24, 0.2, 0.05, SHADE);
    }
    for pair in posts.windows(2) {
        let (l, h) = (pair[0], pair[1]);
        let n = js::max(2., js::round((h - l) / 4.6));
        round(l + 0.12, h - 0.12, r, ZINC);
        // Pairs of flanges, first beside the posts and then at every joint.
        for j in js::range_to(0., n) {
            let x = if j == 0. {
                l + 0.34
            } else if j == n {
                h - 0.34
            } else {
                l + (h - l) * j / n
            };
            for o in [-0.035, 0.035] {
                round(x + o - 0.012, x + o + 0.012, r + 0.075, SHADE);
            }
        }
    }
}

fn tube_columns(b: &Batch, d: f64, columns: &[f64], live: &[f64], top: f64, deck: bool) {
    for &x in columns {
        if deck {
            b.box_(Mat::BASE, d, x, 0.48, 0.56, 0.2, 0.6, SHADE);
        } else {
            b.box_(Mat::CEMENT, d, x, -0.02, 0.62, 0.93, 0.66, 0xa4a098);
        }
        b.place(&SHAPES.steel_pole, Mat::BASE, d, x, (top + 0.44) / 2., 0.32, top - 0.44, 0.32, 0xb6bdbe);
        // The plate looks at the nearest road, also in the middle of a yard.
        let near = live.iter().copied().min_by(|p, q| js::abs(p - x).total_cmp(&js::abs(q - x)));
        let track = if near.is_some_and(|r| r > x) { 1. } else { -1. };
        if deck || !mast_fittings(b, d, x, Mast::Portal, track) {
            b.box_(Mat::BASE, d, x, 0.48, 0.53, 0.077, 0.57, SHADE);
        }
    }
}

/// 빔의 아랫면. 사진에서는 위 수평관에서 1.4~1.9 m 위에 있다(26378, 24545, 26717, 26864). 위로 지나는 것을 표로 만든
/// 구간에서만 그 높이로 올리고, 다른 곳은 예전 높이를 지킨다.
fn beam_level(c: &Course, d: f64, kind: SupportType) -> f64 {
    if matches!(kind, SupportType::Crossbeam | SupportType::Low) && tall_beams(c, d) { 7.1 } else { 6.36 }
}
#[allow(clippy::too_many_arguments)]
fn portal(b: &Batch, d: f64, live: &[f64], left: f64, right: f64, kind: SupportType, open: bool, deck: bool) {
    use SupportType::*;
    let width = right - left;
    let level = beam_level(&b.course, d, kind);
    let mut columns = vec![left, right];
    let hung = drop_posts(&b.course, d);
    // 승강장 옆에서는 둥근 기둥이 지붕을 뚫고 올라가 빔을 받친다(24545, 24837, 25654, 26378).
    // 다른 역은 본 꼴대로 세운다.
    let look = if open || kind != Low { None } else { platform_columns(&b.course, d) };
    let round = look == Some(Tube);
    // Break up very wide yard portals only where a gap between tracks
    // leaves room for the intermediate footings. Never plant a mast on
    // an island platform.
    // 안양의 네 선로 사이에는 기둥이 하나 더 서고 그 기둥에서도 팔이 나온다(26864). 다른 역은 확인하지 못했다.
    let four = hung && &*b.course.nearest(d).stop.code == "P147";
    let (wide, room, apart) = if four { (18., 5.4, 7.) } else { (27., 7.2, 11.) };
    if open && width > wide {
        for i in 1..live.len() {
            if live[i] - live[i - 1] <= room {
                continue;
            }
            // The Gyeongbu roads run through the widest gaps.
            let Some(x) = mast_between(&b.course, d, live[i - 1], live[i]) else { continue };
            if columns.iter().all(|p| js::abs(x - p) > apart)
                && road_beside(&b.course, d, x).is_none()
                && !(b.course.line.shared && mains_beside(&b.course, d, x).is_some())
            {
                columns.push(x);
            }
        }
    }
    let metro = kind == Urban && width < 15.;
    let laced = matches!(kind, HanBank | Crossbeam | Gyeongin | Lattice) || look == Some(Lattice);
    let airport = b.course.line.code == "Ke";
    let pipe = tube_portal(&b.course, d);
    let depth = if airport {
        0.36
    } else if pipe {
        0.22
    } else if width > 21. {
        0.78
    } else if metro {
        0.338
    } else if laced {
        0.66
    } else {
        0.48
    };
    let top = level + depth;
    // Line 2 carries its wires on slim lattice posts, buff on Dangsan Bridge
    // and pale grey on the viaducts (PLDaffNcbQ0 18 s, SpviukGfpmQ 81 s).
    let line_two = (metro || kind == Lattice) && b.course.line.code.starts_with("K2");
    if airport {
        flanged_portal(b, d, &columns, level + depth / 2.);
    } else if pipe || kind == Tube || round {
        for &x in columns.iter().filter(|_| round && !deck) {
            let bottom = footing(&b.course, d, x, -0.81);
            b.box_(Mat::CEMENT, d, x, (bottom - 0.485) / 2., 0.62, -0.485 - bottom, 0.66, 0xa4a098);
        }
        tube_columns(b, d, &columns, live, if pipe { level + 1.05 } else { top + 0.35 }, deck);
    }
    let masts = if airport || pipe || kind == Tube || round { &[][..] } else { &columns[..] };
    let solid = !line_two && solid_columns(&b.course, d);
    for &x in masts {
        if solid {
            solid_mast(b, d, x, top + 0.45, deck, 0x767d80);
            continue;
        }
        if !line_two {
            mast(b, d, x, top + if laced && look.is_none() { 0.53 } else { 0.13 }, metro, deck, laced, ZINC, SHADE);
            mast_plates(b, d, x, laced, plate_side(&b.course, d, x, live));
            continue;
        }
        let tone = if deck && b.course.frame(d).x < 0. { 0xb5a88f } else { 0xc3c6c2 };
        mast(b, d, x, top + 0.13, false, deck, true, tone, tone);
        let near = live.iter().map(|r| js::abs(x - r)).fold(f64::INFINITY, js::min);
        if !deck && near > 2.9 {
            // Behind the wall it stands on a corbel at the edge of the slab.
            let s = js::sign(x - (left + right) / 2.);
            b.box_(Mat::CEMENT, d, x - s * 0.24, -0.86, 1.2, 0.94, 0.9, 0xb7b4a6);
        }
        b.box_(Mat::BASE, d, x - js::sign(x - (left + right) / 2.) * 0.19, 1.98, 0.02, 0.34, 0.46, 0xeae9e2);
    }
    if pipe {
        // One plain tube in collars, a little below the heads of the columns.
        let y = level + 0.11;
        b.rod(Mat::BASE, b.coord(d, left - 0.28, y), b.coord(d, right + 0.28, y), 0.11, 0xb6bdbe, 0.22);
        for &x in &columns {
            b.box_(Mat::BASE, d, x, y, 0.42, 0.34, 0.36, 0xb6bdbe);
        }
    } else if !airport {
        // 역의 버팀대는 빔 높이의 두 배쯤이다. 길이는 사진에서 눈으로 어림했다.
        let knee = if round && hung {
            [1.5, 1.1]
        } else if !WEB_LOOK && laced {
            // 아래 현이 전주 앞에서 낮게 꺾여 내려온다. 빔 높이에 견줘 어림했다(25078, 55385, 26864, 2534).
            [0.95, 0.5]
        } else {
            [0.78, 0.81]
        };
        headspan(b, d, left, right, level, depth, &columns, ZINC, knee);
    }
    let raised = overhead(&b.course, d, live.first().copied().unwrap_or(0.)).height > level;
    if open && raised && live.len() == 2 && arms_from_masts(&b.course, d) {
        for (x, post) in [(live[0], left), (live[1], right)] {
            mast_arm(b, d, &overhead(&b.course, d, x), post, level);
            feeder_frame(b, d, &[x], top);
        }
        return;
    }
    let at = |i: usize| live.get(i).copied().unwrap_or(f64::INFINITY);
    let middle = middle_roads(&b.course, d).map(|m| m.map(|x| live.iter().position(|r| js::abs(r - x) < 0.05)));
    // 가운데 두 선로가 이 빔에서도 이웃할 때.
    let middle = middle.and_then(|m| if let [Some(i), Some(j)] = m { (j == i + 1).then_some(i) } else { None });
    let alone = middle.filter(|_| middle_arms(&b.course, d));
    let pairs = if let Some(i) = alone {
        vec![[live[i], live[i + 1]]]
    } else if raised || kind == Gyeongin || hung || level > 6.4 {
        drop_pairs(live)
    } else {
        vec![]
    };
    let middle = middle.filter(|_| raised);
    if let Some(i) = middle {
        feeder_frames(b, d, &live[i..i + 2], top);
    }
    let framed = |i: usize| middle.is_some_and(|m| i == m || i == m + 1);
    let mut i = 0;
    while i < live.len() {
        let x = live[i];
        // Turn hangers away from one another where two running tracks converge.
        let before = x - if i > 0 { live[i - 1] } else { f64::NEG_INFINITY };
        let after = at(i + 1) - x;
        if pairs.iter().any(|p| p[0] == x) {
            double_cantilever(b, d, x, live[i + 1], level);
            if airport {
                let mid = (x + live[i + 1]) / 2.;
                tube(b, d, mid, level, mid, 4.45, 0.1, ZINC);
            }
            match [framed(i), framed(i + 1)] {
                _ if !raised => {}
                [false, false] => feeder_frames(b, d, &[x, live[i + 1]], top),
                own => (0..2).filter(|&k| !own[k]).for_each(|k| feeder_frame(b, d, &[live[i + k]], top)),
            }
            i += 2;
            continue;
        }
        let mut side = if x < (left + right) / 2. { -1. } else { 1. };
        if js::min(before, after) < 1.9 {
            side = if before < after { 1. } else { -1. };
        }
        let beside = alone.filter(|&m| i + 1 == m || i == m + 2);
        if let Some(m) = beside {
            side = if i < m { 1. } else { -1. };
        }
        // 역 밖에서는 옆 선로와의 가운데까지 팔을 늘인다.
        let next = if side < 0. { before } else { after };
        let edge = if beside.is_some() {
            Some(x + side * 1.75)
        } else if open {
            Some(x + side * js::min(2.22, next / 2.))
        } else {
            None
        };
        suspension(b, d, x, side, level, edge);
        if beside.is_some() {
            // 팔의 반대쪽에서 빔이 기둥을 버틴다. 자리는 19089에서 어림했다.
            let post = x + side * 1.63;
            b.rod(Mat::BASE, b.coord(d, post + side * 1.05, level + 0.04), b.coord(d, post + side * 0.06, level - 1.6), 0.035, SHADE, 0.07);
        }
        if raised && !framed(i) {
            feeder_frame(b, d, &[x], top);
        }
        i += 1;
    }
}

pub fn han_support(b: &Batch, d: f64, tracks: &[f64]) {
    let truss = han_position(b.course.track.han.as_ref().unwrap(), d) >= 0.45;
    // The two single-track bridges start on a common abutment. Until
    // they separate only the outside edges have room for a steel mast.
    let pairs: &[&[usize]] =
        if js::abs(tracks[1] - tracks[0]) < 6.4 { &[&[0, 1], &[2, 3], &[4, 5]] } else { &[&[0], &[1], &[2, 3], &[4, 5]] };
    for indices in pairs {
        let rails: Vec<f64> = indices.iter().map(|&i| tracks[i]).collect();
        let last = rails[rails.len() - 1];
        let center = (rails[0] + last) / 2.;
        let half = if indices[0] < 2 { 2.83 + js::abs(rails[0] - last) / 2. } else { 5.16 };
        if !truss {
            support(b, d, &rails, center - half, center + half);
            continue;
        }
        // Fasten the cross-arm to the two continuous upper chords instead
        // of creating a second row of free-standing portals inside the truss.
        let top = if rails.len() == 1 { 7.22 } else { 8.04 };
        b.box_(Mat::BASE, d, center, top - 0.19, half * 2., 0.16, 0.26, SHADE);
        for side in [-1., 1.] {
            let p = b.coord(d, center + side * half, top);
            let q = b.coord(d, center + side * (half - 1.24), 6.37);
            b.rod(Mat::BASE, p, q, 0.054, ZINC, 0.098);
            b.box_(Mat::BASE, d, center + side * (half - 1.24), (top + 6.34) / 2., 0.091, top - 6.34, 0.09, SHADE);
        }
        b.box_(Mat::BASE, d, center, 6.37, half * 2. - 1.9, 0.12, 0.21, ZINC);
        for x in rails {
            let side = if x < center { -1. } else { 1. };
            // The lower channel ends 0.95 m inside each truss. Keep both
            // attachment plates on it even at maximum contact-wire stagger.
            suspension(b, d, x, side, 6.37, Some(center + side * (half - 0.95)));
        }
    }
}
