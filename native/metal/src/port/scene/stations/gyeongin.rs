//! src/scene/stations/gyeongin.ts
use super::anyang_front::{anyang_front, anyang_store};
use super::baegun_cutting::baegun_cutting;
use super::bridge_hall::{deck_shell, flight_beneath, gates_at_both_ends, plan_deck_hall, plan_wide_hall, plan_under_hall};
use super::direction_boards::hang_guide;
use super::bucheon_front::{bucheon_north, bucheon_south};
use super::bupyeong_front::{bupyeong_north, bupyeong_south};
use super::dobongsan_shed::line7_shed;
use super::dobongsan_transfer::station_over;
use super::dongincheon::{dongincheon_north, draw_dongincheon};
use super::jije_front::jije_front;
use super::osandae_front::{self, osandae_front};
use super::uiwang_front::uiwang_front;
use super::seodongtan_front::seodongtan_front;
use super::{bongmyeong_front::bongmyeong_front, bugae_front::bugae_front, dangjeong_stairs::dangjeong_stairs, doksan_front::doksan_front, gaebong_front::{ROOM, gaebong_front}, geumcheon_front::geumcheon_front, gwanak_exit::gwanak_exit, hoeryong_stair::hoeryong_stair, hwaseo_stairs::hwaseo_stairs, jeongok_front::jeongok_front, namyeong_bridge::namyeong_bridge, nokcheon_north::nokcheon_north, nokcheon_south::nokcheon_south, onyang_front::onyang_front, seojeongri_front::seojeongri_front, seokgye_exit::seokgye_exit, seoksu_wings::seoksu_wings, singil_front::singil_front, songtan_front::songtan_front, sosa_front::sosa_front, wolgye_exit::wolgye_exit, yeoncheon_house::yeoncheon_house};
use super::{asan_front::asan_front, cheongsan_front::cheongsan_front};
use super::daebang_hall::daebang_hall;
use super::gwangundae_front::gwangundae_front;
use super::sema_roof;
use super::seryu_front::seryu_front;
use super::sinchang_front::sinchang_front;
use super::songnae_front::{songnae_deck, songnae_south};
use super::street_face::StreetFace;
use super::forecourt::{pylon, street};
use super::gasan_hall::{gasan_posts, gasan_street};
use super::gyeongin_halls::{Form, Hall, Roof, SLAB, Wall, beside_yard, form_of, gyeongin_form, middle, oryu_deck, shed};
use super::hall_front::{
    arcade, arch_front, barrel_stair, bowed_front, brow, bugae_porch, byeongjeom_front, curved_end, disc_sign, dongam_front, floating_roof,
    front_block, front_mouth, hall_front, hall_roof, jiksan_front, juan_bulge, juan_front, lift_tower, oriel, rising_end, swept_roof,
};
use super::escalators::escalators;
use super::moving_stairs::Side;
use super::hoegi_stair::{hoegi_piers, hoegi_stair};
use super::neighbour::hoegi_beside;
use super::line1_halls::{SILL, end_windows};
use super::onyang::{ONYANG_WIDTH, onyang_sides};
use super::{oryudong::oryu_dong, oryudong_front::oryudong_front};
use super::osan_centre::{draw_osan_centre, osan_front};
use super::platform_backs::{baebang_hall, bound, bucheon_tiles, jemulpo_ceiling, paving_pattern, platform_back, stone_dado};
use super::platform_furniture::{
    basket_stop, island_room, phone_stop, platform_shop, post_phone, room_stop, shop_of, vending_pair, vending_stop,
    wall_seats,
};
use super::pyeongtaek_front::pyeongtaek_front;
use super::suwon_front::{suwon_east, suwon_west};
use super::under_station::under_station;
use crate::course::{Course, Platform};
use crate::geom::Vector3;
use crate::scene::props::placing::platform::{Column, Columns, Edges, along, away, cameras, end_gate, end_steps, front, machine_row_along, row_reach, seats, uneven, vending};
use crate::js;
use crate::scene::props::placing::platform::stalls::stall_bay;
use crate::material::{Mat, WEB_LOOK, mat};
use crate::scene::board_sizes::hang_board;
use crate::scene::track_boards::{hang_track_boards, has_boards};
use crate::scene::catenary::{FLIGHT_ROOM, support, support_beside, supports_on, suspension};
use crate::scene::concourse::{self, DOOR_HEAD, door_span};
use crate::scene::subway_entrances::entrances;
use crate::scene::wayside::cross_section;
use crate::scene::gaehwa;
use crate::scene::geometry::*;
use crate::scene::open_concrete;
use crate::scene::open_station::{Apron, catenary_beside, lay_deck, off_stairs, overpass, stairs, unlisted, well_centre, window_wall};
use crate::scene::other_lines::stop_level;
use crate::scene::platform_access::{below_concourse, boarded, served, stairs_way};
use crate::scene::platform_details::{PlatformDetails, platform_details};
use crate::scene::platform_finish::{self, ROOF_DECK};
use crate::scene::signs::Signs;
use crate::scene::split_side::closed_face;
use crate::scene::station_survey::{Lights, Survey, station_survey};
use crate::scene::turnout::platform_end;
use crate::scene::verge::verge_land;
use crate::scene::way::{gap_at, siding_at};
use crate::seoul::network::published_rail;

const FRONT_PANEL: Mat = mat("front-panel");
const CABLE_TRAY: Mat = mat("cable-tray");

/// Colours of one platform. Its own observations go before the station's.
#[derive(Clone, Copy)]
struct Look {
    round: bool,
    lit_strips: bool,
    post: Option<u32>,
    base: Option<u32>,
    band: Option<u32>,
    tile: Option<u32>,
    bench: Option<u32>,
    beam: Option<u32>,
    ceiling: Option<u32>,
    fascia: Option<u32>,
    base_height: Option<f64>,
}
fn look(route: &str, id: &str, dir: f64, beam: Option<u32>) -> Look {
    let (common, own) = (station_survey(route, id), platform_details(route, id, dir));
    if id == "P167" && !WEB_LOOK {
        // Pale violet with a darker foot up to the arms of a person (#33433, #5971, #5963).
        let same = look_of(id, &common, &own, beam);
        return Look { post: Some(0x9b93d6), base: Some(0x5f57b8), base_height: Some(1.2), ..same };
    }
    look_of(id, &common, &own, beam)
}
fn look_of(id: &str, common: &Survey, own: &PlatformDetails, beam: Option<u32>) -> Look {
    Look {
        round: match id {
            // Round at Jiksan (#33433, #5971) and Tangjeong (#45430), steel boxes at Asan (#33426).
            "P167" | "P173" if !WEB_LOOK => true,
            "P172" if !WEB_LOOK => false,
            // Green H-shaped steel at Hoeryong, a pipe in its hollow (#46618, #542).
            "111" if !WEB_LOOK => false,
            _ => own.round.or(common.round) == Some(true),
        },
        lit_strips: own.lights.or(common.lights) == Some(Lights::Line),
        post: own.post_color.or(beam).or(common.post_color),
        base: own.base.or(common.base),
        band: own.band.or(common.band),
        tile: own.tile.or(common.tile),
        bench: own.bench,
        beam: own.beam.or(beam).or(common.beam),
        ceiling: own.ceiling.or(common.ceiling),
        fascia: common.fascia,
        base_height: own.base_height,
    }
}

// Gaebong (commons 20240914) and Singil (20230711): two rows of posts carry
// lengthwise girders, a low gable between them and wings which rise towards
// the trains. Juan (20250703) and Dowon have bowed sheets on the same frame.
const VALLEY: f64 = 4.52;
/// Section of a canopy: the row of posts and the edge, from its middle.
#[derive(Clone, Copy)]
struct Section {
    roof: Roof,
    r: f64,
    reach: f64,
    /// Half the opening over a flight between two sheets on one row of posts.
    aside: f64,
}
impl Section {
    /// Seonghwan (#24528) and Geumcheon-gu Office (#279): wings of a single girder.
    fn single(&self) -> bool {
        matches!(self.roof, Roof::Wing | Roof::Gull)
    }
    fn height(&self, u: f64) -> f64 {
        let &Section { roof, r, reach, .. } = self;
        let q = js::abs(u);
        if self.single() {
            let t = js::max(0., (q - r) / (reach - r));
            return VALLEY + if roof == Roof::Wing { 0.62 * t } else { 0.84 * js::sin(t * 1.85) };
        }
        // Yeoncheon (#18737, #4423).
        if roof == Roof::Dish {
            return if q < r { VALLEY - 0.22 + 0.54 * js::max(0., q / r - 0.5) } else { VALLEY + 0.05 + 0.72 * (q - r) / (reach - r) };
        }
        let fold = roof == Roof::Fold;
        if q < r {
            return VALLEY + if fold { 0.86 * (1. - q / r) } else { 0.98 * (1. - js::pow(q / r, 2.)) };
        }
        let t = (q - r) / (reach - r);
        VALLEY + if fold { 0.6 * t } else { 0.68 * js::sin(t * HALF) }
    }
}

/// Their arms rise straight from the girder, without struts from the posts.
fn plain_arms(code: &str) -> bool {
    matches!(code, "111" | "113" | "137" | "145" | "146" | "147" | "151" | "P170" | "P171" | "P174" | "P177")
}

type Span = [f64; 2];
// Soyosan (#499, #502), Cheongsan (#2156, #2159) and Tangjeong (#5849): grey
// steel from a row of posts beside the glazed wall, open at the platform doors. Heights estimated.
const LEAN_WALL: f64 = 5.;
const LEAN_EDGE: f64 = 5.5;
// Daebang (#26718, #2933): blue sheets rise from the beam over the windows to
// one row of posts near the doors. Only its two outer platforms have them.
const DAEBANG_WALL: f64 = 4.62;
const DAEBANG_POST: f64 = 1.65;
// Nokcheon (#26746, #37156, #37157): green steel on one row of posts in the middle of the
// platform, open over the tracks. Heights estimated.
const NOKCHEON_WALL: f64 = 4.35;
/// Height at the wall and the rise to the edge.
fn lean_levels(code: &str) -> [f64; 2] {
    match code {
        "137" => [DAEBANG_WALL, 0.8],
        "117" => [NOKCHEON_WALL, 1.2],
        _ => [LEAN_WALL, LEAN_EDGE - LEAN_WALL],
    }
}
/// 녹천에서 지붕의 끝 `edge`에서 두 선로의 가운데까지 오르는 보. 물매는 26746에서 어림했다.
fn nokcheon_gable(b: &Batch, d: f64, edge: f64, steel: u32) {
    let ([low, rise], middle) = (lean_levels("117"), gap_at(&b.course, d) / 2.);
    let (eave, slope) = (low + rise - 0.14, if WEB_LOOK { 0.2 } else { 0.4 });
    b.rod(Mat::PAINT, b.coord(d, edge, eave), b.coord(d, middle, eave + slope * js::abs(middle - edge)), 0.05, steel, 0.24);
}
/// 전선을 드는 자리의 두 보. 용마루 보의 아랫면 높이를 돌려준다. 5283에서 용마루의 급전선 기둥과 그 밑의 내린 기둥이 보인다.
pub fn nokcheon_support(b: &Batch, d: f64, edge: f64) -> f64 {
    let (gap, [low, rise]) = (gap_at(&b.course, d), lean_levels("117"));
    let steel = look("K1", "117", 0., None).beam.unwrap_or(0x706b73);
    let out = js::sign(gap) * (edge - 0.42);
    for x in [-out, gap + out] {
        nokcheon_gable(b, d, x, steel);
    }
    low + rise - 0.14 + 0.4 * (js::abs(gap) / 2. + edge - 0.42) - 0.12
}
/// `holes` are left open for the heads of people on the stairs in the middle.
fn lean(b: &Batch, [a, z]: Span, x: f64, w: f64, s: f64, look: &Look, holes: &[Span]) {
    let wall = x + s * (w / 2. + 0.02);
    let edge = x - s * (w / 2. + 0.42);
    let run = w + 0.44;
    let daebang = b.course.nearest((a + z) / 2.).stop.code == "137";
    let nokcheon = b.course.nearest((a + z) / 2.).stop.code == "117";
    let [low, rise] = lean_levels(&b.course.nearest((a + z) / 2.).stop.code);
    let y = |u: f64| low + rise * js::abs(u - wall) / run;
    let beams = if daebang {
        [(x - s * (w / 2. - DAEBANG_POST), 0.34), (x - s * 0.4 + s * 1.6, 0.12), (x - s * 1.9 + s * 1.7, 0.12)]
    } else if nokcheon {
        // Clear of the opening over the stairs.
        [(x + s * (BESIDE + 0.1), 0.2), (x - s * (BESIDE + 0.1), 0.2), (wall - s * 0.3, 0.12)]
    } else {
        [(wall - s * 0.95, 0.34), (x - s * 0.4, 0.12), (x - s * 1.9, 0.12)]
    };
    let steel = look.beam.unwrap_or(0x706b73);
    let ends = if s < 0. { [wall, edge] } else { [edge, wall] };
    let sweep = |key: Mat, points: &[ProfilePoint], color: u32| b.sweep(key, a, z, points, color, 1., 6.);
    let sheets = |p: f64, q: f64, ends: [f64; 2]| {
        b.sweep(ROOF_DECK, p, q, &ends.map(|u| P3(u, y(u) + 0.05, 2.2)), look.ceiling.unwrap_or(0x5d5a60), 0.8, 6.);
        b.sweep(open_concrete::roof(b), p, q, &ends.map(|u| P(u, y(u) + 0.14)), 0x8b9094, 1., 6.);
    };
    for [p, q] in clear([a, z], holes) {
        sheets(p, q, ends);
    }
    for &[p, q] in holes {
        let (p, q) = (js::max(a, p), js::min(z, q));
        if q - p > 0.1 {
            sheets(p, q, [ends[0], x - BESIDE]);
            sheets(p, q, [x + BESIDE, ends[1]]);
        }
    }
    for (u, h) in beams {
        sweep(Mat::PAINT, &[P(u - 0.06, y(u) + 0.03), P(u - 0.06, y(u) - h), P(u + 0.06, y(u) - h), P(u + 0.06, y(u) + 0.03)], steel);
    }
    let fascia =
        [P(edge - 0.03, y(edge) - 0.16), P(edge + 0.03, y(edge) - 0.16), P(edge + 0.03, y(edge) + 0.2), P(edge - 0.03, y(edge) + 0.2)];
    sweep(Mat::PAINT, &fascia, look.fascia.unwrap_or(if daebang { 0x3873a5 } else { 0x9da1a3 }));
    if b.course.nearest((a + z) / 2.).stop.code == "P173" {
        // Tangjeong (#984, #5327): deep white panels along the track side.
        let q = edge + s * 0.44;
        let h = y(q);
        sweep(Mat::BASE, &[P(q - 0.05, h - 0.9), P(q - 0.05, h), P(q + 0.05, h), P(q + 0.05, h - 0.9), P(q - 0.05, h - 0.9)], 0xdfe1df);
        for o in [0.3, 0.6] {
            sweep(Mat::BASE, &[P(q + s * 0.054, h - o - 0.006), P(q + s * 0.054, h - o + 0.006)], 0x9da09e);
        }
        for d in js::upto(a + 3.6, z - 1., 9.6) {
            b.box_(Mat::LAMP, d, q + s * 0.12, h - 0.35, 0.1, 0.16, 0.3, 0xe8eef4);
        }
    }
    let n = js::max(1., js::round((z - a) / 4.8));
    for i in js::range_to(0., n) {
        let d = if i == 0. {
            a + 0.2
        } else if i == n {
            z - 0.2
        } else {
            a + i * (z - a) / n
        };
        let rafter = |u: f64, v: f64| b.rod(Mat::PAINT, b.coord(d, u, y(u) - 0.14), b.coord(d, v, y(v) - 0.14), 0.05, steel, 0.28);
        if holes.iter().any(|&[p, q]| d > p && d < q) {
            rafter(wall, x + s * BESIDE);
            rafter(x - s * BESIDE, edge);
        } else {
            rafter(wall, edge);
        }
        // Every second frame goes on over the tracks and meets the one of the other platform
        // in a ridge (#26746, #5283). The distance between them is estimated.
        if nokcheon && i % 2. == 1. {
            nokcheon_gable(b, d, edge, steel);
        }
    }
    let tube = x - s * 0.9;
    let level = y(tube) - 0.36;
    for d in js::upto(a + 1.8, z - 1.3, 3.4) {
        b.box_(Mat::LAMP, d, tube, level, 0.12, 0.045, 1.2, TUBE);
    }
    let holder =
        [P(tube - 0.075, level + 0.03), P(tube - 0.075, level + 0.09), P(tube + 0.075, level + 0.09), P(tube + 0.075, level + 0.03)];
    sweep(Mat::STEEL, &holder, 0x8d9391);
}
fn span(p: f64, q: f64) -> Span {
    [js::min(p, q), js::max(p, q)]
}
/// How far the sheets end short of the platforms.
const SKY: f64 = 8.;
/// Where the shelter of a station begins and ends, for the rain and the snow. The
/// buildings over the tracks go on over some of the open ends. The web takes the
/// length of the train.
pub fn roof_ends(c: &Course, st: &Platform) -> Span {
    if WEB_LOOK {
        return [st.d - st.half, st.d + st.half];
    }
    let [a, z] = [-1., 1.].map(|side| platform_end(c, st, side));
    if c.line.code == "K9" && st.stop.code == "901" {
        let open = st.d + c.dir * gaehwa::SHELTER[1];
        return if c.dir > 0. { [a, open] } else { [open, z] };
    }
    let Some(form) = gyeongin_form(c, st).filter(|form| !form.covers()) else { return [a, z] };
    let [mut from, mut to] = [a + SKY, z - SKY];
    let deck = (&*st.stop.code == "144").then_some([oryu_deck::FROM, oryu_deck::TO]);
    let halls = [form.hall.as_ref(), form.second.as_ref()].into_iter().flatten().map(|hall| [hall.from, hall.to]);
    for [p, q] in halls.chain(deck).map(|[p, q]| span(st.d + c.dir * p, st.d + c.dir * q)) {
        if p < from && q > from {
            from = js::max(a, p);
        }
        if p < to && q > to {
            to = js::min(z, q);
        }
    }
    [from, to]
}
/// Pieces of a span which remain outside the given openings.
fn clear([a, z]: Span, holes: &[Span]) -> Vec<Span> {
    let mut out = vec![];
    let mut from = a;
    let mut holes = holes.to_vec();
    js::sort_by(&mut holes, |x, y| x[0] - y[0]);
    for [p, q] in holes {
        if q <= from || p >= z {
            continue;
        }
        if p - from > 0.4 {
            out.push([from, p]);
        }
        from = js::max(from, q);
    }
    if z - from > 0.4 {
        out.push([from, z]);
    }
    out
}

const TUBE: u32 = 0xdce8f9;
const FLIGHT: f64 = 14.4;
const RISER: f64 = 0.163;
/// Half the room for a flight and its glazed cover in a canopy on one row of
/// posts, and the share of the climb that needs it.
const BESIDE: f64 = 1.4;
const OPEN: f64 = 0.9;
/// What stands over a flight up to the concourse.
#[derive(Clone, Copy, PartialEq)]
enum Cover {
    Flat,
    /// Panes bent over hoops.
    Barrel(u32),
    None,
}
/// Where the hoops of a barrel spring from.
const SPRING: f64 = 1.75;
impl Cover {
    /// `up` is above 0 where one climbs towards Incheon.
    fn of(code: &str, up: f64) -> Self {
        match code {
            _ if WEB_LOOK => Self::Flat,
            // Onsu (#26754) and Bucheon (#29191): broad open stairs.
            "145" | "148" => Self::None,
            // Bugae (#45606, #4329). The other end has escalators.
            "151" if up > 0. => Self::Barrel(0x8fa3a6),
            // Baegun (#25516), Ganseok (#20488) and Jemulpo (#18746).
            "153" => Self::Barrel(0x7fc4a4),
            // Jungdong (#29188, #29189, #35846).
            "149" => Self::Barrel(0x9dbfc4),
            "155" => Self::Barrel(0xb9d8c4),
            "158" => Self::Barrel(0x6fbf9c),
            _ => Self::Flat,
        }
    }
}
/// Width of the flights up to the hall on a platform `w` wide. The broad ones are estimates
/// from people on them: Onsu (#26754), Bucheon (#29191), Jungdong (#29188, #29189), Bugae
/// (#45606) and Ganseok (#20488). `r` is the place of the posts of a double row.
fn flight_width(code: &str, w: f64, r: Option<f64>) -> f64 {
    let want: f64 = match code {
        _ if WEB_LOOK => STEPS,
        "145" | "148" => 3.8,
        "149" | "151" | "155" => 3.,
        _ => STEPS,
    };
    // A way of more than a metre stays free on both sides.
    js::max(STEPS, js::min(want, r.map_or(w - 3.4, |r| 2. * r - 0.5)))
}
const STEPS: f64 = 2.14;
/// From the middle of the platforms of Gasan Digital Complex to the ends with one row of posts.
const LONE: f64 = 62.;
// Up to the concourse. The last tread meets the wall of the hall, and the
// glazed cover begins where the climb would reach the gable.
/// `start`: where along the climb the cover begins. `beneath`: 건물 밑에서 바닥의 구멍으로 오르는 계단이라 덮개가 없고, 표지가
/// 지붕이 아니라 건물의 밑면에 매달린다.
#[allow(clippy::too_many_arguments)]
fn hall_stairs(b: &Batch, x: f64, w: f64, f: f64, at: f64, s: f64, start: f64, labels: &Signs, paint: u32, beneath: bool) {
    let top = SLAB + 1.16;
    let n = js::ceil((top - f) / RISER);
    let pitch = FLIGHT / n;
    // Onsu (#26754) has pale stone.
    let stone = if b.course.nearest(at).stop.code == "145" { 0xe4e0d6 } else { 0x959491 };
    let foot = at - s * FLIGHT;
    for j in js::upto(0., n, 1.) {
        let d = foot + s * (j + 0.5) * pitch;
        let h = (j + 1.) * (top - f) / n;
        b.box_(Mat::CEMENT, d, x, f + h / 2., w, h, pitch + 0.006, stone);
        b.box_(Mat::STEEL, d - s * pitch * 0.41, x, f + h, w, 0.018, 0.057, 0xcdc9bf);
    }
    let point = |t: f64, q: f64, h: f64| b.coord(foot + s * FLIGHT * t, x + q, f + (top - f) * t + h);
    let cover = if beneath { Cover::None } else { Cover::of(&b.course.nearest(at).stop.code, s * b.course.dir) };
    let lift = if matches!(cover, Cover::Barrel(_)) { SPRING } else { 2.56 };
    for k in [-1., 1.] {
        let q = k * (w / 2. + 0.09);
        b.rod(Mat::STEEL, point(0., q - k * 0.09, 0.93), point(1., q - k * 0.09, 0.93), 0.034, 0xc7c9c5, 0.);
        b.quad(Mat::BASE, point(0., q, 0.), point(1., q, 0.), point(1., q, 0.62), point(0., q, 0.62), 0xd3cdbf, 1.2);
        if cover == Cover::None {
            continue;
        }
        b.quad(Mat::GLASS, point(start, q, 0.62), point(1., q, 0.62), point(1., q, lift), point(start, q, lift), 0x9fd0c6, 1.);
        b.rod(Mat::PAINT, point(start, q, lift), point(1., q, lift), 0.06, paint, 0.13);
        for i in [0., 1., 2., 3., 4.] {
            let t = start + (1. - start) * i / 4.;
            b.rod(Mat::PAINT, point(t, q, 0.62), point(t, q, lift), 0.045, paint, 0.09);
        }
    }
    if !WEB_LOOK {
        stair_cladding(b, [foot, x, f], s, w / 2. + 0.09, top);
    }
    let e = w / 2. + 0.24;
    match cover {
        Cover::Flat => {
            let cover = lift + 0.1;
            b.quad(Mat::BASE, point(start, -e, cover), point(1., -e, cover), point(1., e, cover), point(start, e, cover), 0x7f8c90, 1.);
        }
        Cover::Barrel(pane) => {
            let e = w / 2. + 0.09;
            let ring = |i: f64| [e * js::cos(PI * i / 10.), lift + e * js::sin(PI * i / 10.)];
            for i in js::range(0., 10.) {
                let ([q, h], [u, v]) = (ring(i), ring(i + 1.));
                b.quad(Mat::GLASS, point(start, q, h), point(1., q, h), point(1., u, v), point(start, u, v), pane, 1.);
                for j in js::through(0., 6., 1.) {
                    let t = start + (1. - start) * j / 6.;
                    b.rod(Mat::PAINT, point(t, q, h), point(t, u, v), 0.035, paint, 0.);
                }
            }
        }
        Cover::None => {}
    }
    b.box_(Mat::BASE, foot - s * 0.62, x, f + 2.41, 2.35, 0.601, 0.174, 0x162434);
    b.face(labels.exit, foot - s * 0.72, x, f + 2.41, 2.29, 0.55, if s == 1. { 0. } else { PI }, WHITE, 0.);
    let hung = if beneath { SLAB } else { VALLEY };
    for k in [-1., 1.] {
        b.box_(Mat::STEEL, foot - s * 0.62, x + k * 0.8, (hung + f + 2.71) / 2., 0.048, hung - f - 2.71, 0.048, 0x899393);
    }
    b.box_(Mat::BUMPS, foot - s * 0.55, x, f + 0.0105, w, 0.024, 0.33, WHITE);
}

