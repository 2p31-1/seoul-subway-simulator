//! src/scene/openStation.ts
use crate::scene::open_concrete;
use super::airport_stations::airport_station;
use super::board_sizes::hang_board;
use super::concourse::{Hall, station_hall};
use super::catenary::{FLIGHT_ROOM, aerial, double_cantilever, drop_pairs, support, support_beside, supports_on, suspension};
use super::dangsan::{dangsan_doors, dangsan_station};
use super::geumjeong::geumjeong_station;
use super::dobong::jangam_station;
use super::gaehwa::gaehwa;
use super::geometry::{random, tint, Batch, ProfilePoint, Sweep, HALF, P, P3, PI, WHITE};
use super::seoul_facades::{tree, FOLIAGE};
use super::guil::guil_station;
use super::guro_station::build_guro;
use super::gwangmyeong::gwangmyeong_station;
use super::gyeonggang::{gyeonggang_station, hall_height, samdong_arm, vault_length};
use super::gyeongwon_station::{between_piers, gyeongwon_access, gyeongwon_hall, gyeongwon_station};
use super::gyeongwon_yard::gyeongwon_extra;
use super::han::{han_layout, han_siding, jungang_apart, yongsan_transfer_edge};
use super::hanyang_platform::{PASSAGE, hanyang_platform};
use super::hanyang_seoul::{hanyang_hall, hanyang_seoul};
use super::hanyang_yard::{hanyang_outer, hanyang_side};
use super::jayang::jayang_station;
use super::konkuk::{konkuk, konkuk_access, konkuk_doors, konkuk_hall, konkuk_roof, konkuk_side};
use super::namwirye::namwirye_station;
use super::oksu_station::oksu_station;
use super::platform_access::{below_concourse, boarded, level_gates, pierce, served, stairs_back, stairs_way, stairwell, underpass_end, underpass_end_facing, underpass_steps, underpass_steps_facing, STAIR_HALF, Well};
use super::rail_ground::rail_foot;
use super::signs::{SignKey, Signs};
use super::sindorim::sindorim_station;
use super::platform_finish::{self, DoorFinish, Lintel, Wall, door_finish, lintel, orange_pads, railway_open, unlit_by_day};
use super::platform_details::platform_details;
use super::stations::arex::{arex_station, arex_surface};
use super::stations::arex_parts::Shed;
use super::stations::escalator_gates::prints;
use super::stations::moving_stairs::{BRUSHED, Climb};
use super::stations::escalators::{escalator_pair, escalators, flanks};
use super::stations::stair_house::stair_house;
use super::stations::roof_tops::{Top, flat_top};
use super::stations::susaek_roof::stair_tiers;
use super::stations::maglev::{maglev_station, maglev_steps, maglev_stop};
use super::stations::floor_print;
use super::stations::gate_room::{GateRoom, bands, column, panels};
use super::stations::landing::{HEAD, Hollow};
use super::stations::bridge_hall::{deck_reach, deck_shell, plan_deck_hall, plan_island_hall, plan_under_hall, under_deck_hall};
use super::props::korail_sites::overhead;
use super::stations::direction_boards::hang_guide;
use super::stations::door_heads::{door_head, door_panes};
use super::stations::platform_charts::glass_chart;
use super::stations::under_station::under_station;
use super::stations::yangchon::yangchon_station;
use super::stations::gwanggyo::{gwanggyo_house, gwanggyo_rib, gwanggyo_walls};
use super::stations::gyeongin::gyeongin_station;
use super::stations::gyeongin_halls::gyeongin_form;
use super::stations::crossings::{has_crossing, station_crossing};
use super::stations::sangbong::{sangbong, sangbong_fence, sangbong_island, sangbong_jungang, sangbong_wells};
use super::stations::deck_hall::{deck_hall, deck_soffit, deck_station};
use super::stations::exit_band::{self, Words};
use super::stations::idle_edge::{idle_fill, middle_pair, shut_way};
use super::stations::jichuk_boards;
use super::stations::incheon_screens::{glass_marks, screen_look};
use super::stations::station_front::station_front;
use super::stations::canopies::{VENDORS, canopies, canopy_wires, lift, name_strip, station_roof, tube_post, vendors, waiting_room};
use super::stations::cheongnyangni_mainline::mainline_island;
use super::stations::cheongnyangni::{DECK_REACH, DECK_UNDER, cheongnyangni, cheongnyangni_floor, cheongnyangni_hall, hall_span};
use super::stations::cheonmasan::{cheonmasan_brace, cheonmasan_ceiling, cheonmasan_wall, window_bays};
use super::stations::line34_props::{platform_lift, post_stripes, wall_locker, wall_locker_color};
use super::props::placing::platform as fittings;
use super::stations::refuge_walls::refuge_wall;
use super::stations::uline_hall::plan_uline_hall;
use super::stations::uline_ways;
use super::stations::dark_slabs::dark_slabs;
use super::stations::rear_fences::rear_fence;
use super::stations::well_screen::{screened, well_screen};
use super::stations::well_parapet::well_parapet;
use super::stations::yeoju_yard::yeoju_side;
use super::stations::everline::{everline, everline_station};
use super::stations::gyeonggang_canopy::{Open, gull_canopy, gull_roof, gull_room, gull_room_at};
use super::stations::line2_seongsu::{low_canopy, seongsu_height, seongsu_roofed, seongsu_shed};
use super::stations::sindun::{sindun, sindun_hall, sindun_roof};
use super::stations::suin::{SuinRoof, suin_roof, suin_station};
use super::stations::goldline;
use super::stations::ground_houses::{Gate, footbridge, ground_gate, ground_house, terminal_gate, terminal_room};
use super::stations::daeyami_roof::{daeyami, daeyami_ribs, daeyami_roof};
use super::stations::suin_hall::{darwol_beams, darwol_roof, darwol_row, suin_hall, suin_halls, suin_slab};
use super::stations::hannam::{HANNAM_HANGER, HANNAM_INSET, hannam_shed, hannam_station};
use super::stations::houses::station_houses;
use super::stations::sinchon::{SINCHON_CEILING, sinchon_hall, sinchon_station};
use super::stations::uline::{U_LINE_EAVE, u_line_board, u_line_hall, u_line_lift, u_line_roof};
use super::stations::viaduct_house::{viaduct_house, viaduct_storey};
use super::stations::metro_storey::{build_metro_storey, metro_storey};
use super::stations::incheon1::{Kind as Incheon1, incheon1, incheon1_station};
use super::stations::incheon2::{incheon2, incheon2_station};
use super::stations::dobongsan::{dobongsan_chord, dobongsan_inset, dobongsan_station};
use super::stations::line2_campus::{campus_doorway, campus_leaf, gap_pill, campus_pane, campus_platforms, campus_poster};
use super::stations::line2_elevated::line_two_elevated;
use super::stations::neighbour::{bridge_span, clear_span, hall_aprons, hall_sides, hoegi_aprons, hoegi_beside, mains_beside, neighbour_roads, neighbours, road_beside};
use super::off_tracks::on_siding;
use super::pits::in_stairs;
use super::stations::panel_walls::{battens, panel_wall, panelled};
use super::stations::pungsan::{pungsan, stone_walls};
use super::ballast::ballast;
use super::lane_station::far_face;
use super::other_lines::{partners, yields_ground, yields_hall};
use super::stations::hoegi_house::hoegi_house;
use super::stations::over_halls::{HallLook, hall_gable, hall_look, hall_vault, hall_wings};
use super::stations::sinnae::sinnae_station;
use super::stations::undercroft::undercroft;
use super::stations::line2_finish::{Tile, elevated, finish, line_two_look, stair_axis};
use super::stations::seohae::{seohae, seohae_station};
use super::stations::ansan_line::{door_line, station_key};
use super::stations::line_plaques::{STRIP_REACH, window_strip};
use super::stations::{suin_sheets, uncheon_board};
use super::stations::plastic_seats::window_seat;
use super::stations::platform_hedge::platform_hedge;
use super::stations::line_sheds::{GIRDER_ENDS, Posts, VALLEY, arch_arms, arch_roof, arch_under, arched, build_line_shed, butterfly, butterfly_roof, butterfly_under, girder_arms, girder_roof, lattice_roof, latticed, line_shed, shed_height, shed_inset, shed_under_deck, steel_room, vault_roof, vault_wing, vaulted, waiting_booth};
use super::stations::metro_doors::{PUSH_BAR, Pane, door_ad, later_doors, map_board, metro_doors, older_doors, pane as pane_kind};
use super::station_survey::{station_survey, Lights, Survey};
use super::stop_guide::indicator_distance;
use super::track_boards::{board_in_middle, boards_on_columns, hang_track_boards, has_boards, hold_track_boards, near_edge};
use super::turnout::{platform_access, platform_end};
use super::way::{far_siding_at, gap_at, siding_at};
use super::yeongdeungpo::yeongdeungpo_station;
use super::stations::street_face::StreetFace;
use super::stations::yongsan_front::yongsan_front;
use super::yongsan_roof::yongsan_roof;
use crate::course::{Course, Platform};
use crate::js;
use crate::material::{Mat, WEB_LOOK, mat};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Apron {
    pub left: f64,
    pub right: f64,
    /// -1 or 1 for a railing on that side, else 0.
    pub fence: f64,
}
/// `bench(d, x, s)`
pub type Bench<'a> = &'a dyn Fn(f64, f64, f64);

/// Both edges of an island between a main and a refuge track serve one
/// direction. The strip there is chosen by the island, not by the edge.
fn refuge_header(c: &Course, st: &Platform, labels: &Signs, refuge: [SignKey; 2], edge: f64, s: f64) -> SignKey {
    let far = (edge > gap_at(c, st.d) / 2.) != (st.side > 0.);
    if (s == st.side) == far {
        refuge[usize::from(far)]
    } else if far {
        labels.far_header
    } else {
        labels.header
    }
}

/// Doors of Korail with a broad rail across the glass at waist height, a black strip
/// under the upper pane and a yellow warning at the foot. Read off photographs of each
/// station. Line 1 has whole panes at the stops listed (#542, #783, #785, #5563, #789,
/// #790, #471, #243, #4828, #63, #4827, #274, #27779, #4825, #4331, #4824, #4823, #4820,
/// #244, #2199, #752, #280, #424, #798, #800, #2200) and divided ones at 40 others. The
/// stops of Line 1 without a clear photograph follow the majority, which is an estimate.
fn divided_panes(route: &str, id: &str) -> bool {
    let (route, id) = station_key(route, id);
    let number = |id: &str| id.trim_start_matches('K').parse::<u32>().unwrap_or(0);
    if route.starts_with("K1") {
        return !matches!(
            id,
            "111" | "113" | "115" | "120" | "121" | "122" | "134" | "143" | "144" | "145" | "146" | "147" | "148" | "149" | "150" | "151" | "152" | "155" | "160"
                | "P142" | "P143" | "P146" | "P149" | "P155" | "P157" | "P165"
        );
    }
    match route {
        // Daegok (#28611, #46566). The stops below ground and Wondang have whole panes.
        "K3" => id == "314",
        // Sanbon to Oido (#6583, #30010, #24738, #7409, #18773, #295, #3007, #24628).
        "K4" => (444..=456).contains(&number(id)),
        // Gosaek to Songdo (#370, #42802, #372, #373, #6023, #6024, #30127, #29122, #30122).
        "Kd" => (246..=267).contains(&number(id)),
        // Pangyo (#6030, #18829). Imae and the open stations have whole panes (#665, #680).
        "Kh" => id == "K409",
        _ => false,
    }
}

/// The screens of the Byeollae extension, Byeollae to Amsa History Park.
pub fn byeollae_doors(route: &str, id: &str) -> bool {
    route == "K8" && matches!(id, "804" | "805" | "806" | "807" | "808" | "809")
}

/// Advertising frame on the platform side of the fixed panes. Many of them
/// stand empty.
fn ad_frame(b: &Batch, d: f64, x: f64, s: f64, f: f64, w: f64, print: Option<Mat>) {
    let h = 1.62;
    let y = f + 1.33;
    if !WEB_LOOK && print.is_none() {
        // The light is off, and the pale sheet shows the station around it (928, 24682).
        let enamel = mat("post-enamel");
        b.box_(enamel, d, x + s * 0.075, y, 0.13, h + 0.1, w + 0.1, 0xd9dbda);
        b.box_(enamel, d, x + s * 0.141, y, 0.012, h, w, 0xb4b9ba);
        return;
    }
    b.box_(Mat::STEEL, d, x + s * 0.075, y, 0.13, h + 0.1, w + 0.1, 0xaeb3b3);
    b.box_(Mat::STRIP, d, x + s * 0.143, y, 0.008, h, w, if print.is_none() { 0xe3e8e8 } else { 0xf3f5f4 });
    if let Some(print) = print {
        b.face(print, d, x + s * (0.149 + b.print_gap(d)), y, js::min(w, h) - 0.04, h - 0.04, s * HALF, WHITE, 0.);
    }
}

// KORAIL gates have nearly floor-to-ceiling glazing in black gaskets.
// The fixed lights sit on the track side of the moving door pockets.
#[allow(clippy::too_many_arguments)]
pub fn station_doors(
    b: &Batch,
    labels: &Signs,
    positions: &[f64],
    edge: f64,
    s: f64,
    f: f64,
    width: f64,
    line: f64,
    a: f64,
    z: f64,
    leaves: Option<[&Batch; 2]>,
    // A shorter train opens the doors of its own cars only.
    moving: Option<[f64; 2]>,
) {
    let c = &*b.course;
    let line = line as u32;
    let x = edge + s * 0.18;
    let top = f + 2.27;
    // 글자 면을 유리와 띠에서 더 띄울 값. 한 줄의 문이 모두 같게 양 끝 가운데 큰 쪽을 쓴다.
    let proud = js::max(b.print_gap(a), b.print_gap(z));
    let kh = b.course.line.code == "Kh";
    let kk = b.course.line.code == "Kk";
    let st = c.nearest((a + z) / 2.);
    let look = line_two_look(c, st);
    let shed = look.is_some_and(|look| !look.bare);
    let campus = c.line.code == "K2" && st.stop.code == "209";
    // The other raised stations of Line 2 have a rail on the emergency panes
    // only: yellow at Seongsu, red at Ttukseom, Guro Digital Complex and Daerim.
    // A dark notice hangs on each leaf, and no lines are painted beside the doors.
    let metro = metro_doors(&c.line.code, &st.stop.code, st.outside);
    let older = older_doors(&c.line.code, &st.stop.code, st.outside, labels.korail);
    let later = later_doors(&c.line.code, &st.stop.code, st.outside);
    let loop_rail = look.filter(|_| !campus).map(|look| if look.bare { 0xe3ab2b } else { 0xb8453c }).or(metro.then_some(PUSH_BAR));
    if konkuk(c, st) || look.is_some_and(|look| look.gates) {
        konkuk_doors(b, positions, x, s, f, width, a, z, labels.warning, leaves);
        return;
    }
    let namwirye = b.course.line.code == "K8" && st.stop.code == "821";
    // At a four-track station the two faces of each island serve the
    // same direction. Read the sign for the physical road behind the glass.
    let paired = labels.nine_local_header.is_some();
    let other = if paired {
        edge > gap_at(&b.course, st.d) / 2.
    } else if sangbong_jungang(&b.course.line.code, &st.stop.code) {
        // The refuge track behind platform 2 at Sangbong runs the same way.
        edge > 0.
    } else {
        s != st.side
    };
    let rapid = paired && s == (if other { 1. } else { -1. });
    let band = if rapid {
        labels.nine_express_band
    } else {
        labels.nine_local_band
    };
    let header = match (paired, other, rapid) {
        (true, true, true) => labels.nine_far_express_header,
        (true, true, false) => labels.nine_far_local_header,
        (true, false, true) => labels.nine_express_header,
        (true, false, false) => labels.nine_local_header,
        (false, ..) => Some(match labels.refuge_headers {
            Some(refuge) => refuge_header(c, st, labels, refuge, edge, s),
            None if other => labels.far_header,
            None => labels.header,
        }),
    };
    let dobong = b.course.line.code == "K7" && st.stop.code == "710";
    let dangsan = c.line.code == "K2" && st.stop.code == "237";
    let jayang = b.course.line.code == "K7" && st.stop.code == "728";
    // White frames down to the floor and the names over every door (832, 28567).
    let raised = !WEB_LOOK && (dobong || jayang);
    // Line 1 surface platforms have no painted lines beside the doors. From
    // Gaebong to Incheon a dull red band crosses the glass (#4413, #4329,
    // #4821, #4820, #277); Songnae has none (#30890).
    let line1 = c.line.code.starts_with("K1") && labels.korail;
    let red = line1 && st.stop.code.parse::<u32>().is_ok_and(|n| matches!(n, 143..=149 | 151..=161))
        // The same band north of Seoul and on the Gyeongbu branch (#783, #785, #5563, #543, #752, #280, #798, #2200).
        || line1 && matches!(&*st.stop.code, "113" | "115" | "120" | "P142" | "P143" | "P146" | "P155" | "P165");
    let hongdae = b.course.line.code.starts_with("Kc") && ("K311"..="K315").contains(&&*st.stop.code);
    // The back of Yongsan platform 3 is Gyeongui–Jungang platform 2.
    // Keep the mint stripe and omit the Line 1 next-station strip here.
    let transfer = st.stop.name == "용산"
        && c.track.han.is_some()
        && s == c.dir
        && yongsan_transfer_edge(c, st).is_some_and(|back| js::abs(edge - back) < 0.01);
    // Cheongna and Yeongjong have charcoal door heads without the blue line.
    let charcoal = c.line.code == "Ke" && matches!(&*st.stop.code, "A071" | "A072");
    // Below ground the airport railway has bare steel heads, dark mullions
    // and a row of red marks. Cargo Terminal and Terminal 1 show a blue line.
    let airport = c.line.code == "Ke" && !st.outside;
    // Line 9 marks the emergency panes in red and leaves the sliding doors
    // plain, with three round notices low on the glass.
    let nine = c.line.code.starts_with("K9") && st.stop.code != "901";
    // Ribbed pale lintels with a sky-blue name strip, on the airport maglev.
    let maglev = c.line.code == "Kp";
    // White enamel frames, dark green glass and one golden line.
    let gold = c.line.code == "Km";
    // Shinbundang: white frames, near-black glass and one dark notice band.
    // GTX-A: the same white head with orchid jambs and an orchid stripe.
    let shin = c.line.code == "Kg";
    let gtx = c.line.code.starts_with("Ko");
    // Mint door heads: Seobinggo and Hannam 2019, Eungbong 2019 and 2022.
    let jungang = {
        let code = &*st.stop.code;
        let number = code.strip_prefix('K').and_then(|n| n.parse::<u32>().ok()).unwrap_or(0);
        match &*c.line.code {
            "Kc" | "KcS" => matches!(number, 110..=113 | 115..=138 | 316..=335) || matches!(code, "P313" | "P314") || code == "K315" && &*c.line.code == "KcS",
            // Uncheon and Imjingang (4934, 4935).
            "KcN" | "KcD" => matches!(number, 335..=337),
            "Ki" => matches!(code, "S07" | "S08" | "S09" | "S10"),
            line => line.starts_with("Kf") && ["P12", "P13", "P14", "K118", "K119", "K12"].iter().any(|p| code.starts_with(p)),
        }
    };
    // These doors divide the glass at waist height (#358, #462, #932, #7997).
    // Hoegi (#3172) and Gyeongchun Sangbong (#954) have undivided panes, and
    // Yongsan, Wangsimni, Jungnang and Sangbong show no clear photograph.
    let split = jungang
        && matches!(c.line.code.as_bytes(), [b'K', b'c' | b'f', ..])
        && !matches!(&*st.stop.code, "K110" | "K116" | "K118" | "K119" | "K120" | "K315" | "K316" | "K328")
        || labels.korail && divided_panes(&c.line.code, &st.stop.code);
    // Geumjeong was refitted by 2022: a rail across the fixed panes, whole leaves with a
    // red band (#982, #6153). Earlier photographs show whole panes (#424, #983).
    let refit = labels.korail && matches!(station_key(&c.line.code, &st.stop.code), ("K4", "443") | (_, "P149"));
    let split = split || refit;
    let byeollae = byeollae_doors(&c.line.code, &st.stop.code);
    // Whole panes with a red band on the emergency exits only. Yadang opened
    // later than its neighbours and has them too (30743).
    let whole = hongdae || c.line.code == "Kc" && st.stop.code == "K328";
    // Pink with less blue than the colour of the line: 3774, 125, 121, 415.
    let gtx_pink = if WEB_LOOK { 0xb36fae } else { 0xb3729f };
    let header_trim = if gtx {
        Some(gtx_pink)
    } else if shin {
        Some(0xd3d5d4)
    } else if gold {
        Some(0xd9a035)
    } else if maglev {
        Some(0xb3b9be)
    } else if transfer || jungang {
        Some(0x76bdae)
    } else if c.line.code == "Ki" && st.outside && st.stop.code == "S11" {
        Some(0x45bfa0)
    } else if c.line.code == "Ki" && (!st.outside || st.stop.code == "S12") {
        Some(0xa2d532)
    } else if hongdae {
        Some(0x43a5a1)
    } else if b.course.line.code == "Ke" && st.stop.code == "A06" {
        Some(0x5cb6dc)
    } else if charcoal {
        Some(0x54575c)
    } else if c.line.code == "Ka" && &*st.stop.code > "I132" {
        // Incheon Line 1 has no blue line at the stations of 2009 and 2025.
        Some(0x8f8886)
    } else if c.line.code == "Ka" && &*st.stop.code < "I110" {
        Some(0xb9bdc0)
    } else if airport {
        // Terminal 2 has no blue line over the doors (526).
        Some(if matches!(&*st.stop.code, "A09" | "A10") || WEB_LOOK && st.stop.code == "A11" { 0x3f8fc4 } else { 0x9b9fa3 })
    } else if st.stop.code == "K245" {
        Some(0xe6a62d)
    } else if st.stop.code == "443" {
        Some(0x52abc8)
    } else if st.stop.code == "141" {
        Some(0x1a317b)
    } else {
        None
    };
    // The Suin section has an orange stripe. Choji keeps the blue of Line 4.
    let suin = c.line.code == "Kd";
    let bundang = (suin || kh) && !st.outside;
    let amber = bundang && !kh
        || suin
            && (matches!(&*st.stop.code, "K209" | "K210" | "K233" | "K248" | "K249" | "K250" | "K259" | "K269" | "K270")
                || ("K260"..="K267").contains(&&*st.stop.code));
    let trim = if let Some(trim) = header_trim.filter(|_| gtx || shin) {
        trim
    } else if dangsan {
        0x328247
    } else if look.is_some_and(|look| look.bare) {
        0x74787b
    } else if amber {
        0xeda22c
    } else if let Some(paint) = door_line(c, st, [edge, s]) {
        paint
    } else if suin && st.stop.code == "K254" {
        0x52abc8
    } else if jayang {
        0x717d27
    } else if st.stop.code == "K114" {
        0x4a977e
    } else if dobong {
        if WEB_LOOK { 0x576923 } else { 0x6c8747 }
    } else if namwirye {
        0xe4e2dc
    } else if kh {
        0x3f74bd
    } else if labels.warning.is_some() {
        0x777a78
    } else {
        header_trim.unwrap_or(if labels.korail {
            // KORAIL doors of the Ilsan, Gwacheon and Ansan lines carry the line
            // colour, seen at 316, 438, 451 and 455, where Line 1 has the
            // operator's navy.
            match &*c.line.code {
                "K3" => 0xe28c45,
                "K4" => 0x4faacf,
                _ => 0x175099,
            }
        } else if nine { 0xb9bec1 } else { line })
    };
    // Korail stops on Lines 1, 3 and 4 keep the operator's own doors.
    const CLEAR: DoorFinish =
        DoorFinish { head: 0x8b9095, frame: 0x9b9fa3, glass: 0x95abb0, rim: None, plain: true, strip: None, bar: None };
    let maker = if labels.korail && !hongdae {
        None
    } else if nine {
        // Line 9: a plain mid-grey head with the names printed on it, bare posts and
        // slate blue frames round the glass (#5130, #5033, #5128, #5122, #39227).
        Some(DoorFinish { head: 0x71767b, rim: Some(0x46565f), ..CLEAR })
    } else if gold {
        // Gimpo Goldline: a white head over one broad golden line, and a lime bar
        // across the fixed panes (#6716, #6366, #30567, #30585).
        Some(DoorFinish { head: 0xf4f4f1, frame: 0xeff0ee, glass: 0x3f6f63, plain: false, bar: Some(0xb4bd3c), ..CLEAR })
    } else if airport {
        Some(CLEAR)
    } else {
        door_finish(&c.line.code, &st.stop.code)
    };
    let strip = if labels.korail { None } else { door_head(&c.line.code, &st.stop.code) };
    let panes = if labels.korail { None } else { door_panes(&c.line.code, &st.stop.code) };
    let rim = maker.and_then(|m| m.rim);
    // The glass of the Goldline has a teal border (#6717, #6720, #40269).
    let teal = (gold && !WEB_LOOK).then_some(goldline::BORDER);
    // Incheon Lines 1 and 2 and the Seohae Line print strips on clear panes.
    let prints = screen_look(&c.line.code, st).map(|look| glass_marks(b, look, st, x, s, f));
    let printed = prints.as_ref().map(|p| p.look);
    // The panes of a covered platform are dark from the platform and clear from the track.
    let covered = !WEB_LOOK && (campus || !st.outside);
    let glaze = |k: &Batch, d: f64, x: f64, y: f64, thick: f64, high: f64, long: f64, tint: u32| {
        if !covered {
            return k.box_(Mat::SCREEN_GLASS, d, x, y, thick, high, long, tint);
        }
        let shade = if gold { 0xa8e0cf } else { 0xffffff };
        k.face(Mat::DARK_GLASS, d, x + s * thick / 2., y, long, high, s * HALF, shade, 0.);
        k.face(Mat::TRACK_GLASS, d, x - s * thick / 2., y, long, high, -s * HALF, tint, 0.);
    };
    let glass = |plain: u32| {
        if printed.is_some() {
            0x6a7577
        } else if gold {
            0x3f6f63
        } else if campus {
            0xffffff
        } else if gtx || shin || bundang {
            0x66747a
        } else {
            maker.map_or(plain, |m| m.glass)
        }
    };
    let metal = if let Some(look) = printed {
        look.frame()[0]
    } else if gtx {
        0xdcdad5
    } else if shin {
        0xe6e8e7
    } else if gold {
        0xeff0ee
    } else if maglev {
        0xb3b9be
    } else if charcoal {
        0x74777d
    } else if dangsan || shed {
        0x414344
    } else if look.is_some() {
        0x74787b
    } else if jayang {
        0xe8eae8
    } else if st.stop.code == "K114" {
        0xc1e1d8
    } else if dobong {
        if WEB_LOOK { 0xd9dad6 } else { 0xe2e4e2 }
    } else if namwirye {
        0xe6e2d9
    } else if kh {
        0xd6d6d0
    } else if kk {
        0xdfe2df
    } else if labels.warning.is_some() {
        0x48494b
    } else if labels.korail && maker.is_none() {
        0xc6c8c8
    } else {
        maker.map_or(if c.line.code == "Ka" || super::stations::ku_survey::here(&c.line.code) { 0xe2e5e7 } else { 0x9b9fa3 }, |m| m.frame)
    };
    // Orange fixed reveals and a separate band on the moving leaves.
    let id = &*st.stop.code;
    let orange = c.line.code == "Kb";
    let uline = c.line.code.starts_with("Kj") && ("U110"..="U125").contains(&id);
    // Only Hoeryong still had its red runners in the recent platform photographs.
    // Balgok and Beomgol lay dark mats at some of the doors.
    let mats = match id {
        "U110" if uline => Some(3),
        "U111" if uline => Some(1),
        "U112" if uline => Some(2),
        _ => None,
    };
    // Dongdaemun, 2018 to 2026 photographs: purple posts beside each doorway.
    let purple = c.line.code == "K4" && st.stop.code == "421";
    // Dongmyo (#27896) has lilac strips beside its doors.
    let lilac = maker.is_some() && c.line.code.starts_with("K1") && st.stop.code == "127";
    let sillim = !WEB_LOOK && c.line.code == "Kn";
    let jamb = if lilac { 0x7560ab } else if purple { 0x7a66ad } else if orange { 0xeb923a } else if gtx { gtx_pink } else if uline { 0xe6e6e2 } else { metal };
    let xx = x - s * 0.12;
    b.sweep(
        Mat::DOOR_HEAD,
        a,
        z,
        &[
            P3(xx, top, 0.57),
            P(xx, top + 0.65),
            P(x + s * 0.12, top + 0.65),
            P(x + s * 0.12, top),
            P3(xx, top, 0.57),
        ],
        if kk || gtx || shin || orange || gold || uline || jayang || dangsan || shed {
            0xf3f4f3
        } else if bundang {
            0xe2e5e6
        } else {
            maker.map_or(metal, |m| m.head)
        },
        1.,
        3.2,
    );
    // The pink line runs along the head at Amsa History Park (#18528, #4856) and at no other
    // stop of the extension (#18798, #4851, #18678, #4852, #18799, #18526).
    let bare_head = byeollae && st.stop.code != "809";
    // A separate plate keeps the lit face of the lintel flat.
    let ribbed = !WEB_LOOK && lintel(&c.line.code, &st.stop.code) == Some(Lintel::Grey);
    let flush = maker.filter(|_| labels.flush_header || nine || gold || airport);
    if let Some(maker) = flush {
        b.sweep(Mat::DOOR_HEAD, a, z, &[P3(x + s * 0.1225, top, 1.25), P3(x + s * 0.1225, top + 0.65, 1.25)], maker.head, 1., 3.2);
    }
    if let Some(pale) = printed.and_then(|look| look.head()) {
        b.sweep(Mat::BASE, a, z, &[P3(x + s * 0.1225, top, 1.35), P3(x + s * 0.1225, top + 0.65, 1.55)], pale, 1., 3.2);
    }
    for v in [-1., 1.] {
        let print = flush.is_some() && v == s;
        let q = x + v * if print { 0.128 } else { 0.124 };
        if print {
            // Lines 5 to 8 run the line colour above the names.
            let h = if matches!(c.line.code.as_bytes(), [b'K', b'5'..=b'8', ..]) { 0.5 } else { 0.068 };
            if bare_head {
                // The names stand alone on the head.
            } else if ribbed {
                // The grey heads of Lines 7 and 8 have no coloured line. A ribbed
                // strip of bare metal runs along their foot (347, 52961, 20174).
                b.sweep(Mat::PAINT, a, z, &[P(q, top + 0.004), P(q, top + 0.138)], 0x7f8588, 1., 3.2);
                for i in 0..7 {
                    let y = top + 0.006 + 0.019 * f64::from(i);
                    let out = q + v * 0.006;
                    b.sweep(Mat::STEEL, a, z, &[P3(out, y, 1.1), P3(out, y + 0.012, 1.25)], 0xd3d7d8, 1., 3.2);
                }
            } else if strip.is_none_or(|p| p.stripe) {
                // The green line on the white heads of Line 7 is broader (5908, 5189, 5186, 7384).
                let broad = !WEB_LOOK && c.line.code == "K7" && ("710".."732").contains(&&*st.stop.code) && st.stop.code != "728";
                let deep = if gold || raised { 0.052 } else if broad { 0.055 } else { 0.031 };
                b.sweep(Mat::PAINT, a, z, &[P(q, top + h), P(q, top + h + deep)], if broad { 0x5a8a3c } else { trim }, 1., 3.2);
            }
            b.sweep(Mat::BASE, a, z, &[P(q, top + 0.56), P(q, top + 0.566)], 0x9a9ea2, 1., 3.2);
            continue;
        }
        if orange {
            b.sweep(Mat::PAINT, a, z, &[P(q, top), P(q, top + 0.064)], jamb, 1., 3.2);
        } else if strip.is_none() && !bare_head && !maker.is_some_and(|m| m.plain) && (WEB_LOOK || !uline) && !sillim {
            let (low, high) = match maker.and_then(|m| m.strip) {
                Some(strip) => (0.004, strip),
                None => (0.068, if gtx { 0.16 } else if gold { 0.125 } else { 0.099 }),
            };
            b.sweep(Mat::PAINT, a, z, &[P(q, top + low), P(q, top + high)], trim, 1., 3.2);
        }
        if let Some(band) = strip.and_then(|p| p.band) {
            let q = x + v * 0.1225;
            // As bright as the printed name strips, so that both read as one band.
            b.sweep(Mat::STRIP, a, z, &[P3(q, top + 0.13, 0.647), P3(q, top + 0.53, 0.647)], band, 1., 3.2);
        }
        if strip.is_some_and(|p| p.stripe) {
            b.sweep(Mat::PAINT, a, z, &[P(q, top + 0.488), P(q, top + 0.516)], trim, 1., 3.2);
        }
        // Names on the heads of Korail stand below both seams (#3882, #7409, #660),
        // so do those of Seohae and Incheon (#513, #29140).
        let railway = labels.korail && maker.is_none() || printed.is_some();
        for h in if railway { [0.51, 0.57] } else if sillim { [0.13, 0.6] } else { [0.32, 0.55] } {
            b.sweep(Mat::BASE, a, z, &[P(q, top + h), P(q, top + h + 0.009)], 0x787e85, 1., 3.2);
        }
    }
    b.sweep(
        Mat::STEEL,
        a,
        z,
        &[
            P(x - 0.128, top + 0.645),
            P(x - 0.128, top + 0.678),
            P(x + 0.128, top + 0.678),
            P(x + 0.128, top + 0.645),
        ],
        0x646970,
        1.,
        3.2,
    );
    // The stop displays at this edge: distance, and whether the train runs
    // against the course.
    let own = s == st.side && js::abs(edge - s * st.edge) < 0.01;
    let beside = b.displays.iter().filter(|at| js::abs(at[1] - edge) < 0.3 && at[0] > a && at[0] < z).map(|at| (at[0], at[2] < 0.));
    let mut displays: Vec<(f64, bool)> = own.then(|| (indicator_distance(c, st), false)).into_iter().chain(beside).collect();
    if labels.indicator.is_none() {
        displays.clear();
    }
    displays.sort_by(|p, q| p.0.total_cmp(&q.0));
    let clear = |at: f64, room: f64| displays.iter().all(|(d, _)| js::abs(at - d) > room);
    let divide = |k: &Batch, d: f64, x: f64, l: f64| {
        k.box_(Mat::RUBBER, d, x, f + 1.04, 0.04, 0.17, l, 0x1d2226);
        k.box_(Mat::STEEL, d, x, f + 1.04, 0.062, 0.062, l, metal);
    };
    let edging = panes.map(|p| p.rim).or(teal);
    let bays = Cell::new(0);
    let exit_words = exit_band::words(&c.line.code, &st.stop.code, labels.korail);
    let exit_notice = exit_band::has_notice(&c.line.code);
    let fixed_part = |lo: f64, hi: f64, recess: Option<bool>| {
        let count = if recess.is_some() { 1. } else { js::ceil((hi - lo) / 1.68) };
        for j in js::upto(0., count, 1.) {
            let l = (hi - lo) / count;
            let d = lo + (j + 0.5) * l;
            if l < 0.15 {
                continue;
            }
            let pane = x - s * 0.045;
            if kk {
                // EverLine lights sit in broad white frames with a black border.
                for o in [-1., 1.] {
                    b.box_(Mat::BASE, d + o * (l / 2. - 0.05), pane, f + 1.13, 0.11, 2.26, 0.1, metal);
                }
                b.box_(Mat::BASE, d, pane, f + 0.13, 0.092, 0.26, l, metal);
            } else {
                let key = if gold { Mat::BASE } else { Mat::STEEL };
                b.box_(key, d - l / 2. + 0.04, pane, f + 1.13, 0.125, 2.26, 0.08, if airport { 0x45494d } else { metal });
                b.box_(Mat::BASE, d, pane, f + 0.094, 0.092, 0.188, l, printed.map_or(if raised || !WEB_LOOK && namwirye { metal } else if uline && !WEB_LOOK { 0xe2e5e7 } else { 0x93989c }, |look| look.frame()[1]));
            }
            if let Some(turned) = recess {
                // Service cutout around the angled cab display. Keep the mullion
                // clear of its face and the full-height passenger leaves intact.
                glaze(b, d, pane, f + 0.8675, 0.024, 1.345, l - 0.08, 0x95abb0);
                // From the display towards the train that reads it.
                let at = |x: f64| if turned { lo + x } else { hi - x };
                glaze(b, if turned { d + 0.377 } else { d - 0.377 }, pane, f + 1.878, 0.024, 0.676, l - 0.834, 0x95abb0);
                b.box_(Mat::STEEL, at(0.415), pane + s * 0.36, f + 1.879, 0.044, 0.676, 0.754, 0x424749);
                for h in [1.54, 2.206] {
                    b.box_(Mat::STEEL, at(0.415), pane + s * 0.18, f + h, 0.398, 0.041, 0.754, metal);
                }
                b.box_(Mat::STEEL, at(0.046), pane + s * 0.18, f + 1.879, 0.398, 0.676, 0.016, metal);
            } else {
                glaze(b, d, pane, f + 1.205, 0.024, 2.02, l - 0.08, glass(0x95abb0));
            }
            let ([foot, tall], [inset, middle, high, wide]) =
                if kk { ([0.295, 0.07], [0.135, 1.24, 1.87, 0.07]) } else { ([0.201, 0.046], [0.055, 1.196, 1.955, 0.032]) };
            for h in [f + foot, top - 0.044] {
                b.box_(Mat::RUBBER, d, pane, h, 0.063, tall, l - 0.08, edging.unwrap_or(0x222528));
            }
            for dir in [-1., 1.] {
                b.box_(Mat::RUBBER, d + dir * (l * 0.5 - inset), pane, f + middle, 0.061, high, wide, edging.unwrap_or(0x222628));
            }
            if let Some(prints) = &prints {
                if recess.is_none() {
                    prints.pane(d, pane, l - 0.08, j, count, js::round(lo / 5.) % 2. == 0.);
                }
                continue;
            }
            if kk && !WEB_LOOK {
                super::stations::ku_yongin::pane(b, &st.stop.code, d, l, pane, s, f, positions, width);
                continue;
            }
            // The end of the pane next to a door.
            let near = if j == 0. { -1. } else { 1. };
            if exit_notice && recess.is_none() {
                exit_band::notice_at(b, d, pane, s, f + 1.5, l, near);
            }
            if split {
                divide(b, d, pane, l - 0.08);
                // Emergency panes carry a red push bar under the rail, every pane
                // between two doors (364, 628, 515).
                if (j == 0. || !WEB_LOOK) && l > 0.7 {
                    b.box_(Mat::PAINT, d, pane, f + 0.9, 0.05, 0.075, l - 0.14, 0xa8383a);
                    if let Some(words) = exit_words {
                        exit_band::on_bar(b, words, d, pane + s * 0.01, s, f + 0.9, 0.06, l, near);
                    }
                }
                continue;
            }
            if campus {
                campus_pane(b, d, pane, s, f, l);
                continue;
            }
            if whole {
                // Smoked panes stay plain but for the emergency exit, one to a bay:
                // a red band with yellow words in the middle (205, 559, 30597).
                if j == 0. && l > 0.7 {
                    b.box_(Mat::PAINT, d, pane, f + 0.93, 0.031, 0.062, l - 0.14, 0xb5323a);
                    b.box_(Mat::PAINT, d, pane, f + 0.93, 0.035, 0.04, (l - 0.14) * 0.42, 0xe3bd3a);
                    if !WEB_LOOK {
                        exit_band::on_bar(b, Words::Middle, d, pane + s * 0.002, s, f + 0.93, 0.04, l, near);
                    }
                }
            } else if panes.is_none_or(|p| p.every || j == 0.) {
              b.box_(
                Mat::PAINT,
                d,
                pane,
                f + 1.02,
                0.031,
                if kh { 0.041 } else if kk { 0.115 } else if red && !nine { 0.085 } else if nine { 0.068 } else { 0.041 },
                l - if kk { 0.33 } else { 0.11 },
                if kh && !bundang {
                    0xc03526
                } else if kk {
                    0xb23238
                } else if airport || nine {
                    0xb5463e
                } else if gtx {
                    0x8e2f42
                } else if shin {
                    0xb3282f
                } else if bundang {
                    // Red under the rail at Seonjeongneung and Gangnam-gu Office (364, 29).
                    if WEB_LOOK { 0xa9adb0 } else { 0xb5323a }
                } else if red {
                    0x9c4543
                } else if uline {
                    0xa93a34
                } else if let Some(rail) = loop_rail {
                    rail
                } else {
                    maker.and_then(|m| m.bar).unwrap_or(if exit_words.is_some() { 0xb5323a } else { 0x9ebec3 })
                },
              );
              if let Some(words) = exit_words.filter(|_| !whole) {
                  exit_band::on_bar(b, words, d, pane, s, f + 1.02, if red && !nine { 0.085 } else if nine { 0.068 } else { 0.041 }, l, near);
              }
            }
            if panes.is_some_and(|p| p.exit) && l > 0.7 {
                // Beside the door the exit opens towards.
                let o = if j == 0. { -1. } else { 1. };
                b.box_(Mat::PAINT, d + o * (l / 2. - 0.17), pane, f + 1.02, 0.035, 0.066, 0.2, 0xb0322f);
                if !WEB_LOOK {
                    exit_band::plate_at(b, d, pane, s, f + 1.02, l, o);
                }
            }
            if uline && !WEB_LOOK {
                super::stations::ku_survey::pane(b, d, pane, s, f, l);
                continue;
            }
            if teal.is_some() && l > 0.9 {
                goldline::exit_bar(b, d, pane + s * 0.024, s, f);
            }
            if !WEB_LOOK && matches!(&*c.line.code, "Kl" | "Kn") && l > 1. {
                let right = s * b.layout_sign(d) > 0.;
                super::stations::kx_sillim::window_map(b, st, labels.network_map, [d, pane + s * 0.022, f], s, l, right, positions, width);
            }
            let mapped = labels.network_map.filter(|_| WEB_LOOK || !matches!(&*c.line.code, "Kl" | "Kn")).filter(|_| {
                let long = j == 0. && l > 1.2;
                bays.set(bays.get() + i32::from(long));
                long && bays.get() % 4 == 2
            });
            // A network map in every fourth bay: photos 26551, 30195 and 5925, and 30575 on the Goldline.
            if let Some(map) = mapped {
                b.face(map, d, pane + s * 0.022, f + 1.62, 1.2, 0.9, s * HALF, WHITE, 0.);
            } else if let Some(poem) = labels.poem.filter(|_| j == 0. && l > 1. && bays.get() % 4 == 0) {
                b.face(poem, d, pane + s * 0.022, f + 1.6, 0.8, 1.2, s * HALF, WHITE, 0.);
            } else if let (Some(glass), true) = (&labels.city_glass, l > 0.95 && j == 0.) {
                for k in [-1., 1.] {
                    b.face(glass.name, d, pane + k * 0.023, f + 1.5, 0.77, 0.294, k * HALF, WHITE, 0.);
                }
            } else if let (Some(band), true) = (band, l > 0.8) {
                b.face(band, d, pane + s * 0.022, f + 1.09, 0.77, 0.154, s * HALF, WHITE, 0.);
            } else if kh && !bundang {
                for h in [1.14, 1.179, 1.218] {
                    b.box_(Mat::PAINT, d, pane, f + h, 0.033, 0.016, l - 0.11, 0xd4d8d2);
                }
            } else if kk {
                // Emergency wording along the red band, too small to read.
                if l > 0.9 {
                    b.box_(Mat::PAINT, d, pane, f + 1.02, 0.034, 0.018, 0.52, 0xeccfce);
                }
            } else if panes.is_none() && !labels.korail && j == 0. && l > 0.7 && !sillim {
                b.face(labels.operator, d, pane + s * (0.021 + proud), f + 1.31, 0.407, 0.11, s * HALF, WHITE, 0.);
            }
        }
    };
    let fixed = |lo: f64, hi: f64| {
        // The opening reaches further towards the train, which looks at the
        // display from there. Trains with their heads close together share one.
        let mut openings: Vec<([f64; 2], bool)> = vec![];
        for &(d, turned) in &displays {
            let [from, to] = if turned { [d - 0.39, d + 1.55] } else { [d - 1.55, d + 0.39] };
            if lo >= from || hi <= to {
                continue;
            }
            match openings.last_mut() {
                Some(([_, end], way)) if from < *end => {
                    if *way == turned {
                        *end = to;
                    }
                }
                _ => openings.push(([from, to], turned)),
            }
        }
        let mut at = lo;
        for ([from, to], turned) in openings {
            fixed_part(at, from, None);
            fixed_part(from, to, Some(turned));
            at = to;
        }
        fixed_part(at, hi, None);
    };
    let mut cursor = a;
    for (i, &d) in positions.iter().enumerate() {
        fixed(cursor, d - width * 0.5);
        if !WEB_LOOK && c.line.code == "K2S" && st.stop.code == "211-3" {
            // Purple posts on both sides of every door of Yongdu (501, 4178, 27379).
            for o in [-1., 1.] {
                b.box_(Mat::PAINT, d + o * (width * 0.5 + 0.045), x + s * 0.035, (f + top) / 2., 0.13, top - f, 0.09, 0x6a5a9c);
            }
        }
        let gap = d - width * 0.5 - cursor;
        let middle = (cursor + d - width * 0.5) / 2.;
        if uline && !WEB_LOOK && clear(middle, 2.6) {
            super::stations::ku_survey::between(b, id, i, positions.len(), [cursor, d - width * 0.5], x, s, f);
        }
        if panes.is_some_and(|p| p.ads) && i % 2 == 1 && gap > 1.9 && clear(middle, 2.6) {
            let print = (i % 8 != 7).then(|| labels.ads[(i >> 1) % 4]);
            ad_frame(b, middle, x + s * 0.02, s, f, js::min(2.3, gap - 0.3), print);
        } else if let Some(charts) = labels.charts.filter(|_| panes.is_some() && i % 4 == 2 && gap > 1.2)
            && clear(cursor + 0.84, 1.9)
        {
            // One sheet to a car, on the pane beside its third door.
            let pane = gap / js::ceil(gap / 1.68);
            glass_chart(b, &charts, cursor + js::min(0.84, pane / 2.), x - s * 0.045, s, f);
        }
        if teal.is_some() && i % 4 == 1 && gap > 1.3 && clear(middle, 2.6) {
            goldline::pane_poster(b, labels.ads[(i >> 2) % 4], cursor + 0.62, x + s * 0.035, s, f);
        }
        if let Some([notice, lit]) = labels.gate_ad
            && i % 6 == 3
            && gap > 1.9
            && clear(middle, 2.6)
        {
            // A notice as high as the doors under a lit box: photos 30243 and 30218.
            let w = js::min(2.6, gap - 0.2);
            b.box_(Mat::STEEL, middle, x + s * 0.03, f + 1.17, 0.05, 2.06, w + 0.06, 0x9da3a6);
            b.face(notice, middle, x + s * 0.058, f + 1.17, w, 2., s * HALF, WHITE, 0.);
            b.box_(Mat::STEEL, middle, x + s * 0.2, top + 0.33, 0.16, 0.52, w + 0.04, 0xb7bbbc);
            b.face(lit, middle, x + s * 0.283, top + 0.33, w, 0.48, s * HALF, WHITE, 0.);
        }
        if campus && i % 3 == 1 && gap > 1.4 && clear(middle, 2.6) {
            campus_poster(b, labels.ads[(i / 3) % 4], middle, x + s * 0.03, s, f);
        }
        if gap > 1.4 && gap < 5. && clear(middle, 2.6) {
            match pane_kind(i, metro, older, later) {
                Pane::Poster if later => door_ad(b, labels.ads[(i / 2) % 4], d - width * 0.5, gap, x, s, f),
                Pane::Poster => ad_frame(b, middle, x + s * 0.02, s, f, js::min(1.64, gap - 0.3), Some(labels.ads[(i / 2) % 4])),
                Pane::Map => map_board(b, middle, x - s * 0.01, s, f, js::min(1.5, gap - 0.4)),
                // A sheet of the network on one of the two panes (4205, 27311, 1300, 4849).
                Pane::Clear if i % 4 == 3 && gap > 2.2 && panes.is_some_and(|p| p.exit) => {
                    map_board(b, middle + gap / 4., x - s * 0.01, s, f, js::min(1.1, gap / 2. - 0.3));
                }
                Pane::Clear => {}
            }
        }
        cursor = d + width * 0.5;
        for o in [-1., 1.] {
            let opens = moving.is_none_or(|[from, to]| d > from && d < to);
            let leaf = leaves.filter(|_| opens).map_or(b, |leaves| leaves[if o < 0. { 0 } else { 1 }]);
            let mid = d + o * width * 0.25;
            let px = x + s * 0.058;
            let span = width * 0.5 - 0.01;
            glaze(leaf, mid, px, f + 1.203, 0.028, 2.04, span, glass(0x99b9c3));
            if kk {
                leaf.box_(Mat::BASE, mid, px, f + 0.1, 0.058, 0.2, span, metal);
                for e in [0.032, width * 0.5 - 0.032] {
                    leaf.box_(Mat::BASE, d + o * e, px, f + 1.16, 0.056, 2.12, 0.062, metal);
                }
            } else {
                leaf.box_(Mat::STEEL, mid, px, f + 0.068, 0.058, 0.136, span, metal);
            }
            if gold && WEB_LOOK {
                leaf.box_(Mat::PAINT, mid, px, f + 0.24, 0.044, 0.13, span - 0.16, 0xe6c22a);
            }
            for h in [f + if kk { 0.235 } else { 0.156 }, top - 0.064] {
                leaf.box_(Mat::RUBBER, mid, px, h, 0.046, 0.082, span, rim.or(teal).unwrap_or(0x202226));
            }
            let (at, thick) = if panes.is_some() { (0.02, 0.036) } else { (if kk { 0.092 } else { 0.034 }, 0.064) };
            leaf.box_(Mat::RUBBER, d + o * at, px, f + 1.16, 0.049, 2.08, thick, edging.unwrap_or(0x1d2226));
            leaf.box_(
                Mat::RUBBER,
                d + o * (width * 0.5 - if kk { 0.09 } else { 0.032 }),
                px,
                f + 1.16,
                0.049,
                2.08,
                0.059,
                rim.or(teal).unwrap_or(0x1d2226),
            );
            super::stations::kh_survey::foot_label(leaf, st, d, mid, px, s, f);
            if let Some(prints) = &prints {
                prints.leaf(leaf, mid, px, span - 0.11, o);
            } else if teal.is_some() {
                goldline::leaf_prints(leaf, mid, px + s * 0.024, s, f, span - 0.16, o * s * b.layout_sign(d) < 0.);
            } else if campus {
                campus_leaf(leaf, d + o * 0.17, px, s, f);
            } else if loop_rail.is_some() || older {
                gap_pill(leaf, mid, px, s, f);
            } else if orange {
                leaf.box_(Mat::PAINT, mid, px, f + 1.08, 0.039, 0.137, span - 0.106, 0xe58c35);
            } else if let Some(glass) = &labels.city_glass {
                leaf.box_(Mat::PAINT, mid, px, f + 1.036, 0.033, 0.074, span - 0.106, 0x343539);
                for k in [-1., 1.] {
                    leaf.face(glass.name, mid, px + k * 0.023, f + 1.5, 0.57, 0.218, k * HALF, WHITE, 0.);
                    leaf.face(glass.gap, mid, px + k * 0.023, f + 0.694, 0.73, 0.431, k * HALF, WHITE, 0.);
                }
            } else if let Some(warning) = labels.warning {
                leaf.box_(Mat::PAINT, mid, px, f + 1.036, 0.033, 0.036, span - 0.106, 0x9c5148);
                for k in [-1., 1.] {
                    leaf.face(warning, mid, px + k * 0.024, f + 1.38, 0.691, 0.207, k * HALF, WHITE, 0.);
                }
                if b.course.line.code != "K6" {
                    // Over the studs at the doors.
                    floor_print::strip(b, Mat::PAINT, mid, edge + s * 0.421, f + 0.0225, 0.174, 0.79, 0., 0xe5ac38);
                    for k in [-1., 1.] {
                        floor_print::strip(b, Mat::PAINT, mid + k * 0.187, edge + s * 0.571, f + 0.0225, 0.069, 0.48, s * k * 0.69, 0xe5ac38);
                    }
                }
            } else if shin || gtx {
                // Notice band with the door number, level with the hand.
                leaf.box_(Mat::PAINT, mid, px, f + 1.16, 0.034, 0.1, span - 0.12, if shin { 0x17191c } else { 0xbfc0c4 });
                if gtx {
                    leaf.box_(Mat::PAINT, mid, px, f + 0.3, 0.034, 0.16, span - 0.13, 0xe3b81c);
                }
                leaf.box_(Mat::PAINT, d + o * 0.2, px, f + 1.16, 0.038, 0.05, 0.05, if shin { 0xdadcdc } else { 0x7a2f63 });
            } else if let (Some(caution), true) = (labels.caution, (rim.is_some() || byeollae) && !(nine && id <= "925")) {
                // A dark strip at waist height and a rounded notice above it.
                if panes.is_none_or(|p| p.waist && p.strip.is_none()) {
                    leaf.box_(Mat::PAINT, mid, px, f + 1.1, 0.033, 0.085, span - 0.106, 0x3c4f57);
                }
                if panes.is_none_or(|p| p.pill) {
                    leaf.face(caution, mid, px + s * (0.018 + proud), f + 1.38, 0.62, 0.155, s * HALF, WHITE, 0.);
                }
                let left = o * s * b.layout_sign(d) < 0.;
                if let (Some(color), Some(rush)) = (panes.and_then(|p| p.strip), labels.rush) {
                    // The print stands on the left leaf, as seen from the platform.
                    if panes.is_some_and(|p| p.film) {
                        leaf.face(Mat::SCREEN_GLASS, mid, px + s * 0.0165, f + 1.1, span - 0.106, 0.085, s * HALF, WHITE, 0.);
                    } else {
                        leaf.box_(Mat::PAINT, mid, px, f + 1.1, 0.033, 0.085, span - 0.106, color);
                    }
                    if left {
                        leaf.face(rush, mid, px + s * (0.0185 + proud), f + 1.1, 0.7, 0.07, s * HALF, WHITE, 0.);
                    }
                }
                if let Some(slide) = labels.slide {
                    leaf.face(slide[usize::from(!left)], d + o * 0.2, px + s * (0.018 + proud), f + 0.93, 0.11, 0.11, s * HALF, WHITE, 0.);
                }
                // Lines 5 and 6, the first doors of Line 7 and the Byeollae extension repeat it at the
                // foot of the glass (#18798, #18526).
                if panes.is_some_and(|p| p.foot) || byeollae {
                    leaf.face(caution, mid, px + s * (0.018 + proud), f + 0.31, 0.62, 0.155, s * HALF, WHITE, 0.);
                }
            } else if refit {
                leaf.box_(Mat::PAINT, mid, px, f + 1.036, 0.033, 0.085, span - 0.106, 0x9c4543);
            } else if split {
                // A black strip with the door number over the rail, a yellow warning at the foot.
                divide(leaf, mid, px, span - 0.09);
                leaf.box_(Mat::RUBBER, mid, px, f + 1.16, 0.034, 0.1, span - 0.106, 0x24272b);
                leaf.box_(Mat::PAINT, mid, px, f + 0.27, 0.036, 0.13, span - 0.13, 0xe9b51f);
            } else if kk && !WEB_LOOK {
                super::stations::ku_yongin::leaf(leaf, [mid, px, s, f, span], i, positions.len(), o, s == st.side);
            } else if uline && !WEB_LOOK {
                super::stations::ku_survey::leaf(leaf, mid, px, f, span);
            } else if nine {
                for k in [-1., 0., 1.] {
                    leaf.box_(Mat::PAINT, mid + k * 0.085, px, f + 0.92, 0.034, 0.058, 0.058, 0xdfe2e3);
                }
                if let Some(caution) = labels.caution {
                    leaf.face(caution, mid, px + s * 0.018, f + 1.38, 0.62, 0.155, s * HALF, WHITE, 0.);
                }
            } else {
                // The leaves carry no band from Hyochang Park to Gajwa or at Yadang (205, 5245, 30743).
                if !whole {
                    leaf.box_(
                        Mat::PAINT,
                        mid,
                        px,
                        f + if sillim { 1.33 } else { 1.036 },
                        0.033,
                        if kk || sillim { 0.09 } else if red { 0.085 } else { 0.058 },
                        span - 0.106,
                        if kh && !bundang {
                            0xc03526
                        } else if kk {
                            0x4d5253
                        } else if airport {
                            0xb5463e
                        } else if bundang && !kh {
                            // A pale strip with the door number (#30119, #25260).
                            0xc4c6c5
                        } else if bundang {
                            0xb13a3c
                        } else if red {
                            0x9c4543
                        } else if uline {
                            0xa93a34
                        } else if !WEB_LOOK && c.line.code == "Kn" {
                            // Only the fixed panes are barred in red (5467, 5636, 6909, 6940).
                            0x2f3236
                        } else {
                            maker.and_then(|m| m.bar).unwrap_or(0xbfe1c8)
                        },
                    );
                }
                // The name of the operator in blue on each leaf, without a ground
                // (#4829, #4827, #2200, #274, #785, #20628, #2059).
                if let Some(word) = labels.glass_word {
                    leaf.face(word, d + o * 0.36, px + s * (0.019 + proud), f + if red { 1.2 } else { 0.86 }, 0.36, 0.1, s * HALF, WHITE, 0.);
                }
                // Dark band with the gap warning at the foot, on the airport railway
                // (#39347, #36893, #36555, #40372, #6411).
                if let Some(caution) = labels.caution.filter(|_| c.line.code == "Ke") {
                    leaf.box_(Mat::PAINT, mid, px, f + 0.27, 0.034, 0.15, span - 0.106, 0x3a3f42);
                    leaf.face(caution, mid, px + s * (0.019 + proud), f + 0.27, 0.56, 0.14, s * HALF, WHITE, 0.);
                }
                // Yellow gap warning along the foot of each EverLine leaf.
                if kk {
                    leaf.box_(Mat::PAINT, mid, px, f + 0.35, 0.034, 0.15, span - 0.24, 0xe9c51f);
                }
                // EverLine prints the door number on the grey band itself.
                if kk {
                    leaf.box_(Mat::PAINT, d + o * 0.24, px, f + 1.036, 0.037, 0.034, 0.1, 0xdfe3e2);
                } else if sillim {
                    super::stations::kx_sillim::leaf_name(leaf, st, [mid, px, f], s);
                } else {
                    leaf.box_(Mat::PAINT, d + o * 0.128, px, f + 1.36, 0.04, 0.143, 0.098, 0xf0f0f0);
                    leaf.box_(Mat::PAINT, d + o * 0.128, px, f + 1.344, 0.042, 0.051, 0.076, 0x2760a1);
                }
            }
            b.box_(Mat::BASE, d + o * (width * 0.5 + 0.023), x, f + 1.137, 0.235, 2.274, 0.111, jamb);
            // No coloured ticks beside the pads on the Gyeongui, Gyeongchun and Ui lines,
            // nor on the Ansan Line from Sanbon to Oido (#6583, #24865, #18773, #295, #18774).
            // Choji has the sheets of `queue_marks` in their place (1255, 956).
            let sheets = !WEB_LOOK && &*c.line.code == "Ki" && id == "S26";
            let ansan = station_key(&c.line.code, id).0 == "K4" && ("444"..="456").contains(&station_key(&c.line.code, id).1);
            let plain = bundang || ansan || sheets || orange_pads(&c.line.code, id) || uline && !WEB_LOOK || sillim || ["Kc", "Kf", "Kl"].iter().any(|line| c.line.code.starts_with(line));
            if panes.is_none() && look.is_none() && !metro && !older && !later && !dangsan && !shin && !gtx && !gold && !nine && !airport && !line1 && !plain {
                floor_print::strip(b, Mat::PAINT, d + o * (width * 0.5 + 0.19), edge + s * 1.28, f + floor_print::SHEET, 0.61, 0.066, 0., trim);
            }
            b.box_(Mat::BASE, d + o * width * 0.5, x, top + 0.33, 0.25, 0.657, 0.014, 0x777f82);
        }
        if let Some(step) = mats.filter(|step| i % step == 0) {
            let length = (width + 1.46).min(2. * (d - a)).min(2. * (z - d));
            if length > 0. {
                b.box_(Mat::BASE, d, edge + s * 0.819, f + 0.006, 1.022, 0.012, length, if step == 1 { 0x91393a } else { 0x45484b });
            }
        }
        if campus {
            campus_doorway(b, d, edge, s, f, width);
        }
        b.box_(Mat::RUBBER, d, x, top + 0.662, 0.241, 0.067, 0.44, 0x313638);
        for j in js::through(-1., 1., 1.) {
            b.box_(
                Mat::LIGHT,
                d + j * 0.141,
                x,
                top + 0.675,
                0.248,
                0.029,
                0.126,
                if j == 0. { 0xd48b39 } else { 0x539778 },
            );
        }
        // Name strips belong on the passenger side of the door head. Keep
        // the rail side clear for the maintenance covers and pilot lights.
        if let Some(map) = labels.head_map.filter(|_| uline && i % 4 == 1) {
            b.face(map, d, x + s * (0.132 + proud), top + 0.35, 3.4, 0.5, s * HALF, WHITE, 0.);
        }
        // Lines 7 and 8 name every door (7245, 4205, 555, 4204, 837, 301).
        let each = !WEB_LOOK && matches!(&*c.line.code, "K7" | "K8");
        if let (Some(header), true) = (header, !transfer && (header_trim.is_some() || raised || each || i % 2 == 0 || kk && !WEB_LOOK || sillim)) {
            if sillim {
                // The red lamp under the display (5466, 5636, 6959).
                b.box_(Mat::LIGHT, d, x + s * 0.136, top + 0.1, 0.02, 0.035, 0.3, 0xb3202a);
            }
            b.face(header, d, x + s * (proud + if flush.is_some() { 0.134 } else { 0.132 }), top + 0.33, if sillim { 3.33 } else { 2.22 }, 0.37, s * HALF, WHITE, 0.);
        }
        // A pair of screens set into the head of the later phases, one door in
        // four: photos 33257, 31168, 33792 and 33773. The spacing is estimated.
        let screen = if other { labels.nine_far_screen } else { labels.nine_screen };
        if let Some(screen) = screen.filter(|_| nine && i % 4 == 1) {
            b.face(screen, d, x + s * 0.134, top + 0.335, 1.5, 0.375, s * HALF, WHITE, 0.);
        }
        if nine {
            b.box_(Mat::LIGHT, d, x + s * 0.129, top + 0.115, 0.014, 0.024, 0.34, 0xf2f3f0);
        }
    }
    fixed(cursor, z);
    if kk && !WEB_LOOK {
        super::stations::ku_yongin::row(b, st, positions, edge, x, s, f, width, top, [a, z]);
    }
    if uline && !WEB_LOOK {
        super::stations::ku_survey::tubes(b, a, z, x, s, f);
    }
    if dangsan {
        dangsan_doors(b, st, labels, positions, edge, s, f, width);
    }
}
// type Bench=(d:number,x:number,s:number)=>void
// See docs/seoul-station-survey.md. Only the outside edge of a plain
// side platform is eligible. Distances and spacing are estimates.
#[derive(serde::Deserialize)]
struct Glazing(f64, f64, f64, String, String);
static SIDE_WINDOWS: std::sync::LazyLock<HashMap<String, Glazing>> = std::sync::LazyLock::new(|| {
    serde_json::from_str(include_str!("../data/station-glazing.json")).unwrap()
});

fn u_line_wall(route: &str, id: &str) -> bool {
    route.starts_with("Kj") && ("U110"..="U125").contains(&id)
}

struct Pier {
    wide: f64,
    deep: f64,
    color: u32,
    trim: Option<u32>,
    brace: Option<u32>,
}
/// Columns clad in bronze panels stand out from the wall at Guri, with raking
/// struts across the windows (24465, 33210, 46949). Yangjeong has plain brown
/// ones (33521, 23135). Widths are estimates.
fn wall_pier(id: &str) -> Option<Pier> {
    Some(match id {
        "K123" => Pier { wide: 0.95, deep: 0.5, color: 0xa08c7a, trim: Some(0xd6cdbf), brace: Some(0xbdb08f) },
        "K125" => Pier { wide: 0.3, deep: 0.42, color: 0x7d706d, trim: None, brace: None },
        // Obin: pale panelled ones between tall windows (33546, 34978).
        "K134" => Pier { wide: 0.62, deep: 0.36, color: 0xcfd2d1, trim: Some(0x9a9e9d), brace: None },
        // Jungnang: square cream ones in the window line (33960).
        "K119" => Pier { wide: 0.44, deep: 0.24, color: 0xd3ccba, trim: None, brace: None },
        // Sinnae: square ones clad in pale panels carry the outer ends of the beams (7053, 26755).
        "P122" if !WEB_LOOK => Pier { wide: 0.5, deep: 0.4, color: 0xc6c8c5, trim: None, brace: None },
        _ => return None,
    })
}
/// Grey granite below the windows at Sinnae (7053, 26755) and Byeollae (6011, 31043).
fn sill_stone(route: &str, id: &str) -> Option<u32> {
    match id {
        _ if !route.starts_with("Kf") => None,
        "P122" => Some(0xb3afa8),
        "P124" => Some(0xaaa7a1),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn window_wall(b: &Batch, st: &Platform, x: f64, s: f64, a: f64, z: f64, f: f64, roof: f64, tile: Option<u32>, name: Option<SignKey>) -> bool {
    if st.layout.as_deref() != Some("side") || st.side != -1. {
        return false;
    }
    let route = &b.course.line.code;
    let key = format!("{}/{}", route.get(..2).unwrap_or(route), st.stop.code);
    let listed = || {
        let Glazing(low, high, pitch, paint, style) = SIDE_WINDOWS.get(&key)?;
        Some((*low, *high, *pitch, u32::from_str_radix(&paint[1..], 16).unwrap(), style.as_str()))
    };
    let row = if let Some(siding) = st.siding.as_deref() {
        // On this section the two through roads run between the local tracks.
        // Jungnang carries its roof on both walls. Elsewhere use the observed
        // Seoul-bound wall only.
        if siding != "through" {
            return false;
        }
        match (&**route, &*st.stop.code) {
            (line, "K119") if line == "Kc" || line.starts_with("Kf") => Some((1.22, 3.72, 1.7, 0xc5c6c0, "slide")),
            // Both walls carry windows.
            ("Kc", "K123" | "K125") => listed(),
            _ if s != b.course.dir => None,
            ("K1S" | "K1D", "P151") => Some((1.82, 2.9, 1.37, 0x706766, "aqua")),
            ("K1S", "P159") => Some((1.11, 2.62, 1.27, 0xd3d4ce, "slider")),
            _ => None,
        }
    } else if u_line_wall(route, &st.stop.code) {
        if panelled(&st.stop.code) {
            panel_wall(b, st, x, s, [a, z], f, roof);
            return true;
        }
        Some((0.69, 2.84, 1.49, 0x949da2, "uline"))
    } else {
        listed()
    };
    let Some((low, high, pitch, frame, style)) = row else { return false };
    let panel = tile.unwrap_or(0xd4d7d5);
    let (sill, head, q) = (f + low, f + high, x - s * 0.064);
    let slat = |height: f64, depth: f64, proud: f64, color: u32| {
        let q = q - s * proud;
        b.sweep(Mat::PAINT, a, z, &[P(q, height - depth / 2.), P(q, height + depth / 2.), P(x + s * 0.024, height + depth / 2.)], color, 1., 3.2);
    };
    let rail = |height: f64, depth: f64| slat(height, depth, 0., frame);
    // Set the skin proud of the slab. Coplanar faces flicker from outside.
    let o = x + s * 0.045;
    // Gulbongsan: white panels under the yellow window band.
    let stone = sill_stone(route, &st.stop.code);
    let apron = if route.starts_with("Kf") && st.stop.code == "P135" {
        0xdfe1e2
    } else if style == "uline" {
        0x5d6771
    } else {
        stone.unwrap_or(panel)
    };
    let dado = [P(o, -1.42), P(o, sill), P(q, sill), P(q, f)];
    let uline = style == "uline" && !WEB_LOOK;
    if uline {
        // Dark within (34633, 33251), pale as the storey below outside (25065, 44740, 46009, 43852).
        b.sweep(Mat::BASE, a, z, &dado[..3], 0xd3d7db, 1., 3.2);
        b.sweep(Mat::BASE, a, z, &dado[2..], apron, 1., 3.2);
        // At City Hall and the Northern Office panels close the end by the way out (25063, 24780).
        if matches!(&*st.stop.code, "U114" | "U120") {
            let long = (z - a) * 0.2;
            let d = if super::stations::uline_ways::way_out(&b.course, st) > 0. { z - long / 2. } else { a + long / 2. };
            b.box_(Mat::BASE, d, x, (sill + head) / 2., 0.08, head - sill, long, 0xd3d7db);
        }
    } else if style == "square" || stone.is_some() {
        let tile = Wall::Square.pitch();
        let uv_origin = js::round(st.d / tile) * tile;
        b.sweep_with(Wall::Square.material(), a, z, &dado, apron, tile, 3.2, Sweep { uv_origin, ..Sweep::default() });
    } else {
        b.sweep(Mat::BASE, a, z, &dado, apron, 1., 3.2);
    }
    // Ssangyong (#33430, #537): green translucent panes, open above.
    let screen = route.starts_with("K1") && st.stop.code == "P171";
    let pane = if screen {
        0x63b59c
    } else if style == "aqua" {
        0x7ac4cc
    } else {
        0xb8d0dc
    };
    b.sweep(Mat::GLASS, a, z, &[P(x, sill), P(x, head)], pane, 1., 3.2);
    if screen {
        b.sweep(Mat::BASE, a, z, &[P(x + s * 0.03, head), P(x + s * 0.03, sill)], 0x7fbfa8, 1., 3.2);
    }
    if style != "truss" && !screen {
        b.sweep(Mat::BASE, a, z, &[P(x, head), P(x, roof), P(q, roof), P(q, head)], if style == "uline" { 0x8b8078 } else { panel }, 1., 3.2);
    }
    for y in [sill, head] {
        rail(y, 0.078);
    }
    if style == "slider" {
        for y in [f + 1.28, f + 1.86] {
            rail(y, 0.063);
        }
    } else if style == "slide" {
        // Jungnang (2881, 33960): sliding panes over two courses of cream
        // panels, tall fixed panes above them. Read against the 2.5 m name board.
        rail(f + 2.1, 0.075);
        slat(f + 0.64, 0.016, 0.004, 0x55554f);
    } else if style != "strip" && style != "truss" && style != "louver" {
        rail((sill + head) / 2., 0.042);
    }
    if style == "tile" {
        rail(f + low / 2., 0.017);
    }
    if style == "uline" {
        rail(f + 1.17, 0.068);
        // Each side has one V, which `uline::storey` stands on the frame below (25065, 46009).
        for i in 0..if uline { 0 } else { 5 } {
            let d = a + (z - a) * (i as f64 + 0.5) / 5.;
            let v = x + s * 0.14;
            for k in [-1., 1.] {
                b.rod(Mat::PAINT, b.coord(d, v, sill - 0.04), b.coord(d + k * 2.03, v, roof - 0.13), 0.128, 0x267c9e, 0.);
            }
        }
    }
    let battened = route.starts_with("Kf") && st.stop.code == "P139";
    if battened {
        battens(b, x, s, [a, z], [f, sill, head, roof]);
    }
    if style == "louver" {
        for y in js::upto(head + 0.11, roof - 0.04, 0.127) {
            slat(y, 0.044, 0.012, frame);
        }
    }
    // Taupe slats over the glass, photographs 44713 and 43862. They stand far
    // enough off the backing for the shadow lines to hold at a distance.
    if style == "uline" {
        for y in js::upto(head + 0.14, roof - 0.06, 0.17) {
            slat(y, 0.085, 0.05, 0x9a8f86);
        }
    }
    let n = js::ceil((z - a) / pitch);
    let step = (z - a) / n;
    let clad = if route == "Kc" || matches!(&*st.stop.code, "K119" | "P122") { wall_pier(&st.stop.code) } else { None };
    for i in js::through(0., n, 1.) {
        let d = a + i * step;
        let post = i % 4. == 0.;
        let name = name.filter(|_| i % 8. == 4.);
        if style == "slide" && i < n {
            b.box_(Mat::PAINT, d + step / 2., x - s * 0.05, f + 1.66, 0.07, 0.88, 0.045, frame);
            b.box_(Mat::PAINT, d, q - s * 0.004, f + 0.61, 0.012, 1.18, 0.016, 0x55554f);
        }
        if let (Some(pier), true) = (&clad, post) {
            let &Pier { wide, deep, color, trim, brace } = pier;
            let v = x - s * deep / 2.;
            b.box_(Mat::BASE, d, v, (f + roof) / 2., deep, roof - f, wide, color);
            b.box_(Mat::BASE, d, v, f + 0.06, deep + 0.02, 0.12, wide + 0.02, 0x3a3633);
            if let Some(trim) = trim {
                for y in [0.95, 2.15, 3.35] {
                    b.box_(Mat::STEEL, d, v, f + y, deep + 0.008, 0.018, wide + 0.008, trim);
                }
            }
            if let Some(name) = name {
                name_strip(b, name, d, x - s * deep, f + 1.95, 0.03, -s, false, false);
            }
            if let Some(brace) = brace.filter(|_| i < n) {
                for (m, k) in [(d + wide / 2., d + 2. * step), (js::min(z, d + 4. * step) - wide / 2., d + 2. * step)] {
                    b.rod(Mat::PAINT, b.coord(m, x - s * 0.2, f + 0.35), b.coord(k, x - s * 0.2, roof - 0.1), 0.09, brace, 0.);
                }
            }
            continue;
        }
        let bottom = if post || style == "strip" || style == "tile" { f } else { sill };
        let top = if post || battened || style == "strip" || style == "truss" { roof } else { head };
        b.box_(Mat::PAINT, d, x - s * 0.033, (top + bottom) / 2., if post { 0.146 } else { 0.094 }, top - bottom, if post { 0.106 } else { 0.054 }, frame);
        // Every other post has the blue name strip (#33476, #33960, #33521).
        if let Some(name) = name.filter(|_| clad.is_none()) {
            name_strip(b, name, d, x - s * 0.033, f + 1.95, 0.08, -s, false, false);
        }
        if i == n {
            continue;
        }
        if style == "slider" {
            b.box_(Mat::STEEL, d + step * 0.5, x - s * 0.046, f + 1.57, 0.083, 0.58, 0.055, 0x656f74);
        }
        if style == "truss" || style == "brace" {
            let brace = style == "brace";
            let y = if brace { f + 0.08 } else { head };
            let v = x - s * (if brace { 0.17 } else { 0.074 });
            let odd = i % 2. != 0.;
            b.rod(Mat::PAINT, b.coord(d, v, if odd { roof } else { y }), b.coord(d + step, v, if odd { y } else { roof }),
                  if brace { 0.105 } else { 0.04 }, frame, if brace { 0. } else { 0.073 });
        }
    }
    true
}

/// At Dongjak the flat blue-edged sheets cover the full width of the
/// stainless pier casing (#1240, #2512). The seat bays and roof bays
/// have different pitches. A nominal wall sheet that overlaps a pier
/// must sit on its front. Keep the rest of the sheets on the wall.
fn dongjak_sheet([a, z]: [f64; 2], mid: f64, width: f64, roof: Option<&super::stations::line_sheds::Shed>) -> [f64; 3] {
    // Along the platform, projection of the casing, width of the casing.
    let wall = [mid, 0.165, 1.02];
    let Some(shed) = roof else { return wall };
    let Some((pier, _)) = shed.pier else { return wall };
    let pitch = (z - a) / js::ceil((z - a) / shed.bay);
    let i = js::round((mid - a) / pitch);
    let d = a + i * pitch;
    if i % shed.pier_every != 0. || js::abs(mid - d) > (wall[2] + pier) / 2. {
        return wall;
    }
    // One centimetre of cladding in front of the structural steel.
    [d, shed.pier_deep + 0.01, width + 0.02]
}

#[cfg(test)]
#[test]
fn dongjak_upright_sheets_clear_the_wall_piers_from_both_directions() {
    let db = crate::seoul::network::Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    for c in db.trunk("K4") {
        let st = c.stations.iter().find(|st| st.stop.code == "431").unwrap();
        let board = super::stations::line_plaques::line_plaque(&c.line, st).unwrap();
        let shed = line_shed(&c, st).unwrap();
        let (pier, _) = shed.pier.unwrap();
        let (a, z) = (platform_end(&c, st, -1.), platform_end(&c, st, 1.));
        let pitch = (z - a) / js::ceil((z - a) / shed.bay);
        let at = a + js::round((st.d - a) / pitch) * pitch;
        // Either edge of a sheet or the middle can meet the same pier.
        for mid in [at - board.width / 2., at, at + board.width / 2.] {
            let [d, front, span] = dongjak_sheet([a, z], mid, board.width, Some(shed));
            assert!((d - at).abs() < 1e-6);
            assert!(span >= pier && (span - board.width - 0.02).abs() < 1e-6);
            assert!(front > shed.pier_deep && front + 0.01 - 0.015 > shed.pier_deep);
        }
        let middle = at + pitch / 2.;
        assert_eq!(dongjak_sheet([a, z], middle, board.width, Some(shed)), [middle, 0.165, 1.02]);
        assert_eq!(dongjak_sheet([a, z], at, board.width, None), [at, 0.165, 1.02]);
    }
}

pub fn open_station(b: &Batch, st: &Platform, aprons: &[Apron], labels: &Signs, f: f64, gap: f64, bench: Bench) {
    fittings::open_b::furnish(b, st, aprons, gap, f);
    if st.stop.name == "금정" && st.layout.as_deref() == Some("twin") && aprons.len() == 2 {
        geumjeong_station(b, st, aprons, labels, f, gap, bench);
        return;
    }
    if b.course.line.code == "K2" && st.stop.code == "237" && aprons.len() == 2 {
        dangsan_station(b, st, aprons, labels, f, gap);
        super::stations::line2_river_walk::river_walk(b, st, f);
        catenary(b, st, aprons[0].left, aprons[1].right, false, true, None);
        return;
    }
    if elevated(&b.course, st).is_some() && aprons.len() == 2 {
        let wells: Vec<f64> = aprons.iter().map(|p| stair_axis(p.left, p.right, p.fence)).collect();
        plan_under_hall(&b.course, st, aprons, f, platform_access(&b.course, st), Some(&wells));
        line_two_elevated(b, st, aprons, labels, f, gap);
        super::stations::line2_exits::viaduct_exits(b, st, aprons[0].left - 0.2, aprons[1].right + 0.2);
        catenary(b, st, aprons[0].left, aprons[1].right, false, true, None);
        return;
    }
    if b.course.line.code == "K7" && st.stop.code == "728" {
        jayang_station(b, st, labels, f, gap);
        return;
    }
    if everline(&b.course, st) {
        everline_station(b, st, aprons, labels, f, gap);
        return;
    }
    if st.stop.name == "옥수" {
        oksu_station(b, st, aprons, labels, f, gap, bench);
        return;
    }
    if b.course.line.code == "K1" && st.stop.code == "142" {
        guil_station(b, st, labels, f);
        return;
    }
    if b.course.line.code.starts_with("K1") && st.stop.code == "141" {
        build_guro(b, st, aprons, labels, f, bench);
        return;
    }
    if b.course.line.code.starts_with("K1") && st.stop.code == "140" {
        sindorim_station(b, st, aprons, labels, f, gap, bench);
        return;
    }
    if b.course.line.code.starts_with("K1") && st.stop.code == "139" {
        yeongdeungpo_station(b, st, aprons, labels, f, gap, bench);
        return;
    }
    if gyeongin_form(&b.course, st).is_some() {
        gyeongin_station(b, st, aprons, labels, f);
        neighbours(b, st, f);
        return;
    }
    let c = &*b.course;
    let gyeonggang = c.line.code == "Kh";
    let a = platform_end(&b.course, st, -1.);
    let z = platform_end(&b.course, st, 1.);
    if let Some(kind) = incheon2(c, st) {
        incheon2_station(b, st, kind, aprons, labels, f, gap, a, z);
        return;
    }
    if let Some(kind) = incheon1(c, st) {
        incheon1_station(b, st, kind, aprons, labels, f, gap, a, z);
        catenary(b, st, aprons[0].left, aprons[1].right, false, kind == Incheon1::Shed, None);
        return;
    }
    if let Some(kind) = seohae(c, st) {
        seohae_station(b, st, kind, aprons, labels, f, a, z);
        catenary(b, st, aprons[0].left, aprons[aprons.len() - 1].right, false, false, None);
        return;
    }
    // Both D19 platform starts are near the mapped station because the
    // existing arrival and departure centres lie on opposite sides of it.
    let gwanggyo = c.line.code == "Kg" && st.stop.code == "D19";
    let hall = if gwanggyo {
        a + 7.45
    } else {
        platform_access(c, st) + 5.
    };
    let access = if gwanggyo { hall + 5. } else { gyeongwon_access(c, st).unwrap_or_else(|| platform_access(c, st)) };
    let university = konkuk(&b.course, st);
    let island = sangbong(&c.line.code, &st.stop.code);
    if !island && !university && (access == st.d || c.line.code == "Kh" || stairs_back(st)) && plan_uline_hall(c, st, aprons, f).is_none() {
        plan_under_hall(c, st, aprons, f, access, None);
    }
    super::stations::maglev_hall::plan(c, st, aprons, f, access);
    // Konkuk University has stairs near both ends; the hall follows the last.
    if university {
        plan_under_hall(c, st, aprons, f, konkuk_access(st)[1], None);
    }
    if island && aprons.len() == 1 {
        let [well, _] = sangbong_wells(c, st);
        plan_island_hall(c, st, &aprons[0], [well.opening.d, well.dir], f);
    }
    let ground = ground_gate(c, st);
    let terminal = terminal_gate(c, st);
    let walk_out = terminal.is_some();
    let entrances = if walk_out {
        vec![]
    } else if university {
        konkuk_access(st).to_vec()
    } else if island {
        sangbong_wells(c, st).map(|w| w.opening.d).to_vec()
    } else {
        vec![access]
    };
    // The shop and the drink machines take the middle of the Sangbong island.
    let taken = |d: f64| entrances.iter().any(|at| js::abs(d - at) < 11.) || island && js::abs(d - st.d) < 11.;
    let gyeongwon = gyeongwon_station(&b.course, st);
    let seobinggo = gyeongwon && st.stop.code == "K112";
    // Wangsimni brings its own ceiling and clad piers, Sinchon its hall. The
    // shed at Eungbong spans the platforms from the outer walls.
    let sinchon = sinchon_hall(&c.line.code, &st.stop.code);
    let coffers = sinchon || gyeongwon && !seobinggo;
    if b.course.line.code == "K7" && st.stop.code == "709" {
        // Since October 2026 the platform lies towards the depot.
        if st.side * b.course.dir < 0. {
            super::stations::jangam_now::jangam_now(b, st, &aprons[0], labels, f);
        } else {
            jangam_station(b, st, &aprons[0], labels, f);
        }
        return;
    }
    if b.course.line.code == "K6" && st.stop.code == "648" {
        sinnae_station(b, st, &aprons[0], labels, f, c.surface_level(st.d) - c.frame(st.d).y);
        return;
    }
    if b.course.line.code == "K7" && st.stop.code == "710" {
        let lo = js::min_of(aprons.iter().map(|p| p.left));
        let hi = js::max_of(aprons.iter().map(|p| p.right));
        dobongsan_station(b, st, aprons, labels, f, &|x| stairs(b, st, x, f, labels, false, 4.9, access));
        catenary(b, st, lo, hi, false, true, None);
        return;
    }
    if st.stop.code == "P144-1" {
        gwangmyeong_station(b, st, aprons, labels, f, gap, bench);
        return;
    }
    if b.course.line.code == "Ke" && ["A10", "A11"].contains(&&*st.stop.code) {
        airport_station(b, st, aprons, labels, a, z, f, gap, bench);
        return;
    }
    let shed = Shed { b, st, aprons, labels, a, z, f, gap, anchor: None, seat: None };
    if arex_surface(c, st) {
        arex_station(&shed, |x, roof| stairs(b, st, x, f, labels, false, roof, access));
        return;
    }
    if c.line.code == "Km" {
        yangchon_station(&shed);
        return;
    }
    if maglev_stop(c, st) {
        maglev_station(&shed, |x| stairs(b, st, x, f, labels, false, 4.9, access));
        return;
    }
    if b.course.line.code == "K8" && st.stop.code == "821" {
        namwirye_station(b, st, aprons, labels, f, gap);
        return;
    }
    if st.stop.code == "901" && b.course.line.code == "K9" {
        gaehwa(b, st, gap, f, labels, bench);
        catenary(b, st, -2.53, gap + 2.53, false, false, None);
        return;
    }
    let hub = st.stop.name == "용산";
    let grid = hub && c.line.code.starts_with("Kc");
    let hanyang = st.stop.name == "한대앞";
    let noryangjin = st.stop.name == "노량진" && c.track.han.is_some();
    let seongsu = b.course.line.code.starts_with("K2") && st.stop.name == "성수";
    if c.line.code == "K2" && st.stop.code == "209" && aprons.len() == 2 {
        let lo = aprons[0].left;
        let hi = aprons[1].right;
        b.sweep(Mat::CEMENT, a, z, &[P(lo, -1.36), P(lo, -0.42), P(hi, -0.42), P(hi, -1.36)], 0x767771, 2.2, 3.2);
        hanyang_seoul(b, st, lo, hi, f);
        hanyang_hall(b, st, lo, hi);
        campus_platforms(b, st, aprons, labels, f, access);
        for apron in aprons {
            stairs(b, st, (apron.left + apron.right) / 2., f, labels, false, f + 3.02, access);
        }
        catenary(b, st, lo, hi, false, true, None);
        return;
    }
    let galmae = c.line.code.starts_with("Kf") && st.stop.code == "P123";
    let cheonmasan = c.line.code.starts_with("Kf") && st.stop.code == "P129";
    let uline = u_line_wall(&c.line.code, &st.stop.code);
    let cover = line_shed(c, st);
    let wings = butterfly(c, st);
    let vault = vaulted(c, st);
    let bow = arched(c, st);
    let web = latticed(c, st);
    let sindap = c.line.code == "K2S" && st.stop.code == "211-2";
    let yongdap = c.line.code == "K2S" && st.stop.code == "211-1";
    let twin = aprons.len() == 2 && (st.siding.as_deref() == Some("outer") && st.side > 0.
        || (matches!(c.line.code.get(..2), Some("Kc" | "Kf")) || c.line.code == "Kd" || gyeonggang && st.stop.code == "K418") && st.siding.as_deref() == Some("inner")
        || middle_pair(&c.line.code, st));
    let bosan = c.line.code.starts_with("K1") && st.stop.code == "102";
    let hannam = hannam_station(&c.line.code, &st.stop.code);
    let own = station_roof(&c.line.code, &st.stop.code);
    let light = u_line_hall(&c.line.code, &st.stop.code);
    let level = light && !below_concourse(st);
    let arch = cover.is_some() || own.is_some() || sinchon || light || hannam || gwanggyo || university || bosan || galmae || seongsu || (gyeongwon && !seobinggo);
    let suin = ["월곶", "소래포구", "인천논현", "호구포", "남동인더스파크", "원인재"].contains(&&*st.stop.name);
    let gyeongui = c.line.code.starts_with("Kc") || c.line.code.starts_with("Ki");
    let green = b.course.line.code.starts_with("K2");
    let survey = station_survey(&c.line.code, &st.stop.code);
    let extra = b.grid_gap(st.d);
    let fascia = survey.fascia.unwrap_or(if !WEB_LOOK && yongdap {
        // Both roofs of Yongdap have blue edges (26597, 26778).
        0x4a6f9e
    } else if !WEB_LOOK && sindap {
        // Grey-blue steel around the blue sheets of Sindap (138).
        0x62808e
    } else if seobinggo {
        0x277566
    } else if noryangjin {
        0x4284b4
    } else if green {
        0x337867
    } else if suin {
        0xa8adb1
    } else if gyeonggang {
        0xc7cdce
    } else if gyeongui {
        0xadb5b9
    } else if let Some(edge) = super::stations::chuncheon_west::roof_edge(&c.line.code, &st.stop.code) {
        edge
    } else if labels.korail {
        0x2e5986
    } else {
        0x546780
    });
    let gap_outer = gap_at(&b.course, st.d);
    let outside = js::min(0., siding_at(&b.course, st.d));
    // Up to the island that the line beside this one draws.
    let clear = if b.part || !partners(c, &st.stop.name).is_empty() { st.edge } else { 2.36 };
    let lo = js::min_of(aprons.iter().map(|p| p.left).chain([outside - clear]));
    let hi = js::max_of(aprons.iter().map(|p| p.right).chain([gap_outer - outside + clear]));
    let dome = suin_roof(c, st, lo, hi);
    let gull = gull_roof(c, st);
    let cut = sindun(c, st);
    let local = suin_hall(c, st);
    let darwol = local && st.stop.code == "K259";
    let below = deck_hall(c, st);
    let gull_ribs = daeyami(c, st);
    let roof = if hub {
        4.73
    } else if suin {
        5.42
    } else if gyeonggang {
        5.07
    } else if gyeongui {
        4.85
    } else {
        4.62
    };
    let reach = (hi - lo) / 2.;
    let above = |x: f64| cover.map_or(0., |shed| shed_height(shed, reach, js::abs(x - (lo + hi) / 2.)));
    let wall_top = |x: f64| match own.as_ref().and_then(|own| own.wall) {
        Some(wall) => wall,
        None if light => U_LINE_EAVE,
        None if cover.is_some() => above(x),
        None => roof,
    };
    if middle_pair(&c.line.code, st) {
        idle_fill(b, st);
    }
    let lobby = cheongnyangni(&c.line.code, &st.stop.code);
    if lobby {
        if let Some([lo, hi]) = hall_span(c, st, lo, hi) {
            cheongnyangni_hall(b, st, lo, hi, labels.exterior);
        }
        // The Jungang Line draws them, in the scene of the Gyeongchun Line too.
        if c.line.code.starts_with("Kc") {
            mainline_island(b, st);
        }
        let centres: Vec<f64> = aprons.iter().map(|p| (p.left + p.right) / 2.).collect();
        cheongnyangni_floor(b, st, &centres, f);
    }
    refuge_wall(b, st);
    let mut waiting = vec![];
    let mut rows = vec![];
    // The way into the garden of Sindap is drawn after the seats, clear of what stands there.
    let mut garden = None;
    for &Apron { left, right, fence } in aprons {
        let w = right - left;
        let center = (left + right) / 2.;
        let side = if left > 0. { 1. } else { -1. };
        let active = if labels.both() { served(c, st, left, right) } else { boarded(b, st, left, right) };
        // The platform of the trains back has boards too, although none of its own trains is here.
        let timed = active || has_boards(b, st, labels, left, right);
        let near = left <= st.edge + 0.05 && right >= -st.edge - 0.05;
        // The edge without trains, railed or not.
        let shut = if fence != 0. { fence } else { shut_way(c, st, left, right) };
        let dir = if twin || st.layout.as_deref() == Some("side") && st.side == -1. && matches!(st.siding.as_deref(), None | Some("through")) {
            if near { c.dir } else { -c.dir }
        } else {
            0.
        };
        let details = platform_details(&c.line.code, &st.stop.code, dir);
        let common = survey;
        let mut survey = Survey {
            round: details.round.or(survey.round),
            post_color: details.post_color.or(survey.post_color),
            base: details.base.or(survey.base),
            band: details.band.or(survey.band),
            beam: details.beam.or(survey.beam),
            ceiling: details.ceiling.or(survey.ceiling),
            tile: details.tile.or(survey.tile),
            ..survey
        };
        if noryangjin {
            // Green beams under grey sheets over platform 1 (#472, #3332),
            // blue sheets on cream beams over the others (#32375, #33822).
            let first = left == aprons[0].left;
            survey.ceiling = Some(if first { 0x8c8288 } else { 0x2f5480 });
            survey.beam = if first { Some(0x2f9468) } else { common.beam };
        }
        let plinth = details.base_height.unwrap_or(0.254);
        for end in [a, z] {
            b.box_(Mat::CEMENT, end, center, (f - 0.51) / 2., w, f + 0.51, 0.16, 0x777875);
            b.box_(Mat::GRANITE, end, center, f - 0.085, w, 0.161, 0.18, 0xc9ccc8);
            if noryangjin && end == st.d - b.course.dir * st.half {
                continue;
            }
            if let Some(gate) = terminal.filter(|gate| js::abs(end - gate.d) < 1.) {
                terminal_room(b, end, gate.out, left, right, f, labels.exit);
                continue;
            }
            fittings::end_steps(b, &st.stop.code, end, js::sign(end - (a + z) / 2.), [left, right], f);
            if fittings::end_gate(b, &st.stop.code, end, js::sign(end - (a + z) / 2.), [left, right], f) {
                continue;
            }
            if fittings::ends_metro::close(b, &st.stop.code, end, js::sign(end - (a + z) / 2.), [left, right], fence, f) {
                continue;
            }
            if fittings::ends_light::walled(b, &st.stop.code, end, js::sign(end - (a + z) / 2.), [left, right], f) {
                continue;
            }
            for j in js::upto(0., 4., 1.) {
                b.box_(Mat::STEEL, end, center, f + 0.19 + j * 0.31, w, 0.04, 0.04, 0x899197);
            }
            let n = js::ceil(w / 1.2);
            for j in js::through(0., n, 1.) {
                b.box_(
                    Mat::STEEL,
                    end,
                    left + 0.043 + j * (w - 0.086) / n,
                    f + 0.56,
                    0.05,
                    1.13,
                    0.06,
                    0x888d90,
                );
            }
        }
        if university && dir == 1. {
            let at = st.d + c.dir * 25.;
            b.box_(Mat::STEEL, at, center, f + 1.07, 0.74, 2.14, 0.42, 0xb2b0aa);
            b.box_(Mat::RUBBER, at, center, f + 0.048, 0.77, 0.096, 0.45, 0x222129);
            b.box_(Mat::RUBBER, at, center, f + 1.43, 0.68, 1.31, 0.442, 0x171920);
        }
        if let Some(tile) = details.tile.filter(|_| fence != 0. && c.line.code == "K1S" && st.stop.code == "P158") {
            let x = if fence < 0. { left } else { right };
            let q = x - fence * 0.122;
            b.sweep(Mat::BASE, a, z, &[P(x, -1.3), P(x, roof), P(q, roof), P(q, f)], tile, 1., 3.2);
            for h in [f + 0.18, f + 1.67] {
                b.sweep(Mat::STEEL, a, z, &[P(q - fence * 0.017, h), P(q - fence * 0.017, h + 0.046)], 0x8c8e87, 1., 3.2);
            }
            for d in js::upto(a, z, 2.12) {
                b.box_(Mat::STEEL, d, q, (f + roof) / 2., 0.021, roof - f, 0.013, 0xb4b1a6);
            }
        } else if sindap && dir == 1. {
            let x = if fence < 0. { left } else { right };
            garden = Some((x, fence, f, ground));
            if let Some(house) = &ground {
                ground_house(b, st, x, fence, f, labels.exterior);
                // Rails between the house and the planted beds.
                for [u, v] in [[st.d - 11., house.d - house.half], [house.d + house.half, st.d + 11.]] {
                    if v - u <= 0.5 {
                        continue;
                    }
                    for h in [0.52, 1.12] {
                        let rail = [P(x, f + h), P(x, f + h + 0.045), P(x - fence * 0.06, f + h + 0.045)];
                        b.sweep(Mat::STEEL, u, v, &rail, 0x9aa3a4, 1., 3.2);
                    }
                    for d in js::through(u, v, 1.5) {
                        b.box_(Mat::STEEL, d, x, f + 0.58, 0.07, 1.16, 0.06, 0x9aa3a4);
                    }
                }
            }
        } else if fence != 0. && university {
            konkuk_side(b, a, z, gap, if fence < 0. { left } else { right }, fence, f,
                survey.tile.unwrap_or(0xc7d8c9), survey.ceiling.unwrap_or(0x454649), survey.beam.unwrap_or(0xb5b3a5));
        } else if fence != 0. && c.line.code == "KcS" && st.stop.code == "P313" {
            // Seoul Station, Gyeongui platform: brown boards between dark posts.
            let x = if fence < 0. { left } else { right };
            let q = x - fence * 0.1;
            b.sweep(Mat::CEMENT, a, z, &[P3(x, -1.3, 0.5), P(x, f + 0.08), P(q, f + 0.08), P(q, f)], 0x9b9c98, 2., 3.2);
            b.sweep(Mat::BASE, a, z, &[P(x, f + 0.08), P(x, f + 2.32), P(q, f + 2.32), P(q, f + 0.08)], 0x6d5444, 2., 3.2);
            for y in js::upto(f + 0.27, f + 2.3, 0.19) {
                b.sweep(Mat::BASE, a, z, &[P(q - fence * 0.006, y), P(q - fence * 0.006, y + 0.022)], 0x3a2c24, 1., 3.2);
            }
            for d in js::through(a, z, 2.45) {
                b.box_(Mat::PAINT, d, q - fence * 0.02, f + 1.2, 0.07, 2.4, 0.09, 0x4a3a31);
            }
        } else if fence != 0. && sangbong_jungang(&c.line.code, &st.stop.code) {
            sangbong_fence(b, a, z, if fence < 0. { left } else { right }, fence, f);
        } else if fence != 0.
            && c.line.code.starts_with("Kc")
            && rear_fence(b, &st.stop.code, if fence < 0. { left } else { right }, fence, a, z, f)
        {
            // Drawn from photographs of this station.
        } else if fence != 0. && (galmae || cheonmasan) {
            // docs/photo-audit/northeast.md, Galmae and Cheonmasan.
            let x = if fence < 0. { left } else { right };
            if galmae {
                let sill = f + 1.16;
                let dado = [P(x, -1.3), P(x, sill), P(x - fence * 0.14, sill), P(x - fence * 0.14, f)];
                let pitch = Wall::Square.pitch();
                let laid = Sweep { uv_origin: js::round(st.d / pitch) * pitch, ..Sweep::default() };
                b.sweep_with(Wall::Square.material(), a, z, &dado, 0xb9b4ae, pitch, 3.2, laid);
                let side = [P(x, sill), P(x - fence * 0.08, 3.73), P(x - fence * 0.36, 4.88), P(x - fence * 0.83, 5.95)];
                b.sweep(Mat::GLASS, a, z, &side, survey.tile.unwrap_or(0x3977b2), 1., 3.2);
                for i in 1..side.len() {
                    let [u, y, _] = side[i - 1];
                    let [v, h, _] = side[i];
                    b.sweep(
                        Mat::STEEL, a, z,
                        &[P(u - fence * 0.044, y - 0.045), P(u - fence * 0.044, y + 0.045), P(u + fence * 0.026, y + 0.045)],
                        0x687573, 1., 3.2,
                    );
                    for d in js::upto(a, z, 3.12) {
                        b.rod(Mat::IRON, b.coord(d, u, y), b.coord(d, v, h), 0.089, 0x63726f, 0.183);
                    }
                }
            } else {
                cheonmasan_wall(b, a, z, x, fence, f, roof, survey.tile.unwrap_or(0xe6e5dd), &window_bays(a, z, st.d, access));
            }
        } else if let x = if fence < 0. { left } else { right }
            && fence != 0. && !gwanggyo && !bosan && dome.is_none() && !cut && !darwol
            && cover.is_none_or(|shed| shed.wall.is_none())
            && !window_wall(b, st, x, fence, a, z, f, wall_top(x), survey.tile, labels.upright)
        {
            // Ichon and Eungbong have upright bars between two rails. So do Daeyami,
            // Banwol and Gojan, above a lower kerb (18516, 30012 and 28004), and
            // Sangcheon (510) and Baegyang-ri (20483).
            let low = c.line.code == "K4" && matches!(&*st.stop.code, "446" | "447" | "451");
            let bars = low || c.line.code == "Kc" && matches!(&*st.stop.code, "K111" | "K115") || matches!(&*st.stop.code, "P133" | "P136");
            let (kerb, foot) = if low { (0.14, 0.24) } else { (0.32, 0.42) };
            let wall = [P3(x, -1.3, 0.5), P(x, f + kerb), P(x - fence * 0.16, f + kerb), P(x - fence * 0.16, f)];
            b.sweep(Mat::CEMENT, a, z, &wall, 0x9b9c98, 2., 3.2);
            let rails: &[f64] = if bars { &[foot, 1.27] } else { &[0.52, 0.89, 1.27] };
            // Stainless at Eungbong (932, 19673).
            let bright = c.line.code == "Kc" && st.stop.code == "K115";
            let (metal, bar, post) = if bright { (0xd6dadb, 0xe2e6e7, 0xd0d5d7) } else { (0x858d93, 0xaeb4b8, 0x8d9499) };
            for h in rails {
                b.sweep(
                    Mat::STEEL,
                    a,
                    z,
                    &[P(x, f + h), P(x, f + h + 0.042), P(x - fence * 0.062, f + h + 0.042)],
                    metal,
                    1.,
                    3.2,
                );
            }
            for d in js::upto(a, z, 1.8) {
                b.box_(Mat::STEEL, d, x, f + 0.8, 0.091, 1.12, 0.063, post);
            }
            if bars {
                for d in js::upto(a + 0.15, z, 0.15) {
                    let p = |o: f64, y: f64| b.coord(d + o, x, y);
                    let (from, to) = (f + foot + 0.02, f + 1.29);
                    b.quad(Mat::STEEL, p(-0.012, from), p(0.012, from), p(0.012, to), p(-0.012, to), bar, 1.);
                }
            }
        }
        let exposed = !arch
            && !cheonmasan
            && dome.is_none()
            && gull.is_none()
            && !suin
            && !hub
            && (yongdap || railway_open(&b.course.line.code))
            && !survey.mesh.unwrap_or_default()
            && !survey.louver.unwrap_or_default()
            && !COVERED_STOPS.contains(&&*st.stop.name);
        let high = if gyeonggang { vault_length(&st.stop.name) } else { 0. };
        let span = w
            + (if gyeonggang || gyeongui {
                1.23
            } else if noryangjin && fence == b.course.dir {
                0.
            } else {
                0.68
            });
        if dome.is_some() {
            // The shared hall is built once after the platforms.
        } else if let Some(gull) = &gull {
            if cut {
                let (runs, [from, to]) = sindun_roof(c, st, a, z);
                for [u, v] in runs {
                    gull_canopy(b, st, gull, u, v, left, right, f, access, plinth, Some(Open { a: from, z: to, side: fence }), None, labels.pole);
                }
            } else {
                gull_canopy(b, st, gull, a, z, left, right, f, access, plinth, None, local.then_some([access - 6., access + 6.]), labels.pole);
            }
        } else if suin {
            curved_canopy(b, a, z, left - 0.86, right + 0.86, roof, 0.64, survey.beam.unwrap_or(0x7d8384), Glazed::None, None);
            if fence != 0. {
                let x = if fence < 0. { left } else { right };
                b.sweep(Mat::GLASS, a, z, &[P(x, f + 0.33), P(x, roof)], 0xa9dacf, 1., 3.2);
                for d in js::through(a, z, 3.24) {
                    b.box_(Mat::BASE, d, x, (roof + f) / 2., 0.14, roof - f, 0.114, 0xa7aeb1);
                }
            }
        } else if wings {
            butterfly_roof(b, a, z, center, span, survey.ceiling.unwrap_or(0x416459), survey.beam.unwrap_or(0x978873));
        } else if gull_ribs {
            let (sheet, steel) = (survey.ceiling.unwrap_or(0xaba095), survey.beam.unwrap_or(0x838386));
            daeyami_roof(b, a, z, center, span / 2., roof, sheet, steel, fascia);
        } else if darwol && !WEB_LOOK {
            let edges = [center - span / 2., center + span / 2.];
            let (sheet, steel) = (survey.ceiling.unwrap_or(0x7a746f), survey.beam.unwrap_or(0xbdb7b1));
            darwol_roof(b, a, z, darwol_row(left, right, fence), edges, roof, sheet, steel, fascia);
        } else if vault {
            vault_roof(b, a, z, center, span, roof, survey.beam.unwrap_or(0x579681), fascia);
        } else if bow || web {
            // Under the building over the tracks its slab is the roof.
            // So is that of the passage at Hanyang University at Ansan, or its stairs would run into the sheets.
            let runs = if hanyang && !WEB_LOOK {
                vec![[a, st.d - PASSAGE], [st.d + PASSAGE, z]]
            } else {
                deck_reach(c, st).map_or(vec![[a, z]], |[from, to]| vec![[a, platform_access(c, st) + from], [platform_access(c, st) + to, z]])
            };
            for [u, v] in runs {
                if bow {
                    arch_roof(b, u, v, center, span, roof, survey.ceiling.unwrap_or(0x35496b), survey.beam.unwrap_or(0x898884), fascia);
                } else {
                    let (sheet, steel) = (survey.ceiling.unwrap_or(0x5f6a68), survey.beam.unwrap_or(0x999084));
                    // Under both of its numbers (952, 24738).
                    let trussed = if WEB_LOOK { &*st.stop.code == "449" } else { hanyang };
                    // The truss of Hanyang University at Ansan covers the middle.
                    // Plain girders carry both ends.
                    let end = if trussed { (z - a) * GIRDER_ENDS } else { 0. };
                    for [p, q] in [[a, a + end], [z - end, z]] {
                        let (p, q) = (js::max(p, u), js::min(q, v));
                        if q - p > 0.5 {
                            girder_roof(b, p, q, center, span, roof, sheet, steel, fascia);
                        }
                    }
                    let (p, q) = (js::max(a + end, u), js::min(z - end, v));
                    if q - p > 0.5 {
                        lattice_roof(b, p, q, center, span, roof, sheet, steel, fascia, trussed);
                    }
                }
            }
        } else if !arch {
            let mut prof = [
                P(center - span / 2., roof + 0.22),
                P(center, roof + 0.48),
                P(center + span / 2., roof + 0.22),
                P3(center + span / 2., roof, 0.66),
                P3(center, roof, 0.92),
                P3(center - span / 2., roof, 0.66),
            ];
            // The surveyed ceiling is the underside. The weather skin keeps its own colour.
            if exposed {
                prof[4] = P3(center, roof + 0.2, 0.8);
            }
            let (cover, soffit) = (&prof[..4], &prof[3..]);
            let panel = |start: f64, end: f64| {
                if sindap {
                    let n = ((end - start) / 5.9).ceil();
                    let pitch = (end - start) / n;
                    for j in js::upto(0., n, 1.) {
                        let d = start + j * pitch;
                        let u = d + pitch / 2.;
                        for (from, to) in [(d, u - 0.62), (u + 0.62, d + pitch)] {
                            // Blue from above, dark from below (138, 4712).
                            b.sweep(open_concrete::roof(b), from, to, cover, if WEB_LOOK { 0x5d6061 } else { 0x2a6797 }, 1., 3.2);
                            b.sweep(Mat::BASE, from, to, soffit, survey.ceiling.unwrap_or(0x5d6061), 1., 3.2);
                        }
                        b.sweep(finish(&b.kit, Tile::Sheeting), u - 0.62, u + 0.62, &prof, 0x4fd0ea, Tile::Sheeting.repeat(), 3.2);
                    }
                    for offset in [-1.29, -0.87, 0.87, 1.29] {
                        let x = center + offset;
                        b.sweep(Mat::STEEL, start, end, &[P(x - 0.034, roof), P(x - 0.034, roof - 0.075),
                            P(x + 0.034, roof - 0.075), P(x + 0.034, roof)], 0x9c9c92, 1., 3.2);
                    }
                } else {
                    let skin = if hub { 0x626568 } else { 0x858c8c };
                    // Buildings stand over these.
                    let key = if hub || lobby { Mat::BASE } else { open_concrete::roof(b) };
                    b.sweep(key, start, end, cover, skin, 1., 3.2);
                    if hub && c.line.code.starts_with("K1") {
                        // Light from the tubes and the pale floor (#19178).
                        let glow = Sweep { lum: Some(&|_, _, _| 2.3), ..Default::default() };
                        b.sweep_with(Mat::BASE, start, end, soffit, survey.ceiling.unwrap_or(skin), 1., 3.2, glow);
                        // Wide dark joints between the panels. Pitch read off #19178.
                        let lower: Vec<ProfilePoint> = soffit.iter().map(|&[x, y, k]| [x, y - 0.012, k]).collect();
                        let glow = || Sweep { lum: Some(&|_, _, _| 1.7), ..Default::default() };
                        let joint = |a: f64, z: f64, points: &[ProfilePoint]| b.sweep_with(Mat::BASE, a, z, points, 0x5c5f64, 1., 3.2, glow());
                        for d in (0..).map(|i| st.d + (js::ceil((start - st.d) / 1.9) + i as f64) * 1.9).take_while(|&d| d < end - 0.1) {
                            if d > start + 0.1 {
                                joint(d - 0.1, d + 0.1, &lower);
                            }
                        }
                        for k in [-0.75, -0.45, -0.15, 0.15, 0.45, 0.75] {
                            let (u, y) = (center + k * (span / 2.), roof - 0.012);
                            joint(start, end, &[P(u - 0.1, y), P(u + 0.1, y)]);
                        }
                    } else if lobby {
                        // Pale panels in the light of the tubes (3957, 42009).
                        let glow = Sweep { lum: Some(&|_, _, _| 2.6), ..Default::default() };
                        b.sweep_with(Mat::BASE, start, end, soffit, survey.ceiling.unwrap_or(skin), 1., 3.2, glow);
                        let y = roof - 0.008;
                        for k in [-0.5, 0., 0.5] {
                            let x = center + k * span / 2.;
                            b.sweep(Mat::BASE, start, end, &[P(x + 0.012, y), P(x - 0.012, y)], 0x6c6a66, 1., 3.2);
                        }
                        for d in js::upto(start + 1.8, end - 0.2, 1.8) {
                            b.sweep(Mat::BASE, d - 0.012, d + 0.012, &[P(center + span / 2., y), P(center - span / 2., y)], 0x6c6a66, 1., 3.2);
                        }
                    } else if cheonmasan {
                        let (left, right) = (center - span / 2., center + span / 2.);
                        cheonmasan_ceiling(b, start, end, left, right, roof, survey.ceiling.unwrap_or(0xd9dcde), st.d);
                    } else if exposed {
                        // Folded deck on purlins. Its ribs run down the slope.
                        // The pale platform and ballast light it from below.
                        let glow = Sweep { lum: Some(&|_, _, _| 2.6), ..Default::default() };
                        b.sweep_with(platform_finish::ROOF_DECK, start, end, soffit, survey.ceiling.unwrap_or(skin), 0.8, 3.2, glow);
                        for s in [-1., 1.] {
                            for k in [0.2, 0.52, 0.84] {
                                let x = center + s * k * span / 2.;
                                let y = roof + 0.2 * (1. - k);
                                let purlin = [P(x - 0.035, y), P(x - 0.035, y - 0.09), P(x + 0.035, y - 0.09), P(x + 0.035, y)];
                                b.sweep(Mat::STEEL, start, end, &purlin, survey.beam.unwrap_or(0x8b9294), 1., 3.2);
                            }
                        }
                    } else {
                        b.sweep(Mat::BASE, start, end, soffit, survey.ceiling.unwrap_or(skin), 1., 3.2);
                    }
                }
                if grid {
                    // Pale panels between flat grey strips.
                    let strips = js::round(span / 1.75);
                    let u = span / strips;
                    let n = js::round((end - start) / 1.9);
                    let l = (end - start) / n;
                    let across = |y: f64, lum: f64| [P3(center + span / 2., y, lum), P3(center - span / 2., y, lum)];
                    b.sweep(Mat::BASE, start, end, &across(roof - 0.008, 4.), 0xaeaca6, 1., 3.2);
                    for j in js::range(1., strips) {
                        let x = center - span / 2. + j * u;
                        b.sweep(Mat::BASE, start, end, &[P3(x + 0.15, roof - 0.012, 3.4), P3(x - 0.15, roof - 0.012, 3.4)], 0x5c5e5e, 1., 3.2);
                    }
                    for j in js::range(0., n) {
                        let d = start + (j + 0.5) * l;
                        b.sweep(Mat::BASE, d - 0.15, d + 0.15, &across(roof - 0.016, 3.4), 0x5c5e5e, 1., 3.2);
                    }
                }
                // Keep both axes of the ceiling grid clear of the stairwell cutout.
                let louver = survey.louver.unwrap_or_default();
                let mesh = survey.mesh.unwrap_or_default();
                if mesh || louver {
                    let color = survey.beam.unwrap_or(0xadb5b9);
                    let count = js::ceil(w / if louver { 0.22 } else { 0.61 });
                    let pitch = w / count;
                    for j in js::upto(0., count, 1.) {
                        let x = left + (j + 0.5) * pitch;
                        b.sweep(
                            Mat::IRON, start, end,
                            &[P(x - 0.024, roof), P(x - 0.024, roof - 0.094), P(x + 0.024, roof - 0.094), P(x + 0.024, roof)],
                            color, 1., 3.2,
                        );
                    }
                    if mesh {
                        for d in js::upto(start + pitch / 2., end, pitch) {
                            b.box_(Mat::IRON, d, center, roof - 0.052, w, 0.103, 0.04, color);
                        }
                    }
                }
            };
            // Samdong and Gyeonggi Gwangju open into one high vault in the middle.
            if high != 0. {
                panel(a, st.d - high);
                panel(st.d + high, z);
            } else if below_concourse(st) || noryangjin {
                panel(a, z);
            } else {
                panel(a, access - 6.);
                panel(access + 6., z);
                for dir in [-1., 1.] {
                    let l = center + dir * 1.17;
                    let r = center + dir * span / 2.;
                    b.sweep(
                        Mat::BASE,
                        access - 6.,
                        access + 6.,
                        &[P(l, roof), P(l, roof + 0.21), P(r, roof + 0.21), P(r, roof)],
                        0x858c8c,
                        1.,
                        3.2,
                    );
                    b.sweep(Mat::BASE, access - 6., access + 6., &[P(r, roof), P(l, roof)], survey.ceiling.unwrap_or(0x858c8c), 1., 3.2);
                }
            }
            for d in [a, z] {
                b.box_(Mat::IRON, d, center, roof + 0.126, span, 0.32, 0.12, fascia);
                b.box_(Mat::STEEL, d, center, roof - 0.039, span, 0.041, 0.14, 0x919698);
            }
            for s in [-1., 1.] {
                let x = center + s * span / 2.;
                for (u, v) in if high != 0. {
                    vec![(a, st.d - high), (st.d + high, z)]
                } else {
                    vec![(a, z)]
                } {
                    b.sweep(
                        Mat::IRON,
                        u,
                        v,
                        &[P3(x, roof - 0.064, 0.52), P(x, roof + 0.244), P(x - s * 0.07, roof + 0.244)],
                        if hub && survey.fascia.is_none() { 0x51565d } else { fascia },
                        1.,
                        3.2,
                    );
                    for off in [0.1, 0.19, 0.31] {
                        b.sweep(
                            Mat::STEEL,
                            u,
                            v,
                            &[P(x + s * 0.022, roof + off - 0.083), P(x + s * 0.022, roof + off - 0.064)],
                            0xbcc0c1,
                            1.,
                            3.2,
                        );
                    }
                }
            }
        }
        let h = if let Some(dome) = &dome {
            dome.over(center, w / 2. - 1.08) - 0.34
        } else if let Some(gull) = &gull {
            gull.at(center + w * 0.36, center, w / 2.) - 0.16
        } else if sinchon {
            SINCHON_CEILING
        } else if bosan {
            6.23
        } else if hannam {
            5.4
        } else if let Some(own) = &own {
            own.h
        } else if light {
            5.9
        } else if let Some(shed) = cover {
            shed.hang
        } else if wings {
            VALLEY - 0.3
        } else if arch {
            5.52
        } else if gull_ribs {
            // The lamps hang under the ribs.
            roof + 0.2
        } else {
            roof
        };
        let tube = if unlit_by_day(&b.course.line.code) { platform_finish::CANOPY_LAMP } else { Mat::LAMP };
        // Cheongnyangni: pairs of short tubes across the ceiling as well
        // (#4223). Their pitch is an estimate.
        // The platform of the Suin-Bundang Line has them across the way, closer together (7442).
        if !WEB_LOOK && b.course.line.code == "Kd" && st.stop.code == "K209" {
            for d in js::upto(a + 3.6, z - 2., 3.6).filter(|d| js::abs(d - access) >= 8.) {
                for o in [-1.2, 1.2] {
                    b.box_(tube, d, center + o, h - 0.05, 1.2, 0.06, 0.16, 0xdce8f9);
                }
            }
        }
        if lobby {
            for d in js::upto(a + 3.6, z - 2., 7.2) {
                if js::abs(d - access) < 8. {
                    continue;
                }
                for o in [-0.68, 0.68] {
                    b.box_(tube, d, center + o, h - 0.05, 0.16, 0.06, 1.2, 0xdce8f9);
                }
            }
        }
        // One row of tubes without a trunking at Cheonmasan.
        let row = [js::or(fence, 1.)];
        for &s in if cheonmasan { &row[..] } else { &[-1., 1.] } {
            // Single floodlights on the columns, see below.
            if bosan || light || sinchon || survey.lights == Some(Lights::Flood) || super::stations::kcw_seoul::pendants(&c.line.code, &st.stop.code) {
                continue;
            }
            let x = center + s * (w / 2. - 1.08);
            if !cheonmasan {
                let trunking = [P(x - 0.11, h - 0.27), P(x - 0.11, h - 0.18), P(x + 0.11, h - 0.18), P(x + 0.11, h - 0.27)];
                b.sweep(Mat::STEEL, a, z, &trunking, 0x83878b, 1., 3.2);
            }
            if survey.lights == Some(Lights::Line) {
                b.sweep(
                    tube, a, z,
                    &[P(x - 0.072, h - 0.267), P(x - 0.072, h - 0.314), P(x + 0.072, h - 0.314), P(x + 0.072, h - 0.267)],
                    0xdce8f9, 1., 3.2,
                );
            } else if survey.lights == Some(Lights::Dash) {
                // Single tubes with a gap of their own length (26726, 4780, 4746).
                for d in js::upto(a + 1.2, z - 1., 2.3) {
                    b.box_(tube, d, x, h - 0.29, 0.144, 0.047, 1.24, 0xdce8f9);
                }
            } else {
                for d in js::upto(a + 1.5, z - 1., 2.95) {
                    match survey.lights {
                        Some(Lights::Disc) => b.pole(tube, d, x, h - 0.29, 0.19, 0.047, 0xdce8f9),
                        Some(Lights::Cross) => b.box_(tube, d, x, h - 0.29, 1.32, 0.047, 0.144, 0xdce8f9),
                        Some(Lights::Panel) => b.box_(tube, d, x, h - 0.29, 0.48, 0.047, 0.48, 0xdce8f9),
                        _ => b.box_(tube, d, x, h - 0.29, 0.144, 0.047, 2.79, 0xdce8f9),
                    }
                    // Under the hall the trunking hangs from the slab.
                    if cut && sindun_hall(c, st, d) {
                        b.box_(Mat::STEEL, d, x, (h + 6.25) / 2., 0.03, 6.61 - h, 0.03, 0x83878b);
                    } else if (bow || web) && under_deck_hall(c, st, d) {
                        b.box_(Mat::STEEL, d, x, (h - 0.18 + 6.46) / 2., 0.03, 6.64 - h, 0.03, 0x83878b);
                    }
                }
            }
            if arch || dome.is_some() || gull.is_some() || wings || vault || bow || web || cheonmasan || darwol && !WEB_LOOK || gull_ribs {
                continue;
            }
            let gutter = center + s * (span / 2. - 0.09);
            b.sweep(
                Mat::STEEL,
                a,
                z,
                &[
                    P(gutter - 0.095, h - 0.02),
                    P(gutter - 0.08, h - 0.106),
                    P(gutter + 0.075, h - 0.106),
                    P(gutter + 0.096, h - 0.02),
                ],
                0x747c80,
                1.,
                3.2,
            );
            let tray = x + s * 0.34;
            b.sweep(
                Mat::BASE,
                a,
                z,
                &[
                    P(tray - 0.06, h - 0.21),
                    P(tray - 0.042, h - 0.301),
                    P(tray + 0.042, h - 0.301),
                    P(tray + 0.06, h - 0.21),
                ],
                0x555c61,
                1.,
                3.2,
            );
            for k in [-1., 1.] {
                let u = tray + k * 0.107;
                b.sweep(
                    Mat::PAINT,
                    a,
                    z,
                    &[P(u - 0.025, h - 0.248), P(u, h - 0.281), P(u + 0.024, h - 0.248), P(u, h - 0.217)],
                    if k == 1. { 0x805340 } else { 0x6e7470 },
                    1.,
                    3.2,
                );
            }
        }
        let eaves = fittings::Edges { from: a, to: z, left, right, fence, access, floor: f };
        fittings::cameras(b, &st.stop.code, &eaves, |x| if cover.is_some() { above(x) - 0.2 } else { h });
        let bays = js::ceil((z - a) / 7.3);
        let pitch = (z - a) / bays;
        let mut posts_clear = fittings::Columns::new(b, &st.stop.code, access);
        let count = fittings::along(c, st, [left, right], fence, aprons.len() == 1);
        // The side its seats and machines face, on the ground the same as well.
        let faces = if fence != 0. { side } else { fittings::away(c, st, [left, right], count) };
        let front = fittings::front(&c.line.code, &st.stop.code, faces);
        let mut vended = false;
        let mut shopped = false;
        let mut roomed = false;
        let mut noted = false;
        let key = station_key(&c.line.code, &st.stop.code);
        let stripes = post_stripes(key.0, key.1);
        let uncheon = st.stop.code == "K336" && fence != 0.;
        if uncheon {
            uncheon_board::stand(b, labels, st.side, [a, z], if fence < 0. { left } else { right }, fence, f);
        }
        let sheets = suin_sheets::has_sheets(&c.line.code, &st.stop.code);
        if sheets && fence != 0. && dome.is_some() {
            suin_sheets::in_windows(b, st, labels, [a, z], if fence < 0. { left } else { right }, fence, f);
        }
        for i in js::upto(0., bays, 1.) {
            let d = if count > 0. { a + (i + 0.5) * pitch } else { z - (i + 0.5) * pitch };
            let mid = d + count * pitch / 2.;
            // The vault of Gyeonggi Gwangju stands clear of columns and beams.
            // So does the slab under the concourse of Haengsin.
            let (croft, off) = (undercroft(c, st), js::abs(d - access));
            let clear = high == 36. && js::abs(d - st.d) < high || off > 6.1 && croft > 0. && off < croft + 0.3;
            if !coffers && !lobby && !cheonmasan && !hannam && own.is_none() && !light && !bosan && dome.is_none() && gull.is_none() && cover.is_none() && !wings && !bow && !web && !clear && (noryangjin || below_concourse(st) || js::abs(d - access) > 5.95) && !(gwanggyo && d > hall + 6.81) {
                if gull_ribs {
                    daeyami_ribs(b, d, center, span / 2., roof, survey.beam.unwrap_or(0x838386));
                } else if darwol && !WEB_LOOK {
                    let edges = [center - span / 2., center + span / 2.];
                    darwol_beams(b, d, darwol_row(left, right, fence), edges, h, survey.beam.unwrap_or(0xbdb7b1));
                } else if exposed {
                    for s in [-1., 1.] {
                        // Two H beams rise to the post and carry the purlins.
                        let x = center + s * span / 4.;
                        let tilt = -s * js::atan(0.4 / span);
                        b.box_r(Mat::BASE, d, x, h - 0.12, span / 2., 0.2, 0.05, survey.beam.unwrap_or(0x7d8486), 0., 0., tilt);
                        b.box_r(Mat::STEEL, d, x, h - 0.225, span / 2., 0.03, 0.2, survey.beam.unwrap_or(0x848b8c), 0., 0., tilt);
                    }
                } else {
                    b.box_(Mat::BASE, d, center, h - 0.11, span, 0.206, 0.118, survey.beam.unwrap_or(0x606367));
                    b.box_(Mat::STEEL, d, center, h - 0.199, span, 0.034, 0.216, survey.beam.unwrap_or(0x848b8c));
                }
            }
            // The posts stand against the windows and leave the aisle open.
            let wall_post = if fence < 0. { left + 0.36 } else { right - 0.36 };
            let stair_bay = !noryangjin && taken(d);
            if gwanggyo && !stair_bay {
                let trays = [-1., 1.].map(|s| center + s * (w / 2. - 1.08));
                gwanggyo_rib(b, d, lo, hi, fence, f, &trays, survey.beam.unwrap_or(0xbabbb9));
            }
            if sindap && !stair_bay {
                let x = center - side * 0.54;
                b.pole(Mat::CHROME, d, x, (f + h) / 2., 0.092, h - f, 0xd3d3ce);
                b.pole(Mat::STEEL, d, x, f + 0.072, 0.146, 0.145, 0xa3a59f);
                for t in [-1., 1.] {
                    b.box_(Mat::STEEL, d, x + t * 0.28, h - 0.82, 0.365, 0.18, 0.41, 0xbab9b1);
                    b.box_(Mat::LAMP, d, x + t * 0.28, h - 0.915, 0.321, 0.044, 0.38, 0xffefd9);
                }
            }
            if cheonmasan && !stair_bay && !window_bays(a, z, st.d, access).iter().any(|[u, v]| d > u - 0.3 && d < v + 0.3) {
                cheonmasan_brace(b, d, if fence < 0. { left } else { right }, fence, h);
                b.upright(d, (if fence < 0. { left } else { right }) - fence * 0.3, 0.17, f);
            }
            if galmae && !stair_bay {
                // Lamp posts stand free of the roof (18828, 4570, 33643).
                tube_post(b, d, center, f, f + 3.9, true);
                b.upright(d, center, 0.21, f);
                if let Some(name) = labels.upright {
                    for k in [-1., 1.] {
                        name_strip(b, name, d, center, f + 2.05, 0.2, k, false, false);
                    }
                }
            }
            let pair = own.as_ref().and_then(|own| own.pair);
            let swept = own.as_ref().is_some_and(|own| own.sweep);
            let paired = pair.is_some() || st.stop.code == "100-3" && w >= 5.6 && js::abs(d - access) < 27.;
            let offset = match pair {
                Some(pair) if island || !stair_bay || swept => pair,
                _ if stair_bay => super::stations::arex_belts::beside(c, st),
                _ => js::min(1.96, w / 2. - 1.7),
            };
            if uline {
                let x = (if fence < 0. { left } else { right }) - fence * 0.28;
                b.box_(Mat::IRON, d, x, (f + U_LINE_EAVE) / 2., 0.44, U_LINE_EAVE - f, 0.49, survey.post_color.unwrap_or(0xadbac0));
                b.box_(Mat::STEEL, d, x, f + plinth / 2., 0.45, plinth, 0.51, survey.base.unwrap_or(0x868b91));
                b.box_(Mat::RUBBER, d, x - fence * 0.227, U_LINE_EAVE - 0.97, 0.027, 0.31, 0.086, 0x343336);
                b.face(labels.pole, d, x - fence * 0.232, f + 1.72, 0.34, 1.24, -fence * HALF, WHITE, 0.);
                super::stations::ku_survey::post_edges(b, &st.stop.code, d - access + uline_ways::foot(c, st) * 7.15, d, x - fence * 0.226, -fence, f);
            }
            // White floodlights look down on both sides of each column under the
            // roof at Seobinggo, Hannam, Jungnang, Gangmae, Yadang and Geumchon
            // (32697, 4750, 30435, 30283, 19367, 32941), and on the pipes at
            // Ungilsan (33555).
            if survey.lights == Some(Lights::Flood) && !stair_bay {
                let out = js::min(0.95, w / 2. - 0.7);
                let y = js::min(h - 0.42, f + 3.35);
                let lamp = |foot: f64, at: f64| {
                    b.box_(Mat::STEEL, d, at, y + 0.045, 0.4, 0.05, 0.3, 0xb9bdbf);
                    b.box_(tube, d, at, y, 0.34, 0.045, 0.24, 0xf2f5ff);
                    b.box_(Mat::STEEL, d, (at + foot) / 2., y + 0.085, js::abs(at - foot), 0.035, 0.04, 0x8d9295);
                };
                if own.as_ref().is_some_and(|own| own.wall_posts) {
                    // Without columns they stand out from the posts of the outer wall.
                    let s = js::or(fence, 1.);
                    let foot = (if s < 0. { left } else { right }) - s * 0.1;
                    lamp(foot, foot - s * out);
                } else if own.as_ref().is_some_and(|own| own.sweep) {
                    // Outside both rows of Unjeong, on the columns (20626).
                    for s in [-1., 1.] {
                        let foot = center + s * super::stations::unjeong_roof::ROW;
                        lamp(foot, foot + s * 0.55);
                    }
                } else {
                    for s in [-1., 1.] {
                        lamp(center, center + s * out);
                    }
                }
            }
            // White drums carry the station building over the platforms of Oido (24628) and
            // Singil Oncheon (6694, 985), where they are known only below the building.
            let drums = !stair_bay
                && match key {
                    ("K4", "456") => off < 24. && (c.line.code == "K4" || !WEB_LOOK),
                    ("K4", "454") => !WEB_LOOK && under_deck_hall(c, st, d),
                    _ => false,
                };
            if drums {
                for k in [-1., 1.] {
                    let x = center + k * js::min(1.75, w / 2. - 1.9);
                    let top = if under_deck_hall(c, st, d) { 6.46 } else { h };
                    b.pole(Mat::IRON, d, x, (f + top) / 2., 0.36, top - f, 0xdedfdc);
                    b.pole(Mat::STEEL, d, x, f + 0.11, 0.375, 0.22, 0xa3a6a6);
                }
            }
            let posts = cover.map(|shed| shed.posts);
            // The row of Buramsan goes on beside the stairs, which lie between it and the windows
            // (28493, 30974, 27849).
            let along_stairs = !WEB_LOOK && key == ("K4", "409");
            // Beside the stairs of Gojan a row of straight columns stands near the doors, apart
            // from the bowed legs (28158, 42790, 43005).
            let straight = !WEB_LOOK && stair_bay && key == ("K4", "451");
            let bare = !straight && match posts {
                Some(Posts::None) => true,
                Some(Posts::Towards(way)) => way != dir,
                _ => false,
            };
            // Some roofs bring columns of their own.
            let fitted = own.as_ref().is_some_and(|own| own.wall_posts || (own.lattice || own.tubes || own.twin || own.mast) && !stair_bay);
            let xs: &[f64] = if clear || gwanggyo && !stair_bay || drums || coffers || light || fitted || uline || dome.is_some() || gull.is_some() || bosan || galmae || cheonmasan || bare || lobby && stair_bay {
                // Nothing stands beside the escalators of Cheongnyangni (42002, 42003).
                &[]
            } else if darwol && !WEB_LOOK {
                // One row all along, also beside the escalators (24745, 25053).
                &[darwol_row(left, right, fence)]
            } else if lobby && !WEB_LOOK && matches!((&*c.line.code, &*st.stop.code), ("Kd", "K209") | ("Kf", "K117")) {
                // One row nearer to the trains of the Gyeongchun Line (362, 7441, 7442, 2103).
                &[center + side * w / 4. * if c.line.code == "Kd" { 1. } else { -1. }]
            } else if straight {
                &[center - side * js::max(1.4, w / 2. - 1.25)]
            } else if let (false, Some(row @ (Posts::Edge | Posts::Wall))) = (stair_bay && !along_stairs, posts) {
                &[center + side * (w / 2. - 1.72) * (if row == Posts::Wall { 1. } else { -1. })]
            } else if stair_bay && stairs_back(st) {
                &[center - fence * super::stations::sinnae_ways::COLUMN]
            } else if gwanggyo && fence != 0. && !WEB_LOOK {
                // Only on the side of the windows: nothing stands between the stairs and the doors (30727).
                &[center + fence * offset]
            } else if stair_bay || paired {
                &[center - offset, center + offset]
            } else if yongdap && fence != 0. {
                &[center + fence * (w / 2. - 1.25)]
            } else {
                &[center + side * own.as_ref().map_or(0., |own| own.aside)]
            };
            let samdong = gyeonggang && st.stop.code == "K412";
            let stone_foot = c.line.code == "Kc" && (seobinggo || st.stop.code == "K111");
            // Round under the tubes of Hanyang University at Ansan, square at both ends and
            // under the building (18491, 350, 24738).
            let survey = if !WEB_LOOK && hanyang && web && !stair_bay && js::min(d - a, z - d) >= (z - a) * GIRDER_ENDS {
                Survey { round: Some(true), ..survey }
            } else if !WEB_LOOK && c.line.code == "Kd" && matches!(&*st.stop.code, "K254" | "K256" | "K258") {
                // The same square columns as on Line 4 (26236, 44686; 18774, 24116; 374).
                let (color, band) = match &*st.stop.code {
                    "K254" => (0x5fb9aa, Some(0xc04b41)),
                    "K256" => (0xddd6bd, Some(0xc0453a)),
                    _ => (0x79b9a6, survey.band),
                };
                Survey { round: Some(false), post_color: Some(color), band, ..survey }
            } else {
                survey
            };
            for &x in xs {
                let drum = matches!(posts, Some(Posts::Towards(_)));
                let column = cover.and_then(|shed| shed.column);
                let top = if swept && off < 6. {
                    // Up to the floor of the station over the tracks.
                    6.46
                } else if swept {
                    super::stations::unjeong_roof::head((x - center) * side)
                } else if lobby {
                    if !stair_bay && js::abs(d - st.d) < DECK_REACH - 1. { DECK_UNDER } else { h }
                } else if (cover.is_some() || bow || web) && under_deck_hall(c, st, d) {
                    6.46
                } else if cover.is_some() {
                    above(x) - (if column.is_some() { 0.02 } else { 0.2 })
                } else if web {
                    h + 0.1
                } else {
                    h
                };
                let r = if hub {
                    0.38
                } else if drum {
                    0.44
                } else if let Some(column) = column {
                    column
                } else if seongsu {
                    0.27
                } else if below {
                    0.42
                } else if samdong {
                    0.3
                } else if stone_foot {
                    0.36
                } else if let Some(shaft) = own.as_ref().and_then(|own| own.shaft) {
                    shaft
                } else if own.as_ref().is_some_and(|own| own.polished) {
                    0.3
                } else if lobby {
                    0.5
                } else {
                    0.192
                };
                if !stair_bay {
                    // Things hang on the casing (canopies.rs), not on the shaft inside it.
                    // Ilsan has only a loudspeaker, above the casing.
                    let cased = own.as_ref().is_some_and(|own| own.cladding) && st.stop.code != "K326";
                    let r = if cased {
                        0.37
                    } else if st.stop.code == "P134" {
                        0.27
                    } else if hub && !grid && survey.round == Some(false) {
                        // Half of the square casing of Yongsan.
                        0.46
                    } else {
                        r
                    };
                    posts_clear.add(fittings::Column { d, x, r, floor: f });
                }
                if seongsu {
                    // Polished sleeves to just above the signs, green steel beyond.
                    let sleeve = f + 2.72;
                    b.pole(Mat::BASE, d, x, (f + sleeve) / 2., 0.27, sleeve - f, 0xa9adae);
                    let own = seongsu_roofed(c, st);
                    let low = low_canopy(st, d).filter(|_| own);
                    let top = low.unwrap_or(if own { seongsu_height(c, st, lo, hi, x) - 0.2 } else { 7.64 });
                    b.box_(Mat::IRON, d, x, (sleeve + top) / 2., 0.3, top - sleeve, 0.3, survey.beam.unwrap_or(0x237046));
                    for u in [f + 1.36, sleeve] {
                        b.pole(Mat::STEEL, d, x, u, 0.275, 0.03, 0x7d8384);
                    }
                    for k in [-1., 1.] {
                        if low.is_some() {
                            continue;
                        }
                        let head = if own { seongsu_height(c, st, lo, hi, x + k * 1.48) - 0.2 } else { 7.42 };
                        b.rod(
                            Mat::IRON,
                            b.coord(d, x, 5.36),
                            b.coord(d, x + k * 1.48, head),
                            0.084,
                            survey.beam.unwrap_or(0x326d48),
                            0.154,
                        );
                    }
                } else if grid {
                    b.box_(Mat::BASE, d, x, (h + f) / 2., 0.76, h - f, 0.76, 0xe6e4de);
                    b.box_(Mat::BASE, d, x, f + 0.62, 0.79, 1.24, 0.79, 0x8f8c80);
                    b.box_(Mat::BASE, d, x, h - 0.3, 1.15, 0.36, 0.9, 0xe6e4de);
                } else if hub && survey.round == Some(false) {
                    b.box_(Mat::BASE, d, x, (h + f) / 2., 0.92, h - f, 0.92, survey.post_color.unwrap_or(0xd6d6d0));
                } else if hub {
                    b.pole(Mat::BASE, d, x, (h + f) / 2., r, h - f, survey.post_color.unwrap_or(0xd6d6d0));
                } else if seobinggo {
                    // Satin steel sleeves up to the girders (26736, 33971).
                    b.pole(Mat::STEEL, d, x, (h + f) / 2., r, h - f, survey.post_color.unwrap_or(0xb9bcbe));
                    b.pole(Mat::PAINT, d, x, f + 1.78, r + 0.006, 0.45, survey.band.unwrap_or(0x285b86));
                } else if let (true, Some(shed)) = (drum, cover) {
                    // White drums around the foot of the square Dongjak columns.
                    b.pole(Mat::IRON, d, x, f + 1.03, r, 2.06, survey.post_color.unwrap_or(0xe2ded8));
                    b.box_(Mat::IRON, d, x, (top + f + 2.06) / 2., 0.3, top - f - 2.06, 0.3, shed.steel);
                } else if let Some(round) = survey.round {
                    let color = survey.post_color.unwrap_or(if hanyang { 0x38828a } else { 0x909493 });
                    if round {
                        let polished = own.as_ref().is_some_and(|own| own.polished);
                        // Sprayed granite grains on both halves at Cheongnyangni (#24103, #42003).
                        let skin = if polished { Mat::CHROME } else if lobby && !WEB_LOOK { mat("post-stone") } else { Mat::IRON };
                        b.pole(skin, d, x, (top + f) / 2., r, top - f, color);
                        // Buramsan: joints in pairs between the panels (#2983, #28493).
                        if !WEB_LOOK && &*c.line.code == "K4" && &*st.stop.code == "409" {
                            for k in [0.3, 0.335, 0.64, 0.675, 0.95] {
                                b.hoop(Mat::BASE, d, x, f + (top - f) * k, r + 0.004, 0.022, 0x5d564b);
                            }
                        }
                    } else {
                        b.box_(Mat::IRON, d, x, (top + f) / 2., r * 2., top - f, r * 2., color);
                    }
                } else {
                    b.box_(
                        Mat::IRON,
                        d,
                        x,
                        (top + f) / 2.,
                        0.25,
                        top - f,
                        0.29,
                        survey.post_color.unwrap_or(if hanyang { 0x38828a } else { 0x909493 }),
                    );
                    for o in [-1., 1.] {
                        b.box_(Mat::STEEL, d + o * 0.144, x, (top + f) / 2., 0.37, top - f, 0.037, survey.post_color.unwrap_or(0xaeb5b5));
                    }
                    if !stair_bay && cover.is_none() && !wings && i % 4. == 0. {
                        let drain = d + 0.25;
                        b.pole(Mat::BASE, drain, x, (f + h - 0.42) / 2., 0.071, h - f - 0.42, 0x798487);
                        for t in [0.25, 1.24, 2.24] {
                            b.pole(Mat::STEEL, drain, x, f + t, 0.083, 0.048, 0xb9c1bd);
                        }
                        for s in [-1., 1.] {
                            let e = center + s * (span / 2. - 0.1);
                            b.rod(
                                Mat::BASE,
                                b.coord(drain, x, h - 0.42),
                                b.coord(drain, e, h - 0.066),
                                0.052,
                                0x777d7f,
                                0.,
                            );
                        }
                    }
                }
                if university {
                    // Bright sleeves stand around the lower half of the painted posts.
                    b.pole(Mat::BASE, d, x, f + 1., 0.3, 2., 0xb3b7b7);
                    b.pole(Mat::RUBBER, d, x, f + 0.05, 0.31, 0.1, 0x2b2c2e);
                }
                let square = survey.round == Some(false) && !drum && !university && !seongsu && !hub && !seobinggo;
                let base = survey.base.unwrap_or(0x717a82);
                if stone_foot || st.stop.code == "P122" {
                    // Square stone under each column at Ichon, Seobinggo and Sinnae
                    // (650, 26736, 7053).
                    b.box_(Mat::BASE, d, x, f + plinth / 2., 1., plinth, 1., survey.base.unwrap_or(0xa29c95));
                } else if hub && survey.round == Some(false) {
                    b.box_(Mat::STEEL, d, x, f + plinth / 2., 0.96, plinth, 0.96, base);
                } else if square {
                    b.box_(Mat::STEEL, d, x, f + plinth / 2., 2. * r + 0.062, plinth, 2. * r + 0.062, base);
                } else if !university && !grid {
                    // Stone or paint to chest height at Cheongnyangni (4223) and
                    // Namchuncheon (33468), where metal would mirror the dark roof.
                    let tall = plinth > 1. && matches!(c.line.code.get(..2), Some("Kc" | "Kf"));
                    let (skin, grow) = if lobby && !WEB_LOOK {
                        // One coat over the other, almost flush (#24103).
                        (mat("post-stone"), 0.004)
                    } else {
                        (if tall { Mat::BASE } else { Mat::STEEL }, 0.031)
                    };
                    b.pole(skin, d, x, f + plinth / 2., r + grow, plinth, base);
                }
                if !stripes.is_empty() {
                    for &(at, deep, color) in stripes {
                        b.box_(Mat::PAINT, d, x, f + at, 2. * r + 0.016, deep, 2. * r + 0.016, color);
                    }
                } else if let Some(band) = survey.band.filter(|_| matches!(&*c.line.code, "Kc" | "KcS") && st.stop.code == "K321") {
                    // Neunggok: three narrow yellow rings below the name (24345, 41488).
                    for y in [1.14, 1.32, 1.5] {
                        b.pole(Mat::PAINT, d, x, f + y, r + 0.005, 0.055, band);
                    }
                } else if let Some(band) = survey.band.filter(|_| !seobinggo) {
                    if square || (survey.round.is_none() && !hub && !seongsu && !drum) {
                        b.box_(Mat::PAINT, d, x, f + 1.6, 2. * r + 0.016, 0.36, 2. * r + 0.016, band);
                    } else {
                        b.pole(Mat::PAINT, d, x, f + 1.6, r + 0.008, 0.36, band);
                    }
                }
                // Keep the shade on the platform where a stair pushes the columns outwards.
                let shade = js::min(2.16, 2. * (js::min(x - left, right - x) - 0.04));
                b.face(Mat::SHADOW, d, x, f + 0.036, shade, 2.8, 0., 0xffffff, -HALF);
                if bow && xs.len() == 1 && !under_deck_hall(c, st, d) {
                    arch_arms(b, d, x, span, h, survey.beam.unwrap_or(0x898884));
                }
                if (if WEB_LOOK { &*st.stop.code == "449" } else { hanyang }) && web && xs.len() == 1 && js::min(d - a, z - d) < (z - a) * GIRDER_ENDS {
                    girder_arms(b, d, x, span, h, survey.beam.unwrap_or(0x999084));
                }
                for o in [-1., 1.] {
                    // Between the posts beside a stair, a brace would bar the way up.
                    if stair_bay && (x - center) * o < 0. {
                        continue;
                    }
                    if !hub && !seongsu && !paired && own.is_none() && !below && cover.is_none() && !wings && !bow && !web && !gull_ribs {
                        let color = survey.beam.unwrap_or(0x777d83);
                        if samdong {
                            let reach = if stair_bay { 1.05 } else { js::min(2.3, w / 2. - 0.5) };
                            samdong_arm(b, d, x, h, o, reach, survey.beam.unwrap_or(0x8fa3a0));
                        } else if survey.brace.unwrap_or_default() && !stair_bay {
                            let reach = (w / 2. - 0.56).min(1.94);
                            let mid = x + o * reach * 0.55;
                            let root = b.coord(d, x, h - 0.96);
                            let tip = b.coord(d, x + o * reach, h - 0.17);
                            if sindap && !WEB_LOOK {
                                sindap_brace(b, root, tip, color);
                            } else {
                                b.rod(Mat::IRON, root, tip, 0.084, color, 0.153);
                            }
                            b.rod(Mat::IRON, b.coord(d, mid, h - 0.53), b.coord(d, mid, h - 0.18), 0.046, color, 0.091);
                        } else {
                            b.rod(Mat::STEEL, b.coord(d, x, h - 0.88), b.coord(d, x + o * 1.23, h - 0.18), 0.06, color, 0.118);
                        }
                    }
                    if stair_bay || university || yongdap || sindap {
                        continue;
                    }
                    if let Some(name) = labels.upright {
                        if grid {
                            continue;
                        }
                        // Most strips face the tracks. Those of Munsan, Seobinggo and
                        // Digital Media City look along the platform (#46835, #18817, #28971).
                        let along = matches!(&*st.stop.code, "K335" | "K112" | "K316");
                        let round = survey.round != Some(false);
                        let wide = if own.as_ref().is_some_and(|own| own.cladding) { 0.37 } else { r };
                        let bent = round && wide < 0.24;
                        let reach = if bent || !round { wide } else { wide - 0.018 };
                        // At Singil Oncheon it ends right above the stripes of the post (#6692).
                        let y = if key == ("K4", "454") { 1.72 } else if survey.band.is_some() { 2.45 } else { 2.2 };
                        name_strip(b, name, d, x, f + y, reach, o, along, bent);
                        if o > 0. && c.line.code.starts_with("Kc") && st.stop.code == "K126" {
                            // Orange tape between white edges, just below the strips of
                            // Deokso (33363, 24723).
                            for (y, h, color) in [(1.53, 0.19, 0xc94f2c), (1.645, 0.04, 0xe8e6de), (1.415, 0.04, 0xe8e6de)] {
                                b.pole(Mat::PAINT, d, x, f + y, wide + 0.012, h, color);
                            }
                        }
                        continue;
                    }
                    // The upright sheets of Dongjak hang on the wall, its drums are bare (#18).
                    if drum {
                        continue;
                    }
                    if wings {
                        // How many columns carry them is an estimate.
                        if o > 0. && !stair_bay && i % 2. == 0. {
                            jichuk_boards::hang_capsules(b, labels, d, x, r, extra);
                        }
                        continue;
                    }
                    // 용산의 기둥은 0.92 m의 함으로 싸여 있다.
                    let half = if hub && !grid && survey.round == Some(false) { 0.46 } else { r };
                    let q = b.beside(d, x, o * (half + 0.024));
                    b.box_(Mat::BASE, d, q, f + 1.6, 0.06, 0.586, 0.45, 0x8f9395);
                    b.face(labels.pole, d, b.beside(d, q, o * (0.035 + extra)), f + 1.6, 0.414, 0.55, o * HALF, WHITE, 0.);
                }
            }
            if wings && i < bays - 1. {
                jichuk_boards::strip(b, labels, mid, center, pitch, i % 3. == 1., st.side, extra);
            }
            if stair_bay || i == bays - 1. {
                continue;
            }
            if fence == 0. && gull_room(c, st).is_some() && js::abs(mid - gull_room_at(c, st)) < 6. {
                continue;
            }
            if c.line.code == "Kc" && matches!(&*st.stop.code, "K112" | "K113" | "K115") && js::abs(mid - access) > 13. {
                // Glass waiting room, a grey drink machine and its stock cabinet
                // (#39928, #39947, #39957). Their places along it are estimates.
                // Either gives way to the stairs and takes the next free bay.
                if i >= 5. && !roomed {
                    waiting_room(b, mid, center, f, 0xa8bcc0);
                    fittings::ends::room_bottle(b, &st.stop.code, mid, center, f);
                    roomed = true;
                } else if i >= bays - 7. && !vended {
                    vended = true;
                    let (x, way) = if fence != 0. { (center + fence * (w / 2. - 0.75), -fence) } else { (center, front) };
                    let drinks = if st.stop.code == "K113" { 0xd8d0b4 } else { 0xc3c6c7 };
                    fittings::island_vendors(b, &st.stop.code, mid, x, f, way, &[drinks, 0xb4b8bb], true, count);
                }
            }
            if fence != 0. && i == 3. {
                fittings::wall_basket(b, &st.stop.code, mid + count * 1.7, if fence < 0. { left } else { right }, fence, f);
            }
            if fence != 0. && i == 4. {
                fittings::by_walls::against(b, &st.stop.code, [mid, pitch], if fence < 0. { left } else { right }, fence, f, count);
            }
            // One bay for the shop, the next free one for the machines.
            if !shopped && i % 6. == 5. && js::abs(mid - access) > 13. && w > 5. {
                let x = if fence != 0. { center + fence * (w / 2. - 1.25) } else { center };
                shopped = fittings::shop_at(b, &st.stop.code, mid, x, f);
                if shopped {
                    continue;
                }
            }
            // The waiting rooms of `canopies` take the bays of a booth.
            let roomed_bay = own.as_ref().is_some_and(|own| own.booth.is_some()) && (i == 5. || i == bays - 6.);
            if !vended && !roomed_bay && !super::stations::kf_chuncheon::vends(&c.line.code, &st.stop.code, fence) && i % 6. == 5. && js::abs(mid - access) > 13. {
                // Behind the columns of Soraepogu, between the legs of Gojan.
                let inset = if WEB_LOOK && &*st.stop.code == "K261" { 0.86 } else { 0.75 };
                let (x, way) = if fence != 0. { (center + fence * (w / 2. - inset), -fence) } else { (center, front) };
                let at = cover.map_or(mid, |shed| shed.between_legs([a, z], mid));
                vended = fittings::machine_row_along(b, &st.stop.code, at, x, way, f, count);
                if vended {
                    super::stations::kcw_survey::baskets(b, &st.stop.code, [at, count], x, -way, f);
                }
            }
            // Cheongnyangni: a drink and a coffee machine (40118).
            if lobby && !vended && i >= bays - 7. && js::abs(mid - access) > 13. {
                vended = true;
                fittings::vendors_along(b, mid, center, f, front, &[0xaab0b3, 0x7f8589], false, count);
            }
            if super::stations::kf_chuncheon::bay(b, &st.stop.code, [i, bays], [d, mid, access], [center, w, fence], f, &mut vended) {
                continue;
            }
            if vended && !noted {
                noted = true;
                rows.push(cover.map_or(mid, |shed| shed.between_legs([a, z], mid)));
            }
            if super::stations::kf_survey::bay(b, &st.stop.code, [i, bays], [d, mid, access], [center, w, fence], [f, h], tube) {
                continue;
            }
            super::stations::kcw_seoul::bay(b, &st.stop.code, i, d, [center, f, h], tube);
            // The same place on the ground from either direction.
            let bay = if count * c.dir > 0. { i } else { bays - 2. - i };
            // Single lit drink machines stand between the columns of Yongsan.
            if super::stations::k4_survey::machines(b, key, [bay, bays], [mid, center, f], fence, w) {
                continue;
            }
            if let Some(booth) = cover.and_then(|shed| shed.booth)
                && fence != 0.
                && bay == bays - 5.
            {
                waiting_booth(b, mid, center + fence * (w * 0.5 - 0.12), fence, f, booth);
                continue;
            }
            let (route, code) = key;
            if fence != 0. && bay == 4. && key == ("K4", "431") {
                platform_lift(b, mid, center, f, h - 0.2, c.dir);
                continue;
            }
            if let Some(color) = wall_locker_color(route, code).filter(|_| fence != 0. && bay % 9. == 4.) {
                wall_locker(b, mid - c.dir * 2.75, center + fence * (w * 0.5 - 0.42), fence, f, color);
            }
            if wings && st.stop.code == "319" && i == bays - 4. {
                steel_room(b, mid, center, f);
                continue;
            }
            if grid && (i == 5. || i == bays - 6.) && i % 3. == 2. && js::abs(mid - access) > 13. {
                fittings::vendors_along(b, mid, center, f, front, &[0xe0dcae], false, count);
            }
            if uline && !vended {
                // The lift stands beyond the foot of the stairs, the machine before it.
                let way = uline_ways::foot(c, st);
                let sold = uline_ways::machine(c, st, mid);
                vendors(b, sold + 0.62, (if fence < 0. { left } else { right }) - fence * 0.55, f, -fence, &VENDORS[..1], false);
                vended = true;
                let wall = if fence < 0. { left } else { right };
                // The other stops have theirs in open_b.rs.
                if !WEB_LOOK && !matches!(code, "U114" | "U115" | "U117" | "U119" | "U120" | "U121" | "U122" | "U123") {
                    super::stations::ku_survey::bins(b, sold + c.dir * 1.2, wall - fence * 0.42, f);
                }
                // Seats against the wall beyond each end of the stairs.
                for at in [d + 1.1, a + z - d - 1.1] {
                    bench(at, wall - fence * 0.95, fence);
                }
                if !level {
                    u_line_lift(b, st.d + way * uline_ways::LIFT, well_centre(c, st, left, right), fence, f, way);
                }
                u_line_board(b, st.d + way * uline_ways::BOARD, wall - fence * 3.6, f);
            }
            // U Line stations are named on the columns and door heads only.
            let ribbon = window_strip(route, code).filter(|_| fence != 0.);
            if let (true, Some(ribbon), Some(board)) = (i % 3. == 0., ribbon, &labels.plaque) {
                // A blue strip on slim posts runs past the capsule, before the windows.
                let x = center + fence * (w * 0.5 - 0.3);
                let y = f + 1.72;
                let reach = board.width / 2. + STRIP_REACH;
                b.box_(Mat::STRIP, mid, x, y, 0.05, 0.24, reach * 2., tint(ribbon, 0.647));
                for o in [-reach + 0.3, -board.width * 0.3, board.width * 0.3, reach - 0.3] {
                    b.box_(Mat::STEEL, mid + o, x + fence * 0.06, f + 0.92, 0.06, 1.84, 0.06, 0xa9acac);
                }
                b.face(labels.name_for(fence != st.side), mid, x - fence * 0.036, y, board.width, board.height, -fence * HALF, WHITE, 0.);
            } else if let (true, Some(board)) = (key == ("K4", "431") && fence != 0., &labels.plaque) {
                // Dongjak: a bright steel pier in the wall carries the upright sheet.
                if i % 3. == 0. {
                    let [at, front, span] = dongjak_sheet([a, z], mid, board.width, cover.filter(|_| !WEB_LOOK));
                    let wall = center + fence * w * 0.5;
                    let depth = front - 0.115;
                    let x = wall - fence * front;
                    b.box_(Mat::STEEL, at, x + fence * depth / 2., f + 1.5, depth, 3., span, 0xc9cbcc);
                    b.box_(Mat::PAINT, at, x - fence * 0.01, f + 1.66, 0.03, board.height + 0.02, board.width + 0.02, 0x2c7fbd);
                    b.face(labels.name_for(fence != st.side), at, x - fence * 0.029, f + 1.66, board.width, board.height, -fence * HALF, WHITE, 0.);
                }
            } else if i % 3. == 0. && super::stations::kf_survey::pylon(b, st, mid, center, f, near == (c.dir > 0.)) {
                // So do those of Pyeongnae-Hopyeong.
            } else if i % 3. == 0.
                && gwanggyo
                && fence != 0.
                && between_piers(c, st, mid, 2.5, 0.) > hall + 8.2
                && super::stations::gwanggyo::name_panel(b, between_piers(c, st, mid, 2.5, 0.), if fence < 0. { lo } else { hi }, fence, f)
            {
                // Gwanggyo has its purple panels on the windows.
            } else if i % 3. == 0. && key == ("K3", "316") && fence != 0. {
                jichuk_boards::on_wall(b, labels, mid, center + fence * w * 0.5, fence, f, st.side);
            } else if i % 3. == 0. && !uline && !uncheon && !sheets && !wings {
                let mid = between_piers(c, st, mid, 2.5, 0.);
                // Korail hangs its boards from the canopy. Seoul Station stands them by the fence.
                let old = matches!(c.line.code.get(..2), Some("K4" | "Kc" | "Kf"));
                let hung = labels.plaque.as_ref().filter(|_| old || labels.korail);
                let (wide, high) = hung.map_or((3.38, 0.704), |p| (p.width, p.height));
                let canopy = matches!(c.line.code.as_bytes(), [b'K', b'c' | b'f', ..]) && st.stop.code != "P313";
                // Over the middle of a side platform too, in the row of its columns
                // (4218 Oksu, 25316 Ichon, 4221 Seobinggo, 535 Banghak, 33405 Sangcheon).
                let middle = labels.korail && fence != 0. && !cut && board_in_middle(&c.line.code, &st.stop.code);
                // The Suin section has them on the mullions above the windows (2691 Darwol,
                // 3582 Soraepogu, 3584 Hogupo, 3475 Woninjae), or hung near the outer side
                // (3585 Wolgot, 3583 Incheon Nonhyeon).
                let framed = fence != 0. && c.line.code == "Kd" && matches!(&*st.stop.code, "K259" | "K261" | "K263" | "K265");
                // Nor do Namdong Induspark and Yeonsu stand them on the floor (3580, 572).
                let hanging = c.line.code == "Kd" && matches!(&*st.stop.code, "K260" | "K262" | "K264" | "K266");
                let suspended = middle || hanging || gyeonggang || old && hung.is_some() && st.stop.code != "P313" || labels.korail && (fence == 0. || canopy);
                // Sindundoyechon has them on the stone wall (photographs 675 and 6087).
                let mounted = (cut || framed) && fence != 0.;
                // Both faces on a refuge island point the same way (#3032, #391, #2947, #4107).
                let refuge = labels.refuge_headers.is_some();
                let x = if mounted {
                    center + fence * (w * 0.5 - 0.12)
                } else if middle {
                    if let &[x] = xs { x } else { center }
                } else if suspended && fence != 0. {
                    center + fence * (w * 0.5 - 0.91)
                } else if fence != 0. {
                    center + fence * (w * 0.5 - 0.26)
                } else {
                    center
                };
                let x = if !WEB_LOOK && suspended && !mounted && hung.is_some() {
                    let out = if shut != 0. { shut } else { side };
                    ansan_exit_board_offset(&c.line.code, &st.stop.code, access - mid, w, fence != 0.)
                        .map(|off| center + out * off)
                        .filter(|at| js::abs(*at - well_centre(c, st, left, right)) >= 1.37)
                        .unwrap_or(x)
                } else {
                    x
                };
                let y = if framed {
                    f + 2.7
                } else if mounted {
                    f + 2.1
                } else if suspended {
                    js::min(h - 0.85, f + 2.28 + high / 2.)
                } else {
                    f + 1.64
                };
                let bar = if suspended { h } else { f };
                if let Some(board) = labels.plaque.as_ref().filter(|_| fence != 0. && !middle && hung.is_none()) {
                    let q = x - fence * 0.02;
                    b.box_(Mat::PAINT, mid, q, y, 0.05, 0.2, board.width + 0.04, 0x1d6f46);
                    let name = labels.name_for(fence != st.side);
                    b.face(name, mid, q - fence * 0.035, y, board.width, board.height, -fence * HALF, WHITE, 0.);
                } else {
                    let rim = hung.filter(|_| !old).and_then(|p| p.edge).unwrap_or(0x4a5055);
                    b.box_(Mat::STEEL, mid, x, y, 0.136, high + 0.076, wide + 0.11, rim);
                    for o in [-1., 1.] {
                        if !mounted {
                            b.box_(Mat::STEEL, mid + o * wide * 0.373, x, (y + bar) / 2., 0.063, js::abs(bar - y), 0.063, 0x888d92);
                        }
                        let near = o == st.side;
                        let far = if refuge {
                            (x > gap_outer / 2.) != (st.side > 0.)
                        } else if middle {
                            -fence == st.side
                        } else {
                            near
                        };
                        if o != fence || middle {
                            let name = labels.name_inside(far, near != far);
                            b.face(name, mid, b.beside(mid, x, o * (0.072 + extra)), y, wide, high, o * HALF, WHITE, 0.);
                        }
                    }
                }
            } else if i % 3. == 1. && !(gyeonggang && js::abs(js::abs(mid - st.d) - 20.) < 5.) {
                let seat = if gwanggyo {
                    wall_post - fence * 0.35
                } else if fence != 0. && super::stations::kce_east::wall_bench(&c.line.code, &st.stop.code) {
                    center + fence * (w * 0.5 - 0.62)
                } else if fence != 0. && window_seat(key) {
                    center + fence * (w * 0.5 - 0.42)
                } else {
                    center
                };
                // Clear of the foot of the stairs, where people would step onto it under
                // the exit board. The next bay has no seat of its own.
                let near = gyeongwon_station(c, st) && js::abs(mid - access) < 11. && c.line.shared;
                let at = if near { mid + js::sign(mid - access) * pitch } else { mid };
                if WEB_LOOK {
                    bench(at, seat, faces);
                } else {
                    // Its place in the bay is found once everything else is there. The
                    // extinguishers at the wall are in the fifth bay.
                    let (line, stop) = (&*c.line.code, &*st.stop.code);
                    let free = fence != 0. && fittings::seats::by_wall(line, stop) && !(i == 4. && matches!(stop, "K115" | "K134"));
                    let slab = platform_finish::slab_route(line) || line == "K4";
                    let half = details.bench_seat_count.map_or(if slab { 0.93 } else { 1.35 }, |n| js::max(0.93, n * 0.243 + 0.1));
                    let wall = free.then(|| center + fence * js::max(0., w * 0.5 - 0.8));
                    waiting.push(fittings::seats::Seat { bay: i, d: at, x: seat, wall, faces, way: count, span: [left, right], half });
                }
            // On an island, clear of the foot of the stairs. Wangsimni keeps the
            // middle for its benches (20180).
            } else if i % 6. == 2.
                && timed
                && key != ("Kc", "K116")
                && (WEB_LOOK || fence != 0. || js::abs(mid - access) > 9.2)
                && !super::stations::kcw_seoul::no_ads(&c.line.code, &st.stop.code)
                && !super::stations::kce_east::no_ads(&c.line.code, &st.stop.code)
                && !super::stations::kf_survey::no_ads(&c.line.code, &st.stop.code)
                && !super::stations::kf_chuncheon::no_ads(&c.line.code, &st.stop.code)
            {
                let x = center + (if fence != 0. { fence * (w * 0.5 - 0.26) } else { 0. });
                b.box_(Mat::STEEL, mid, x, f + 1.36, 0.14, 1.48, 1.48, 0x575c63);
                for o in [-1., 1.] {
                    b.box_(Mat::STEEL, mid + o * 0.51, x, f + 0.33, 0.074, 0.66, 0.074, 0x777f86);
                    if o != fence {
                        b.face(
                            labels.ads[((i / 2. + (o + 1.)) % 4.) as usize],
                            mid,
                            x + o * (0.075 + extra),
                            f + 1.36,
                            1.4,
                            1.4,
                            o * HALF,
                            WHITE,
                            0.,
                        );
                    }
                }
            }
            // A bay with stairs loses its arrival boards, so they hang at the foot instead.
            let screens = |i: f64| i % 6. == 0. || labels.korail && {
                let nearest = js::round(i / 6.) * 6.;
                let free = |i: f64| i >= 0. && i < bays - 1. && (noryangjin || !taken(if count > 0. { a + (i + 0.5) * pitch } else { z - (i + 0.5) * pitch }));
                !noryangjin && (taken(d - pitch) || taken(d + pitch)) && !(js::abs(nearest - i) < 3. && free(nearest))
            };
            let screen = screens(i);
            // With signs for both directions each platform has those of its own trains.
            let own_way = if labels.both() { near } else { near || active };
            let boards = labels.guide_over(own_way).filter(|_| timed && !hub && i % 2. == 0. && !screen);
            if let Some(boards) = boards {
                hang_guide(b, &boards, d + 0.86, center, w, side, js::min(h - 0.84, f + 2.67), h, extra, None);
            } else if active
                && i % 2. == 0.
                && i % 6. != 0.
                && (c.line.code == "Kc" || !WEB_LOOK && c.line.code.starts_with("Kc") || super::stations::kce_east::here(&c.line.code, &st.stop.code)
                    || super::stations::kf_survey::here(&c.line.code, &st.stop.code)
                    || super::stations::kf_chuncheon::here(&c.line.code, &st.stop.code))
                && overhead(b, &st.stop.code, near == (c.dir > 0.), center, side, w, fence == 0., d + 0.86, h, js::min(h - 0.84, f + 2.67))
            {
                // Two rows of names in place of the common board.
            } else if timed && (screen || i % 2. == 0. && !gyeonggang) {
                let x = center - side * if gull.is_some() { 1.5 } else if key == ("K4", "431") { js::min(1.3, w / 2. - 1.3) } else { 0.55 };
                let y = js::min(h - 0.84, f + 2.67);
                let at = d + if sindap { 1.47 } else { 0.86 };
                let soffit = |x: f64| if wings { butterfly_under(x - center, span) } else if bow && !under_deck_hall(c, st, at) { h + arch_under(x - center, span) } else if vault { h + vault_wing(x - center, span) } else if cover.is_none() { h } else if under_deck_hall(c, st, at) { 6.46 } else { above(x) - 0.1 };
                if let (true, true, &[post]) = (screen && labels.korail, boards_on_columns(st), xs) {
                    hold_track_boards(b, st, labels, d, [left, right, fence], f, h, extra, post);
                    continue;
                }
                if screen && (labels.korail || wings) {
                    let at = between_piers(c, st, at, 1.2, 1.);
                    hang_track_boards(b, st, labels, at, [left, right, shut], f, &soffit, extra);
                    continue;
                }
                if screen {
                    hang_board(b, st, labels.led_at(near), at, x, f, h, extra);
                    continue;
                }
                let sign = |x: f64, side: f64, near: bool| {
                    let sign = labels.board_over(near);
                    b.box_(Mat::RUBBER, at, x, y, 2.49, 0.576, 0.17, 0x22272b);
                    for o in [-1., 1.] {
                        let left = side * c.layout_sign(at) * o < 0.;
                        let hubs = labels.hubs_at(near);
                        let arrow = hubs.map(|hubs| hubs[if left { 0 } else { 1 }]);
                        b.face(
                            arrow.unwrap_or(sign),
                            at + o * (0.091 + extra),
                            x,
                            y,
                            2.38,
                            0.484,
                            if o > 0. { PI } else { 0. },
                            WHITE,
                            0.,
                        );
                        let roof = if wings || bow { soffit(x + o * 0.83) } else { h };
                        b.box_(Mat::STEEL, at, x + o * 0.83, (roof + y) / 2., 0.035, roof - y, 0.035, 0x74787b);
                    }
                };
                // One over each track where two of them fit (20180 Wangsimni,
                // 2100 Geumjeong, 6000 Neunggok, 31438 Deokso).
                let ways = [left, right].map(|edge| near_edge(c, st, edge));
                // So do those of Jichuk, under the rafters (#4687).
                if wings || labels.korail && fence == 0. && w > 5.84 && (labels.both() || labels.far_platform.is_some() || ways[0] == ways[1]) {
                    let off = js::min(2., w / 2. - 1.62);
                    for (way, near) in [-1., 1.].into_iter().zip(ways).filter(|(way, _)| *way != shut) {
                        sign(center + way * off, -way, near);
                    }
                } else {
                    sign(x, side, own_way);
                }
            }
        }
        if yongdap && dir == 1. {
            let x = center + side * 2.34;
            let d = st.d + 15.1 * c.dir;
            b.box_(Mat::STEEL, d, x, f + 0.98, 0.33, 1.96, 0.46, 0xbbbdbe);
            b.box_(Mat::PAINT, d, x - side * 0.175, f + 1.04, 0.032, 1.81, 0.322, 0xc82e32);
            b.box_(Mat::RUBBER, d, x - side * 0.196, f + 1.26, 0.024, 0.34, 0.19, 0x292f32);
            for y in [0.81, 0.95] {
                b.box_(Mat::PAINT, d, x - side * 0.197, f + y, 0.026, 0.052, 0.075, 0xe4e4e4);
            }
            let q = d - 1.82 * c.dir;
            b.box_(Mat::PAINT, q, x, f + 0.93, 0.65, 1.86, 0.88, 0x244b78);
            b.box_(Mat::STEEL, q, x - side * 0.17, f + 0.81, 0.68, 1.62, 0.866, 0xa6aab1);
            b.box_(Mat::RUBBER, q, x - side * 0.52, f + 1.29, 0.042, 0.37, 0.53, 0x27333d);
            b.box_(Mat::STEEL, q, x - side * 0.58, f + 1.04, 0.217, 0.051, 0.79, 0x666d73);
        }
        if island {
            sangbong_island(b, st, center, f, h, labels.exit);
        } else if !noryangjin && !gyeongwon && !cut && !level && !level_gates(c, st) {
            for &at in &entrances {
                stairs(b, st, well_centre(c, st, left, right), f, labels, hub, h, at);
                if sheets && dome.is_none() {
                    let posts: Vec<f64> = js::upto(0., bays, 1.).map(|i| a + (i + 0.5) * pitch).collect();
                    suin_sheets::beside_stairs(b, st, labels, well_centre(c, st, left, right), f, 7.62, fence, &posts);
                }
                if let Some(tile) = details.tile.filter(|_| hub || st.stop.code == "103" && c.line.code.starts_with("K1")) {
                    for side in [-1., 1.] {
                        let x = center + side * 1.085;
                        let y = f + 1.045;
                        b.box_(Mat::BASE, at + 1.77, x, y, 0.032, 2.09, 8.42, tile);
                        for j in 1..=5 {
                            b.box_(Mat::STEEL, at + 1.77, x + side * 0.023, f + 0.337 * j as f64, 0.016, 0.013, 8.42, 0x9d9c94);
                        }
                        for j in 0..=13 {
                            b.box_(Mat::STEEL, at - 2.28 + j as f64 * 0.62, x + side * 0.023, y, 0.015, 2.09, 0.01, 0x9d9c94);
                        }
                    }
                }
            }
        }
    }
    if university {
        konkuk_hall(b, st, lo, hi, f);
        super::stations::line2_walls::konkuk_street(b, st, lo, hi, f);
    } else if !(b.course.line.code == "K1" && st.layout.as_deref() == Some("twin")) {
        lay_deck(b, st, aprons, a, z, lo, hi, 0x767771);
    }
    if !hub && !labels.korail && !university {
        for x in [lo, hi] {
            let s = if x == lo { -1. } else { 1. };
            b.sweep(
                Mat::CEMENT,
                a,
                z,
                &[P(x - s * 0.18, -0.42), P(x - s * 0.18, 0.92), P(x, 0.92), P(x, -1.32)],
                0xb1afa9,
                1.78,
                3.2,
            );
            b.sweep(
                Mat::STEEL,
                a,
                z,
                &[P(x, 1.02), P(x, 1.064), P(x - s * 0.096, 1.064)],
                0x777d7e,
                1.,
                3.2,
            );
        }
    }
    if c.line.code == "Kd" && matches!(&*st.stop.code, "K210" | "K261") {
        let (color, pitch) = if st.stop.code == "K210" { (0x55585b, 3.6) } else { (0x6b6d6f, 4.8) };
        dark_slabs(b, st, aprons, a, z, f, color, pitch);
    }
    if viaduct_house(&c.line.code, &st.stop.code) {
        viaduct_storey(b, st, lo, hi, a, z, f, labels);
    }
    if let Some(storey) = metro_storey(&c.line.code, &st.stop.code) {
        build_metro_storey(b, st, storey, lo, hi, a, z);
    }
    if university {
        konkuk_roof(b, a, z, gap);
    } else if hanyang {
        hanyang_platform(b, st, a, z, lo, hi, aprons);
    } else if own.is_some() {
        let above = !walk_out && !below_concourse(st);
        let crossed = has_crossing(&c.line.code, &st.stop.code);
        // One building over both lines.
        let walled = yields_hall(c, &st.stop.name, b.part);
        let under = hall_aprons(c, st, aprons);
        let over = hall_sides(c, st, &under, [lo, hi]);
        canopies(b, st, aprons, a, z, f, access, above || crossed && matches!(&*st.stop.code, "K119" | "K121"), labels.upright);
        if crossed {
            station_crossing(b, st, [lo, hi], [a, z], hall, access, f, well_centres(c, st, aprons));
            super::stations::jungang_rooms::mangu(b, st, labels, [lo, hi], hall);
        } else if above && !walled {
            // Somebody on foot can go up into most of the buildings over the tracks.
            let (lo, hi) = bridge_span(c, st, over[0], over[1]);
            let upper = plan_deck_hall(c, st, &hoegi_aprons(c, st, &under), lo, hi);
            if let Some(upper) = &upper {
                deck_shell(b, st, lo, hi, upper, fascia);
                super::stations::chuncheon_west::exit_two(b, st, lo, hi);
            }
            overpass(b, hall, lo, hi, fascia, false, hall_look(c, st), upper.as_deref());
            stair_tiers(b, st, &under, hall, upper.as_deref());
        }
        if !b.part {
            station_houses(b, st, labels);
        }
        neighbours(b, st, f);
        // The way to the trains of Line 1 at Hoegi.
        if let Some(slab) = hoegi_beside(c, st).filter(|_| !b.part) {
            let [left, right] = slab.at(st.d);
            unlisted(b, || stairs(b, st, well_centre(c, st, left, right), f, labels, hub, 6.2, st.d));
        }
        if !walled {
            hall_wings(b, st, over[0], over[1]);
            hoegi_house(b, st, labels, bridge_span(c, st, over[0], over[1]));
        }
        if pungsan(c, st) {
            stone_walls(b, st, lo, hi);
        }
    } else if light {
        u_line_roof(b, st, lo, hi, a, z, st.edge, survey.beam.unwrap_or(0x9aafbe), survey.ceiling.unwrap_or(0xa2a6a5));
    } else if hannam {
        hannam_shed(b, st, aprons, a, z, f, survey.beam.unwrap_or(0x8e949c), survey.ceiling.unwrap_or(0x575250));
    } else if gyeongwon {
        gyeongwon_hall(b, st, aprons, labels, f);
    } else if sinchon {
        sinchon_station(b, st, aprons, a, z, f, access);
        super::stations::gyeongui_rooms::sinchon(b, st, aprons);
    } else if gyeonggang {
        gyeonggang_station(b, st, aprons, labels, a, z, f);
    } else if bosan {
        bosan_shed(b, st, lo, hi, a, z, f);
        under_station(b, st, aprons, labels.pole, labels.roof_name, labels.line1_entrance);
    } else if galmae {
        curved_canopy(b, a, z, lo + 0.83, hi - 0.83, 5.95, 2.68, survey.beam.unwrap_or(0x63726f), Glazed::Ridge, Some(lift(survey.ceiling.unwrap_or(0x736660))));
    } else if gwanggyo {
        glazed_shed(b, hall + 6.81, z, lo, hi, survey.beam.unwrap_or(0xbabbb9), survey.ceiling.unwrap_or(0xbcbcb9));
        gwanggyo_walls(b, hall + 6.81, z, lo, hi, f, survey.beam.unwrap_or(0xbabbb9));
        gwanggyo_house(b, hall, lo, hi, &well_centres(c, st, aprons), labels);
    } else if let Some(dome) = &dome {
        suin_station(b, st, aprons, labels, a, z, lo, hi, f, dome);
    } else if seongsu {
        if seongsu_roofed(c, st) {
            seongsu_shed(b, st, aprons, lo, hi, f, survey.beam.unwrap_or(0x306943));
        } else {
            green_shed(b, st, lo, hi, f);
        }
        super::stations::line2_frame::seongsu_frame(b, st, lo, hi);
    } else if let Some(shed) = cover {
        let deck = |dir: f64| platform_details(&c.line.code, &st.stop.code, dir).ceiling.or(survey.ceiling);
        let ceilings = if st.siding.is_some() { [survey.ceiling; 2] } else { [deck(c.dir), deck(-c.dir)] };
        let upper = plan_deck_hall(c, st, aprons, lo, hi);
        if let Some((upper, [from, to])) = upper.as_deref().zip(deck_reach(c, st)) {
            // Surisan. The roof stops at both ends of the building over the tracks.
            let (u, v) = (access + from, access + to);
            build_line_shed(b, shed, aprons, lo, hi, a, u, f, ceilings, access);
            build_line_shed(b, shed, aprons, lo, hi, v, z, f, ceilings, access);
            shed_under_deck(b, shed, aprons, lo, hi, u, v, f, 6.46);
            deck_shell(b, st, lo, hi, upper, fascia);
            overpass(b, hall, lo, hi, fascia, false, hall_look(c, st), Some(upper));
        } else {
            build_line_shed(b, shed, aprons, lo, hi, a, z, f, ceilings, access);
        }
    } else if arch {
        let rib = survey.beam.unwrap_or(0x275b49);
        curved_canopy(b, a, z, lo - 0.74, hi + 0.74, 5.95, 2.68, rib, Glazed::Full, None);
        for x in [lo, hi] {
            for d in js::through(a, z, 6.24) {
                b.box_(Mat::IRON, d, x, 2.77, 0.267, 6.88, 0.243, rib);
            }
            b.sweep(Mat::GLASS, a, z, &[P(x, 1.27), P(x, 5.94)], 0x9dc7b1, 1., 3.2);
        }
    } else if local {
        suin_halls(b, st, labels, a, z, f, lo, hi, aprons);
    } else if noryangjin {
        noryangjin_station(b, st, aprons, f, labels);
    } else if hub && yields_hall(c, &st.stop.name, b.part) {
        // Line 1 builds the hall over both lines and the islands beyond.
    } else if hub {
        yongsan(b, st, labels, gap / 2., f, aprons);
    } else if below {
        deck_station(b, st, aprons, a, z, lo, hi);
    } else if cheonmasan {
        station_crossing(b, st, [lo, hi], [a, z], hall, access, f, well_centres(c, st, aprons));
    } else if sindap {
        footbridge(b, st.d + 6.6, &well_centres(c, st, aprons), f, 7.62);
    } else if !walk_out && !below_concourse(st) && !level_gates(c, st) {
        let [lo, hi] = hall_sides(c, st, aprons, [lo, hi]);
        let (lo, hi) = clear_span(c, st, lo, hi);
        let upper = plan_deck_hall(c, st, aprons, lo, hi);
        if let Some(upper) = &upper {
            deck_shell(b, st, lo, hi, upper, fascia);
        }
        overpass(b, hall, lo, hi, fascia, false, None, upper.as_deref());
    }
    // Sinnae, Cheonmasan and the stations north of Munsan have their own
    // building without a roof of their own on the platforms.
    if own.is_none() || !WEB_LOOK && st.stop.code == "P122" {
        station_houses(b, st, labels);
    }
    // The masts of the overhead line are not at the same places for both directions.
    let ground = fittings::seats::Ground { floor: f, ends: [a, z], access, stairs: &entrances, rows: &rows };
    fittings::seats::settle(b, &st.stop.code, &ground, &waiting, bench);
    if let Some((x, fence, floor, gate)) = garden {
        sindap_garden(b, st, x, fence, floor, gate.as_ref());
    }
    if own.as_ref().is_some_and(|own| own.hung) {
        canopy_wires(b, st);
    } else {
        catenary(b, st, lo, hi, hub, arch && own.is_none(), dome.as_ref());
    }
    station_front(b, st, lo, hi);
    super::stations::line2_yongdap::yongdap_street(b, st, labels, lo, hi);
    super::stations::line2_exits::viaduct_exits(b, st, lo, hi);
    platform_hedge(b, st, lo, hi, f);
}

// The blue name plaque hangs along the platform, the yellow exit sign across it.
// Offset only the plaque over the approach to the steps (#556, #19358, #28156,
// #18774). Insets are estimated. Keep clear of the lights 1.08 m from the edge
// and leave both faces well inside an island. The exit frame is 2.35 m wide.
fn ansan_exit_board_offset(line: &str, code: &str, approach: f64, width: f64, wall: bool) -> Option<f64> {
    if line != "K4" || !matches!(code, "445" | "447" | "453" | "454") || !(6.0..=18.0).contains(&approach) {
        return None;
    }
    let inset = if wall { 0.56 } else { 1.5 };
    let off = if wall { width / 2. - inset } else { js::min(width / 2. - inset, 1.55) };
    (off >= 1.37).then_some(off)
}

#[test]
fn ansan_approach_clears_exit_frame_and_lights() {
    for (code, width, wall) in [("445", 5.3, true), ("447", 4.1, true), ("453", 7.2, false), ("454", 6., false)] {
        let off = ansan_exit_board_offset("K4", code, 10.5, width, wall).unwrap();
        assert!(off - 0.068 > 2.35 / 2. + 0.1);
        let inset = width / 2. - off;
        assert!(inset >= if wall { 0.55 } else { 1.49 });
        assert!((inset - 1.08).abs() > 0.24 + 0.063 / 2.);
        assert!((inset - 0.74).abs() > 0.06 + 0.063 / 2.);
        for d in [-10.5, 0., 21.] {
            assert_eq!(ansan_exit_board_offset("K4", code, d, width, wall), None);
        }
    }
    for (line, code) in [("K4", "446"), ("K4", "451"), ("K4", "452"), ("K4", "455"), ("Kd", "K255"), ("Kd", "453")] {
        assert_eq!(ansan_exit_board_offset(line, code, 10.5, 7., false), None);
    }
    assert_eq!(ansan_exit_board_offset("K4", "454", 10.5, 5., false), None);
}

// Four holes in the inclined brace, seen from both ends of Sindap in 4158
// (2018) and 18864 (2026). Diameter and spacing are estimates. Keep the
// post and lamp at the foot, the short upright at .55 and the top chord solid.
const SINDAP_BORES: [f64; 4] = [0.46, 0.64, 0.735, 0.83];

fn sindap_web() -> &'static std::sync::Arc<crate::geom::Geometry> {
    use crate::geom::{Extrude, ExtrudeGeometry, Geometry, Shape, v2};
    use std::sync::{Arc, LazyLock};

    // Same local unit box as Batch::rod. One mesh shared by both platforms.
    static WEB: LazyLock<Arc<Geometry>> = LazyLock::new(|| {
        let mut shape = Shape::from_points(&[v2(-0.5, -0.5), v2(0.5, -0.5), v2(0.5, 0.5), v2(-0.5, 0.5)]);
        let length = 1.94_f64.hypot(0.79);
        for centre in SINDAP_BORES {
            let ring: [_; 10] = std::array::from_fn(|i| {
                let (s, c) = (i as f64 * PI / 5.).sin_cos();
                v2(0.0435 * c / 0.153, centre - 0.5 + 0.0435 * s / length)
            });
            shape.holes.push(Shape::from_points(&ring));
        }
        let mut web = ExtrudeGeometry(&shape, Extrude { bevel_enabled: false, ..Default::default() });
        web.groups.clear(); // All faces including the bores share the original iron finish.
        Arc::new(web.translate(0., 0., -0.5).bound())
    });
    &WEB
}

fn sindap_brace(b: &Batch, a: crate::geom::Vector3, z: crate::geom::Vector3, color: u32) {
    use crate::geom::{Matrix4, Quaternion, v3};

    // Keep the original rod's frame, endpoints and 153 by 168 mm cross-section.
    let mut axis = *z.clone().sub(a);
    let len = axis.length();
    if len < 0.00001 {
        return;
    }
    let q = *Quaternion::default().set_from_unit_vectors(v3(0., 1., 0.), *axis.normalize());
    let centre = *a.clone().add(z).multiply_scalar(0.5);
    let m = *Matrix4::new().compose(centre, q, v3(0.153, len, 0.168));
    b.add(sindap_web(), Mat::IRON, &m, color);
}

#[cfg(test)]
#[test]
fn sindap_brace_keeps_four_open_bores_inside_the_original_bar() {
    assert_eq!(station_survey("K2S", "211-2").brace, Some(true));
    let web = sindap_web();
    assert!(std::sync::Arc::ptr_eq(web, sindap_web()));
    assert!(web.indices.is_empty());
    assert!(web.vertices.len() <= 188 * 3);
    let mut area = [0.; 2];
    let mut walls = [0; 4];
    for tri in web.vertices.chunks_exact(3) {
        let p = [0, 1, 2].map(|i| tri[i].p());
        for v in p {
            assert!(v.x.abs() <= 0.5 && v.y.abs() <= 0.5 && v.z.abs() == 0.5);
        }
        if p.iter().all(|v| v.z == p[0].z) {
            let [a, b, c] = p;
            let det = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
            area[usize::from(a.z > 0.)] += det.abs() / 2.;
            for y in SINDAP_BORES {
                let side = [0, 1, 2].map(|i| {
                    let (u, v) = (p[i], p[(i + 1) % 3]);
                    (v.x - u.x) * (y - 0.5 - u.y) + (v.y - u.y) * u.x
                });
                assert!(side.iter().any(|&s| s > 0.) && side.iter().any(|&s| s < 0.));
            }
        } else if p.iter().all(|v| v.x.abs() < 0.5 && v.y.abs() < 0.5) {
            let i = SINDAP_BORES.iter().position(|&y| p.iter().all(|v| (v.y + 0.5 - y).abs() < 0.021)).unwrap();
            walls[i] += 1;
        }
    }
    assert_eq!(walls, [20; 4]);
    let expected = 1. - 20. * (PI / 5.).sin() * 0.0435_f64.powi(2) / (0.153 * 1.94_f64.hypot(0.79));
    for face in area {
        assert!((face - expected).abs() < 1e-6);
    }
}

fn sindap_garden(b: &Batch, st: &Platform, x: f64, s: f64, f: f64, house: Option<&Gate>) {
    let rng = random(2112.);
    for k in [-1., 1.] {
        let d = st.d + k * b.course.dir * 27.;
        // The bed ends at the wall of the station building.
        let (mut u, mut v) = (d - 16., d + 16.);
        if let Some(house) = house.filter(|h| u < h.d + h.half && v > h.d - h.half) {
            if d > house.d {
                u = house.d + house.half + 0.1;
            } else {
                v = house.d - house.half - 0.1;
            }
        }
        // The steps take the bed on the side of Sinseol-dong where there is room for them.
        if super::stations::sindap_garden::replace(b, st, super::stations::sindap_garden::Bed { bounds: [u, v], x, s, f, k }, house, &rng) {
            continue;
        }
        b.sweep(Mat::STONE, u, v, &[P(x, f - 0.31), P(x, f + 0.13),
            P(x + s * 1.3, f + 0.13), P(x + s * 1.3, -0.9)], 0x88755f, 1., 3.2);
        for j in -19..=19 {
            // The remainder of a negative multiple is -0, as on the web.
            let i = j as f64;
            let at = d + i * 0.82 * b.course.dir;
            if at < u + 0.4 || at > v - 0.4 {
                continue;
            }
            let own = (!WEB_LOOK).then(|| fittings::uneven::place(b, st.d, x, k, i));
            let mut stone = (0x8c8781, [0.28 + 0.06 * (i % 3.), 0.79, 0.09 * (i % 2.), 0.057 * (i % 3.)]);
            if let Some(own) = &own {
                stone = (own.grey, own.stone);
            }
            let (grey, [high, long, ry, rx]) = stone;
            b.box_r(Mat::GRANITE, at, x + s * 0.19, f + 0.165, 0.39, high, long, grey, ry, rx, 0.);
            if !b.kit.has(FOLIAGE) {
                continue;
            }
            let [tall, wide, at] = own.as_ref().map_or([1., 1., at], |own| [own.tall, own.wide, at + own.along]);
            let q = x + s * if j % 4 == 0 { 0.59 } else { 0.48 };
            let p = b.coord(at, q, f + 0.16);
            if j % 4 == 0 {
                b.pole(Mat::BASE, at, q, f + 1.22 - 1.13 * (1. - tall), 0.086, 2.26 * tall, 0x5a4737);
                for t in [-1., 1.] {
                    b.rod(Mat::BASE, b.coord(at, q, f + 1.3 * tall), b.coord(at + t * 0.53 * wide, q, f + 2.25 * tall), 0.039, 0x615041, 0.);
                }
                tree(b, p.x, p.y, p.z, 3.98 * tall, &rng, 1.92 * wide, false);
            } else if own.is_none_or(|own| !own.bare) {
                tree(b, p.x, p.y, p.z, 1.32 * tall, &rng, 1.27 * wide, true);
            }
        }
    }
}

/// Openings in the platforms where the flight down is drawn below them.
pub(super) fn stair_wells(c: &Course, st: &Platform) -> Vec<Well> {
    if sangbong(&c.line.code, &st.stop.code) {
        let mut wells = sangbong_wells(c, st).map(|w| w.opening);
        js::sort_by(&mut wells, |p, q| p.d - q.d);
        return wells.to_vec();
    }
    // Konkuk Univ., Dangsan and the sheds of Line 2 lay their own slabs.
    if konkuk(c, st) || c.line.code == "K2" && st.stop.code == "237" || elevated(c, st).is_some() || !below_concourse(st) {
        return Vec::new();
    }
    let well = stairwell(c, st);
    let light = u_line_hall(&c.line.code, &st.stop.code);
    let half = uline_ways::belt_well(st).filter(|_| light).unwrap_or((well.inner + well.outer) / 2.);
    vec![Well::new(platform_access(c, st), half)]
}

/// Lateral centre of the opening down to the concourse. On the U Line it lies
/// against the outer wall and leaves one broad passage beside the doors
/// (photographs 29353, 29355, 29351 and 43862).
pub(super) fn well_centre(c: &Course, st: &Platform, left: f64, right: f64) -> f64 {
    let mid = (left + right) / 2.;
    if !u_line_hall(&c.line.code, &st.stop.code) {
        // An escalator beside the steps widens the opening towards the wall.
        let well = stairwell(c, st);
        let right = mid > gap_at(c, st.d) / 2.;
        let aside = super::stations::arex_belts::outward(c, st, right);
        return mid + js::sign(mid - gap_at(c, st.d) / 2.) * ((well.outer - well.inner) / 2. + aside);
    }
    let off = uline_ways::off_wall(st);
    if mid > gap_at(c, st.d) / 2. { right - off } else { left + off }
}
/// Centres of the openings of all platforms, in order across the line.
pub(super) fn well_centres(c: &Course, st: &Platform, aprons: &[Apron]) -> Vec<f64> {
    let mut mids: Vec<f64> = aprons.iter().map(|p| well_centre(c, st, p.left, p.right)).collect();
    js::sort_by(&mut mids, |p, q| p - q);
    mids
}
/// Structural deck under the platforms and the tracks, open for the steps.
#[allow(clippy::too_many_arguments)]
pub(super) fn lay_deck(b: &Batch, st: &Platform, aprons: &[Apron], a: f64, z: f64, lo: f64, hi: f64, color: u32) {
    let c = &b.course;
    if yields_ground(c, &st.stop.name) {
        return;
    }
    // Neunggok lies on the ground, with the tracks of two lines between its platforms.
    // Pale ballast shows behind the screen doors there (43070).
    let (key, color) = if &*st.stop.name == "능곡" && c.line.shared { (ballast(&b.kit), 0xc2bbb0) } else { (Mat::CEMENT, color) };
    pierce(a, z, lo, hi, &stair_wells(c, st), &well_centres(c, st, aprons), |u, v, l, r| {
        b.sweep(key, u, v, &[P(l, -1.36), P(l, -0.42), P(r, -0.42), P(r, -1.36)], color, 2.2, 3.2);
    });
}

const WELL_POST: u32 = if WEB_LOOK { 0x9a7d66 } else { 0xc6c5c2 };
// Clear panes between flat steel posts under one thick polished rail.
// The flight goes down the way `s`.
#[allow(clippy::too_many_arguments)]
fn glass_well(b: &Batch, d: f64, x: f64, f: f64, labels: &Signs, roof: f64, out: f64, s: f64, belt: Option<f64>) {
    let half = belt.map_or(1.09, |half| half + 0.01);
    let inner = x - out * half;
    let wall = x + out * half;
    if belt.is_some() {
        // The stairs beside the tracks, the escalator beside the windows (45991, 31118, 31139).
        let [steps, moving] = uline_ways::BELT_OFFS;
        underpass_steps_facing(b, d, x - out * steps, f, s, uline_ways::BELT_STEPS);
        super::stations::everline::descending(b, d - s * 7., x + out * moving, f, out, s, true);
        // Red light on the post between them: no way in from here.
        let post = x + out * (moving - 0.62);
        b.box_(Mat::STEEL, d - s * 7.95, post, f + 0.5, 0.2, 1., 0.2, 0xb9bdbd);
        b.box_(Mat::RUBBER, d - s * 8.052, post, f + 0.86, 0.15, 0.17, 0.006, 0x191b1c);
        b.box_(Mat::LAMP, d - s * 8.056, post, f + 0.86, 0.07, 0.07, 0.006, 0xe23a30);
    } else {
        underpass_steps_facing(b, d, x, f, s, STAIR_HALF);
    }
    b.box_(Mat::BUMPS, d - s * 7.32, x, f + 0.0105, 2. * half, 0.025, 0.4, WHITE);
    for q in [inner, wall] {
        b.box_(Mat::GRANITE, d, q, f + 0.05, 0.16, 0.1, 14.1, 0xb6b7b6);
    }
    b.box_(Mat::GLASS, d, inner, f + 0.56, 0.02, 0.78, 13.9, 0xb9cfca);
    b.box_(Mat::GLASS, d + s * 7., x, f + 0.56, 2. * half, 0.78, 0.02, 0xb9cfca);
    // Bare steel posts, brown only where the evening sun falls on them (29355, against 30655 and
    // 44713), clear panes and a frosted green one in every third bay (29345, 29349, 29353).
    for i in js::range_to(0., 10.) {
        let u = d + s * (i / 5. - 1.) * 7.;
        b.box_(Mat::STEEL, u, inner, f + 0.56, 0.09, 0.94, 0.03, WELL_POST);
        if i < 10. && i % 3. == 0. {
            b.box_(Mat::BASE, u + s * 0.7, inner, f + 0.56, 0.026, 0.78, 0.92, 0xb9d2c1);
        }
    }
    for o in [0., half, 2. * half] {
        b.box_(Mat::STEEL, d + s * 7., inner + out * o, f + 0.56, 0.03, 0.94, 0.09, WELL_POST);
    }
    b.pipe(Mat::CHROME, d - if s > 0. { 7.25 } else { 7. }, d + if s > 0. { 7. } else { 7.25 }, inner, f + 1.05, 0.045, 0xdfe2e3);
    b.rod(Mat::CHROME, b.coord(d + s * 7., inner, f + 1.05), b.coord(d + s * 7., wall, f + 1.05), 0.045, 0xdfe2e3, 0.);
    // The thick rail turns back at the head of the flight and runs down it
    // (29349, 29355); the wall has a thin one.
    let bend = [(-7.25, 0., 1.05), (-7.36, 0.05, 1.05), (-7.4, 0.14, 1.04), (-7.34, 0.23, 1.02), (-7.2, 0.27, 0.96), (-1.25, 0.27, -1.95)];
    for w in bend.windows(2) {
        let [p, q] = [w[0], w[1]].map(|(u, o, h)| b.coord(d + s * u, inner + out * o, f + h));
        b.rod(Mat::CHROME, p, q, 0.045, 0xdfe2e3, 0.);
    }
    b.box_(Mat::STEEL, d - s * 7.2, inner + out * 0.27, f + 0.47, 0.09, 0.94, 0.03, WELL_POST);
    let thin = if belt.is_some() { inner + out * (2. * uline_ways::BELT_STEPS - 0.1) } else { wall - out * 0.1 };
    b.rod(Mat::CHROME, b.coord(d - s * 7., thin, f + 0.86), b.coord(d - s * 1.25, thin, f - 1.95), 0.022, 0xd3d7d8, 0.);
    for o in [-0.8, 0.8] {
        b.box_(Mat::STEEL, d - s * 7.15, x + o, (roof + f + 2.39) / 2., 0.047, roof - f - 2.39, 0.044, 0x34383c);
    }
    b.box_(Mat::RUBBER, d - s * 7.15, x, f + 2.39, 2.35, 0.57, 0.19, 0x141e26);
    b.face(labels.exit, d - s * (7.25 + b.print_gap(d)), x, f + 2.39, 2.28, 0.535, if s > 0. { 0. } else { PI }, WHITE, 0.);
    if !WEB_LOOK {
        super::stations::ku_survey::exit_lamp(b, d - s * 7.15, x - out * 1.56, f, roof);
    }
}

/// Stairs of the platform of another line. The passengers of this train do not take them for their own.
pub(super) fn unlisted(b: &Batch, draw: impl FnOnce()) {
    let list = b.boxes.take();
    draw();
    *b.boxes.borrow_mut() = list;
}
pub(super) fn stairs(b: &Batch, st: &Platform, x: f64, f: f64, labels: &Signs, hub: bool, roof: f64, d: f64) {
    if u_line_hall(&b.course.line.code, &st.stop.code) && below_concourse(st) {
        let way = uline_ways::foot(&b.course, st);
        let belt = uline_ways::belt_well(st);
        let out = if x > gap_at(&b.course, st.d) / 2. { 1. } else { -1. };
        if let Some(hall) = station_hall(&b.course, st) {
            if way > 0. && belt.is_none() {
                underpass_end(b, d, x, f, true);
            } else {
                uline_ways::turned_end(b, d, x, f, belt.unwrap_or(1.08), way);
            }
            // The stone at the foot, with another piece before the escalator.
            let half = belt.unwrap_or(1.1);
            b.box_(Mat::GRANITE, d + way * 7.08, x - out * (half - 1.1), hall.y - 0.066, 2.2, 0.132, 0.24, 0xb7b7b2);
            if belt.is_some() {
                b.box_(Mat::GRANITE, d + way * 7.08, x + out * 1.1, hall.y - 0.066, 2. * half - 2.2, 0.132, 0.24, 0xb7b7b2);
            }
        } else if let Some(half) = belt {
            uline_ways::turned_end(b, d, x, f, half, way);
        }
        return glass_well(b, d, x, f, labels, roof, out, way, belt);
    }
    if let Some(belts) = super::stations::arex_belts::belts(&b.course, st) {
        let hall = station_hall(&b.course, st).is_some_and(|hall| hall.doors);
        if stairs_back(st) {
            let out = if x > gap_at(&b.course, st.d) / 2. { 1. } else { -1. };
            return super::stations::sinnae_ways::descend(b, d, x, f, roof, labels, stairs_way(&b.course, st), out, hall);
        }
        return super::stations::arex_belts::descend(b, x, f, d, roof, labels, belts, hall, stairs_way(&b.course, st));
    }
    if below_concourse(st) {
        let maglev = maglev_stop(&b.course, st);
        let way = stairs_way(&b.course, st);
        if maglev {
            maglev_steps(b, d, x, f);
        } else {
            underpass_steps_facing(b, d, x, f, way, STAIR_HALF);
        }
        // Somebody on foot goes on through a door into the hall (bridge_hall.rs).
        let hall = station_hall(&b.course, st).filter(|hall| hall.doors);
        underpass_end_facing(b, d, x, f, hall.is_some() || st.stop.name == "성수", way);
        if let Some(hall) = hall {
            b.box_(Mat::GRANITE, d + way * 7.08, x, hall.y - 0.066, 2.2, 0.132, 0.24, 0xb7b7b2);
        }
        b.box_(Mat::BUMPS, d - way * if maglev { 8.72 } else { 7.32 }, x, f + 0.0105, 2.18, 0.025, 0.4, WHITE);
        let brick = super::stations::k4_north::parapet(b, &b.course.line.code, &st.stop.code, [d, x, f]);
        let screen = brick || screened(&b.course.line.code, &st.stop.code);
        if screen && !brick {
            well_screen(b, &st.stop.code, d, x, f, 1.09);
        }
        let screen = screen || well_parapet(b, &b.course.line.code, &st.stop.code, d, x, f);
        for s in [-1., 1.] {
            if !screen {
                let q = x + s * 1.09;
                b.box_(Mat::GRANITE, d, q, f + 0.168, 0.14, 0.336, 14.1, 0xb6b7b6);
                for h in [0.69, 1.03] {
                    b.pipe(Mat::STEEL, d - 7., d + 7., q, f + h, 0.034, 0xd9dfe1);
                }
                for i in js::through(-7., 7., 1.) {
                    b.pole(Mat::STEEL, d + i, q, f + 0.677, 0.029, 0.73, 0xcbcdcd);
                }
            }
            b.box_(
                Mat::STEEL,
                d - way * 7.15,
                x + s * 0.8,
                (roof + f + 2.39) / 2.,
                0.047,
                roof - f - 2.39,
                0.044,
                0x777f89,
            );
        }
        b.box_(Mat::RUBBER, d - way * 7.15, x, f + 2.39, 2.35, 0.57, 0.19, 0x141e26);
        b.face(labels.exit, d - way * (7.25 + b.print_gap(d)), x, f + 2.39, 2.28, 0.535, if way > 0. { 0. } else { PI }, WHITE, 0.);
        if !screen {
            b.box_(Mat::STEEL, d + way * 7., x, f + 0.54, 2.24, 1.08, 0.116, 0xb5bbbd);
        }
        return;
    }
    let gwanggyo = b.course.line.code == "Kg" && st.stop.code == "D19";
    // The passages of the airport railway stand still for both directions.
    let climb = if gwanggyo || arex_surface(&b.course, st) && b.course.dir < 0. { -1. } else { 1. };
    // `d` is the middle of the hall, which stands off that of the platform at Susaek and
    // Digital Media City.
    let base = d - climb * 7.8;
    let top = if hub { 8.2 } else { 7.62 };
    // Goksan, Unjeong and Cheongnyangni have a pair of escalators instead
    // (5774, 20626, 42003).
    if let Some(pair) = escalator_pair(&b.course.line.code, &st.stop.code) {
        escalators(b, x, f, labels.exit, roof, base, top, climb, pair);
        if st.stop.code == "P157-1" {
            stair_house(b, st, x, f, base, climb * 14.4, roof);
        }
        return;
    }
    if !WEB_LOOK && b.course.line.code == "Ke" && st.stop.code == "A071" {
        flanks(b, x, f, base, top, climb);
    }
    let w = 2.14;
    let n = js::ceil((top - f) / 0.163);
    let pitch = 14.4 / n;
    for j in js::upto(0., n, 1.) {
        let d = base + climb * j * pitch;
        let h = (j + 1.) * (top - f) / n;
        b.box_(Mat::CEMENT, d, x, f + h / 2., w, h, pitch + 0.006, 0x959491);
        b.box_(Mat::STEEL, d - climb * pitch * 0.41, x, f + h, w, 0.018, 0.057, 0xcdc9bf);
        if j % 6. == 0. {
            b.box_(Mat::PAINT, d - climb * pitch * 0.23, x, f + h + 0.01, w, 0.018, 0.032, 0xe1a440);
        }
    }
    for o in [-1., 1.] {
        let xx = x + o * w * 0.5;
        for h in [0.28, 0.96] {
            b.rod(
                Mat::STEEL,
                b.coord(base, xx, f + h),
                b.coord(base + climb * 14.4, xx, top + h),
                0.038,
                0xc7c9c5,
                0.,
            );
        }
        for i in js::upto(0., 12., 1.) {
            let q = i / 12.;
            b.box_(
                Mat::STEEL,
                base + climb * 14.4 * q,
                xx,
                f + 0.53 + q * (top - f),
                0.054,
                0.87,
                0.051,
                0x818787,
            );
        }
        b.box_(
            Mat::STEEL,
            base - climb * 0.67,
            x + o * 0.8,
            (roof + f + 2.41) / 2.,
            0.048,
            roof - f - 2.41,
            0.048,
            0x899393,
        );
    }
    b.box_(Mat::BASE, base - climb * 0.67, x, f + 2.41, 2.35, 0.601, 0.174, 0x162434);
    b.face(labels.exit, base - climb * 0.77, x, f + 2.41, 2.29, 0.55, if climb == 1. { 0. } else { PI }, WHITE, 0.);
    b.box_(Mat::BUMPS, base - climb * 1.1, x, f + 0.0105, w, 0.024, 0.33, WHITE);
    stair_house(b, st, x, f, base, climb * 14.4, roof);
}
/// `upper` is a hall inside it that people can enter.
#[allow(clippy::too_many_arguments)]
pub(super) fn overpass(b: &Batch, d: f64, left: f64, right: f64, fascia: u32, inset: bool, look: Option<HallLook>, upper: Option<&Hall>) {
    let x = (left + right) / 2.;
    let span = right - left + if inset { 0. } else { 2.6 };
    let vault = look.and_then(|look| look.vault);
    if let Some(color) = vault {
        hall_vault(b, d, x, span + 0.6, color);
    }
    let gable = look.filter(|look| look.gable.is_some());
    if let Some(look) = &gable {
        // It stands at the ends of the hollow building, clear of the hall.
        if let Some(upper) = upper {
            let ends = [upper.a - 0.5, js::max(upper.z + 2.1, d)];
            hall_gable(b, (ends[0] + ends[1]) / 2., x, look, (ends[1] - ends[0]) / 2. + 0.59);
        } else {
            hall_gable(b, d, x, look, 7.4);
        }
    }
    if upper.is_none() {
        b.box_(Mat::CEMENT, d, x, 7.04, span, 1.16, 14.2, 0x8b8984);
        b.box_(Mat::BASE, d, x, 9.69, span - 0.44, 4.33, 13.62, look.map_or(0x9c9fa1, |look| look.wall));
    }
    b.box_(Mat::PAINT, d, x, 11.93, span + 0.64, 0.36, 14.85, look.map_or(fascia, |look| look.trim));
    if vault.is_none() && gable.is_none() {
        let vents = [-0.36, 0.36].map(|q| Top { u: d, v: x + q * span, y: 0., along: 4.9, deep: 2.6, ..Top::default() });
        flat_top(b, d, x, 12.11, span + 0.64, 14.85, -1., &vents);
    }
    for q in [-0.36, 0.36].into_iter().filter(|_| vault.is_none() && gable.is_none()) {
        let vent = x + q * span;
        b.box_(Mat::BASE, d, vent, 12.72, 2.52, 1.24, 4.67, 0xbec0bb);
        for j in js::upto(0., 5., 1.) {
            b.box_(Mat::STEEL, d, vent, 12.34 + j * 0.172, 2.17, 0.113, 4.77, 0x626c70);
        }
    }
    for j in js::through(-3., 3., 1.) {
        let at = d + j * 2.19;
        // The beams stop at the openings of the stairs, and where the heads of
        // people on them come up.
        let crossed = |hall: &&Hall| at > hall.well[0] - 0.7 && at < hall.well[1] + 0.2;
        let cuts = upper.filter(crossed).map_or(vec![], |hall| hall.holes());
        let mut from = x - span / 2.;
        for [l, r] in cuts.into_iter().chain([[x + span / 2.; 2]]) {
            b.box_(Mat::BASE, at, (from + l) / 2., 6.32, l - from, 0.29, 0.184, 0x5f6662);
            b.box_(Mat::STEEL, at, (from + l) / 2., 6.172, l - from, 0.065, 0.33, 0x848e90);
            from = r;
        }
    }
    for s in [-1., 1.] {
        let end = d + s * 6.85;
        if upper.is_none() {
            let glass = look.map_or(0x436072, |look| if gable.is_some() { look.wall } else { look.glass });
            b.box_(Mat::STEEL, end, x, 9.54, span - 0.65, 2.5, 0.09, glass);
            b.box_(Mat::PAINT, end, x, 8.45, span - 0.43, 0.19, 0.2, 0xc6c7c3);
            b.box_(Mat::STEEL, end, x, 10.13, span - 0.65, 0.066, 0.17, 0xa7abab);
        }
        let n = if upper.is_some() { 0. } else { js::floor(span / 1.52) };
        for j in js::upto(0., n, 1.) {
            b.box_(Mat::BASE, end, x + (j - (n - 1.) / 2.) * 1.52, 9.52, 0.092, 2.56, 0.16, look.and_then(|look| look.frame).unwrap_or(0xbac0c1));
        }
        let col = x + s * (span * 0.5 - 0.6);
        for j in js::through(-1., 1., 1.) {
            b.pole(Mat::STEEL, d + j * 1.1, col + 0.58 * s, 5.61, 0.111, 12.31, 0x828987);
        }
        for t in [-1., 1.] {
            b.box_(Mat::CEMENT, d + t * 4.61, col, 2.1, 0.77, 9.84, 0.74, 0xbab7b0);
        }
        b.box_(Mat::BASE, d, col, 8.82, 1.58, 5.04, 14., look.map_or(0xbabaaf, |look| look.wall));
    }
}
// Underside of each floor above the tracks, including the higher
// ceiling above the south stair landings.
/// The yard as Gyeongui–Jungang trains see it: the islands of platforms 2·3, 4·5, 6,
/// 7·8, 9·10 and 12·13, 32 m less than their distance from the middle of the pair.
/// Their centres are measured on the OSM outlines, 9 to 102 m from there. Between the
/// pair lies only the through road.
fn jungang_island(off: f64) -> f64 {
    match off as i32 {
        -32 => -22.9,
        -16 => -5.6,
        0 => 12.1,
        16 => 31.,
        32 => 49.1,
        _ => 70.1,
    }
}
fn yongsan_ceiling(t: f64) -> f64 {
    if t < -98.5 {
        return 7.105;
    }
    if t <= 98.5 {
        return 6.74;
    }
    if t <= 106.5 {
        return 7.065;
    }
    if t < 117. {
        10.9
    } else {
        7.08
    }
}
/// The islands of Yongsan at `d` on the shared map, centre and width, by their place on the
/// old regular grid: 2·3, 4·5, 6 and the mainline islands 458500959, 458500958 and 428895606.
/// Each fills the way between its two roads. There is no island at 48, where two roads lie side by side.
pub(super) fn yongsan_island(c: &Course, d: f64, off: f64) -> (f64, f64) {
    let layout = han_layout(c, d).expect("Yongsan lies on the Han layout");
    // Last two siding slots are the Noryangjin throat, not Yongsan.
    let mut row = layout.positions.to_vec();
    let siding = han_siding(c, d);
    row.extend(&siding[..siding.len().saturating_sub(2)]);
    js::sort_by(&mut row, |a, b| (a - b) * c.dir);
    let i = match off as i32 {
        -32 => 1,
        -16 => 3,
        0 => 5,
        16 => 7,
        32 => 9,
        _ => 12,
    };
    ((row[i] + row[i + 1]) / 2., js::abs(row[i] - row[i + 1]) - 3.38)
}
fn yongsan_mapped(c: &Course) -> bool {
    c.line.shared && c.track.han.is_some()
}
// Yongsan station building 210309806 and islands 458500958/9, 428895606.
// The ends of the long-distance platforms continue past the headhouse.
// Their widths follow the tracks, which converge outside the station.
fn yongsan_approaches(b: &Batch, st: &Platform, origin: f64, labels: &Signs, split: bool) {
    let c = &*b.course;
    let dir = c.dir;
    let at = |t: f64| st.d + t * dir;
    let express = c.track.han.as_ref().is_some_and(|h| h.road == "express");
    let mapped = yongsan_mapped(c);
    let rows: RefCell<HashMap<u64, Vec<f64>>> = RefCell::default();
    // Centre and width.
    let island = |off: f64, t: f64| {
        if c.track.han.is_none() {
            return (origin + jungang_island(off) * dir, 8.62);
        }
        if mapped {
            return yongsan_island(c, at(t), off);
        }
        let mut rows = rows.borrow_mut();
        let row = rows.entry(t.to_bits()).or_insert_with(|| {
            let d = at(t);
            let layout = han_layout(c, d).unwrap();
            // Last two siding slots are the Noryangjin throat, not Yongsan.
            let mut row = layout.positions.to_vec();
            let siding = han_siding(c, d);
            row.extend(&siding[..siding.len().saturating_sub(2)]);
            js::sort_by(&mut row, |a, b| (a - b) * dir);
            row
        });
        // On Line 1 the two shared platforms and the single face of 6
        // sit one track farther west than the old paired road sections.
        let i = ((off + 32.) / 8. + (if split && off <= 0. { 1. } else { 0. }) + (if express { 2. } else { 0. })) as usize;
        ((row[i] + row[i + 1]) / 2., js::abs(row[i] - row[i + 1]) - 3.38)
    };
    // Project the ends of ways 624089661/2, 458500959/8 and 428895606
    // along the southbound track. The intermediate island at +48 m
    // shares its neighbour's estimated limits. Kc has a shorter static yard.
    let ends = if mapped {
        // Platform 6 is way 458500957. No island is estimated here.
        vec![
            (-32., 173.7, 174.5),
            (-16., 174.8, 174.8),
            (0., 175.4, 192.9),
            (16., 178.2, 242.2),
            (32., 217.1, 205.1),
            (64., 216.9, 211.2),
        ]
    } else if c.track.han.is_some() {
        vec![
            (-32., 173.7, 174.5),
            (-16., 174.8, 174.8),
            (16., 178.2, 242.2),
            (32., 217.1, 205.1),
            (48., 217.1, 205.1),
            (64., 216.9, 211.2),
        ]
    } else {
        [16., 32., 48.].map(|off| (off, 135., 135.)).to_vec()
    };
    for (off, north, south) in ends {
        for s in [-1., 1.] {
            if (express && !mapped || c.track.han.is_none()) && off == 64. {
                continue;
            }
            let end = if s < 0. { north } else { south };
            let from = at(s * 103.5);
            let to = at(s * end);
            let a = js::min(from, to);
            let z = js::max(from, to);
            let commuter = off < 0. || mapped && off == 0.;
            let h = if commuter { c.line.train.floor - 0.026 } else { 0.58 };
            let axis = |d: f64| island(off, (d - st.d) * dir).0;
            let width = |d: f64| island(off, (d - st.d) * dir).1;
            // Both edges follow the changing track spacing. Separate rigid slabs
            // leave transverse cracks where an outer road starts to curve.
            b.sweep_with(
                Mat::CEMENT,
                a,
                z,
                &[P(-0.5, -0.72), P(-0.5, h), P(0.5, h), P(0.5, -0.72)],
                0xb0b1aa,
                2.,
                2.,
                Sweep {
                    shift: Some(&axis),
                    stretch: Some(&width),
                    ..Default::default()
                },
            );
            b.sweep_with(
                Mat::BASE,
                a,
                z,
                &[P(-0.5, h + 0.004), P3(0., h + 0.004, 1.08), P(0.5, h + 0.004)],
                0xcecaba,
                2.,
                2.,
                Sweep {
                    shift: Some(&axis),
                    stretch: Some(&width),
                    ..Default::default()
                },
            );
            for k in [-1., 1.] {
                let edge = |d: f64| axis(d) + k * (width(d) / 2. - 0.27);
                // The back of platform 6 has a railing towards the mains.
                if commuter && off == 0. && k == dir {
                    for y in [0.58, 1.19] {
                        b.sweep_with(Mat::STEEL, a, z, &[P(0., h + y), P(0., h + y + 0.056)], 0x9da2a4, 1., 3.2, Sweep { shift: Some(&edge), ..Default::default() });
                    }
                    let n = js::ceil((z - a) / 2.);
                    for i in js::through(0., n, 1.) {
                        let d = a + (z - a) * i / n;
                        b.box_(Mat::STEEL, d, edge(d), h + 0.6, 0.059, 1.2, 0.059, 0x9da2a4);
                    }
                    continue;
                }
                b.sweep_with(
                    Mat::PAINT,
                    a,
                    z,
                    &[P(-0.12, h + 0.015), P(0.12, h + 0.015)],
                    0xebbd47,
                    1.,
                    2.,
                    Sweep {
                        shift: Some(&edge),
                        ..Default::default()
                    },
                );
                b.sweep_with(
                    Mat::BASE,
                    a,
                    z,
                    &[P(k * 0.27, h - 0.23), P(k * 0.27, h), P(k * 0.06, h)],
                    0xbebcb6,
                    1.,
                    2.,
                    Sweep {
                        shift: Some(&edge),
                        ..Default::default()
                    },
                );
            }
            b.box_(Mat::CEMENT, to, axis(to), (h - 0.72) / 2., width(to), h + 0.72, 0.09, 0x959796);
            if commuter {
                continue;
            }
            // Blue service cabinets set back from the platform edge.
            let t = s * (end - 5.);
            let (q, _) = island(off, t);
            b.box_(Mat::BASE, at(t), q, 1.63, 1.12, 2.1, 0.81, 0x1c507c);
            for h in [0.85, 2.45] {
                b.box_(Mat::STEEL, at(t), q, h, 1.13, 0.064, 0.84, 0x848a8b);
            }
        }
    }
    // The enclosed concourse opens onto paired stairs under the south parking deck.
    let center = origin + dir * 4.;
    let steel = 0xd8dcd9;
    b.box_(Mat::BASE, at(102.), center, 7.63, 112., 1.13, 9., 0xbfbfba);
    b.box_(Mat::STEEL, at(102.), center, 10.09, 111.94, 3.83, 8.94, 0x458082);
    for i in js::through(-35., 35., 1.) {
        b.box_(Mat::BASE, at(106.51), center + i * 1.59, 10.07, 0.099, 3.78, 0.137, steel);
    }
    for h in [8.44, 10.92, 11.92] {
        b.box_(Mat::STEEL, at(106.58), center, h, 112., 0.12, 0.136, steel);
    }
    // In the rear cab view (11Lu96qJOYE) the stairs and escalator stand
    // side by side on the two islands bordering the departure road.
    for off in [16., 32., if mapped { 64. } else { 48. }] {
        let foot = 124.3;
        let top = 106.5;
        let side = if off == 32. { -dir } else { dir };
        let stair = |t: f64| island(off, t).0 - side * 0.88;
        let escalator = |t: f64| island(off, t).0 + side * 1.82;
        for i in js::upto(0., 43., 1.) {
            let t = foot - (foot - top) * (i + 0.5) / 43.;
            let h = 0.59 + (8.18 - 0.59) * (i + 1.) / 43.;
            b.box_(Mat::BASE, at(t), stair(t), h - 0.245, 3.55, 0.49, 0.438, 0xa6a6a2);
            b.box_(Mat::STEEL, at(t + 0.206), stair(t), h - 0.013, 3.55, 0.028, 0.036, 0xcdcfc9);
            b.box_(Mat::RUBBER, at(t), escalator(t), h - 0.19, 1.13, 0.38, 0.428, 0x363739);
        }
        let climb = Climb {
            b,
            d: at(foot),
            way: -dir,
            f: 0.59,
            steps: 43.,
            run: (foot - top) / 43.,
            rise: (8.18 - 0.59) / 43.,
            drift: (escalator(top) - escalator(foot)) / (foot - top),
            crest: false,
        };
        climb.treads(escalator(foot), 1.1);
        climb.plate(escalator(foot), 1.12);
        climb.post(escalator(foot) + 0.64, true);
        climb.rig(|r| prints(r, &[escalator(foot)], 1.8));
        for k in [-1., 1.] {
            climb.side(escalator(foot) + k * 0.64, BRUSHED);
        }
        for k in [-1., 1.] {
            let lo = stair(foot) + k * 1.76;
            let hi = stair(top) + k * 1.76;
            for h in [-0.41, 0.35, 0.94] {
                let start = b.coord(at(foot), lo, 0.59 + h);
                let end = b.coord(at(top), hi, 8.18 + h);
                b.rod(
                    if h > 0. { Mat::STEEL } else { Mat::BASE },
                    start,
                    end,
                    if h > 0.9 { 0.061 } else { 0.331 },
                    if h > 0.9 { 0x20262d } else { 0xb7bab6 },
                    if h > 0.9 { 0. } else { 0.137 },
                );
            }
            b.pole(Mat::STEEL, at(foot), lo, 1.09, 0.06, 0.94, 0xb8bfbc);
        }
        let q = stair(foot);
        b.box_(Mat::BASE, at(foot), q, 3.17, 3.63, 0.72, 0.16, 0xdba638);
        b.face(
            labels.exit,
            at(foot + 0.092),
            q,
            3.17,
            3.35,
            0.708,
            if dir > 0. { PI } else { 0. },
            WHITE,
            0.,
        );
        for k in [-1., 1.] {
            b.pole(Mat::STEEL, at(foot), q + k * 1.76, 5.29, 0.033, 3.63, 0x828b8d);
        }
    }
    // OSM 210309806 ends at +177.7 / +177.9 m. The last 80 m are part
    // of I'Park Mall itself. Widen the footprint slightly for the game's
    // track fan and shorten it for the static Gyeongui–Jungang yard.
    // Rear view 11Lu96qJOYE 4:22.
    let end = if c.track.han.is_some() { 177.8 } else { 134. };
    let span = 119.5;
    let mid = origin + dir * 16.;
    let wall = 0xe1e4e0;
    let front = at(end);
    yongsan_roof(b, st.d, mid, end);
    // Keep a full storey of headroom above the top of the escalators.
    b.box_(Mat::CEMENT, at((117. + end) / 2.), mid, 7.58, span, 1., end - 117., 0x888987);
    // Set the mass behind a common facade plane on the curving approach.
    b.box_(Mat::BASE, at((98. + end) / 2.), mid, 15.86, span, 9.92, end - 99.2, 0x999b99);
    b.box_(Mat::BASE, at((79. + end) / 2.), mid, 26.63, span + 0.6, 11.68, end - 80.2, wall);
    b.box_(Mat::BASE, at(end - 0.5), mid, 26.63, span + 0.6, 11.68, 1., wall);
    for k in [-1., 1.] {
        b.box_(
            Mat::BASE,
            at((98. + end) / 2.),
            mid + k * (span / 2. - 0.27),
            9.49,
            0.54,
            2.84,
            end - 98.,
            0x888b89,
        );
        // Cross-braced parking bays seen from the west car park and
        // Hangang-daero 23-gil (Kakao road views 1184160413 / 1212767609).
        let side = mid + dir * k * (span / 2. + 0.22);
        let d = at((98. + end) / 2.);
        let count = js::round((end - 98.) / 4.2);
        let pitch = (end - 98.) / count;
        for j in js::upto(0., 4., 1.) {
            let y = 7.82 + j * 3.44;
            b.box_(Mat::BASE, d, side, y, 0.95, 1.46, end - 98., 0xc4c9c4);
            b.box_(Mat::BASE, d, side, y + 1.72, 0.45, 1.99, end - 98., 0x4e5053);
            for i in js::upto(0., count, 1.) {
                let t = 98. + (i + 0.5) * pitch;
                let x = side + dir * k * 0.34;
                b.box_(Mat::PAINT, at(t), x, y + 1.72, 0.22, 2.01, 0.37, 0x9f7770);
                for s in [-1., 1.] {
                    b.rod(
                        Mat::BASE,
                        b.coord(at(t - s * pitch / 2.), x, y + 0.73),
                        b.coord(at(t + s * pitch / 2.), x, y + 2.71),
                        0.13,
                        wall,
                        0.23,
                    );
                }
            }
        }
        b.box_(Mat::STEEL, at(end - 18.), side + dir * k * 0.26, 24., 0.51, 1.49, 23.5, 0x424f56);
        for j in js::upto(0., 11., 1.) {
            b.box_(
                Mat::BASE,
                at(end - 8. - j * 2.),
                side + dir * k * 0.52,
                24.,
                0.12,
                1.48,
                0.095,
                0x85898b,
            );
        }
    }
    // Four open parking levels with recessed dark bays, pale parapets
    // and a white ventilated upper wall above the tracks.
    for level in js::upto(0., 4., 1.) {
        let y = 7.82 + level * 3.44;
        b.box_(Mat::BASE, front, mid, y, span, 1.48, 0.88, 0xcdd0cd);
        b.box_(Mat::BASE, front, mid, y - 0.69, span, 0.13, 1.07, 0x868986);
        b.box_(Mat::BASE, front, mid, y + 1.72, span - 0.16, 1.96, 0.12, 0x575955);
        if level > 0. {
            b.box_(Mat::BASE, at(end + 0.45), mid - dir * 14., y, 32., 1.48, 1.22, 0xd3d6d2);
        }
        for j in js::through(-32., 32., 1.) {
            b.box_(Mat::STEEL, at(end + 0.19), mid + j * 1.84, y + 1.72, 0.075, 1.97, 0.22, 0xb0b2ae);
        }
        for off in [-48., -30., -14., 2., 18., 34., 50.] {
            let x = mid + dir * off;
            b.box_(Mat::BASE, at(end + 0.09), x, y + 1.72, 0.42, 1.97, 0.13, 0x8f7d79);
            for k in [-1., 1.] {
                let d = at(end + 0.1);
                b.rod(
                    Mat::BASE,
                    b.coord(d, x, y + 0.82),
                    b.coord(d, x + k * 2.24, y + 2.68),
                    0.095,
                    0x978b88,
                    0.09,
                );
            }
        }
    }
    b.box_(Mat::BASE, front, mid, 20.95, span + 0.66, 0.54, 1.43, 0x969996);
    b.box_(Mat::BASE, front, mid, 32.41, span + 0.78, 0.32, 0.98, 0xbfc3c0);
    for (off, w, h) in [
        (-55., 5.3, 6.1),
        (-46., 5.3, 6.1),
        (-38., 4.4, 4.2),
        (-30., 4.4, 4.2),
        (-8., 4.7, 4.2),
        (0., 4.7, 4.2),
        (16., 19.5, 4.2),
        (34., 5.3, 6.1),
        (43., 5.3, 6.1),
    ] {
        let x = mid + dir * off;
        b.box_(Mat::BASE, front, x, 23.43 + h / 2., w, h, 0.24, 0x596164);
        for i in js::upto(1., h / 0.44, 1.) {
            b.box_(Mat::STEEL, at(end + 0.14), x, 23.43 + i * 0.44, w, 0.065, 0.08, 0x868e8d);
        }
        for u in js::upto(1.86, w - 0.6, 1.86) {
            b.box_(Mat::BASE, at(end + 0.19), x - w / 2. + u, 23.43 + h / 2., 0.074, h, 0.08, 0x939b99);
        }
    }
    // Y-shaped supports follow each island as the tracks fan apart.
    let bays = if c.track.han.is_some() { 5. } else { 2. };
    for i in js::through(1., bays, 1.) {
        let t = 98. + (end - 99.) * i / bays;
        let d = at(t);
        let top = yongsan_ceiling(t);
        b.box_(Mat::CEMENT, d, mid, top - 0.18, span - 0.1, 0.4, 0.89, 0x878c8d);
        for off in [-32., -16., 0., 16., 32., 48., 64.] {
            if mapped && off == 48. {
                continue;
            }
            if (express && !mapped || c.track.han.is_none()) && off == 64. {
                continue;
            }
            if off >= 16. && off <= 48. && t <= 125. {
                continue;
            }
            let (q, _) = island(off, t);
            // The two clad piers on the intercity side continue up through
            // the first three parking levels.
            if i == bays && (off == 16. || off == 32.) {
                b.box_(Mat::BASE, front, q, 8.37, 3.43, 17.84, 2.42, 0xbcbeba);
                for j in js::upto(1., 16., 1.) {
                    b.box_(Mat::BASE, at(end + 1.21), q, j * 1.08, 3.42, 0.044, 0.07, 0x939695);
                }
                continue;
            }
            b.box_(Mat::CEMENT, d, q, (top - 0.56) / 2., 1.09, top + 0.56, 1.16, 0xc2c4c0);
            for k in [-1., 1.] {
                b.rod(
                    Mat::BASE,
                    b.coord(d, q, top - 2.37),
                    b.coord(d, q + k * 2.56, top - 0.22),
                    0.232,
                    0xbcc0be,
                    0.423,
                );
            }
        }
    }
    // North parking deck and the slotted parapet facing Namyeong.
    let n = if c.track.han.is_some() { 174. } else { 134. };
    let length = n - 97.;
    let deck = at(-(97. + n) / 2.);
    let q = origin + dir * 10.;
    for h in [7.57, 11.04] {
        b.box_(Mat::CEMENT, deck, q, h, 119.5, 0.93, length, 0xbabcb9);
        b.box_(Mat::BASE, at(-n), q, h + 0.66, 119.6, 0.91, 0.37, 0xcdd0cc);
        b.box_(Mat::STEEL, at(-n), q, h + 1.26, 119.6, 0.056, 0.23, 0x878b89);
        for i in js::through(-32., 32., 1.) {
            b.box_(Mat::STEEL, at(-n), q + 1.85 * i, h + 1.17, 0.061, 0.27, 0.13, 0x878b89);
        }
    }
    for i in js::through(1., 4., 1.) {
        let t = -97. - length * i / 4.;
        let d = at(t + 0.96);
        for off in [-32., -16., 16., 32., 48., 64.] {
            if mapped && off == 48. {
                continue;
            }
            if (express && !mapped || c.track.han.is_none()) && off == 64. {
                continue;
            }
            let (q, _) = island(off, t + 0.96);
            b.pole(Mat::CEMENT, d, q, 5.16, 0.495, 11.43, 0xc9c7bd);
            if off > 0. {
                b.pole(Mat::PAINT, d, q, 2.24, 0.499, 0.174, 0xb04132);
            }
            for k in [-1., 1.] {
                b.rod(
                    Mat::BASE,
                    b.coord(d, q, 4.91),
                    b.coord(d, q + k * 2.18, 7.25),
                    0.188,
                    0xc7cac6,
                    0.383,
                );
            }
        }
        b.box_(Mat::CEMENT, d, q, 6.97, 119.4, 0.37, 1.21, 0x888d8d);
    }
}
/// 경의중앙선에서 본 용산. 1호선은 역사만 공유하고 1번과 2·3번의 계단은
/// 경의중앙선이 놓는다. 굽은 디딤판의 자리를 직선인 역사 상자의 좌표로 옮긴다.
fn yongsan_jungang_wells(c: &Course, st: &Platform, part: bool, frame: &crate::course::Frame) -> Vec<[super::stations::landing::Block; 2]> {
    if WEB_LOOK || !part || c.line.code != "K1" || st.stop.name != "용산" {
        return vec![];
    }
    let Some((line, stop)) = partners(c, &st.stop.name).into_iter().find(|(o, s)| super::stations::neighbour::yongsan_jungang(&o.line.code, &s.stop.code)) else {
        return vec![];
    };
    let aprons = super::stations::neighbour::yongsan_jungang_aprons(line, stop, gap_at(line, stop.d));
    let access = platform_access(line, stop);
    let floor = line.line.train.floor - 0.026;
    let pitch = 14.4 / js::ceil((8.2 - floor) / 0.163);
    let last = access - 7.8 + 14.4 - pitch;
    well_centres(line, stop, &aprons).into_iter().map(|q| {
        let at = |d: f64| {
            let p = line.place(d, q * line.layout_sign(d), 8.2);
            let (x, z) = (p.x - frame.x, p.z - frame.z);
            [st.d + x * frame.dx + z * frame.dz, z * frame.dx - x * frame.dz, p.y - frame.y]
        };
        // 1호선 계단과 같은 머리 여유·폭(양쪽 10 cm)과 한 계단 폭의 참을 둔다.
        let [start, x, _] = at(access - 1.8);
        let [end, y, top] = at(last);
        let mut sides = [x.min(y), x.max(y)];
        for d in js::upto(access - 1.8, last, pitch) {
            let across = at(d)[1];
            sides = [sides[0].min(across), sides[1].max(across)];
        }
        let opening = |landing: f64| {
            let lip = end + (end - start).signum() * (pitch / 2. + landing);
            [[start.min(lip), start.max(lip)], [sides[0] - 1.17, sides[1] + 1.17], [5.8, top.max(8.22) + HEAD]]
        };
        [opening(0.), opening(2.14)]
    }).collect()
}

#[cfg(test)]
#[test]
fn both_jungang_stairs_clear_the_yongsan_deck() {
    use super::stations::landing::{Block, carve};
    if WEB_LOOK {
        return;
    }
    let db = crate::seoul::network::Database::read(&crate::seoul::city::read("data/seoul.json").unwrap()).unwrap();
    let [c, _] = db.trunk("K1");
    let st = c.stations.iter().find(|st| st.stop.name == "용산").unwrap();
    let frame = c.frame(st.d);
    assert!(yongsan_jungang_wells(&c, st, false, &frame).is_empty());
    let wells = yongsan_jungang_wells(&c, st, true, &frame);
    assert_eq!(wells.len(), 2);
    let shafts = wells.iter().map(|w| w[0]).collect::<Vec<_>>();
    let rooms = wells.iter().map(|w| w[1]).collect::<Vec<_>>();
    let axis = han_layout(&c, st.d).unwrap().positions[4] + 2. * c.dir;
    let centre = frame.onto(axis * c.layout_sign(st.d));
    let slab = |d: f64, l: f64, w: f64, low: f64, high: f64, holes: &[Block]| {
        carve([[st.d + d - l / 2., st.d + d + l / 2.], [centre - w / 2., centre + w / 2.], [low, high]], holes)
    };
    let deck = slab(0., 197., 166., 6.74, 8.22, &shafts);
    let mut solid = slab(0., 195., 165., 8.115, 20.665, &rooms);
    solid.extend_from_slice(&deck);
    for d in [-15., 0., 15.] {
        solid.extend(slab(d, 1.04, 166., 6.05, 6.79, &shafts));
        solid.extend(slab(d, 1.26, 166., 5.905, 6.075, &shafts));
        solid.extend(slab(d + 7.5, 0.54, 166., 6.015, 6.705, &shafts));
    }
    let [line, _] = db.trunk("Kc");
    let stop = line.stations.iter().find(|s| s.stop.code == "K110").unwrap();
    let aprons = super::stations::neighbour::yongsan_jungang_aprons(&line, stop, gap_at(&line, stop.d));
    let base = platform_access(&line, stop) - 7.8;
    let floor = line.line.train.floor - 0.026;
    let n = js::ceil((8.2 - floor) / 0.163);
    let pitch = 14.4 / n;
    for q in well_centres(&line, stop, &aprons) {
        for lane in [-0.25, 0., 0.25] {
            let place = |d: f64, h: f64| {
                let p = line.place(d, (q + lane * 2.14) * line.layout_sign(d), h);
                let (x, z) = (p.x - frame.x, p.z - frame.z);
                [st.d + x * frame.dx + z * frame.dz, z * frame.dx - x * frame.dz, p.y - frame.y]
            };
            let covers = |b: &Block, d: f64, x: f64| b[0][0] <= d && d <= b[0][1] && b[1][0] <= x && x <= b[1][1];
            let clear = |[d, x, y]: [f64; 3]| {
                assert!(!solid.iter().any(|b| covers(b, d, x) && b[2][0] < y + 1.8 && b[2][1] > y + 0.001), "계단 {q} 줄 {lane}: {d} {x} {y}");
            };
            for j in js::upto(0., n, 1.) {
                clear(place(base + j * pitch, floor + (j + 1.) * (8.2 - floor) / n));
            }
            // 참에 설 바닥이 남아 있고 마지막 단과의 차이가 한 단 이내인지 본다.
            let [_, _, top] = place(base + 14.4 - pitch, 8.2);
            let [d, x, _] = place(base + 14.4 + 0.8, 8.2);
            let landing = deck.iter().find(|b| covers(b, d, x)).expect("용산 계단참")[2][1];
            assert!((top - landing).abs() <= 0.163, "계단 {q} 줄 {lane}: 마지막 단 {top}, 참 {landing}");
            clear([d, x, landing]);
            if lane == 0. {
                println!("용산 경의중앙선 계단 {q:.2}, 마지막 단 {top:.3} m, 참 {landing:.3} m");
            }
        }
    }
}

fn yongsan(b: &Batch, st: &Platform, labels: &Signs, mut origin: f64, f: f64, aprons: &[Apron]) {
    let c = &*b.course;
    // Left to right on the Namyeong approach: Gyeongui–Jungang,
    // commuter/express platforms, then the intercity and high-speed islands.
    let dir = b.course.dir;
    let mid = st.d;
    let jungang = b.course.line.code.starts_with("Kc");
    let split = c.track.han.as_ref().is_some_and(|h| h.road != "main");
    let express = c.track.han.as_ref().is_some_and(|h| h.road == "express");
    let mapped = yongsan_mapped(c);
    // Keep the intercity islands and the mall in the same place whether
    // the player is using the local pair or the Gyeongin express pair.
    if split || mapped {
        origin = han_layout(&b.course, mid).unwrap().positions[4] - 10. * dir;
    }
    if jungang {
        origin += 32. * dir;
    }
    let x = origin + dir * 12.;
    let span = 166.;
    // Keep facade spandrels coplanar. The railway curves through the building.
    let frame = b.frame(mid);
    let shell = |key: Mat, d: f64, q: f64, h: f64, w: f64, height: f64, l: f64, color: u32| {
        let p = b.coord(mid, q, h);
        b.block(
            key,
            p.x + (d - mid) * frame.dx,
            p.y,
            p.z + (d - mid) * frame.dz,
            w,
            height,
            l,
            color,
            frame.yaw,
        );
    };
    if jungang {
        station_yard(b, st, origin);
    }
    yongsan_approaches(b, st, origin, labels, split);
    b.sweep(
        Mat::STONE,
        mid - 108.,
        mid + 108.,
        &[P3(x - 85., -0.55, 0.45), P3(x + 85., -0.55, 0.45)],
        0x675f55,
        1.5,
        3.2,
    );
    // Keep the island stairs clear through the crossbeam, deck and storey above.
    // The deck is straight but the flight follows the rails. Project its last
    // tread onto the deck so the 8.22 m landing meets the 8.20 m step.
    let sign = b.layout_sign(mid);
    let across = |q: f64| frame.onto(q * sign);
    let centres = if !WEB_LOOK && split && c.line.code.starts_with("K1") { well_centres(c, st, aprons) } else { Vec::new() };
    let access = platform_access(c, st);
    let pitch = 14.4 / js::ceil((8.2 - f) / 0.163);
    let last = access - 7.8 + 14.4 - pitch;
    // Match the opening in the platform canopy. Start before the central
    // beam where the 1.8 m headroom runs out. The landing beyond the
    // flight is estimated at one stair width, without joining the islands.
    const HALF_WELL: f64 = 1.17;
    let holes = |landing: f64| {
        centres
            .iter()
            .map(|&q| {
                let p = b.coord(last, q, 8.2);
                let end = mid + (p.x - frame.x) * frame.dx + (p.z - frame.z) * frame.dz + pitch / 2.;
                [[access - 1.8, end + landing], [across(q) - HALF_WELL, across(q) + HALF_WELL], [5.8, 8.22 + HEAD]]
            })
            .collect::<Vec<_>>()
    };
    let mut shafts = holes(0.);
    let mut rooms = holes(2.14);
    let own = shafts.len();
    for [shaft, room] in yongsan_jungang_wells(c, st, b.part, &frame) {
        shafts.push(shaft);
        rooms.push(room);
    }
    let cut = |key: Mat, d: f64, h: f64, w: f64, height: f64, l: f64, color: u32| {
        // 옆 노선의 계단은 역사 중심에서 벗어날 수 있다. 1호선의 구멍은 중앙 보에만 낸다.
        let openings = if d != mid { &shafts[own..] } else if h > 8.22 { &rooms[..] } else { &shafts[..] };
        if !openings.iter().any(|o| o[0][0] < d + l / 2. && o[0][1] > d - l / 2.) {
            return shell(key, d, x, h, w, height, l, color);
        }
        let block = [[d - l / 2., d + l / 2.], [across(x) - w / 2., across(x) + w / 2.], [h - height / 2., h + height / 2.]];
        for [[a, z], [left, right], [low, high]] in super::stations::landing::carve(block, openings) {
            let q = frame.flat((left + right) / 2.) * sign;
            shell(key, (a + z) / 2., q, (low + high) / 2., right - left, high - low, z - a, color);
        }
    };
    cut(Mat::BASE, mid, 7.48, span, 1.48, 197., 0x666865);
    cut(Mat::BASE, mid, 14.39, span - 1., 12.55, 195., 0xb7b9b8);
    shell(Mat::BASE, mid, x, 31.53, span - 4., 22.08, 159., 0xd5d4d0);
    // Route a tray and its 0.82 m lamp casing around the opening, back
    // on their usual axis before the next crossbeam.
    let detour = |k: f64| {
        let tray = origin + k * 3.06;
        let clear = HALF_WELL + 0.41 + 0.05;
        for &q in &centres {
            let gap = across(tray) - across(q);
            if gap.abs() < clear {
                return frame.flat(across(q) + clear.copysign(gap)) * sign - tray;
            }
        }
        0.
    };
    for n in js::through(-6., 6., 1.) {
        let d = mid + n * 15.;
        cut(Mat::BASE, d, 6.42, span, 0.74, 1.04, 0x494a4a);
        cut(Mat::STEEL, d, 5.99, span, 0.17, 1.26, 0x4e5255);
        cut(Mat::BASE, d + 7.5, 6.36, span, 0.69, 0.54, 0x545556);
        for k in [-1., 1.] {
            let tray = origin + k * 3.06 + if n == 0. { detour(k) } else { 0. };
            b.box_(Mat::STEEL, d, tray, 5.51, 0.65, 0.103, 0.082, 0x858689);
            b.box_(Mat::STEEL, d, tray, (6.05 + 5.51) * 0.5, 0.059, 0.54, 0.083, 0x878584);
            b.box_(Mat::BASE, d, tray, 4.87, 0.82, 0.19, 1.36, 0x71716e);
            b.box_(Mat::LAMP, d, tray, 4.76, 0.63, 0.048, 1.19, 0xd8ebff);
        }
    }
    for k in [-1., 1.] {
        let by = detour(k);
        let bend = |d: f64| by * (1. - crate::lines::smoothstep(6.4, 12.8, js::abs(d - mid)));
        for j in js::upto(0., 4., 1.) {
            let q = origin + k * (2.82 + j * 0.135);
            b.sweep_with(
                Mat::STEEL,
                mid - 96.,
                mid + 96.,
                &[P(q - 0.054, 5.61), P(q, 5.553), P(q + 0.054, 5.61), P(q, 5.67)],
                if j == 0. { 0x755649 } else { 0x696a6e },
                1.,
                3.2,
                Sweep { shift: if by == 0. { None } else { Some(&bend) }, ..Default::default() },
            );
        }
    }
    // The station builder supplies 2/3, 4/5 and 6 on Line 1. Only the
    // outside Gyeongui–Jungang face and the mainline islands remain.
    let secondary = if mapped {
        // The Gyeongui–Jungang Line brings its own platform 1.
        vec![16., 32., 64.]
    } else if express {
        vec![-52., 16., 32., 48.]
    } else if split {
        vec![-44., 16., 32., 48., 64.]
    } else if jungang {
        vec![-16., 0., 16., 32., 48.]
    } else {
        vec![-32., -16., 16., 32., 48., 64.]
    };
    let spot = |off: f64| {
        if mapped {
            return yongsan_island(c, mid, off);
        }
        (origin + dir * if jungang { jungang_island(off) } else { off }, if off <= 0. { 8.4 } else { 8.62 })
    };
    for &off in &secondary {
        let (q, w) = spot(off);
        let commuter = off <= 0.;
        let height = if commuter { f } else { 0.58 };
        let l = q - w / 2.;
        let r = q + w / 2.;
        b.sweep(
            Mat::CEMENT,
            mid - 103.5,
            mid + 103.5,
            &[P3(l, -0.72, 0.5), P(l, height), P(r, height), P3(r, -0.72, 0.5)],
            0x8f918e,
            2.51,
            3.2,
        );
        b.sweep(
            Mat::GRANITE,
            mid - 103.5,
            mid + 103.5,
            &[P(l, height + 0.004), P3(q, height + 0.004, 1.18), P(r, height + 0.004)],
            0xc8cbcb,
            2.,
            3.2,
        );
        b.sweep(
            Mat::BASE,
            mid - 102.,
            mid + 102.,
            &[P(l - 0.22, 5.09), P(l - 0.22, 4.73), P(r + 0.22, 4.73), P(r + 0.22, 5.09)],
            0x757677,
            1.,
            3.2,
        );
        for s in [-1., 1.] {
            b.box_(
                Mat::CEMENT,
                mid + s * 103.5,
                q,
                (height - 0.72) / 2.,
                w,
                height + 0.72,
                0.26,
                0x959796,
            );
            b.box_(Mat::BASE, mid + s * 102., q, 4.91, w + 0.44, 0.36, 0.16, 0x757677);
            if !commuter {
                continue;
            }
            let tip = mid + s * 103.24;
            for i in js::through(-4., 4., 1.) {
                b.box_(
                    Mat::STEEL,
                    tip,
                    q + i * (w - 0.24) / 8.,
                    height + 0.61,
                    0.058,
                    1.22,
                    0.058,
                    0x999da0,
                );
            }
            for y in [0.22, 0.64, 1.19] {
                b.box_(Mat::STEEL, tip, q, height + y, w - 0.22, 0.045, 0.046, 0xa7a9aa);
            }
            b.box_(Mat::BASE, tip - s * 1.2, q, height + 1., 0.86, 2., 0.69, 0x888e8f);
            for j in js::upto(0., 6., 1.) {
                b.box_(
                    Mat::STEEL,
                    tip - s * 0.84,
                    q,
                    height + 0.52 + j * 0.074,
                    0.64,
                    0.036,
                    0.05,
                    0x494e51,
                );
            }
            let access = mid + s * 63.;
            b.box_(Mat::BASE, access, q, 2.67, 2.72, 4.31, 6.3, 0x888c8c);
            for k in [-1., 1.] {
                b.box_(Mat::STEEL, access, q + k * 1.375, height + 1.64, 0.069, 1.26, 4.93, 0x31465a);
                for j in [-1., 0., 1.] {
                    b.box_(
                        Mat::PAINT,
                        access + j * 1.43,
                        q + k * 1.42,
                        height + 1.64,
                        0.044,
                        1.32,
                        0.068,
                        0xa8adaf,
                    );
                }
            }
        }
        for k in [-1., 1.] {
            let edge = q + k * (w * 0.5 - 0.27);
            let lamp = edge - k * 0.63;
            if split && commuter && k != dir {
                for h in [0.58, 1.19] {
                    b.sweep(
                        Mat::STEEL,
                        mid - 103.,
                        mid + 103.,
                        &[P(edge, height + h), P(edge, height + h + 0.056)],
                        0x9da2a4,
                        1.,
                        3.2,
                    );
                }
                for i in js::through(-51., 51., 1.) {
                    b.box_(Mat::STEEL, mid + i * 2., edge, height + 0.6, 0.059, 1.2, 0.059, 0x9da2a4);
                }
                continue;
            }
            b.sweep(
                Mat::PAINT,
                mid - 103.,
                mid + 103.,
                &[P(edge - 0.12, height + 0.015), P(edge + 0.12, height + 0.015)],
                0xebbd47,
                1.,
                3.2,
            );
            b.sweep(
                Mat::LAMP,
                mid - 101.,
                mid + 101.,
                &[P(lamp - 0.066, 4.71), P(lamp + 0.066, 4.71)],
                0xdde9ff,
                1.,
                3.2,
            );
            if commuter {
                let a = mid - 101.5;
                let z = mid + 101.5;
                b.sweep(Mat::GLASS, a, z, &[P(edge, f + 0.14), P(edge, f + 2.23)], 0x8ca2a7, 1., 3.2);
                b.sweep(
                    Mat::BASE,
                    a,
                    z,
                    &[
                        P(edge - 0.1, f + 2.9),
                        P(edge - 0.1, f + 2.21),
                        P(edge + 0.1, f + 2.21),
                        P(edge + 0.1, f + 2.9),
                    ],
                    0xb4babd,
                    1.,
                    3.2,
                );
                b.sweep(
                    Mat::PAINT,
                    a,
                    z,
                    &[P(edge + k * 0.11, f + 2.27), P(edge + k * 0.11, f + 2.31)],
                    if off <= -32. { 0x76bdae } else { 0x194881 },
                    1.,
                    3.2,
                );
                for y in [f + 0.095, f + 2.18] {
                    b.sweep(Mat::RUBBER, a, z, &[P(edge, y - 0.047), P(edge, y + 0.047)], 0x26292b, 1., 3.2);
                }
                for j in js::through(-60., 60., 1.) {
                    let d = mid + j * 1.69;
                    b.box_(Mat::BASE, d, edge, f + 1.12, 0.14, 2.25, 0.097, 0x8f9498);
                    b.box_(Mat::RUBBER, d + 0.058, edge, f + 1.12, 0.057, 2.16, 0.024, 0x282d30);
                    if !split && j % 4. == 0. {
                        let header = labels.header;
                        b.face(header, d, edge - k * 0.112, f + 2.5, 1.98, 0.33, -k * HALF, WHITE, 0.);
                    }
                }
            }
        }
        for i in js::through(-6., 6., 1.) {
            let d = mid + i * 15.;
            b.pole(Mat::BASE, d, q, 3.33, 0.594, 6.66, 0xbcbdb9);
            b.pole(Mat::STEEL, d, q, height + 0.15, 0.633, 0.3, 0x676c72);
            if !commuter {
                b.pole(Mat::PAINT, d, q, 2.34, 0.6, 0.19, 0xb13d33);
                b.pole(Mat::STEEL, d, q, 2.21, 0.6, 0.025, 0xa0a3a5);
            }
            b.box_(Mat::BASE, d, q, 5.81, 2.54, 0.85, 1.67, 0x747572);
            b.box_(Mat::STEEL, d, q, 4.72, w + 0.4, 0.22, 0.31, 0x707378);
        }
    }
    for face in [-1., 1.] {
        let end = mid + face * dir * 97.5;
        let side = dir * face;
        let columns = if mapped {
            [&[-32., -16., 0.][..], &secondary].concat()
        } else if split {
            [&[-28., -12., 4.][..], &secondary].concat()
        } else {
            [&[-32., -16., 0., 16., 32., 48.][..], if jungang { &[] } else { &[64.] }].concat()
        };
        for off in columns {
            let (q, _) = spot(off);
            b.pole(Mat::BASE, end, q, 3.31, 0.54, 6.8, 0xc5c6bd);
            for k in [-1., 1.] {
                b.rod(
                    Mat::BASE,
                    b.coord(end, q, 4.44),
                    b.coord(end, q + k * 2.87, 6.72),
                    0.212,
                    0xc5c6bd,
                    0.382,
                );
                b.box_(Mat::BASE, end, q + k * 2.7, 6.63, 0.94, 0.23, 1.37, 0x797d7e);
            }
        }
        for y in [9.76, 14.56, 18.53] {
            shell(Mat::STEEL, end, x, y, span - 3., 2.62, 0.51, 0x394957);
            shell(Mat::PAINT, end, x, y - 1.37, span - 1., 0.47, 1.16, 0xd1d0c9);
            shell(Mat::BASE, end, x, y + 1.37, span - 1., 0.23, 1.18, 0x848681);
            shell(Mat::BASE, end, x, y + 0.27, span - 3., 0.091, 0.67, 0x9d9e99);
            for j in js::through(-44., 44., 1.) {
                shell(Mat::BASE, end, x + j * 1.81, y, 0.085, 2.62, 0.68, 0x8c9193);
            }
        }
        for j in js::through(-5., 5., 1.) {
            shell(Mat::BASE, end, x + j * 15., 14.4, 1.06, 12.74, 1.25, 0xacafac);
        }
        let upper = mid + side * 79.5;
        for &y in if face < 0. { &[22.78][..] } else { &[22.78, 26.05, 29.51] } {
            shell(Mat::STEEL, upper, x, y, span - 8., 1.72, 0.44, 0x59636a);
            shell(Mat::BASE, upper, x, y - 0.96, span - 8., 0.28, 0.81, 0xdadbd6);
            for i in js::through(-28., 28., 1.) {
                shell(Mat::BASE, upper, x + i * 2.7, y, 0.128, 1.72, 0.58, 0x959697);
            }
        }
        for j in [-68., -31., 39., 68.] {
            shell(Mat::BASE, upper, x + dir * j, 31.75, 6.48, 22.9, 2.03, 0xc5c7c6);
        }
        shell(Mat::BASE, upper, x, 42.65, span - 3., 0.482, 1.7, 0xbcc1c3);
        for i in js::through(-26., 26., 1.) {
            shell(Mat::BASE, upper, x + i * 3., 36., 0.038, 11.82, 0.31, 0x979a9b);
        }
        if face < 0. {
            let wall = upper + side * 1.29;
            shell(Mat::PAINT, wall, x - dir * 32., 32.54, 24.7, 11.6, 0.95, 0xb4b4ae);
            shell(Mat::BASE, wall + side * 0.52, x - dir * 32., 32.54, 23.21, 10.12, 0.32, 0xd4d2ca);
            shell(Mat::BASE, wall, x - dir * 26.68, 44.32, 27.64, 4.34, 8.1, 0xc5c6c4);
            for y in [13.7, 17.37, 20.51, 24.77] {
                shell(Mat::BASE, wall, x, y, span - 4., 0.73, 3.12, 0xc7c8c5);
                shell(Mat::STEEL, wall + side * 1.52, x, y + 0.23, span - 4., 0.08, 0.21, 0x797d7d);
            }
        } else {
            for k in [-1., 1.] {
                let offset = x + dir * (if k == 1. { 59. } else { -57. });
                shell(Mat::BASE, upper + side * 1.3, offset, 35.14, 18.64, 8.31, 2.19, 0xc1c4c2);
                for i in js::upto(0., 6., 1.) {
                    shell(Mat::STEEL, upper + side * 2.48, offset, 32.4 + i * 0.96, 16., 0.33, 0.26, 0x797f84);
                }
            }
        }
        let sign = mid + side * 77.6;
        let q = x + dir * 37.;
        shell(Mat::BASE, sign, q, 47.57, 26.3, 10.19, 2.18, 0x47494c);
        if let Some(mall) = labels.mall {
            b.face(
                mall,
                sign + side * 1.9,
                q,
                47.57,
                26.05,
                10.12,
                if side == 1. { PI } else { 0. },
                WHITE,
                0.,
            );
        }
    }
    // East rotunda and west enclosed link bridge.
    let east = x - dir * 87.;
    if !WEB_LOOK {
        // Straight like the walls. The rotunda is 13 m before the middle of the platforms.
        let level = |_: f64| 0.;
        let face = StreetFace::new(b, mid - 13.3 * dir, x - dir * 83., -dir, &level).straight(mid);
        yongsan_front(&face, 8.22 - face.level);
    }
    if WEB_LOOK {
        b.pole(Mat::STEEL, mid - 57. * dir, east, 18.85, 15.86, 38.4, 0x38556a);
        for i in js::through(0., 9., 1.) {
            b.pole(Mat::PAINT, mid - 57. * dir, east, i * 4.23, 16.09, 0.35, 0xbebfbc);
        }
        b.pole(Mat::BASE, mid - 57. * dir, east, 38.68, 16.4, 1.64, 0xcdcece);
        b.pole(Mat::PAINT, mid - 57. * dir, east, 32.78, 16.23, 8.03, 0xeaa42d);
        if let Some(store) = labels.store {
            b.face(
                store,
                mid - 73.4 * dir,
                east,
                32.78,
                14.1,
                5.62,
                if dir > 0. { 0. } else { PI },
                WHITE,
                0.,
            );
        }
    }
    for k in [-1., 1.] {
        let off = x + k * 75.;
        for i in js::through(-7., 7., 1.) {
            shell(Mat::BASE, mid + i * 10., off, 43.61, 6.5, 2.4, 7., 0xc1c2bf);
            shell(Mat::STEEL, mid + i * 10., off, 44.86, 6.42, 0.113, 6.93, 0x727676);
        }
    }
    let d = mid - dir * 67.;
    let west = x + dir * 97.;
    b.box_(Mat::STEEL, d, west, 15.64, 34., 4.52, 6.48, 0x354e5f);
    for h in [13.33, 17.91] {
        b.box_(Mat::BASE, d, west, h, 34.15, 0.67, 6.76, 0xbcbdb7);
    }
    for j in js::through(-10., 10., 1.) {
        b.box_(Mat::BASE, d, west + 1.63 * j, 15.69, 0.106, 4.66, 6.68, 0x8c9495);
    }
    // The west service wing descends to the parking apron outside the
    // rail formation. Keep its lower bays clear of the enclosed footbridge.
    let service = origin + dir * 87.;
    let bottom = js::min_of([-95., 0., 95.].map(|t| {
        let d = mid + dir * t;
        rail_foot(c, d, service, c.surface_level(d) - b.frame(d).y - 0.8, 0., 0.)
    }));
    shell(Mat::CEMENT, mid, service, (bottom + 6.8) / 2., 15.7, 6.8 - bottom, 194., 0x787d7d);
    for y in [3.6, 10.2, 14.7, 18.6] {
        let u = origin + dir * 95.;
        shell(Mat::STEEL, mid + dir * 25., u, y, 0.5, 2.21, 141., 0x394853);
        shell(Mat::BASE, mid + dir * 25., u, y - 1.23, 0.93, 0.32, 142., 0xaeb3b3);
        for i in js::through(-20., 20., 1.) {
            shell(Mat::BASE, mid + dir * (25. + i * 3.46), u, y, 0.71, 2.27, 0.12, 0x939b9b);
        }
    }
    for t in [-61., -20., 22., 65.] {
        let wall = origin + dir * 93.1;
        shell(Mat::BASE, mid + dir * t, wall, 31.53, 0.98, 22.3, 2.45, 0xbabebc);
        shell(Mat::STEEL, mid + dir * t, wall, 28.1, 1.12, 1.36, 22., 0x60696c);
    }
    for off in [-54., 78.] {
        for i in js::through(-5., 5., 1.) {
            let col = origin + dir * off;
            b.box_(Mat::CEMENT, mid + i * 17., col, 2.7, 1.73, 8.43, 1.63, 0x818380);
            b.box_(Mat::CEMENT, mid + i * 17., col, 5.82, 3.31, 0.94, 2.95, 0xa09f9c);
        }
    }
}
/// Platforms under a concourse slab have a finished ceiling instead.
const COVERED_STOPS: [&str; 6] = ["청량리", "왕십리", "백마", "덕소", "도농", "죽전"];
// Bosan north end and continuous roof light. See the photo references in openStation.ts.
fn bosan_shed(b: &Batch, st: &Platform, lo: f64, hi: f64, a: f64, z: f64, f: f64) {
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let beam = survey.beam.unwrap_or(0xdedacd);
    let tile = survey.tile.unwrap_or(0xdcd9c7);
    let center = (lo + hi) / 2.;
    let r = (hi - lo) / 2.;
    let n = js::ceil((z - a) / 5.3);
    for s in [-1., 1.] {
        let x = |u: f64| center + s * u;
        let wall = x(r);
        let q = x(r - 0.16);
        let ceiling = platform_details(&b.course.line.code, &st.stop.code, -s * b.course.dir).ceiling;
        b.sweep(Mat::BASE, a, z, &[P(wall, -1.3), P(wall, 3.94), P(q, 3.94), P(q, f)], tile, 1., 3.2);
        b.sweep(Mat::GLASS, a, z, &[P(wall, 3.94), P(wall, 4.81)], 0x9fbbcc, 1., 3.2);
        b.sweep(Mat::STEEL, a, z, &[P(wall, 4.81), P(wall, 5.75)], 0x555956, 1., 3.2);
        for y in [f + 0.24, 3.94, 4.81] {
            b.sweep(Mat::IRON, a, z, &[P(q - s * 0.02, y - 0.05), P(q - s * 0.02, y + 0.05)], 0x6d756e, 1., 3.2);
        }
        let roof = [(0., 7.82), (1.75, 7.69), (5.3, 6.98), (r, 5.75)];
        for i in 1..roof.len() {
            let (u, y) = roof[i - 1];
            let (v, h) = roof[i];
            if i == 1 {
                // Green panes in a grid along the ridge (#4610, #30111), bright from below.
                b.sweep(Mat::BASE, a, z, &[P(x(u), y), P(x(v), h)], 0x7fd9bb, 1., 3.2);
                b.sweep(Mat::BASE, a, z, &[P3(x(v), h - 0.02, 3.4), P3(x(u), y - 0.02, 3.4)], 0x8fe0c6, 1., 6.);
                for t in [0.02, 0.36, 0.7] {
                    let low = y + (h - y) * t - 0.07;
                    b.sweep(Mat::IRON, a, z, &[P(x(v * t - 0.02), low), P(x(v * t + 0.02), low)], 0xe6ebe6, 1., 3.2);
                }
                for d in js::upto(a + 1.32, z, 1.32) {
                    b.box_(Mat::IRON, d, x(v / 2.), (y + h) / 2. - 0.05, v, 0.05, 0.05, 0xe6ebe6);
                }
            } else {
                let top = [P(x(u), y), P(x(v), h)];
                b.sweep(open_concrete::sheet(b, &top), a, z, &top, 0x8b9089, 1., 3.2);
            }
            if let (Some(ceiling), true) = (ceiling, i > 1) {
                b.sweep(Mat::BASE, a, z, &[P(x(u), y - LINING), P(x(v), h - LINING)], ceiling, 1., 3.2);
            }
            b.sweep(Mat::IRON, a, z, &[P(x(v), h), P(x(v), h - 0.16), P(x(v - 0.08), h - 0.16), P(x(v - 0.08), h)], beam, 1., 3.2);
            for j in js::through(0., n, 1.) {
                let d = a + (z - a) * j / n;
                b.rod(Mat::IRON, b.coord(d, x(u), y - 0.17), b.coord(d, x(v), h - 0.17), 0.103, beam, 0.26);
            }
        }
        for j in js::through(0., n, 1.) {
            let d = a + (z - a) * j / n;
            if survey.round.unwrap_or_default() {
                b.pole(Mat::IRON, d, q, (f + 5.75) / 2., 0.12, 5.75 - f, survey.post_color.unwrap_or(beam));
            } else {
                b.box_(Mat::IRON, d, q, (f + 5.75) / 2., 0.23, 5.75 - f, 0.22, survey.post_color.unwrap_or(beam));
            }
            b.rod(Mat::IRON, b.coord(d, q, 4.78), b.coord(d, x(r - 1.24), 5.92), 0.092, beam, 0.17);
            b.box_(Mat::STEEL, d, x(5.3), 6.05, 0.04, 1.53, 0.04, 0x515657);
            b.pole(Mat::LAMP, d, x(5.3), 5.28, 0.16, 0.082, 0xfff4dd);
        }
        let width = r - 4.85;
        for end in [a, z] {
            let d = end + if end == a { 0.24 } else { -0.24 };
            b.box_(Mat::BASE, d, x(r - width / 2.), (f + 5.75) / 2., width, 5.75 - f, 0.15, tile);
            for j in js::upto(0., 12., 1.) {
                let h = 1.31 * (1. - (j + 0.5) / 12.);
                b.box_(Mat::BASE, d, x(4.85 + width * (j + 0.5) / 12.), 5.75 + h / 2., width / 12., h, 0.15, tile);
            }
            b.rod(Mat::IRON, b.coord(d, x(4.85), 5.69), b.coord(d, x(4.85), 7.01), 0.088, beam, 0.16);
            for y in js::upto(f + 0.63, 5.75, 0.66) {
                b.box_(Mat::STEEL, d, x(r - width / 2.), y, width, 0.015, 0.161, 0x777c76);
            }
        }
    }
}

// Shinbundang D19 in docs/seoul-station-survey.md. Gwanggyo has cross
// ties below a wide central light. Estimated bays.
#[allow(clippy::too_many_arguments)]
fn glazed_shed(b: &Batch, a: f64, z: f64, lo: f64, hi: f64, steel: u32, panel: u32) {
    let n = ((z - a) / 3.08).ceil() as usize;
    let pitch = (z - a) / n as f64;
    let x = |i: f64| lo + (hi - lo) * i / 16.;
    let height = |i: f64| 5.95 + 2.68 * (1. - (i / 8. - 1.).powi(2));
    for i in 0..16 {
        let u = x(i as f64);
        let v = x(i as f64 + 1.);
        let h = height(i as f64);
        let k = height(i as f64 + 1.);
        let glass = (i as f64 - 7.5).abs() < 3.;
        let top = [P(u, h), P(v, k)];
        b.sweep(if glass { Mat::GLASS } else { open_concrete::sheet(b, &top) }, a, z, &top, if glass { 0xdbe8ec } else { panel }, 1., 3.2);
        b.sweep(Mat::IRON, a, z, &[P(u - 0.029, h), P(u - 0.029, h - 0.081), P(u + 0.029, h - 0.081), P(u + 0.029, h)], steel, 1., 3.2);
        for j in 0..=n {
            let d = a + j as f64 * pitch;
            b.rod(Mat::IRON, b.coord(d, u, h - 0.127), b.coord(d, v, k - 0.127), 0.086, steel, 0.14);
        }
    }
    for j in (0..n).step_by(4) {
        for side in [-1., 1.] {
            b.rod(Mat::IRON, b.coord(a + j as f64 * pitch, x(8. + 3. * side), height(11.) - 0.23),
                b.coord(a + (j + 1) as f64 * pitch, x(8. - 3. * side), height(11.) - 0.23), 0.048, steel, 0.055);
        }
    }
}

// Curved rafters and longitudinal purlins follow each platform's curvature.
// Seongsu has a central roof light, Gojan has green translucent outer spans.
/// Observed ceiling colours hang just below the outer skin.
const LINING: f64 = 0.035;
#[derive(Clone, Copy, PartialEq)]
enum Glazed {
    None,
    /// The middle and both edges.
    Full,
    /// Glass over the tracks only, as at Galmae (18828, 5041).
    Ridge,
}
#[allow(clippy::too_many_arguments)]
fn curved_canopy(b: &Batch, a: f64, z: f64, lo: f64, hi: f64, y: f64, rise: f64, steel: u32, glazed: Glazed, ceiling: Option<u32>) {
    let n = 14.;
    let height = |i: f64| y + rise * (1. - js::pow(2. * i / n - 1., 2.));
    let width = (hi - lo) / n;
    for i in js::upto(0., n, 1.) {
        let x = lo + i * width;
        let h = height(i);
        let next = height(i + 1.);
        let middle = js::abs(i + 0.5 - n / 2.);
        let light = match glazed {
            Glazed::None => false,
            Glazed::Full => middle < 2. || i <= 1. || i >= n - 2.,
            Glazed::Ridge => middle < 1.,
        };
        let top = [P(x, h), P(x + width, next)];
        b.sweep(
            if light { Mat::GLASS } else { open_concrete::sheet(b, &top) },
            a,
            z,
            &top,
            if light { 0xe9e6d8 } else { 0x747b7a },
            1.,
            3.2,
        );
        if let (Some(ceiling), false) = (ceiling, light) {
            b.sweep(Mat::BASE, a, z, &[P(x, h - LINING), P(x + width, next - LINING)], ceiling, 1., 3.2);
        }
        b.sweep(
            Mat::IRON,
            a,
            z,
            &[P(x, h - 0.12), P(x + 0.071, h - 0.12), P(x + 0.071, h + 0.03), P(x, h + 0.03)],
            steel,
            1.,
            3.2,
        );
        for d in js::upto(a, z, if glazed == Glazed::None { 6.24 } else { 3.12 }) {
            b.rod(
                Mat::IRON,
                b.coord(d, x, h - 0.154),
                b.coord(d, x + width, next - 0.154),
                0.073,
                steel,
                0.142,
            );
        }
    }
    for x in [lo, hi] {
        b.sweep(Mat::BASE, a, z, &[P(x, y - 0.31), P(x, y + 0.12)], steel, 1., 3.2);
    }
}
// Seongsu is an enclosed train shed over four tracks and two islands.
// Outside walls turn up into the roof. The middle skylight is above the
// track pair rather than a narrow lean-to over each passenger platform.
fn green_shed(b: &Batch, st: &Platform, lo: f64, hi: f64, f: f64) {
    let a = st.d - st.half;
    let z = st.d + st.half;
    let c = (lo + hi) / 2.;
    let r = (hi - lo) / 2. + 0.39;
    let survey = station_survey(&b.course.line.code, &st.stop.code);
    let frame = survey.beam.unwrap_or(0x306943);
    let metal = 0xbac0bc;
    let glass = 0xc6d6d4;
    let peak = 9.23;
    let slit = 2.47;
    let n = js::ceil((z - a) / 5.36);
    let pitch = (z - a) / n;
    // Curved clerestories and a second skylight above each outside track.
    let mut shape = vec![
        (0., peak),
        (slit, peak - 0.29),
        (r * 0.59, 7.64),
        (r * 0.78, 7.42),
        (r - 1.88, 6.975),
        (r - 1.88, 6.56),
    ];
    for i in js::through(1., 6., 1.) {
        let t = PI * 0.5 * i / 6.;
        shape.push((r - 1.88 + 1.88 * js::sin(t), 5.095 + 1.88 * js::cos(t)));
    }
    for k in [-1., 1.] {
        let wall = c + k * r;
        let top = shape[shape.len() - 1].1;
        let side = |q: f64| c + k * q;
        let detail = platform_details(&b.course.line.code, &st.stop.code, 0.);
        let ceiling = detail.ceiling.or(survey.ceiling);
        for j in 1..shape.len() {
            let (u, y) = shape[j - 1];
            let (v, h) = shape[j];
            let x = side(u);
            let xx = side(v);
            let light = j == 1 || j >= 4;
            let panel = if light { 0xdfe3cf } else { 0x6d7475 };
            let skin = [P(x, y), P(xx, h)];
            b.sweep(
                if light { Mat::GLASS } else { open_concrete::sheet(b, &skin) },
                a,
                z,
                &skin,
                panel,
                1.,
                3.2,
            );
            if let (Some(ceiling), false) = (ceiling, light) {
                b.sweep(Mat::BASE, a, z, &[P(x, y - LINING), P(xx, h - LINING)], ceiling, 1., 3.2);
            }
            b.sweep(
                Mat::IRON,
                a,
                z,
                &[
                    P(xx, h + 0.044),
                    P(xx, h - 0.12),
                    P(xx - k * 0.073, h - 0.12),
                    P(xx - k * 0.073, h + 0.046),
                ],
                frame,
                1.,
                3.2,
            );
            if light && j == 1 {
                for d in [a, z] {
                    b.box_(Mat::IRON, d, (x + xx) / 2., y - 0.28, slit, 0.124, 0.272, metal);
                }
                b.sweep(Mat::LAMP, a, z, &[P(x, y - 0.06), P(x + k * 0.153, y - 0.076)], 0xdde8df, 1., 3.2);
            }
            for i in js::through(0., n, 1.) {
                let d = a + i * pitch;
                b.rod(Mat::IRON, b.coord(d, x, y - 0.11), b.coord(d, xx, h - 0.11), 0.085, frame, 0.198);
                if !light {
                    b.rod(Mat::BASE, b.coord(d, x, y - 0.37), b.coord(d, xx, h - 0.37), 0.065, 0x485453, 0.147);
                    b.rod(Mat::BASE, b.coord(d, xx, h - 0.37), b.coord(d, xx, h - 0.14), 0.077, frame, 0.216);
                } else if i < n {
                    for p in [1. / 3., 2. / 3.] {
                        let dd = d + p * pitch;
                        b.rod(
                            Mat::BASE,
                            b.coord(dd, x, y - 0.033),
                            b.coord(dd, xx, h - 0.033),
                            0.038,
                            metal,
                            0.072,
                        );
                    }
                }
            }
        }
        // Brown brick, a window band and cream panels, split by green rails.
        let sill = f + 1.12;
        let head = f + 2.5;
        let x = wall - k * 0.146;
        b.sweep(Mat::BASE, a, z, &[P(wall, -1.23), P(wall, sill), P(x, sill)], 0x8f6a51, 1., 3.2);
        b.sweep(finish(&b.kit, Tile::Brick), a, z, &[P(x, -1.23), P(x, sill)], 0xa9714c, Tile::Brick.repeat(), 3.2);
        b.sweep(Mat::GLASS, a, z, &[P(wall, sill), P(wall, head)], glass, 1., 3.2);
        b.sweep(Mat::BASE, a, z, &[P(wall - k * 0.05, head), P(wall - k * 0.05, top)], 0xe6e3d0, 1., 3.2);
        for (y, h) in [(sill, 0.05), (f + 1.72, 0.075), (head, 0.055), ((head + top) / 2., 0.09), (top - 0.06, 0.055)] {
            let rail = [P(wall - k * 0.1, y - h), P(wall - k * 0.1, y + h), P(wall + k * 0.055, y + h)];
            b.sweep(Mat::STEEL, a, z, &rail, frame, 1., 3.2);
        }
        for i in js::through(0., n, 1.) {
            let d = a + i * pitch;
            b.box_(Mat::IRON, d, wall, (top - 1.21) / 2., 0.258, top + 1.23, 0.215, frame);
            if i < n {
                for j in js::upto(1., 4., 1.) {
                    let at = d + j * pitch / 4.;
                    b.box_(Mat::BASE, at, wall, (head + sill) / 2., 0.085, head - sill, 0.068, metal);
                    b.box_(Mat::BASE, at, wall - k * 0.055, (head + top) / 2., 0.014, top - head, 0.022, 0x9d9b8b);
                }
            }
        }
        for d in [a, z] {
            let end = if d == a { -1. } else { 1. };
            for j in 1..shape.len() {
                let (x, y) = shape[j - 1];
                let (xx, h) = shape[j];
                b.rod(
                    Mat::IRON,
                    b.coord(d, side(x), y - 0.085),
                    b.coord(d, side(xx), h - 0.085),
                    0.227,
                    frame,
                    0.302,
                );
                b.rod(
                    Mat::BASE,
                    b.coord(d + end * 0.15, side(x), y + 0.089),
                    b.coord(d + end * 0.15, side(xx), h + 0.089),
                    0.056,
                    survey.fascia.unwrap_or(0xd9dedb),
                    0.108,
                );
            }
        }
        // Lower concourse and the fascia under the platform edge.
        b.sweep(
            Mat::CEMENT,
            a,
            z,
            &[P(wall, -0.91), P(wall, -1.48), P(wall - k * 0.75, -1.48)],
            0x888a88,
            1.85,
            3.2,
        );
        let length = 69.;
        b.sweep(
            Mat::BASE,
            st.d - length,
            st.d + length,
            &[P(wall - k * 0.22, -1.48), P(wall - k * 0.22, -4.93), P(c, -4.93)],
            0xc4c1b4,
            1.,
            3.2,
        );
        b.sweep(
            Mat::STEEL,
            st.d - length,
            st.d + length,
            &[P(wall, -2.09), P(wall, -3.88)],
            0x486068,
            1.,
            3.2,
        );
        for j in js::through(-length, length, 1.73) {
            b.box_(Mat::BASE, st.d + j, wall, -2.98, 0.088, 1.83, 0.075, metal);
        }
    }
    // Registration hangers need a solid longitudinal bearer under the
    // ridge, including when the roof ribs and the wire spans are out of phase.
    let (gap, siding) = (gap_at(&b.course, st.d), siding_at(&b.course, st.d));
    for x in [0., gap, siding, gap - siding] {
        let y = green_roof_height(lo, hi, x);
        b.sweep(
            Mat::STEEL,
            a,
            z,
            &[
                P(x - 0.105, y + 0.044),
                P(x - 0.105, y - 0.088),
                P(x + 0.105, y - 0.088),
                P(x + 0.105, y + 0.044),
            ],
            frame,
            1.,
            3.2,
        );
        let u = js::abs(x - c);
        let j = shape.iter().position(|p| p.0 >= u).unwrap();
        let (l, lh) = shape[j - 1];
        let (h, hh) = shape[j];
        let surface = lh + (hh - lh) * (u - l) / (h - l) - 0.09;
        for i in js::through(0., n, 1.) {
            let d = a + i * pitch;
            b.box_(Mat::STEEL, d, x, (y + surface) / 2., 0.073, surface - y, 0.093, frame);
        }
    }
}
fn green_roof_height(lo: f64, hi: f64, x: f64) -> f64 {
    if js::abs(x - (lo + hi) / 2.) > 8. { 6.64 } else { 8.31 }
}
/// 문형의 바깥 기둥이 설 자리. 승강장 바로 뒤에 측선이 붙어 있으면 `support`가 기둥을 가장 가까운 빈자리로 옮기는데, 그
/// 자리가 승강장 가운데로 내려가는 계단 속일 때가 있다(광운대의 망우선 승강장과 측선 425374187). 그때는 `side` 쪽 바깥에서
/// 측선 너머의 첫 빈자리를 고르고, 빔이 측선을 건넌다. 그 자리에 실제로 기둥이 서는지는 확인하지 못한 추정이다.
pub(super) fn off_stairs(c: &Course, st: &Platform, d: f64, x: f64, side: f64) -> f64 {
    /// `support`가 빈자리를 찾는 걸음과, 찾는 거리.
    const STEP: f64 = 0.25;
    const REACH: f64 = 40.;
    /// 기초의 반너비와 여유.
    const ROOM: f64 = 0.45;
    if WEB_LOOK || !on_siding(c, d, x) {
        return x;
    }
    let first = |way: f64, free: &dyn Fn(f64) -> bool| js::through(1., REACH, 1.).map(|k| x + way * k * STEP).find(|at| free(*at));
    let inner = first(-side, &|at| !on_siding(c, d, at));
    if !inner.is_some_and(|at| in_stairs(c, st, d, at, ROOM)) {
        return x;
    }
    first(side, &|at| !on_siding(c, d, at) && road_beside(c, d, at).is_none() && mains_beside(c, d, at).is_none()).unwrap_or(x)
}
pub(super) fn catenary(b: &Batch, st: &Platform, left: f64, right: f64, hub: bool, arch: bool, dome: Option<&SuinRoof>) {
    catenary_beside(b, st, left, right, hub, arch, dome, &|_| vec![])
}
/// `flights`: middles of the stairs that climb through the height of a portal.
#[allow(clippy::too_many_arguments)]
pub(super) fn catenary_beside(
    b: &Batch, st: &Platform, left: f64, right: f64, hub: bool, arch: bool, dome: Option<&SuinRoof>, flights: &dyn Fn(f64) -> Vec<f64>,
) {
    let c = &*b.course;
    let h = c.line.train.wire;
    if !js::truthy(h) {
        return;
    }
    let a = platform_end(c, st, -1.);
    let z = platform_end(c, st, 1.);
    let approach = hub && c.track.han.is_some();
    let kh = c.line.code == "Kh";
    let shed = line_shed(c, st);
    let reach = (right - left) / 2.;
    supports_on(
        c,
        if approach { st.d - 174. } else { a },
        if approach { st.d + 174. } else { z },
        |d, _| {
            if c.line.code == "K9" && st.stop.code == "901" && (d - st.d) * c.dir < -70. {
                return;
            }
            let gap = gap_at(c, d);
            let siding = siding_at(c, d);
            let han = han_layout(c, d);
            let mut roads = if let Some(han) = han {
                // The first two sidings are the roads of the Gyeongui–Jungang Line, which hangs its
                // own wires at its own level. An arm from here would reach down before its trains.
                let siding = han_siding(c, d);
                [&han.positions[..], if hub && jungang_apart(c) { &siding[2..] } else { &siding[..] }].concat()
            } else if js::truthy(siding) {
                vec![0., gap, siding, gap - siding]
            } else {
                // The loop of the trains back alone, at Mangu.
                let far = far_siding_at(c, d);
                if js::abs(far - gap) > 0.01 { vec![0., gap, far] } else { vec![0., gap] }
            };
            if kh && st.stop.code == "K420" {
                roads.push(if c.dir > 0. { -yeoju_side(c, d, -1.) } else { gap + yeoju_side(c, d, 1.) });
            }
            if let Some(face) = far_face(c, st) {
                roads.push(face.x - face.s * st.edge);
            }
            if st.stop.name == "한대앞" {
                let outer = hanyang_outer(c, d);
                roads.extend([outer - hanyang_side(c, d, -1.), gap - outer + hanyang_side(c, d, 1.)]);
            }
            if gyeongwon_station(c, st) {
                roads.extend(gyeongwon_extra(c, d));
            }
            // On the shared map the model of Line 1 hangs those of the yard.
            if hub && c.line.code.starts_with("Kc") && !yields_hall(c, &st.stop.name, b.part) {
                roads.extend(yard_roads(gap / 2. + 32. * c.dir, c.dir));
            }
            let span = |roads: &[f64]| {
                [js::min(left, js::min_of(roads.iter().copied()) - 2.61), js::max(right, js::max_of(roads.iter().copied()) + 2.61)]
            };
            // Carry the portal over a neighbouring track that would graze its
            // mast, as with refuge track No. 3 outside the platform at Sangbong.
            let foot = span(&roads);
            // A road at a level of its own has its own wires. The beam ends short of it.
            const LEVEL: f64 = 0.4;
            const SHORT: f64 = 2.4;
            let mut apart = vec![];
            for road in neighbour_roads(c, d - 0.1, d + 0.1) {
                let x = road.axis(c, d);
                if foot.iter().any(|q| js::abs(q - x) < 2.4) {
                    if js::abs(road.rise(c, d)) > LEVEL { apart.push(x) } else { roads.push(x) }
                }
            }
            let [mut min, mut max] = span(&roads);
            for x in apart {
                if x > (min + max) / 2. { max = js::min(max, x - SHORT) } else { min = js::max(min, x + SHORT) }
            }
            let slab = suin_slab(c, st, d);
            let vault = if deck_hall(c, st) {
                deck_soffit(c, st)
            } else if konkuk(c, st) {
                7.38
            } else if c.line.code == "K2" && (st.stop.code == "237" || elevated(c, st).is_some()) {
                6.85
            } else if st.stop.code == "209" {
                6.57
            } else if st.stop.code == "K116" {
                6.89
            } else if st.stop.code == "K115" {
                8.21
            } else if super::stations::gyeongui_rooms::under_hall(c, st, d) {
                6.46
            } else if sinchon_hall(&c.line.code, &st.stop.code) {
                7.9
            } else if hannam_station(&c.line.code, &st.stop.code) {
                HANNAM_HANGER
            } else if sindun_hall(c, st, d) {
                6.52
            } else if under_deck_hall(c, st, d) {
                6.46
            } else if js::truthy(slab) {
                slab
            } else if kh {
                hall_height(st, d)
            } else if st.stop.name == "한대앞" && js::abs(d - st.d) < 8. {
                6.65
            } else {
                0.
            };
            if !hub && !arch && !js::truthy(vault) && dome.is_none() {
                // At Cheonmasan the masts stand behind the panelled walls (636).
                let out = if c.line.code.starts_with("Kf") && st.stop.code == "P129" { 0.75 } else { 0. };
                let (min, max) = (off_stairs(c, st, d, min - out, -1.), off_stairs(c, st, d, max + out, 1.));
                match flights(d) {
                    stairs if stairs.is_empty() => support(b, d, &roads, min, max),
                    stairs => support_beside(b, d, &roads, min, max, &stairs, FLIGHT_ROOM),
                }
                return;
            }
            if seongsu_roofed(c, st) && low_canopy(st, d).is_some() {
                // Portals stand over the platforms beyond the roof (19852).
                support(b, d, &roads, min, max);
                return;
            }
            let top = 6.32;
            // A roof-mounted suspension has no separate mast. Its channel is
            // supported off the concourse slab or hung from the curved rafters.
            let galmae = c.line.code.starts_with("Kf") && st.stop.code == "P123";
            let bosan = c.line.code.starts_with("K1") && st.stop.code == "102";
            let skylight = c.line.code == "Kg" && st.stop.code == "D19" || c.line.code == "Ke" && matches!(&*st.stop.code, "A07" | "A08");
            // At Hanyang the stairs to the concourse come up through this height.
            let stairwell = st.stop.code == "209" && js::abs(d - st.d - 2.) < 5.5;
            let dobong = c.line.code == "K7" && st.stop.code == "710";
            let inset = if stairwell { 4.3 } else if dobong { dobongsan_inset(top, min, max) } else if let Some(shed) = shed { shed_inset(shed, reach, top) + js::max(0., left - min) } else if skylight { ((max - min) * 0.085).min(2.26) } else if bosan { 5.1 } else if sindun(c, st) { 5. } else if konkuk(c, st) || c.line.code == "K2" && st.stop.code == "237" { 4. } else if elevated(c, st).is_some() { 4.3 } else if galmae { 2.4 } else if hannam_station(&c.line.code, &st.stop.code) { HANNAM_INSET } else { 0. };
            // Island canopies lie between the tracks under these halls.
            // At Wangsimni the stairs to the concourse come up between the tracks.
            let wang = st.stop.code == "K116" && js::abs(d - st.d) < 10.;
            // At Gwanggyo they come up beside the tracks, under the ticket hall.
            let under_hall = c.line.code == "Kg" && st.stop.code == "D19" && d - a < 14.26;
            if js::truthy(slab) || under_deck_hall(c, st, d) || wang || under_hall && !WEB_LOOK || super::stations::gyeongui_rooms::under_hall(c, st, d) {
                for &x in &roads {
                    b.box_(Mat::STEEL, d, x, top, 3., 0.123, 0.32, 0x797f81);
                }
            } else if dome.is_none() {
                b.box_(Mat::STEEL, d, (min + max) / 2., top, max - min - 2. * inset, 0.123, 0.32, 0x797f81);
            }
            let soffit = if under_hall { 6.46 } else if hub { yongsan_ceiling((d - st.d) * c.dir) } else { 0. };
            let mut seen: Vec<f64> = vec![];
            // 월곶(52917), 소래포구(27797), 호구포(377), 원인재(27861), 산본(19357), 수리산(556), 영종(44844), 광교(46511)에서는 두 선로가
            // 가운데에 내린 기둥 하나에 매달린다.
            let shared = if matches!(&*st.stop.name, "월곶" | "소래포구" | "호구포" | "원인재" | "산본" | "수리산" | "영종" | "광교") {
                let mut sorted = roads.clone();
                js::sort_by(&mut sorted, |p, q| p - q);
                drop_pairs(&sorted)
            } else {
                vec![]
            };
            for road in roads {
                if seen.contains(&road) {
                    continue;
                }
                seen.push(road);
                let pair = shared.iter().find(|p| p.contains(&road)).copied();
                if pair.is_some_and(|p| p[0] != road) {
                    continue;
                }
                let x = pair.map_or(road, |[p, q]| (p + q) / 2.);
                let t = if galmae {
                    2. * (x - left - 0.83) / (right - left - 1.66) - 1.
                } else {
                    2. * (x - min) / (max - min) - 1.
                };
                let hanger = if let Some(dome) = dome {
                    dome.at(x) - 0.25
                } else if let Some(shed) = shed.filter(|_| !under_deck_hall(c, st, d)) {
                    shed_height(shed, reach, js::abs(x - (left + right) / 2.)) - 0.1
                } else {
                    js::or(js::or(vault, soffit), if bosan {
                        7.55
                    } else if dobong {
                        dobongsan_chord(x, min, max)
                    } else if st.stop.name == "성수" {
                        if seongsu_roofed(c, st) { seongsu_height(c, st, left, right, x) - 0.25 } else { green_roof_height(left, right, x) }
                    } else {
                        js::max(top + 0.1, 5.95 + 2.68 * (1. - t * t))
                    })
                };
                if bosan && station_survey(&c.line.code, &st.stop.code).brace.unwrap_or_default() {
                    for k in [-1., 1.] {
                        b.rod(Mat::STEEL, b.coord(d, x, top + 0.09), b.coord(d, x + k * 1.28, 7.34), 0.046, 0x47514f, 0.079);
                    }
                }
                b.box_(Mat::BASE, d, x, (top + hanger) / 2., 0.09, hanger - top, 0.12, 0x757f7f);
                b.box_(Mat::STEEL, d, x, top + 0.093, 0.52, 0.086, 0.37, 0x8b9294);
                if let Some([p, q]) = pair {
                    b.box_(Mat::STEEL, d, x, top, 1.5, 0.11, 0.3, 0x797f81);
                    double_cantilever(b, d, p, q, top);
                } else {
                    suspension(b, d, x, if x < (min + max) / 2. { -1. } else { 1. }, top, None);
                }
            }
        },
    );
}
// Approximated views across the station yard from Gyeongui–Jungang.
// The Line 1 route builds these running tracks in the Han approach instead.
// Distances of the OSM rails from the middle of the pair, less 32 m.
fn yard_roads(x: f64, dir: f64) -> [f64; 12] {
    [-16.4, -11.1, -0.1, 4.8, 18.9, 22.9, 38., 41.6, 54.4, 58.6, 62.9, 78.7].map(|q| x + dir * q)
}
fn station_yard(b: &Batch, st: &Platform, x: f64) {
    let a = st.d - 137.;
    let z = st.d + 137.;
    let roads = yard_roads(x, b.course.dir);
    let lo = js::min_of(roads) - 2.;
    let hi = js::max_of(roads) + 2.;
    b.sweep(
        Mat::STONE,
        a,
        z,
        &[P(lo, -8.), P(lo, -0.58), P(hi, -0.58), P(hi, -8.)],
        0x80756c,
        2.,
        3.2,
    );
    supports_on(&b.course, a, z, |d, _| {
        if js::abs(d - st.d) > st.half {
            support(
                b,
                d,
                &roads,
                js::min(lo - 0.65, -2.65),
                js::max(hi + 0.65, gap_at(&b.course, d) + 2.65),
            );
        }
    });
    for q in roads {
        b.sweep(
            Mat::STONE,
            a,
            z,
            &[
                P3(q - 1.92, -0.49, 0.5),
                P(q - 1.24, -0.26),
                P(q + 1.24, -0.26),
                P3(q + 1.92, -0.49, 0.5),
            ],
            0xb9b5a6,
            1.73,
            3.2,
        );
        for s in [-1., 1.] {
            let u = q + s * 0.751;
            b.sweep(
                Mat::STEEL,
                a,
                z,
                &[P(u - 0.047, -0.18), P(u - 0.037, 0.), P(u + 0.037, 0.), P(u + 0.047, -0.18)],
                0x7f6053,
                1.,
                3.2,
            );
            b.box_(Mat::BASE, st.d + s * 136., q, 0.29, 1.87, 0.92, 0.57, 0x524842);
            b.box_(Mat::PAINT, st.d + s * 135.68, q, 0.52, 1.96, 0.24, 0.17, 0xb9772e);
        }
        for d in js::upto(a, z, 0.72) {
            b.box_(Mat::SLEEPER, d, q, -0.212, 2.24, 0.11, 0.23, 0x817b76);
        }
        aerial(b, a, z, &|_| q);
    }
}
// OSM ways 299211048–52, 380135991 and 624851885. The disused sixth
// face has a fence instead of a second row of screen doors.
// No. 5 and the retired No. 6 share an island with a step down behind
// the fence. The split is estimated from the trackside photographs.
const FIFTH_WIDTH: f64 = 5.42;
pub fn noryangjin_aprons(c: &Course, st: &Platform) -> Vec<Apron> {
    let p = han_layout(c, st.d).unwrap().positions;
    let dir = c.dir;
    let e = st.edge;
    let span = |a: f64, b: f64, fence: f64| Apron {
        left: js::min(a, b),
        right: js::max(a, b),
        fence: fence * dir,
    };
    vec![
        span(p[0] - dir * 6.9, p[0] - dir * e, -1.),
        span(p[0] + dir * e, p[1] - dir * e, -1.),
        span(p[1] + dir * (4.6 + e), p[2] - dir * e, -1.),
        span(p[3] + dir * e, p[3] + dir * (e + FIFTH_WIDTH), 1.),
    ]
}
fn noryangjin_station(b: &Batch, st: &Platform, aprons: &[Apron], f: f64, labels: &Signs) {
    let c = &*b.course;
    let dir = c.dir;
    let at = |offset: f64| st.d + dir * offset;
    let zero = han_layout(c, st.d).unwrap().positions[2] + dir * 2.6;
    let x = |u: f64| zero + u * dir;
    let cream = 0xe0ded7;
    let slate = 0x818383;
    let trim = 0xa2a8a6;
    let grade = |t: f64| c.surface_level(at(t)) - c.frame(at(t)).y;
    let footing = |t: f64, u: f64, top: f64, width: f64, depth: f64| {
        let ground = grade(t) - 0.25;
        b.box_(Mat::CEMENT, at(t), x(u), (ground + top) / 2., width, top - ground, depth, 0xb7b5ae);
    };
    // 299211053: narrow passage at the Yongsan end, widening into the
    // ticket hall towards Noryangjin-ro. Chainages are relative to platform centre.
    let wing = |d: f64, q: f64, width: f64, length: f64, hollow: Option<&Hollow>| {
        let put = |key: Mat, d: f64, x: f64, y: f64, w: f64, h: f64, l: f64, color: u32| match hollow {
            Some(hollow) => hollow.box_(b, key, d, x, y, w, h, l, color),
            None => b.box_(key, d, x, y, w, h, l, color),
        };
        let m = at(d);
        let u = x(q);
        put(Mat::CEMENT, m, u, 7.12, width, 0.93, length, 0x99988f);
        put(Mat::BASE, m, u, 9.47, width, 3.91, length, cream);
        put(Mat::BASE, m, u, 11.38, width + 1.12, 0.18, length + 1.12, 0x7d8583);
        put(Mat::PAINT, m, u, 11.69, width + 1.37, 0.51, length + 1.37, 0xc1d5d1);
        for s in [-1., 1.] {
            let end = m + s * (length / 2. + 0.075);
            // The passage has a continuous pale spandrel and paired narrow
            // sashes under a dark transom (Noryangjin Station in 2018.jpg).
            put(Mat::BASE, end, u, 8.03, width, 0.96, 0.32, 0xd7d7d1);
            put(Mat::PAINT, end, u, 8.49, width, 0.088, 0.39, trim);
            put(Mat::BASE, end, u, 11.04, width + 0.23, 0.51, 0.33, cream);
            let n = js::ceil(width / 1.69);
            let pitch = (width - 0.46) / n;
            put(Mat::STEEL, end, u, 9.64, width - 0.42, 2.29, 0.18, 0x475457);
            put(Mat::STEEL, end, u, 10.38, width - 0.43, 0.068, 0.24, 0x373f42);
            for j in js::upto(0., n, 1.) {
                let q = u + (j + 0.5 - n / 2.) * pitch;
                put(
                    Mat::PAINT,
                    end + s * 0.099,
                    q - pitch / 4.,
                    9.44,
                    pitch * 0.5 - 0.063,
                    1.747,
                    0.036,
                    if j % 5. != 0. { 0x758487 } else { 0x879594 },
                );
                put(Mat::STEEL, end, q, 9.63, 0.057, 2.27, 0.252, 0x303b40);
                put(Mat::BASE, end, q - pitch * 0.5, 9.63, 0.062, 2.27, 0.252, 0x454e4f);
            }
        }
        for j in js::through(-1., 1., 1.) {
            put(Mat::BASE, m + j * (length / 2. - 0.16), u, 6.59, width, 0.28, 0.33, 0x595e62);
        }
    };
    // The stairs of the islands end at doors in the long passage.
    let mut passage = Hollow::new([at(-132.9), at(-125.95)], [x(-39.9), x(29.7)], 7.66);
    for apron in aprons {
        passage = passage.door(at(-125.7), (apron.left + apron.right) / 2., js::min(3.55, apron.right - apron.left - 1.56));
    }
    // The gates stand under the low ceiling behind it. The ticket hall beyond
    // a white beam is higher (photographs 19190 and 26847).
    const BEAM: f64 = -139.4;
    const HIGH: f64 = 3.5;
    let across = [x(-40.6), x(-10.5)];
    let low = passage.beside([at(BEAM), at(-132.9)], across, HEAD);
    let high = passage.beside([at(-155.7), at(BEAM)], across, HIGH);
    wing(-129.68, -5.12, 70.28, 7.99, Some(&passage));
    passage.room.finish(b);
    // The mapped ticket hall steps in along the edge of the tracks.
    wing(-144.55, -25.55, 30.62, 22.72, Some(&passage));
    low.finish(b);
    high.shell(b, HIGH);
    panels(b, &high, high.floor + HIGH);
    bands(b, &high, 6., at(-147.));
    b.box_(Mat::PAINT, at(BEAM), x(-25.55), high.floor + (HEAD + HIGH) / 2., 30.1, HIGH - HEAD, 0.4, 0xeceae4);
    for u in [-37., -14.] {
        column(b, at(BEAM), x(u), high.floor, HEAD, false);
    }
    GateRoom { gate: at(-137.), out: -dir, x: low.x, floor: low.floor, lanes: 6., blue: false }.build(b, st, labels);
    wing(-141.51, -9.48, 1.7, 16.35, None);
    wing(-134.5, -45.08, 10.17, 3.5, None);
    // End glazing visible from the former mainline platforms.
    b.box_(Mat::STEEL, at(-129.68), x(30.09), 9.64, 0.18, 2.29, 7.48, 0x475457);
    for i in js::through(-2., 2., 1.) {
        let d = at(-129.68 + i * 1.49);
        b.box_(Mat::PAINT, d - dir * 0.37, x(30.18), 9.44, 0.039, 1.75, 0.684, 0x758487);
        b.box_(Mat::STEEL, d, x(30.12), 9.64, 0.19, 2.27, 0.055, 0x373f42);
    }
    b.box_(Mat::STEEL, at(-129.68), x(30.12), 10.38, 0.21, 0.068, 7.48, 0x373f42);
    let flank = at(-144.55);
    b.box_(Mat::STEEL, flank, x(-10.19), 9.58, 0.15, 2.22, 21.8, 0x354749);
    b.box_(Mat::BASE, flank, x(-10.19), 8.03, 0.16, 0.96, 21.8, 0xd7d7d1);
    for j in js::through(-7., 7., 1.) {
        b.box_(
            Mat::PAINT,
            flank + j * 1.55,
            x(-10.09),
            9.58,
            0.07,
            2.29,
            if j % 4. != 0. { 0.069 } else { 0.23 },
            trim,
        );
    }
    for h in [8.43, 10.26] {
        b.box_(Mat::PAINT, flank, x(-10.09), h, 0.137, 0.115, 21.91, trim);
    }
    for v in [-152., -141.] {
        for u in [-31., -23., -10.78] {
            b.box_(Mat::CEMENT, at(v), x(u), 3.24, 0.76, 7.15, 0.78, 0xc6c6b9);
            b.box_(Mat::BASE, at(v), x(u), 6.33, 1.41, 0.48, 1.63, slate);
        }
    }
    b.box_(Mat::BASE, at(-127.65), x(-45.1), 11.61, 10.4, 0.35, 10.6, cream);
    for v in [-130.4, -123.2] {
        for u in [-42., -49.42] {
            footing(v, u, -0.68, 0.4, 0.42);
            b.box_(Mat::PAINT, at(v), x(u), 5.37, 0.266, 12.18, 0.29, trim);
        }
    }
    // South street frontage. This is the blue fascia above the public
    // stairs, distinct from the windows facing the running lines.
    let street = at(-126.2);
    let tower = at(-135.41);
    let lift = x(-49.7);
    footing(-135.41, -49.7, -0.76, 4.06, 3.71);
    footing(-126.2, -46.03, 0.01, 6.16, 13.52);
    // Stair heights follow the model's street level. The flight from the
    // entrance down to the street returns alongside the old footbridge.
    let flight = |t0: f64, t1: f64, u0: f64, u1: f64, y0: f64, y1: f64, w: f64| {
        let n = js::ceil(js::abs(y1 - y0) / 0.18);
        let step = js::abs(t1 - t0) / n;
        for i in js::upto(0., n, 1.) {
            let f = (i + 0.5) / n;
            let d = at(t0 + (t1 - t0) * f);
            let q = x(u0 + (u1 - u0) * f);
            let y = y0 + (y1 - y0) * f;
            b.box_(Mat::CEMENT, d, q, y - 0.16, w, 0.32, step + 0.03, 0xb8b8ae);
            b.box_(Mat::STEEL, d, q, y, w, 0.014, 0.045, 0x989c9c);
        }
        for k in [-1., 1.] {
            let a = x(u0 + k * w / 2.);
            let z = x(u1 + k * w / 2.);
            for h in [-0.32, 0.58, 1.04] {
                b.rod(
                    if h < 0. { Mat::BASE } else { Mat::STEEL },
                    b.coord(at(t0), a, y0 + h),
                    b.coord(at(t1), z, y1 + h),
                    if h < 0. { 0.24 } else { 0.04 },
                    if h < 0. { cream } else { slate },
                    if h < 0. { 0.16 } else { 0. },
                );
            }
            for i in js::through(0., 10., 1.) {
                b.pole(
                    Mat::STEEL,
                    at(t0 + (t1 - t0) * i / 10.),
                    a + (z - a) * i / 10.,
                    y0 + (y1 - y0) * i / 10. + 0.47,
                    0.036,
                    1.17,
                    slate,
                );
            }
        }
    };
    footing(-118.49, -46.5, 0., 5.16, 2.);
    flight(-117.5, -104.1, -46.5, -47.2, 0., grade(-104.1), 4.76);
    b.box_(Mat::STEEL, tower, lift, 5.41, 4.06, 12.62, 3.71, 0x306258);
    // Lightbox on the street face of the lift shaft, clear of the
    // track-facing passage. The entrance itself carries a separate strip.
    b.box_(Mat::PAINT, tower, lift, 12.69, 4.33, 2.14, 4.11, 0xe6e6de);
    if let Some(lift_name) = labels.lift_name {
        b.face(lift_name, tower, lift - dir * 2.182, 12.69, 3.49, 1.235, -dir * HALF, WHITE, 0.);
    }
    for o in [-1., 1.] {
        for i in [-1., 0., 1.] {
            b.box_(Mat::PAINT, tower + o * 1.89, lift + 1.96 * i, 5.45, 0.104, 12.53, 0.118, 0xd3d7d1);
            b.box_(Mat::PAINT, tower + 1.82 * i, lift + o * 2.062, 5.42, 0.081, 12.48, 0.117, 0xd3d7d1);
        }
    }
    for j in js::through(0., 6., 1.) {
        b.box_(Mat::STEEL, tower, lift, 0.16 + 1.86 * j, 4.227, 0.091, 3.847, 0xb3bfb8);
    }
    for k in [-1., 1.] {
        b.box_(
            Mat::PAINT,
            tower + dir * k * 0.62,
            lift - dir * 2.065,
            5.42,
            0.074,
            12.48,
            0.091,
            0xd3d7d1,
        );
        b.box_(
            Mat::LIGHT,
            tower + dir * k * 0.91,
            lift - dir * 2.042,
            8.59,
            0.21,
            4.79,
            0.018,
            0x457577,
        );
    }
    for j in js::upto(0., 40., 1.) {
        let d = street + dir * (6.72 - 0.328 * j);
        let h = 7.66 * (j + 1.) / 40.;
        b.box_(Mat::CEMENT, d, x(-46.03), h / 2., 6.16, h, 0.335, 0xb6b6ac);
        b.box_(Mat::STEEL, d + dir * 0.15, x(-46.03), h, 6.1, 0.012, 0.046, 0xb9bbae);
    }
    for k in [-1., 1.] {
        let u = x(-46.03 + k * 3.06);
        b.rod(
            Mat::BASE,
            b.coord(street + dir * 6.74, u, 0.53),
            b.coord(street - dir * 6.52, u, 8.21),
            0.584,
            0xe2e2d8,
            0.19,
        );
        b.rod(
            Mat::STEEL,
            b.coord(street + dir * 6.74, u, 1.18),
            b.coord(street - dir * 6.52, u, 8.86),
            0.043,
            0x6e7777,
            0.,
        );
    }
    let entrance = at(-132.44);
    b.box_(Mat::BASE, entrance, x(-46.03), 9.13, 6.09, 3.01, 0.9, 0x2f4248);
    for i in js::through(-2., 2., 1.) {
        let u = x(-46.03 + i * 1.16);
        b.box_(Mat::LIGHT, entrance + dir * 0.462, u, 9.05, 1.09, 2.61, 0.018, 0x567075);
        b.box_(Mat::STEEL, entrance + dir * 0.476, u + 0.58, 9.07, 0.069, 2.9, 0.071, 0xa7a9a4);
        b.box_(Mat::LIGHT, entrance + dir * 0.48, u, 10.18, 0.83, 0.05, 0.022, 0xcbd9d7);
    }
    b.box_(Mat::PAINT, entrance + dir * 0.48, x(-46.03), 8.69, 5.92, 0.087, 0.048, 0xced2cb);
    for t in [-129.4, -125.5] {
        b.box_(Mat::LAMP, at(t), x(-46.03), 11.39, 1.62, 0.104, 0.19, 0xe7efee);
    }
    b.box_(Mat::BASE, entrance + dir * 0.49, x(-46.03), 10.82, 6.12, 0.97, 0.47, cream);
    b.box_(Mat::STEEL, entrance + dir * 0.76, x(-46.03), 10.81, 5.64, 0.787, 0.096, 0x3c484c);
    b.face(
        labels.exterior,
        entrance + dir * 0.817,
        x(-46.03),
        10.81,
        5.55,
        0.733,
        if dir > 0. { PI } else { 0. },
        WHITE,
        0.,
    );
    // Paired columns and inclined access flights from the four islands.
    for &Apron { left, right, .. } in aprons {
        let q = (left + right) / 2.;
        let w = js::min(3.55, right - left - 1.56);
        for side in [-1., 1.] {
            let u = q + side * w * 0.5;
            for t in [-131.9, -127.4] {
                b.box_(Mat::BASE, at(t), u, 3.17, 0.65, 7.16, 0.61, cream);
                b.box_(Mat::CEMENT, at(t), u, 0.14, 0.83, 1.02, 0.85, 0x8d8b84);
            }
            b.rod(
                Mat::BASE,
                b.coord(at(-127.4), u, 4.61),
                b.coord(at(-125.9), u, 6.75),
                0.16,
                cream,
                0.34,
            );
        }
        b.box_(Mat::BASE, at(-107.1), q, (f - 0.53) / 2., right - left, f + 0.53, 4.22, 0xa8a8a1);
        // Equipment rooms and ducts sit under the high ends of the flights.
        let cabinet = at(-122.44);
        b.box_(Mat::BASE, cabinet, q, 1.61, w - 0.18, 4.42, 6.28, 0xbfbfb6);
        b.box_(Mat::CEMENT, cabinet, q, 0.36, w - 0.1, 1.37, 6.35, 0x7e817d);
        for k in js::upto(0., 9., 1.) {
            let travel = 6.26 * (k + 0.5) / 9.;
            let height = 3.81 + travel * 0.381;
            b.box_(
                Mat::BASE,
                at(-119.31 - travel),
                q,
                (height + 3.79) / 2.,
                w - 0.18,
                height - 3.79,
                0.7,
                0xbfbfb6,
            );
        }
        for side in [-1., 1.] {
            let wall = q + side * (w * 0.5 - 0.087);
            b.box_(Mat::STEEL, cabinet, wall, 2.11, 0.048, 1.41, 1.08, 0x465159);
            for k in js::upto(0., 6., 1.) {
                b.box_(Mat::BASE, cabinet, wall + side * 0.046, 1.58 + k * 0.211, 0.038, 0.067, 1.02, slate);
            }
            b.pole(Mat::STEEL, at(-120.21), wall + side * 0.087, 1.87, 0.081, 4.46, 0x697174);
            b.rod(
                Mat::STEEL,
                b.coord(at(-121.14), wall, 4.52),
                b.coord(at(-120.21), wall + side * 0.087, 4.06),
                0.081,
                0x697174,
                0.,
            );
        }
        for i in js::upto(0., 5., 1.) {
            let d = at(-109.74 - 2.07 * i);
            let top = f + 0.3 + i * 0.803;
            b.box_(Mat::BASE, d, q, (top - 0.52) / 2., w - 0.34, top + 0.52, 2.08, 0xb8b8ad);
        }
        for side in [-1., 1.] {
            let u = (left + right) / 2. + side * (right - left - 0.14) / 2.;
            b.box_(Mat::STEEL, at(-107.), u, f + 0.61, 0.041, 1.21, 0.044, 0x868d8f);
            for i in js::upto(0., 4., 1.) {
                b.box_(Mat::STEEL, at(-107.), u, f + 0.28 + i * 0.316, 0.038, 0.04, 4.16, 0xa2a7a7);
            }
        }
        let run = 16.82;
        let rise = 7.66 - f;
        #[cfg(test)]
        fittings::clear::flight([at(-108.98), at(-108.98 - run)], q, 0.);
        for i in js::upto(0., 42., 1.) {
            let d = at(-108.98 - run * (i + 0.5) / 42.);
            let h = f + rise * (i + 1.) / 42.;
            b.box_(Mat::CEMENT, d, q, h - 0.17, w, 0.33, run / 42. + 0.03, 0xb7b3a9);
            b.box_(Mat::BASE, d + dir * 0.176, q, h, w, 0.021, 0.043, 0xdfbb51);
        }
        for k in [-1., 1.] {
            let u = q + k * w * 0.5;
            for y in [-0.36, 0.51, 0.98] {
                b.rod(
                    if y < 0. { Mat::BASE } else { Mat::STEEL },
                    b.coord(at(-109.), u, f + y),
                    b.coord(at(-125.8), u, 7.66 + y),
                    if y < 0. { 0.24 } else { 0.028 },
                    if y < 0. { cream } else { 0xc1c5bd },
                    if y < 0. { 0.23 } else { 0. },
                );
            }
            for j in js::upto(0., 15., 1.) {
                b.pole(Mat::STEEL, at(-109. - 1.2 * j), u, f + 0.44 + rise * j / 14., 0.028, 1.09, 0x969d9b);
            }
            b.box_(
                Mat::STEEL,
                at(-107.),
                q + k * 0.86,
                (5.16 + f + 2.43) / 2.,
                0.048,
                5.16 - f - 2.43,
                0.046,
                0x838c91,
            );
        }
        // Noryangjin faces the old footbridge at its east end. The first
        // landing is under a shallow horizontal awning, then two shorter
        // overlapping corrugated roofs rise to the enclosed ticket hall.
        let trim = 0x8e9aa4;
        let stair_y = |v: f64| f + rise * (v - 109.) / run;
        for side in [-1., 1.] {
            let u = q + side * (w / 2. + 0.06);
            for j in js::upto(0., 8., 1.) {
                let t = 109. + j * 2.1;
                let top = stair_y(t + 1.05);
                let lower = b.coord(at(-t), u, stair_y(t));
                let upper = b.coord(at(-t - 2.1), u, stair_y(t + 2.1));
                for h in [-0.23, 0.22, 0.633, 1.047] {
                    let mut v = lower;
                    let mut z = upper;
                    v.y += h;
                    z.y += h;
                    b.rod(Mat::BASE, v, z, 0.252, if h < 0. { 0xbebdb3 } else { 0xdcdcca }, 0.087);
                }
                b.box_(Mat::STEEL, at(-t - 1.05), u + side * 0.055, top + 0.65, 0.04, 1.055, 0.058, trim);
                b.rod(
                    Mat::STEEL,
                    b.coord(at(-t), u, stair_y(t) + 1.26),
                    b.coord(at(-t - 2.1), u, stair_y(t + 2.1) + 1.26),
                    0.047,
                    0x615d51,
                    0.,
                );
            }
            // Brick kick wall and aluminium stair guard on the platform landing.
            let block_y = f + 0.318;
            b.box_(Mat::BASE, at(-107.14), u, block_y, 0.158, 0.651, 3.93, 0xa45436);
            for j in js::upto(1., 8., 1.) {
                b.box_(
                    Mat::BASE,
                    at(-107.14),
                    u + side * 0.081,
                    f + 0.081 * j,
                    0.009,
                    0.006,
                    3.96,
                    0xcbaf97,
                );
            }
            for j in js::upto(0., 15., 1.) {
                b.box_(Mat::STEEL, at(-105.31 - j * 0.255), u, f + 0.991, 0.028, 0.72, 0.036, 0xbcbdb5);
            }
            b.box_(Mat::STEEL, at(-107.14), u, f + 1.352, 0.054, 0.054, 3.93, 0xc6cbc8);
        }
        for (start, end, y) in [(103.6, 112.9, 5.22), (112.2, 119.25, 7.76), (118.5, 126.27, 10.51)] {
            let d = at(-(start + end) / 2.);
            let length = end - start;
            let width = w + 1.02;
            b.box_(Mat::BASE, d, q, y, width, 0.116, length, 0xacb3b3);
            for o in [-1., 1.] {
                let edge = q + o * width * 0.5;
                b.box_(Mat::BASE, d, edge, y - 0.117, 0.105, 0.389, length, trim);
                b.box_(Mat::STEEL, d, edge + o * 0.059, y - 0.28, 0.018, 0.047, length, 0x687981);
                let pos = at(-start - 0.34);
                b.box_(Mat::BASE, pos, q, y - 0.12, width, 0.327, 0.099, trim);
                let y0 = js::max(f, stair_y(start + 0.34));
                let col = q + o * (w * 0.5 + 0.074);
                b.box_(Mat::BASE, pos, col, (y + y0) / 2., 0.134, y - y0, 0.15, 0xb7bbb7);
                b.rod(
                    Mat::STEEL,
                    b.coord(pos, col, y - 0.91),
                    b.coord(pos, col - o * 0.709, y - 0.09),
                    0.064,
                    0x959b9a,
                    0.081,
                );
                b.box_(Mat::STEEL, d, col, y - 0.146, 0.146, 0.183, length, 0x888e91);
            }
            for j in js::upto(0., 9., 1.) {
                b.box_(Mat::STEEL, d, q + width * (j - 4.) / 9., y - 0.078, 0.047, 0.044, length, 0x82898b);
            }
            for j in js::upto(0., 3., 1.) {
                b.box_(Mat::BASE, at(-start - length * j / 3.), q, y - 0.169, width, 0.235, 0.086, 0x8b9193);
            }
            b.box_(Mat::LAMP, d, q, y - 0.252, 0.128, 0.054, 2.42, 0xe6f1ff);
        }
        b.box_(Mat::RUBBER, at(-107.), q, f + 2.43, 2.36, 0.62, 0.14, 0x192432);
        b.face(
            labels.exit,
            at(-106.91),
            q,
            f + 2.43,
            2.23,
            0.55,
            if dir == 1. { PI } else { 0. },
            WHITE,
            0.,
        );
    }
    for q in [-38.4, -32., -23., -8., 8., 27.] {
        b.box_(Mat::BASE, at(-129.65), x(q), 6.36, 2.06, 0.69, 7.73, 0xa59f94);
        if q < -31. || q > 26. {
            footing(-129.65, q, 6.07, 0.82, 1.14);
            if q < 0. {
                for d in [-152., -141.] {
                    b.box_(Mat::BASE, at(d), x(q), 1.44, 0.74, 10.81, 0.69, cream);
                }
            }
        }
    }
    // The separate, higher, open-sided crossing (OSM 299211059).
    // Project both OSM endpoints, preserving the 1.8 m skew across the
    // railway. All parapets and piers use the same slanted centreline.
    let skew = -1.8 / 110.26;
    let yaw = js::atan(skew);
    let crossing = |u: f64| -95.67 + skew * (u + 42.14);
    let bridge = at(crossing(12.99));
    b.box_r(Mat::CEMENT, bridge, x(12.99), 8.07, 110.28, 0.34, 3.64, 0xaaa999, yaw, 0., 0.);
    for sign in [-1., 1.] {
        let d = bridge + sign * 1.74;
        let exit = sign == dir;
        b.box_r(Mat::BASE, d, x(12.99), 7.67, 110.28, 0.57, 0.18, 0xd6d0bd, yaw, 0., 0.);
        for u in [-37., -21., -5., 11., 27., 43., 59.] {
            let post = at(crossing(u)) + sign * 1.74;
            b.box_(Mat::BASE, post, x(u), 9.46, 0.088, 2.37, 0.07, 0x7c8282);
            b.box_r(Mat::STEEL, post, x(u), 10.61, 1.43, 0.081, 0.18, 0x777977, yaw, 0., 0.);
        }
        for h in [7.37, 8.31, 8.92, 9.42] {
            if exit && h > 8. {
                for (l, r) in [(-42.14, 62.81), (65.27, 68.12)] {
                    let u = (l + r) / 2.;
                    b.box_r(
                        Mat::STEEL,
                        at(crossing(u)) + sign * 1.74,
                        x(u),
                        h,
                        r - l,
                        0.061,
                        0.21,
                        slate,
                        yaw,
                        0.,
                        0.,
                    );
                }
            } else {
                b.box_r(Mat::STEEL, d, x(12.99), h, 110.28, 0.061, 0.21, slate, yaw, 0., 0.);
            }
        }
        for j in js::through(0., 86., 1.) {
            let u = -42.14 + j * 110.26 / 86.;
            if exit && u > 62.81 && u < 65.27 {
                continue;
            }
            b.box_(Mat::BASE, at(crossing(u)) + sign * 1.74, x(u), 8.84, 0.048, 1.24, 0.05, slate);
        }
    }
    for u in [-36.61, -23., -8., 8., 27., 45., 65.] {
        let q = x(u);
        let d = at(crossing(u));
        footing(crossing(u), u, 7.55, 0.63, 0.91);
        b.box_(Mat::BASE, d, q, 7.29, 0.9, 0.39, 4.05, cream);
        for k in [-1., 1.] {
            b.rod(Mat::BASE, b.coord(d, q, 5.94), b.coord(d, q + k * 1.81, 7.75), 0.112, cream, 0.23);
        }
    }
    // South return stair, landing and lower flight (299211060,
    // 469337040, 299211065). The elevations are estimated.
    b.box_(Mat::CEMENT, at(-95.67), x(-43.37), 8.07, 2.46, 0.34, 3.64, 0xaaa999);
    flight(-97.49, -109.25, -43.31, -43.17, 8.24, 2.81, 2.28);
    b.box_(Mat::CEMENT, at(-110.8), x(-40.68), 2.64, 7.36, 0.34, 3.1, 0xaaa999);
    for u in [-43.16, -38.23] {
        footing(-110.8, u, 2.5, 0.53, 0.64);
    }
    flight(-109.25, -91.2, -38.23, -38.67, 2.81, grade(-91.2), 2.31);
    // Return over the verge at the market end. The mapped crossing stops
    // at the road, so the intermediate landing is an approximation.
    flight(-95.58, -79.4, 64.04, 64.04, 8.24, 0.86, 2.3);
    b.box_(Mat::CEMENT, at(-78.2), x(62.67), 0.69, 5.06, 0.34, 2.4, 0xaaa999);
    for u in [61.3, 64.04] {
        footing(-78.2, u, 0.55, 0.53, 0.64);
    }
    flight(-79.4, -95.65, 61.3, 61.3, 0.86, grade(-95.65), 2.3);
    for h in [8.43, 8.92, 9.42] {
        b.box_(Mat::STEEL, at(-97.47), x(68.12), h, 0.05, 0.061, 3.5, slate);
    }
    // Former mainline faces 6 and 7 are bare, low concrete decks.
    // Keep them out of the high-platform furniture, roof and PSD loops.
    let p = han_layout(c, st.d).unwrap().positions;
    let low_deck = |a: f64, z: f64| {
        let u = (a + z) / 2.;
        let w = js::abs(z - a);
        let length = 2. * st.half - 1.;
        let bottom = js::min(grade(-st.half), grade(st.half)) - 0.25;
        // The approach curves over the last cars. Bend the decks with the rails.
        let (from, to) = (st.d - length / 2., st.d + length / 2.);
        let h = w / 2.;
        let k = h - 0.06;
        b.sweep_with(
            Mat::CEMENT,
            from,
            to,
            &[P(-k, bottom), P(-k, 0.37), P(k, 0.37), P(k, bottom)],
            0x817f76,
            1.,
            3.,
            Sweep { shift: Some(&|_| u), ..Default::default() },
        );
        b.sweep_with(
            Mat::CEMENT,
            from,
            to,
            &[P(-h, 0.355), P(-h, 0.505), P(h, 0.505), P(h, 0.355), P(-h, 0.355)],
            0xb6b5ad,
            1.,
            3.,
            Sweep { shift: Some(&|_| u), ..Default::default() },
        );
        for side in [-1., 1.] {
            b.sweep_with(
                Mat::BASE,
                from,
                to,
                &[P(-0.12, 0.5155), P(0.12, 0.5155)],
                0xc5c2b7,
                1.,
                3.,
                Sweep { shift: Some(&|_| u + side * (h - 0.12)), ..Default::default() },
            );
        }
        for d in [from, to] {
            b.box_(Mat::CEMENT, d, u, (bottom + 0.505) / 2., w - 0.02, 0.505 - bottom, 0.1, 0xb6b5ad);
        }
    };
    low_deck(p[3] + dir * (st.edge + FIFTH_WIDTH), p[4] - dir * st.edge);
    low_deck(x(24.19), x(29.81));
    for side in [-1., 1.] {
        let u = x(side * 6.16);
        for j in js::upto(0., 3., 1.) {
            let q = u + j * 0.13;
            b.pipe(
                Mat::STEEL,
                at(-133.65),
                at(-125.84),
                q,
                6.41,
                0.047,
                if j == 0. { 0x836047 } else { 0x585d5b },
            );
        }
        for t in [-132., -129.7, -127.4] {
            b.box_(Mat::STEEL, at(t), u + 0.13, 6.34, 0.56, 0.047, 0.075, slate);
            b.box_(Mat::STEEL, at(t), u + 0.32, 6.49, 0.05, 0.35, 0.065, slate);
        }
    }
}