/// Boards below the parapets of a flight and a panelled wall with the door of a
/// store room behind its head, where the solid steps would show bare cement.
/// The common model of these stations; the door is an estimate.
fn stair_cladding(b: &Batch, [foot, x, f]: [f64; 3], s: f64, half: f64, top: f64) {
    const BOARD: u32 = 0xd3cdbf;
    const SEAM: u32 = 0xa7a296;
    for k in [-1., 1.] {
        let at = |t: f64, y: f64| b.coord(foot + s * FLIGHT * t, x + k * half, y);
        // Two triangles over the wedge, facing both ways.
        for [t, u] in [[0., 1.], [1., 0.]] {
            b.quad(Mat::BASE, at(1., top), at(t, f), at(0.5, f), at(u, f), BOARD, 1.2);
        }
    }
    let back = foot + s * (FLIGHT + 0.03);
    let face = back + s * 0.036;
    b.box_(Mat::BASE, back, x, (f + SLAB) / 2., 2. * half + 0.04, SLAB - f, 0.06, BOARD);
    for y in js::upto(f + 1.1, SLAB, 1.1) {
        b.box_(Mat::BASE, face, x, y, 2. * half, 0.014, 0.012, SEAM);
    }
    b.box_(Mat::BASE, face, x, f + 0.07, 2. * half + 0.04, 0.14, 0.02, 0x55585a);
    b.box_(Mat::PAINT, face, x, f + 1.05, 1., 2.1, 0.03, 0x8d9496);
    b.box_(Mat::PAINT, face + s * 0.012, x, f + 1.03, 0.88, 2., 0.03, 0xb4babb);
    b.box_(Mat::STEEL, face + s * 0.05, x + 0.34, f + 1., 0.12, 0.03, 0.04, 0xc7c9c5);
}

/// Top of the sheets over a platform, blue at most stations. Pale grey at
/// Dobongsan since the renewal (#19486, #19455; still blue in #1500 of 2014).
/// Geumcheon-gu Office keeps blue sheets on both sides of the hall and rusty
/// brown ones further out (#19471, #20582). The 70 m are an estimate.
fn roof_paint(b: &Batch, [p, q]: Span) -> Vec<(Span, u32)> {
    const BLUE: u32 = 0x6f9fbd;
    let at = b.course.nearest((p + q) / 2.);
    match &*at.stop.code {
        "113" if !WEB_LOOK => vec![([p, q], 0xc3c8ca)],
        "P144" if !WEB_LOOK => {
            let (u, v) = (at.d - 70., at.d + 70.);
            [([p, js::min(q, u)], 0xa67a64), ([js::max(p, u), js::min(q, v)], BLUE), ([js::max(p, v), q], 0xa67a64)]
                .into_iter()
                .filter(|([p, q], _)| q - p > 0.01)
                .collect()
        }
        _ => vec![([p, q], BLUE)],
    }
}
/// Light boards around the opening of the sheets over the stairs, where the cut
/// members and tubes would show their ends.
fn opening_trim(b: &Batch, [p, q]: Span, x: f64, section: &Section) {
    let r = section.r;
    let y = |u: f64| section.height(u);
    for d in [p, q] {
        for i in js::range(0., 8.) {
            let [u, v] = [i, i + 1.].map(|k| -r + 2. * r * k / 8.);
            let at = |o: f64, u: f64, h: f64| b.coord(d + o, x + u, y(u) + h);
            // Each side of the board faces its own way.
            b.quad(Mat::PAINT, at(-0.03, u, -0.24), at(-0.03, v, -0.24), at(-0.03, v, 0.16), at(-0.03, u, 0.16), TRIM, 1.);
            b.quad(Mat::PAINT, at(0.03, v, -0.24), at(0.03, u, -0.24), at(0.03, u, 0.16), at(0.03, v, 0.16), TRIM, 1.);
            b.quad(Mat::PAINT, at(-0.03, v, -0.24), at(-0.03, u, -0.24), at(0.03, u, -0.24), at(0.03, v, -0.24), TRIM, 1.);
        }
    }
    for s in [-1., 1.] {
        let u = x + s * (r - 0.16);
        let (low, high) = (VALLEY - 0.24, y(r - 0.16) + 0.16);
        let board = [P(u - 0.03, high), P(u - 0.03, low), P(u + 0.03, low), P(u + 0.03, high)];
        b.sweep(Mat::PAINT, p, q, &board, TRIM, 1., 6.);
    }
}
const TRIM: u32 = 0xd6d9d5;

fn canopy(b: &Batch, [a, z]: Span, x: f64, form: &Form, section: Section, look: &Look, holes: &[Span]) {
    let Section { roof, r, reach, aside: opening } = section;
    let y = |u: f64| section.height(u);
    let steel = look.beam.unwrap_or(0xa9b1ac);
    let under = look.ceiling.unwrap_or(0x59636a);
    // The underside receives light from the floor, which the renderer omits.
    let glow = 2.5;
    let alone = section.single();
    let inner = match roof {
        _ if alone => vec![-r, r],
        Roof::Fold => vec![-r, 0., r],
        _ => vec![-r, -r * 0.66, -r * 0.33, 0., r * 0.33, r * 0.66, r],
    };
    let outer = match roof {
        Roof::Gull => [0., 0.22, 0.45, 0.72, 1.].map(|t| r + (reach - r) * t).to_vec(),
        Roof::Arch => vec![r, r + (reach - r) * 0.4, reach],
        _ => vec![r, reach],
    };
    let sweep = |key: Mat, p: f64, q: f64, points: &[ProfilePoint], color: u32| b.sweep(key, p, q, points, color, 1., 6.);
    let skin = |p: f64, q: f64, us: &[f64]| {
        let line = |h: f64, k: f64| us.iter().map(|&u| P3(x + u, y(u) + h, k)).collect::<Vec<_>>();
        // Ribs of the folded sheets run down the slope, as in every photograph.
        b.sweep(ROOF_DECK, p, q, &line(0.05, glow), under, 0.8, 6.);
        for ([p, q], paint) in roof_paint(b, [p, q]) {
            sweep(open_concrete::roof(b), p, q, &line(0.13, 1.), paint);
        }
    };
    // Member below the sheets at `u`, `w` wide and `h` deep.
    let purlin = |p: f64, q: f64, u: f64, top: f64, w: f64, depth: f64| {
        let (l, r) = (x + u - w, x + u + w);
        sweep(Mat::PAINT, p, q, &[P(l, y(u) + top), P(l, y(u) - depth), P(r, y(u) - depth), P(r, y(u) + top)], steel);
    };
    for [p, q] in clear([a, z], holes) {
        if let Some(skylight) = form.skylight {
            let fold = roof == Roof::Fold;
            if fold {
                skin(p, q, &[-r, -0.55]);
                skin(p, q, &[0.55, r]);
            } else {
                let l = inner.iter().position(|u| *u >= 0.).unwrap();
                skin(p, q, &inner[..l]);
                skin(p, q, &inner[l + 1..]);
            }
            let c = if fold { 0.55 } else { r * 0.33 };
            // Daylight through milky sheets, carried on glazing bars.
            sweep(Mat::BASE, p, q, &[P3(x - c, y(c) + 0.1, 3.4), P3(x, y(0.) + 0.1, 3.4), P3(x + c, y(c) + 0.1, 3.4)], skylight);
            for d in js::upto(p + 0.6, q - 0.3, 1.2) {
                for s in [-1., 1.] {
                    b.rod(Mat::PAINT, b.coord(d, x + s * c, y(c) + 0.06), b.coord(d, x, y(0.) + 0.06), 0.03, steel, 0.);
                }
            }
        } else {
            skin(p, q, &inner);
        }
        if alone {
            continue;
        }
        // Purlins follow the sheets. The ridge member is deeper.
        sweep(
            Mat::PAINT,
            p,
            q,
            &[P(x - 0.07, y(0.) + 0.05), P(x - 0.07, y(0.) - 0.17), P(x + 0.07, y(0.) - 0.17), P(x + 0.07, y(0.) + 0.05)],
            steel,
        );
        for u in [-r * 0.5, r * 0.5] {
            purlin(p, q, u, 0.03, 0.04, 0.08);
        }
    }
    let fascia = look.fascia.unwrap_or(0x3873a5);
    // Fascia board across the end of a sheet.
    let gable = |d: f64, u: f64, v: f64| {
        let at = |u: f64, h: f64| b.coord(d, x + u, y(u) + h);
        b.quad(Mat::PAINT, at(u, -0.12), at(v, -0.12), at(v, 0.23), at(u, 0.23), fascia, 1.);
    };
    // Over a flight the sheets on one row of posts leave the middle open. Two
    // rows have only the sheets between them there.
    let whole = if alone { clear([a, z], holes) } else { vec![[a, z]] };
    let cut: Vec<Span> = holes.iter().filter(|_| alone).map(|[p, q]| [js::max(*p, a), js::min(*q, z)]).filter(|[p, q]| q - p > 0.01).collect();
    let aside = |us: &[f64]| [&[opening][..], &us.iter().copied().filter(|u| *u > opening + 0.01).collect::<Vec<_>>()].concat();
    for s in [-1., 1.] {
        let line: Vec<f64> = outer.iter().map(|u| s * u).collect();
        for &[p, q] in &whole {
            skin(p, q, &line);
        }
        for &[p, q] in &cut {
            skin(p, q, &aside(&outer).iter().map(|u| s * u).collect::<Vec<_>>());
            purlin(p, q, s * (opening + 0.05), 0.03, 0.05, 0.16);
        }
        if let Some(patch) = form.patch {
            let us = &line[1..line.len() - 1];
            for d in js::upto(a + 4.8, z - 3., 9.6).filter(|d| !cut.iter().any(|[p, q]| d + 1.45 > *p && d - 1.45 < *q)) {
                let points = |h: f64, k: f64| us.iter().map(|&u| P3(x + u, y(u) + h, k)).collect::<Vec<_>>();
                sweep(Mat::BASE, d - 1.45, d + 1.45, &points(0.035, 3.), patch);
                sweep(Mat::BASE, d - 1.45, d + 1.45, &points(0.145, 1.), patch);
            }
        }
        let g = if alone { x } else { x + s * r };
        let e = x + s * reach;
        let m = (r + reach) / 2.;
        // Girder over the posts, with its lower flange visible from the platform.
        if !alone || s > 0. {
            let girder = [
                P(g - 0.05, VALLEY + 0.05),
                P(g - 0.05, VALLEY - 0.27),
                P(g - 0.12, VALLEY - 0.27),
                P(g - 0.12, VALLEY - 0.32),
                P(g + 0.12, VALLEY - 0.32),
                P(g + 0.12, VALLEY - 0.27),
                P(g + 0.05, VALLEY - 0.27),
                P(g + 0.05, VALLEY + 0.05),
            ];
            for &[p, q] in &whole {
                sweep(Mat::PAINT, p, q, &girder, steel);
            }
        }
        let (l, h) = (x + s * m, y(m));
        sweep(Mat::PAINT, a, z, &[P(l - 0.04, h + 0.03), P(l - 0.04, h - 0.08), P(l + 0.04, h - 0.08), P(l + 0.04, h + 0.03)], steel);
        let h = y(reach);
        sweep(Mat::PAINT, a, z, &[P(e - s * 0.05, h - 0.12), P(e, h - 0.12), P(e, h + 0.23), P(e - s * 0.05, h + 0.23)], fascia);
        // Perforated cable tray and the row of tubes beside it.
        let tray = x + s * (r + 0.42);
        let t = if alone { 0.06 } else { 0.13 };
        let trough = [P(tray - t, VALLEY - 0.05), P(tray - t, VALLEY - 0.16), P(tray + t, VALLEY - 0.16), P(tray + t, VALLEY - 0.05)];
        if alone {
            for &[p, q] in &whole {
                sweep(Mat::PAINT, p, q, &trough, 0x8f9691);
            }
        } else {
            b.sweep(CABLE_TRAY, a, z, &trough, 0xb9ae97, 0.26, 6.);
        }
        let tube = x + s * (r + (reach - r) * 0.62);
        let level = y(r + (reach - r) * 0.62) - 0.3;
        if look.lit_strips {
            let lamp = [P(tube - 0.06, level), P(tube - 0.06, level - 0.045), P(tube + 0.06, level - 0.045), P(tube + 0.06, level)];
            sweep(Mat::LAMP, a, z, &lamp, TUBE);
        } else {
            for d in js::upto(a + 1.8, z - 1.3, 3.4) {
                b.box_(Mat::LAMP, d, tube, level, 0.12, 0.045, 1.2, TUBE);
            }
        }
        let holder =
            [P(tube - 0.075, level + 0.03), P(tube - 0.075, level + 0.09), P(tube + 0.075, level + 0.09), P(tube + 0.075, level + 0.03)];
        sweep(Mat::STEEL, a, z, &holder, 0x8d9391);
        for d in [a, z] {
            let inside = cut.iter().any(|[p, q]| d >= *p && d <= *q);
            let line = if inside { aside(&outer).iter().map(|u| s * u).collect() } else { line.clone() };
            for pair in line.windows(2) {
                gable(d, pair[0], pair[1]);
            }
        }
    }
    for d in [a, z] {
        if holes.iter().any(|[p, q]| d >= *p && d <= *q) {
            continue;
        }
        for pair in inner.windows(2) {
            gable(d, pair[0], pair[1]);
        }
    }
    let n = js::max(1., js::round((z - a) / 4.8));
    let pitch = (z - a) / n;
    // Points of the ribs under the middle sheets and the outer ones.
    let middle = if roof == Roof::Fold { inner.clone() } else { vec![-r, -r * 0.5, 0., r * 0.5, r] };
    let wing = if roof == Roof::Arch { vec![r, (r + reach) / 2., reach] } else { outer.clone() };
    for i in js::through(0., n, 1.) {
        let d = if i == 0. {
            a + 0.2
        } else if i == n {
            z - 0.2
        } else {
            a + i * pitch
        };
        let rib = |us: &[f64], k: f64| {
            for pair in us.windows(2) {
                let at = |u: f64| b.coord(d, x + k * u, y(u) - 0.1);
                b.rod(Mat::PAINT, at(pair[0]), at(pair[1]), 0.045, steel, 0.21);
            }
        };
        if !holes.iter().any(|[p, q]| d > p - 0.1 && d < q + 0.1) {
            rib(&middle, 1.);
        }
        let beside = cut.iter().any(|[p, q]| d > p - 0.1 && d < q + 0.1);
        for s in [-1., 1.] {
            rib(&if beside { aside(&wing) } else { wing.clone() }, s);
        }
        if form.globes && i % 2. != 0. && i < n {
            for s in [-1., 1.] {
                let u = reach * 0.34;
                let h = y(u) - 0.2;
                b.pole(Mat::STEEL, d, x + s * u, h - 0.03, 0.17, 0.06, 0xc9c8c0);
                b.pole(Mat::LAMP, d, x + s * u, h - 0.11, 0.13, 0.1, 0xf2efe4);
            }
        }
    }
}

// Deokgye (#1094, #24516), Ganeung (#20501), Mangwolsa (#18846) and Dobong
// (#784, #4168) have their posts against the outer wall and a clear floor.
fn wall_posts(id: &str) -> Option<f64> {
    match id {
        "106" => Some(0.72),
        "109" | "112" | "114" => Some(0.36),
        _ => None,
    }
}

// Banghak (#785, #26748) and Dobong (#784): steel frames from wall to wall,
// opaque sheets over the platforms and clear ones over the tracks. Deokgye
// (#24516) and Nogyang have the same plan on curved ribs.
fn hangar(b: &Batch, a: f64, z: f64, lo: f64, hi: f64, form: &Form, look: &Look) {
    let code = &*b.course.nearest((a + z) / 2.).stop.code;
    let [eave, ridge] = shed::levels(code);
    let x = (lo + hi) / 2.;
    let half = (hi - lo) / 2.;
    let rise = ridge - eave;
    let bow = form.roof == Roof::Vault;
    let y = |u: f64| {
        let t = js::abs(u) / half;
        eave + rise * if bow { js::pow(js::cos(js::min(1., t) * HALF), 0.8) } else { 1. - t }
    };
    let steel = look.beam.unwrap_or(0xc3c8c4);
    let under = look.ceiling.unwrap_or(0xb9bdb8);
    // At Sema only a slit along the ridge lets the light in (52853).
    let open = if code == "P158" { 0.7 } else { 3.1 };
    // Asan (#290, #25343): opaque up to the ridge, with a row of rooflights in
    // every bay.
    let strips = code == "P172";
    let bay = (z - a) / js::round((z - a) / 6.4);
    // Banghak (#26633, #29512, #785): blue up to the ridge, with one narrow band of light over the
    // edge of either platform. Its place and width are estimates.
    let band = (code == "115" && !WEB_LOOK).then_some([open, 4.3]);
    let us = if strips {
        vec![0., half]
    } else if let Some([_, end]) = band {
        vec![end, half]
    } else if bow {
        vec![open, half * 0.55, half * 0.78, half]
    } else {
        vec![open, half]
    };
    let sweep = |key: Mat, points: &[ProfilePoint], color: u32| b.sweep(key, a, z, points, color, 1., 8.);
    for s in [-1., 1.] {
        let line = |h: f64, k: f64| us.iter().map(|&u| P3(x + s * u, y(u) + h, k)).collect::<Vec<_>>();
        if strips {
            let piece = |k: f64, l: f64, h: f64| [k, l].map(|k| P(x + s * half * k, y(half * k) + h));
            for d in js::upto(a, z - 0.1, bay) {
                let p = d + bay / 2. - 0.8;
                let q = p + 1.6;
                for [u, v] in [[d, p], [q, d + bay]] {
                    b.sweep(ROOF_DECK, u, v, &line(0.05, 1.9), under, 0.8, 8.);
                }
                for [k, l] in [[0., 0.16], [0.42, 0.58], [0.86, 1.]] {
                    b.sweep(ROOF_DECK, p, q, &piece(k, l, 0.05), under, 0.8, 3.2);
                }
                for [k, l] in [[0.16, 0.42], [0.58, 0.86]] {
                    b.sweep(Mat::GLASS, p, q, &piece(k, l, 0.1), 0xe3efea, 1., 3.2);
                }
            }
        } else {
            b.sweep(ROOF_DECK, a, z, &line(0.05, 1.9), under, 0.8, 8.);
            // Dobong: blue sheets and yellowed rooflights (#19503, #19546).
            let (sheet, light) = if !WEB_LOOK && code == "114" { (0x3f92c4, 0xc9cc96) } else { (0x8fa7a4, 0xcfe3dc) };
            let top = line(0.14, 1.);
            sweep(open_concrete::sheet(b, &top), &top, sheet);
            if let Some([start, end]) = band {
                let roof = |h: f64, k: f64| [0., start].map(|u| P3(x + s * u, y(u) + h, k));
                b.sweep(ROOF_DECK, a, z, &roof(0.05, 1.9), under, 0.8, 8.);
                sweep(open_concrete::sheet(b, &roof(0.14, 1.)), &roof(0.14, 1.), sheet);
                sweep(Mat::GLASS, &[start, end].map(|u| P(x + s * u, y(u) + 0.1)), light);
                sweep(Mat::PAINT, &[P(x + s * end - 0.06, y(end) - 0.16), P(x + s * end + 0.06, y(end) - 0.16)], steel);
            } else {
                sweep(Mat::GLASS, &[P(x + s * open, y(open) + 0.1), P(x + s * open * 0.5, y(open * 0.5) + 0.1), P(x, y(0.) + 0.1)], light);
            }
        }
        for u in [open, half * 0.68] {
            let q = x + s * u;
            sweep(
                Mat::PAINT,
                &[P(q - 0.06, y(u) + 0.03), P(q - 0.06, y(u) - 0.16), P(q + 0.06, y(u) - 0.16), P(q + 0.06, y(u) + 0.03)],
                steel,
            );
        }
        let e = x + s * half;
        sweep(
            Mat::PAINT,
            &[P(e - s * 0.05, eave - 0.2), P(e + s * 0.12, eave - 0.2), P(e + s * 0.12, eave + 0.18)],
            look.fascia.unwrap_or(0x6f8d86),
        );
        // Asan hangs unbroken lines of tubes well below the sheets (#290).
        let rows = if strips { vec![half - 2.1, half * 0.66, half * 0.3] } else { vec![half - 2.1] };
        for u in rows {
            let tube = x + s * u;
            let level = if strips { eave - 0.35 } else { y(u) - 0.42 };
            for d in js::upto(a + 1.8, z - 1.3, 3.4) {
                b.box_(Mat::LAMP, d, tube, level, 0.13, 0.05, if strips { 3.2 } else { 1.3 }, TUBE);
            }
            let holder =
                [P(tube - 0.08, level + 0.03), P(tube - 0.08, level + 0.09), P(tube + 0.08, level + 0.09), P(tube + 0.08, level + 0.03)];
            sweep(Mat::STEEL, &holder, 0x8d9391);
            if strips {
                for d in js::upto(a + 3.2, z, 6.4) {
                    b.box_(Mat::STEEL, d, tube, (level + y(u)) / 2., 0.03, y(u) - level - 0.1, 0.03, 0xa9adab);
                }
            }
        }
    }
    let n = js::round((z - a) / if code == "109" { 3.2 } else { 6.4 });
    let pitch = (z - a) / n;
    let line = if bow { vec![0., half * 0.3, half * 0.55, half * 0.78, half] } else { vec![0., half] };
    for i in js::through(0., n, 1.) {
        let d = if i == 0. {
            a + 0.15
        } else if i == n {
            z - 0.15
        } else {
            a + i * pitch
        };
        // Ganeung (#20501): close tube trusses below the sheets.
        if code == "109" {
            let node = |j: f64, low: bool| {
                let u = j * half / 9.;
                b.coord(d, x + u, y(u) - if low { 0.16 + 0.62 * js::cos(u / half * 1.35) } else { 0.12 })
            };
            for j in js::range(-8., 8.) {
                let even = j % 2. == 0.;
                b.rod(Mat::PAINT, node(j, true), node(j + 1., true), 0.03, steel, 0.06);
                b.rod(Mat::PAINT, node(j, even), node(j + 1., !even), 0.022, steel, 0.044);
            }
        }
        // Deokgye: each rib turns down beside the wall in one broad curve.
        if code == "106" {
            for s in [-1., 1.] {
                for pair in [[0.1, 2.], [0.16, 3.1], [0.5, 4.15], [1.3, 4.95], [2.7, 5.7]].windows(2) {
                    let at = |[u, h]: [f64; 2]| b.coord(d, x + s * (half - u), h);
                    b.rod(Mat::PAINT, at(pair[0]), at(pair[1]), 0.13, steel, 0.34);
                }
            }
        }
        for s in [-1., 1.] {
            for pair in line.windows(2) {
                let at = |u: f64| b.coord(d, x + s * u, y(u) - 0.1);
                b.rod(Mat::PAINT, at(pair[0]), at(pair[1]), 0.06, steel, 0.24);
            }
            b.box_(Mat::PAINT, d, x + s * (half - 0.1), eave / 2. - 0.3, 0.2, eave + 0.6, 0.24, steel);
        }
        if !bow {
            let at = |u: f64| b.coord(d, x + u, y(half * 0.42) - 0.2);
            b.rod(Mat::PAINT, at(-half * 0.42), at(half * 0.42), 0.045, steel, 0.12);
        }
    }
}

/// The side of a column its downpipe is on, as a way along the track. None where
/// the columns show no pipe from either side: Dongducheon Jungang (#1045, #33739),
/// Nogyang (#29673, #33465), Myeonghak (#282, #33506), Gunpo (#28758, #33598),
/// Cheonan (#24425, #27942) and Asan (#25520, #33426).
/// `count` is the way the bays of the platform are counted.
fn downpipe(code: &str, dir: f64, count: f64) -> Option<f64> {
    if WEB_LOOK {
        return Some(1.);
    }
    match code {
        "103" | "108" | "P148" | "P150" | "P169" | "P172" => None,
        // Behind the basket at Singil (#478) and beside the extinguisher at
        // Dobongsan (#783). At Anyang (#281, #24555) the face with the
        // extinguisher has none, so the other one is assumed.
        "138" | "113" | "P147" => Some(-dir),
        // Jiksan (#5971): on the side of the basket.
        "P167" => Some(-count),
        _ => Some(1.),
    }
}
/// Clad columns read against the 2.1 m doors: Nogyang (#20624, #29673),
/// Dobongsan (#783), Namyeong (#29400, #26715), Jihaeng (#4609) and Hoegi
/// (#20099, #25763).
fn girth(code: &str) -> Option<f64> {
    Some(match code {
        "104" => 0.31,
        "123" => 0.29,
        "108" => 0.36,
        "113" => 0.32,
        "134" => 0.3,
        // Beside a name plate and a bench (#33433, #5963).
        "P167" if !WEB_LOOK => 0.21,
        // Seoksu (#29745, #42740) and Myeonghak (#282, #29736), estimated.
        "P145" if !WEB_LOOK => 0.35,
        "P148" if !WEB_LOOK => 0.25,
        _ => return None,
    })
}
/// Colour between two bands: Myeonghak (#282), Sinimun (#789), Gunpo (#33598),
/// Nokcheon (#29600, #33392).
fn stripe(code: &str) -> Option<u32> {
    match code {
        "P148" => Some(0xd9b23a),
        "121" => Some(0xe0b040),
        "P150" => Some(0xe3a964),
        _ => None,
    }
}
/// Bands from the photos as height over the platform, width and colour: Nokcheon
/// (#742, #786), Namyeong (#26715), Songnae (#24946, #29185), Juan (#27875,
/// #33133), Dohwa (#4315), Dowon (#4310)
/// and Hwaseo (#28693).
fn tiers(code: &str) -> Option<&'static [(f64, f64, u32)]> {
    Some(match code {
        "117" => &[(1.69, 0.17, 0xd7842f), (1.54, 0.13, 0xd9b04a)],
        "134" => &[(1.62, 0.3, 0x234f94), (2.98, 0.26, 0x2f64a8)],
        "150" => &[(1.9, 0.3, 0xb5413f)],
        "156" => &[(1.42, 0.2, 0xd9a92f), (1.62, 0.2, 0x7a3340), (1.82, 0.2, 0xd9a92f)],
        "157" => &[(1.74, 0.2, 0xc98a35), (1.52, 0.24, 0x6d3340)],
        "159" => &[(1.4, 0.07, 0xd9b04a), (1.49, 0.11, 0xb35932), (1.58, 0.07, 0xd9b04a)],
        "P154" => &[(1.5, 0.1, 0xd9b23a), (1.6, 0.1, 0xb23a34), (1.7, 0.1, 0xd9b23a)],
        _ => return None,
    })
}
/// Name board on the arch of the front, not on the roof.
fn facade_name(code: &str) -> bool {
    matches!(code, "P166" | "P168") || code == "143" && !WEB_LOOK
}
/// Tiles around the steps down: Sosa pink (#29374), Juan blue (#27875) and
/// Seryu pale pink (#7575).
fn well_tiles(code: &str) -> Option<u32> {
    match code {
        "147" => Some(0xd3a09b),
        "156" => Some(0x6b8fa3),
        "P156" => Some(0xddc4c6),
        _ => None,
    }
}
/// H-shaped steel with the flanges towards the tracks. The hollow shows in #742,
/// #788, #4171, #503, #274, #7151, #37525, #37515, #33334, #31887, #29188, #29185, #4329, #7087, #4320, #27875,
/// #4315, #3166, #279, #800, #33449, #29654, #29652, #285, #286, #33435, #29242.
fn flanged(code: &str) -> bool {
    matches!(
        code,
        "111" | "115"
            | "117"
            | "119"
            | "145"
            | "146"
            | "147"
            | "149"
            | "150"
            | "151"
            | "155"
            | "156"
            | "157"
            | "P142"
            | "P144"
            | "P152"
            | "P157"
            | "P158"
            | "P159"
            | "P161"
            | "P162"
            | "P163"
            | "P164"
            | "P165"
            | "P166"
            | "P168"
    )
}
/// Whether one looks down the line from outside the gates, with the platform of the trains
/// down the line on the left. The boards over the gates tell it: Bucheon (30896), Ganseok
/// (30864), Dangjeong (31890), Osan Univ. (31593), Dongducheon with 3 and 4 for Soyosan on the
/// right (29397, 31230) and Gasan Digital Complex with Byeongjeom and Sinchang on the left (19205).
/// At Yeoncheon the window behind the gates
/// (26096) has the red roofs, the chimney and the ridge of 28753, which looks into the sun along
/// the tracks and so to the south. The others look up the line, which
/// 30899, 30902, 31893, 31583, 29649, 31563, 30855, 30892, 31556, 31692, 31881 and the plan 53844 show
/// and the rest is an estimate. It only matters
/// where stairs reach both ends of the building.
fn gates_face_down(code: &str) -> bool {
    matches!(code, "100-3" | "101" | "148" | "155" | "P142" | "P151" | "P159")
}
/// 역곡(53840), 중동(53838), 송내(53837, 27761)의 안내도와 사진에는 개찰구가 대합실의 양 끝에 선로를 가로질러 한 줄씩 있고, 줄마다 그 안쪽에
/// 두 승강장의 계단이 있다. 나가는 길은 두 줄 사이의 바닥에서 옆으로 나는데 여기서는 그 바닥의 끝에 둔다.
/// 전곡(31246, 28690, 28730)과 안양(31693, 31692)은 계단이 개찰구 안쪽의 바닥에 문 없이 닿는다. 사진의 개찰구는 한
/// 줄인데 여기서는 두 끝의 계단마다 한 줄씩 둔다(추정). 연천은 반대쪽 끝에 계단이 있는지 사진으로 확인하지 못해 넣지 않는다.
/// 병점의 안내도(53844)에도 개찰구 안쪽 바닥의 양 끝에 두 승강장의 계단이 있고, 계단 끝은 그 바닥으로 트인다. 실제의 개찰구는
/// 남쪽 계단 곁의 한 줄인데 여기서는 전곡, 안양처럼 끝마다 한 줄을 둔다(추정).
fn gates_at_ends(code: &str) -> bool {
    !WEB_LOOK && matches!(code, "100-2" | "146" | "149" | "150" | "P147" | "P157")
}
/// 오류동(53841), 간석(53834), 오산대(37508), 성환(37406)의 안내도에는 승강장의 계단이 개찰구 안쪽의 한 끝에만 있고, 건물의 반대쪽
/// 끝에는 거리로 나가는 계단과 승강기만 있다.
fn stairs_at_gates_only(code: &str) -> bool {
    !WEB_LOOK && matches!(code, "144" | "155" | "P159" | "P166")
}
/// 그 가운데 오류동(53841, 30902)과 성환(37406)에는 같은 끝의 개찰구 안쪽에서 건물 밑으로 되돌아 내려가는 둘째 디딤계단이 두
/// 승강장에 하나씩 더 있다. 폭은 안내도에서 첫 계단과 같다. 성환의 것은 안내도에서 역사의 벽 바깥을 따라 내려가지만 여기서는 대합실
/// 바닥의 구멍으로 내려간다.
fn turns_back_beneath(code: &str) -> bool {
    !WEB_LOOK && matches!(code, "144" | "P166")
}
/// 승강장에서 `covered`의 건물로 오르는 계단. 끝나는 자리와 오르는 쪽이다. `way`는 개찰구 쪽 끝의 계단이 오르는 쪽이고
/// `a`와 `z`는 승강장의 두 끝이다.
fn flights_to(id: &str, way: f64, covered: &[Span], [a, z]: Span) -> Vec<(f64, f64)> {
    let mut flights: Vec<(f64, f64)> = covered.iter().flat_map(|&[p, q]| [(p, 1.), (q, -1.)]).collect();
    flights.retain(|(d, s)| d - s * (FLIGHT + 3.) > a && d - s * (FLIGHT + 3.) < z);
    if stairs_at_gates_only(id) {
        flights.retain(|(_, s)| *s == way);
    }
    flights
}
/// Bupyeong (#24557, #4328): the beige band sits over the name plates and has
/// a narrower navy one on top.
fn high_band(code: &str) -> Option<(f64, u32)> {
    (code == "152").then_some((2.46, 0x35548f))
}
/// Jihaeng (#4609): the round column opens into a wide funnel under the frames.
#[allow(clippy::too_many_arguments)]
fn funnel(b: &Batch, d: f64, x: f64, low: f64, high: f64, r: f64, wide: f64, color: u32) {
    let n = 16.;
    let at = |j: f64, k: f64, y: f64| b.coord(d + k * js::cos(j / n * 2. * PI), x + k * js::sin(j / n * 2. * PI), y);
    for j in js::range(0., n) {
        b.quad(Mat::PAINT, at(j, r, low), at(j + 1., r, low), at(j + 1., wide, high), at(j, wide, high), color, 1.);
        b.quad(Mat::PAINT, at(j, wide, high), at(j + 1., wide, high), at(j + 1., wide, high + 0.34), at(j, wide, high + 0.34), color, 1.);
    }
}
/// `wide` is the plain cylinder of Myeonghak.
#[allow(clippy::too_many_arguments)]
fn post(b: &Batch, d: f64, x: f64, f: f64, top: f64, look: &Look, labels: &Signs, flat: f64, wide: bool) {
    let paint = look.post.unwrap_or(0x8fa8a2);
    let base = look.base.unwrap_or(0x2b2f31);
    let code = &*b.course.nearest(d).stop.code;
    let open = !look.round && !wide && flanged(code);
    let rings = tiers(code).filter(|_| !wide);
    // Cream drums of Kwangwoon Univ. since its works (#29537, #31394). The width is an estimate.
    let drums = !crate::material::WEB_LOOK && code == "119" && look.round;
    let r = if wide { 0.42 } else { girth(code).unwrap_or(if drums { 0.3 } else if look.round { 0.165 } else { 0.15 }) };
    let foot = look.base_height.unwrap_or(0.24);
    if code == "104" {
        funnel(b, d, x, f + 3.55, f + 4.35, r, 0.8, paint);
        b.box_(Mat::PAINT, d, x, f + 4.86, 4.8, 0.34, 0.3, 0x86a99c);
    }
    if look.round {
        b.pole(if code == "134" { Mat::STEEL } else { Mat::PAINT }, d, x, (f + top) / 2., r, top - f, paint);
        if !wide {
            b.pole(Mat::STEEL, d, x, f + foot / 2., r + 0.02, foot, base);
        }
        for &(y, h, c) in rings.unwrap_or_default() {
            b.pole(Mat::PAINT, d, x, f + y, r + 0.008, h, c);
        }
        if let Some(band) = look.band.filter(|_| !wide && rings.is_none()) {
            let up = high_band(code);
            b.pole(Mat::PAINT, d, x, f + up.map_or(1.62, |(at, _)| at), r + 0.008, 0.3, band);
            if let Some((at, over)) = up {
                b.pole(Mat::PAINT, d, x, f + at + 0.24, r + 0.008, 0.18, over);
            }
            if let Some(mid) = stripe(code) {
                b.pole(Mat::PAINT, d, x, f + 1.62, r + 0.012, 0.1, mid);
            }
        }
    } else if open {
        // Three plates, for the shaft, its foot and the band.
        let steel = |key: Mat, y: f64, h: f64, grow: f64, color: u32| {
            for s in [-1., 1.] {
                b.box_(key, d, x + s * (r - 0.013), y, 0.026 + grow, h, 2. * r + grow, color);
            }
            b.box_(key, d, x, y, 2. * r - 0.052, h, 0.03 + grow, color);
        };
        steel(Mat::PAINT, (f + top) / 2., top - f, 0., paint);
        steel(Mat::STEEL, f + foot / 2., foot, 0.012, base);
        for &(y, h, c) in rings.unwrap_or_default() {
            steel(Mat::PAINT, f + y, h, 0.012, c);
        }
        if let Some(band) = look.band.filter(|_| rings.is_none()) {
            let mid = stripe(code);
            steel(Mat::PAINT, f + 1.62, if mid.is_none() { 0.3 } else { 0.42 }, 0.012, band);
            if let Some(mid) = mid {
                steel(Mat::PAINT, f + 1.62, 0.24, 0.018, mid);
            }
        }
    } else {
        b.box_(Mat::PAINT, d, x, (f + top) / 2., 2. * r, top - f, 2. * r, paint);
        b.box_(Mat::STEEL, d, x, f + foot / 2., 2. * r + 0.04, foot, 2. * r + 0.04, base);
        for &(y, h, c) in rings.unwrap_or_default() {
            b.box_(Mat::PAINT, d, x, f + y, 2. * r + 0.016, h, 2. * r + 0.016, c);
        }
        if let Some(band) = look.band.filter(|_| rings.is_none()) {
            let mid = stripe(code);
            b.box_(Mat::PAINT, d, x, f + 1.62, 2. * r + 0.016, if mid.is_none() { 0.3 } else { 0.42 }, 2. * r + 0.016, band);
            if let Some(mid) = mid {
                b.box_(Mat::PAINT, d, x, f + 1.62, 2. * r + 0.024, 0.24, 2. * r + 0.024, mid);
            }
        }
    }
    let drum = if code == "118" && bound(&b.course, d, x) == 1. { 0.44 } else { 0. };
    if drum > 0. {
        // Wolgye platform 2 (#787, #29598): ivory drums up to the door heads.
        b.pole(Mat::BASE, d, x, f + foot / 2., drum, foot, 0xdedaca);
        for h in [0.2, 1.05, foot - 0.03] {
            b.pole(Mat::BASE, d, x, f + h, drum + 0.004, 0.02, 0x8f8d84);
        }
    }
    // The downpipe runs in the hollow of an open column, and inside the drums
    // of Wolgye (#33389, #34858).
    if let Some(way) = downpipe(code, b.course.dir, bound(&b.course, d, x) * b.course.dir) {
        let shaft = if WEB_LOOK { js::max(r, drum) } else { r };
        b.pole(Mat::BASE, d + way * if open { 0.075 } else { shaft + 0.07 }, x, (f + top) / 2., 0.045, top - f, 0xc8cdcb);
    }
    b.face(Mat::SHADOW, d, x, f + 0.036, 1.5, 1.7, 0., 0xffffff, -HALF);
    if drum > 0. || names_later(code) {
        return;
    }
    post_names(b, d, x, f, r, labels, flat);
}
/// The roof of Yangju spans both roads from wall to wall. In the middle of the platform
/// stand white masts for lamps and loudspeakers that end well below it (#30097). The sizes
/// are estimates, read against the screen doors.
fn mast(b: &Batch, d: f64, x: f64, f: f64) {
    const PALE: u32 = 0xe4e6e6;
    b.box_(Mat::PAINT, d, x, f + 0.95, 0.24, 1.9, 0.2, PALE);
    for k in [-1., 1.] {
        b.box_(Mat::PAINT, d, x + k * 0.1, f + 2.9, 0.05, 2., 0.07, PALE);
    }
    for h in [2.5, 3.2] {
        b.box_(Mat::PAINT, d, x, f + h, 0.2, 0.05, 0.06, PALE);
    }
    b.box_(Mat::PAINT, d, x, f + 3.62, 0.62, 0.07, 0.09, PALE);
    b.box_(Mat::PAINT, d, x, f + 3.93, 0.26, 0.2, 0.14, PALE);
    b.box_(Mat::BASE, d, x - 0.17, f + 2.62, 0.16, 0.3, 0.2, 0xc9cbcb);
    b.face(Mat::SHADOW, d, x, f + 0.036, 0.9, 1., 0., 0xffffff, -HALF);
}
/// Jiksan (#18860): the column with the stop buttons has no name plates.
fn names_later(code: &str) -> bool {
    !WEB_LOOK && code == "P167"
}
fn post_names(b: &Batch, d: f64, x: f64, f: f64, r: f64, labels: &Signs, flat: f64) {
    for o in [-1., 1.] {
        b.box_(Mat::BASE, d, b.beside(d, x, o * (r + 0.02)), f + 1.96, 0.03, 0.94, 0.34, 0x24548f);
        b.face(labels.pole, d, b.beside(d, x, o * (r + 0.04 + flat)), f + 1.96, 0.32, 0.88, o * HALF, WHITE, 0.);
    }
}

// Doksan platform (#752): four tubes spread from a hazard-painted plinth.
fn splayed(b: &Batch, d: f64, x: f64, f: f64, roof: f64, look: &Look) {
    let paint = look.beam.unwrap_or(0x7fb5a4);
    b.box_(Mat::CEMENT, d, x, f + 0.15, 0.86, 0.3, 0.86, 0x3a3d3c);
    b.box_(Mat::PAINT, d, x, f + 0.32, 0.7, 0.05, 0.7, 0xc9a22e);
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            b.rod(
                Mat::PAINT,
                b.coord(d + t * 0.16, x + s * 0.14, f + 0.32),
                b.coord(d + t * 1.5, x + s * 1.72, roof - 0.12),
                0.085,
                paint,
                0.,
            );
        }
    }
    b.face(Mat::SHADOW, d, x, f + 0.034, 1.7, 1.7, 0., 0xffffff, -HALF);
}

// Outer edge of a side platform. Windows come from station-glazing.json.
#[allow(clippy::too_many_arguments)]
fn edge(b: &Batch, st: &Platform, x: f64, s: f64, a: f64, z: f64, f: f64, look: &Look, form: &Form) {
    let roof = if form.roof == Roof::Lean {
        lean_levels(&st.stop.code)[0]
    } else if st.stop.code == "137" {
        DAEBANG_WALL
    } else if form.covers() {
        shed::levels(&st.stop.code)[0]
    } else {
        VALLEY + 0.45
    };
    let sweep = |key: Mat, points: &[ProfilePoint], color: u32| b.sweep(key, a, z, points, color, 1., 3.2);
    if let Some(tile) = look.tile.filter(|_| st.stop.code == "P158") {
        sweep(Mat::BASE, &[P(x, -1.3), P(x, roof), P(x - s * 0.122, roof), P(x - s * 0.122, f)], tile);
        for h in [f + 0.18, f + 1.67] {
            sweep(Mat::STEEL, &[P(x - s * 0.139, h), P(x - s * 0.139, h + 0.046)], 0x8c8e87);
        }
        for d in js::upto(a, z, 2.12) {
            b.box_(Mat::STEEL, d, x - s * 0.122, (f + roof) / 2., 0.021, roof - f, 0.013, 0xb4b1a6);
        }
        if form.covers() {
            sema_roof::windows(b, x, s, a, z, f);
        }
        return;
    }
    let own = &*st.stop.code;
    let back = if closed_face(&b.course.line.code, own, x) { "P156" } else { own };
    if platform_back(b, back, x, s, a, z, f, roof, look.tile) {
        return;
    }
    let id = &*st.stop.code;
    if id == "106" {
        // A deep white panelled sill below the windows (#1094, #24516).
        let q = x - s * 0.5;
        sweep(Mat::BASE, &[P(x - s * 0.07, f + 1.), P(x - s * 0.2, f + 0.98), P(q, f + 0.72), P(q, f)], 0xe3e3df);
        sweep(Mat::RUBBER, &[P(q - s * 0.012, f), P(q - s * 0.012, f + 0.1), P(q, f + 0.1)], 0x2b2d2f);
        for d in js::upto(a + 1.6, z, 1.6) {
            b.box_(Mat::BASE, d, q - s * 0.003, f + 0.41, 0.008, 0.62, 0.014, 0xb4b5b1);
        }
    }
    if id == "137" {
        // Daebang (#26718, #2933): white blocks stacked without a bond, dark
        // sliding windows, and pale green posts carrying a deep eaves beam. The
        // roof sheets pass above the beam with a gap. Heights estimated.
        let (q, sill, head) = (x - s * 0.16, f + 1.4, f + 2.62);
        let (green, dark) = (0xa9c9bf, 0x57534f);
        sweep(Mat::BASE, &[P(x, -1.3), P(x, sill), P(q, sill), P(q, f)], 0xc9c9c3);
        crate::scene::daebang::wall_to_the_mains(b, x, s, a, z, sill);
        for h in js::upto(0.28, 1.3, 0.28) {
            sweep(Mat::BASE, &[P(q - s * 0.004, f + h), P(q - s * 0.004, f + h + 0.012)], 0x8f8c86);
        }
        for d in js::upto(a + 0.6, z, 0.6) {
            b.box_(Mat::BASE, d, q - s * 0.002, f + 0.7, 0.012, 1.4, 0.006, 0x8f8c86);
        }
        sweep(Mat::GLASS, &[P(x, sill), P(x, head)], 0xb8cdd0);
        for h in [sill, head - 0.07] {
            sweep(Mat::STEEL, &[P(x - s * 0.07, h), P(x - s * 0.07, h + 0.07), P(x + s * 0.03, h + 0.07)], dark);
        }
        for d in js::upto(a + 0.75, z, 0.75) {
            b.box_(Mat::STEEL, d, x - s * 0.03, (sill + head) / 2., 0.06, head - sill, 0.07, dark);
        }
        let beam = [P(x - s * 0.05, head), P(x - s * 0.05, head + 0.52), P(x + s * 0.05, head + 0.52), P(x + s * 0.05, head)];
        sweep(Mat::STEEL, &beam, 0xaeb9b4);
        let rail = [P(x - s * 0.05, head + 0.02), P(x - s * 0.15, head + 0.02), P(x - s * 0.15, head + 0.05), P(x - s * 0.05, head + 0.05)];
        sweep(Mat::STEEL, &rail, 0xc3cdc8);
        for d in js::upto(a + 3., z, 6.) {
            b.box_(Mat::STEEL, d, x - s * 0.1, (f + roof) / 2., 0.2, roof - f, 0.24, green);
        }
        return;
    }
    if form.wall == Some(Wall::Glazed) {
        // Asan (#25143, #290) and Onyangoncheon (#46433).
        let q = x - s * 0.14;
        let sill = f + 0.95;
        let top = roof - 0.28;
        sweep(Mat::BASE, &[P(x, -1.3), P(x, sill), P(q, sill), P(q, f)], look.tile.unwrap_or(0xc9c9c3));
        sweep(Mat::GLASS, &[P(x, sill), P(x, top)], 0xb4d0cf);
        for h in [sill, (sill + top) / 2., top] {
            sweep(Mat::STEEL, &[P(x - s * 0.1, h - 0.04), P(x - s * 0.1, h + 0.05), P(x + s * 0.03, h + 0.05)], 0x93a09d);
        }
        for d in js::through(a, z, 1.6) {
            b.box_(Mat::STEEL, d, x - s * 0.05, (sill + top) / 2., 0.09, top - f - 0.95, 0.07, 0x93a09d);
        }
        return;
    }
    if window_wall(b, st, x, s, a, z, f, roof, look.tile, None) {
        if id == "114" {
            stone_dado(b, x, s, a, z, f, roof);
        }
        return;
    }
    if form.covers() {
        // Ganeung and Mangwolsa: tiled dado, a band of windows, ribbed sheet above.
        let q = x - s * 0.14;
        sweep(Mat::BASE, &[P(x, -1.3), P(x, f + 1.2), P(q, f + 1.2), P(q, f)], look.tile.unwrap_or(0xd3d2ca));
        if id == "112" {
            // Mangwolsa (#18846): white tiles with ochre fields, ribbed sheets above.
            sweep(Mat::RUBBER, &[P(q - s * 0.012, f), P(q - s * 0.012, f + 0.12), P(q, f + 0.12)], 0x2b2d2f);
            for h in js::upto(0.4, 1.15, 0.27) {
                sweep(Mat::BASE, &[P(q - s * 0.004, f + h), P(q - s * 0.004, f + h + 0.012)], 0xb9b2a4);
            }
            for d in js::upto(a + 1.3, z - 1., 3.2) {
                b.box_(Mat::BASE, d, q - s * 0.004, f + 0.65, 0.012, 1.06, 1.35, 0xd9a55c);
            }
            b.sweep(ROOF_DECK, a, z, &[P(q - s * 0.01, f + 2.36), P(q - s * 0.01, roof)], 0xd6d8d2, 0.8, 6.);
        }
        sweep(Mat::GLASS, &[P(x, f + 1.2), P(x, f + 2.3)], 0xb8d0dc);
        sweep(Mat::BASE, &[P(x, f + 2.3), P(x, roof), P(q, roof), P(q, f + 2.3)], 0xc6cbc5);
        for h in [1.2, 2.3] {
            sweep(Mat::STEEL, &[P(q, f + h - 0.04), P(q, f + h + 0.04)], 0x8d9694);
        }
        for d in js::through(a, z, 1.6) {
            b.box_(Mat::STEEL, d, x - s * 0.06, f + 1.75, 0.08, 1.1, 0.06, 0x8d9694);
        }
        return;
    }
    if form.wall == Some(Wall::Brick) {
        // Hwaseo (#46533): brick parapet and a wire fence on dark posts.
        sweep(Mat::BASE, &[P3(x, -1.3, 0.6), P(x, f + 1.06), P(x - s * 0.2, f + 1.06), P3(x - s * 0.2, f, 0.8)], 0x70463b);
        let coping = [P(x + s * 0.03, f + 1.06), P(x + s * 0.03, f + 1.13), P(x - s * 0.23, f + 1.13), P(x - s * 0.23, f + 1.06)];
        sweep(Mat::CEMENT, &coping, 0x9a8f86);
        for h in [1.32, 1.72, 2.12] {
            sweep(Mat::STEEL, &[P(x - s * 0.1, f + h), P(x - s * 0.1, f + h + 0.03)], 0x3b4142);
        }
        for d in js::through(a, z, 2.4) {
            b.box_(Mat::STEEL, d, x - s * 0.1, f + 1.64, 0.06, 1.04, 0.06, 0x34393a);
        }
        return;
    }
    b.sweep(Mat::CEMENT, a, z, &[P3(x, -1.3, 0.5), P(x, f + 0.32), P(x - s * 0.16, f + 0.32), P(x - s * 0.16, f)], 0x9b9c98, 2., 3.2);
    for h in [0.52, 0.89, 1.27] {
        sweep(Mat::STEEL, &[P(x, f + h), P(x, f + h + 0.042), P(x - s * 0.062, f + h + 0.042)], 0x858d93);
    }
    for d in js::upto(a, z, 1.8) {
        b.box_(Mat::STEEL, d, x, f + 0.8, 0.091, 1.12, 0.063, 0x8d9499);
    }
}

/// Dobongsan, where a local waits on the loop: the railing is open at the doors (stations/refuge_rail.rs).
pub const REFUGE_RAIL: &str = "113";
/// Outer faces of two islands with a plain railing: both loops at Dobongsan
/// (#783) and Sinchang (#18863, #31533), Baebang (#18862, #34883) and
/// Onyangoncheon (#2077), platform 4 at Uijeongbu.
pub fn loop_rail(line: &str, code: &str, dir: f64) -> [bool; 2] {
    match code {
        "113" | "P174" | "P176" | "P177" if line.starts_with("K1") => [true; 2],
        "110" if line.starts_with("K1") => [dir < 0., dir > 0.],
        _ => [false; 2],
    }
}
/// Seoksu (#64, #42740), Gwanak (#280), Myeonghak (#282), Jiksan (#5963), Dujeong
/// (#29242), Cheonan (#802) and Asan (#290, #33425): local trains use the outer faces
/// only. Uiwang had such rails too (#18858, from before its screen doors), but the
/// expresses of Seoul Station call at the inner faces, and in 2022 there are screen doors
/// along both sides of the island (m.blog.naver.com/qkrtmdwns0x/222788416160).
pub fn passing_rail(line: &str, code: &str) -> bool {
    line.starts_with("K1") && matches!(code, "P145" | "P146" | "P148" | "P167" | "P168" | "P169" | "P172")
}

// Backless timber seats, Dohwa and Ganseok platform photographs.
pub fn timber_seat(b: &Batch, d: f64, x: f64, f: f64, color: u32) {
    for o in [-1., 0., 1.] {
        b.box_(Mat::BASE, d, x + o * 0.168, f + 0.43, 0.155, 0.06, 1.86, color);
    }
    for s in [-1., 1.] {
        b.box_(Mat::STEEL, d + s * 0.62, x, f + 0.39, 0.46, 0.035, 0.07, 0x8c9192);
        for o in [-1., 1.] {
            b.box_(Mat::STEEL, d + s * 0.62, x + o * 0.2, f + 0.195, 0.045, 0.39, 0.07, 0x8c9192);
        }
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.1, 2.7, 0., 0xffffff, -HALF);
}

/// Wood of the one-piece seats with two arm rests, on bent steel plates, where one was
/// seen: Seoksu (#34954, #42740), Myeonghak (#34944), Hankuk Univ. of Foreign
/// Studies (#34839), Wolgye (#34858), Gunpo (#35038), Kwangwoon Univ. (#26744) and Bugae
/// (#34612).
fn slab_wood(id: &str) -> Option<u32> {
    if WEB_LOOK {
        return None;
    }
    Some(match id {
        "P145" => 0x7f5439,
        "P148" => 0x9c6a3f,
        "122" => 0x7c4a34,
        "118" => 0xc8954e,
        "P150" => 0xa5713f,
        "119" => 0xb98045,
        "151" => 0xb27a45,
        _ => return None,
    })
}
/// Where two seats were seen one after the other, and metres between their middles: end to
/// end at Bupyeong (#794), with a gap at Suwon (#798) and Gunpo (#18857). Estimates.
fn seats_follow(id: &str) -> Option<f64> {
    match id {
        "152" => Some(1.8),
        "P150" | "P155" => Some(2.4),
        _ => None,
    }
}
/// Onsu (#24532), under the concourse only. Keep the whole 1.8 m seat
/// inside the hall even after the offset that clears columns and machines.
fn onsu_dividers(id: &str, covered: &[Span], d: f64) -> bool {
    id == "145" && covered.iter().any(|&[a, z]| d - 0.9 >= a && d + 0.9 <= z)
}

/// The seat of the bay `n` of a platform, `dark` as `uneven::seat` has it.
fn platform_seat(b: &Batch, id: &str, n: f64, [d, x]: [f64; 2], f: f64, wood: u32, dark: u32) {
    // Bupyeong (#794, #24947): broad blocks of stone.
    if !WEB_LOOK && id == "152" {
        return stone_seat(b, d, x, f);
    }
    // At Bugae some stand on tubes (#29182).
    match slab_wood(id).filter(|_| id != "151" || n % 4. == 1.) {
        Some(slab) => platform_finish::slab_bench(b, d, x, f, uneven::tinted(slab, dark)),
        None => timber_seat(b, d, x, f, uneven::tinted(wood, dark)),
    }
}

/// Dobongsan (#783, #26750): thick timber top on two pale stone blocks.
fn stone_seat(b: &Batch, d: f64, x: f64, f: f64) {
    b.box_(Mat::BASE, d, x, f + 0.45, 0.44, 0.09, 1.7, 0xb98a55);
    for s in [-1., 1.] {
        b.box_(Mat::GRANITE, d + s * 0.5, x, f + 0.2, 0.4, 0.4, 0.42, 0xb9b6ae);
    }
    b.face(Mat::SHADOW, d, x, f + 0.03, 1.05, 2.4, 0., 0xffffff, -HALF);
}

fn tiled_post(b: &Batch, d: f64, x: f64, f: f64, top: f64, hall: &Hall) {
    let h = top - f;
    let y = (top + f) / 2.;
    let (joint, foot) = (0x77726a, 0x373634);
    if hall.round {
        b.pole(Mat::BASE, d, x, y, 0.41, h, hall.tile);
        for j in js::upto(1., h / 0.52, 1.) {
            b.pole(Mat::BASE, d, x, f + j * 0.52, 0.413, 0.014, joint);
        }
        if let Some(belt) = hall.belt {
            for q in [1.04, 1.56, 2.6] {
                b.pole(Mat::BASE, d, x, f + q + 0.13, 0.416, 0.25, belt);
            }
        }
        b.pole(Mat::BASE, d, x, f + 0.1, 0.42, 0.2, foot);
    } else {
        b.box_(Mat::BASE, d, x, y, 0.76, h, 0.76, hall.tile);
        if hall.stone {
            // Uijeongbu (#19352, #29249): rough stone, darker up to the waist.
            b.box_(Mat::BASE, d, x, f + 0.68, 0.768, 1.36, 0.768, 0x9b958a);
            b.face(Mat::SHADOW, d, x, f + 0.034, 2., 2.2, 0., 0xffffff, -HALF);
            return;
        }
        let joint = 0x8d857d;
        if hall.panel {
            // One large tile a side at Osan (#801).
            for j in js::upto(1., h / 0.72, 1.) {
                b.box_(Mat::BASE, d, x, f + j * 0.72, 0.766, 0.014, 0.766, joint);
            }
        } else if !hall.plain {
            for j in js::upto(1., h / 0.33, 1.) {
                b.box_(Mat::BASE, d, x, f + j * 0.33, 0.766, 0.012, 0.766, joint);
            }
            for o in [-0.19, 0., 0.19] {
                b.box_(Mat::BASE, d, x + o, y, 0.012, h, 0.766, joint);
                b.box_(Mat::BASE, d + o, x, y, 0.766, h, 0.012, joint);
            }
        }
        if let Some(belt) = hall.belt {
            let (at, h) = if hall.panel { (2.45, 0.17) } else { (2.17, 0.29) };
            b.box_(Mat::BASE, d, x, f + at, 0.772, h, 0.772, belt);
        }
        b.box_(Mat::BASE, d, x, f + 0.1, 0.78, 0.2, 0.78, foot);
    }
    b.face(Mat::SHADOW, d, x, f + 0.034, 2., 2.2, 0., 0xffffff, -HALF);
}

/// Changdong (#267): one row of thick plastered columns with haunched heads and
/// coloured guards towards both edges. The width is an estimate.
fn changdong_post(b: &Batch, d: f64, x: f64, f: f64) {
    const PLAIN: u32 = 0xb9bab7;
    let head = SLAB - 1.25;
    b.pole(Mat::BASE, d, x, (f + head) / 2., 0.56, head - f, 0xd9d6ce);
    b.pole(Mat::BASE, d, x, f + 0.07, 0.572, 0.14, 0x34332f);
    for s in [-1., 1.] {
        b.box_(Mat::PAINT, d, x + s * 0.545, f + 0.8, 0.07, 1.32, 0.5, 0x2e3a86);
        b.box_(Mat::PAINT, d, x + s * 0.545, f + 2.06, 0.07, 1.2, 0.5, 0xe3c63a);
    }
    let haunch = [P(x - 0.62, head), P(x - 1.02, SLAB - 0.3), P(x + 1.02, SLAB - 0.3), P(x + 0.62, head), P(x - 0.62, head)];
    b.sweep(Mat::CEMENT, d - 0.75, d + 0.75, &haunch, PLAIN, 2.4, 8.);
    for o in [-1., 1.] {
        let at = |x: f64, y: f64| b.coord(d + o * 0.75, x, y);
        b.quad(Mat::CEMENT, at(x - 0.62, head), at(x + 0.62, head), at(x + 1.02, SLAB - 0.3), at(x - 1.02, SLAB - 0.3), PLAIN, 2.4);
    }
    b.box_(Mat::LAMP, d - 0.6, x, head - 0.16, 0.2, 0.12, 0.12, 0xf3f0e4);
    b.box_(Mat::LAMP, d + 0.6, x, head - 0.16, 0.2, 0.12, 0.12, 0xf3f0e4);
    b.face(Mat::SHADOW, d, x, f + 0.034, 2.4, 2.6, 0., 0xffffff, -HALF);
}
/// Painted steel trusses under the mall (#267, #24792), midway between columns
/// over each island, with girders along them. Only shallow beams cross the
/// tracks, clear of the overhead line.
fn changdong_trusses(b: &Batch, a: f64, z: f64, pitch: f64, n: f64, aprons: &[Apron]) {
    let paint = 0x7d8283;
    let (high, low) = (SLAB - 0.12, SLAB - 0.92);
    for p in aprons {
        let l = p.left - 0.1;
        let w = p.right - p.left + 0.2;
        let panels = 2. * js::max(2., js::round(w / 3.4));
        let step = w / panels;
        for i in js::range_to(0., n) {
            let d = js::max(a + 0.4, js::min(z - 0.4, a + i * pitch));
            b.box_(Mat::PAINT, d, l + w / 2., low, w, 0.16, 0.2, paint);
            for j in js::range(0., panels) {
                let (p, q) = if j % 2. == 0. { (low, high) } else { (high, low) };
                b.rod(Mat::PAINT, b.coord(d, l + j * step, p), b.coord(d, l + (j + 1.) * step, q), 0.06, paint, 0.12);
            }
        }
        for t in [0.14, 0.38, 0.62, 0.86] {
            let x = l + w * t;
            let girder = [P(x - 0.13, SLAB - 0.62), P(x + 0.13, SLAB - 0.62), P(x + 0.03, SLAB - 0.56), P(x + 0.03, SLAB - 0.02)];
            b.sweep(Mat::PAINT, a + 0.4, z - 0.4, &girder, paint, 1., 8.);
        }
    }
}

/// Closed box following the tracks. `axis` is the middle of the four.
#[allow(clippy::too_many_arguments)]
pub fn shell(b: &Batch, a: f64, z: f64, l: f64, r: f64, low: f64, high: f64, color: u32, axis: &dyn Fn(f64) -> f64, key: Mat) {
    shell_with(b, a, z, l, r, low, high, color, axis, key, &[a, z], true);
}
/// `shell` with only some of its end walls. `bottom`이 거짓이면 밑면도 없다.
#[allow(clippy::too_many_arguments)]
fn shell_with(
    b: &Batch,
    a: f64,
    z: f64,
    l: f64,
    r: f64,
    low: f64,
    high: f64,
    color: u32,
    axis: &dyn Fn(f64) -> f64,
    key: Mat,
    ends: &[f64],
    bottom: bool,
) {
    let around = [P3(l, low, 0.8), P(l, high), P3(r, high, 1.05), P3(r, low, 0.8), P3(l, low, 0.42)];
    let around = &around[..if bottom { 5 } else { 4 }];
    b.sweep_with(key, a, z, around, color, 2.4, 8., Sweep { shift: Some(axis), ..Default::default() });
    for &d in ends {
        let x = axis(d);
        b.quad(key, b.coord(d, x + l, low), b.coord(d, x + r, low), b.coord(d, x + r, high), b.coord(d, x + l, high), color, 2.4);
    }
}

/// Names on a building over the tracks, and the hall behind one of its ends.
#[derive(Default)]
struct Over<'a> {
    name: Option<Mat>,
    band: Option<Mat>,
    /// Upright name on the pavement.
    blade: Option<Mat>,
    upper: Option<&'a concourse::Hall>,
    /// 승강장에서 이 건물로 오르는 계단. 끝나는 자리와 오르는 쪽이다.
    flights: &'a [(f64, f64)],
    /// 이 건물 밑에서 대합실 바닥의 구멍으로 오르는 계단.
    turned: &'a [(f64, f64)],
}
/// 대합실이 없는 쪽 끝 벽의 문 안. 빈 건물이 들여다보이지 않게 벽과 천장으로 막은 방이고, 걷는 사람은 안쪽
/// 벽에서 거리로 나간다. 방의 크기는 추정이라 `build_shaft`의 방처럼 꾸미고, 벽과 바닥만 `far_finish`를 따른다.
/// `into`는 건물 안쪽이다.
fn far_lobby(b: &Batch, at: f64, into: f64, deep: f64, [l, r]: [f64; 2]) {
    let plain = (Mat::BASE, 2.4, 0xd8d6cf, Mat::CEMENT, 0xb5b3ad);
    let code = &b.course.line.code;
    let id = &b.course.nearest(at).stop.code;
    let (side, pitch, wall, stone, floor) = far_finish(id).map_or(plain, |(clad, wall, floor)| {
        (clad.material(), clad.pitch(), wall, super::floor_hue::hall_stone(code, id, false).0, super::rail_halls::cool_stone(floor))
    });
    let (y, high) = (SLAB + 1.16, SLAB + 1.16 + DOOR_HEAD);
    let end = at + into * deep;
    let [a, z] = span(at - into * 0.2, end);
    b.sweep(stone, a, z, &[P(l, y + 0.004), P(r, y + 0.004)], floor, 2.4, 3.2);
    b.sweep(Mat::BASE, a, z, &[P(l, high), P(r, high)], 0xe2e1dc, 2.4, 3.2);
    for x in [l, r] {
        b.sweep(side, a, z, &[P(x, y), P3(x, high, 0.8)], wall, pitch, 3.2);
        b.box_(Mat::STEEL, at, x, y + DOOR_HEAD / 2., 0.08, DOOR_HEAD, 0.2, 0xb9bdbe);
    }
    b.box_(Mat::STEEL, at, (l + r) / 2., high, r - l + 0.08, 0.08, 0.2, 0xb9bdbe);
    b.quad(side, b.coord(end, l, y), b.coord(end, r, y), b.coord(end, r, high), b.coord(end, l, high), wall, pitch);
    b.box_(Mat::LAMP, at + into * deep / 2., (l + r) / 2., high - 0.03, 1.2, 0.03, 0.2, TUBE);
}
/// 계단 위를 사진으로 본 역에서 그 방의 벽 마감과 벽, 바닥의 색. 네 역 모두 계단이 대합실로 바로 트여 있어
/// 대합실의 마감이 계단 머리까지 이어진다. 색은 concourse.json의 값이다.
fn far_finish(id: &str) -> Option<(platform_finish::Wall, u32, u32)> {
    use platform_finish::Wall::{Panel, Square};
    Some(match id {
        // 흰 판벽과 밝은 바닥 (31246, 18873).
        "100-2" => (Panel, 0xe8e8e4, 0xcdc5b6),
        // 흰 판벽과 밝은 회색 돌 (31240, 26096).
        "100-3" => (Panel, 0xe6e7e5, 0xb6b5b1),
        // 베이지색 네모 타일과 갈색 도는 회색 돌 (30900, 35864).
        "146" => (Square, 0xd2c3b0, 0x978c83),
        // 회색 판벽과 짙은 회색 돌. 사진(31693)의 계단 둘레는 유리벽이라 벽은 대합실의 색을 따른 추정이다.
        "P147" => (Panel, 0xcfd2d1, 0x9a938c),
        _ => return None,
    })
}
/// 거리로 난 벽을 지도의 출구에 맞춘 자리.
struct Gate {
    /// 출구 가운데의 거리.
    d: f64,
    /// 축에서 잰 벽의 자리. 문 칸의 유리는 이보다 0.45 m 안에 선다.
    edge: f64,
    /// 뚫린 자리의 반폭과, 벽에서 안쪽 막음벽까지의 깊이.
    half: f64,
    deep: f64,
}
/// 오산의 서쪽 정면은 2번 출구의 문이 있는 벽이다. 벽을 축에서만 재면 상행과 하행의 벽이 땅 위에서 1 m쯤 어긋나고,
/// 하행에서는 벽이 문 앞을 막는다. 출구에서 재어 두 방향 모두 같은 자리에 세운다. 출구의 어귀가 정면의 기둥보다
/// 조금 나온다. 이 문을 밖에서 찍은 사진이 없어 벽과 문의 앞뒤 자리는 추정이다.
/// 평택지제의 서쪽 2번 출구도 이렇게 세운다. 사진(52903)의 문은 계단집 밑에 있어 유리 칸의 정면과는 모양이 다르다.
fn west_gate(c: &Course, st: &Platform, [l, r]: [f64; 2]) -> Option<Gate> {
    let station = match &*st.stop.code {
        "P160" if !WEB_LOOK => "오산",
        "P164" if !WEB_LOOK => "평택지제",
        _ => return None,
    };
    let e = entrances().find(|e| e.station == station && e.exit == "2")?;
    let (d, _) = cross_section(c, e.x, e.z, st.d);
    // 벽은 출구의 바깥 끝보다 0.25 m 밖이다. 배치와 땅의 옆 거리가 달라 그 점을 따로 옮긴다.
    let out = e.length / 2. + 0.25;
    let (at, x) = cross_section(c, e.x - js::sin(e.yaw) * out, e.z - js::cos(e.yaw) * out, d);
    let edge = x - middle(c, at);
    // 선형이 바뀌어 출구가 벽에서 멀어지면 벽을 끌고 가지 않는다.
    let near = js::abs(edge - if c.dir > 0. { r } else { l }) < 3.;
    near.then_some(Gate { d, edge, half: e.width / 2. + 0.1, deep: e.length + 0.45 })
}
fn hall_over(b: &Batch, st: &Platform, hall: &Hall, aprons: &[Apron], f: f64, over: Over) {
    let Over { name, band, blade, upper, flights, turned } = over;
    // The building beside the hall comes without boards. The name on the roof
    // does not tell them apart: Suwon and Anyang have none on the hall either.
    let beside = name.is_none() && band.is_none();
    let c = &*b.course;
    let [first, last] = span(st.d + c.dir * hall.from, st.d + c.dir * hall.to);
    let axis = |d: f64| middle(c, d);
    // The curved end stands on the slab beyond the walls of the block.
    let cut = hall.curved.map(|at| st.d + c.dir * at);
    let a = cut.filter(|_| c.dir < 0.).unwrap_or(first);
    let z = cut.filter(|_| c.dir > 0.).unwrap_or(last);
    let at_cut = |d: f64| cut.is_some_and(|cut| js::abs(d - cut) < 0.2);
    let [l, r] = if c.dir > 0. { [hall.left, hall.right] } else { [-hall.right, -hall.left] };
    let gate = west_gate(c, st, [l, r]);
    let [l, r] = match &gate {
        Some(gate) if c.dir > 0. => [l, gate.edge],
        Some(gate) => [gate.edge, r],
        None => [l, r],
    };
    let sweep = |key: Mat, a: f64, z: f64, points: &[ProfilePoint], color: u32, tile: f64| {
        b.sweep_with(key, a, z, points, color, tile, 8., Sweep { shift: Some(&axis), ..Default::default() });
    };
    let m = middle(c, st.d);
    let (s0, g0) = (siding_at(c, st.d), gap_at(c, st.d));
    let roads = [0., g0, s0, g0 - s0].map(|x| js::abs(x - m) + 3.3);
    let inside = js::max_of(roads.into_iter().chain(aprons.iter().flat_map(|p| [p.left, p.right]).map(|x| js::abs(x - m) + 0.5)));
    // The roads may move apart below a long hall. Its outer wall stays behind.
    let spread = if WEB_LOOK {
        0.
    } else {
        js::max_of(js::through(first, last, 4.).chain([last]).flat_map(|d| {
            let (m, s, g) = (middle(c, d), siding_at(c, d), gap_at(c, d));
            [0., g, s, g - s].map(|x| js::abs(x - m) + 3.3)
        }))
    };
    let free = |s: f64| {
        let room = if s < 0. { -l } else { r } - 1.;
        // The far road at Jemulpo swings out below the end towards Dowon, by
        // more than `gap_at` knows (clearance test, 1.6 m into its trains).
        let swing = if !WEB_LOOK && st.stop.code == "158" && s > 0. { 2.1 } else { 0. };
        js::max(js::max(inside, js::min(spread, room)), beside_yard(c, st, s)) + swing
    };
    // The ticket hall lays its own floor over the slab.
    let top = SLAB + if upper.is_some() { 1.11 } else { 1.16 };
    // Under the curved end the slab keeps to the platforms and their stairs.
    let mut slabs = vec![[a, z, l, r]];
    if cut.is_some() {
        slabs.push(if c.dir > 0. { [z, last, -20., 30.] } else { [first, a, -30., 20.] });
    }
    // 건물 밑에서 오르는 계단이 지나는 구멍: 선로를 따른 구간과, 승강장마다 배치의 두 옆.
    let well = upper.filter(|h| h.doors).and_then(|h| {
        const OUT: f64 = 0.03;
        let [near, far] = h.opposite()?;
        let [from, to] = span(h.track_d(near), h.track_d(far));
        let side = |[u, v]: [f64; 2]| if h.turn.is_none() { [u, v] } else { [h.left + h.right - v, h.left + h.right - u] };
        let mut sides: Vec<[f64; 2]> = h.holes().into_iter().map(side).map(|[u, v]| [u - OUT, v + OUT]).collect();
        js::sort_by(&mut sides, |p, q| p[0] - q[0]);
        Some(([from - OUT, to + OUT], sides))
    });
    for [p, q, u, v] in slabs {
        // 구멍의 앞과 뒤는 온 폭이고, 옆은 띠로 나눈다.
        let mut parts = vec![[p, q, u, v]];
        if let Some(([from, to], sides)) = well.as_ref().filter(|([from, to], _)| *from > p && *to < q) {
            let m = axis((from + to) / 2.);
            parts = vec![[p, *from, u, v], [*to, q, u, v]];
            let mut left = u;
            for [l, r] in sides {
                parts.push([*from, *to, left, l - m]);
                left = r - m;
            }
            parts.push([*from, *to, left, v]);
        }
        for [p, q, l, r] in parts {
            shell(b, p, q, l, r, SLAB, top, 0x8b8984, &axis, Mat::CEMENT);
            let (from, to) = (p + if p == first { 0.3 } else { 0. }, q - if q == last { 0.3 } else { 0. });
            let (l, r) = (l + if l == u { 0.3 } else { 0. }, r - if r == v { 0.3 } else { 0. });
            sweep(Mat::CEMENT, from, to, &[P3(l, SLAB - 0.012, 2.9), P3(r, SLAB - 0.012, 2.9)], 0x8b8984, 2.4);
        }
    }
    // The stairs of the platforms end at doors in one of the end walls.
    let door = upper.map(|h| if h.track_d(h.a) < (first + last) / 2. { first + 0.15 } else { last - 0.15 });
    let mut doors: Vec<[f64; 2]> = vec![];
    // Windows between and beside them.
    let mut panes: Vec<[f64; 2]> = vec![];
    if let Some(h) = upper {
        let side = |[u, v]: [f64; 2]| if h.turn.is_none() { [u, v] } else { [h.left + h.right - v, h.left + h.right - u] };
        doors = h.flights.iter().map(|flight| side(door_span(flight))).collect();
        js::sort_by(&mut doors, |u, v| u[0] - v[0]);
        panes = end_windows(&c.line.code, &st.stop.code, h).into_iter().map(side).collect();
    }
    let mut gaps = [&*doors, &*panes].concat();
    js::sort_by(&mut gaps, |u, v| u[0] - v[0]);
    // 반대쪽 끝에서 오른 계단도 문으로 끝난다. 대합실이 그 끝까지 차 있으면 그 앞까지만 들어간다(전곡).
    let far = upper.zip(door).filter(|_| !WEB_LOOK && cut.is_none()).and_then(|(h, door)| {
        let at = first + last - door;
        let into = js::sign(door - at);
        if !flights.iter().any(|(d, _)| js::abs(d - at) < 0.5) {
            return None;
        }
        let turned = |x: f64| if h.turn.is_none() { x } else { h.left + h.right - x };
        let reach = |[u, v]: [f64; 2]| {
            let out = h.mouths.iter().any(|&x| js::abs(turned(x) - (u + v) / 2.) < (v - u + concourse::MOUTH_WIDTH) / 2. + 0.1);
            (h.track_d(h.z + if out { h.mouth_run() } else { 0. }) - at) * into - 0.1
        };
        let own = |m: f64| aprons.iter().any(|p| js::abs((p.left + p.right) / 2. - m) < 0.6);
        let ways: Vec<_> = doors.iter().filter(|[u, v]| own((u + v) / 2.)).map(|&way| (way, js::min(3., reach(way)))).filter(|(_, deep)| *deep > 1.2).collect();
        (!ways.is_empty()).then_some((at, into, ways))
    });
    let far_gaps: Vec<[f64; 2]> = far.iter().flat_map(|(_, _, ways)| ways.iter().map(|(way, _)| *way)).collect();
    // 끝 벽마다 뚫린 자리.
    let gaps_at = |d: f64| -> &[[f64; 2]] {
        if door.is_some_and(|door| js::abs(d - door) < 0.01) {
            &gaps
        } else if far.as_ref().is_some_and(|(at, ..)| js::abs(d - at) < 0.01) {
            &far_gaps
        } else {
            &[]
        }
    };
    let pieces = |d: f64, left: f64, right: f64, low: f64| {
        let mut out = vec![];
        let mut from = left;
        if low < SLAB + 1.16 + DOOR_HEAD {
            for [u, v] in gaps_at(d) {
                out.push([from, *u]);
                from = *v;
            }
        }
        out.push([from, right]);
        out.retain(|[u, v]| v - u > 0.05);
        out
    };
    let mut ends = vec![a + 0.15, z - 0.15];
    ends.retain(|&d| door.is_none_or(|door| js::abs(d - door) > 0.01) && !at_cut(d) && far_gaps.is_empty());
    // 벽 상자의 밑면은 바닥판의 윗면에 겹쳐 보이지 않지만, 계단이 지나는 구멍이 있으면 그 구멍을 뚜껑처럼 덮는다.
    shell_with(b, a + 0.15, z - 0.15, l + 0.15, r - 0.15, top, hall.top, hall.wall, &axis, FRONT_PANEL, &ends, well.is_none());
    if let Some(cut) = cut {
        // The ticket hall runs on below; the block shows above the curved roof.
        let (x, e) = (axis(cut), cut - c.dir * 0.15);
        let p = |u: f64, y: f64| b.coord(e, x + u, y);
        let (u, v) = (l + 0.15, r - 0.15);
        b.quad(FRONT_PANEL, p(u, SLAB + 7.), p(v, SLAB + 7.), p(v, hall.top), p(u, hall.top), hall.wall, 2.4);
        let open = door.filter(|_| !doors.is_empty()).map(|door| [doors[0][0] - axis(door), doors[doors.len() - 1][1] - axis(door)]);
        curved_end(b, st.d, c.dir, top, hall, &axis, &free, open);
    }
    let near = door.filter(|&door| door > a && door < z);
    for door in near.into_iter().chain(far.as_ref().map(|(at, ..)| *at)) {
        let x = axis(door);
        let y = SLAB + 1.16;
        let head = y + DOOR_HEAD;
        let wall = |u: f64, v: f64, low: f64, high: f64| {
            b.quad(
                FRONT_PANEL,
                b.coord(door, u, low),
                b.coord(door, v, low),
                b.coord(door, v, high),
                b.coord(door, u, high),
                hall.wall,
                2.4,
            );
        };
        wall(x + l + 0.15, x + r - 0.15, head, hall.top);
        for [u, v] in pieces(door, x + l + 0.15, x + r - 0.15, y) {
            wall(u, v, top, head);
        }
        for &[u, v] in panes.iter().filter(|_| near == Some(door)) {
            wall(u, v, top, y + SILL);
        }
    }
    // 대합실이 그 끝까지 있으면 문 안은 대합실이다.
    if let Some((at, into, ways)) = far.as_ref().filter(|_| upper.is_none_or(|h| h.back.is_none())) {
        for &(way, deep) in ways {
            far_lobby(b, *at, *into, deep, way);
        }
    }
    let eave = hall.eave.unwrap_or(0.12);
    shell(b, a - eave, z + eave, l - eave, r + eave, hall.top, hall.top + 0.34, hall.trim.unwrap_or(hall.roof), &axis, Mat::BASE);
    hall_roof(b, a, z, l, r, hall, &axis);
    if let Some(head) = &hall.head {
        rising_end(b, a, z, l, r, c.dir, SLAB, hall, head, &axis);
    }
    if let Some(half) = hall.float {
        floating_roof(b, (a + z) / 2., l, r, half, hall, &axis);
    }
    // Bands and glazing for every storey, set just outside the walls.
    let floors = js::max(1., js::round((hall.top - SLAB - 1.5) / 4.1));
    let storey = (hall.top - SLAB - 1.3) / floors;
    let sides = [(l + 0.15, -1.), (r - 0.15, 1.)];
    for i in js::upto(0., floors, 1.) {
        let low = SLAB + 1.3 + i * storey;
        let mid = low + storey * 0.55;
        let h = storey * js::min(hall.pane, 0.84);
        for (x, s) in sides {
            let pane = if hall.bay.is_none() { Mat::STEEL } else { FRONT_PANEL };
            sweep(
                pane,
                a + 1.2,
                z - 1.2,
                &[P(x + s * 0.04, mid - h / 2.), P(x + s * 0.04, mid + h / 2.)],
                hall.bay.unwrap_or(hall.glass),
                1.,
            );
            sweep(Mat::BASE, a, z, &[P(x + s * 0.05, low), P(x + s * 0.05, low + 0.34)], hall.stripe, 1.);
        }
        for (d, s) in [(a + 0.15, -1.), (z - 0.15, 1.)] {
            if at_cut(d) {
                continue;
            }
            let across = |key: Mat, y: f64, w: f64, h: f64, color: u32| {
                let m = axis(d) + (l + r) / 2.;
                for [u, v] in pieces(d, m - w / 2., m + w / 2., y - h / 2.) {
                    b.box_(key, d + s * 0.03, (u + v) / 2., y, v - u, h, 0.1, color);
                }
                // Over and under the windows it goes on.
                let floor = SLAB + 1.16;
                for &[u, v] in panes.iter().filter(|_| i == 0. && door == Some(d)) {
                    for (low, high) in [(y - h / 2., js::min(y + h / 2., floor + SILL)), (js::max(y - h / 2., floor + DOOR_HEAD), y + h / 2.)] {
                        if high - low > 0.02 {
                            b.box_(key, d + s * 0.03, (u + v) / 2., (low + high) / 2., v - u, high - low, 0.1, color);
                        }
                    }
                }
            };
            across(Mat::STEEL, mid, r - l - 2.6, h, hall.glass);
            across(Mat::BASE, low + 0.17, r - l - 0.2, 0.34, hall.stripe);
            let n = js::floor((r - l - 2.6) / 3.1);
            for j in js::through(0., n, 1.) {
                let x = axis(d) + (l + r) / 2. + (j - n / 2.) * 3.1;
                if i == 0. && gaps_at(d).iter().any(|[u, v]| x > u - 0.2 && x < v + 0.2) {
                    continue;
                }
                b.box_(Mat::BASE, d + s * 0.07, x, mid, 0.34, h + 0.05, 0.12, hall.wall);
            }
        }
        let n = js::floor((z - a - 2.4) / 4.6);
        for j in js::through(0., n, 1.) {
            let d = (a + z) / 2. + (j - n / 2.) * 4.6;
            let x = axis(d);
            for (q, s) in sides {
                // Dowon (#25138, #47193): blue tiles with two narrow windows a bay.
                if hall.bay.is_none() {
                    b.box_(Mat::BASE, d, x + q + s * 0.07, mid, 0.12, h + 0.05, 0.42, hall.wall);
                } else if j < n {
                    for o in [1.3, 3.3] {
                        b.box_(Mat::STEEL, d + o, axis(d + o) + q + s * 0.05, mid, 0.1, h * 0.82, 1.15, hall.glass);
                    }
                }
            }
        }
    }
    if st.stop.code == "155" {
        for (x, s) in sides {
            if js::abs(x) > free(s) {
                arcade(b, a, z, x, s, SLAB, hall, &axis);
            }
        }
    }
    if hall.vault > 0. {
        let m = (l + r) / 2.;
        let w = (r - l) * 0.36;
        let points: Vec<_> = (0..=12)
            .map(|i| {
                let t = -1. + i as f64 / 6.;
                P(m + w * t, hall.top + 0.3 + hall.vault * js::sqrt(js::max(0., 1. - t * t)))
            })
            .collect();
        sweep(Mat::BASE, a + 1., z - 1., &points, hall.roof, 1.);
        for d in [a + 1., z - 1.] {
            let x = axis(d);
            for i in (1..12).step_by(2) {
                let top = |j: usize| b.coord(d, x + points[j][0], points[j][1]);
                let foot = |j: usize| b.coord(d, x + points[j][0], hall.top + 0.3);
                b.quad(Mat::STEEL, foot(i - 1), foot(i + 1), top(i + 1), top(i - 1), hall.glass, 1.);
            }
        }
    } else if hall.bow.is_none() && hall.hip.is_none() && hall.float.is_none() && hall.head.is_none() {
        for t in [0.3, 0.68] {
            for k in [-0.2, 0.24] {
                let d = a + (z - a) * t;
                b.box_(Mat::BASE, d, axis(d) + (l + r) / 2. + k * (r - l), hall.top + 0.95, 2.5, 1.24, 4.6, 0xbec0bb);
            }
        }
    }
    // Jemulpo (#23351, #24556): a green glass drum with pale mullions, about a
    // sixth of the length of the front, close behind the one of exit 1.
    if let Some(color) = hall.drum {
        let d = (a + z) / 2.;
        let (wide, tall) = (8.6, 11.);
        let x = axis(d) + if c.dir > 0. { l + wide + 2.4 } else { r - wide - 2.4 };
        let y = hall.top + 0.34;
        b.pole(Mat::STEEL, d, x, y + tall / 2., wide, tall, color);
        for h in [0., 0.25, 0.5, 0.75, 1.] {
            let rim = if h == 1. { hall.block.unwrap_or(0xc9d2cd) } else { 0x9fb5ae };
            b.pole(Mat::BASE, d, x, y + h * tall + 0.08, wide + 0.07, 0.16, rim);
        }
        for i in js::range(0., 24.) {
            let t = i * PI / 12.;
            b.box_(Mat::BASE, d + js::sin(t) * (wide + 0.02), x + js::cos(t) * (wide + 0.02), y + tall / 2., 0.1, tall, 0.1, 0x9fb5ae);
        }
    }
    // Upright name on the pavement. The side and the distance are estimates.
    if blade.is_some() {
        let s = -c.dir;
        let d = (a + z) / 2. + c.dir * ((z - a) / 2. - 4.);
        let x = axis(d) + if s < 0. { l } else { r } + s * 7.5;
        let at = b.coord(d, x, 0.);
        if verge_land(c).is_none_or(|land| (land.planting_clear)(at.x, at.z, 1.)) {
            pylon(b, blade, d, x, 7.6);
        }
    }
    // Name board on a frame, lettered towards both sides of the tracks.
    if let (Some(name), Some(color)) = (name, hall.disc) {
        // One over each street front (#27806).
        let d = (a + z) / 2. - c.dir * if hall.oriel.is_some() { 14. } else { 0. };
        for s in [-1., 1.] {
            let out = if hall.oriel == Some(s * c.dir) { 6.4 } else { -1.1 };
            let lift = if out > 0. { 1.8 } else { 0.7 };
            disc_sign(b, d, axis(d) + if s < 0. { l } else { r } + s * out, hall.top + lift, name, color, 0x3e7f93);
        }
    } else if let Some(name) = name.filter(|_| st.stop.code != "P160" && !facade_name(&st.stop.code) && (WEB_LOOK || st.stop.code != "152")) {
        // Uijeongbu (#18963) and Jiksan (#19099): over one front.
        // Jemulpo (#23351): beside the drum. Hoegi (#25645): on the block by the stairs.
        let hoegi = st.stop.code == "123";
        let drum = hall.drum.is_some();
        let side = if hall.curved.is_some() {
            c.dir
        } else if st.stop.code == "P167" || drum {
            -c.dir
        } else if hoegi {
            c.dir
        } else {
            0.
        };
        let d = if drum {
            (a + z) / 2. + c.dir * 12.
        } else if hoegi {
            st.d - c.dir * 28.
        } else if !WEB_LOOK && st.stop.code == "151" {
            // East of the great barrel (#18973).
            st.d - c.dir * 8.
        } else {
            (a + z) / 2.
        };
        let inset = if hoegi { -6.8 } else { 1.4 };
        let x = axis(d) + if side == 0. { (l + r) / 2. } else { (if side < 0. { l } else { r }) - side * inset };
        let rise = match (hall.bow, hall.hip) {
            _ if hall.vault > 0. => hall.vault,
            (Some(_), _) => 4.1,
            (None, Some(_)) => 2.7,
            (None, None) => 0.,
        };
        let y = hall.top + 0.34 + rise * 0.98 + 1.95 + if drum { 2.4 } else { 0. };
        let big = if st.stop.code == "110" { 1.5 } else { 1. };
        let level = y + (big - 1.) * 1.25;
        b.box_(Mat::PAINT, d, x, level, 0.5, 2.5 * big, 6.7 * big, 0xc9cdcd);
        for s in [-1., 1.] {
            b.face(name, d, x + s * 0.272, level, 6.5 * big, 2.4375 * big, s * HALF, WHITE, 0.);
            let (drop, h) = if drum { (2.8, 3.4) } else { (1.75, 1.3) };
            for k in [-2.4, 0., 2.4] {
                b.box_(Mat::STEEL, d + k, x + s * 0.2, y - drop, 0.09, h, 0.09, 0x7d8486);
            }
        }
    }
    // Shops and stairwells occupy the ground floor on both sides of the cut.
    // Uiwang (#19094, #25961): an orange drum beside the entrance. The one of
    // Dowon (#25511, #25138) is tiled like the walls.
    // In the app Uiwang has its drum only in the east, see `uiwang_front`.
    if let Some(corner) = hall.corner.filter(|_| WEB_LOOK || st.stop.code != "P152") {
        for (s, edge) in [(-1., l), (1., r)] {
            let d = (a + z) / 2. + c.dir * s * ((z - a) / 2. - 6.);
            let x = axis(d) + (edge - s * 5.4);
            let y = hall.top + 1.3;
            // Down to the street where rooms stand below.
            let foot = if js::abs(edge) - free(s) < 12. { SLAB + 1.2 } else { -1.7 };
            b.pole(FRONT_PANEL, d, x, (foot + y) / 2., 6.1, y - foot, corner);
            for i in js::range(0., floors) {
                b.pole(Mat::STEEL, d, x, SLAB + 1.3 + (i + 0.55) * storey, 6.13, storey * 0.34, hall.bay.unwrap_or(hall.glass));
            }
            b.pole(Mat::BASE, d, x, y + 0.1, 6.25, 0.22, 0xd9d6cf);
        }
    }
    let centre = (a + z) / 2.;
    for (s, edge) in [(-1., l), (1., r)] {
        let near = free(s);
        if !WEB_LOOK && st.stop.code == "152" {
            let [q, v] = if s < 0. { [l + 0.5, -near] } else { [near, r - 0.5] };
            shell(b, a + 0.8, z - 0.8, q, v, -3.6, SLAB, hall.wall, &axis, FRONT_PANEL);
            let front = StreetFace::new(b, centre, edge, s, &axis);
            if s == c.dir {
                bupyeong_north(&front, (z - a) / 2., 62.);
            } else {
                bupyeong_south(&front, hall.top - front.level);
            }
            continue;
        }
        if !WEB_LOOK && st.stop.code == "P147" && s == c.dir && beside {
            // The last yard road under its south end lies 19 m from the middle
            // (seoul-yards.bin), further out than below the hall.
            let near = js::max(near, 21.8);
            shell(b, a + 0.8, z - 0.8, js::min(s * near, edge), js::max(s * near, edge), -3.6, SLAB, hall.wall, &axis, FRONT_PANEL);
            let front = StreetFace::new(b, centre, edge, s, &axis);
            anyang_store(&front, (z - a) / 2., edge * s - near, hall.top - front.level);
            continue;
        }
        if !WEB_LOOK && st.stop.code == "P147" && s == c.dir {
            let front = StreetFace::new(b, centre, edge, s, &axis);
            if edge * s > near {
                let [q, v] = if s < 0. { [l + 0.5, -near] } else { [near, r - 0.5] };
                shell(b, a + 0.8, z - 0.8, q, v, -3.6, SLAB, hall.wall, &axis, FRONT_PANEL);
            }
            anyang_front(&front, (z - a) / 2., hall.top - front.level);
            continue;
        }
        if !WEB_LOOK && st.stop.code == "P155" && (beside || s != c.dir) {
            let front = StreetFace::new(b, centre, edge, s, &axis);
            if beside && s == c.dir {
                shell(b, a + 0.8, z - 0.8, js::min(s * near, edge), js::max(s * near, edge), -3.6, SLAB, hall.wall, &axis, FRONT_PANEL);
                suwon_west(&front, (z - a) / 2., SLAB - front.level, hall.top - front.level);
                continue;
            }
            let [q, v] = if s < 0. { [l + 0.5, -near] } else { [near, r - 0.5] };
            shell(b, a + 0.8, z - 0.8, q, v, -3.6, SLAB, hall.wall, &axis, FRONT_PANEL);
            if !beside {
                suwon_east(&front, (z - a) / 2., hall.top - front.level);
            }
            continue;
        }
        if !WEB_LOOK && st.stop.code == "148" && s == c.dir {
            let [q, v] = if s < 0. { [l + 0.5, -near] } else { [near, r - 0.5] };
            shell(b, a + 0.8, z - 0.8, q, v, -3.6, SLAB, hall.wall, &axis, FRONT_PANEL);
            bucheon_tiles(b, a + 0.8, z - 0.8, s * near, s, f, &axis);
            let front = StreetFace::new(b, centre, edge, s, &axis);
            bucheon_north(&front, (z - a) / 2., hall.top - front.level);
            continue;
        }
        if !WEB_LOOK && st.stop.code == "148" {
            // The rest of the south wall stays as it is, see below.
            bucheon_south(&StreetFace::new(b, centre, edge, s, &axis), -23.);
        }
        if !WEB_LOOK && st.stop.code == "P164" && s == -c.dir {
            let [q, v] = if s < 0. { [l + 0.5, -near] } else { [near, r - 0.5] };
            shell(b, a + 0.8, z - 0.8, q, v, -3.6, SLAB, hall.wall, &axis, FRONT_PANEL);
            let front = StreetFace::new(b, centre, edge, s, &axis);
            jije_front(&front, (z - a) / 2., hall.top - front.level);
            continue;
        }
        if !WEB_LOOK && st.stop.code == "P152" && s == -c.dir {
            let [q, v] = if s < 0. { [l + 0.5, -near] } else { [near, r - 0.5] };
            shell(b, a + 0.8, z - 0.8, q, v, -3.6, SLAB, hall.wall, &axis, FRONT_PANEL);
            let front = StreetFace::new(b, centre, edge, s, &axis);
            uiwang_front(&front, (z - a) / 2., hall.top - front.level);
            continue;
        }
        if !WEB_LOOK && st.stop.code == "P163" && s == -c.dir {
            let [q, v] = if s < 0. { [l + 0.5, -near] } else { [near, r - 0.5] };
            shell(b, a + 0.8, z - 0.8, q, v, -3.6, SLAB, hall.wall, &axis, FRONT_PANEL);
            // Way in 1 on the map, 1.8 m before the middle of the hall.
            let front = StreetFace::new(b, centre - c.dir * 1.8, edge, s, &axis);
            seojeongri_front(&front, [(z - a) / 2. + 1.8, (z - a) / 2. - 1.8], hall.top - front.level);
            continue;
        }
        if !WEB_LOOK && st.stop.code == "P159" && s == -c.dir {
            // Only 24 m of the hall come forward to the square in the east. The wall
            // stands 14.4 m from the middle, so that the doors of the stairs fit.
            let front = StreetFace::new(b, st.d + c.dir * osandae_front::MIDDLE, edge, s, &axis);
            sweep(FRONT_PANEL, a, z, &[P(edge + s * 0.1, SLAB - 0.6), P(edge + s * 0.1, hall.top)], hall.wall, 2.4);
            osandae_front(&front, 11.7, SLAB + 0.05 - front.level);
            continue;
        }
        if !WEB_LOOK && st.stop.code == "150" {
            shell(b, a + 0.8, z - 0.8, js::min(s * near, edge - s * 0.5), js::max(s * near, edge - s * 0.5), -3.6, SLAB, hall.wall, &axis, FRONT_PANEL);
            if s == c.dir {
                // The deck for buses, OSM 1113337742, on the frame of the hall.
                songnae_deck(&StreetFace::new(b, st.d - c.dir * 77.5, s * 20.6, s, &axis), 80.5, 29.);
            } else {
                let front = StreetFace::new(b, centre, edge, s, &axis);
                songnae_south(&front, (z - a) / 2., hall.top - front.level);
            }
            continue;
        }
        // Gasan stands on posts in the west; the rooms and stairs are in the east.
        if st.stop.code == "P142" && s == -c.dir {
            gasan_street(b, st.d, c.dir, s, hall, &axis, band);
            continue;
        }
        if !WEB_LOOK && st.stop.code == "143" {
            let edge = edge - s * ROOM;
            if edge * s > near + 1. {
                shell(b, a + 0.8, z - 0.8, js::min(s * near, edge), js::max(s * near, edge), -3.6, SLAB, hall.wall, &axis, FRONT_PANEL);
            }
            continue;
        }
        let bay = hall.oriel == Some(s * c.dir);
        let bowed = if bay { juan_bulge(0.09) - 0.1 } else { 0. };
        if hall.porch.is_some() && edge * s >= near {
            let top = centre + c.dir * if bay { -3.6 } else { 3.6 };
            barrel_stair(b, top, c.dir, edge + s * (bowed - 0.15), s, SLAB + 1.16, hall, &axis, band);
        }
        if let Some(lift) = hall.lift.as_ref().filter(|_| edge * s >= near) {
            lift_tower(b, centre - c.dir * 6.5, edge - s * 0.15, s, hall, lift, &axis);
        }
        if st.stop.code == "P160" && s == -c.dir {
            osan_front(b, centre - c.dir * 6., edge, s, c.dir, &axis, name, band);
        }
        if st.stop.code == "P157" && s == -c.dir {
            byeongjeom_front(b, centre, edge, s, hall, &axis);
        }
        if bay {
            juan_front(b, a, z, edge, s, c.dir, hall, &axis);
            oriel(b, centre - c.dir * 14., edge + s * (juan_bulge(0.34) - 0.9), s, SLAB + 1.16, hall, &axis, 1.7);
        }
        if let Some(portal) = hall.portal.as_ref().filter(|_| WEB_LOOK && st.stop.code == "151") {
            let wide = js::min(8.2, edge * s - near - 0.3);
            bugae_porch(b, if c.dir > 0. { z } else { a }, c.dir, edge, s, wide, portal, &axis, band);
        }
        if let Some(paint) = hall.brow {
            brow(b, centre - c.dir * 20., edge - s * 0.15, s, hall, paint, &axis);
        }
        // Dujeong has its arch outside the yard but no rooms behind it.
        // Seojeong-ri has its tower only in the east.
        let arch = hall.arch.as_ref().filter(|_| WEB_LOOK || st.stop.code != "P163");
        if let Some(arch) = arch.filter(|_| edge * s > near) {
            arch_front(b, centre, edge, s, arch, &axis, hall.glass, band, name.filter(|_| facade_name(&st.stop.code)));
        }
        if st.stop.code == "123" {
            // Covered stairs on both sides; the south one hides three of the piers.
            // The north one starts at the tall block (#27013). The south one ends
            // at exit 2 on the map, with the hall reaching on past it (#1175, #1439).
            let north = s == c.dir;
            let top = st.d + c.dir * if north { -22.6 } else { -58. };
            if !north {
                hoegi_piers(b, a, z, edge, s, &axis, span(top + s * -2., top + s * 25.5));
            }
            hoegi_stair(b, top, edge, s, SLAB + 1.16, &axis, band);
        }
        // 외대앞 2번 출구는 대합실의 동쪽 밑에 있다. 여기에 벽을 세우면 상행에서만 출구가 막힌다.
        // 회룡 3번은 선로보다 5.7 m 낮은 길에서 대합실 밑으로 든다(사진 28186). 벽의 밑면이 그 앞바닥 1.3 m 위에 걸린다.
        // 밑에 있는 방의 모양은 사진이 없어 비워 둔다.
        let way_in = match &*st.stop.code {
            "122" => s == -c.dir,
            "111" => s == c.dir,
            _ => false,
        };
        if edge * s - near < 3.6 || !WEB_LOOK && way_in {
            continue;
        }
        if st.stop.code == "P142" {
            gasan_posts(b, a, z, near, edge * s, s, SLAB, &axis);
            continue;
        }
        let [q, v] = if s < 0. { [l + 0.5, -near] } else { [near, r - 0.5] };
        let gate = gate.as_ref().filter(|_| s == c.dir);
        if let Some(gate) = gate {
            // 문 칸을 비운 네 덩이. 양옆의 끝 벽이 문 안의 옆벽이 되고, 뒤의 덩이가 막음벽, 위의 덩이가 천장이 된다.
            let (p, u) = (gate.d - gate.half, gate.d + gate.half);
            for [from, to] in [[a + 0.8, p], [u, z - 0.8]] {
                shell(b, from, to, q, v, -3.6, SLAB, hall.wall, &axis, FRONT_PANEL);
            }
            let back = edge - s * gate.deep;
            if back * s > near + 0.1 {
                shell(b, p, u, js::min(s * near, back), js::max(s * near, back), -3.6, SLAB, hall.wall, &axis, FRONT_PANEL);
            }
            // 출구의 지붕은 땅에서 3 m 남짓 위에 있다.
            let head = js::max(1.5, street(b, gate.d, axis(gate.d) + edge) + 3.2);
            let wall = edge - s * 0.5;
            shell(b, p, u, js::min(back, wall), js::max(back, wall), head, SLAB, hall.wall, &axis, FRONT_PANEL);
        } else {
            shell(b, a + 0.8, z - 0.8, q, v, -3.6, SLAB, hall.wall, &axis, FRONT_PANEL);
        }
        if bay {
            continue;
        }
        if st.stop.code == "148" {
            bucheon_tiles(b, a + 0.8, z - 0.8, s * near, s, f, &axis);
        }
        if st.stop.code == "123" {
            // OSM draws a block 8 m wide before the north wall, beside the stairs.
            let [p, q] = span(st.d - c.dir * 32.2, st.d - c.dir * 23.9);
            let [u, v] = if s < 0. { [l - 8.6, l + 0.2] } else { [r - 0.2, r + 8.6] };
            shell(b, p, q, u, v, -1.7, hall.top + 1.2, hall.wall, &axis, FRONT_PANEL);
            sweep(Mat::BASE, p - 0.1, q + 0.1, &[P(u - 0.1, hall.top + 1.2), P(v + 0.1, hall.top + 1.2)], hall.roof, 1.);
            sweep(FRONT_PANEL, a, z, &[P(edge + s * 0.1, -1.7), P(edge + s * 0.1, SLAB + 1.)], hall.wall, 2.4);
            continue;
        }
        if st.stop.code == "P167" && s == -c.dir {
            jiksan_front(b, a, z, edge, s, hall, &axis, band);
            continue;
        }
        if let Some(glass) = hall.mouth {
            front_mouth(b, centre - c.dir * 13., edge - s * 0.5, s, glass, &axis, band);
            continue;
        }
        if hall.curved.is_some() {
            // Uijeongbu (#18963, #36074): the walls beside the curved end are blank.
            sweep(FRONT_PANEL, a, z, &[P(edge + s * 0.3, -1.7), P(edge + s * 0.3, hall.top)], hall.wall, 2.4);
            continue;
        }
        let panes = gate.map_or(vec![[a + 2., z - 2.]], |gate| vec![[a + 2., gate.d - gate.half], [gate.d + gate.half, z - 2.]]);
        for [p, q] in panes {
            sweep(Mat::STEEL, p, q, &[P(edge - s * 0.45, -1.7), P(edge - s * 0.45, 1.2)], hall.glass, 1.);
        }
        // A front of its own carries the name instead.
        let (bowed, swept) = (hall.bowed == Some(s * c.dir), hall.swept == Some(s * c.dir));
        let common = hall.block.is_none() && arch.is_none() && !bowed && !swept;
        let opening = gate.map(|gate| [gate.d, gate.half]);
        hall_front(b, a + 0.8, z - 0.8, edge - s * 0.45, s, hall, &axis, band.filter(|_| common), opening);
        if bowed {
            bowed_front(b, centre, edge, s, (z - a) / 2. - 2., hall, &axis, band);
        }
        if swept {
            swept_roof(b, centre, edge, s, -s * c.layout_sign(st.d), (z - a) / 2. - 1., hall, &axis, band);
        }
        if let Some(paint) = hall.block {
            front_block(b, centre, edge, s, hall, paint, &axis, band);
        }
        let awning = [P(edge - s * 0.45, 1.5), P(edge + s * 1.1, 1.5), P(edge + s * 1.1, 1.85), P(edge - s * 0.45, 1.85)];
        sweep(Mat::BASE, a + 1., z - 1., &awning, hall.stripe, 1.);
    }
    // Transverse beams and the posts on the platforms and outside the tracks.
    let n = js::max(2., js::round((last - first) / 8.4));
    let pitch = (last - first) / n;
    let start = platform_end(c, st, -1.);
    let end = platform_end(c, st, 1.);
    for i in js::upto(0., n, 1.) {
        let d = first + (i + 0.5) * pitch;
        let x = axis(d);
        let [u, v] = if d > a && d < z {
            [l, r]
        } else if c.dir > 0. {
            [-20., 30.]
        } else {
            [-30., 20.]
        };
        if let Some((_, sides)) = well.as_ref().filter(|([from, to], _)| d + 0.3 > *from && d - 0.3 < *to) {
            // 계단이 오르는 구멍에서 끊긴다.
            let mut left = x + u + 0.2;
            for [l, r] in sides.iter().copied().chain([[x + v - 0.2; 2]]) {
                b.box_(Mat::CEMENT, d, (left + l) / 2., SLAB - 0.17, l - left, 0.34, 0.6, 0x6f6e6a);
                left = r;
            }
        } else {
            b.box_(Mat::CEMENT, d, x + (u + v) / 2., SLAB - 0.17, v - u - 0.4, 0.34, 0.6, 0x6f6e6a);
        }
        for s in [u + 0.9, v - 0.9] {
            let near = free(js::sign(s));
            if js::abs(s) > near - 0.6 && js::abs(s) - near < 3. {
                b.box_(Mat::CEMENT, d, x + s, (SLAB - 3.4) / 2., 0.8, SLAB + 3.4, 0.9, 0xb1aea6);
            }
        }
        if d < start + 1. || d > end - 1. {
            continue;
        }
        for p in aprons {
            let w = p.right - p.left;
            let m = (p.left + p.right) / 2.;
            // 건물 밑의 계단이나 그 발치 앞에서는 가운데의 기둥이 가는 기둥 한 쌍으로 갈라진다. 굵기와 자리는 추정이다.
            let split = turned.iter().any(|&(top, s)| {
                let [from, to] = span(top + s * 0.5, top - s * (FLIGHT + 3.));
                d > from && d < to
            });
            if split {
                let o = flight_width(&st.stop.code, w, None) / 2. + 0.27;
                for s in [-1., 1.] {
                    b.box_(Mat::BASE, d, m + s * o, (SLAB - 0.3 + f) / 2., 0.3, SLAB - 0.3 - f, 0.3, hall.tile);
                }
            } else if st.stop.code == "116" {
                changdong_post(b, d, m, f);
            } else if st.stop.code == "121" {
                // Sinimun (#26742): the columns stand at the outer wall.
                tiled_post(b, d, m + js::sign(m - x) * (w / 2. - 0.52), f, SLAB - 0.3, hall);
            } else if st.stop.code == "158" && !WEB_LOOK {
                // Jemulpo (#2041, #7363, #24540): nearer to the express trains. The distance
                // is estimated.
                tiled_post(b, d, m - js::sign(m - x) * js::max(0., js::min(1.5, w / 2. - 1.2)), f, SLAB - 0.3, hall);
            } else if w > 7.2 {
                let row = w / 2. - 2.15;
                tiled_post(b, d, m - row, f, SLAB - 0.3, hall);
                tiled_post(b, d, m + row, f, SLAB - 0.3, hall);
            } else {
                tiled_post(b, d, m, f, SLAB - 0.3, hall);
            }
        }
    }
    let from = js::max(first, start);
    let to = js::min(last, end);
    if st.stop.code == "116" {
        changdong_trusses(b, from, to, pitch, n, aprons);
    }
    if to - from < 2. {
        return;
    }
    for p in aprons {
        let m = (p.left + p.right) / 2.;
        let w = p.right - p.left;
        if let Some(ceiling) = hall.ceiling {
            let y = SLAB - 1.06;
            let tray = [P(p.left - 0.1, y + 0.6), P(p.left - 0.1, y), P(p.right + 0.1, y), P(p.right + 0.1, y + 0.6)];
            // Anyang (#281, #24555): the tubes light the grey sheets.
            let glow = match &*st.stop.code {
                "P147" => Some(1.35),
                "110" => Some(1.6),
                _ => None,
            };
            let lit = |_: f64, _: f64, _: f64| glow.unwrap_or(1.);
            let lum = glow.map(|_| &lit as &dyn Fn(f64, f64, f64) -> f64);
            b.sweep_with(Mat::BASE, from, to, &tray, ceiling, 1., 8., Sweep { lum, ..Default::default() });
            for k in js::upto(1., w / 0.9, 1.) {
                let x = p.left + k * 0.9;
                b.sweep(Mat::BASE, from, to, &[P(x - 0.012, y - 0.006), P(x + 0.012, y - 0.006)], 0x6d6a64, 1., 8.);
            }
            if st.stop.code == "158" {
                jemulpo_ceiling(b, p.left, p.right, from, to, y);
            }
        }
        for s in [-1., 1.] {
            let x = m + s * (w / 2. - 1.05);
            let y = if hall.ceiling.is_none() { SLAB - 1.2 } else { SLAB - 1.13 };
            // The tubes of Anyang (#281) and Bucheon (#4335, #4336) run on without a gap.
            let whole = matches!(&*st.stop.code, "P147" | "148");
            if whole {
                b.box_(Mat::LAMP, (from + to) / 2., x, y, 0.15, 0.05, to - from - 1.2, TUBE);
            }
            for d in js::upto(from + 1.6, to - 1., 3.1) {
                if !whole {
                    b.box_(Mat::LAMP, d, x, y, 0.15, 0.05, 1.3, TUBE);
                }
                if hall.ceiling.is_none() {
                    b.box_(Mat::STEEL, d, x, (y + SLAB) / 2., 0.03, SLAB - y, 0.03, 0x747a7b);
                }
            }
        }
    }
}

// Jihaeng (#2521, #18738) and Dongducheon Jungang (#1046): one barrel over
// both islands. Glass follows the shoulders down to a parapet outside the
// outer roads, with a strip of rooflights along the crown.
const RIB: [[f64; 2]; 9] =
    [[0., 9.7], [3.1, 9.6], [7., 9.15], [11.2, 8.35], [14.2, 7.45], [16., 6.25], [16.95, 4.7], [17.2, 2.9], [17.2, 1.15]];
fn barrel(b: &Batch, a: f64, z: f64, x: f64, half: f64, look: &Look) {
    let at = |i: usize| [RIB[i][0] * half / 17.2, RIB[i][1]];
    let steel = look.beam.unwrap_or(0xb9bdba);
    let under = look.ceiling.unwrap_or(0x9a9d9a);
    let line = |s: f64, p: usize, q: usize, h: f64, k: f64| (p..=q).map(|i| P3(x + s * at(i)[0], at(i)[1] + h, k)).collect::<Vec<_>>();
    let sweep = |key: Mat, points: &[ProfilePoint], color: u32| b.sweep(key, a, z, points, color, 1., 8.);
    let crown = |h: f64, k: f64| {
        let mut crown = line(-1., 0, 1, h, k);
        crown.reverse();
        crown.extend(line(1., 1, 1, h, k));
        crown
    };
    // Yangju (#30097, #60, #33732, #25127) is closed: sheets up to the ridge,
    // white walls with louvres over a row of windows, and small roof lights.
    let code = &*b.course.nearest((a + z) / 2.).stop.code;
    let closed = code == "107";
    // Onyangoncheon (#5297, #29631, #46433): sheets from the shoulders to a
    // narrow light along the ridge, on tube trusses.
    let onyang = code == "P176";
    if onyang {
        sweep(Mat::GLASS, &[P(x - 0.55, 9.77), P(x, 9.79), P(x + 0.55, 9.77)], 0xeaf1ee);
        for s in [-1., 1.] {
            b.sweep(ROOF_DECK, a, z, &[P(x + s * 0.55, 9.74), line(s, 1, 1, 0.05, 1.)[0]], under, 0.8, 8.);
        }
    } else if closed {
        sweep(Mat::BASE, &crown(0.05, 1.8), under);
        sweep(open_concrete::roof(b), &crown(0.15, 1.), 0x8f9a9c);
        for d in js::upto(a + 6.4, z - 2., 12.8) {
            for s in [-1., 1.] {
                b.sweep(Mat::GLASS, d, d + 2.4, &[P(x + s * 2.2, 9.6), P(x + s * 3., 9.56)], 0xe8f0ee, 1., 3.2);
            }
        }
    } else {
        sweep(Mat::GLASS, &crown(0.06, 1.), 0xcfe3dc);
    }
    for s in [-1., 1.] {
        sweep(Mat::BASE, &line(s, 1, 3, 0.05, 1.8), under);
        sweep(open_concrete::roof(b), &line(s, 1, 3, 0.15, 1.), 0x8f9a9c);
        if closed {
            sweep(Mat::BASE, &line(s, 3, 5, 0.05, 1.5), under);
            sweep(Mat::BASE, &line(s, 3, 5, 0.15, 1.), 0x8f9a9c);
            let wall = x + s * at(6)[0];
            let white = 0xd9dbd8;
            sweep(Mat::BASE, &[P(x + s * at(5)[0], 6.28), P(wall, 6.24)], under);
            for (p, q) in [(1.15, 2.75), (3.95, 4.35), (5.55, 6.25)] {
                b.sweep(Mat::BASE, a, z, &[P(wall, p), P(wall, q)], white, 2., 8.);
            }
            sweep(Mat::GLASS, &[P(wall, 2.75), P(wall, 3.95)], 0xb4cbd2);
            for h in js::upto(4.42, 5.55, 0.16) {
                sweep(Mat::BASE, &[P(wall - s * 0.05, h), P(wall + s * 0.04, h + 0.11)], 0xc9ccc9);
            }
            for d in js::upto(a + 3.2, z, 3.2) {
                b.box_(Mat::BASE, d, wall, 4.15, 0.16, 2.9, 0.5, white);
            }
        } else if onyang {
            b.sweep(ROOF_DECK, a, z, &line(s, 3, 5, 0.05, 1.), under, 0.8, 8.);
            sweep(Mat::BASE, &line(s, 3, 5, 0.15, 1.), 0x8f9a9c);
            sweep(open_concrete::roof(b), &[P(x + s * 0.55, 9.84), line(s, 1, 1, 0.15, 1.)[0]], 0x8f9a9c);
            sweep(Mat::GLASS, &line(s, 5, 8, 0.06, 1.), 0x9fb9c2);
        } else {
            // The panes of Jihaeng look dark from the road (#2521).
            sweep(Mat::GLASS, &line(s, 3, 8, 0.06, 1.), if code == "104" { 0x5c6d75 } else { 0x9fb9c2 });
        }
        for u in [5.4, 9.6] {
            let level = if u < 7. { 9.33 } else { 8.7 } - 0.4;
            for d in js::upto(a + 1.8, z - 1.3, 3.4) {
                b.box_(Mat::LAMP, d, x + s * u, level, 0.13, 0.05, 1.3, TUBE);
            }
            let q = x + s * u;
            sweep(
                Mat::STEEL,
                &[P(q - 0.08, level + 0.03), P(q - 0.08, level + 0.09), P(q + 0.08, level + 0.09), P(q + 0.08, level + 0.03)],
                0x8d9391,
            );
        }
        let e = x + s * half;
        let parapet = [P3(e - s * 0.14, -1.3, 0.5), P(e - s * 0.14, 1.15), P(e + s * 0.16, 1.15), P3(e + s * 0.16, -1.3, 0.6)];
        b.sweep(Mat::CEMENT, a, z, &parapet, 0xc3c2bb, 2., 8.);
        for i in [1, 3, 4, 5, 6, 7] {
            let [u, y] = at(i);
            let q = x + s * u;
            sweep(Mat::PAINT, &[P(q - 0.05, y + 0.09), P(q - 0.05, y - 0.07), P(q + 0.05, y - 0.07), P(q + 0.05, y + 0.09)], steel);
        }
    }
    let n = js::round((z - a) / 6.4);
    for i in js::range_to(0., n) {
        let d = if i == 0. {
            a + 0.15
        } else if i == n {
            z - 0.15
        } else {
            a + i * (z - a) / n
        };
        for s in [-1., 1.] {
            for j in 1..RIB.len() {
                let ([u, y], [v, h]) = (at(j - 1), at(j));
                b.rod(Mat::PAINT, b.coord(d, x + s * u, y - 0.08), b.coord(d, x + s * v, h - 0.08), 0.07, steel, 0.26);
            }
        }
        for s in if onyang { &[-1., 1.][..] } else { &[] } {
            let top = |j: usize| b.coord(d, x + s * at(j)[0], at(j)[1] - 0.2);
            let low = |j: usize| {
                let ([u, y], [v, h]) = (at(j), at(j + 1));
                b.coord(d, x + s * (u + v) / 2., (y + h) / 2. - 1.05)
            };
            b.rod(Mat::PAINT, b.coord(d, x, at(0)[1] - 1.1), low(0), 0.04, steel, 0.08);
            for j in 0..5 {
                if j < 4 {
                    b.rod(Mat::PAINT, low(j), low(j + 1), 0.045, steel, 0.09);
                }
                b.rod(Mat::PAINT, top(j), low(j), 0.03, steel, 0.06);
                b.rod(Mat::PAINT, low(j), top(j + 1), 0.03, steel, 0.06);
            }
        }
    }
}

/// Drop the overhead line from a slab, where a portal would cross it.
pub fn under_slab(b: &Batch, d: f64, axes: &[f64], soffit: f64) {
    let lo = js::min_of(axes.iter().copied()) - 1.95;
    let hi = js::max_of(axes.iter().copied()) + 1.95;
    let top = js::min(6.32, soffit - 0.12);
    b.box_(Mat::STEEL, d, (lo + hi) / 2., top, hi - lo, 0.12, 0.28, 0x797f81);
    for &x in axes {
        if soffit - top > 0.2 {
            b.box_(Mat::BASE, d, x, (top + soffit) / 2., 0.1, soffit - top, 0.12, 0x757f7f);
        }
        suspension(b, d, x, if x < (lo + hi) / 2. { -1. } else { 1. }, top, None);
    }
}

pub fn gyeongin_station(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64) {
    let c = &*b.course;
    let (route, id) = (&*c.line.code, &*st.stop.code);
    let shape = form_of(id).expect("a station with a form");
    let hall = shape.hall.as_ref();
    let a = platform_end(c, st, -1.);
    let z = platform_end(c, st, 1.);
    let common = station_survey(route, id);
    let flat = b.grid_gap(st.d);
    let mut covered: Vec<Span> = vec![];
    for hall in [hall, shape.second.as_ref()].into_iter().flatten() {
        covered.push(span(st.d + c.dir * hall.from, st.d + c.dir * hall.to));
    }
    // Bupyeong is reached from below. The building over its tracks has no stairs.
    let above = hall.is_some() && !below_concourse(st);
    // Somebody on foot can go through one end of the building, the same one for the trains both ways.
    let way = if gates_face_down(id) { -c.dir } else { c.dir };
    let mut flights = flights_to(id, way, &covered[..usize::from(above)], [a, z]);
    if let Some(hall) = hall.filter(|h| h.bridged) {
        flights.retain(|(d, _)| js::abs(*d - st.d - c.dir * hall.from) > 0.01);
    }
    plan_under_hall(c, st, aprons, f, st.d, None);
    // Hoegi: the middle of the flight from the Gyeongui-Jungang platform to the same end of the building.
    let across = hoegi_beside(c, st).zip(flights.first()).map(|(slab, &(at, s))| {
        let [left, right] = slab.at(at - s * FLIGHT / 2.);
        (left + right) / 2.
    });
    let chosen = flights.iter().find(|(d, s)| !WEB_LOOK && *s == way && covered[0].contains(d)).or(flights.first());
    let upper = hall.zip(chosen).and_then(|(hall, &(at, s))| {
        let [p, q] = covered[0];
        let both = gates_at_ends(id) && flights.len() == 2;
        let length = if both { q - p } else { js::min(q - p, if turns_back_beneath(id) { 38. } else { 30. }) };
        // 끝까지 가는 대합실은 굽은 선로를 따라 가운데가 더 밀린다.
        let ends = [0., if both { 0.5 } else { 0. }, 1.].map(|k| middle(c, at + s * length * k));
        let [l, r] = if c.dir > 0. { [hall.left, hall.right] } else { [-hall.right, -hall.left] };
        let stairs: Vec<f64> = aprons.iter().map(|p| (p.left + p.right) / 2.).chain(across).collect();
        // As wide as the flights on the narrowest of the platforms.
        let door = js::max(2.3, js::min_of(aprons.iter().map(|p| flight_width(id, p.right - p.left, None))));
        plan_wide_hall(c, st, at, s, length, js::max_of(ends) + l + 0.5, js::min_of(ends) + r - 0.5, &stairs, FLIGHT, None, door)
            .map(|plain| {
                if turns_back_beneath(id) {
                    return flight_beneath(&plain, at, length).map_or(plain, |more| concourse::keep_hall(c, st, more));
                }
                if !both {
                    return plain;
                }
                let lane = concourse::gate_span(c, st, &plain)[1] - 0.68;
                gates_at_both_ends(&plain, at, length, lane).map_or(plain, |wide| concourse::keep_hall(c, st, wide))
            })
    });
    // 그 대합실 바닥의 구멍으로 되돌아 내려가는 계단. `flights`처럼 끝나는 자리와 오르는 쪽이다.
    let turned: Vec<(f64, f64)> =
        upper.as_ref().zip(chosen).and_then(|(hall, &(_, s))| hall.opposite().map(|[top, _]| (hall.track_d(top), -s))).into_iter().collect();
    if id == "144" {
        covered.push(oryu_dong(b, st, aprons, f));
    }
    // The sheets end short of the platforms, which stay open to the sky.
    let whole = shape.covers();
    let tall = whole && id != "P172" && (st.layout.as_deref() == Some("island") || st.siding.as_deref() == Some("inner"));
    let roofs = clear([a + SKY, z - SKY], &covered);
    let under = below_concourse(st);
    let bridge = hall.is_none() && !under;
    let single = matches!(shape.roof, Roof::Wing | Roof::Gull);
    // The ridge of the dished sheets at Yeoncheon hangs as low as a single row.
    let long = single || shape.roof == Roof::Dish || !WEB_LOOK && id == "117";
    let opening = FLIGHT * if long { OPEN } else { 0.72 };
    let mut holes: Vec<Span> = flights.iter().map(|&(d, s)| span(d, d - s * opening)).collect();
    if bridge {
        // From where the heads of people on the stairs reach the sheets. The
        // building covers the rest.
        holes.push([st.d - 6., st.d + 11.]);
    }
    let below = hall.is_none() || under;
    // Half the opening for a pair of escalators, and what stands clear of it on either side.
    let belts = super::arex_belts::belts(c, st).map(|belts| belts.half);
    let beside = belts.map_or(1.52, |half| half + 0.36);
    // Observations of one side stay on that side when the course reverses.
    let split = match st.layout.as_deref() {
        _ if st.siding.as_deref() == Some("outer") => true,
        Some("twin") => st.side > 0.,
        Some("side") if st.siding.as_deref() == Some("inner") => true,
        Some("side") => st.side == -1. && matches!(st.siding.as_deref(), None | Some("through")),
        _ => false,
    };
    // Both islands have the same sheets, although only one was photographed.
    let sheets = common.ceiling.or_else(|| [1., -1.].into_iter().find_map(|dir| platform_details(route, id, dir).ceiling));
    for &Apron { left, right, fence } in aprons {
        let w = right - left;
        let x = (left + right) / 2.;
        let near = left <= st.edge + 0.05 && right >= -st.edge - 0.05;
        let stops = if labels.both() { served(c, st, left, right) } else { boarded(b, st, left, right) };
        // The platform of the trains back has boards too, although none of its own trains is here.
        let timed = stops || has_boards(b, st, labels, left, right);
        let side = if left > 0. { 1. } else { -1. };
        let way = along(c, st, [left, right], fence, aprons.len() == 1);
        // The side its seats and telephones face, on the ground the same as well.
        let faces = if fence != 0. { side } else { away(c, st, [left, right], way) };
        let dir = if !split {
            0.
        } else if near {
            c.dir
        } else {
            -c.dir
        };
        let mut look = look(route, id, dir, shape.beam);
        look.ceiling = look.ceiling.or(sheets);
        let leaning = shape.roof == Roof::Lean || id == "137" && fence != 0.;
        // The side of the wall, or away from the tracks.
        let outer = js::or(fence, side);
        // Narrow platforms have one row of posts.
        let double = shape.rows == 2 && !(w < 7.2 && (id == "138" || w < 4.5));
        let r = if single {
            0.2
        } else if id == "P169" && !WEB_LOOK {
            // About a metre from the edges (#52847, #27942).
            w / 2. - 1.15
        } else if double {
            js::min(2.1, w / 2. - 1.62)
        } else {
            js::min(1.9, w * 0.21)
        };
        let broad = flight_width(id, w, double.then_some(r));
        // Gasan Digital Complex (#543, #484): on the narrow ends the sheets rise from one row of
        // posts to both tracks.
        let lone_wing = (id == "P142" && !WEB_LOOK).then_some(Section { roof: Roof::Wing, r: 0.2, reach: w / 2. + 0.42, aside: BESIDE });
        // The posts beside a flight, and the opening of the sheets over it.
        let abreast = js::max(beside, broad / 2. + 0.45);
        let section = Section { roof: shape.roof, r, reach: w / 2. + 0.42, aside: js::max(BESIDE, broad / 2. + 0.33) };
        for end in [a, z] {
            b.box_(Mat::CEMENT, end, x, (f - 0.51) / 2., w, f + 0.51, 0.16, 0x777875);
            b.box_(Mat::GRANITE, end, x, f - 0.085, w, 0.161, 0.18, 0xc9ccc8);
            end_steps(b, id, end, js::sign(end - (a + z) / 2.), [left, right], f);
            if end_gate(b, id, end, js::sign(end - (a + z) / 2.), [left, right], f) {
                continue;
            }
            for j in [0., 1., 2., 3.] {
                b.box_(Mat::STEEL, end, x, f + 0.19 + j * 0.31, w, 0.04, 0.04, 0x899197);
            }
            let n = js::ceil(w / 1.2);
            for j in js::through(0., n, 1.) {
                b.box_(Mat::STEEL, end, left + 0.043 + j * (w - 0.086) / n, f + 0.56, 0.05, 1.13, 0.06, 0x888d90);
            }
        }
        if fence != 0. {
            edge(b, st, if fence < 0. { left } else { right }, fence, a, z, f, &look, shape);
        }
        paving_pattern(b, &st.stop.code, left, right, a, z, f, st.d);
        if leaning {
            for &span in &roofs {
                lean(b, span, x, w, outer, &look, if id == "117" { &holes[..] } else { &[] });
            }
        } else if !whole {
            for &[p, q] in &roofs {
                let Some(wing) = lone_wing else {
                    canopy(b, [p, q], x, shape, section, &look, &holes);
                    continue;
                };
                let (u, v) = (js::max(p, (a + z) / 2. - LONE), js::min(q, (a + z) / 2. + LONE));
                for (span, section) in [([p, js::min(q, u)], wing), ([u, v], section), ([js::max(p, v), q], wing)] {
                    if span[1] - span[0] > 0.4 {
                        canopy(b, span, x, shape, section, &look, &holes);
                    }
                }
            }
            if bridge && !section.single() {
                opening_trim(b, [st.d - 6., st.d + 11.], x, &section);
            }
        }
        for &[from, to] in &roofs {
            let eaves = Edges { from, to, left, right, fence, access: st.d, floor: f };
            cameras(b, id, &eaves, |u| {
                if whole {
                    shed::levels(id)[0]
                } else if leaning {
                    if id == "117" { NOKCHEON_WALL - 0.3 } else { LEAN_WALL - 0.3 }
                } else {
                    section.height(u - x) - 0.1
                }
            });
        }
        for &(d, s) in &flights {
            #[cfg(test)]
            crate::scene::props::placing::platform::clear::flight([d - s * FLIGHT, d], x, 0.55 + 0.33 / 2.);
            // Bugae (#45597, #45598): the way up on the side of Incheon is a pair of escalators
            // beside green panes. Track 1 lies on the left there and on the right in #4329.
            if id == "151" && s * c.dir < 0. && !WEB_LOOK {
                escalators(b, x, f, labels.exit, VALLEY, d - s * FLIGHT, SLAB + 1.16, s, Side::Steel(0x7f8587));
                for k in [-1., 1.] {
                    let pane = |t: f64, h: f64| b.coord(d - s * FLIGHT * (1. - t), x + k * 1.25, f + (SLAB + 1.16 - f) * t + h);
                    b.quad(Mat::GLASS, pane(0., 0.1), pane(1., 0.1), pane(1., 2.5), pane(0., 2.5), 0x4fae94, 1.);
                }
                continue;
            }
            hall_stairs(b, x, broad, f, d, s, if long { 1. - OPEN } else { 0.3 }, labels, look.beam.unwrap_or(0x5c7f78), false);
        }
        for &(d, s) in &turned {
            #[cfg(test)]
            crate::scene::props::placing::platform::clear::flight([d - s * FLIGHT, d], x, 0.55 + 0.33 / 2.);
            hall_stairs(b, x, broad, f, d, s, 0., labels, look.beam.unwrap_or(0x5c7f78), true);
        }
        if below {
            let x = if WEB_LOOK { x } else { well_centre(c, st, left, right) };
            stairs(b, st, x, f, labels, false, VALLEY + 0.4, st.d);
            if let Some(tiles) = well_tiles(id) {
                let square = platform_finish::Wall::Square;
                for s in [-1., 1.] {
                    let (faces, high) = belts.map_or(([(1.045, f - 5.9), (1.222, f)], 1.04), |half| ([(half - 0.035, f - 5.9), (half + 0.125, f)], 1.09));
                    for (o, low) in faces.into_iter().take(if id == "147" { 1 } else { 2 }) {
                        let side = [P(x + s * o, low), P(x + s * o, f + high)];
                        b.sweep(square.material(), st.d - 7., st.d + 7., &side, tiles, square.pitch(), 3.5);
                    }
                }
            }
            // Sosa (#274): pale granite outside and on top, pink tiles only inside.
            if id == "147" && belts.is_none() {
                let stone = 0xb9b6af;
                let granite = platform_finish::Wall::Granite;
                for s in [-1., 1.] {
                    let side = [P(x + s * 1.225, f), P(x + s * 1.225, f + 1.05), P(x + s * 1.04, f + 1.05)];
                    b.sweep(granite.material(), st.d - 7.1, st.d + 7.2, &side, stone, granite.pitch(), 3.2);
                }
                b.box_(granite.material(), st.d + stairs_way(c, st) * 7.13, x, f + 0.525, 2.45, 1.05, 0.14, stone);
            }
            // Tiled parapet around the opening, Bupyeong and Juan photographs.
            if id == "108" && !WEB_LOOK {
                // Green panes under the steel rails (#29673, #20624).
                for s in [-1., 1.] {
                    b.box_(Mat::GLASS, st.d, x + s * 1.15, f + 0.66, 0.02, 0.62, 14., 0x5fa79b);
                }
                b.box_(Mat::GLASS, st.d + stairs_way(c, st) * 7.08, x, f + 0.66, 2.2, 0.62, 0.02, 0x5fa79b);
            } else if under && belts.is_none() {
                for s in [-1., 1.] {
                    b.box_(Mat::BASE, st.d, x + s * 1.15, f + 0.52, 0.13, 1.04, 14.1, look.tile.unwrap_or(0xc6c4bb));
                }
            }
        }
        let busy = |d: f64, m: f64| {
            flights.iter().chain(&turned).any(|&(p, s)| {
                let [from, to] = span(p, p - s * (FLIGHT + 1.4));
                d > from - m && d < to + m
            }) || below && js::abs(d - st.d) < if bridge { 11. } else if belts.is_some() { 9.5 } else { 7.6 } + m
        };
        let beam = look.beam.unwrap_or(0xa9b1ac);
        let mut posts = Columns::new(b, id, st.d);
        if fence != 0. {
            posts.back = Some([if fence < 0. { left } else { right }, fence]);
        }
        let mut unnamed: Vec<[f64; 2]> = vec![];
        for &[p, q] in &roofs {
            let n = js::max(1., js::round((q - p) / 9.6));
            let pitch = (q - p) / n;
            // Myeonghak (#282): the first clear post after the hall stairs is a wide plain cylinder.
            let mut clear = js::upto(0., n, 1.).map(|i| p + (i + 0.5) * pitch).filter(|&d| id == "P148" && !busy(d, 0.3));
            let stout = if c.dir > 0. { clear.next() } else { clear.last() };
            for i in js::upto(0., n, 1.) {
                let d = p + (i + 0.5) * pitch;
                let stair = busy(d, 0.3);
                if tall {
                    let u = js::abs(x - gap_at(c, st.d) / 2.);
                    let j = (1..RIB.len()).find(|&j| RIB[j][0] >= u).expect("a post under the barrel");
                    let ([p, y], [q, h]) = (RIB[j - 1], RIB[j]);
                    let top = y + (h - y) * ((u - p) / (q - p)) - 0.2;
                    if id == "107" && !stair && !WEB_LOOK {
                        mast(b, d, x, f);
                        posts.add(Column { d, x, r: 0.2, floor: f });
                        continue;
                    }
                    let sides = [-beside, beside];
                    for o in if stair { &sides[..] } else { &[0.] } {
                        post(b, d, x + o, f, top, &look, labels, flat, false);
                    }
                    if !stair {
                        posts.add(Column { d, x, r: 0.2, floor: f });
                    }
                    continue;
                }
                if whole {
                    let u = match id {
                        // One row along the whole platform, on the near side of the stairs
                        // (#29673, #20624).
                        "108" if !WEB_LOOK => x - outer * 0.36,
                        // By the rail away from the doors (#290, #29637). The distance is estimated.
                        "P172" if fence != 0. && !WEB_LOOK => x + js::sign(fence) * js::max(w / 2. - 1.2, 1.6),
                        _ => {
                            x + if x < gap_at(c, st.d) / 2. { -1. } else { 1. }
                                * wall_posts(id).map_or(if stair { w / 2. - 0.7 } else { 0. }, |inset| w / 2. - inset)
                        }
                    };
                    post(b, d, u, f, shed::levels(id)[0] + 0.5, &look, labels, flat, false);
                    if !stair {
                        posts.add(Column { d, x: u, r: 0.2, floor: f });
                    }
                    continue;
                }
                if leaning {
                    if id == "137" {
                        let u = if stair { x + outer * (w / 2. - 0.35) } else { x - outer * (w / 2. - DAEBANG_POST) };
                        post(b, d, u, f, DAEBANG_WALL + 0.25, &look, labels, flat, false);
                        if !stair {
                            posts.add(Column { d, x: u, r: 0.2, floor: f });
                        }
                    } else if id == "117" {
                        // The row stays in the middle, a pair of posts beside the stairs.
                        for o in if stair { &[-1.52, 1.52][..] } else { &[0.] } {
                            let [low, rise] = lean_levels(id);
                            let top = low + rise * (w / 2. - outer * o) / w - 0.25;
                            post(b, d, x + o, f, top, &look, labels, flat, false);
                        }
                        if !stair {
                            posts.add(Column { d, x, r: 0.2, floor: f });
                        }
                    } else {
                        let u = x + outer * (w / 2. - 0.93);
                        if stair && belts.is_some() {
                            // One post on either side of the opening, the outer one by the
                            // wall (#7491, #45431).
                            let inner = well_centre(c, st, left, right) - outer * beside;
                            let rise = (LEAN_EDGE - LEAN_WALL) * js::abs(x + outer * w / 2. - inner) / w;
                            post(b, d, inner, f, LEAN_WALL + rise - 0.2, &look, labels, flat, false);
                            post(b, d, x + outer * (w / 2. - 0.36), f, LEAN_WALL - 0.2, &look, labels, flat, false);
                            continue;
                        }
                        post(b, d, u, f, LEAN_WALL - 0.2, &look, labels, flat, false);
                        if !stair {
                            posts.add(Column { d, x: u, r: 0.2, floor: f });
                        }
                    }
                    continue;
                }
                if shape.splay && !stair {
                    splayed(b, d, x, f, section.height(1.72), &look);
                    continue;
                }
                let wing = if single && stair { section.height(abreast) - 0.16 } else { VALLEY - 0.32 };
                // Beside a flight the single row gives way to a pair of posts.
                let rows: &[f64] = if double {
                    &[-r, r]
                } else if stair {
                    &[-abreast, abreast]
                } else {
                    &[0.]
                };
                // The same row and the same posts from either direction.
                let row = way * rows[0];
                let i = if way > 0. { i } else { n - 1. - i };
                // Gasan Digital Complex (#543): one row on the narrow ends.
                let lone = id == "P142" && !stair && js::abs(d - (a + z) / 2.) > LONE;
                if lone && lone_wing.is_none() {
                    b.box_(Mat::PAINT, d, x, VALLEY - 0.38, 2. * r + 0.3, 0.24, 0.2, beam);
                }
                let (rows, top) = if lone { (&[0.][..], VALLEY - 0.4) } else { (rows, if double { VALLEY - 0.28 } else { wing }) };
                for u in rows {
                    post(b, d, x + u, f, top, &look, labels, flat, stout == Some(d));
                    if names_later(id) {
                        unnamed.push([d, x + u]);
                    }
                }
                // Seodongtan (#25522, #30609): grey stone plinths under the posts.
                if id == "P157-1" {
                    for u in rows {
                        b.box_(Mat::GRANITE, d, x + u, f + 0.1, 0.86, 0.2, 0.86, 0x85868a);
                    }
                }
                if i % 4. == 1. && !stair && basket_stop(id) {
                    uneven::basket(b, id, (i - 1.) / 4., [d - way * 0.62, x + if lone { 0. } else { row }], f, -way, id == "P167");
                }
                if i % 2. == 1. && !stair && id == "113" {
                    stone_seat(b, d + c.dir * 1.35, x + row, f);
                }
                if !stair {
                    posts.add(Column { d, x: x + if lone { 0. } else { row }, r: girth(id).unwrap_or(0.2), floor: f });
                }
                if i % 6. == 2. && !stair && phone_stop(id) {
                    post_phone(b, d, x + row, if fence != 0. { -fence } else { faces }, f);
                }
                if shape.roof == Roof::Wing && !stair && !plain_arms(id) {
                    for o in [-1., 1.] {
                        let tip: Vector3 = b.coord(d, x + o * 1.72, section.height(1.72) - 0.16);
                        b.rod(Mat::PAINT, b.coord(d, x + o * 0.12, VALLEY - 1.05), tip, 0.05, beam, 0.11);
                    }
                }
                if !double && !single {
                    b.box_(Mat::PAINT, d, x, VALLEY - 0.19, 2. * r + 0.3, 0.25, 0.2, beam);
                }
            }
        }
        let buttons = posts.buttons();
        for [d, u] in unnamed.into_iter().filter(|p| !buttons.contains(&p[0])) {
            post_names(b, d, u, f, if look.round { 0.165 } else { 0.15 }, labels, flat);
        }
        // Boards hang from the ridge or from the slab, midway between posts.
        let step = 9.6;
        let count = js::floor((z - a - 6.) / step);
        let first = (a + z) / 2. - (count - 1.) * step / 2.;
        let at = |i: f64| if way > 0. { first + i * step } else { a + z - first - i * step };
        // The shop takes the free bay nearest to the ninth, clear of the stairs.
        let shop = shop_of(id).filter(|_| fence == 0.);
        let room = room_stop(id) && fence == 0.;
        let bays = js::upto(0., count, 1.).filter(|&i| (shop.is_some() || room) && !busy(at(i), 3.4) && i != 13.);
        let stands = |d: f64| posts.places().any(|[p, u]| js::abs(p - d) < 2.7 && js::abs(u - x) < 1.4);
        let stall = stall_bay(&bays.collect::<Vec<f64>>(), |i| busy(at(i), 4.35), |i| stands(at(i)));
        let seat_inset = wall_seats(id);
        // The posts under a building stand closer than those of the sheets.
        let mut row: Vec<f64> = roofs.iter().flat_map(|&[p, q]| row_of([p, q], js::max(1., js::round((q - p) / 9.6)))).collect();
        row.extend(covered.iter().flat_map(|&[p, q]| row_of([p, q], js::max(2., js::round((q - p) / 8.4)))));
        row.sort_by(f64::total_cmp);
        // The bays move off those posts.
        let place = |i: f64| clear_of(&row, at(i));
        // Along a wall the machines stand in front of it instead of in the middle.
        let shelf = if fence != 0. { (x + fence * (w / 2. - 0.8), -fence) } else { (x, front(route, id, faces)) };
        // The posts of the roof, and those of the halls as `hall_over` sets them.
        let mut stand: Vec<[f64; 2]> = posts.places().flat_map(|[d, u]| [[d, u], [d, 2. * x - u]]).collect();
        let halls = hall.is_some() as usize + shape.second.is_some() as usize;
        for &[p, q] in covered.iter().take(halls) {
            let n = js::max(2., js::round((q - p) / 8.4));
            let row = if id == "121" {
                outer * (w / 2. - 0.52)
            } else if w > 7.2 && id != "116" {
                w / 2. - 2.15
            } else {
                0.
            };
            for i in js::upto(0., n, 1.) {
                let d = p + (i + 0.5) * (q - p) / n;
                stand.push([d, x + row]);
                if id != "121" {
                    stand.push([d, x - row]);
                }
            }
        }
        // Neither inside the row nor right in front of it.
        let long_row = row_reach(route, id);
        let barred = |d: f64| {
            stand.iter().any(|&[p, u]| {
                let (off, out) = (js::abs(p - d), (u - shelf.0) * shelf.1);
                off < long_row && js::abs(out) < 0.9 || off < 1. && out > 0. && out < 2.5
            })
        };
        // They take the free bay nearest to the fourteenth.
        let bay = |any: bool| {
            js::upto(0., count, 1.)
                .filter(|&i| !busy(place(i), 3.2) && stall != Some(i) && (any || !barred(place(i))))
                .min_by(|p, q| js::abs(p - 13.).total_cmp(&js::abs(q - 13.)))
        };
        let sold = bay(false).or_else(|| bay(true));
        // What the seats keep clear of: the posts, more so where something hangs on them, the
        // stairs and the machines. A litter basket reaches 0.9 m from its post.
        let full = posts.laden();
        let mut bars: Vec<seats::Bar> = stand.iter().map(|p| [p[0], p[0], if full.contains(&p[0]) { seats::LADEN } else { 2.1 }]).collect();
        bars.extend(flights.iter().chain(&turned).map(|&(p, s)| {
            let [from, to] = span(p, p - s * (FLIGHT + 1.4));
            [from, to, 3.2]
        }));
        if below {
            let half = if bridge { 11. } else if belts.is_some() { 9.5 } else { 7.6 };
            bars.push([st.d - half, st.d + half, 3.2]);
        }
        bars.extend(sold.map(|i| seats::row_bar(route, id, at(i), 0.93)));
        // Splayed posts are not in the list.
        let seat_room = |d: f64| if shape.splay { [0.; 2] } else { seats::room(d, way, &bars, [a, z]) };
        // At every fourth seat the one two bays on comes back beside that of bay `i`.
        let follow = |i: f64| {
            let gap = seats_follow(id).filter(|_| i >= 0. && i % 8. == 1. && i + 2. < count)?;
            let plain = |j: f64| j != 13. && sold != Some(j) && stall != Some(j) && !busy(at(j), 2.2);
            uneven::two_seats(at(i), gap, way, seat_room(at(i))).filter(|_| plain(i) && plain(i + 2.))
        };
        // Korail has an arrival board every 38 m, an estimate. One that would hang over the
        // stairs goes to the free bays on either side of them.
        let (every, nth) = match (labels.boards.is_some(), labels.korail) {
            (true, true) => (4., 1.),
            (true, false) => (8., 5.),
            _ => (8., 2.),
        };
        let due = |i: f64| i % every == nth;
        let screens = |i: f64| {
            due(i) || labels.korail && i % 2. == 1. && [-2., -1., 1., 2.].iter().any(|k| i + k >= 0. && i + k < count && due(i + k) && busy(place(i + k), 2.2))
        };
        // The row of the common table takes the place of the machines at i = 13.
        let rowed = vending(route, id).is_some();
        for i in js::upto(0., count, 1.) {
            let d = place(i);
            if busy(d, 2.2) {
                continue;
            }
            let soffit = if tall {
                Some(RIB[2][1] - 0.6)
            } else if whole {
                Some(shed::levels(id)[0] + 0.9)
            } else if roofs.iter().any(|[p, q]| d > p + 1. && d < q - 1.) {
                Some(VALLEY + 0.5)
            } else {
                covered.iter().any(|[p, q]| d > *p && d < *q).then_some(SLAB - 0.2)
            };
            let kind = i % 4.;
            let served = |b: &Batch| super::k1s_cheonan::drinks(b, id, [d, x, f], shelf.1, way);
            if sold == Some(i) && machine_row_along(b, id, d, shelf.0, shelf.1, f, way) {
                // They take the place of a seat.
            } else if i == 13. && !rowed && served(b) {
                // No seat stands here. The boards above hang as usual.
            } else if i == 13. && vending_stop(id) && fence == 0. {
                vending_pair(b, d, x, -faces, f, id == "160", way);
            } else if i == 13. && !rowed && super::k1i_bupyeong::drinks(b, id, [d, x, f], [-faces, way], fence, w) {
                // No seat stands here. The boards above hang as usual.
            } else if room && stall == Some(i) {
                island_room(b, d, x, f);
            } else if let Some(shop) = shop.as_ref().filter(|_| stall == Some(i)) {
                platform_shop(b, d, x, f, shop);
            } else if (kind == 1. || kind == 3.) && id != "113" {
                let against = leaning || seat_inset.is_some();
                let q = if against { x + outer * (w / 2. - seat_inset.unwrap_or(0.52)) } else { x };
                let wood = look.bench.unwrap_or(0x8a5a35);
                let (to, dark) = uneven::seat(b, id, i, [d, q], way, seat_room(d));
                if let Some(two) = follow(i) {
                    for d in two {
                        platform_seat(b, id, i, [d, q], f, wood, dark);
                    }
                } else if follow(i - 2.).is_none() {
                    if !WEB_LOOK && onsu_dividers(id, &covered, to) {
                        platform_finish::slab_bench(b, to, q, f, uneven::tinted(wood, dark));
                    } else {
                        platform_seat(b, id, i, [to, q], f, wood, dark);
                    }
                }
            }
            let Some(soffit) = soffit else { continue };
            let y = f + 2.72;
            if let Some(board) = labels.plaque.as_ref().filter(|_| kind == 0. && id == "P172") {
                standing_name(b, st, labels, d, [x, w, fence], f, board.width, board.height);
                continue;
            }
            if kind == 0. {
                let (wide, high) = labels.plaque.as_ref().map_or((3.38, 0.704), |p| (p.width, p.height));
                let mut y = f + 2.32 + high / 2.;
                if soffit == VALLEY + 0.5 {
                    // Under the flange of the girder, not through it (25324, 25143). The foot of
                    // the board at Osan is about 1.8 m over the platform (33450).
                    y = js::min(y, VALLEY - 0.36 - high / 2. - 0.038);
                }
                b.box_(Mat::STEEL, d, x, y, 0.136, high + 0.076, wide + 0.11, labels.plaque.as_ref().and_then(|p| p.edge).unwrap_or(0x4a5055));
                let both = labels.korail && fence != 0.;
                for o in [-1., 1.] {
                    b.box_(Mat::STEEL, d + o * wide * 0.373, x, (y + soffit) / 2., 0.05, soffit - y, 0.05, 0x888d92);
                    if o != fence || both {
                        // Both faces of a side platform serve one direction.
                        let far = if both { -fence == st.side } else { o == st.side };
                        b.face(labels.name_inside(far, both && o == fence), d, b.beside(d, x, o * (0.072 + flat)), y, wide, high, o * HALF, WHITE, 0.);
                    }
                }
                continue;
            }
            if !timed {
                continue;
            }
            if let Some(guide) = labels.guide_over(near || stops).filter(|_| kind == 2.) {
                hang_guide(b, &guide, d, x, w, side, y, soffit, flat, (id == "112").then_some(labels.exit));
            } else if screens(i) || labels.boards.is_none() && kind == 2. {
                let screen = screens(i);
                if screen && labels.korail {
                    hang_track_boards(b, st, labels, d, [left, right, fence], f, &|_| soffit, flat);
                    continue;
                }
                let q = x - side * 0.55;
                if screen {
                    hang_board(b, st, labels.led_at(near), d, q, f, soffit, flat);
                    continue;
                }
                let sign = labels.board_over(near || stops);
                b.box_(Mat::RUBBER, d, q, y, 2.49, 0.576, 0.17, 0x22272b);
                for o in [-1., 1.] {
                    b.face(
                        sign,
                        d + o * (0.091 + flat),
                        q,
                        y,
                        2.38,
                        0.484,
                        if o > 0. { PI } else { 0. },
                        WHITE,
                        0.,
                    );
                    b.box_(Mat::STEEL, d, q + o * 0.83, (soffit + y) / 2., 0.035, soffit - y, 0.035, 0x74787b);
                }
            }
        }
    }
    if let Some(hall) = hall {
        let over = Over { name: labels.roof_name, band: labels.line1_entrance, blade: labels.pylon, upper: upper.as_deref(), flights: &flights, turned: &turned };
        hall_over(b, st, hall, aprons, f, over);
    } else {
        under_station(b, st, aprons, labels.pole, labels.roof_name, labels.line1_entrance);
    }
    if id == "154" {
        let m = middle(c, st.d);
        let (s0, g0) = (siding_at(c, st.d), gap_at(c, st.d));
        let roads = [0., g0, s0, g0 - s0].map(|x| js::abs(x - m) + 4.4);
        let out = js::max_of(roads.into_iter().chain(aprons.iter().flat_map(|p| [p.left, p.right]).map(|x| js::abs(x - m) + 1.6)));
        for s in [-1., 1.] {
            dongam_front(b, st.d, s * out, s, &|d| middle(c, d), labels.roof_name, labels.line1_entrance);
        }
    }
    if let Some(second) = &shape.second {
        hall_over(b, st, second, aprons, f, Over::default());
    }
    if id == "113" && !WEB_LOOK {
        // Line 7 and the building over the tracks are part of the view here too.
        let rail = b.coord(st.d, 0., 0.).y;
        station_over(b, rail, c.surface_level(st.d), None);
        // The course of Line 7 is at hand only on the shared map.
        let seven = stop_level(c, "K7", "710").or_else(|| published_rail("7도봉산"));
        line7_shed(b, seven.unwrap_or(rail));
    }
    if id == "P157-1" && !WEB_LOOK {
        seodongtan_front(b, b.coord(st.d, 0., 0.).y);
    }
    if id == "137" && !WEB_LOOK {
        daebang_hall(b);
    }
    if id == "138" && !WEB_LOOK {
        singil_front(b, b.coord(st.d, 0., 0.).y);
    }
    if id == "134" && !WEB_LOOK {
        namyeong_bridge(b, b.coord(st.d, 0., 0.).y);
    }
    if id == "P176" && !WEB_LOOK {
        onyang_front(b, b.coord(st.d, 0., 0.).y);
    }
    if id == "P170" && !WEB_LOOK {
        bongmyeong_front(b);
    }
    if id == "143" && !WEB_LOOK {
        if let Some(hall) = hall {
            gaebong_front(b, b.coord(st.d, 0., 0.).y + hall.top + 0.4);
        }
    }
    if id == "100-2" && !WEB_LOOK {
        jeongok_front(b, b.coord(st.d, 0., 0.).y + SLAB + 1.16);
    }
    if id == "144" && !WEB_LOOK {
        oryudong_front(b, b.coord(st.d, 0., 0.).y + SLAB + 1.16);
    }
    if id == "P146" && !WEB_LOOK {
        gwanak_exit(b, b.coord(st.d, 0., 0.).y + SLAB + 1.16);
    }
    if id == "P143" && !WEB_LOOK {
        let rail = b.coord(st.d, 0., 0.).y;
        doksan_front(b, rail + SLAB + 1.16, rail + 12.6);
    }
    if id == "P144" && !WEB_LOOK {
        geumcheon_front(b, b.coord(st.d, 0., 0.).y + SLAB + 1.16);
    }
    if let Some(hall) = hall.filter(|_| id == "151" && !WEB_LOOK) {
        let rail = b.coord(st.d, 0., 0.).y;
        bugae_front(b, rail + SLAB + 1.16, rail + hall.top + 0.34);
    }
    if id == "P151" && !WEB_LOOK {
        dangjeong_stairs(b, b.coord(st.d, 0., 0.).y + SLAB + 1.16);
    }
    if id == "P145" && !WEB_LOOK {
        seoksu_wings(b, b.coord(st.d, 0., 0.).y + SLAB + 1.16);
    }
    if id == "117" && !WEB_LOOK {
        nokcheon_south(b, b.coord(st.d, 0., 0.).y + SLAB + 1.16);
        nokcheon_north(b, b.coord(st.d, 0., 0.).y + SLAB + 1.16);
    }
    if id == "100-3" && !WEB_LOOK {
        yeoncheon_house(b);
    }
    if id == "118" && !WEB_LOOK {
        wolgye_exit(b, b.coord(st.d, 0., 0.).y + SLAB + 1.16);
    }
    if id == "P154" && !WEB_LOOK {
        hwaseo_stairs(b, b.coord(st.d, 0., 0.).y + SLAB + 1.16);
    }
    if id == "111" && !WEB_LOOK {
        hoeryong_stair(b);
    }
    if id == "120" && !WEB_LOOK {
        seokgye_exit(b);
    }
    if id == "P162" && !WEB_LOOK {
        songtan_front(b, b.coord(st.d, 0., 0.).y);
    }
    if id == "147" && !WEB_LOOK {
        sosa_front(b);
    }
    if id == "P172" && !WEB_LOOK {
        asan_front(b, b.coord(st.d, 0., 0.).y);
    }
    if id == "100-1" && !WEB_LOOK {
        cheongsan_front(b, st, aprons, b.coord(st.d, 0., 0.).y);
    }
    if id == "119" && !WEB_LOOK {
        gwangundae_front(b);
    }
    if id == "P156" && !WEB_LOOK {
        seryu_front(b);
    }
    if id == "P177" && !WEB_LOOK {
        sinchang_front(b);
    }
    if id == "P165" && !WEB_LOOK {
        pyeongtaek_front(b);
    }
    if st.stop.code == "153" {
        let m = middle(c, st.d);
        let (s0, g0) = (siding_at(c, st.d), gap_at(c, st.d));
        baegun_cutting(b, st, &|d| middle(c, d), js::max_of([0., g0, s0, g0 - s0].map(|x| js::abs(x - m))) + 4.7);
    }
    if st.stop.code == "P160" {
        draw_osan_centre(b, st);
    }
    if st.stop.code == "160" {
        draw_dongincheon(b, st, labels.roof_name);
        if !WEB_LOOK {
            let axis = |d: f64| middle(c, d);
            dongincheon_north(&StreetFace::new(b, st.d - c.dir * 28., c.dir * 21., c.dir, &axis));
        }
    }
    if st.stop.code == "P174" {
        baebang_hall(b, st, st.platform_depth.unwrap_or(-1.6), labels.line1_entrance, labels.roof_name);
    }
    let lo = js::min_of(aprons.iter().map(|p| p.left));
    let hi = js::max_of(aprons.iter().map(|p| p.right));
    if let Some((x, &(d, s))) = across.zip(flights.first()) {
        unlisted(b, || hall_stairs(b, x, STEPS, f, d, s, 0.3, labels, 0x5c7f78, false));
        // The roof of that platform is higher than those of Line 1, so its board hangs lower.
        for k in [-0.8, 0.8] {
            b.box_(Mat::STEEL, d - s * (FLIGHT + 0.62), x + k, (VALLEY + 6.2) / 2., 0.048, 6.2 - VALLEY, 0.048, 0x899393);
        }
    }
    // A portal at the height of a flight to the hall leaves it free. Its pieces
    // stand on the platforms beside the glazed covers.
    let beside = |d: f64| {
        let climbs = flights.iter().any(|&(p, s)| (-0.4..FLIGHT * 0.66).contains(&(s * (p - d))));
        aprons.iter().filter(|_| climbs).map(|p| (p.left + p.right) / 2.).collect::<Vec<_>>()
    };
    if st.layout.as_deref() != Some("twin") {
        let out = js::min(0., siding_at(c, st.d));
        let far = if id == "P176" { ONYANG_WIDTH + 1.72 } else { 2.36 };
        let left = js::min(lo, out - far);
        let right = js::max(hi, gap_at(c, st.d) - out + far);
        // The rear walls of the platforms reach down past the deck, 3 cm in front of it.
        let wide = if tall {
            0.5
        } else if WEB_LOOK {
            0.
        } else {
            -0.03
        };
        lay_deck(b, st, aprons, a, z, left - wide, right + wide, 0x767771);
        // The frames take the survey of the station, without either side's.
        let plain = Look { beam: common.beam, ceiling: common.ceiling, ..look(route, id, 0., None) };
        if tall {
            barrel(b, a, z, (left + right) / 2., (right - left) / 2. + wide - 0.17, &look(route, id, 0., None));
        } else if whole {
            let plain = if id == "P158" { Look { ceiling: Some(sema_roof::SHEET), ..plain } } else { plain };
            hangar(b, a, z, left + 0.02, right - 0.02, shape, &plain);
            if id == "P158" {
                sema_roof::ends(b, a, z, left, right);
            }
        }
        // Asan (#290, #33427): the glazed walls stand beyond the outer roads.
        if whole && st.siding.as_deref() == Some("outer") {
            let wall = Look { tile: common.tile, ..plain };
            for (x, s) in [(left + 0.02, -1.), (right - 0.02, 1.)] {
                edge(b, st, x, s, a, z, -0.15, &wall, shape);
            }
        }
        if id == "P176" {
            onyang_sides(b, a, z, left, right);
        }
        if bridge {
            // Somebody on foot can go up into the building over the tracks.
            let fascia = common.fascia.unwrap_or(0x2e5986);
            let upper = plan_deck_hall(c, st, aprons, left, right);
            if let Some(upper) = upper.as_deref() {
                deck_shell(b, st, left, right, upper, fascia);
            }
            overpass(b, st.d + 5., left, right, fascia, false, None, upper.as_deref());
        }
        catenary_beside(b, st, left, right, false, false, None, &beside);
        return;
    }
    supports_on(&b.course, a, z, |d, _| {
        let (gap, siding) = (gap_at(c, d), siding_at(c, d));
        let roads = [0., gap, siding, gap - siding];
        let left = js::min(lo, js::min_of(roads.iter().map(|x| x - 2.61)));
        let right = js::max(hi, js::max_of(roads.iter().map(|x| x + 2.61)));
        let (left, right) = (off_stairs(c, st, d, left, -1.), off_stairs(c, st, d, right, 1.));
        match beside(d) {
            stairs if stairs.is_empty() => support(b, d, &roads, left, right),
            stairs => support_beside(b, d, &roads, left, right, &stairs, FLIGHT_ROOM),
        }
    });
}
/// Places of `n` posts in the middle of equal bays.
fn row_of([p, q]: Span, n: f64) -> impl Iterator<Item = f64> {
    js::upto(0., n, 1.).map(move |i| p + (i + 0.5) * (q - p) / n)
}
/// Moves a board of 3.5 m along the platform until no post runs through it.
fn clear_of(posts: &[f64], d: f64) -> f64 {
    const ROOM: f64 = 2.15;
    let next = posts.partition_point(|&p| p < d);
    let low = next.checked_sub(1).map_or(f64::NEG_INFINITY, |i| posts[i] + ROOM);
    let high = posts.get(next).map_or(f64::INFINITY, |p| p - ROOM);
    if low > high { (low + high) / 2. } else { js::max(low, js::min(high, d)) }
}

/// The board of Asan on a dark foot between two short railings, by the edge
/// without trains (55, 25520 and 33425), or in the middle of an island.
#[allow(clippy::too_many_arguments)]
fn standing_name(b: &Batch, st: &Platform, labels: &Signs, d: f64, [x, w, fence]: [f64; 3], f: f64, wide: f64, high: f64) {
    let q = x + fence * (w / 2. - 0.34);
    b.box_(Mat::CEMENT, d, q, f + 0.06, 0.34, 0.12, wide + 0.3, 0xb9b8b0);
    b.box_(Mat::PAINT, d, q, f + 0.52, 0.09, 0.8, wide, 0x3b3c3e);
    b.box_(Mat::PAINT, d, q, f + 0.92 + high / 2., 0.09, high, wide, 0x1260ad);
    for o in [-1., 1.] {
        b.pole(Mat::PAINT, d + o * (wide / 2. + 0.06), q, f + 1.42, 0.07, 2.6, 0x4a4b4d);
        if o != fence {
            b.face(labels.name_for(o == st.side), d, q + o * 0.053, f + 0.92 + high / 2., wide, high, o * HALF, WHITE, 0.);
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn onsu_divided_benches_stay_under_the_hall_in_both_directions() {
        let hall = form_of("145").unwrap().hall.as_ref().unwrap();
        for dir in [-1., 1.] {
            let cover = [span(dir * hall.from, dir * hall.to)];
            assert!(onsu_dividers("145", &cover, -24. * dir));
            assert!(!onsu_dividers("145", &cover, 25. * dir));
            assert!(!onsu_dividers("145", &cover, -48. * dir));
            assert!(!onsu_dividers("145", &cover, -65. * dir));
            assert!(!onsu_dividers("P145", &cover, 0.));
            assert!(!onsu_dividers("146", &cover, 0.));
        }
        assert!(!onsu_dividers("145", &[], 0.));
    }

    #[test]
    fn boards_hang_between_the_posts() {
        let posts = [0., 8.4, 16.8, 20.];
        for d in [-3., 0.5, 4., 7., 8.4, 12., 16., 18., 30.] {
            let at = clear_of(&posts, d);
            let gap = posts.iter().map(|p| js::abs(p - at)).fold(f64::INFINITY, f64::min);
            assert!(gap >= 1.6 - 1e-9, "{d}: {at}");
            // It stays in its own bay.
            assert_eq!(posts.iter().filter(|&&p| p < d).count(), posts.iter().filter(|&&p| p < at).count());
        }
        assert_eq!(clear_of(&posts, 4.), 4.);
        assert_eq!(clear_of(&[], 4.), 4.);
    }

    /// 반대쪽 끝 방의 벽과 바닥은 같은 역의 대합실과 같은 색이다. 대합실의 색을 고치면 여기도 고친다.
    #[test]
    fn the_far_lobbies_match_their_halls() {
        let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../data/concourse.json")).unwrap();
        for id in ["100-2", "100-3", "146", "P147"] {
            let (_, wall, floor) = far_finish(id).unwrap();
            let own = |row: &&serde_json::Value| row["route"] == "K1" && row["ids"].as_array().unwrap().iter().any(|v| v == id);
            let row = rows.iter().find(own).unwrap();
            assert_eq!(row["wall"], format!("#{wall:06x}"), "{id}");
            assert_eq!(row["floor"], format!("#{floor:06x}"), "{id}");
        }
        // 사진으로 보지 않은 역은 그대로 둔다.
        assert!(far_finish("101").is_none());
    }

    /// 안내도에 계단이 한 끝에만 있는 역은 두 방향 모두 개찰구 쪽 끝에만 계단을 둔다. 간석과 오산대는 인천·신창 쪽 끝, 오류동과
    /// 성환은 서울 쪽 끝이다. 안내도를 읽지 못한 도화는 두 끝에 그대로 둔다.
    #[test]
    fn stairs_reach_only_the_end_with_the_gates_as_on_the_plans() {
        use crate::seoul::network::{Database, departure};
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        for (line, code, ends) in [("K1", "144", &[-1.][..]), ("K1", "155", &[1.][..]), ("K1", "157", &[-1., 1.][..]), ("K1S", "P159", &[1.][..]), ("K1S", "P166", &[-1.][..])] {
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Course::new(&plan.line, dir, &tracks);
                let st = c.stations.iter().find(|st| st.stop.code == code).unwrap();
                let hall = form_of(code).unwrap().hall.as_ref().unwrap();
                let covered = [span(st.d + dir * hall.from, st.d + dir * hall.to)];
                let way = if gates_face_down(code) { -dir } else { dir };
                let reach = [platform_end(&c, st, -1.), platform_end(&c, st, 1.)];
                let middle = (hall.from + hall.to) / 2.;
                // 건물의 가운데에서 어느 끝인지. 서울 쪽이 -1이다.
                let mut found: Vec<f64> = flights_to(code, way, &covered, reach).iter().map(|(d, _)| js::sign((d - st.d) * dir - middle)).collect();
                found.sort_by(f64::total_cmp);
                assert_eq!(found, ends, "{code} {dir}");
            }
        }
    }

    /// 오류동과 성환의 개찰구 안쪽에는 건물 밑으로 되돌아 내려가는 둘째 계단이 있다. 두 방향에서 구멍이 문과 개찰구 사이에 있고, 계단의
    /// 발치와 그 앞이 건물 밑의 승강장에 든다. 간석과 오산대에는 없다.
    #[test]
    fn a_second_flight_turns_back_beneath_oryudong_and_seonghwan() {
        use crate::material::{Material, Surfaces};
        use crate::scene::concourse::station_hall;
        use crate::scene::station::Station;
        use crate::seoul::network::{Database, departure, seoul_network};
        use std::sync::Arc;
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        for (line, code, more) in [("K1", "144", true), ("K1S", "P166", true), ("K1", "155", false), ("K1S", "P159", false)] {
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let kit = Arc::new(Surfaces::open());
                // 이 재질은 도시가 만든다.
                kit.set("Seoul foliage", Material::standard());
                let st = c.stations.iter().find(|st| st.stop.code == code).unwrap();
                // 대합실은 역을 지을 때 정해진다.
                let _station = Station::new(&c, &kit, st, &net);
                let hall = station_hall(&c, st);
                let Some((hall, [top, end])) = hall.and_then(|hall| Some((hall.clone(), hall.opposite()?))) else {
                    assert!(!more, "{code} {dir}: 둘째 계단이 없다");
                    continue;
                };
                assert!(more && top > hall.a + 3. && end < hall.gate - 3., "{code} {dir}: {top:.1} {end:.1} {:.1}", hall.gate);
                let form = form_of(code).unwrap().hall.as_ref().unwrap();
                let [first, last] = span(st.d + dir * form.from, st.d + dir * form.to);
                let way = js::sign(hall.track_d(end) - hall.track_d(top));
                let foot = hall.track_d(top) + way * FLIGHT;
                for d in [hall.track_d(top), foot, foot + way * 3., hall.track_d(hall.z)] {
                    assert!(d > first && d < last, "{code} {dir}: {d:.1} 이 건물 {first:.1}~{last:.1} 밖");
                }
                assert!(foot > platform_end(&c, st, -1.) + 3. && foot < platform_end(&c, st, 1.) - 3., "{code} {dir}");
                // 바닥의 구멍끼리도, 벽과도 사람이 지날 만큼 떨어져 있다.
                let holes = hall.holes();
                assert_eq!(holes.len(), 2, "{code} {dir}");
                assert!(holes[0][0] - hall.left > 1.2 && holes[1][0] - holes[0][1] > 1.2 && hall.right - holes[1][1] > 1.2, "{code} {dir}: {holes:?}");
            }
        }
    }

    /// 그 둘째 계단의 디딤 위 2 m 안을 아무것도 가로막지 않는다. 승강장과 건물, 대합실을 실제로 지어 삼각형으로 본다. 대합실이 보일
    /// 때와, 멀리서 대합실 대신 구멍의 안벽만 보일 때를 두 방향, 두 승강장에서 저마다 잰다.
    #[test]
    fn nothing_covers_the_flights_beneath_oryudong_and_seonghwan() {
        use crate::material::{Material, Surfaces};
        use crate::scene::concourse::station_hall;
        use crate::scene::solids::{Solids, shells};
        use crate::scene::station::Station;
        use crate::seoul::network::{Database, departure, seoul_network};
        use std::sync::Arc;
        /// 디딤에서 잰 여유.
        const CLEAR: f64 = 2.;
        const STEP: f64 = 0.28;
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let net = seoul_network(&db);
        let mut wrong = vec![];
        for (line, code) in [("K1", "144"), ("K1S", "P166")] {
            for dir in [1., -1.] {
                let start = if dir > 0. { 0 } else { db.route(line).stops.len() - 1 };
                let (plan, tracks) = departure(&db, line, start, dir, None, None);
                let c = Arc::new(Course::new(&plan.line, dir, &tracks));
                let kit = Surfaces::open();
                // 이 재질은 도시가 만든다.
                kit.set("Seoul foliage", Material::standard());
                let st = c.stations.iter().find(|st| st.stop.code == code).unwrap();
                let station = Station::new(&c, &kit, st, &net);
                let hall = station_hall(&c, st).expect("대합실이 없다");
                let [top, end] = hall.opposite().expect("둘째 계단의 구멍이 없다");
                // 바닥판의 구멍은 건물의 축을 따라 휘고 계단은 곧다. 구멍의 옆과 계단의 옆판 사이는 0.13 m다.
                let bend = js::abs(middle(&c, hall.track_d(top)) - middle(&c, hall.track_d(end))) / 2.;
                assert!(bend < 0.1, "{code} {dir}: 구멍의 옆이 {bend:.2} m 밀린다");
                let upstairs = station.upstairs.as_ref().expect("대합실이 없다").build(&c, &kit, &|_, _| 0.);
                let lining = station.shaft.as_ref().expect("구멍의 안벽이 없다");
                let f = c.line.train.floor - 0.026;
                for (state, over) in [("대합실이 보일 때", &upstairs), ("안벽만 보일 때", lining)] {
                    let shown: Vec<_> = shells(&station.model).into_iter().chain(shells(over)).collect();
                    for (i, flight) in hall.flights.iter().enumerate() {
                        let mut solids = Solids::default();
                        let mut found = vec![];
                        for k in 0..50 {
                            // 꼭대기에서 내려간 거리와, 거기서 디딤들의 모서리를 이은 선의 높이.
                            let u = 0.2 + f64::from(k) * STEP;
                            let y = hall.y - (hall.y - f) * u / FLIGHT;
                            for o in [-0.8, 0., 0.8] {
                                let p = hall.place(&c, top + u, flight.x + o, y);
                                if k % 8 == 0 && o < 0. {
                                    solids.clear(p.x, p.y, p.z, 0);
                                    shown.iter().for_each(|shell| solids.add(shell));
                                }
                                // 디딤은 그 선에서 한 단 높이 안에 있다. 더 높으면 디딤을 덮은 판이다.
                                let tread = solids.floor(p.x, p.z, p.y + 0.3) - p.y;
                                let room = solids.ceiling(p.x, p.z, p.y + tread + 0.3) - p.y - tread;
                                if !(-0.05..RISER + 0.03).contains(&tread) || room < CLEAR {
                                    found.push(format!("{u:.2} m 내려가 옆으로 {o:+.1}: 디딤 {tread:+.2}, 여유 {room:.2}"));
                                }
                            }
                        }
                        if let (Some(first), Some(last)) = (found.first(), found.last()) {
                            wrong.push(format!("{code} {dir} 승강장 {i}, {state}, {}곳: {first} ~ {last}", found.len()));
                        }
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "가로막힌 계단: {wrong:#?}");
    }

    /// 오산의 서쪽 벽과 문 칸이 두 방향에서 지도의 2번 출구 앞, 같은 땅 위에 선다.
    #[test]
    fn the_west_front_of_osan_stands_at_exit_2_both_ways() {
        west_front_stands_at_exit_2("P160", "오산");
    }
    /// 평택지제의 서쪽 벽과 문 칸도 옮긴 2번 출구 앞에 선다.
    #[test]
    fn the_west_front_of_jije_stands_at_exit_2_both_ways() {
        west_front_stands_at_exit_2("P164", "평택지제");
    }
    fn west_front_stands_at_exit_2(code: &str, station: &str) {
        use crate::seoul::network::{Database, departure};
        if WEB_LOOK {
            return;
        }
        let db = Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
        let e = entrances().find(|e| e.station == station && e.exit == "2").unwrap();
        for dir in [1., -1.] {
            let start = if dir > 0. { 0 } else { db.route("K1S").stops.len() - 1 };
            let (plan, tracks) = departure(&db, "K1S", start, dir, None, None);
            let c = Course::new(&plan.line, dir, &tracks);
            let st = c.stations.iter().find(|st| st.stop.code == code).unwrap();
            let hall = form_of(code).unwrap().hall.as_ref().unwrap();
            let sides = if dir > 0. { [hall.left, hall.right] } else { [-hall.right, -hall.left] };
            let gate = west_gate(&c, st, sides).expect("출구가 벽에서 멀다");
            let [first, last] = span(st.d + dir * hall.from, st.d + dir * hall.to);
            assert!(gate.d - gate.half > first + 2. && gate.d + gate.half < last - 2., "{dir}: 문이 정면을 벗어남");
            let p = c.place(gate.d, (middle(&c, gate.d) + gate.edge) * c.layout_sign(gate.d), 0.);
            // 출구에서 잰 옆과 안쪽. 벽은 바깥 끝보다 0.25 m 밖이다.
            let (x, z, s, k) = (p.x - e.x, p.z - e.z, js::sin(e.yaw), js::cos(e.yaw));
            let (side, into) = (k * x - s * z, s * x + k * z);
            assert!(js::abs(side) < 0.1 && js::abs(into + e.length / 2. + 0.25) < 0.05, "{dir}: {side:.2} {into:.2}");
        }
    }
}
