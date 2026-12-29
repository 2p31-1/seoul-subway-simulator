//! src/scene/station.ts
use super::board::{BoardInput, FarBoard, StationBoard};
use super::board_sizes::hang_board;
use super::concourse::{self, Bank, Dress, Upstairs, build_shaft, flight, hall_rise, keep_hall, plan_hall, station_hall};
use super::lane_station::{calls, covers, drawn_reach, expresses, facing, far_face, guests, hosts_island, on_map, same_head};
use super::other_lines::{THIRD_HALL, apart, partners, third_ends, third_platform};
use super::nine_loop::{LoopPlan, loop_plan, loop_road};
use super::gayang::{gayang_aprons, gayang_doors, gayang_station};
use super::yeongdeungpo::yeongdeungpo_faces;
use super::gates::{Edge, Gates, Row as GateRow, Sliding, stroke};
use super::geometry::{OnStreet, random, tint, Batch, BoxCall, Lamp, ProfilePoint, Sweep, HALF, P, P3, PI, WHITE, WRAP_ANGLE};
use super::daebang_platforms::daebang_aprons;
use super::geumjeong::geumjeong_aprons;
use super::gimpo_transfer::gimpo_transfer;
use super::guro_station::guro_aprons;
use super::guro_yard::guro_station;
use super::gyeongin_station::{express_fence, gyeongin_aprons, gyeongin_bed};
use super::han::{jungang_apart, yongsan_aprons};
use super::incheon_terminal::{incheon_access, incheon_terminal};
use super::konkuk::{konkuk, konkuk_access};
use super::korean_signs::is_korail;
use super::materials::tile;
use super::nine_station::{NINE_CEILING, NINE_FINISH, nine_concourse, nine_station};
use super::open_station::{noryangjin_aprons, open_station, stair_wells, station_doors, well_centre, well_centres, Apron};
use super::stations::everline::{side_belt, twin_well};
use super::stations::floor_hue::{self, hued};
use super::stations::door_stickers::door_stickers;
use super::stations::sinnae::wheelchair_mark;
use super::platform_access::{below_concourse, pierce, register_exits, set_platform_exits, stairs_way, stairwell, turn_exits, Face, Well, STAIR_HALF};
use super::platform_details::{forest_bay, platform_details, PlatformDetails};
use super::passengers::glow::Fittings;
use super::floor_mirror::{Floor, Hole, mirror_lamps};
use super::open_concrete::tactile as tactile_paving;
use super::platform_finish::{self, POST_LIGHT, TILE_WIDTH, orange_pads, orange_row, outer_triangles, red_doorways, slab_route, tile_shaft, wall_light, bucket_seats, column_head, doorway_marks, finish_materials, second_phase, floor_finish, guide_way, loop_bench, panel_joints, platform_finish, railway_open, slab_bench, steel_stools, through_rail, Barrier, Clad, Doors, Finish, Posts, Row, Wall, TACTILE_TINT};
use super::props::floor_marks_kr::Strip;
use super::stations;
use super::nine_signs::SignKey;
use super::signs::{paint_all, paint_shown, signs, Sheet, Signs};
use super::sindorim::sindorim_aprons;
use super::spare_cars::{chains, spare_cars};
use super::station_plaques::Panel;
use super::station_survey::{station_survey, Lights, Survey};
use super::stations::ansan_line::station_key;
use super::stations::arex::arex_surface;
use super::stations::bridge_hall::deck_dress;
use super::stations::line1_services::{bare_slab, slab_services};
use super::stations::metro_kit::{metro_kit, wall_kit};
use super::stations::ui_piers::ui_piers;
use super::stations::centre_wall::{centre_boards, centre_wall, stripe_flank, Hall, Sign, WALL_HALF};
use super::stations::fitout::{fit_hall, fit_station, fitting, Fit};
use super::stations::incheon1_underground::{INCHEON1_BANK, incheon1_interior, incheon1_underground};
use super::stations::incheon1_islands::{BLOCK, shut_screens};
use super::stations::platform_form::air_outlet;
use super::props::placing::platform::{island_rule, under_island::Stands};
use super::stations::wonjong::{WONJONG_EARLY, WONJONG_WELL};
use super::stations::incheon2_underground::{AISLE, bank_flight, incheon2_hall, incheon2_interior, incheon2_underground};
use super::stations::seohae_underground::{SEOHAE_BANK, seohae_interior, seohae_lane, seohae_underground};
use super::stations::line34_props::{centre_block, centre_block_at, foot_seat, foot_seat_stop, info_stand, info_stand_stop, plum_fascia, relief_case, twin_bench, twin_bench_color, twin_bench_on, vending_paint, wall_shop};
use super::stations::platform_furniture::platform_shop;
use super::stations::night_shell::LitDecks;
use super::stations::platform_lift::{ISLAND_LIFT, island_lift, lift_shaft, platform_lift};
use super::stations::lean_wall::{LEAN_DEPTH, LeanWall, lean_wall};
use super::stations::loop_rail::{loop_rail as chained_rail, railed_loop};
use super::stations::stair_walls::{StairWalls, stair_walls};
use super::stations::transfer_piers::{pier_row, transfer_piers};
use super::stations::transfer_stairs::{Look, Pit, pit_at, transfer_opening, transfer_stairs};
use super::stations::ui_atrium::{atrium_stairs, plan_atrium, ui_atrium};
use super::stations::ui_gates::{ui_gates, ui_opening, ui_pit};
use super::stations::wide_hall::{HallFinish, hall_at, hall_floor, wide_hall};
use super::stations::maglev::{maglev_floor, maglev_stop};
use super::stations::line2_adverts::door_adverts;
use super::stations::line2_benches::{back_to_back, paired_bench};
use super::stations::line2_finish::{door_lining, elevated, finish as line_two_finish, line_two_look, stair_axis};
use super::stations::line_floors::{floor_pattern, lay_floor};
use super::stations::idle_edge::{door_rails, idle_edge, idle_outer, middle_pair};
use super::stations::plastic_seats::{
    horse_rider, octagon_bench, outer_seat, plastic_seats, ring_seats, seat_materials, slab_seat, stone_column, twin_seats, wall_seat, FRET, STONE_RADIUS,
};
use super::stations::stone_core;
use super::stations::hall_fittings::{metro_stairs, platform_fittings, stair_curtain, stair_stone, transfer_sheets};
use super::stations::line56_rooms::{board_by_leaning_wall, way_board, way_sheets};
use super::stations::hall_stands::plain_halls;
use super::stations::hall_walls::lift;
use super::stations::neighbour::{neunggok_hall, shared_aprons, yongsan_jungang, yongsan_jungang_aprons};
use super::stations::sangbong::{sangbong_aprons, sangbong_jungang};
use super::stations::stair_sides::stair_sides;
use super::split_side::{idle_face, split_aprons, split_side};
use super::wide_yards::four_aprons;
use super::stations::seohae::{bar_edge, bar_fence};
use super::stations::platform_charts::{hanging_displays, wall_cabinet, wall_chart, wall_phone, wire_basket};
use super::stations::platform_form::{tile_head, 
    LEAN_STEP, bent_plate, wall_lean,
    AGED_YELLOW, GREEN_SIDE, apart_runs, belt_side, edge_ceiling, escalator, flight_sides, form_between, form_ceiling, form_dado, form_floor, foot_path, form_materials, form_outer, form_piers, form_spine, form_step,
    grille_materials, platform_form, wall_runs, Form, Openings, Room, Spine, SpineBoard, WallRun, Ceiling, Flight as FlightKind, Lifts, LIFT_WIDTH,
};
use super::stations::moving_stairs::BRUSHED;
use super::stations::gyeongin::{REFUGE_RAIL, loop_rail, passing_rail};
use super::stations::refuge_rail::refuge_rail;
use super::stations::platform_backs::passing_rails;
use super::stations::ceiling_cameras::eye_of;
use super::stations::ceiling_props::exit_lamp;
use super::stations::wall_safety::{Spot, wall_safety};
use super::stations::lean_rail::{lean_rail, lean_rail_at};
use super::stations::tower_cooler::{cooler_beside, tower_cooler};
use super::stations::ui::{ui_bench, ui_fascia, ui_hydrant, ui_lamps, ui_marks, ui_stairs};
use super::stations::canopies::vendors;
use super::stations::uline::{u_line_hall, u_line_marks, u_line_seats};
use super::stations::uline_ways;
use super::stations::jongno_posts::jongno_posts;
use super::stations::line2_gwanak;
use super::stations::line2_halls::{Side, side_platform, arched_bay, platform_arch, platform_athletes};
use super::stations::wall_patterns::{self, name_boards, paint_wall, wall_pattern, WallFace, WallPattern};
use super::stop_guide::fit_stop_guide;
use super::turnout::{between_islands, platform_access, platform_end};
use super::ballast::ballast;
use super::platform_bed::gravelled;
use super::way::{self, gate_of_tunnel, proportions};
use crate::seoul::map::l1::at_seoul_bay;
use crate::seoul::map::{PARTY_WALL, outer_end};
use crate::around::Screens;
use crate::texture::Texture;
use crate::canvas::canvas_map;
use crate::course::{Course, Platform};
use crate::geom::{Color, Vector3, color};
use crate::js;
use crate::lines::{clamp, Network};
use crate::material::{mat, Mat, Surfaces, WEB_LOOK};
use crate::model::Model;
use std::cell::{Cell, OnceCell, RefCell};
use std::sync::Arc;

/// Tile, trim, lower dado and ceiling.
type Palette = [u32; 4];
fn theme(code: &str) -> Option<Palette> {
    Some(match code {
        "G" => [0xfcefd9, 0xffb127, 0x5d5954, 0xa59f94],
        "M" => [0xf3f1ec, 0xe32c30, 0x7e8285, 0xa2aaa9],
        "Mb" => [0xfff4db, 0xce282e, 0x8c7e74, 0x9e9690],
        "H" => [0xe5ebec, 0xafbac5, 0x61707c, 0x738494],
        "T" => [0xd0e0de, 0x1a9dd2, 0x486578, 0xb8c3c3],
        "C" => [0xe7ebd0, 0x229d82, 0x526b5a, 0x99a39d],
        "Y" => [0xf8efde, 0xd9ac60, 0x88644c, 0xbab5ab],
        "Z" => [0xe9e6eb, 0x9184cb, 0x544967, 0x797a8b],
        "N" => [0xdceae1, 0x1aacb5, 0x5e7979, 0xa8b8b8],
        "F" => [0xf4dfc1, 0xc88d56, 0x775040, 0x987e65],
        "A" => [0xf5e1d5, 0xe26560, 0x945643, 0xa19d95],
        "I" => [0xe5eaf0, 0x3b77b7, 0x364965, 0x858d95],
        "S" => [0xe3eacc, 0x96ba48, 0x52635c, 0x838b88],
        "E" => [0xe9ded6, 0xb44878, 0x574c58, 0x777682],
        _ => return None,
    })
}
fn landmark(code: &str) -> Option<Palette> {
    Some(match code {
        "E23" => [0x474747, 0xb64778, 0x121319, 0x39393e],
        "E06" => [0xc1cbc5, 0x84bd81, 0x385950, 0x7d9389],
        "E28" => [0xc9cbca, 0x96374c, 0x525957, 0x565858],
        "G19" => [0xe2ca99, 0x9b251e, 0x4a2721, 0x634e42],
        "G16" => [0xdec9b4, 0xb75c32, 0x504e44, 0x817a6a],
        "G15" => [0xc1ac99, 0xd39b32, 0x55352b, 0x84796b],
        "G11" => [0xfcecd2, 0xb28a54, 0x5b3f2d, 0x8c7252],
        "G10" => [0xffe1b9, 0xc77f33, 0x635445, 0xf3dfbf],
        "G09" => [0x141618, 0xf49523, 0x11171b, 0x242528],
        "G02" => [0xcba780, 0xa08255, 0x473628, 0x766457],
        "M17" => [0xf2dccc, 0xb1332e, 0x743b33, 0xb2a192],
        "F16" => [0xdbd3c9, 0x955a34, 0x554838, 0x948e85],
        "T09" => [0xcdd7d9, 0x1f94c1, 0x475667, 0x848890],
        "A18" => [0xe8d6c8, 0xa73b36, 0x46201b, 0x785c51],
        _ => return None,
    })
}
fn preset(name: &str, line: u32) -> Option<Palette> {
    Some(match name {
        "강남" => [0xf3f3ec, line, 0x182440, 0xcdd0d2],
        "성수" => [0xdddfdc, line, 0x326c5b, 0x346759],
        "시청" => [0xbcc2ca, line, 0x434b59, 0xdce0e3],
        "여의도" => [0xebe6df, line, 0x634677, 0xe4ded5],
        "용산" => [0x9a9da4, line, 0x515967, 0x424853],
        "고속터미널" => [0xd4c5ad, line, 0x795843, 0xdcd2c2],
        "잠실" => [0xeae6d8, line, 0x6a747d, 0xe6e1df],
        "동작" => [0xc7c9cd, line, 0x425863, 0xb8bdc4],
        _ => return None,
    })
}

/// The number that picks the advertisements of a station. The loops of Lines 2
/// and 6 start their list of stops at another station in each direction.
fn seat(c: &Course, st: &Platform) -> f64 {
    let on = c.line.shared;
    match &*c.line.code {
        "K2" if on => st.stop.code.parse().unwrap_or(st.i as f64),
        "K6" if on => c.line.stops.iter().position(|s| s.code == st.stop.code).unwrap_or(st.i) as f64,
        _ => st.i as f64,
    }
}

/// The measurements and the batches while a station is being built.
/// Repeat of a wall finish in metres.
fn tile_pitch(kind: Option<Wall>, material: Mat) -> f64 {
    match material {
        _ if let Some(kind) = kind => kind.pitch(),
        Mat::CEMENT => tile::CEMENT,
        Mat::PORCELAIN => tile::PORCELAIN,
        _ => tile::TILE,
    }
}
/// Photos of these side platforms show a single tactile line, by the doors.
fn one_guide(route: &str, id: &str) -> bool {
    route.starts_with("Kj") || matches!(route, "Kc" | "KcS") && matches!(id, "K111" | "K113")
}
struct Core {
    batch: Batch,
    slide_a: Batch,
    slide_b: Batch,
    steps: Batch,
    st: Platform,
    labels: Signs,
    /// The pictures of `labels`, until they are painted.
    sheets: Vec<Sheet>,
    c: Arc<Course>,
    side: f64,
    a: f64,
    z: f64,
    gap: f64,
    edge: f64,
    floor: f64,
    y: f64,
    wall: f64,
    far_wall: f64,
    palette: Palette,
    survey: Survey,
    details: [PlatformDetails; 2],
    /// Shared masonry and column layout of the Seoul underground platforms.
    finish: Option<Finish>,
    /// Yellow pads at the doors instead of a strip along the whole edge.
    door_pads: bool,
    /// Open platform with studs at the doors only.
    padded: bool,
    /// Room shape of a single station: ceiling, wall bases and floor.
    form: Option<Form>,
    platform_axis: f64,
    /// A right-hand platform with a second road along its back, as at Gangdong.
    isle: bool,
    /// An island opposite a platform which stands against its own wall.
    mixed: bool,
    /// Set while the stairs along the wall opposite such an island are laid out.
    flank: Cell<bool>,
    luxury: bool,
    historic: bool,
    shibuya: bool,
    stacked: bool,
    /// One track and one platform against its own wall, as on the Eungam loop.
    single: bool,
    /// Platform 3 of Sindorim, beside the room of the loop.
    third: bool,
    elevated: bool,
    outdoor: bool,
    gangnam: bool,
    aprons: RefCell<Vec<Apron>>,
    custom_aprons: Option<Vec<Apron>>,
    /// The third road at two stations of Line 9.
    looped: Option<LoopPlan>,
    gyeongin: bool,
    gayang: bool,
    nine: bool,
    fit: Option<Fit>,
    fitted: Option<Fitted>,
    metal: bool,
    seed: f64,
    /// Seoul has fixed strips over the doors and wider column signs.
    korea: bool,
    /// The course and the station of a train on the lane beside `c`.
    rider: Option<(Arc<Course>, Platform)>,
    /// That train runs on the opposite road.
    turned: bool,
    /// What stands on the platform for the other trains that stop here.
    others: Vec<Head>,
    /// Every train that calls here, in the same order whichever the player drives.
    callers: Vec<Caller>,
    /// 돌려 그린 둘째 계단. 거기에 거는 표지까지 그린 뒤에 끝낸다.
    second: RefCell<Vec<Batch>>,
    /// The signs of the line at the far face of a shared island, with the way its trains go.
    island: Vec<(f64, Signs)>,
    /// Columns of the platforms, by distance, lateral place and radius, and the
    /// middles of the benches on an island. Columns with seats around them are left out.
    posts: RefCell<Vec<[f64; 3]>>,
    seats: RefCell<Vec<[f64; 2]>>,
    /// Flights on the islands that a set of its own drew, from and to.
    climbs: RefCell<Vec<[f64; 2]>>,
    /// Edges with screen doors along them.
    screened: RefCell<Vec<f64>>,
    /// Ticket hall over the platform.
    hall: OnceCell<Arc<concourse::Hall>>,
}

/// Where another train than the player's stops.
struct Head {
    batch: Batch,
    st: Platform,
    /// Its stop plate.
    stop: Mat,
}
/// A train that calls at the platforms, whether or not it is the player's.
struct Caller {
    batch: Batch,
    st: Platform,
}

/// Underground stations of Incheon and the Seohae Line, fitted out as sets.
enum Fitted {
    Incheon1(stations::fit_out::Plan),
    Incheon2(stations::incheon2_underground::Plan),
    Seohae(stations::seohae_underground::Interior),
}
impl Fitted {
    fn new(c: &Course, st: &Platform) -> Option<Self> {
        let first = || incheon1_underground(c, st).map(Self::Incheon1);
        let last = || seohae_underground(c, st).map(Self::Seohae);
        incheon2_underground(c, st).map(Self::Incheon2).or_else(first).or_else(last)
    }
}

/// A finished station. `new` may run on a worker thread.
pub struct Station {
    pub st: Platform,
    pub labels: Signs,
    /// Lining of the stairs to the ticket hall, for as long as the hall is
    /// not shown.
    pub shaft: Option<Model>,
    /// The ticket hall, for somebody on foot nearby.
    pub upstairs: Option<Arc<Upstairs>>,
    /// Draw in this order: the leaves of `rows`, `shaft`, `model`,
    /// `slide_a`, `slide_b`, `steps`.
    pub model: Model,
    pub slide_a: Sliding,
    pub slide_b: Sliding,
    pub steps: Sliding,
    /// The doors for the trains on the other roads.
    pub rows: Vec<GateRow>,
    /// What lights the people on the platforms at night.
    pub fittings: Fittings,
    lamps: Vec<[f64; 4]>,
    /// 밤에도 등이 비추는 승강장.
    pub(super) decks: LitDecks,
    /// Where the player's train calls.
    edge: Edge,
    /// What the doors keep from the ears of those on the platforms.
    pub screens: Screens,
    board: StationBoard,
    monitors: Option<super::props::monitor_sites::Bank>,
    door_table: Option<super::props::door_table_kr::Table>,
    far_board: Option<FarBoard>,
    kit: Arc<Surfaces>,
    door_width: f64,
    open: f64,
}
/// What `update` changed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Moved {
    /// `slide_a`, `slide_b` and `steps`.
    pub doors: bool,
    /// Any of `rows`.
    pub rows: bool,
}
/// Plates that slide out below the doors where a bend leaves a wide gap.
struct GapFiller {
    d: f64,
    x: f64,
    side: f64,
    /// Where it is on the map.
    at: [f64; 2],
}
impl GapFiller {
    fn beside(&self, other: &Self) -> f64 {
        (self.at[0] - other.at[0]).hypot(self.at[1] - other.at[1])
    }
    fn draw(&self, steps: &Batch, c: &Course, f: f64) {
        let &Self { d, x, side, .. } = self;
        let (width, yaw) = (c.line.train.door_width, side * HALF);
        // Folded in, they lie under the floor of the platform.
        steps.box_r(Mat::STEEL, d, x, f - 0.03, width + 0.14, 0.035, 0.46, 0xb7b6af, yaw, 0., 0.);
        steps.box_r(Mat::PAINT, d, x - side * 0.204, f - 0.0135, width + 0.136, 0.012, 0.044, 0xf8bb43, yaw, 0., 0.);
    }
}
fn gap_fillers(c: &Course, st: &Platform) -> Vec<GapFiller> {
    let t = &c.line.train;
    let (side, edge) = (st.side, st.edge);
    let mut out = vec![];
    for i in js::upto(0., t.count, 1.) {
        let centre = c.car(st.berth, i);
        for dz in t.doors_of(i as usize) {
            let d = c.shift(centre, -dz);
            let sill = c.body_edge(centre, dz, side, None);
            if edge - sill <= 0.112 {
                continue;
            }
            let x = side * (sill + 0.745);
            let p = c.place(d, x * c.layout_sign(d), 0.);
            out.push(GapFiller { d, x, side, at: [p.x, p.z] });
        }
    }
    out
}
/// The stop display for a train on another course, as seen from `c`: distance,
/// the platform edge it stands at, and whether the train runs with `c`.
fn display_beside(c: &Course, st: &Platform, train: &Course, at: &Platform) -> [f64; 3] {
    let d = super::stop_guide::indicator_distance(train, at);
    let p = train.place(d, at.side * at.edge * train.layout_sign(d), 0.);
    let mut near = st.d;
    for _ in 0..8 {
        let q = c.frame(near);
        near += (p.x - q.x) * q.dx + (p.z - q.z) * q.dz;
    }
    let q = c.frame(near);
    let own = train.frame(d);
    let way = js::sign(own.dx * q.dx + own.dz * q.dz);
    [near, q.flat((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * c.layout_sign(near), way]
}
/// The platform edge a train stands at, as seen from `c`, beside the middle of the train.
fn edge_beside(c: &Course, st: &Platform, train: &Course, at: &Platform) -> f64 {
    beside(c, st, train, at.berth, at.side * at.edge)[1]
}
/// A place of the layout of a train as distance and offset in that of `c`.
fn beside(c: &Course, st: &Platform, train: &Course, d: f64, x: f64) -> [f64; 2] {
    let p = train.place(d, x * train.layout_sign(d), 0.);
    let mut near = st.d;
    for _ in 0..8 {
        let q = c.frame(near);
        near += (p.x - q.x) * q.dx + (p.z - q.z) * q.dz;
    }
    let q = c.frame(near);
    [near, q.flat((p.z - q.z) * q.dx - (p.x - q.x) * q.dz) * c.layout_sign(near)]
}
impl Station {
    pub fn new(c: &Arc<Course>, kit: &Arc<Surfaces>, st: &Platform, net: &Network) -> Self {
        Self::beside(c, kit, st, net, None)
    }
    /// `streets`: the roads on screen when the station was asked for.
    pub fn beside(c: &Arc<Course>, kit: &Arc<Surfaces>, st: &Platform, net: &Network, streets: Option<OnStreet>) -> Self {
        Self::build(c, kit, st, net, streets, false)
    }
    /// `part`: drawn in the scene of another line whose platforms stand beside these.
    fn build(c: &Arc<Course>, kit: &Arc<Surfaces>, st: &Platform, net: &Network, streets: Option<OnStreet>, part: bool) -> Self {
        // A train on a lane sees the station of the reference course. Only the
        // doors, the stopping guide and the signs of its own face are its own.
        let (rider, stop_at) = (c, st);
        let shared = if part { None } else { on_map(c, st) };
        let (c, st) = shared.as_ref().map_or((c, st), |s| (&s.home.course, &s.st));
        // The train of the player runs there against the course.
        let mirrored = shared.as_ref().is_some_and(|s| s.home.mirrored());
        // An express on the through road shares the platforms with the local trains.
        // Where it does not stop, their doors and signs are all there is.
        let local = shared.as_ref().filter(|s| s.guest).and_then(|s| s.local());
        let passes = shared.as_ref().is_some_and(|s| s.passes(rider, stop_at)) || local.is_some() && !calls(rider, stop_at);
        let (front, stop_front) = local.as_ref().filter(|_| passes).map_or((rider, stop_at), |(c, st)| (c, st));
        let mut core = Core::new(c, kit, st, net, part);
        let home_stop = core.labels.stop;
        if let Some(stand) = shared.as_ref().filter(|_| mirrored) {
            let (c, st) = local.as_ref().map_or((rider, stop_at), |(c, st)| (c, st));
            core.board(kit, c, st, net, stand.home.reference(stop_at.d));
        }
        let local_stop = core.labels.stop;
        if let Some(stand) = shared.as_ref().filter(|s| !passes && s.guest) {
            core.guest(kit, rider, stop_at, net, stand.face(rider, stop_at));
        }
        if let Some((c, st)) = local.as_ref().filter(|(c, st)| !covers((front, stop_front), (c, st))) {
            core.others.push(Head { batch: Batch::new(c, kit, "Local head"), st: st.clone(), stop: local_stop });
        }
        let mut signs_of = |core: &mut Core, c: &Arc<Course>, st: &Platform| {
            let board = StationBoard::new(c, st, is_korail(&c.line, &st.stop.code, st.outside));
            signs(kit, c, st, net, Box::new(move |p| board.paint(p)), Some(&mut core.sheets))
        };
        if let Some((c, st)) = facing(rider, stop_at) {
            let mut stop = home_stop;
            if !mirrored {
                let lane = signs_of(&mut core, &c, &st);
                core.labels.add_lane(&lane);
                stop = lane.stop;
            }
            core.others.push(Head { batch: Batch::new(&c, kit, "Opposite head"), st, stop });
        }
        for (c, st) in guests(rider, stop_at) {
            let taken = |h: &Head| covers((&h.batch.course, &h.st), (&c, &st));
            if covers((front, stop_front), (&c, &st)) || core.others.iter().any(taken) {
                continue;
            }
            let own = signs_of(&mut core, &c, &st);
            core.labels.keep(&own);
            if hosts_island(&core.c, &core.st) {
                core.island.push((c.dir, own.clone()));
            }
            core.others.push(Head { batch: Batch::new(&c, kit, "Guest head"), st, stop: own.stop });
        }
        // One set for the trains there and back, whichever of them the player is on.
        if let Some((_, own)) = core.island.iter().find(|(dir, _)| *dir > 0.).cloned() {
            core.labels.share_island(&own, shared.as_ref().is_some_and(|s| s.guest));
        }
        // The openings in the screens and the gap fillers belong to the platform,
        // so they follow from the trains that call here, not from the player's.
        let mut callers = vec![local.clone().unwrap_or_else(|| (rider.clone(), stop_at.clone()))];
        callers.extend(facing(rider, stop_at));
        callers.sort_by(|a, b| b.0.dir.total_cmp(&a.0.dir));
        callers.extend(guests(rider, stop_at));
        core.batch.streets = streets;
        if shared.is_some() || !core.others.is_empty() {
            let mut displays: Vec<_> = callers.iter().map(|(train, at)| display_beside(c, st, train, at)).collect();
            let own = display_beside(c, st, rider, stop_at);
            let shown = |at: &[f64; 3]| js::abs(at[0] - own[0]) < 0.5 && js::abs(at[1] - own[1]) < 0.3;
            if !stop_at.absent && calls(rider, stop_at) && !displays.iter().any(shown) {
                displays.push(own);
            }
            core.batch.displays = displays;
        }
        core.callers = callers.into_iter().map(|(c, st)| Caller { batch: Batch::new(&c, kit, "Caller"), st }).collect();
        // A platform on another road than that of the model has its doors there.
        let edge = edge_beside(c, st, rider, stop_at);
        let doors = core.doors_beside().into_iter().find(|(at, _)| js::abs(at - edge) < 0.3).map(|(_, h)| h.batch.course.clone());
        if let Some(train) = doors {
            let doors = ["Screen doors A", "Screen doors B"].map(|name| Batch::new(&train, kit, name));
            [core.slide_a, core.slide_b] = doors;
        }
        let code = &*c.line.code;
        let stop = &*st.stop.code;
        let bench = |d: f64, x: f64, s: f64| core.bench(d, x, s);
        let leaves = [&core.slide_a, &core.slide_b];
        // Gwangmyeong builds the outer shuttle platforms and the KTX
        // islands together. There is no screen-door line at this station.
        if st.absent {
            // Another road of the same line has the platforms.
        } else if core.stacked && ["902", "A05"].contains(&stop) {
            gimpo_transfer(&core.batch, st, &core.labels, core.floor, leaves, &core.steps);
        } else if stop == "P144-1" {
            core.canopy();
        } else if stop == "161" && code == "K1" {
            incheon_terminal(&core.batch, st, &core.labels, core.floor, core.gap, leaves, &bench, &core.steps);
            if core.labels.both() {
                core.gap_steps();
            }
        } else if stop == "139" && code.starts_with("K1") {
            core.platform_doors();
            core.canopy();
        } else {
            core.platform();
            core.platform_doors();
            core.furniture();
            core.canopy();
            core.ends();
            core.wall_lifts();
        }
        if !part && !st.absent {
            let home = shared.as_ref().map(|s| &s.home);
            super::stations::roof_sky::keep(rider, stop_at, home, st, &core.aprons.borrow(), core.batch.layout_sign(st.d));
        }
        let platforms: Vec<_> = core.aprons.borrow().iter().map(|p| [p.left, p.right]).collect();
        let access = if stop == "161" && code == "K1" { incheon_access(c, st) } else { platform_access(c, st) };
        super::props::placing::platform::at_uprights(&core.batch, stop, access, &platforms);
        super::props::placing::platform::ends::dress(&core.batch, st, &core.screened.borrow(), &platforms, [core.a, core.z], core.floor);
        core.dress_islands();
        // What stands at the head of the train belongs to its own course.
        let head = shared.is_some().then(|| Batch::new(front, kit, "Station head"));
        let at_head = head.as_ref().unwrap_or(&core.batch);
        if code.starts_with('K') && !st.absent {
            let heads: Vec<(&Course, &Platform)> =
                std::iter::once((&*at_head.course, stop_front)).chain(core.others.iter().map(|h| (&*h.batch.course, &h.st))).collect();
            // Trains of two lengths with their heads at one spot share its signs, which are those of the longer.
            // The display stays that of the player.
            let longer = |own: (&Course, &Platform)| {
                let more = heads.iter().enumerate().filter(|(_, h)| h.0.line.train.count > own.0.line.train.count && same_head(**h, own));
                more.max_by(|(_, a), (_, b)| a.0.line.train.count.total_cmp(&b.0.line.train.count)).map(|(i, _)| i)
            };
            let first = longer(heads[0]);
            let plate = first.map_or(core.labels.stop, |i| core.others[i - 1].stop);
            core.stop_guide(at_head, stop_front, &heads, Some((plate, core.labels.indicator.map(|m| (m, WHITE)))), first.is_none());
            for (i, Head { batch, st, stop, .. }) in core.others.iter().enumerate() {
                // No train approaches there, so the display is dark.
                let own = heads[i + 1];
                let sign = longer(own).is_none();
                let lit = own.0.line.train.count > heads[0].0.line.train.count && same_head(heads[0], own);
                let plate = (sign && !lit).then(|| (*stop, core.labels.indicator.map(|_| (Mat::RUBBER, color(0x090e0e)))));
                core.stop_guide(batch, st, &heads, plate, sign);
            }
        }
        // The floor under a ceiling mirrors its lamps, whatever draws them.
        if !core.outdoor && !st.absent {
            core.mirror_floor();
        }
        // The numbers and signs inside the black triangles at the doors.
        let back = core.gyeongin && st.side < 0. && core.aprons.borrow().first().is_some_and(|p| p.fence != 0.);
        let row = orange_row(code, stop);
        let studs = core.padded || row || railway_open(code) || code.starts_with("K1") || red_doorways(code, stop);
        let own = matches!(stop, "139" | "142" | "161" | "K338" | "P144-1") || orange_pads(code, stop) && !row;
        // As in `stop_guide`: some platforms with aprons of their own are drawn twice.
        let through = core.custom_aprons.is_some() && (part || c.track.han.as_ref().is_some_and(|h| h.road == "main"));
        let strip = match &core.fit {
            Some(fit) if matches!(code, "Kd" | "Kh") => Some(Strip::underground(fit)),
            // The Seohae Line has them under the ground as well (36759, 36774).
            _ if code == "Ki" && !core.outdoor && !WEB_LOOK => core.slabs().map(|[beside, _]| Strip::surface(true, beside)),
            _ => core.outer().filter(|_| studs && !own).map(|beside| Strip::surface(core.padded || row, beside)),
        };
        if let Some(strip) = strip.filter(|_| !back && !through) {
            // The expresses have no head where only their doors are numbered.
            let fast = if part { vec![] } else { expresses(rider, stop_at) };
            let fast: Vec<_> = fast.into_iter().map(|(c, st)| (Batch::new(&c, kit, "Express marks"), st)).collect();
            let others = core.others.iter().map(|h| (&h.batch, &h.st)).chain(fast.iter().map(|(b, st)| (b, st)));
            let heads: Vec<_> = std::iter::once((at_head, stop_front)).chain(others).collect();
            super::props::floor_marks_kr::fit(&heads, &c.line.train, strip);
            for (batch, _) in fast {
                core.batch.append(batch.finish());
            }
        }
        let monitors = super::props::monitor_sites::Bank::fit(at_head, stop_front, core.labels.indicator);
        for Head { batch, st, .. } in &core.others {
            super::props::monitor_sites::Bank::fit(batch, st, core.labels.indicator.map(|_| Mat::RUBBER));
        }
        let door_table = super::props::door_table_kr::Table::fit(at_head, stop_front, core.labels.indicator);
        for Head { batch, st, .. } in &core.others {
            super::props::door_table_kr::Table::fit(batch, st, core.labels.indicator.map(|_| Mat::RUBBER));
        }
        let shaft = core.hall.get().filter(|_| !st.absent).map(|hall| {
            let (b, dress) = (Batch::new(c, kit, "Stair lining").turned(hall.turned()), core.dress());
            build_shaft(&b, hall, dress.wall, &dress.finish, dress.ceiling);
            b.finish()
        });
        let boxes = core.batch.boxes.take().unwrap_or_default();
        #[cfg(test)]
        if !part {
            super::props::placing::platform::clear::note(c, st, &boxes, &platforms);
        }
        // The two escalators of Namwirye leave no way up between them.
        let twin_belts = c.line.code == "K8" && st.stop.code == "821";
        // A handrail stands in the middle of the four flights at Oksu, on the platforms of the Jungang Line.
        let railed = !WEB_LOOK && c.line.code.starts_with("Kc") && st.stop.code == "K114";
        let exits = register_exits(c, st, &boxes, core.gap, &core.aprons.borrow(), core.batch.far, core.middle_rail() || twin_belts || railed, core.moving_only());
        if let Some(stand) = &shared {
            turn_exits(&stand.home, rider, stop_at, &exits);
        } else {
            set_platform_exits(c, st, exits);
        }
        let second = core.second.take();
        // `finish` looks the materials up. At Gayang those of the station are in use already.
        let unpainted: Vec<_> = if core.gayang { core.sheets.extract_if(.., |s| !kit.has(s.key)).collect() } else { vec![] };
        {
            let parts = [&core.batch, &core.slide_a, &core.slide_b, &core.steps];
            let gates = core.batch.gates.borrow();
            let across = core.others.iter().map(|h| &h.batch).chain(core.callers.iter().map(|h| &h.batch));
            paint_shown(kit, if core.gayang { &unpainted } else { &core.sheets }, &parts.into_iter().chain(&head).chain(&second).chain(across).chain(gates.iter().flat_map(|g| &g.leaves)).collect::<Vec<_>>());
        }
        if let Some(head) = head {
            core.batch.append(head.finish());
        }
        for part in second {
            core.batch.append(part.finish());
        }
        for other in std::mem::take(&mut core.others) {
            core.batch.append(other.batch.finish());
        }
        for caller in std::mem::take(&mut core.callers) {
            core.batch.append(caller.batch.finish());
        }
        let mut decks = {
            let open = (st.outside || stop == "P144-1") && !super::world::lighting::enclosed(c, st);
            LitDecks::new(&core.batch, open, st.d, &core.aprons.borrow(), [core.a, core.z], core.floor)
        };
        // The platforms of the lines beside this one, the same from either.
        if !part {
            let crossing = super::crossing_line::station_beside(c, &st.stop.code);
            for (c, st) in partners(c, &st.stop.name).into_iter().chain(crossing) {
                let other = Self::build(c, kit, st, net, None, true);
                let rows = other.rows.into_iter().flat_map(|r| r.leaves).map(|l| l.model);
                if let Some(all) = &mut *core.batch.fittings.borrow_mut() {
                    all.extend(other.lamps);
                }
                // 능곡에서는 두 노선의 계단이 한 대합실로 오른다. 상대의 임시 벽까지 몸체에 붙이면 대합실이
                // 열린 뒤에도 남아 계단 머리를 막는다.
                let lining = other.shaft.filter(|_| !neunggok_hall(c, st));
                for model in lining.into_iter().chain([other.model, other.slide_a.model, other.slide_b.model, other.steps.model]).chain(rows) {
                    core.batch.append(model);
                }
                core.labels.keep(&other.labels);
                decks.join(other.decks);
            }
        }
        let own_hall = |hall: Arc<concourse::Hall>| match &shared {
            Some(stand) => keep_hall(rider, stop_at, concourse::Hall { lane: Some(Arc::new(stand.home.clone())), ..(*hall).clone() }),
            None => hall,
        };
        // Halls that no `Core` keeps, such as those over surface stations.
        if let Some(hall) = station_hall(c, st).filter(|_| shared.is_some() && core.hall.get().is_none()) {
            own_hall(hall);
        }
        let upstairs = core.hall.get().cloned().filter(|_| !st.absent).map(|hall| {
            // The departures of the hall change with those of the platform.
            if let Some(led) = core.sheets.iter().find(|s| s.key == core.labels.led && !kit.has(s.key)) {
                led.paint(kit);
            }
            let labels = &core.labels;
            let sheets = core.sheets.extract_if(.., |s| s.key == labels.map || labels.ads.contains(&s.key)).collect();
            Arc::new(Upstairs { hall: own_hall(hall), st: st.clone(), dress: core.dress(), labels: core.labels.clone(), sheets, outdoor: core.outdoor })
        });
        let station = stop_at;
        let korail = is_korail(&c.line, &station.stop.code, station.outside);
        let far_board = core.labels.far_led.map(|_| FarBoard::new(rider, station, korail));
        let Core {
            batch,
            slide_a,
            slide_b,
            steps,
            labels,
            screened,
            edge,
            gap,
            side,
            ..
        } = core;
        let mut faces = screened.into_inner();
        let slide_a = Sliding::leaves(slide_a);
        let rows = batch.gates.take().into_iter().filter_map(GateRow::new).collect();
        // Beside an express that goes past, the doors are those of the local trains on their road.
        let own = Edge::new((0..front.line.train.count as usize).flat_map(|i| {
            let centre = front.car(stop_front.berth, i as f64);
            let edge = front.door_side(stop_front) * stop_front.edge;
            front.line.train.doors_of(i).map(move |dz| front.place(front.shift(centre, -dz), edge, 0.)).collect::<Vec<_>>()
        }).map(|p| Vector3 { x: p.x, y: p.y, z: p.z }));
        if faces.is_empty() && !slide_a.model.draws.is_empty() {
            // The two terminals with platforms of their own.
            faces = vec![side * edge, gap - side * edge];
        }
        if let Some(stand) = &shared {
            let (sign, own) = (c.layout_sign(st.d), rider.layout_sign(stop_at.d));
            faces.iter_mut().for_each(|x| *x = stand.home.beside(rider, stop_at.d, *x * sign) * own);
        }
        let lamps = batch.fittings.take().unwrap_or_default();
        let station_floor = c.frame(st.d).y + c.line.train.floor - 0.026;
        Self {
            st: station.clone(),
            labels,
            shaft,
            upstairs,
            fittings: Fittings::new(&lamps, station_floor),
            lamps,
            decks,
            model: batch.finish(),
            slide_a,
            slide_b: Sliding::leaves(slide_b),
            steps: Sliding::new(steps),
            rows,
            edge: own,
            screens: Screens::new(rider, station, faces),
            board: StationBoard::new(rider, station, korail),
            far_board,
            kit: kit.clone(),
            monitors,
            door_table,
            door_width: c.line.train.door_width,
            open: 0.,
        }
    }
    /// New pictures of the departure boards, for those whose contents have
    /// changed. Lettering takes several milliseconds, so they are drawn on
    /// another thread; then each goes to its sign.
    pub fn board_pictures(&mut self, sim: &BoardInput) -> Vec<(SignKey, impl FnOnce() -> Texture + Send + use<>)> {
        let mut new = vec![];
        if self.kit.has(self.labels.led)
            && let Some(shown) = self.board.update(sim)
        {
            new.push((self.labels.led, self.board.screen(), shown));
        }
        if let (Some(led), Some(board)) = (self.labels.far_led.filter(|&led| self.kit.has(led)), &mut self.far_board)
            && let Some(shown) = board.update(sim)
        {
            new.push((led, board.screen(), shown));
        }
        new.into_iter().map(|(led, screen, shown)| (led, move || canvas_map(1280., 360., |p, _, _| screen.draw(p, &shown)))).collect()
    }
    /// Everything there is to draw but the hall.
    pub fn models(&self) -> impl Iterator<Item = &Model> {
        let rows = self.rows.iter().flat_map(|r| &r.leaves);
        let slides = [&self.slide_a, &self.slide_b, &self.steps];
        self.shaft.iter().chain([&self.model]).chain(slides.into_iter().chain(rows).map(|s| &s.model))
    }
    /// The edges where doors open.
    pub fn edges(&self) -> impl Iterator<Item = &Edge> {
        let own = (!self.slide_a.model.draws.is_empty()).then_some(&self.edge);
        own.into_iter().chain(self.rows.iter().map(|r| &r.edge))
    }
    /// `open`: the doors of the player's train, if it stands here. `trains`:
    /// where the others open theirs, as in `Traffic::doors`, and how far.
    /// Call `labels.update_guide` for the stopping guide.
    pub fn update(&mut self, open: f64, trains: &[([f64; 3], f64)]) -> Moved {
        let stroke = stroke(self.door_width);
        let mut rows = false;
        for row in &mut self.rows {
            rows |= row.update(row.edge.open(trains), stroke);
        }
        let open = js::max(open, self.edge.open(trains));
        let doors = js::abs(open - self.open) >= 0.0001;
        if doors {
            let distance = open * stroke;
            self.slide_a.slide(-distance);
            self.slide_b.slide(distance);
            self.steps.slide(js::min(open * 4., 1.) * 0.49);
            if let Some(monitors) = self.monitors {
                monitors.update(&self.kit, self.open, open);
            }
            if let Some(table) = self.door_table {
                table.update(&self.kit, self.open, open);
            }
            self.open = open;
        }
        Moved { doors, rows }
    }
}
/// From the road of the model to the last one beside its platforms: the opposite one, or the
/// third where the opposite one runs between two islands. The model is that of a middle road.
fn gap_at(c: &Course, d: f64) -> f64 {
    way::gap_at(c, d) * if between_islands(c.nearest(d)) { 2. } else { 1. }
}
fn siding_at(c: &Course, d: f64) -> f64 {
    if between_islands(c.nearest(d)) { way::gap_at(c, d) } else { way::siding_at(c, d) }
}
/// 승강장마다 서로 반대로 오르는 계단이 둘인 상대식 역에서, 두 계단의 가운데가 역의 가운데보다 앞선 거리.
/// 하남시청(18783과 42814), 산곡(6659와 44409), 삼산체육관(5838과 53899). 마두는 대화행의 정발산 쪽 계단(18750),
/// 오금행의 백석 쪽 계단(31106), 개찰구에서 본 두 옆벽(42037, 42038). 거리는 추정이다. 실제의 두 계단은 더 멀지만
/// 여기서는 의자(18.8 m) 앞에 발치를 두고, 삼산체육관은 16.45 m에서 좁아지는 승강장 앞에 둔다.
fn two_flights(code: &str, stop: &str) -> Option<f64> {
    match (code, stop) {
        _ if WEB_LOOK => None,
        ("K3", "312") | ("K5", "557") | ("K7", "760") => Some(3.),
        ("K7", "757") => Some(2.2),
        _ => None,
    }
}
/// 대합실로 오르는 계단의 발치가 보통 자리(역의 가운데에서 9.5 m)보다 더 먼 거리. 상봉은 두 승강장 모두 약 22 m다.
/// 석남행은 3-4번 문을 2.8 m 지난 곳(29254, 33188)이고 2-2번 문에서도 앞에 보인다(28644). 장암행은 7-2번 문에서
/// 문 네댓 칸 앞이다(20166). 문의 간격으로 셈하면 20 m와 25 m라 그 사이를 쓴다.
pub(super) fn stair_shift(code: &str, stop: &str) -> f64 {
    if !WEB_LOOK && (code, stop) == ("K7", "720") { 12.5 } else { 0. }
}
/// `a`에서 `z`까지에서 차례로 놓인 구멍을 뺀 나머지.
fn between_wells(a: f64, z: f64, wells: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let (mut out, mut from) = (vec![], a);
    for &[u, v] in wells {
        out.push([from, u]);
        from = v;
    }
    out.push([from, z]);
    out
}
impl Core {
    fn new(c: &Arc<Course>, kit: &Arc<Surfaces>, st: &Platform, net: &Network, part: bool) -> Self {
        let mut st = st.clone();
        if between_islands(&st) {
            st.track.siding = Some("middle".into());
        }
        let st = &st;
        let code = &*c.line.code;
        let stop = &*st.stop.code;
        let name = &*st.stop.name;
        let (here, siding) = (gap_at(c, st.d), siding_at(c, st.d));
        let (mut a, mut z) = (platform_end(c, st, -1.), platform_end(c, st, 1.));
        let line = u32::from_str_radix(&c.line.color[1..], 16).unwrap();
        let mut palette = landmark(stop)
            .or_else(|| theme(code))
            .unwrap_or([0xe3e6e7, line, 0x506077, 0xaab4c0]);
        if code.starts_with('K') {
            palette = preset(name, line).unwrap_or(palette);
        }
        let stacked = st.layout.as_deref() == Some("stacked");
        let luxury = [
            "銀座",
            "表参道",
            "日本橋",
            "三越前",
            "六本木",
            "日比谷",
            "大手町",
            "新宿三丁目",
            "東京",
        ]
        .contains(&name);
        let historic = ["浅草", "田原町", "稲荷町", "上野", "門前仲町", "浅草橋"].contains(&name);
        let shibuya = stop == "G01";
        let elevated = st.outside || stop == "P144-1";
        let outdoor = elevated && code.starts_with('K');
        let single = stacked && matches!(code, "K6" | "K2D");
        let isle = st.siding.as_deref() == Some("behind");
        let mixed = isle || st.siding.as_deref() == Some("beside");
        let gap = if single {
            2. * st.edge + st.width.unwrap()
        } else if matches!(st.siding.as_deref(), Some("outer" | "middle" | "beside")) {
            siding
        } else {
            here
        };
        let edge = st.edge;
        let gyeongin = code == "K1" && st.layout.as_deref() == Some("twin");
        let gayang = code.starts_with("K9") && stop == "907";
        let mut finish = platform_finish(code, stop, if isle { 1. } else { st.side }, c.dir);
        // The columns of a mixed station stand on its island.
        if let Some(finish) = finish.as_mut().filter(|_| mixed) {
            finish.posts = Posts::All;
        }
        if finish.is_some() {
            finish_materials(kit);
        }
        let form = if outdoor { None } else { platform_form(code, stop) };
        if let Some(floor) = form.and_then(|form| form.floor) {
            form_materials(kit, floor);
        }
        if let Some(form) = &form {
            grille_materials(kit, form);
        }
        if finish.is_some() {
            if let Some(floor) = floor_pattern(code, stop).and_then(|pattern| pattern.floor()) {
                form_materials(kit, floor);
            }
            if let Some(seats) = plastic_seats(code, stop) {
                seat_materials(kit, seats);
            }
        }
        let looped = loop_plan(c, st, gap);
        let mut custom_aprons = looped.as_ref().map(|plan| plan.aprons.clone());
        if gayang {
            custom_aprons = Some(gayang_aprons(st, here, siding));
        }
        if gyeongin {
            custom_aprons = Some(gyeongin_aprons(st, here, siding).to_vec());
        }
        let sangbong = sangbong_jungang(code, stop);
        if sangbong {
            custom_aprons = Some(sangbong_aprons(c, st, here));
        }
        let riverside = yongsan_jungang(code, stop);
        if riverside {
            custom_aprons = Some(yongsan_jungang_aprons(c, st, here));
        }
        let shared = shared_aprons(c, st, here);
        let hub = riverside && apart(c, "Kc", "K1", name);
        let between = shared.is_some() || hub;
        custom_aprons = custom_aprons.or(shared);
        // The island between two lines is drawn once, by the line of the player.
        let mut yielded = false;
        if let Some(aprons) = custom_aprons.as_mut().filter(|_| part && between) {
            aprons.retain(|p| p.fence != 0.);
            yielded = true;
        }
        if name == "금정" && st.layout.as_deref() == Some("twin") {
            custom_aprons = Some(geumjeong_aprons(c, st, gap));
        }
        if let Some(han) = &c.track.han {
            if name == "노량진" {
                custom_aprons = Some(noryangjin_aprons(c, st));
            }
            if name == "용산" && han.road != "main" {
                custom_aprons = Some(
                    yongsan_aprons(c, st)
                        .map(|p| Apron {
                            left: p.left,
                            right: p.right,
                            fence: p.fence,
                        })
                        .to_vec(),
                );
                // The Gyeongui–Jungang Line draws the island it shares with the express.
                if let Some(aprons) = custom_aprons.as_mut().filter(|_| part && jungang_apart(c)) {
                    aprons.remove(0);
                }
            }
        }
        custom_aprons = custom_aprons.or_else(|| daebang_aprons(c, st)).or_else(|| split_aprons(c, st)).or_else(|| four_aprons(c, st));
        if stop == "140" && code.starts_with("K1") {
            a = st.d - 105.;
            z = st.d + 105.;
            custom_aprons = Some(sindorim_aprons(c, st));
        }
        if stop == "141" && code.starts_with("K1") {
            let centre = guro_station(c).unwrap();
            a = centre - 105.;
            z = centre + 105.;
            custom_aprons = Some(guro_aprons(c, st));
        }
        let four = custom_aprons.is_some() && four_aprons(c, st).is_some();
        let extra = js::min(0., siding);
        let mut wall = extra
            + if st.side == 1. || st.siding.as_deref() == Some("inner") || isle {
                -2.48
            } else {
                -edge - form.as_ref().and_then(|form| form.width).unwrap_or(clamp(js::or(st.width.unwrap_or(0.), 5.3), 4.1, 7.7))
            };
        // 병점의 3번 뒤에는 벽이 아니라 4번이 있다.
        let fourth = crate::seoul::map::l1::fourth_at_byeongjeom(c, st);
        let mut far_wall = if let Some(road) = fourth {
            here + road - edge
        } else if mixed {
            here + edge + form.as_ref().and_then(|form| form.width).unwrap_or(5.8)
        } else if !stacked {
            here - wall
        } else if st.side > 0. {
            gap - edge
        } else {
            2.45
        };
        if let Some(aprons) = custom_aprons.as_ref().filter(|_| four || split_side(code, stop).is_some()) {
            wall = js::min(-2.48, aprons[0].left);
            far_wall = js::max(gap + 2.48, aprons[1].right);
        }
        if let Some(aprons) = custom_aprons.as_ref().filter(|_| sangbong || riverside || between) {
            wall = if yielded { js::min(-edge, aprons[0].left) } else { aprons[0].left };
            far_wall = if yielded { js::max(gap + edge, aprons[0].right) } else { aprons[1].right };
        }
        if matches!((code, stop), ("K7", "709") | ("KcN", "K336")) || (code, stop) == ("Kc", "K138") && c.line.shared {
            let edge = st.edge + js::or(st.width.unwrap_or(0.), 3.2);
            wall = if st.side > 0. { -2.48 } else { -edge };
            far_wall = if st.side > 0. { edge } else { 2.48 };
        }
        if matches!((code, stop), ("Kf", "K117") | ("Kd", "K209")) || at_seoul_bay(c, st) {
            let edge = far_face(c, st).map_or(st.edge + st.width.unwrap(), |face| js::abs(face.x));
            wall = if st.side > 0. { -2.48 } else { -edge };
            far_wall = if st.side > 0. { edge } else { 2.48 };
        }
        // The room of the loop begins where platform 3 of Sindorim ends, with no
        // wall between them.
        let third = single && third_platform(c, name);
        if third {
            far_wall = -THIRD_HALL;
        }
        if let Some(plan) = &looped {
            wall = plan.wall;
            far_wall = plan.far_wall;
        }
        // At Sindorim the island keeps its hall, with the outer roads beside it.
        let flank = st.side > 0. && !outdoor && st.siding.as_deref() == Some("flank");
        let split = (custom_aprons.is_none() || four || looped.is_some() || sangbong || riverside || between) && (mixed || flank || matches!(st.siding.as_deref(), None | Some("through")))
            && (st.layout.as_deref() == Some("side") && st.side < 0.
                || st.layout.as_deref() == Some("island") && st.side > 0.);
        let paired = matches!(st.siding.as_deref(), Some("outer" | "middle")) && st.side > 0. && (custom_aprons.is_none() || gyeongin);
        let one_way = code == "K6" && st.i > 0 && st.i < 6;
        let inner = st.siding.as_deref() == Some("inner") 
            && (code.starts_with("K1") && !gyeongin
                || matches!(code.get(..2), Some("Kc" | "Kf"))
                || matches!(code, "Kd" | "Kg")
                || code == "Ki" && !outdoor
                || (code == "Kh" && stop == "K418") || middle_pair(code, st));
        let numbered = code.starts_with("K1") && stop == "139";
        let dir = if !numbered && (split || paired || inner) { c.dir } else { 0. };
        let board = StationBoard::new(c, st, is_korail(&c.line, &st.stop.code, st.outside));
        let mut sheets = vec![];
        let labels = signs(kit, c, st, net, Box::new(move |p| board.paint(p)), Some(&mut sheets));
        if gayang {
            paint_all(kit, &sheets);
        }
        let mut batch = Batch::new(c, kit, "Station");
        batch.part = part;
        *batch.boxes.borrow_mut() = Some(vec![]);
        *batch.lamps.borrow_mut() = (!outdoor).then(Vec::new);
        // A closed hall is as bright by night as by day.
        *batch.fittings.borrow_mut() = (outdoor && !super::world::lighting::enclosed(c, st)).then(Vec::new);
        let mut core = Self {
            batch,
            slide_a: Batch::new(c, kit, "Screen doors A"),
            slide_b: Batch::new(c, kit, "Screen doors B"),
            steps: Batch::new(c, kit, "Gap fillers"),
            st: st.clone(),
            labels,
            sheets,
            c: c.clone(),
            side: st.side,
            a,
            z,
            gap,
            edge,
            floor: c.line.train.floor - 0.026,
            y: proportions(c).roof + if luxury { 0.46 } else { 0.18 } + if shibuya { 1.25 } else if code == "Ke" && stop == "A10" { 1. } else { 0. },
            wall,
            far_wall,
            palette,
            survey: station_survey(code, stop),
            details: [
                platform_details(code, stop, if one_way { 1. } else { dir }),
                platform_details(code, stop, if single { 1. } else if one_way { 0. } else { -dir }),
            ],
            finish,
            door_pads: finish.and_then(|p| p.doors) == Some(Doors::Pads) && (!outdoor || code == "K8"),
            // At Gyeyang the blocks lie before the doors only (#24777, #29005).
            padded: finish.and_then(|p| p.doors) == Some(Doors::Pads) && (railway_open(code) || code.starts_with("Ki"))
                || code == "Ka" && stop == "I110",
            form,
            platform_axis: here / 2.,
            isle,
            mixed,
            flank: Cell::new(false),
            luxury,
            historic,
            shibuya,
            stacked,
            single,
            third,
            elevated,
            outdoor,
            gangnam: code == "K2" && stop == "222",
            aprons: RefCell::default(),
            screened: RefCell::default(),
            custom_aprons,
            gyeongin,
            gayang,
            looped,
            fit: fitting(c, st),
            fitted: Fitted::new(c, st),
            nine: code.starts_with("K9") && !gayang && !stacked && !outdoor,
            metal: ["H", "M", "Z", "E", "N", "I"].contains(&code),
            seed: seat(c, st) * 23. + code.as_bytes()[0] as f64 * 31.,
            korea: code.starts_with('K'),
            rider: None,
            turned: false,
            others: vec![],
            callers: vec![],
            second: RefCell::default(),
            island: vec![],
            posts: RefCell::default(),
            seats: RefCell::default(),
            climbs: RefCell::default(),
            hall: OnceCell::new(),
        };
        if let Some(hall) = core.plan_hall() {
            core.hall = hall.into();
        }
        core
    }
    /// For a train on the lane beside this course.
    fn board(&mut self, kit: &Arc<Surfaces>, c: &Arc<Course>, st: &Platform, net: &Network, at: f64) {
        self.turned = true;
        self.batch.far = Some(Face::beside(&self.c, at, st));
        self.steps = Batch::new(c, kit, "Gap fillers");
        self.rider = Some((c.clone(), st.clone()));
        let board = StationBoard::new(c, st, is_korail(&c.line, &st.stop.code, st.outside));
        self.labels.board_lane(&signs(kit, c, st, net, Box::new(move |p| board.paint(p)), Some(&mut self.sheets)));
    }
    /// For a train of another line or service at these platforms, on this road or
    /// at the other face of the island. The boards stay those of the local trains.
    fn guest(&mut self, kit: &Arc<Surfaces>, c: &Arc<Course>, st: &Platform, net: &Network, face: Face) {
        self.batch.far = Some(face);
        self.steps = Batch::new(c, kit, "Gap fillers");
        self.rider = Some((c.clone(), st.clone()));
        let board = StationBoard::new(c, st, is_korail(&c.line, &st.stop.code, st.outside));
        let own = signs(kit, c, st, net, Box::new(move |p| board.paint(p)), Some(&mut self.sheets));
        self.labels.take_head(&own);
        if hosts_island(&self.c, &self.st) {
            self.island.push((c.dir, own));
        }
    }
    /// Underground platforms with stairs up to a hall over their ceiling.
    fn plan_hall(&self) -> Option<Arc<concourse::Hall>> {
        let (c, st) = (&*self.c, &self.st);
        self.finish?;
        let (floor, y, wall) = (self.floor, self.y, self.wall);
        // The hall over platform 3 reaches across its road.
        let far_wall = if self.third { 2.45 } else { self.far_wall };
        let code = &*c.line.code;
        if ui_atrium(c, st) {
            return Some(keep_hall(c, st, plan_atrium(st, floor, y, wall, far_wall)));
        }
        // The other Ui stations with a hall upstairs. At Solbat Park to Hwagye
        // the gates stand on the platform's own level.
        if code == "Kl" && matches!(&*st.stop.code, "S110" | "S120" | "S121") {
            let flights = [wall + 1.06, far_wall - 1.06].map(|x| flight(st.d - 9.5, x, 2., y - floor));
            return Some(plan_hall(c, st, floor, y, wall, far_wall, flights.to_vec(), None, None));
        }
        // A pair of like islands shares one hall, with stairs from each. The
        // single platforms of the Eungam loop have one of their own. At Saejeol the
        // second platform is a side one, and the hall belongs to the island.
        let saejeol = code == "K6" && st.stop.code == "616";
        // So does that of any other island with a third road behind it.
        let own = saejeol || self.isle;
        let island = st.side > 0.;
        // Trains of Wonjong stop at the faces towards the middle, those of the others outside.
        let inner = code == "Ki" && st.siding.as_deref() == Some("inner");
        let twins = inner
            || matches!(code, "K5" | "K6" | "K7" | "Ka" | "Ki")
                && st.side > 0.
                && matches!(st.siding.as_deref(), Some("outer" | "middle"))
                && st.stop.code != "616";
        let flank = island && st.siding.as_deref() == Some("flank");
        let plain = !self.outdoor
            && (!self.stacked || self.single)
            && !self.nine
            && !self.gayang
            && self.custom_aprons.is_none()
            && self.fit.is_none()
            && self.looped.is_none()
            && (!self.mixed || own)
            && code != "Kl"
            && (matches!(st.siding.as_deref(), None | Some("through")) || flank || twins || own)
            && (st.half > 28. || code == "Kn" || code == "Kb" && self.fitted.is_some() && incheon2_hall(st))
            && !konkuk(c, st)
            && !matches!(&*st.stop.code, "709" | "142" | "728");
        if !plain {
            return None;
        }
        let tall = hall_rise(code, &st.stop.code);
        let (flights, bank) = if self.fitted.is_some() {
            // The hall takes the bank of stairs which climbs along the track.
            let bank = match code {
                "Ka" => INCHEON1_BANK,
                "Ki" => SEOHAE_BANK,
                _ => 0.,
            };
            let aisle = if code == "Ki" { seohae_lane(&st.stop.code) } else { AISLE };
            let near = (wall - st.edge - aisle) / 2.;
            let paired = code == "Ki" && twins;
            let wide = if paired {
                WONJONG_WELL
            } else if island {
                BLOCK
            } else {
                -st.edge - aisle - wall
            };
            let isle = if inner { siding_at(c, st.d) } else { self.gap } / 2.;
            let axes = if paired {
                vec![isle + 0.05, wall + far_wall - isle + 0.05]
            } else if twins {
                vec![isle, wall + far_wall - isle]
            } else if island {
                vec![(wall + far_wall) / 2.]
            } else {
                vec![near, wall + far_wall - near]
            };
            let stairs: Vec<_> = axes.into_iter().map(|x| bank_flight(st.d + bank, x, wide)).collect();
            let (_, from, moving) = stairs[0];
            let from = if paired { from - WONJONG_EARLY } else { from };
            (stairs.into_iter().map(|s| s.0).collect(), Some(Bank { from, moving }))
        } else {
            // The opening takes in the escalators beside the stairs.
            let [low, width] = self.stair_well();
            let axes = if island && !twins || self.single || self.isle { vec![low] } else { vec![low, wall + far_wall - low] };
            let foot = st.d - 9.5 - stair_shift(code, &st.stop.code);
            let mut flights: Vec<_> = axes.into_iter().map(|x| flight(foot, x, width, y - floor)).collect();
            if self.mixed {
                let [low, width] = self.flanked(|| self.stair_well());
                flights.push(flight(st.d - 9.5, wall + far_wall - low, width, y - floor));
            }
            (flights, None)
        };
        if let Some(ahead) = two_flights(code, &st.stop.code) {
            let hall = concourse::hall_over(c, st, floor, y, wall, far_wall, flights, bank, tall);
            return Some(keep_hall(c, st, hall.heads_together(st.d + ahead)));
        }
        let shift = stair_shift(code, &st.stop.code);
        if shift > 0. {
            // 발치만 옮기고 개찰구와 그 바깥은 보통 자리에 둔다. 함께 옮기면 개찰구가 역의 가운데를 넘어 계단의 발치
            // 쪽에 선다. 상봉은 장암행 7-2번 문에서 75 m 앞(20166)의 승강기까지 개찰구 안쪽이다. 셈하면 가운데에서
            // 중화 쪽 27 m쯤이라 실제 개찰구는 더 멀 것이다. 여기서 개찰구의 자리는 추정이다.
            let mut hall = concourse::hall_over(c, st, floor, y, wall, far_wall, flights, bank, tall);
            hall.gate += shift;
            hall.z += shift;
            return Some(keep_hall(c, st, hall));
        }
        Some(plan_hall(c, st, floor, y, wall, far_wall, flights, bank, tall))
    }
    /// 마주 보는 두 계단의 가운데를 두고 반 바퀴 돌려 보는 배치. 첫 계단처럼 그리면 둘째 계단이 된다.
    fn turned_part(&self) -> Option<(Batch, f64)> {
        let middle = self.hall.get()?.middle()?;
        let part = Batch::new(&self.c, &self.batch.kit, "Second stairs").turned(Some([middle, self.wall + self.far_wall]));
        Some((part, middle))
    }
    /// `stair_shift`로 옮긴 계단의 발치와 꼭대기. 벽에 거는 것은 이 자리를 비킨다.
    fn moved_flight(&self) -> Option<[f64; 2]> {
        let shift = stair_shift(&self.c.line.code, &self.st.stop.code);
        self.hall.get().filter(|_| shift > 0.).map(|hall| [self.st.d - 9.5 - shift, hall.well[1]])
    }
    /// 대합실의 안쪽 승강기가 사진대로 서는 역에서 그 승강기가 내려오는 자리.
    fn hall_lift(&self) -> Option<f64> {
        let at = super::stations::k4_gwacheon::inner_lift(&self.c.line.code, &self.st.stop.code)?;
        self.hall.get().map(|hall| hall.track_d(hall.gate + at))
    }
    /// 둘째 계단의 꼭대기와 발치.
    fn second_flight(&self) -> Option<[f64; 2]> {
        self.hall.get()?.opposite_flight()
    }
    fn mirror_floor(&self) {
        let lamps = self.batch.lamps.take().unwrap_or_default();
        if self.shine() == 0. {
            return;
        }
        let holes: Vec<_> = self.pits().iter().map(|p| Hole { from: p.from, to: p.to, left: p.x - p.half, right: p.x + p.half }).collect();
        // From one end wall to the other, or the images hang over the track bed beyond.
        let (a, z) = (self.a + 0.15, self.z - 0.15);
        let floors: Vec<_> = self.aprons.borrow().iter().map(|p| Floor { left: p.left, right: p.right, a, z }).collect();
        mirror_lamps(&self.batch, &lamps, &floors, self.floor, self.shine(), &holes);
    }
    /// How clearly the stone shows the lamps, from the photographs of each line.
    fn shine(&self) -> f64 {
        let (code, id) = (&*self.c.line.code, &*self.st.stop.code);
        if let Some(own) = floor_hue::own_shine(code, id) {
            return own;
        }
        // Line 9 shows crisp lines of light too: photos 233, 28553, 30203 and 23480.
        if self.nine || floor_finish(code, id, false) == platform_finish::GLOSS_PAVING {
            return 3.;
        }
        // Sangok, Seongnam, the Byeollae extension and the halls of Incheon Line 1
        // outside the list there have the stone without the polish.
        let dull = match code {
            "K7" => id >= "760",
            "K8" => id.parse::<u32>().is_ok_and(|n| n < 810),
            "Ka" => true,
            _ => false,
        };
        if !dull && self.finish.is_some() { 2. } else { 1. }
    }
    fn dress(&self) -> Dress {
        let (near, survey, [tiles, trim, _, ceiling]) = (&self.details[0], &self.survey, self.palette);
        if self.outdoor {
            return deck_dress(&self.c.line.code, &self.st);
        }
        let code = &*self.c.line.code;
        let common = platform_details(code, &self.st.stop.code, 0.);
        // Nearly every hall of Line 9 has broad round columns and no coloured
        // stripe: photos 30259, 30205 and 28159.
        if self.nine {
            return Dress {
                finish: NINE_FINISH,
                wall: 0xe6e7e5,
                line: 0xd3d3ce,
                post: 0xe9eae8,
                floor: 0xcfcfca,
                ceiling: NINE_CEILING,
                round: true,
            };
        }
        // White panels and stout round columns in every hall of the Shinbundang
        // line: photos 41706, 25887, 43757 and 44768.
        if code == "Kg" && self.fit.is_some() {
            return Dress {
                finish: NINE_FINISH,
                wall: 0xe9eae9,
                line: 0xd9dad8,
                post: 0xeeefee,
                floor: 0xc6c4be,
                ceiling: NINE_CEILING,
                round: true,
            };
        }
        // The halls of the Incheon, Seohae and Ui lines stand on stout round
        // columns. So do those of the Gimpo Goldline and the airport railway.
        let own = matches!(code, "Ke" | "Km");
        let stout = own || self.fitted.is_some() || code == "Kl";
        let mut finish = self.finish.expect("only finished platforms have a hall");
        if stout {
            finish.radius = if own { 0.72 } else { 0.6 };
            // Rough stone blocks line the hall of Jeongneung (26650, 40466).
            if code == "Kl" && self.st.stop.code == "S119" {
                finish.wall = Wall::Granite;
            }
        }
        Dress {
            finish,
            wall: near.tile.or(survey.tile).unwrap_or(tiles),
            line: trim,
            post: near.post_color.or(survey.post_color).unwrap_or(tiles),
            floor: near.floor.or(survey.floor).unwrap_or(0xffffff),
            ceiling: common.ceiling.or(survey.ceiling).unwrap_or(ceiling),
            round: stout || near.round.or(survey.round).or(finish.round).unwrap_or(false),
        }
    }
    /// `guide`: the plate and the panel, where no other train of this spot brings them.
    /// `sign`: whether the plate at the rails is that of this train.
    fn stop_guide(&self, b: &Batch, at: &Platform, heads: &[(&Course, &Platform)], guide: Option<(Mat, Option<(Mat, Color)>)>, sign: bool) {
        let (st, c) = (&self.st, &self.c);
        let stop = &*st.stop.code;
        if st.siding.as_deref() == Some("bypass")
            || self.gyeongin && st.side < 0. && self.aprons.borrow().first().is_some_and(|p| p.fence != 0.)
        {
            return;
        }
        if self.custom_aprons.is_some() && c.track.han.as_ref().is_some_and(|h| h.road == "main") || stop == "142" && st.side == 1. {
            return;
        }
        if stop == "139" && [st, at].iter().any(|st| st.platform.as_deref() == Some("8")) {
            return;
        }
        if let Some((plate, display)) = guide {
            fit_stop_guide(b, at, plate, display);
        }
        super::props::platform_sites::fit(b, at, heads);
        if sign {
            super::props::stop_sign_kr::fit(b, at);
        }
    }
    /// Count texture repeats from the station. Joints laid out from the far
    /// end of a long line fray where 32-bit coordinates run out of digits.
    fn origin(&self, pitch: f64) -> f64 {
        if self.finish.is_some() { js::round(self.st.d / pitch) * pitch } else { 0. }
    }
    /// Finish of the wall on the near side of the station or on the far one.
    fn wall_look(&self, sign: f64) -> (PlatformDetails, Option<&'static WallPattern>, Option<Wall>) {
        let pattern = self.finish.and_then(|_| wall_pattern(&self.c.line.code, &self.st.stop.code, sign * self.c.dir));
        let kind = pattern.and_then(|p| p.wall).or(self.finish.map(|f| f.wall));
        (self.details[(sign < 0.) as usize], pattern, kind)
    }
    fn wall_finish(&self) -> Mat {
        if let Some(finish) = &self.finish {
            finish.wall.material()
        } else if self.luxury {
            Mat::PORCELAIN
        } else if self.historic {
            Mat::TILE
        } else if self.metal {
            Mat::CEMENT
        } else {
            Mat::TILE
        }
    }
    fn platform(&self) {
        let &Core {
            batch: ref b,
            a,
            z,
            wall,
            far_wall,
            side,
            gap,
            y,
            floor: f,
            ref st,
            edge: e,
            ..
        } = self;
        if st.stop.code == "142" && self.c.line.code == "K1" {
            return;
        }
        if st.stop.code == "728" && self.c.line.code == "K7" {
            return;
        }
        let [tiles, trim, dark, _] = self.palette;
        // Seoul's blocks are ochre, not the lemon yellow of Tokyo.
        let tactile = self.yellow();
        let polished = self.c.line.code == "Kg" && ["D09", "D10"].contains(&&*st.stop.code);
        let luminous = |d: f64, _x: f64, _y: f64| {
            let pool = js::pow(js::cos((d - st.d) * js::PI / 5.8), 2.);
            let side_light = 0.35 + 0.5 * pool;
            (0.91 + side_light * 0.39)
                * (if self.finish.is_none() && ["G09", "G10", "E28"].contains(&&*st.stop.code) {
                    1.25
                } else {
                    1.
                })
        };
        let yard = self.c.line.code == "K9" && st.stop.code == "901";
        let sheltered = arex_surface(&self.c, st);
        let maglev = maglev_stop(&self.c, st).then(|| maglev_floor(st));
        let gain = if polished { 1.12 } else { 1. };
        let floor_light = |d, x, y| luminous(d, x, y) * gain;
        // Tactile pads at the doors only, laid by the station's own model.
        let amber = !WEB_LOOK && self.c.line.code == "Kd" && st.stop.code == "K233";
        let own_pads = sheltered || yard || amber || self.outdoor && orange_pads(&self.c.line.code, &st.stop.code) || self.c.line.code == "Km";
        let paved = self.finish.is_some();
        let pattern = floor_pattern(&self.c.line.code, &st.stop.code);
        let university = konkuk(&self.c, st);
        let dangsan = self.c.line.code == "K2" && st.stop.code == "237";
        let shed = elevated(&self.c, st).is_some();
        let look = line_two_look(&self.c, st);
        let suspended = university || dangsan || shed;
        let geumjeong = &*st.stop.name == "금정" && st.layout.as_deref() == Some("twin");
        let apron = |left: f64, right: f64, fence: Option<f64>| {
            let fence = fence.unwrap_or(if side > 0. || st.siding.as_deref() == Some("inner") {
                0.
            } else if left == wall {
                -1.
            } else {
                1.
            });
            self.aprons.borrow_mut().push(Apron { left, right, fence });
            let detail = if side > 0. && !matches!(st.siding.as_deref(), Some("outer" | "middle" | "beside")) {
                platform_details(&self.c.line.code, &st.stop.code, 0.)
            } else {
                self.details[((left + right) / 2. > self.platform_axis) as usize]
            };
            let base = if self.gyeongin { -0.59 } else { -0.39 };
            let down = self.pits().into_iter().find(|p| p.x > left && p.x < right);
            let wells = if self.outdoor { stair_wells(&self.c, st) } else { self.pit_wells() };
            if !suspended {
                pierce(a, z, left, right, &wells, &[well_centre(&self.c, st, left, right)], |u, v, l, r| {
                    // The lip of the slab follows the platform edge, not the stair opening.
                    // The rear wall of an open platform stands on its outer face.
                    let ll = left + if self.outdoor && fence < 0. { 0.03 } else { 0. };
                    let rr = right - if self.outdoor && fence > 0. { 0.03 } else { 0. };
                    let mut line = Vec::with_capacity(6);
                    if l == left {
                        line.extend([P3(ll, base, 0.17), P3(ll, 0.37, 0.38), P3(ll + 0.135, f - 0.15, 0.54)]);
                    } else {
                        line.extend([P3(l, base, 0.17), P3(l, f - 0.15, 0.54)]);
                    }
                    if r == right {
                        line.extend([P3(rr - 0.135, f - 0.15, 0.54), P3(rr, 0.37, 0.38), P3(rr, base, 0.17)]);
                    } else {
                        line.extend([P3(r, f - 0.15, 0.54), P3(r, base, 0.17)]);
                    }
                    b.sweep(Mat::CEMENT, u, v, &line, 0xa4a39d, 2., 3.2);
                });
            }
            let floor = |start: f64, end: f64, l: f64, r: f64| {
                // Carry the opening through the full depth of the suspended slab.
                if suspended {
                    b.sweep(
                        Mat::CEMENT,
                        start,
                        end,
                        &[P(l, f - 0.15), P(l, -1.36), P(r, -1.36), P(r, f - 0.15), P(l, f - 0.15)],
                        0xa4a39d,
                        2.,
                        3.2,
                    );
                }
                // Keep the floor profile monotone beside the stair openings.
                let scale = js::min(1., (r - l) / 2.2);
                let laid = look.map(|look| look.floor).or(self.finish.and_then(|p| p.floor));
                // The floor of Jangam is one rough pour without joints.
                let poured = self.c.line.code == "K7" && st.stop.code == "709";
                // The Bucheon and Byeollae extensions are paved with 0.6 m slabs.
                let code = st.stop.code.parse().unwrap_or(f64::NAN);
                let large = self.c.line.code == "K7" && code >= 751. || self.c.line.code == "K8" && code < 810.;
                let repeat = if poured {
                    2.
                } else if dangsan {
                    ((right - left) / 2. + 1.08) * 4. / 13.
                } else if let Some(laid) = laid {
                    laid.repeat()
                } else if floor_hue::grained(&self.c.line.code, self.nine) {
                    platform_finish::GRAIN_PITCH
                } else if large {
                    2.4
                } else if paved {
                    platform_finish::PAVING_PITCH
                } else {
                    2.12
                };
                hued(b, &self.c.line.code, self.nine, self.fit.is_some()).sweep_with(
                    if poured {
                        Mat::CEMENT
                    } else if dangsan {
                        mat("dangsan-floor")
                    } else if let Some(laid) = laid {
                        line_two_finish(&b.kit, laid)
                    } else if floor_hue::grained(&self.c.line.code, self.nine) {
                        floor_hue::granite(&st.stop.code, self.nine)
                    } else if paved {
                        floor_finish(&self.c.line.code, &st.stop.code, self.outdoor)
                    } else {
                        Mat::GRANITE
                    },
                    start,
                    end,
                    &[
                        P3(l, f - 0.16, 0.55),
                        P(l, f),
                        P3(l + 0.31 * scale, f, 0.9),
                        P3(l + 1.05 * scale, f, 1.28),
                        P3((l + r) / 2., f, 1.1),
                        P(r - 0.45 * scale, f),
                        P(r, f),
                        P3(r, f - 0.16, 0.38),
                    ],
                    look.map(|look| look.paving).or(maglev).or((!WEB_LOOK && self.c.line.code == "Kk").then_some(0xa9a6a1)).or(self.fit.as_ref().map(|fit| fit.floor)).or(detail.floor).or(self.survey.floor).unwrap_or(if !WEB_LOOK && self.nine { 0xd0cdc8 } else { 0xffffff }),
                    repeat,
                    1.55,
                    Sweep {
                        lum: Some(&floor_light),
                        uv_origin: self.origin(repeat),
                        ..Default::default()
                    },
                );
            };
            if self.outdoor && below_concourse(st) {
                let mid = if shed { stair_axis(left, right, fence) } else { well_centre(&self.c, st, left, right) };
                let mut start = a;
                let usual = |d| Well::new(d, STAIR_HALF);
                let openings = if !wells.is_empty() {
                    wells.clone()
                } else if university {
                    konkuk_access(st).map(usual).to_vec()
                } else if dangsan {
                    Vec::new()
                } else {
                    vec![usual(platform_access(&self.c, st))]
                };
                // An escalator beside the stairs widens the opening towards the windows.
                let windows = if fence != 0. { fence } else if left < self.platform_axis { -1. } else { 1. };
                let [low, high] = match side_belt(&self.c, st).map(|belt| belt.opening()) {
                    Some(way) if windows > 0. => [Some(-way.inner), Some(way.outer)],
                    Some(way) => [Some(-way.outer), Some(way.inner)],
                    None => [None; 2],
                };
                for Well { d, half, .. } in openings {
                    floor(start, d - 7., left, right);
                    floor(d - 7., d + 7., left, mid + low.unwrap_or(-half));
                    floor(d - 7., d + 7., mid + high.unwrap_or(half), right);
                    start = d + 7.;
                }
                floor(start, z, left, right);
            } else if let Some(Pit { from, to, half, x, .. }) = down {
                floor(a, from, left, right);
                floor(to, z, left, right);
                floor(from, to, left, x - half);
                floor(from, to, x + half, right);
            } else {
                floor(a, z, left, right);
            }
            let hall = if left == wall {
                hall_at(self.form.as_ref(), st.d, wall, 1., Some(self.c.dir))
            } else if right == far_wall {
                hall_at(self.form.as_ref(), st.d, far_wall, -1., Some(self.c.dir))
            } else {
                None
            };
            if let Some(hall) = &hall {
                hall_floor(hall, floor);
            }
            if let Some(border) = look.and_then(|look| look.border) {
                // Polished granite between the screen doors and the brick paving.
                let x = if fence < 0. { right } else { left };
                b.sweep_with(
                    Mat::GRANITE,
                    a,
                    z,
                    &[P(x + fence * 0.05, f + 0.004), P(x + fence * 1.5, f + 0.004)],
                    border,
                    1.6,
                    1.55,
                    Sweep { lum: Some(&floor_light), ..Default::default() },
                );
            }
            if let Some(form) = &self.form {
                let inset = [left == wall, right == far_wall].map(|side| if side { 0.02 } else { 1.02 });
                let flank = self.mixed && right == far_wall;
                let [axis, width] = if flank { self.flanked(|| self.stair_well()) } else { self.stair_well() };
                let axis = if flank {
                    wall + far_wall - axis
                } else if side < 0. && left != wall {
                    gap - axis
                } else {
                    axis
                };
                let stairs = [st.d - 9.5 - stair_shift(&self.c.line.code, &st.stop.code), axis, width];
                let row = form.row.unwrap_or(2.35);
                let posts = (side < 0.).then(|| if left == wall { [right - row, -1.] } else { [left + row, 1.] });
                let pieces = down.map_or_else(|| vec![[a, z]], |p| vec![[a, p.from], [p.to, z]]);
                for [a, z] in pieces {
                    form_floor(b, form, a, z, [left, right], f, inset, Some(stairs), posts, st.d);
                }
                // 둘째 계단의 발치에도 같은 길을 놓는다.
                if let (Some([_, s]), Some((part, _))) = (posts, form.lane_foot.and_then(|_| self.turned_part())) {
                    foot_path(&part, form, [left, right], f, stairs, s);
                    b.append(part.finish());
                }
                if let Some(Pit { from, to, half, x, .. }) = down {
                    let form = Form { lane: None, ..*form };
                    form_floor(b, &form, from, to, [left, x - half], f, [1.02, 0.11], None, None, st.d);
                    form_floor(b, &form, from, to, [x + half, right], f, [0.11, 1.02], None, None, st.d);
                }
            }
            if let Some(inlay) = self.finish.and_then(|p| p.inlay).filter(|_| !self.outdoor) {
                // Dark granite bands cross the platform at every column.
                let feet = || js::upto(-js::floor((st.half - 3.) / 6.2), f64::INFINITY, 1.).take_while(|i| i * 6.2 < st.half - 3.);
                let mid = (left + right) / 2.;
                let margin = if self.finish.is_some_and(|p| p.doors == Some(Doors::Pads)) { 0.24 } else { 1.9 };
                for i in feet() {
                    b.face(platform_finish::PAVING, st.d + i * 6.2, mid, f + 0.003, right - left - margin, 0.6, 0., inlay, -HALF);
                }
                if side > 0. && self.finish.is_some_and(|p| p.clad == Clad::Bond) {
                    // Another band joins the columns, over a square around each foot.
                    b.sweep(platform_finish::PAVING, a, z, &[P(mid - 0.3, f + 0.005), P(mid + 0.3, f + 0.005)], inlay, 1.6, 3.2);
                    for i in feet() {
                        b.face(platform_finish::PAVING, st.d + i * 6.2, mid, f + 0.007, 1.8, 1.8, 0., inlay, -HALF);
                    }
                }
            }
            super::stations::survey_rest::floor(b, &self.c.line.code, &st.stop.code, [a, z], down.map(|p| [p.from, p.to]), [left, right], f, st.d, &floor_light, fence);
            if let Some(pattern) = pattern.as_ref().filter(|_| self.finish.is_some()) {
                // Keep the inlay off the stair openings.
                let holes = if !self.outdoor || !below_concourse(st) || dangsan {
                    vec![]
                } else if university {
                    konkuk_access(st).to_vec()
                } else {
                    vec![platform_access(&self.c, st)]
                };
                let origin = self.origin(platform_finish::PAVING_PITCH);
                let mut start = a;
                for end in holes.iter().map(|d| d - 7.).chain([z]) {
                    if end > start {
                        lay_floor(b, pattern, start, end, [left, right], f, origin, &floor_light, fence);
                    }
                    start = end + 14.;
                }
            }
            for s in [-1., 1.] {
                if (geumjeong || detail.forest == Some(true) || look.is_some() || self.nine || self.fit.is_some()) && fence == s {
                    continue;
                }
                // No line along the wall there (2278, 6972, 6946, 6957).
                if !WEB_LOOK && self.c.line.code == "Kn" {
                    continue;
                }
                let x = if s < 0. { left + 0.3 } else { right - 0.3 };
                // The line along the wall breaks off at a hall or an opening.
                let beside_hall = hall.as_ref().filter(|h| js::abs(x - h.wall) < 0.4).map(|h| [h.from, h.to]);
                let open = beside_hall.or(down.filter(|p| js::abs(x - p.x) < p.half).map(|p| [p.from, p.to]));
                for [a, z] in open.map_or_else(|| vec![[a, z]], |[from, to]| vec![[a, from], [to, z]]) {
                    b.sweep(Mat::PAINT, a, z, &[P(x - 0.025, f + 0.003), P(x + 0.025, f + 0.003)], 0xebe7d6, 1., 3.2);
                }
            }
            for s in [-1., 1.] {
                if self.gayang {
                    continue;
                }
                let x = if s < 0. { left } else { right };
                if fence == s {
                    if self.gyeongin {
                        express_fence(b, a, z, x, s, f);
                        super::props::placing::platform::ends::warnings(b, &st.stop.code, a, z, x, s, f);
                    } else if bar_edge(&self.c, st) {
                        bar_fence(b, a, z, x, s, f);
                    } else {
                        continue;
                    }
                }
                if !self.nine && self.fit.is_none() && detail.forest != Some(true) && !own_pads && !self.door_pads && !self.padded {
                    let mark = x - s * 0.64;
                    let line1 = self.outdoor && self.c.line.code.starts_with("K1");
                    // One row of ochre studs on the Line 1 surface platforms (#20497, #20490, #285).
                    if line1 {
                        let studs = tactile_paving(b, mat("door-studs"), true);
                        // Dobongsan (#783, #26750): studs at the doors; the ochre row runs only at
                        // the ends of the platform, where it turns across it.
                        let ends = st.stop.code == "113";
                        let runs = if ends { vec![[a, a + 7.], [z - 7., z]] } else { vec![[a, z]] };
                        for [p, q] in runs {
                            b.sweep(studs, p, q, &[P(mark - 0.152, f + 0.0105), P(mark + 0.152, f + 0.0105)], 0xdba951, 0.304, 2.);
                        }
                        if ends && s < 0. {
                            for d in [a + 2.4, z - 2.4] {
                                b.sweep(studs, d - 0.152, d + 0.152, &[P(left + 0.8, f + 0.0105), P(right - 0.8, f + 0.0105)], 0xdba951, 0.304, 2.);
                            }
                        }
                    } else {
                    b.sweep(
                        tactile_paving(b, Mat::BUMPS, self.outdoor),
                        a,
                        z,
                        &[P(mark - 0.152, f + 0.0105), P(mark + 0.152, f + 0.0105)],
                        tactile,
                        0.304,
                        2.,
                    );
                    // One row of studs on the Gyeongui-Jungang and Gyeongchun lines.
                    let x2 = mark - s * 0.23;
                    if !matches!(self.c.line.code.get(..2), Some("Kc" | "Kf")) {
                    b.sweep(
                        tactile_paving(b, Mat::RIBS, self.outdoor),
                        a,
                        z,
                        &[P(x2 - 0.068, f + 0.009), P(x2 + 0.068, f + 0.009)],
                        tactile,
                        0.29,
                        2.,
                    );
                    }
                    }
                }
                let strip = x - s * 0.042;
                if WEB_LOOK || self.c.line.code != "Kn" {
                    b.sweep(
                        Mat::BASE,
                        a,
                        z,
                        &[P(strip - 0.034, f + 0.005), P(strip + 0.034, f + 0.005)],
                        0xe3e1d6,
                        1.,
                        3.2,
                    );
                }
                b.sweep(Mat::STEEL, a, z, &[P(x + s * 0.01, 0.72), P(x + s * 0.01, 0.77)], 0xb3bcc5, 1., 3.2);
                let shine = if university { (right - left) / 2. - 1.08 } else { 2.48 };
                let gleam = |start: f64, end: f64, reach: f64| {
                    if self.outdoor && reach > 1.3 {
                        b.sweep(Mat::REFLECTION, start, end, &[P(x - s * 1.27, f + 0.022), P(x - s * reach, f + 0.022)], 0xe2ebff, 1., 3.2);
                    }
                };
                // No sheen in the air over the steps.
                let mut lit = a;
                for &Well { d, half, .. } in &wells {
                    let mid = well_centre(&self.c, st, left, right);
                    gleam(lit, d - 7., shine);
                    gleam(d - 7., d + 7., js::min(shine, js::abs(x - mid) - half));
                    lit = d + 7.;
                }
                gleam(lit, z, shine);
                if !self.turning(x) {
                    for d in js::upto(a + 0.3, z - 0.3, 0.75) {
                        b.box_(Mat::RUBBER, d, x - s * 0.13, f + 0.005, 0.18, 0.012, 0.055, 0x292f31);
                    }
                }
            }
            let railway = matches!(self.c.line.code.get(..2), Some("Kc" | "Kf"));
            let unmarked = self.finish.is_some_and(|p| p.lead || railway && !p.guide);
            if self.finish.is_some_and(|p| p.trail) && side_belt(&self.c, st).is_none() && (left == wall || right == far_wall) {
                let x = if left == wall { left + 0.95 } else { right - 0.95 };
                b.sweep(tactile_paving(b, Mat::RIBS, self.outdoor), a, z, &[P(x - 0.15, f + 0.009), P(x + 0.15, f + 0.009)], TACTILE_TINT, 0.3, 3.2);
            }
            if !self.nine
                && self.fit.is_none()
                && !own_pads
                && !self.gayang
                && !dangsan
                && !geumjeong
                && detail.forest != Some(true)
                && (stairwell(&self.c, st).outer < 1.1 || twin_well(&self.c, st).is_some() || super::stations::arex_belts::belts(&self.c, st).is_some())
                && !one_guide(&self.c.line.code, &st.stop.code)
                && look.is_none()
                && !(self.outdoor && self.c.line.code.starts_with("K1"))
                && (self.outdoor && !self.padded && !unmarked && !matches!(&*self.c.line.code, "K3" | "K4") || self.finish.is_none_or(|p| p.guide))
                && (left == wall || right == far_wall)
            {
                // On the raised platforms of Incheon Line 2 it runs beside the doors (#19363, #423).
                let doors = !WEB_LOOK && self.c.line.code == "Kb";
                let x = match (left == wall, doors) {
                    (true, false) => left + 1.45,
                    (false, false) => right - 1.45,
                    (true, true) => right - 1.45,
                    (false, true) => left + 1.45,
                };
                let strip = [P(x - 0.15, f + 0.009), P(x + 0.15, f + 0.009)];
                // Older stations keep their pale guiding slabs instead of yellow ones.
                match detail.guide {
                    None => {
                        // At Namwirye the guiding path only serves the middle of the platform.
                        let half = if self.outdoor && self.door_pads { 40. } else { st.half + 100. };
                        b.sweep(tactile_paving(b, Mat::RIBS, self.outdoor), js::max(a, st.d - half), js::min(z, st.d + half), &strip, if self.warm() { self.yellow() } else { color(TACTILE_TINT) }, 0.3, 3.2);
                    }
                    Some(color) => b.sweep(Mat::BASE, a, z, &strip, color, 1., 3.2),
                }
            }
        };
        if let Some(aprons) = &self.custom_aprons {
            for p in aprons {
                apron(p.left, p.right, Some(p.fence));
            }
        } else if self.isle {
            apron(siding_at(&self.c, st.d) + e, -e, Some(0.));
            apron(gap + e, far_wall, Some(1.));
        } else if self.mixed {
            apron(e, gap - e, None);
            let fourth = crate::seoul::map::l1::fourth_at_byeongjeom(&self.c, st);
            apron(gap_at(&self.c, st.d) + e, far_wall, Some(if fourth.is_some() { 0. } else { 1. }));
        } else if matches!(st.siding.as_deref(), Some("outer" | "middle")) {
            let right = gap_at(&self.c, st.d);
            let bars = bar_edge(&self.c, st);
            apron(e, gap - e, bars.then_some(1.));
            apron(right - gap + e, right - e, bars.then_some(-1.));
        } else if st.siding.as_deref() == Some("inner") {
            let extra = siding_at(&self.c, st.d);
            apron(extra + e, -e, None);
            apron(gap + e, gap - extra - e, None);
        } else if st.siding.as_deref() == Some("bypass") {
            let extra = siding_at(&self.c, st.d);
            apron(wall, extra - e, None);
            apron(gap - extra + e, far_wall, None);
        } else if matches!((&*self.c.line.code, &*st.stop.code), ("K7", "709") | ("KcN", "K336"))
            || (&*self.c.line.code, &*st.stop.code) == ("Kc", "K138") && self.c.line.shared
        {
            if side > 0. {
                apron(e, far_wall, Some(1.));
            } else {
                apron(wall, -e, Some(-1.));
            }
        } else if matches!((&*self.c.line.code, &*st.stop.code), ("Kf", "K117") | ("Kd", "K209")) || at_seoul_bay(&self.c, st) {
            // Trains of the other line stand at the far face, or those of the main line at Seoul.
            if side > 0. {
                apron(e, far_wall, Some(0.));
            } else {
                apron(wall, -e, Some(0.));
            }
        } else if self.single && side > 0. {
            apron(e, far_wall, Some(1.));
        } else if side > 0. {
            apron(e, gap - e, None);
        } else {
            apron(wall, -e, None);
            if !self.stacked {
                apron(gap + e, far_wall, None);
            }
        }
        if self.gyeongin {
            // The Oryu-dong freight yard spans the station and already owns
            // the continuous formation under the main lines.
            if st.stop.code == "144" {
                return;
            }
            let left = js::min(0., siding_at(&self.c, st.d));
            let right = gap_at(&self.c, st.d) - left;
            let mids = well_centres(&self.c, st, &self.aprons.borrow());
            pierce(a, z, left - 2.62, right + 2.62, &stair_wells(&self.c, st), &mids, |u, v, l, r| {
                gyeongin_bed(b, u, v, &|_| l + 2.62, &|_| r - 2.62);
            });
        } else if suspended {
            b.sweep(Mat::BED, a, z, &[P(-e, -0.41), P(gap + e, -0.41)], 0x4f4e4c, 2.8, 3.2);
            b.sweep(
                Mat::CEMENT,
                a,
                z,
                &[P(-e, -1.36), P(-e, -0.42), P(gap + e, -0.42), P(gap + e, -1.36)],
                0x767771,
                2.2,
                3.2,
            );
        } else if &*st.stop.name != "능곡" || !self.c.line.shared {
            let wells = if self.outdoor { stair_wells(&self.c, st) } else { self.pit_wells() };
            let mids = well_centres(&self.c, st, &self.aprons.borrow());
            // As far as the road behind a shared island.
            let beyond = far_face(&self.c, st).map_or(0., |face| -face.s * (e + 2.48));
            // On the ground the gravel of the tracks runs on between them; a dark grimy sheet lay
            // over it, seen from the footbridges and past the ends of the low islands.
            let (key, tone, tile) =
                if self.outdoor && gravelled(&self.c, &st.stop.code) { (ballast(&b.kit), 0xb9b2a4, 1.48) } else { (Mat::BED, 0x4f4e4c, 2.8) };
            for [a, z, wall, far_wall] in self.halls() {
                pierce(a, z, wall + js::min(0., beyond), far_wall + js::max(0., beyond), &wells, &mids, |u, v, l, r| {
                    b.sweep(key, u, v, &[P(l, -0.41), P(r, -0.41)], tone, tile, 3.2);
                });
            }
        }
        if self.outdoor || self.gayang {
            return;
        }
        jongno_posts(b, st, a, z, f, y);
        if let Some(plan) = &self.looped {
            loop_road(b, st, plan, a, z, y);
        }
        if self.nine {
            let aprons = &*self.aprons.borrow();
            let hall = self.hall.get_or_init(|| nine_concourse(&self.c, st, aprons, [f, y], [wall, far_wall]));
            self.keep(nine_station(b, st, aprons, &self.labels, [a, z], [f, y], [wall, far_wall], Some(hall)));
            return;
        }
        if let Some(fit) = &self.fit {
            let aprons = &*self.aprons.borrow();
            let hall = fit_hall(&self.c, st, fit, aprons, f, y, wall, far_wall);
            if let Some(mut hall) = hall {
                hall.tall = hall_rise(&self.c.line.code, &st.stop.code);
                self.hall.get_or_init(|| keep_hall(&self.c, st, hall));
            }
            let hall = self.hall.get().map(|hall| &**hall);
            fit_station(b, st, fit, aprons, &self.labels, a, z, f, y, wall, far_wall, hall);
            return;
        }
        if let Some(fitted) = &self.fitted {
            let (aprons, labels) = (&*self.aprons.borrow(), &self.labels);
            match fitted {
                Fitted::Incheon1(plan) => self.keep(incheon1_interior(b, st, plan, aprons, labels, a, z, f, y)),
                Fitted::Incheon2(plan) => incheon2_interior(b, st, plan, aprons, labels, a, z, f, y),
                Fitted::Seohae(interior) => seohae_interior(b, st, interior, aprons, labels, a, z, f, y),
            }
            return;
        }
        let ginza = st.stop.code == "G09";
        let kyobashi = st.stop.code == "G10";
        if let Some(form) = self.form.as_ref().filter(|_| (side < 0. || self.mixed) && !self.stacked) {
            // Piers stand between the two running roads which lie side by side.
            let twice = if self.mixed && !self.isle { gap + gap_at(&self.c, st.d) } else { gap };
            form_piers(b, form, a, z, st.d, twice, y, &st.stop);
            if form.pier.is_some() {
                let at = |i: Option<usize>| i.and_then(|i| self.c.stations.get(i)).map(|s| &s.stop);
                let size = super::stations::platform_form::pier_size(&self.c.line.code, form.roundel, twice);
                super::stations::k6_east::pier_signs(b, [a, z, st.d], twice, size, &st.stop, at(st.index.checked_sub(1)), at(Some(st.index + 1)));
            }
            form_between(b, form, a, z, st.d, twice, y);
        }
        let third = third_ends(&self.c, st);
        if let (Some(_), Some(form)) = (third, platform_form("K2D", &st.stop.code)) {
            // Between platform 3 of Sindorim and the loop stands a row of piers with
            // round name plates. That it goes on past the platform is an estimate.
            let end = outer_end(&self.c, st).unwrap_or(if self.c.dir > 0. { z } else { a });
            let [from, to] = if self.c.dir > 0. { [a, end] } else { [end, z] };
            form_piers(b, &form, from, to, st.d, siding_at(&self.c, st.d), y, &st.stop);
        }
        let metro = side < 0. && self.finish.is_some() && matches!(self.c.line.code.as_bytes(), [b'K', b'1'..=b'4' | b'l', ..]);
        // The wall of a station can step forward past the stairs.
        let second = second_phase(&self.c.line.code, &st.stop.code);
        let sides = |x, s| wall_runs(self.form.as_ref(), a, z, st.d, x, s, Some(self.c.dir));
        // The wall across the third road has no platform and keeps its line.
        let mut runs = if self.isle { vec![WallRun { x: wall, s: 1., a, z }] } else { sides(wall, 1.) };
        runs.extend(sides(far_wall, -1.));
        if let halls @ [_, _] = &self.halls()[..] {
            // Past the end of the outer roads the walls stand beside the running ones.
            runs = halls.iter().flat_map(|&[a, z, l, r]| [WallRun { x: l, s: 1., a, z }, WallRun { x: r, s: -1., a, z }]).collect();
        }
        if self.third {
            runs.retain(|run| run.s > 0.);
        }
        if let Some([from, to]) = third {
            // Its own model has the wall behind platform 3.
            let left = |run: WallRun| if run.s > 0. && run.x == wall { vec![[run.a, js::min(run.z, from)], [js::max(run.a, to), run.z]] } else { vec![[run.a, run.z]] };
            let cut = |run: WallRun| left(run).into_iter().filter(|[a, z]| z - a > 0.01).map(move |[a, z]| WallRun { a, z, ..run });
            runs = runs.into_iter().flat_map(cut).collect();
        }
        for s in [1., -1.] {
            let open = ui_opening(&self.c, st, s);
            if self.finish.is_some() {
                let taken = match open {
                    Some([u, v]) => vec![[u - 0.2, v + 0.2]],
                    None if s > 0. => vec![[st.d - 12.6, st.d - 2.5], [st.d + 1.4, st.d + 2.9]],
                    None => vec![[st.d + 2.5, st.d + 12.6]],
                };
                ui_piers(b, st, &self.dress(), &taken, if s > 0. { wall } else { far_wall }, s, f, y);
            }
            let Some(open) = open else { continue };
            let WallRun { x, .. } = runs.remove(if s > 0. { 0 } else { runs.len() - 1 });
            runs.extend([WallRun { x, s, a, z: open[0] }, WallRun { x, s, a: open[1], z }]);
            ui_gates(b, open, x, s, f, y, &self.dress(), &self.labels, st.stop.code == "S111");
            super::stations::kw_ui::gate_room(b, &st.stop.code, open, x, s, f);
        }
        let inner = self.middle_walls();
        if let [near, _, far, _] = inner[..] {
            // Both ends of the rooms, and their inside for whoever walks into them.
            let (mid, wide) = ((near.x + far.x) / 2., far.x - near.x);
            let (_, pattern, kind) = self.wall_look(1.);
            let skin = pattern.and_then(|p| p.tile).or(self.survey.tile).unwrap_or(tiles);
            for WallRun { a, z, .. } in &inner[..2] {
                b.box_(kind.map_or_else(|| self.wall_finish(), Wall::material), (a + z) / 2., mid, (f + y) / 2., wide - 0.02, y - f, z - a - 0.02, skin);
            }
        }
        for (WallRun { x, s: sign, a, z }, inner) in runs.into_iter().map(|run| (run, false)).chain(inner.into_iter().map(|run| (run, true))) {
            // A wall in the middle of an island belongs to the road it looks at.
            let (detail, pattern, wall_kind) = self.wall_look(if inner { -sign } else { sign });
            let board = if inner { self.labels.name_inside(sign > 0., true) } else { self.labels.name_for(sign < 0.) };
            // Lamps hang over the platform only, and the doors keep their light from
            // the wall across the tracks. Through the glass it is close to black.
            let across = if inner { false } else if self.single { sign != -side } else if self.mixed { sign >= 0. } else { side >= 0. };
            let shut = !WEB_LOOK && self.korea && !self.outdoor && self.finish.is_some() && !self.stacked && across;
            let gain = if shut { 0.34 } else { 1. };
            let luminous = |d: f64, x: f64, y: f64| luminous(d, x, y) * gain;
            let wall_mat = wall_kind.map_or_else(|| self.wall_finish(), Wall::material);
            let forest = detail.forest == Some(true);
            let beside = if inner { true } else if self.single { sign == -side } else if self.mixed { sign < 0. } else { side < 0. };
            if beside && (self.single || !self.stacked) && (self.finish.is_some() || detail.bench.is_some() || detail.bench_seat_count.is_some()) {
                let bays: &[f64] = if st.half <= 20.8 { &[-14.1, 14.1] } else { &[-37.6, -18.8, 18.8, 37.6] };
                for &off in bays {
                    if self.moved_flight().is_some_and(|[foot, head]| st.d + off > foot - 2.5 && st.d + off < head + 1.3) {
                        continue;
                    }
                    if js::abs(off) + 2. < st.half && st.d + off > a && st.d + off < z {
                        self.bench(st.d + off, x + sign * 0.51, -sign);
                        if second && self.labels.charts.is_some() {
                            if js::abs(off) < 20. && st.d + off - 2.6 > a {
                                wire_basket(b, st.d + off - 2., x + sign * 0.42, f);
                            }
                            // Wall benches of Lines 5 and 6 stand two together.
                            if js::abs(off + 2.4) + 2. < st.half && st.d + off + 3.4 < z {
                                self.bench(st.d + off + 2.4, x + sign * 0.51, -sign);
                            }
                        }
                    }
                }
            }
            let high = if self.elevated {
                if self.shibuya { 1.68 } else { f + 1.63 }
            } else {
                y
            };
            let finish = if landmark(&st.stop.code).is_some() {
                tiles
            } else if self.luxury {
                0xb8c1ce
            } else {
                tiles
            };
            let plaque = self.labels.plaque.as_ref();
            let leaning = self.form.filter(|form| form.tilt && beside);
            let skin = pattern.and_then(|p| p.tile).or(detail.tile).or(self.survey.tile).unwrap_or(finish);
            if let Some(form) = leaning {
                let lean = LeanWall {
                    a,
                    z,
                    x,
                    sign,
                    f,
                    ceiling: f + form.height,
                    y: high,
                    key: wall_mat,
                    tile: tile_pitch(wall_kind, wall_mat),
                    color: skin,
                    dado: form.dado,
                    well: (sign > 0.).then_some([st.d - 9.8, st.d - 0.14]),
                };
                lean_wall(b, &lean);
            } else if let Some(panels) = plaque.and_then(|p| p.panels) {
                // Large panels behind the name strip. Keep their joints behind the
                // enamel bands and terminate them at the existing 4.7 m bay frames.
                let (pitch, count, shade) = panels;
                let face = x + 0.008 * sign;
                b.sweep_with(
                    Mat::PAINT,
                    a,
                    z,
                    &[
                        P3(x, -0.36, 0.19),
                        P3(x, 0.86, 0.52),
                        P3(x, 1.36, 0.86),
                        P3(x, 2.7, 1.05),
                        P3(x, high, 0.71),
                    ],
                    detail.tile.or(self.survey.tile).unwrap_or(shade),
                    1.4,
                    1.6,
                    Sweep {
                        lum: Some(&luminous),
                        ..Default::default()
                    },
                );
                let first = st.d - 2.38 - js::ceil(st.half / 4.7) * 4.7;
                let wide = 4.7 / count;
                if let Some(stripe) = plaque.and_then(|p| p.stripe) {
                    let q = face - 0.003 * sign;
                    let sheet = [P3(q, -0.36, 0.19), P3(q, 0.86, 0.52), P3(q, 1.36, 0.86), P3(q, 2.7, 1.05), P3(q, high, 0.71)];
                    for i in 0.. {
                        let d = first + wide * i as f64;
                        if d >= z {
                            break;
                        }
                        if i % 2 == 1 && d + wide > a {
                            let glow = Sweep { lum: Some(&luminous), ..Default::default() };
                            b.sweep_with(Mat::PAINT, js::max(a, d), js::min(z, d + wide), &sheet, stripe, 1.4, 1.6, glow);
                        }
                    }
                }
                for h in js::upto(2.49 - 2.5 * pitch, high, pitch) {
                    b.sweep(Mat::BASE, a, z, &[P(face, h), P(face, h + 0.009)], 0x696968, 1., 3.2);
                }
                for d in js::upto(first, z, wide) {
                    if d > a {
                        b.sweep(Mat::BASE, d - 0.004, d + 0.004, &[P(face, -0.36), P(face, high)], 0x686866, 1., 3.2);
                    }
                }
            } else {
                let tile_size = match wall_mat {
                    _ if let Some(kind) = wall_kind => kind.pitch(),
                    _ if plaque.is_some() => 2.4,
                    Mat::CEMENT => tile::CEMENT,
                    Mat::PORCELAIN => tile::PORCELAIN,
                    _ => tile::TILE,
                };
                let shade = wall_light(&self.c.line.code, high);
                b.sweep_with(
                    if detail.forest == Some(true) { Mat::BASE } else { wall_mat },
                    a,
                    z,
                    &shade.map(|(h, k)| P3(x, h, k)),
                    pattern.and_then(|p| p.tile).or(detail.tile).or(self.survey.tile).unwrap_or(finish),
                    tile_size,
                    1.6,
                    Sweep {
                        lum: Some(&luminous),
                        uv_origin: self.origin(tile_size),
                        ..Default::default()
                    },
                );
                if let Some(form) = &self.form {
                    let step = form.jut.map(|[from, _]| st.d + sign * from);
                    if step == Some(if sign > 0. { a } else { z }) {
                        let color = pattern.and_then(|p| p.tile).or(detail.tile).or(self.survey.tile).unwrap_or(finish);
                        form_step(b, form, st.d, if sign > 0. { wall } else { far_wall }, sign, f, high, wall_mat, tile_size, color);
                    }
                }
                let face = super::stations::line34_rest::Face { a, z, x, sign, floor: f, top: high, centre: st.d, beside, light: &luminous, shade: &shade };
                super::stations::k3_survey::platform(b, &st.stop.code, &face, &name_boards(st.d, st.half, z));
                let pattern = pattern.filter(|_| !super::stations::line34_rest::wall(b, &st.stop.code, &face));
                if let (Some(pattern), Some(wall)) = (pattern, wall_kind) {
                    let light = |d: f64| luminous(d, 0., 0.);
                    // The tiles of Jamwon end at the trim under the curve.
                    let head = self.form.as_ref().and_then(tile_head).map_or(high, |head| js::min(high, f + head));
                    paint_wall(
                        b,
                        pattern,
                        WallFace { a, z, x, sign, floor: f, foot: wall_patterns::FOOT, top: head, centre: st.d, half: st.half, dir: self.c.dir, wall, light: &light, shade: &shade },
                    );
                    platform_athletes(b, &st.stop.code, [a, z], x, sign, f, &name_boards(st.d, st.half, z));
                }
            }
            // In some bored halls the wall leans in from below the name band, and
            // everything on it follows.
            let bow = self.form.as_ref().filter(|_| beside).and_then(|form| {
                let aprons = self.aprons.borrow();
                let off = |p: &Apron| js::abs((p.left + p.right) / 2. - x);
                let near = aprons.iter().reduce(|p, q| if off(p) < off(q) { p } else { q })?;
                wall_lean(form, near.right - near.left, y - f)
            });
            let bands = if self.c.line.code == "Kl" {
                vec![(f + 0.022, 0.044, 0x5c5e61)]
            } else if forest {
                vec![(f + 0.054, 0.108, 0x626161)]
            } else if let Some(plaque) = plaque {
                // Low grey stone on the Sillim Line (41281, 2278, 6972, 6946).
                let foot = if !WEB_LOOK && self.c.line.code == "Kn" { 0x9a9893 } else { 0x2a2829 };
                [&[(f + 0.06, 0.12, foot)][..], &plaque.bands].concat()
            } else if ginza {
                vec![(0.89, 0.2, dark), (3.91, 0.255, trim), (3.73, 0.052, 0x908a7c)]
            } else if kyobashi {
                vec![(f + 0.11, 0.22, dark), (3.53, 0.17, 0x795d41), (3.76, 0.27, 0xb6a28a)]
            } else {
                vec![
                    (f + 0.11, 0.22, dark),
                    (f + 0.48, 0.056, trim),
                    (3.34, 0.11, trim),
                    (3.5, 0.03, dark),
                ]
            };
            if kyobashi {
                b.sweep(
                    Mat::STRIP,
                    a,
                    z,
                    &[P(x + 0.037 * sign, 3.35), P(x + 0.037 * sign, 3.53)],
                    0xffb260,
                    1.,
                    3.2,
                );
            }
            for &(height, size, color) in &bands {
                if height >= high || leaning.is_some() {
                    continue;
                }
                // Match the light level of the printed sign across wall joints.
                let enamel = plaque.is_some_and(|p| p.enamel) && height > f + 0.1;
                let q = x + 0.022 * sign;
                let light = if enamel { 0.647 } else { 1. };
                let line: Vec<_> = match bow {
                    Some(bow) => [-0.5, -0.25, 0., 0.25, 0.5]
                        .map(|o| P3(q + bow.at(height + size * o - f) * sign, height + size * o, light))
                        .to_vec(),
                    None => vec![P3(q, height - size / 2., light), P3(q, height + size / 2., light)],
                };
                let key = if enamel { Mat::STRIP } else { Mat::PAINT };
                b.sweep(key, a, z, &line, color, 1., if bow.is_some() { LEAN_STEP } else { 3.2 });
            }
            let hall = hall_at(self.form.as_ref(), st.d, if sign > 0. { wall } else { far_wall }, sign, Some(self.c.dir));
            if let Some(hall) = hall.filter(|hall| x == hall.rear) {
                let look = HallFinish {
                    f,
                    y,
                    top: high,
                    wall: wall_mat,
                    tile: wall_kind.map_or(1., Wall::pitch),
                    color: skin,
                    bands: &bands,
                    post_color: detail.post_color.unwrap_or(0xe6e4dc),
                    base: detail.base.unwrap_or(0x373433),
                    board: self.labels.transfer_down.unwrap_or(self.labels.exit),
                };
                wide_hall(b, &hall, &look);
            }
            if self.elevated {
                b.sweep(Mat::STEEL, a, z, &[P(x, high - 0.03), P(x, high + 0.065)], 0x777f86, 1., 3.2);
                if self.shibuya {
                    b.sweep(Mat::GLASS, a, z, &[P(x, high), P(x, 5.9)], 0xabcfe7, 1., 3.2);
                }
            }
            // The dado of a leaning wall leans with it.
            if let Some(form) = self.form.as_ref().filter(|_| leaning.is_none()) {
                if beside {
                    form_dado(b, form, a, z, x, sign, f, skin, st.d);
                } else {
                    form_outer(b, form, a, z, x, sign, f, y, detail.tile.or(self.survey.tile).unwrap_or(tiles));
                }
            }
            if beside {
                let ceiling = self.form.as_ref().map_or(high - f, |form| form.height);
                let boards = name_boards(st.d, st.half, z);
                super::stations::line2_rest::platform(b, &st.stop.code, &Side { a, z, x, sign, floor: f, ceiling, centre: st.d, half: st.half, boards: &boards });
                super::stations::line1_east_sites::platform(b, &st.stop.code, &Side { a, z, x, sign, floor: f, ceiling, centre: st.d, half: st.half, boards: &boards });
                super::stations::line1_rest::platform(b, &st.stop.code, &Side { a, z, x, sign, floor: f, ceiling, centre: st.d, half: st.half, boards: &boards });
                super::stations::k8_south::platform(b, &st.stop.code, &Side { a, z, x, sign, floor: f, ceiling, centre: st.d, half: st.half, boards: &boards });
                super::stations::kx_sillim::platform(b, &st.stop.code, &Side { a, z, x, sign, floor: f, ceiling, centre: st.d, half: st.half, boards: &boards });
                super::stations::k8_survey::platform(b, &st.stop.code, &Side { a, z, x, sign, floor: f, ceiling, centre: st.d, half: st.half, boards: &boards });
                super::stations::k5_walls::platform(b, &st.stop.code, &Side { a, z, x, sign, floor: f, ceiling, centre: st.d, half: st.half, boards: &boards });
                super::stations::line1_jongno_sites::platform(b, &st.stop.code, &Side { a, z, x, sign, floor: f, ceiling, centre: st.d, half: st.half, boards: &boards });
                side_platform(b, &st.stop.code, &Side { a, z, x, sign, floor: f, ceiling, centre: st.d, half: st.half, boards: &boards });
            }
            let facing = sign * HALF;
            // Count the boards that actually exist. A route map, exit or name
            // sign must not consume an advert slot. Opposite walls start two
            // campaigns apart, so the four faces of each pair show all four prints.
            let campaign = Cell::new((self.seed + (if sign == 1. { 0. } else { 2. })) % 4.);
            let mut open_bays = 0.;
            let posters = |d: f64, h: f64, inset: f64| {
                for dz in [-0.84, 0.84] {
                    b.box_(Mat::STEEL, d + dz, x + inset * sign, h, 0.105, 1.59, 1.59, 0x565d64);
                    b.face(
                        self.labels.ads[campaign.get() as usize],
                        d + dz,
                        x + (inset + 0.062) * sign,
                        h,
                        1.47,
                        1.47,
                        facing,
                        tint(0xffffff, 0.69),
                        0.,
                    );
                    campaign.set((campaign.get() + 1.) % 4.);
                }
            };
            let late = matches!(&*self.c.line.code, "K7" | "K8");
            let bare = matches!(&*self.c.line.code, "K5" | "K5M" | "K6" | "K7" | "K8") && !forest;
            // No posters are seen on the walls of the Byeollae extension.
            // The walls from Gangil to Hanam Geomdansan have no large route maps either.
            let plain = bare
                && st.stop.code.parse().is_ok_and(|n: f64| self.c.line.code == "K8" && n < 810. || self.c.line.code == "K5" && n > 553.);
            let kit = beside
                && leaning.is_none()
                && self.form.as_ref().is_none_or(|form| !form.bow)
                && metro_kit(&self.c.line.code, &st.stop.code);
            let first = st.d - js::floor((st.half - 3.) / 4.7) * 4.7;
            for (index, d) in js::upto(first, z - 2.06, 4.7).enumerate() {
                if d < a {
                    continue;
                }
                // The flight and the way out panel take this stretch of the near wall.
                let hall = self.hall.get();
                if self.c.line.code == "Kl" && (sign > 0. || hall.is_some()) && side < 0. && d > st.d - 13.5 && d < st.d - 2. {
                    continue;
                }
                if hall.is_some_and(|hall| hall.open.is_some()) && d > st.d - 22. && d < st.d - 2. {
                    continue;
                }
                if ui_opening(&self.c, st, sign).is_some_and(|gates| d > gates[0] - 2.2 && d < gates[1] + 2.2) {
                    continue;
                }
                // 둘째 계단이 벽을 가린다. 판이 걸치면 그 옆으로 반만 보인다.
                if self.second_flight().is_some_and(|[head, foot]| d + 2. > head && d < foot + 2.) {
                    continue;
                }
                if self.moved_flight().is_some_and(|[foot, head]| d + 2. > foot && d - 2. < head) {
                    continue;
                }
                // 대합실에서 내려온 승강기가 이 칸에 선다.
                if self.hall_lift().is_some_and(|at| js::abs(d - at) < 3.3) {
                    continue;
                }
                let index = index as f64;
                let slot = js::round((d - st.d) / 4.7) * self.c.dir;
                if beside && index % 3. != 1. && arched_bay(b, &st.stop.code, js::round((d - st.d) / 4.7)) {
                    platform_arch(b, d, x, sign, f, self.form.as_ref().map_or(high - f, |form| form.height));
                    continue;
                }
                let is_label = if forest { slot % 4. == 0. } else { js::abs(d - st.d) < 1. || index % 3. == 1. };
                if ginza {
                    // A continuous charcoal wall, silver street scenes and discreet
                    // joints. Alternating name boards, art and commercial panels.
                    let bay = index % 6.;
                    if (bay == 0. || bay == 3.) && d + 6.74 < z {
                        b.face(mat("street-print"), d + 2.35, x + 0.038 * sign, 2.26, 9.29, 2.91, facing, WHITE, 0.);
                        b.face(Mat::GLASS, d + 2.35, x + 0.043 * sign, 2.26, 9.29, 2.91, facing, 0x485667, 0.);
                    } else if bay == 2. || js::abs(d - st.d) < 1. || d + 2.52 > z {
                        b.box_(Mat::STEEL, d, x + 0.08 * sign, 2.48, 0.127, 0.846, 3.82, 0x44494d);
                        b.face(
                            self.labels.name_for(sign < 0.),
                            d,
                            x + 0.151 * sign,
                            2.48,
                            3.74,
                            0.775,
                            facing,
                            WHITE,
                            0.,
                        );
                    } else if bay == 5. {
                        posters(d, 2.48, 0.068);
                    }
                    for dz in [-0.026, 2.32] {
                        b.box_(Mat::BASE, d + dz, x + 0.047 * sign, 2.23, 0.016, 3.02, 0.018, 0x18191a);
                    }
                    continue;
                }
                if !self.elevated {
                    let h = 2.49;
                    if let (Some(plaque), true) = (plaque, is_label) {
                        let (width, height, h) = (plaque.width, plaque.height, plaque.at);
                        if let Some(edge) = plaque.edge {
                            b.box_(Mat::STEEL, d, x + 0.037 * sign, h, 0.074, height + 0.054, width + 0.054, edge);
                        }
                        // Allow for the chord of the board against a curved wall.
                        // At Yeonsinnae the arrow otherwise sinks into the colour band.
                        let flat = !WEB_LOOK && self.c.line.code == "Kn" && bow.is_none();
                        let (key, out) = (board, x + if flat { 0.014 } else { 0.078 } * sign);
                        if let Some(bow) = bow {
                            let plate = bent_plate(bow, h - f, height);
                            b.place_r(&plate, key, d, out, h, width, height, 1., WHITE, facing, 0., 0.);
                        } else {
                            b.face(key, d, out, h, width, height, facing, WHITE, 0.);
                        }
                        if !WEB_LOOK && bare && beside && !self.outdoor {
                            let bench = |at: f64| [-37.6, -18.8, 18.8, 37.6].iter().any(|off| js::abs(at - st.d - off) < 2.1);
                            let locker = |at: f64| [-25.85, 30.55].iter().any(|&o| js::abs(at - st.d - self.locker_bay(o)) < 1.4);
                            let free = |at: f64| at > a + 1. && at < z - 1. && !bench(at) && !locker(at);
                            let lean = bow.map_or(0., |lean| lean.at(2.38));
                            wall_safety(b, &st.stop.code, &Spot { d, x, sign, floor: f, top: self.form.map_or(high, |form| js::min(high, f + form.height)), lean }, (index / 3.) as usize, free);
                        }
                    } else if is_label {
                        b.box_(Mat::STEEL, d, x + 0.073 * sign, h, 0.126, 0.861, 3.96, 0x333c44);
                        b.face(
                            board,
                            d,
                            x + 0.145 * sign,
                            h,
                            3.83,
                            0.8,
                            facing,
                            WHITE,
                            0.,
                        );
                    } else if forest && js::abs(slot) != 10. {
                        let flip = if slot % 2. == 0. { self.c.dir } else { -self.c.dir };
                        forest_bay(b, d, x, sign, f, flip);
                    } else if plain || bare && if index % 5. == 2. { index % 10. != 2. } else { index % 6. != 0. } {
                        // Framed charts and emergency phones hang in some of the open bays,
                        // clear of the stairs.
                        if let Some(charts) = self.labels.charts.filter(|_| beside && second && (d < st.d - 14. || d > st.d + 3.)) {
                            if index % 6. == 5. {
                                wall_chart(b, &charts, d, x, sign, f, self.c.line.code == "K6", bow);
                            } else if index % 12. == 9. {
                                wall_phone(b, &charts, d, x, sign, f, bow);
                            } else if index % 12. == 3. {
                                wall_cabinet(b, d, x, sign, f, bow);
                            }
                        }
                    } else if !forest && index % 5. == 2. && (beside && second || metro && index % 10. != 2.) {
                        // Metro walls stay bare between a few framed charts. Lines 5 to 8
                        // carry the band, benches and few posters instead.
                    } else if index % 5. == 2. && beside || forest {
                        // Framed charts on Lines 7 and 8 are not wider than a pair of posters.
                        let w = if late { 2.9 } else { 4.53 };
                        if self.finish.and_then(|p| p.doors) == Some(Doors::Studs) {
                            b.box_(Mat::STEEL, d, x + 0.113 * sign, h, 0.2, w / 4. + 0.06, w + 0.05, 0xb4b8ba);
                        } else {
                            b.box_(Mat::PAINT, d, x + 0.113 * sign, h, 0.2, w / 4. + 0.12, w + 0.11, 0x32353d);
                        }
                        b.face(self.labels.map, d, x + 0.227 * sign, h, w, w / 4., facing, WHITE, 0.);
                    } else if !matches!(&*self.c.line.code, "Kc" | "Kl")
                        && !super::stations::kx_sillim::ours(b)
                        && !super::props::placing::platform::under::no_posters(&self.c.line.code, &st.stop.code)
                    {
                        // The Ui-Sinseol Line sells no advertising space on its platforms,
                        // and the walls from Hyochang Park to Gajwa hold only name boards
                        // and benches (18504, 360, 931).
                        posters(d, h, 0.061);
                    }
                    if kit && d > a + 3. && d < z - 3. {
                        let bare = is_label && self.form.as_ref().is_none_or(|form| form.dado.is_none());
                        let (at, tall) = plaque.map_or((2.49, 0.8), |plaque| (plaque.at, plaque.height));
                        wall_kit(b, slot, d, x, sign, f, bare.then_some(at - tall / 2. - 0.05), self.c.dir);
                    }
                    if self.finish.is_none() {
                        b.box_(Mat::BASE, d + 2.32, x + 0.023 * sign, high / 2., 0.048, high, 0.029, 0x62676b);
                    }
                    if self.luxury {
                        b.box_(Mat::STEEL, d + 2.22, x + 0.068 * sign, high / 2., 0.074, high, 0.1, 0x8a8172);
                    }
                } else {
                    b.box_(Mat::STEEL, d, x + sign * 0.15, high / 2. + 0.66, 0.17, high + 1.4, 0.14, 0x788282);
                    if is_label {
                        b.box_(Mat::PAINT, d, x + 0.21 * sign, 2.7, 0.11, 0.81, 3.64, 0x1a2025);
                        b.face(
                            self.labels.name_for(sign < 0.),
                            d,
                            x + 0.28 * sign,
                            2.7,
                            3.53,
                            0.735,
                            facing,
                            WHITE,
                            0.,
                        );
                    } else {
                        let bay = open_bays;
                        open_bays += 1.;
                        if bay % 3. == 0. {
                            // Paired clip frames on the column, keeping views between bays.
                            for dy in [-0.5, 0.5] {
                                b.box_(Mat::STEEL, d, x + 0.231 * sign, 2.58 + dy, 0.062, 0.069, 3.22, 0x73797a);
                            }
                            posters(d, 2.58, 0.317);
                        }
                    }
                }
            }
        }
    }
    /// The place of the outer triangles at the doors, where it was measured.
    fn outer(&self) -> Option<f64> {
        outer_triangles(&self.c.line, &self.st.stop.code).filter(|_| self.outdoor)
    }
    /// As `outer`, with half the row of slabs. The Seohae line was measured
    /// under the ground as well.
    fn slabs(&self) -> Option<[f64; 2]> {
        let (line, id) = (&self.c.line, &*self.st.stop.code);
        let at = outer_triangles(line, id).filter(|_| self.outdoor || line.code == "Ki")?;
        Some([at, platform_finish::slab_row(line, id)])
    }
    /// The gap fillers at every platform.
    fn gap_steps(&self) {
        let (st, f) = (&self.st, self.floor);
        let (own, own_st) = self.rider.as_ref().map_or((&self.c, st), |(c, st)| (c, st));
        // They belong to the platform. A train with its doors elsewhere has none,
        // unless it is the only one at this edge.
        let mut mine = gap_fillers(own, own_st);
        let mut placed: Vec<GapFiller> = vec![];
        for Caller { batch, st } in &self.callers {
            for at in gap_fillers(&batch.course, st) {
                if placed.iter().any(|b| at.beside(b) < 1.) {
                    continue;
                }
                // Those of the other trains stay folded in.
                match mine.iter().position(|b| at.beside(b) < 0.3) {
                    Some(k) => mine.swap_remove(k).draw(&self.steps, own, f),
                    None => at.draw(batch, &batch.course, f),
                }
                placed.push(at);
            }
        }
        let edge_at = |train: &Course, at: &Platform| display_beside(&self.c, st, train, at)[1];
        let here = edge_at(own, own_st);
        if self.callers.iter().all(|h| js::abs(edge_at(&h.batch.course, &h.st) - here) > 0.3) {
            mine.iter().for_each(|at| at.draw(&self.steps, own, f));
        }
    }
    /// Whether a train here stops at a platform whose doors cannot be drawn on the course
    /// of the model: the lower level of Guil, and the bend of platform 5 at Yeongdeungpo.
    fn aside(&self, h: &Caller) -> bool {
        if hosts_island(&self.c, &self.st) {
            return h.batch.course.line.code != self.c.line.code;
        }
        if self.c.line.code != "K1" || !self.labels.both() {
            return false;
        }
        match &*self.st.stop.code {
            "142" => h.batch.course.dir != self.c.dir,
            "139" => h.st.platform.as_deref() == Some("5"),
            _ => false,
        }
    }
    /// The edges of such platforms, each with the longest of its trains. The doors are laid once, by that one.
    fn doors_beside(&self) -> Vec<(f64, &Caller)> {
        let mut all: Vec<(f64, &Caller)> = vec![];
        for h in self.callers.iter().filter(|h| self.aside(h)) {
            let at = edge_beside(&self.c, &self.st, &h.batch.course, &h.st);
            match all.iter_mut().find(|(x, _)| js::abs(x - at) < 0.3) {
                Some(have) if have.1.batch.course.half_train < h.batch.course.half_train => *have = (at, h),
                Some(_) => {}
                None => all.push((at, h)),
            }
        }
        all
    }
    /// Which part of the doors at an edge of `c` opens, from one place to another, where a train
    /// shorter than those doors stops there: that of the player, or the one that comes the other way.
    fn opening(&self, c: &Course, st: &Platform, edge: f64) -> Option<[f64; 2]> {
        let (own, at) = self.rider.as_ref()?;
        // The edge bends away from the straight place of a head. Another edge is farther than this.
        const ROAD: f64 = 1.;
        let short = |train: &Course, at: &Platform| {
            let there = edge_beside(c, st, train, at);
            if at.bank.is_none() && train.half_train + 1. > c.half_train || js::abs(there - edge) > ROAD {
                return None;
            }
            let [a, z] = [-1., 1.].map(|s| beside(c, st, train, train.shift(at.berth, s * train.half_train), 0.)[0]);
            Some([js::min(a, z), js::max(a, z)])
        };
        let back = || {
            let other = own.track.lane.as_ref().map(|lane| &lane.course).or(own.track.facing.as_ref().map(|f| &f.0))?;
            short(other, &other.stations[other.stations.len() - 1 - at.index])
        };
        short(own, at).or_else(back)
    }
    /// The doors of such a platform, on the course of the train that stops there.
    fn doors_aside(&self, width: f64) {
        // They run the other way, so their boards are those of the far side.
        let mut labels = self.labels.clone();
        std::mem::swap(&mut labels.header, &mut labels.far_header);
        for (at, h) in self.doors_beside() {
            let (b, st, f) = (&h.batch, &h.st, self.floor);
            let (c, t) = (&b.course, &b.course.line.train);
            self.screened.borrow_mut().push(at);
            let mut positions = vec![];
            for i in js::upto(0., t.count, 1.) {
                let centre = c.car(st.berth, i);
                positions.extend(t.doors_of(i as usize).map(|dz| c.shift(centre, -dz)));
            }
            js::sort_by(&mut positions, |a, b| a - b);
            let row = (!Arc::ptr_eq(&self.slide_a.course, c)).then(|| Gates::new(b));
            let leaves = Some(row.as_ref().map_or([&self.slide_a, &self.slide_b], Gates::both));
            let (edge, s) = (st.side * st.edge, st.side);
            let island = self.island.iter().find(|(dir, _)| *dir == c.dir).map(|(_, own)| own);
            let labels = island.unwrap_or(&labels);
            // The screens are as long as the platform, although its trains are shorter. An estimate.
            let ends = if island.is_some() {
                [-1., 1.].map(|side| st.d + side * drawn_reach(c, st, side))
            } else {
                [-1., 1.].map(|side| platform_end(c, st, side))
            };
            station_doors(b, labels, &positions, edge, s, f, width, self.palette[1] as f64, ends[0], ends[1], leaves, self.opening(c, st, edge));
            let marks = if self.padded {
                Doors::Single
            } else if self.finish.and_then(|p| p.doors) == Some(Doors::Line) {
                Doors::Line
            } else {
                Doors::Studs
            };
            let patch = self.finish.is_some_and(|p| p.patch);
            doorway_marks(b, &positions, edge, s, f, width, self.y, marks, true, color(TACTILE_TINT), patch, None, self.slabs(), self.outdoor);
            if let Some(mut row) = row {
                row.edge = Edge::new(positions.iter().map(|d| b.coord(*d, edge, f)));
                self.batch.gates.borrow_mut().push(row);
            }
        }
    }
    fn platform_doors(&self) {
        let &Core {
            ref st,
            gap,
            batch: ref b,
            floor: f,
            ..
        } = self;
        let t = &self.c.line.train;
        let korea = self.c.line.code.starts_with("K");
        let full = korea || (self.c.line.code == "N" && st.i != 0);
        let width = js::max(1.96, t.door_width + 0.44);
        let top = f + (if full { 2.57 } else { 1.32 });
        let train_half = self.c.half_train;
        let mut start = self.a;
        let mut end = self.z;
        let mut extensions: Vec<(f64, f64, Vec<f64>)> = vec![];
        // On a map of its own the four-car Gwangmyeong shuttle stops in the middle of
        // platforms for ten cars, and towards one end at Guro. On the shared map the
        // doors are those of the long trains, and it stands at the front (seoul/berths.rs).
        // Leave all six unused bays closed.
        if self.c.line.code == "K1G" && st.bank.is_none() && (st.platform_length.is_some() || st.stop.code == "141") {
            for dir in [-1., 1.] {
                let count = if st.stop.code != "141" {
                    3.
                } else if dir == self.c.dir {
                    0.
                } else {
                    6.
                };
                if count == 0. {
                    continue;
                }
                let split = st.d + dir * train_half;
                let mut doors = vec![];
                for i in js::upto(0., count, 1.) {
                    for &dz in &t.doors {
                        doors.push(split + dir * (i + 0.5) * t.length - dz);
                    }
                }
                js::sort_by(&mut doors, |a, b| a - b);
                extensions.push((if dir < 0. { self.a } else { split }, if dir < 0. { split } else { self.z }, doors));
                if dir < 0. {
                    start = split;
                } else {
                    end = split;
                }
            }
        }
        // The gates of Line 9 were installed for eight cars, and those below
        // ground at Pangyo, Seongnam and Chowol go on past the trains of four.
        let mut spare = spare_cars(&self.c, st);
        spare.extend(super::stations::kh_survey::idle_cars(&self.c, st));
        for dir in [-1., 1.] {
            let cars = spare.iter().filter(|&&d| (d - st.d) * dir > 0.);
            let mut doors: Vec<f64> = cars.flat_map(|d| t.doors.iter().map(move |dz| d - dz)).collect();
            if doors.is_empty() {
                continue;
            }
            // At Gaehwa they end behind the first car.
            if let Some(last) = super::props::placing::platform::ends_gaehwa::screens(&self.c, st) {
                if dir < 0. {
                    start = last;
                } else {
                    end = last;
                }
                continue;
            }
            let split = st.d + dir * train_half;
            js::sort_by(&mut doors, |a, b| a - b);
            extensions.push((if dir < 0. { self.a } else { split }, if dir < 0. { split } else { self.z }, doors));
            if dir < 0. {
                start = split;
            } else {
                end = split;
            }
        }
        // Some screens end in a service door before the platform does.
        if extensions.is_empty()
            && let Some([a, z]) = super::props::placing::platform::ends::span(&self.c, st)
        {
            start = a;
            end = z;
        }
        let mut positions: Vec<f64> = vec![];
        // The doors of the opposite road, whose rails differ in length on a bend.
        let mut beside: Vec<f64> = vec![];
        if self.c.track.beside_run.is_some() {
            for i in js::range(0., t.count) {
                let centre = self.c.car_beside(st.d, i);
                beside.extend(t.doors_of(i as usize).map(|dz| self.c.shift_beside(centre, -dz)));
            }
            beside.sort_by(f64::total_cmp);
        }
        for i in js::upto(0., t.count, 1.) {
            let centre = self.c.car(st.d, i);
            positions.extend(t.doors_of(i as usize).map(|dz| self.c.shift(centre, -dz)));
        }
        self.gap_steps();
        js::sort_by(&mut positions, |a, b| a - b);
        let (side, edge) = (self.side, self.edge);
        // The other roads of Line 1 have lengths of their own.
        let doors_of = |x: f64, s: f64| {
            let own = if x > gap / 2. && !beside.is_empty() { &beside } else { &positions };
            super::road_doors::along_the_road(&self.c, st, x, s).unwrap_or_else(|| own.clone())
        };
        let strip = self.palette[1];
        let draw = |edge_x: f64, s: f64, animated: bool, leaves: Option<[&Batch; 2]>| {
            let positions = &doors_of(edge_x, s);
            // Trains turn back from one edge at Jipyeong. The other has a railing.
            if !animated && self.c.line.code == "Kc" && st.stop.code == "K138" && !self.c.line.shared {
                return;
            }
            if super::stations::ku_survey::depot_edge(b, &st.stop.code, positions, edge_x, s, f, width, [self.a, self.z]) {
                return;
            }
            // Dorasan has tube frames between the doors of the train instead of
            // screens, and a pad behind the row of studs at each one (2102).
            if self.c.line.code.starts_with("Kc") && st.stop.code == "K338" {
                door_rails(b, positions, edge_x + s * 0.32, f, width, self.a, self.z);
                doorway_marks(b, positions, edge_x, s, f, width, self.y, Doors::Line, false, color(TACTILE_TINT), true, None, self.slabs(), self.outdoor);
                return;
            }
            self.screened.borrow_mut().push(edge_x);
            // The screens of the Suin-Bundang Line are shorter than the platform.
            let guest = |h: &Caller| super::props::placing::platform::ends_short::row(&self.c, st, (&h.batch.course, &h.st), edge_x);
            let row = self.callers.iter().find_map(guest);
            let kept: Vec<f64>;
            let (positions, start, end) = if let Some(row) = &row {
                row.close(b, st, [edge_x, s], [self.a, self.z], f);
                let [a, z] = row.span(&self.c, st);
                kept = positions.iter().copied().filter(|d| *d > a && *d < z).collect();
                (&kept, a, z)
            } else {
                (positions, start, end)
            };
            if self.gayang {
                for (a, z, doors) in &extensions {
                    gayang_doors(b, &self.labels, doors, edge_x, s, f, width, *a, *z, None);
                }
                gayang_doors(b, &self.labels, positions, edge_x, s, f, width, start, end, leaves);
                return;
            }
            let x = edge_x + s * 0.17;
            if self.turning(edge_x) {
                shut_screens(b, self.a, self.z, positions, edge_x, s, f, width);
                doorway_marks(b, positions, edge_x, s, f, width, self.y, Doors::Studs, true, color(TACTILE_TINT), false, None, None, self.outdoor);
                return;
            }
            if korea {
                for (a, z, doors) in &extensions {
                    station_doors(b, &self.labels, doors, edge_x, s, f, width, strip as f64, *a, *z, None, None);
                    super::stations::kh_survey::notices(b, st, doors, edge_x, s, f, width);
                }
                // A shorter train opens the doors of its own cars only.
                station_doors(b, &self.labels, positions, edge_x, s, f, width, strip as f64, start, end, leaves, self.opening(&self.c, st, edge_x));
                let forest = self.details[(edge_x > gap / 2.) as usize].forest == Some(true);
                let open = self.outdoor && (self.padded || railway_open(&self.c.line.code) || self.c.line.code.starts_with("K1"));
                let yard = self.c.line.code == "K9" && st.stop.code == "901";
                let orange = self.outdoor && orange_pads(&self.c.line.code, &st.stop.code);
                let own = self.finish.and_then(|p| p.doors);
                let red = self.outdoor && red_doorways(&self.c.line.code, &st.stop.code);
                // Sinnae is outside the second phase, yet its doors have the red studs
                // with black triangles too (30556, 40245, 7061).
                let sinnae = !WEB_LOOK && self.c.line.code == "K6" && st.stop.code == "648";
                // Jukjeon has one row of yellow studs before each door.
                let amber = !WEB_LOOK && self.c.line.code == "Kd" && st.stop.code == "K233";
                let marks = if (orange || amber) && self.c.line.code != "Kg" {
                    // One row: Namdong Induspark, Sari, Yamok and Jungang.
                    Some(Doors::Single)
                } else if yard || orange {
                    Some(Doors::Pads)
                } else if red || sinnae {
                    Some(Doors::Studs)
                } else if open {
                    Some(if self.padded { Doors::Single } else if own == Some(Doors::Line) { Doors::Line } else { Doors::Studs })
                } else {
                    let doors = own.filter(|_| self.fit.is_none() && (!self.outdoor || self.door_pads) && !forest);
                    doors.map(|_| if matches!(&*self.c.line.code, "Kc" | "Kl" | "Ki") { Doors::Single } else if self.door_pads { Doors::Pads } else { Doors::Studs })
                };
                if let Some(marks) = marks {
                    let mut doors: Vec<f64> = extensions.iter().flat_map(|(_, _, doors)| doors).chain(positions).copied().collect();
                    js::sort_by(&mut doors, |a, b| a - b);
                    let centre = if self.mixed { edge_x < gap_at(&self.c, st.d) } else { side > 0. && !self.single };
                    let tone = if yard {
                        color(TACTILE_TINT)
                    } else if orange {
                        color(0xe0c4e6)
                    } else if open {
                        color(TACTILE_TINT)
                    } else {
                        self.yellow()
                    };
                    let ceiling = if yard || orange || open { self.y } else { edge_ceiling(self.form.as_ref(), centre, f, self.y) };
                    let patch = open && !yard && !orange && self.finish.is_some_and(|p| p.patch);
                    // The studs at the doors are ochre like the rest of the row at Daebang (#20101)
                    // and Geumcheon-gu Office (#279), at Ganseok (#20491), Baegun and Pyeongtaek, not red.
                    let ochre = open && !yard && !orange && matches!(&*st.stop.code, "137" | "153" | "155" | "P144" | "P165");
                    let studs = ochre.then_some(0xdba951);
                    doorway_marks(b, &doors, edge_x, s, f, width, ceiling, marks, yard || orange || !open && !red && !sinnae, tone, patch, studs, self.slabs(), self.outdoor);
                    super::stations::ki_south::queue_marks(b, &st.stop.code, &doors, edge_x, s, f);
                    let hung = !yard && !orange && !open && !red && second_phase(&self.c.line.code, &st.stop.code);
                    if let Some(charts) = self.labels.charts.filter(|_| hung) {
                        hanging_displays(b, &charts, positions, edge_x, s, f, ceiling, st.d + 1.97);
                    }
                } else if self.fitted.is_some() && matches!(&*self.c.line.code, "Ka" | "Kb") {
                    let doors: Vec<f64> = extensions.iter().flat_map(|(_, _, doors)| doors).chain(positions).copied().collect();
                    doorway_marks(b, &doors, edge_x, s, f, width, self.y, Doors::Arrows, false, color(TACTILE_TINT), false, None, None, self.outdoor);
                }
                if self.c.line.code == "Kb" {
                    let doors: Vec<f64> = extensions.iter().flat_map(|(_, _, doors)| doors).chain(positions).copied().collect();
                    stations::ki2_south::safety_line(b, &st.stop.code, &doors, edge_x, s, f, width, self.y);
                }
                if self.c.line.code.starts_with("Kf") && st.stop.code == "P122" {
                    wheelchair_mark(b, positions[3], edge_x, s, f);
                }
                // Only the outer faces of its own trains and of those the other way.
                let faces = [(edge * side, 1.), (gap_at(&self.c, st.d) - edge * side, -1.)];
                if let Some(&(_, way)) = faces.iter().find(|p| js::abs(p.0 - edge_x) < 0.01) {
                    door_stickers(b, &st.stop.code, positions, edge_x, s, f, width, way);
                }
                if let Some(finish) = self.finish.filter(|p| open && p.lead) {
                    let row = if self.padded { 0.754 } else { 0.792 } + if finish.patch { 0.304 } else { 0. };
                    if let Some(p) = self.aprons.borrow().iter().find(|p| edge_x + s > p.left && edge_x + s < p.right) {
                        let down = if below_concourse(st) { stairs_way(&self.c, st) } else { 1. };
                        let foot = stair_wells(&self.c, st).first().map_or(st.d - 9.07, |well| well.d - down * 7.52);
                        guide_way(b, positions, edge_x + s * row, well_centre(&self.c, st, p.left, p.right), foot, f, down);
                    }
                }
                if u_line_hall(&self.c.line.code, &st.stop.code) {
                    let depth = js::max_of(self.aprons.borrow().iter().map(|p| if s > 0. { p.right - edge_x } else { edge_x - p.left }));
                    let well = below_concourse(st).then(|| platform_access(&self.c, st));
                    u_line_marks(b, positions, edge_x, s, f, depth, well, uline_ways::foot(&self.c, st));
                }
                if self.fit.is_none() && forest {
                    for &d in positions {
                        b.sweep(Mat::BUMPS, d - width / 2., d + width / 2.,
                            &[P(edge_x + s * 0.46, f + 0.0105), P(edge_x + s * 0.764, f + 0.0105)], self.yellow(), 0.304, 2.);
                        for u in [d - width * 0.38, d + width * 0.38] {
                            let p = |v: f64, w: f64| b.coord(u + v, edge_x + s * w, f + 0.012);
                            b.quad(Mat::BASE, p(-0.113, 0.758), p(-0.008, 0.581), p(0.008, 0.581), p(0.113, 0.758), 0x292827, 1.);
                        }
                    }
                }
                if self.c.line.code == "Kl" {
                    ui_marks(b, positions, edge_x, s, f, width);
                    ui_fascia(b, self.a, self.z, x, s, top + 0.65, self.y);
                }
                if (&*self.c.line.code, &*st.stop.code) == ("K3", "342") {
                    plum_fascia(b, self.a, self.z, x, s, top + 0.65, self.y);
                }
                door_lining(b, &self.c.line.code, &st.stop.code, [self.a, self.z], x, s, top + 0.678, self.y);
                let below = edge_ceiling(self.form.as_ref(), false, f, self.y);
                door_adverts(b, &self.c.line.code, &st.stop.code, &self.labels.ads, positions, x, s, f, below);
                if self.gangnam {
                    // White metal lining closes the gap above the doors at Gangnam.
                    let base = f + 2.92;
                    let q = x - s * 0.115;
                    b.sweep(
                        Mat::BASE,
                        self.a,
                        self.z,
                        &[P(q, base), P(q, self.y), P(x + s * 0.12, self.y), P(x + s * 0.12, base)],
                        0xd9dad3,
                        1.,
                        3.2,
                    );
                    for v in [q - s * 0.008, x + s * 0.128] {
                        for y in js::upto(base + 0.12, self.y, 0.334) {
                            b.sweep(Mat::BASE, self.a, self.z, &[P(v, y), P(v, y + 0.012)], 0x80827f, 1., 3.2);
                        }
                    }
                    for t in js::upto(self.a, self.z, 2.4) {
                        b.box_(Mat::STEEL, t, x, (self.y + base) / 2., 0.259, self.y - base, 0.019, 0x858681);
                    }
                }
                return;
            }
            let mut cursor = self.a + 0.32;
            let panel = |first: f64, last: f64| {
                let d = (first + last) / 2.;
                let l = last - first - 0.04;
                if l <= 0. {
                    return;
                }
                let wide = js::max(0.1, l - 0.057);
                b.box_(Mat::PAINT, d, x, f + 0.47, 0.168, 0.94, wide, 0xe2e4e1);
                b.box_(Mat::RUBBER, d, x - s * 0.072, f + 0.09, 0.067, 0.18, wide, 0x41454b);
                b.box_(Mat::PAINT, d, x, f + 0.65, 0.188, 0.13, wide, strip);
                b.box_(Mat::GLASS, d, x, (top + f + 0.94) / 2., 0.066, top - f - 0.95, wide, 0x8e9aa3);
                b.box_(Mat::STEEL, d, x, top, 0.179, 0.086, wide + 0.05, 0x9ea9b1);
                for o in [-1., 1.] {
                    b.box_(Mat::PAINT, d + o * wide * 0.485, x, (top + f) / 2., 0.2, top - f, 0.093, 0xc9cdcc);
                    b.box_(
                        Mat::RUBBER,
                        d + o * wide * 0.45,
                        x - s * 0.098,
                        f + 0.42,
                        0.011,
                        0.52,
                        0.02,
                        0x576168,
                    );
                    b.box_(
                        Mat::LIGHT,
                        d + o * wide * 0.475,
                        x - s * 0.017,
                        top + 0.052,
                        0.12,
                        0.028,
                        0.095,
                        0xe7a943,
                    );
                }
                b.box_(Mat::STEEL, d, x - s * 0.107, f + 0.32, 0.027, 0.048, 0.26, 0x727d82);
                if l > 2.3 {
                    b.box_(Mat::BASE, d, x, f + 0.47, 0.192, 0.94, 0.033, 0x767c82);
                    b.box_(Mat::STEEL, d, x, (top + f + 0.96) * 0.5, 0.091, top - f - 0.89, 0.034, 0x828b99);
                }
            };
            for (i, &d) in positions.iter().enumerate() {
                panel(cursor, d - width * 0.5);
                cursor = d + width * 0.5;
                for o in [-1., 1.] {
                    let leaf = leaves.map_or(b, |l| if o < 0. { l[0] } else { l[1] });
                    let center = d + o * width * 0.25;
                    let xx = x + s * 0.086;
                    let span = width * 0.5 - 0.017;
                    leaf.box_(
                        Mat::GLASS,
                        center,
                        xx,
                        f + (top - f) * 0.57,
                        0.033,
                        (top - f) * 0.78,
                        span,
                        0x8ebed6,
                    );
                    leaf.box_(Mat::PAINT, center, xx, f + 0.16, 0.055, 0.31, span, 0x9ba3ab);
                    leaf.box_(Mat::PAINT, center, xx, f + 0.72, 0.055, 0.06, span, strip);
                    leaf.box_(Mat::STEEL, center, xx, top - 0.074, 0.067, 0.069, span, 0x9da5a9);
                    leaf.box_(
                        Mat::RUBBER,
                        d + o * 0.015,
                        xx,
                        f + (top - f) * 0.49,
                        0.045,
                        top - f - 0.06,
                        0.026,
                        0x34383a,
                    );
                    leaf.box_(
                        Mat::STEEL,
                        d + o * (width * 0.5 - 0.026),
                        xx,
                        f + (top - f) * 0.49,
                        0.057,
                        top - f - 0.07,
                        0.058,
                        0x798393,
                    );
                    leaf.box_(Mat::LIGHT, center, xx, f + 0.92, 0.04, 0.043, 0.122, 0xd9ddcf);
                    stations::floor_print::strip(b, Mat::PAINT, d + o * (width * 0.5 + 0.19), edge_x + s * 1.28, f + stations::floor_print::SHEET, 0.61, 0.066, 0., strip);
                }
                if i == positions.len() - 1 && animated {
                    b.face(
                        self.labels.car,
                        d - width * 0.5 - 0.62,
                        x - s * 0.103,
                        f + 0.71,
                        0.86,
                        0.267,
                        -s * HALF,
                        WHITE,
                        0.,
                    );
                }
            }
            panel(cursor, self.z - 0.36);
        };
        let pattern = |edge_x: f64, s: f64, animated: bool| {
            if b.far.map_or(animated, |face| face.is(edge_x, s)) {
                return draw(edge_x, s, true, Some([&self.slide_a, &self.slide_b]));
            }
            let gates = Gates::new(b);
            draw(edge_x, s, false, Some(gates.both()));
            gates.keep(b, &doors_of(edge_x, s), edge_x, f);
        };
        if st.stop.code == "139" && self.c.line.code.starts_with("K1") {
            if self.labels.both() {
                for [x, s] in yeongdeungpo_faces(&self.c, st) {
                    pattern(x, s, js::abs(x - edge * side) < 0.01);
                }
                self.doors_aside(width);
                return;
            }
            if st.platform.as_deref() != Some("8") {
                pattern(edge * side, side, true);
            }
            return;
        }
        if st.stop.code == "142" && self.c.line.code == "K1" {
            if side == -1. {
                pattern(edge * side, side, true);
            }
            self.doors_aside(width);
            return;
        }
        // Trains stop at one face of each island. The edge of the loop or the
        // through track behind it keeps a plain railing.
        let rail = self.finish.and_then(|p| p.through).filter(|_| self.outdoor);
        let idle = |x: f64, s: f64, kind: Barrier| {
            if self.finish.is_some_and(|p| p.trail) {
                let q = x + s * 0.62;
                b.sweep(tactile_paving(b, Mat::RIBS, self.outdoor), self.a, self.z, &[P(q - 0.15, f + 0.009), P(q + 0.15, f + 0.009)], TACTILE_TINT, 0.3, 3.2);
            }
            let doors: Vec<f64> = extensions.iter().flat_map(|(_, _, doors)| doors).copied().chain(doors_of(x, s)).collect();
            through_rail(b, &doors, self.a, self.z, x, s, f, width, kind);
        };
        let studs = |x: f64, s: f64| {
            let marks = if self.padded { Doors::Single } else { Doors::Studs };
            let mut doors: Vec<f64> = extensions.iter().flat_map(|(_, _, doors)| doors).chain(&positions).copied().collect();
            js::sort_by(&mut doors, |a, b| a - b);
            let patch = self.finish.is_some_and(|p| p.patch);
            doorway_marks(b, &doors, x, s, f, width, self.y, marks, false, color(TACTILE_TINT), patch, None, self.slabs(), self.outdoor);
        };
        if self.custom_aprons.is_some() {
            let shut = idle_face(&self.c, st);
            let face = |x: f64, s: f64, own: bool| match shut {
                Some(at) if js::abs(x - at) < 0.01 => {
                    idle(x, s, rail.unwrap_or(Barrier::Bars));
                    studs(x, s);
                }
                _ => pattern(x, s, own),
            };
            for &Apron { left, right, fence } in self.aprons.borrow().iter() {
                if fence != -1. {
                    face(left, 1., js::abs(left - edge) < 0.01);
                }
                if fence != 1. {
                    face(right, -1., js::abs(right + edge) < 0.01);
                }
            }
            return;
        }
        if st.siding.as_deref() == Some("bypass") {
            let extra = siding_at(&self.c, st.d);
            pattern(extra - edge, -1., false);
            pattern(gap - extra + edge, 1., false);
            return;
        }
        let plain = loop_rail(&self.c.line.code, &st.stop.code, self.c.dir);
        let refuge = plain[0] && st.stop.code == REFUGE_RAIL;
        let chained = |x: f64, s: f64, open: bool| refuge_rail(b, &doors_of(x, s), self.a, self.z, x, s, f, width, open);
        // The outer face of one island, a railing where no train stops.
        let outer = |x: f64, s: f64, plain: bool| {
            if refuge {
                chained(x, s, false);
            } else if plain {
                passing_rails(b, x, s, self.a, self.z, f, true);
            } else {
                pattern(x, s, false);
            }
        };
        if self.mixed {
            let far = if self.isle { siding_at(&self.c, st.d) } else { gap_at(&self.c, st.d) };
            pattern(far + edge, 1., false);
        }
        if matches!(st.siding.as_deref(), Some("outer" | "middle")) {
            let right = gap_at(&self.c, st.d);
            if passing_rail(&self.c.line.code, &st.stop.code) {
                // Nothing stops at the inner faces, which only have hand rails.
                passing_rails(b, right - gap + edge, 1., self.a, self.z, f, true);
                passing_rails(b, gap - edge * side, -side, self.a, self.z, f, true);
                pattern(right - edge, -1., false);
                pattern(edge * side, side, true);
                return;
            }
            outer(right - edge, -1., plain[1]);
            if let Some(rail) = rail {
                idle(right - gap + edge, 1., rail);
                idle(gap - edge * side, -side, rail);
                pattern(edge * side, side, true);
                return;
            }
            if bar_edge(&self.c, st) {
                pattern(edge * side, side, true);
                return;
            }
            pattern(right - gap + edge, 1., false);
            if refuge {
                // The train of the player stands on the loop. The faces of the mains have the screen doors.
                chained(edge * side, side, true);
                pattern(gap - edge * side, -side, false);
                return;
            }
        } else if st.siding.as_deref() == Some("inner") {
            let extra = siding_at(&self.c, st.d);
            // The loops at Songdo have a plain railing, see suin.rs.
            if self.c.line.code != "Kd" || st.stop.code != "K267" {
                if idle_outer(&self.c.line.code, st) {
                    for (x, s) in [(extra + edge, 1.), (gap - extra - edge, -1.)] {
                        idle_edge(b, &doors_of(x, s), x, s, f, width, self.a, self.z);
                    }
                } else if let Some(rail) = rail {
                    idle(extra + edge, 1., rail);
                    idle(gap - extra - edge, -1., rail);
                    // Seobinggo keeps its red studs along the refuge tracks (24572),
                    // Mangu, Guksu and Neunggok the yellow ones (26728, 37965, 41488).
                    if matches!(&*st.stop.code, "K112" | "K121" | "K132" | "K321") {
                        studs(extra + edge, 1.);
                        studs(gap - extra - edge, -1.);
                    }
                } else if [true, false].iter().any(|&near| railed_loop(&self.c.line.code, st, self.c.dir, near)) {
                    for (x, s, near) in [(extra + edge, 1., true), (gap - extra - edge, -1., false)] {
                        if railed_loop(&self.c.line.code, st, self.c.dir, near) {
                            chained_rail(b, self.a, self.z, x, s, f);
                        } else {
                            pattern(x, s, false);
                        }
                    }
                } else {
                    outer(extra + edge, 1., plain[0]);
                    outer(gap - extra - edge, -1., plain[1]);
                }
            }
        }
        pattern(edge * side, side, true);
        if hosts_island(&self.c, st) {
            self.doors_aside(width);
        }
        if !self.stacked {
            pattern(gap - edge * side, -side, false);
        }
    }
    fn furniture(&self) {
        if self.nine || self.fit.is_some() || self.fitted.is_some() {
            return;
        }
        if self.gayang {
            gayang_station(
                &self.batch,
                &self.st,
                &self.aprons.borrow(),
                &self.labels,
                self.a,
                self.z,
                self.floor,
                self.y,
                self.wall,
                self.far_wall,
            );
            return;
        }
        let &Core {
            side: s,
            batch: ref b,
            ref st,
            floor: f,
            y,
            edge: e,
            gap,
            ..
        } = self;
        if self.outdoor || st.siding.as_deref() == Some("bypass") {
            return;
        }
        if stone_core::stone_core_at(&self.c.line.code, &st.stop.code) {
            let stairs = st.d - 9.5;
            let ceiling = self.survey.ceiling.unwrap_or(0xcccac7);
            let core = stone_core::Core { a: self.a, z: self.z, d: st.d, f, y, edge: e, gap, ceiling, stairs, labels: &self.labels };
            stone_core::stone_core(b, &core);
            return self.stairs(stairs, gap / 2., 1.);
        }
        let [tiles, trim, dark, _] = self.palette;
        let count = js::floor((st.half - 3.) / 6.2);
        // Both long edges of an island are open, also where it lies on the right.
        let isle = s > 0. || self.isle;
        let behind = if self.isle { siding_at(&self.c, st.d) } else { 0. };
        let center = if s > 0. {
            gap / 2.
        } else if self.isle {
            behind / 2.
        } else {
            (self.wall - e) / 2.
        };
        let row = self.finish.and_then(|p| p.row).filter(|_| isle);
        let middle = row == Some(Row::Centre) || row.is_some() && self.c.line.code.starts_with("K2");
        let row = row.is_some();
        // Broad drums at Gongdeok stand well back from the doors (558, 3031).
        let drums = self.c.line.code == "Kc" && st.stop.code == "K312";
        let apart = self.form.filter(|form| s > 0. && form.apart.is_some());
        let column = if row {
            center
        } else if s > 0. {
            e + apart.and_then(|form| form.row).unwrap_or(2.5)
        } else {
            -(e + if drums { 3.45 } else if self.isle { 2.5 } else { self.form.as_ref().and_then(|form| form.row).unwrap_or(2.35) })
        };
        let paired = matches!(st.siding.as_deref(), Some("outer" | "middle")) && s > 0.;
        // Where both directions share the model, what stands on the side of one
        // train stands on the side of the other as well.
        let full = 2. * self.platform_axis;
        let second = self.labels.both() && !self.stacked && !self.single && !self.mixed;
        let plastic = self.finish.and_then(|_| plastic_seats(&self.c.line.code, &st.stop.code));
        let ring = plastic.and_then(|p| p.ring.as_deref());
        let twin = plastic.and_then(|p| p.twin);
        // Fixed seats of islands, from the middle.
        const SEATS: [f64; 4] = [-34.1, -15.5, 15.5, 34.1];
        let island_seats = s > 0. && !self.single && ring.is_none() && twin.is_none() && self.details.iter().any(|p| p.bench.is_some() || p.bench_seat_count.is_some());
        if let Some(color) = twin.filter(|_| s > 0.) {
            for off in [-46.5, -27.9, 21.7, 40.3] {
                if js::abs(off) + 3. < st.half {
                    twin_seats(b, st.d + off, center, f, color);
                    if second && paired {
                        twin_seats(b, st.d + off, full - center, f, color);
                    }
                }
            }
        }
        // Daechi: wooden benches back to back on the middle of the island, on bright
        // metal legs (35253, 47135).
        if island_seats && !WEB_LOOK && self.c.line.code == "K3" && st.stop.code == "345" {
            for off in SEATS {
                if js::abs(off) + 2. < st.half {
                    twin_bench_on(b, st.d + off, column, f, 0x9a6238, 0xaeb2b4, 0xaeb2b4);
                }
            }
        } else if island_seats {
            for (i, detail) in self.details.iter().enumerate() {
                if detail.bench.is_none() && detail.bench_seat_count.is_none() {
                    continue;
                }
                let x = if i == 0 { column + 0.22 } else { 2. * self.platform_axis - column - 0.22 };
                for off in SEATS {
                    if js::abs(off) + 2. < st.half {
                        self.bench(st.d + off, x, if i == 0 { 1. } else { -1. });
                    }
                }
            }
        }
        let theme = (self.seed % 5. + 5.) % 5.;
        let finish = self.finish;
        let down = self.down_stairs();
        let ginza = st.stop.code == "G09";
        let kyobashi = st.stop.code == "G10";
        let tochomae = st.stop.code == "E28";
        // Eight-sided, unless the survey says the post is square (Gasan, #28511).
        let stone = finish.is_some_and(|p| p.clad == Clad::Stone && self.survey.round != Some(false) || p.clad == Clad::Marble && p.posts == Posts::All);
        let foot = finish.is_some_and(|p| p.posts == Posts::Foot);
        let default_round = !stone && !foot && self.survey.round.or(finish.and_then(|p| p.round)).unwrap_or(["여의도", "강남", "동작", "성수"].contains(&&*st.stop.name)
            || (!ginza && !kyobashi && (self.luxury || self.c.line.code == "E" || theme == 1.)));
        let height = y - f;
        let divider = self.form.and_then(|p| p.divider).filter(|_| s > 0.);
        let start = st.d - count * 6.2;
        let stairs = st.d - 9.5 - stair_shift(&self.c.line.code, &st.stop.code);
        if let Some((form, core)) = self.form.as_ref().filter(|_| s > 0.).and_then(|form| Some((form, form.core?))) {
            let hall = Hall { a: self.a, z: self.z, d: st.d, x: center, f, stairs };
            let sign = match &self.labels.plaque {
                Some(plaque) if form.bore || form.stripes => {
                    let Panel { at, width, height, ref bands, .. } = **plaque;
                    // The near face serves this train, the far one the train back.
                    let own = super::stations::k6_west::bored(&self.c.line.code, &st.stop.code);
                    let keys = if own { [false, true].map(|far| self.labels.name_inside(far, true)) } else { [self.labels.name_for(true); 2] };
                    Sign { keys, width, height, y: at, frame: None, bands }
                }
                _ => {
                    let at = |i: Option<usize>| i.and_then(|i| self.c.stations.get(i)).map(|s| &s.stop);
                    let keys = centre_boards(b, &st.stop, at(st.index.checked_sub(1)), at(Some(st.index + 1)));
                    Sign { keys, width: 1.4, height: 0.79, y: f + 2.12, frame: Some(0xc9c9c6), bands: &[] }
                }
            };
            centre_wall(b, form, core, &hall, self.labels.map, &sign);
            for q in [-1., 1.] {
                let face = center + q * WALL_HALF;
                for off in [-38.5, -24.3, 13.6, 33.8] {
                    if js::abs(off) + 2. < st.half {
                        self.bench(st.d + off, face + q * 0.34, -q);
                    }
                }
                if island_rule::machine(&self.c.line.code, &st.stop.code, None) {
                    self.vending(st.d - 45.5, face + q * 0.42, -q, 0xf1efe9);
                }
                if finish.is_some_and(|p| p.cabinet) {
                    self.cabinet(st.d + 30.6, face + q * 0.27, q);
                }
            }
            return self.stairs(stairs, center, 1.);
        }
        // Two banks of eight four-sided screens are set back from the edge
        // along the Shinbundang transfer at the Yeoksam end of Gangnam.
        let ad = self.labels.tower_ad;
        let pillar_x = |x: f64| x + (if x == column { -1. } else { 1. }) * 0.54;
        if ad.is_some() {
            for x in [column, gap - column] {
                let q = pillar_x(x);
                let d = st.d - self.c.dir * 7.5 * 6.2;
                b.box_(Mat::RUBBER, d, q, f + 2.98, 1.65, 0.42, 44.9, 0x12181e);
                b.box_(Mat::BASE, d, q, f + 3.22, 1.71, 0.08, 44.97, 0x373a3b);
                for k in [-1., 1.] {
                    b.box_(Mat::LAMP, d, q + k * 0.812, f + 3.11, 0.047, 0.105, 44.9, 0x96cee7);
                }
            }
        }
        // A single pier stands at the open corner of the stairs, not on the grid.
        let corner = finish.filter(|_| foot && !isle);
        let line = corner.map_or(column, |p| self.stair_axis() + self.stair_width() / 2. + p.radius * 0.8 + 0.05);
        // Round columns go on in the same row past the stairs.
        let own = self.form.filter(|_| corner.is_some());
        let (beyond, drum) = own.map_or((0., 0.), |form| (form.after, form.drum));
        let after = |i: f64| i >= count && i < count + beyond;
        let halls = [(self.wall, 1.), (self.far_wall, -1.)].map(|(x, s)| hall_at(self.form.as_ref(), st.d, x, s, Some(self.c.dir)));
        // Nothing else stands in the middle where a block fills the island.
        let low = f + self.form.map_or(3.3, |form| form.height);
        let flank_posts = platform_finish(&self.c.line.code, &st.stop.code, -1., self.c.dir).map(|p| p.posts);
        let block = centre_block_at(&self.c.line.code, &st.stop.code).filter(|_| s > 0.).map(|filled| {
            let mut ends = [filled.from, filled.to].map(|o| st.d + o * self.c.dir);
            js::sort_by(&mut ends, |p, q| p - q);
            let top = js::min(y, low + 0.03);
            if !super::stations::k6_survey::tiled_block(b, &st.stop.code, ends, [center, filled.half], [f, top], &self.labels) {
                centre_block(b, ends[0], ends[1], center, filled.half, f, top);
            }
            ends
        });
        for i in js::upto(0., count * 2. + 1., 1.) {
            let grid = start + i * 6.2;
            if block.is_some_and(|[from, to]| grid > from - 1. && grid < to + 1.) {
                continue;
            }
            let at_stairs = grid > stairs - 5.6 && grid <= stairs + 0.6;
            let single = corner.is_some() && at_stairs;
            // Square posts take the place of the last column before a broad flight.
            let gate = row && at_stairs && self.form.is_some_and(|form| form.flight.is_some() || form.mouth.is_some());
            let mouth = self.form.and_then(|form| form.mouth);
            let round_mouth = mouth.is_some_and(|mouth| mouth.round);
            let mouth = mouth.filter(|_| gate);
            let ahead = mouth.map(|mouth| mouth.ahead).or(self.form.and_then(|form| form.flight?.1)).filter(|_| gate);
            let d = if single {
                stairs + 0.1 - drum
            } else if let Some(ahead) = ahead {
                stairs - ahead
            } else {
                grid
            };
            let near_stair = d > stairs - 1.5 && d < stairs + 10.4;
            let far = if row {
                column
            } else if self.isle {
                behind + e + 2.5
            } else if s < 0. {
                gap - line
            } else if apart.is_some() {
                gap - column
            } else {
                gap - e - 2.5
            };
            let toward_yeoksam = (count - i) * self.c.dir;
            // The passage behind the doors stays open where no stairs land.
            let beside = d > stairs - 11. && d < stairs + if self.form.is_some_and(|form| form.step_post) { 25. } else { 20. };
            let posts = finish.is_none_or(|p| p.posts == Posts::All || p.posts == Posts::Stairs && beside) || foot && (single || after(i));
            if let (Some(ad), true) = (ad, toward_yeoksam >= 4. && toward_yeoksam <= 11.) {
                for x in [column, far] {
                    let q = pillar_x(x);
                    b.box_(Mat::BASE, d, q, (y + f) / 2., 1.21, height, 1.21, 0xa0a5a6);
                    b.box_(Mat::RUBBER, d, q, f + 1.42, 1.41, 2.84, 1.41, 0x13171d);
                    b.box_(Mat::STEEL, d, q, f + 0.08, 1.42, 0.16, 1.42, 0x565e62);
                    for k in [-1., 1.] {
                        b.face(ad, d, q + k * 0.709, f + 1.35, 1.28, 2.08, k * HALF, WHITE, 0.);
                        b.face(ad, d + k * 0.709, q, f + 1.35, 1.28, 2.08, if k == 1. { PI } else { 0. }, WHITE, 0.);
                        b.box_(Mat::LAMP, d, q + k * 0.708, f + 2.58, 0.016, 0.17, 1.28, 0xa4d6fc);
                        b.box_(Mat::LAMP, d + k * 0.708, q, f + 2.58, 1.28, 0.17, 0.016, 0xa4d6fc);
                    }
                    b.face(Mat::SHADOW, d, q, f + 0.024, 2.8, 2.8, 0., 0xffffff, -HALF);
                }
                continue;
            }
            let [well, span] = self.stair_well();
            let wing = span / 2. + if round_mouth { finish.map_or(0., |p| p.radius) + 0.05 } else { 0.4 };
            // A single row parts on both sides of the stairs to the other line.
            let pit = down.as_ref().filter(|p| row && d > p.from - 1. && d < p.to + 1.);
            let mut xs = if !posts || drums && beside || gate && ahead.is_none() {
                vec![]
            } else if gate {
                vec![well - wing, well + wing]
            } else if let Some(pit) = pit {
                vec![center - pit.half - 0.65, center + pit.half + 0.65]
            } else if self.stacked || row {
                vec![line]
            } else {
                vec![line, far]
            };
            if posts && paired && (st.siding.as_deref() == Some("middle") || self.details.iter().any(|p| p.base_height.is_some() || p.post_color.is_some())) {
                xs.extend(xs.clone().into_iter().map(|x| 2. * self.platform_axis - x));
            }
            // The platform against the wall has the posts of any other such platform.
            if self.mixed && (flank_posts == Some(Posts::All) || flank_posts == Some(Posts::Stairs) && beside) {
                xs.push(full + e + self.form.as_ref().and_then(|form| form.row).unwrap_or(2.35));
            }
            for x in xs {
                if isle && js::abs(x - column) < 1. && x != column {
                    continue;
                }
                // Columns past the step stand inside the wall, but for those of the island.
                if self.form.and_then(|p| p.jut).filter(|_| !self.isle || x > 0.).is_some_and(|[from, _]| (d - st.d) * (if x == line { 1. } else { -1. }) > from - 0.5) {
                    continue;
                }
                if isle && near_stair && js::abs(x - center) < 1.25 {
                    continue;
                }
                if paired && self.hall.get().is_some() && near_stair && js::abs(x - 2. * self.platform_axis + center) < 1.25 {
                    continue;
                }
                // Heavy square posts take over where the platform opens into a hall.
                let hall = halls[usize::from(x != line)].filter(|_| !isle);
                if hall.is_some_and(|hall| d > hall.from - 0.6 && d < hall.to + 0.6) {
                    continue;
                }
                let detail = self.details[(x > self.platform_axis) as usize];
                // Square white posts stand around the stairs to the other line.
                let by_down = down.is_some_and(|p| d > p.from - 1. && d < p.to + 1.);
                // Square piers, often in another colour, carry the edge of the stairs.
                let pier = self.form.and_then(|form| form.beside).filter(|_| !isle && d > stairs - 1. && d < stairs + 10.);
                // The last column stands square in front of the step of the wall.
                let last = !isle && self.form.filter(|form| form.step_post).is_some_and(|form| {
                    let [from, _] = form.jut.unwrap();
                    (d - st.d) * (if x == line { 1. } else { -1. }) > from - 6.7
                });
                // Some of the old columns at Jongno 3-ga kept their upright granite
                // tiles (41374, 41375, 28641). Which ones is an estimate.
                let old = self.c.line.code == "K3" && st.stop.code == "329" && i % 4. == 1. && !by_down && !gate;
                let square = old || by_down || last || gate && !mouth.is_some_and(|mouth| mouth.round) || pier.is_some();
                let broad = mouth.is_some() && square;
                let round = beyond > 0. && after(i) && !self.form.is_some_and(|form| form.after_square) || drum > 0. || !square && detail.round.unwrap_or(default_round);
                // The stone carries its own joints, plinth and head.
                let octagon = plastic.is_some_and(|p| p.octagon);
                let carved = octagon && !by_down;
                let mut seated = false;
                let radius = if octagon {
                    STONE_RADIUS
                } else if detail.forest == Some(true) {
                    0.432
                } else if tochomae {
                    0.39
                } else if broad {
                    0.34
                } else {
                    finish.map_or(0.274 + (if theme == 3. { 0.07 } else { 0. }), |p| p.radius * if round { 1. } else if gate { 0.55 } else { 0.8 })
                };
                let paint = if st.stop.code == "E23" {
                    0x2c2b30
                } else if self.luxury {
                    0xc1bab1
                } else if self.historic {
                    0x963d2b
                } else {
                    tiles
                };
                let delta = if x == line { -s } else { s };
                let pole = |h: f64, thick: f64, extra: f64, material: Mat, color: u32| {
                    if round && thick <= 0.2 && extra < 0.007 {
                        b.hoop(material, d, x, h, radius + extra, thick, color);
                    } else if round {
                        b.pole(material, d, x, h, radius + extra, thick, color);
                    } else if stone {
                        b.octagon(material, d, x, h, radius + extra, thick, color);
                    } else {
                        b.box_(material, d, x, h, (radius + extra) * 2., thick, (if broad { 0.6 } else { radius } + extra) * 2., color);
                    }
                };
                if let Some((form, collar)) = self.form.and_then(|p| Some((p, p.collar?))) {
                    // A dark square recess rings the column where it meets the panels.
                    let top = f + form.height;
                    b.box_(Mat::BASE, d, x, top - 0.012, 2.1, 0.02, 2.1, collar);
                    for o in [-1., 1.] {
                        b.box_(Mat::STEEL, d, x + o * 1.05, top - 0.02, 0.05, 0.045, 2.15, 0xb9b9b5);
                        b.box_(Mat::STEEL, d + o * 1.05, x, top - 0.02, 2.15, 0.045, 0.05, 0xb9b9b5);
                    }
                }
                if drums {
                    // Each drum flares into a square recess lit from its rim.
                    b.box_(Mat::LAMP, d, x, y - 0.05, 2.3, 0.02, 2.3, 0xffefcf);
                    for o in [-1., 1.] {
                        b.box_(Mat::BASE, d, x + o * 1.2, y - 0.09, 0.12, 0.14, 2.52, 0xc9c8c4);
                        b.box_(Mat::BASE, d + o * 1.2, x, y - 0.09, 2.52, 0.14, 0.12, 0xc9c8c4);
                    }
                    for k in [0., 1., 2., 3.] {
                        b.pole(Mat::BASE, d, x, y - 0.52 + 0.13 * k, radius + 0.02 + 0.012 * js::pow(k + 1., 2.), 0.13, 0xa9a7a3);
                    }
                }
                // On Lines 2, 3 and 4 the post ends at the low ceiling.
                let low = self.form.filter(|form| form.ceiling == Some(Ceiling::Flat) && matches!(&*self.c.line.code, "K2" | "K2D" | "K2S" | "K3" | "K4"));
                let length = low.map_or(height, |form| js::min(height, form.height + 0.06));
                let by_exit = if js::abs(d - st.d) < 0.01 { detail.exit_post_color } else { None };
                let swap = detail.tiled.filter(|_| d > stairs - 4. && d < stairs + 7.);
                let past = self.form.and_then(|form| form.after_color).filter(|_| beyond > 0. && after(i));
                let own = mouth.map(|mouth| mouth.color).or(pier).or(by_exit).or(past).or(swap).or(detail.post_color).or(self.survey.post_color);
                let stripes = finish.and_then(|p| p.stripes).filter(|_| i % 3. == 1.);
                let post = match stripes {
                    Some(stripes) => stripes[0],
                    None if by_down => 0xe9e7e1,
                    None => own.unwrap_or(paint),
                };
                let clad = if detail.forest == Some(true) { None } else { finish.map(|p| p.clad) };
                let sheet = super::stations::k6_east::joints(&self.c.line.code, &st.stop.code);
                let seams = sheet.is_some() || finish.is_some_and(|p| p.seams);
                // Enamelled drums of Line 8 in five courses, with pale strips at
                // Bokjeong (#18800) and dark joints at Garak Market (#24768).
                let drum8 = seams && self.c.line.code == "K8";
                let red = drum8 && st.stop.code == "820";
                let (joint, joint_tone, joint_wide) = match sheet {
                    Some(tone) => (Mat::PAINT, tone, 0.02),
                    None if red => (Mat::STEEL, 0xc9bfb6, 0.018),
                    None if drum8 => (Mat::STEEL, 0x45431f, 0.018),
                    None => (Mat::STEEL, 0x77767a, 0.01),
                };
                let wide = finish.map_or(TILE_WIDTH, |p| p.tile_width);
                // Kkachiul has upright tiles with pale joints (#28249, #18790).
                let pale = !WEB_LOOK && self.c.line.code == "K7" && st.stop.code == "751";
                let spiral = plastic.and_then(|p| p.spiral).filter(|_| round);
                let shaft = match clad {
                    _ if spiral.is_some() => spiral.unwrap().material(),
                    Some(Clad::Small) => mat("post-small"),
                    Some(Clad::Brick) => mat(if round { "post-brick" } else { "post-brick-flat" }),
                    Some(Clad::Marble) => mat("post-marble"),
                    Some(Clad::Stone) => mat("post-stone"),
                    Some(Clad::Reed) => mat("post-reed"),
                    Some(Clad::Rib) => mat("post-rib"),
                    Some(Clad::Bond) => mat("post-bond"),
                    Some(Clad::Steel) => Mat::STEEL,
                    _ if self.luxury => Mat::STEEL,
                    Some(_) if seams && !drum8 => Mat::PAINT,
                    Some(Clad::Panel) if !WEB_LOOK => mat("post-enamel"),
                    _ => Mat::BASE,
                };
                if let Some(tiled) = detail.tiled {
                    let tile = mat("post-tile");
                    b.place(&tile_shaft(radius, length, true, TILE_WIDTH), tile, d, x, f + length / 2., radius * 2., length, radius * 2., post);
                    let band = if swap.is_some() { detail.post_color.unwrap_or(paint) } else { tiled };
                    let wide = radius * 2. + 0.012;
                    for h in [0.42, 2.2] {
                        b.place(&tile_shaft(radius, 0.3, true, TILE_WIDTH), tile, d, x, f + h, wide, 0.3, wide, band);
                    }
                } else if carved {
                    let top = f + self.form.as_ref().map_or(3.3, |form| form.height);
                    stone_column(b, d, x, f, top, detail.post_color.or(self.survey.post_color).unwrap_or(paint));
                } else if old {
                    b.place(&tile_shaft(radius, length, false, wide), mat("post-tile-flat"), d, x, f + length / 2., radius * 2., length, radius * 2., color(0x9b968b));
                    for q in [-0.62, -0.2, 0.2, 0.62] {
                        for [across, along] in [[radius * 2. + 0.01, 0.05], [0.05, radius * 2. + 0.01]] {
                            let [u, v] = if along > across { [q * radius, 0.] } else { [0., q * radius] };
                            b.box_(Mat::BASE, d + v, x + u, f + length / 2., across, length, along, 0x3f3f3d);
                        }
                    }
                } else if spiral.is_none() && (clad == Some(Clad::Tile) || clad == Some(Clad::Small) && !round) {
                    let staves = round && platform_finish::staves(&self.c.line.code, &st.stop.code);
                    let tile = mat(if staves { "post-stave" } else if pale { "post-tile-pale" } else if round { "post-tile" } else { "post-tile-flat" });
                    let skin = if staves { color(0xffffff) } else if matches!(self.c.line.code.get(..2), Some("K5" | "K6")) { tint(post, POST_LIGHT) } else { color(post) };
                    b.place(&tile_shaft(radius, length, round, wide), tile, d, x, f + length / 2., radius * 2., length, radius * 2., skin);
                } else if st.stop.code == "124" && self.c.line.code.starts_with("K1") {
                    // Speckled stone at Cheongnyangni (#20100, #2461), in four courses.
                    for j in [0.5, 1.5, 2.5, 3.5] {
                        pole(f + length * j / 4., length / 4., 0., mat("post-stone"), post);
                    }
                } else if !WEB_LOOK && st.stop.code == "713" && self.c.line.code == "K7" {
                    // Pale and darker courses of granite take turns at Nowon (20163, 27935).
                    for j in 0..4 {
                        let tone = if j % 2 == 0 { 0x9c958e } else { post };
                        pole(f + length * (f64::from(j) + 0.5) / 4., length / 4., 0., shaft, tone);
                    }
                } else {
                    pole(f + length / 2., length, 0., shaft, post);
                }
                if let Some(stripes) = stripes {
                    let band = stripes[1 + ((i - 1.) / 3.) as usize % (stripes.len() - 1)];
                    for k in [0., PI] {
                        b.wrap(Mat::BASE, d, x, f + length / 2., radius + 0.002, length, k, band);
                    }
                }
                if carved {
                } else if ginza || kyobashi {
                    // Layer an anodised reveal, a graded translucent inset and a thin
                    // glossy cover. The glass catches the actual station reflections.
                    let t = if ginza { 0xc4e37c } else { 0xffcb79 };
                    pole(f + 0.12, 0.24, 0.014, Mat::STEEL, 0x7d8080);
                    pole(y - 0.11, 0.22, 0.012, Mat::STEEL, 0x595551);
                    for side in [-1., 1.] {
                        for off in [-1., 1.] {
                            b.box_(
                                Mat::STEEL,
                                d + off * (radius - 0.025),
                                x + side * radius,
                                f + height * 0.5,
                                0.027,
                                height - 0.19,
                                0.049,
                                0x646360,
                            );
                        }
                        let fx = x + side * (radius + 0.008);
                        let amplitude = if ginza { 0.21 } else { 0.46 };
                        b.sweep(
                            Mat::LIGHT,
                            d - radius + 0.042,
                            d + radius - 0.042,
                            &[
                                P3(fx, f + 0.234, 1.37),
                                P3(fx, f + 0.6, 0.52),
                                P3(fx, f + height * 0.52, amplitude),
                                P3(fx, y - 0.63, 0.45),
                                P3(fx, y - 0.218, 1.64),
                            ],
                            t,
                            1.,
                            3.2,
                        );
                        b.box_(
                            Mat::GLASS,
                            d,
                            x + side * (radius + 0.012),
                            f + height * 0.5,
                            0.006,
                            height - 0.44,
                            radius * 2. - 0.065,
                            0x8e9878,
                        );
                        b.box_(
                            Mat::STEEL,
                            d + side * (radius + 0.019),
                            x,
                            f + height * 0.5,
                            radius * 2. - 0.03,
                            height - 0.22,
                            0.038,
                            if ginza { 0x364141 } else { 0xbfa47e },
                        );
                        let front = d + side * (radius + 0.041);
                        b.face(
                            if ginza { mat("jade-post") } else { mat("ochre-post") },
                            front,
                            x,
                            (y + f) * 0.5,
                            radius * 2. - 0.084,
                            height - 0.49,
                            if side > 0. { PI } else { 0. },
                            WHITE,
                            0.,
                        );
                        b.face(
                            Mat::GLASS,
                            front + side * 0.005,
                            x,
                            (y + f) * 0.5,
                            radius * 2. - 0.084,
                            height - 0.49,
                            if side > 0. { PI } else { 0. },
                            0x8c8880,
                            0.,
                        );
                        for h in [f + 0.24, y - 0.22] {
                            b.box_(Mat::LAMP, d + side * (radius + 0.04), x, h, radius * 2. - 0.048, 0.035, 0.012, t);
                        }
                    }
                } else if tochomae {
                    pole(f + 0.09, 0.18, 0.008, Mat::STEEL, 0x717473);
                    for dy in js::upto(1.02, height - 0.12, 1.04) {
                        pole(f + dy, 0.014, 0.004, Mat::PAINT, 0x545a5d);
                    }
                    pole(y - 0.19, 0.38, 0.041, Mat::STEEL, 0x525656);
                } else {
                    let deep = finish.is_some() && ["K5", "K6"].iter().any(|line| self.c.line.code.starts_with(line));
                    let h = detail.base_height.or(finish.and_then(|p| p.plinth)).unwrap_or(if deep { 0.12 } else { 0.34 });
                    // The tall foot at Dongdaemun History & Culture Park is a white panel.
                    let foot = if st.stop.code == "536" { Mat::BASE } else { Mat::STEEL };
                    pole(f + h / 2., h, 0.023, foot, detail.base.or(self.survey.base).unwrap_or(0x505962));
                    if let Some(clad) = clad {
                        if let Some(form) = self.form.filter(|form| form.sleeve && !round && !by_down) {
                            let low = form.dado_height - h;
                            pole(f + h + low / 2., low, 0.006, mat("post-marble"), form.dado.unwrap_or(post));
                            for u in [-1., 1.] {
                                for v in [-1., 1.] {
                                    b.box_(Mat::STEEL, d + u * radius, x + v * radius, f + length / 2., 0.09, length, 0.09, 0xb4b6b7);
                                }
                            }
                        }
                        let sheets = panel_joints(&self.c.line.code, &st.stop.code);
                        // The sheets round a post meet at upright seams (Sadang, Hongik University).
                        let sheeted = !WEB_LOOK && round && !seams && clad == Clad::Panel;
                        if sheeted && spiral.is_none() {
                            for k in 0..sheets.files {
                                let turn = (k as f64 + 0.5) / sheets.files as f64 * 2. * PI;
                                let r = radius - 0.001;
                                b.box_(Mat::STEEL, d + js::cos(turn) * r, x + js::sin(turn) * r, f + length / 2., 0.012, length, 0.012, sheets.tone);
                            }
                        }
                        // Enamelled panels meet at open joints. Tiles run to the ceiling.
                        if !matches!(clad, Clad::Tile | Clad::Small | Clad::Brick | Clad::Marble | Clad::Rib) {
                            // The colour of a station's own joints comes first.
                            let (n, tone) = if drum8 {
                                (5., joint_tone)
                            } else if seams {
                                (3., joint_tone)
                            } else if sheeted {
                                (sheets.courses, sheets.tone)
                            } else {
                                (4., joint_tone)
                            };
                            let deep = if sheet.is_some() { 0.02 } else if drum8 { 0.018 } else { 0.012 };
                            for j in js::range(if sheet.is_some() { 2. } else { 1. }, n) {
                                pole(f + length * j / n, deep, 0.006, joint, tone);
                            }
                        }
                        if round && clad == Clad::Tile && super::stations::k5_walls::ribbed_shaft(&self.c.line.code, &st.stop.code) {
                            b.box_(Mat::STEEL, d, x, f + length / 2., (radius + 0.008) * 2., length, 0.11, 0x9a9b98);
                        }
                        if seams && round {
                            // Two thin blades through the shaft leave four upright joints.
                            let across = (radius + 0.006) * 2.;
                            for [w, l] in [[across, joint_wide], [joint_wide, across]] {
                                b.box_(joint, d, x, f + length / 2., w, length, l, joint_tone);
                            }
                        }
                        let plain = self.form.and_then(|form| form.band_from).unwrap_or(0.);
                        if let Some(band) = detail.band.or(self.survey.band).filter(|_| !by_down && js::abs(d - st.d) > plain && !(red && !gate && i % 2. == 1.)) {
                            // Green for Line 7 at Gunja (#18460, #24659).
                            let band = if !WEB_LOOK && st.stop.code == "544" { 0x3f5a3c } else { band };
                            // The band of Chungjeongno sits between the darker courses (#25780).
                            let at = if detail.belts.is_some() && !WEB_LOOK { 1.72 } else { finish.map_or(2.36, |p| p.band_height) };
                            pole(f + at, 0.2, 0.006, Mat::PAINT, band);
                        }
                        if let Some(band) = self.form.as_ref().and_then(|form| form.band).filter(|_| !by_down) {
                            pole(f + 2.56, 0.2, 0.006, Mat::PAINT, band);
                        }
                        if let Some((color, belts)) = detail.belts.filter(|_| round && !WEB_LOOK) {
                            // Darker courses of the same upright tiles (Chungjeongno).
                            let across = radius * 2. + 0.006;
                            for [h, thick] in belts {
                                b.place(&tile_shaft(radius, thick, true, wide), mat("post-tile"), d, x, f + h, across, thick, across, color);
                            }
                        }
                        if finish.is_some_and(|p| p.hoops) {
                            for h in [1.35, 2.35] {
                                pole(f + h, 0.12, 0.004, Mat::STEEL, 0xb4b7b8);
                            }
                        }
                        if finish.is_some_and(|p| p.collar) {
                            for j in js::range(0., 4.) {
                                pole(y - 0.2 - j * 0.12, 0.07, 0.006, Mat::STEEL, 0xb9babb);
                            }
                        }
                        if finish.is_some_and(|p| p.capital) {
                            // Under the low ceiling beside the gable of Jongno 3-ga (28964, 41384, 47010).
                            let (top, flare) = match self.form.as_ref().filter(|_| st.stop.code == "534") {
                                Some(form) => (js::min(y, f + form.height), 0.32),
                                None => (y, 0.24),
                            };
                            column_head(b, d, x, top, radius, flare, detail.post_color.or(self.survey.post_color).unwrap_or(paint));
                        // A low ceiling hides the collar.
                        } else if self.form.as_ref().is_none_or(|p| p.ceiling.is_none() || f + p.height > y - 0.2) {
                            pole(y - 0.05, 0.1, 0.02, Mat::STEEL, 0x9a9c9d);
                        }
                    } else if detail.forest == Some(true) {
                        for j in js::range(1., 5.) {
                            pole(f + height * j / 5., 0.011, 0.004, Mat::STEEL, 0x83857e);
                        }
                    } else {
                        let band = detail.band.or(self.survey.band).unwrap_or(trim);
                        pole(y - 0.22, 0.44, 0.045, Mat::PAINT, dark);
                        pole(y - 0.5, 0.096, 0.012, Mat::PAINT, band);
                        pole(y - 0.6, 0.043, 0.012, Mat::STEEL, 0xbcc2c5);
                        if theme == 0. || self.luxury {
                            pole(f + 0.76, 0.026, 0.01, Mat::PAINT, band);
                            pole(f + 0.82, 0.016, 0.01, Mat::PAINT, dark);
                        }
                    }
                }
                if let Some(plastic) = plastic {
                    for &(h, thick, color) in &plastic.bands {
                        if plastic.band_tile && round {
                            let across = radius * 2. + 0.012;
                            b.place(&tile_shaft(radius, thick, true, wide), mat("post-tile"), d, x, f + h, across, thick, across, color);
                        } else if round {
                            b.hoop(Mat::PAINT, d, x, f + h, radius + 0.004, thick, color);
                        } else {
                            pole(f + h, thick, 0.004, Mat::PAINT, color);
                        }
                    }
                    for &(h, thick, color) in &plastic.fret {
                        pole(f + h, thick, 0.0065, FRET, color);
                    }
                    for &[h, thick, extra] in plastic.steel.iter().filter(|[h, ..]| f + h < y) {
                        pole(f + h, thick, extra, Mat::STEEL, 0xa9adae);
                    }
                    if let Some(form) = self.form.as_ref().filter(|form| plastic.fan > 0. && form.ceiling.is_some()) {
                        b.face(mat("slat-fan"), d, x, f + form.height - 0.012, plastic.fan, plastic.fan, 0., 0xffffff, HALF);
                    }
                    for (n, &(w, color, finish)) in plastic.stripe.iter().enumerate() {
                        let base = f + 0.15;
                        let top = js::min(y, f + self.form.as_ref().map_or(3.3, |form| form.height));
                        let r = radius - 0.022 + n as f64 * 0.003;
                        for q in [-1., 1.] {
                            b.box_(finish, d + q * r, x, (base + top) / 2., w, top - base, 0.05, color);
                            b.box_(finish, d, x + q * r, (base + top) / 2., 0.05, top - base, w, color);
                        }
                    }
                    if plastic.octagon && x == column && i % 4. == 1. && (d < stairs - 4. || d > stairs + 13.) {
                        octagon_bench(b, d + 3.1, center, f);
                    }
                    // One stone rider past the stairs, between two benches.
                    if plastic.octagon && x == column && i % 4. == 3. && (stairs + 14. ..stairs + 38.8).contains(&d) {
                        horse_rider(b, d + 3.1, center, f);
                        self.posts.borrow_mut().push([d + 3.1, center, 0.9]);
                    }
                    // Leave the way to the stairs free on both sides.
                    let clear = i % 4. == if x == line { 1. } else { 3. } && (d < stairs - 3. || d > stairs + 12.);
                    if let Some(ring) = ring.filter(|_| clear) {
                        seated = true;
                        ring_seats(b, plastic, ring, d, x, f, radius);
                    }
                }
                let aside = d < stairs - 3. || d > stairs + 12.;
                if foot_seat_stop(&self.c.line.code, &st.stop.code) && i % 4. == (if x == line { 1. } else { 3. }) && aside {
                    foot_seat(b, d, x, f, radius);
                    seated = true;
                }
                if !seated {
                    self.posts.borrow_mut().push([d, x, radius]);
                }
                if let Some(color) = twin_bench_color(&self.c.line.code, &st.stop.code).filter(|_| i % 3. == 1.) {
                    twin_bench(b, d + 3.1, x, f, color);
                }
                if let Some(pad) = self.form.and_then(|p| p.pad) {
                    b.sweep(platform_finish::PAVING, d - 1., d + 1., &[P(x - 1., f + 0.0095), P(x + 1., f + 0.0095)], pad, platform_finish::PAVING_PITCH, 1.55);
                }
                super::stations::line2_rest::column(b, &st.stop.code, i, [d, x, f], radius, x + delta * (js::abs(line) - e), [self.a, self.z]);
                if round {
                    super::stations::k5_survey::neck(b, &st.stop.code, i, [d, x, f], radius, length, aside);
                }
                b.face(Mat::SHADOW, d, x, f + 0.026, 2., 1.7, 0., 0xffffff, -HALF);
                // A single row serves both sides of the island.
                let faced = second && row && isle;
                if round && i % 2. == 0. && !plain_halls() {
                    transfer_sheets(b, &self.c.line.code, &st.stop.code, d, x, f, radius, delta);
                    if faced {
                        transfer_sheets(b, &self.c.line.code, &st.stop.code, d, x, f, radius, -delta);
                    }
                }
                let taken = round && i % 4. == 2. && !WEB_LOOK && way_sheets(b, &self.c.line.code, &st.stop.code, d, x, f, radius, delta);
                if round && aside {
                    super::stations::k5_walls::column_map(b, &st.stop.code, i, [d, x, f], radius);
                }
                if round && i % 2. == 0. {
                    super::stations::line1_east_sites::roses(b, &st.stop.code, [d, x, f], radius, delta);
                }
                let sign_x = x + delta * (radius + 0.025);
                // At Bulgwang every other column has the blade to Line 3 where the
                // name sheet would be (824).
                let blade = !WEB_LOOK && round && i % 2. == 0. && self.c.line.code == "K6" && st.stop.code == "612";
                if blade || taken {
                } else if self.korea && round && finish.is_some() && radius > 0.4 && self.labels.column.as_ref().is_none_or(|c| c.bend) {
                    // Large sheets follow the curve of the wide Seoul columns, in
                    // front of the corners of a flat strip up the shaft.
                    let strips = plastic.iter().flat_map(|p| &p.stripe).enumerate();
                    let clear = strips.map(|(n, &(w, ..))| js::hypot(&[radius + 0.003 + n as f64 * 0.003, w / 2.]) + 0.006);
                    let five = !WEB_LOOK && self.c.line.code.starts_with("K5");
                    // Clear of the map of the line at Gwanghwamun (860) and of the steel strip.
                    let out = if five && st.stop.code == "533" && i % 4. == 0. {
                        0.02
                    } else if super::stations::k5_walls::ribbed_shaft(&self.c.line.code, &st.stop.code) {
                        0.016
                    } else {
                        0.008
                    };
                    let r = clear.fold(radius + out, js::max);
                    let ratio = self.labels.column.as_ref().map_or(4. / 3., |c| c.py / c.px);
                    let height = r * WRAP_ANGLE * ratio;
                    let label = self.labels.pole_at(x == line);
                    b.wrap(Mat::STEEL, d, x, f + 1.62, r - 0.003, height + 0.03, delta * HALF, 0x8d979b);
                    b.wrap(label, d, x, f + 1.62, r, height, delta * HALF, WHITE);
                    if middle || faced {
                        b.wrap(Mat::STEEL, d, x, f + 1.62, r - 0.003, height + 0.03, -delta * HALF, 0x8d979b);
                        b.wrap(self.labels.pole_at(false), d, x, f + 1.62, r, height, -delta * HALF, WHITE);
                    }
                } else if self.korea {
                    let (width, height) = self.labels.column.as_ref().map_or((0.5, 0.667), |c| (c.width, c.height));
                    let sides = [(delta, x == line), (-delta, false)];
                    for (to, near) in sides.into_iter().take(if faced { 2 } else { 1 }) {
                        let at = x + to * (radius + 0.025);
                        b.box_(Mat::STEEL, d, at, f + 1.6, 0.042, height + 0.037, width + 0.036, 0x8d979b);
                        b.face(self.labels.pole_at(near), d, at + to * 0.024, f + 1.6, width, height, to * HALF, WHITE, 0.);
                    }
                } else {
                    b.box_(Mat::STEEL, d, sign_x, f + 1.6, 0.042, 1.52, 0.408, 0x8d979b);
                    b.face(
                        self.labels.pole,
                        d,
                        sign_x + delta * 0.024,
                        f + 1.6,
                        0.372,
                        1.485,
                        delta * HALF,
                        WHITE,
                        0.,
                    );
                    b.box_(Mat::STEEL, d, sign_x, f + 0.712, 0.039, 0.118, 0.404, 0x84898c);
                    b.face(
                        self.labels.operator,
                        d,
                        sign_x + delta * 0.021,
                        f + 0.712,
                        0.382,
                        0.104,
                        delta * HALF,
                        WHITE,
                        0.,
                    );
                }
                if i % 4. == 3. && (faced || second && isle && near_stair) {
                    // Clear of the name sheets on both faces, and of the flight beside the column.
                    b.box_(Mat::RED, d + radius + 0.04, x, f + 1.14, 0.23, 0.48, 0.12, tint(0x881816, 0.4));
                } else if i % 4. == 3. {
                    b.box_(
                        Mat::RED,
                        d,
                        x - delta * (radius + 0.04),
                        f + 1.14,
                        0.12,
                        0.48,
                        0.23,
                        tint(0x881816, 0.4),
                    );
                }
            }
            if near_stair || block.is_some_and(|[from, to]| d > from - 5.8 && d < to) {
                continue;
            }
            if isle && row && !WEB_LOOK {
                line2_gwanak::island(b, &st.stop.code, [i, count], [d, center, f]);
                super::stations::line1_jongno_sites::island(b, &st.stop.code, [i, count], [d, center, f]);
                super::stations::line1_rest::island(b, &st.stop.code, [i, count], [d, center, f]);
                super::stations::k7_survey::island(b, &st.stop.code, [d, center, f]);
            }
            if isle {
                super::stations::k5_walls::island(b, &st.stop.code, [i, count], [d, center, f]);
            }
            // Nothing stands in the way to the foot of the stairs.
            let clear = |ahead: f64, half: f64, x: f64| {
                let beside = !self.on_island() || js::abs(x - self.stair_axis()) > self.stair_width() / 2. + 0.35;
                beside || d + ahead + half < stairs - 2.4 || d + ahead - half > stairs + 10.4
            };
            let near = self.details[0];
            let wall_bench = apart.is_some() || (self.single || !isle && !self.stacked)
                && (finish.is_some() || near.bench.is_some() || near.bench_seat_count.is_some() || near.forest == Some(true));
            let lines = matches!(&*self.c.line.code, "K5" | "K5M" | "K6") && self.labels.charts.is_some();
            let middle = matches!(js::round(js::abs(d - st.d) / 6.2), 4. | 5.);
            if isle && divider.is_none() && i % 5. == 2. && lines && !middle {
                wire_basket(b, d + 1.25, column, f);
                if second && !row {
                    wire_basket(b, d + 1.25, full - column, f);
                }
            }
            if !wall_bench && !island_seats && ring.is_none() && twin.is_none() && i % 3. == 1. && i < count * 2. - 1. && clear(3.1, 0.95, column + s * 0.22) {
                self.bench(d + 3.1, column + s * 0.22, s);
                if second {
                    self.bench(d + 3.1, full - column - s * 0.22, -s);
                }
            }
            let sold = !isle || island_rule::machine(&self.c.line.code, &st.stop.code, Some(i).filter(|_| row));
            // On a single row of columns everything stands on one line.
            let off_seats = |ahead: f64| !row || !island_seats || SEATS.iter().all(|o| js::abs(d + ahead - st.d - o) > 1.6);
            let alone = !row || i % 3. != 1. && i % 4. != 2. && off_seats(2.06);
            if sold && !wall_bench && alone && divider.is_none() && i % 5. == 0. && !(plastic.is_some_and(|p| p.octagon) && i % 4. == 1.) && i < count * 2. - 1. && clear(2.06, 0.6, if isle { center + 0.07 } else { self.wall + 0.44 }) {
                let body = finish.and_then(|p| p.vending).filter(|_| isle).unwrap_or(vending_paint(&self.c.line.code));
                self.vending(d + 2.06, if isle { center + 0.07 } else { self.wall + 0.44 }, s, body);
                // The machine of the other side stands beside it on one island, where
                // the bay has neither a seat nor a map.
                if second && isle && !paired {
                    if i % 3. != 1. && i % 4. != 2. && off_seats(3.3) && clear(3.3, 0.6, center - 0.07) {
                        self.vending(d + 3.3, center - 0.07, -s, body);
                    }
                } else if second {
                    self.vending(d + 2.06, if isle { full - center - 0.07 } else { self.far_wall - 0.44 }, -s, body);
                }
            }
            let mapped = !isle || island_rule::map(&self.c.line.code, &st.stop.code, d - stairs);
            if mapped && near.forest != Some(true) && apart.is_none() && !island_seats && twin.is_none() && i % 4. == 2. && i < count * 2. - 1. && !(finish.is_some() && (!isle || self.single)) && clear(3.1, 2.1, column + s * 0.24) {
                if isle && info_stand_stop(&self.c.line.code, &st.stop.code) {
                    info_stand(b, d + 3.1, column, f);
                    if second && js::abs(full - 2. * column) > 0.5 {
                        info_stand(b, d + 3.1, full - column, f);
                    }
                    continue;
                }
                let x = column + s * 0.24;
                for (x, s) in [(x, s), (full - x, -s)].into_iter().take(if second { 2 } else { 1 }) {
                    b.box_(Mat::PAINT, d + 3.1, x, f + 1.49, 0.132, 1.12, 4.15, 0x3b4248);
                    b.face(self.labels.map, d + 3.1, x - s * 0.075, f + 1.49, 4., 1., -s * HALF, WHITE, 0.);
                    // People walk on both sides of it on an island.
                    if self.on_island() {
                        b.face(self.labels.map, d + 3.1, x + s * 0.075, f + 1.49, 4., 1., s * HALF, WHITE, 0.);
                    }
                    for o in [-1., 1.] {
                        b.box_(Mat::STEEL, d + 3.1 + o * 1.7, x, f + 0.52, 0.085, 1.04, 0.085, 0x636a70);
                    }
                }
            }
        }
        if self.c.line.code == "Kl" && s < 0. {
            match self.hall.get() {
                Some(hall) if hall.open.is_some() => atrium_stairs(b, st, hall, f, y),
                // Their stairs lead down (`pits`).
                _ if ui_pit(&self.c, st).is_some() => {}
                hall => {
                    for (wall, s) in [(self.wall, 1.), (self.far_wall, -1.)] {
                        ui_stairs(b, stairs, wall, f, y, s, if hall.is_some() { 3. } else { 0. });
                    }
                }
            }
            ui_hydrant(b, st.d + 2.15, self.wall, self.floor);
        } else {
            let top = self.form.as_ref().filter(|form| form.ceiling.is_some()).map_or(y, |form| js::min(y, f + form.height + 0.03));
            let climb_in = |b: &Batch, x: f64, turn: f64| {
                self.stairs_in(b, stairs, x, turn);
                if self.form.is_none_or(|form| form.flight_kind.is_none()) {
                    let [own, span] = self.stair_well();
                    let x = if self.lifts() == [0., 0.] { x } else if turn > 0. { own } else { self.wall + self.far_wall - own };
                    stair_sides(b, &self.c.line.code, &st.stop.code, stairs, x, f, y, top, span, turn);
                }
            };
            let climb = |x: f64, turn: f64| climb_in(b, x, turn);
            let near = self.stair_axis();
            climb(near, 1.);
            if self.mixed {
                if self.hall.get().is_some() {
                    self.flanked(|| climb(self.wall + self.far_wall - self.stair_axis(), -1.));
                }
            } else if self.hall.get().is_some_and(|hall| hall.flights.len() == 2) {
                climb(self.wall + self.far_wall - near, -1.);
            }
            if let Some((part, middle)) = self.turned_part() {
                let side = self.wall + self.far_wall;
                // 디딤판과 등의 목록은 배치의 자리로 적히므로 역의 자리로 옮긴다.
                *part.boxes.borrow_mut() = Some(vec![]);
                *part.lamps.borrow_mut() = Some(vec![]);
                climb_in(&part, near, 1.);
                climb_in(&part, side - near, -1.);
                let (boxes, lamps) = (part.boxes.take(), part.lamps.take());
                if let Some(list) = &mut *b.boxes.borrow_mut() {
                    list.extend(boxes.into_iter().flatten().map(|call| BoxCall { d: 2. * middle - call.d, x: side - call.x, ..call }));
                }
                if let Some(list) = &mut *b.lamps.borrow_mut() {
                    list.extend(lamps.into_iter().flatten().map(|lamp| Lamp { d: 2. * middle - lamp.d, x: side - lamp.x, ..lamp }));
                }
                self.second.borrow_mut().push(part);
            }
        }
        if let Some(down) = &down {
            transfer_stairs(b, down, f, y, Some(self.labels.transfer_down.unwrap_or(self.labels.exit)), Look::white());
        } else {
            for p in &self.pits() {
                let near = p.x < self.platform_axis;
                let (detail, pattern, kind) = self.wall_look(if near { 1. } else { -1. });
                let look = Look {
                    wall: kind.map_or_else(|| self.wall_finish(), Wall::material),
                    tile: kind.map_or(1., Wall::pitch),
                    color: pattern.and_then(|p| p.tile).or(detail.tile).or(self.survey.tile).unwrap_or(tiles),
                    glass: Some(0x8fb0a8),
                    bare: if near { -1. } else { 1. },
                };
                transfer_stairs(b, p, f, y, None, look);
            }
        }
        self.machines();
        let sides = super::props::placing::platform::under::Sides {
            form: self.form.as_ref(),
            walls: [self.wall, self.far_wall],
            ends: [self.a, self.z],
            floor: f,
            board: self.labels.plaque.as_ref().map_or(3.96, |p| p.width),
            lockers: [-25.85, 30.55].map(|near| self.locker_bay(near)),
            // The platforms of these halls are as wide on either side.
            lean: self.form.as_ref().zip(self.aprons.borrow().first()).and_then(|(form, p)| wall_lean(form, p.right - p.left, y - f)),
        };
        super::props::placing::platform::under::fit(b, st, &sides);
        if let Some(row) = pier_row(station_key(&self.c.line.code, &st.stop.code)) {
            let sense = row.toward * self.c.dir;
            let top = self.form.as_ref().filter(|form| form.ceiling.is_some()).map_or(y, |form| js::min(y, f + form.height + 0.03));
            for (x, s) in [(self.wall, 1.), (self.far_wall, -1.)] {
                transfer_piers(b, &row, if sense > 0. { self.z } else { self.a }, sense, x, s, f, top);
            }
        }
        if let Some(glazed) = platform_lift(&self.c.line.code, &st.stop.code).filter(|_| !isle && !self.stacked && self.c.line.code != "Ki") {
            let height = self.form.filter(|form| form.ceiling == Some(Ceiling::Flat)).map_or(y - f, |form| form.height);
            // Outside the narrow part on either platform.
            for (wall, q) in [(self.wall, 1.), (self.far_wall, -1.)] {
                lift_shaft(b, &glazed, st.d + glazed.at, wall, q, f, height);
            }
        }
        if let Some(divider) = divider {
            let plaque = self.labels.plaque.as_deref();
            let name = |back| self.labels.name_for(back);
            let spine = Spine {
                a: self.a,
                z: self.z,
                d: st.d,
                f,
                y: self.form.filter(|form| form.ceiling == Some(Ceiling::Flat)).map_or(y, |form| f + form.height),
                near: column + 0.5,
                far: gap - column - 0.5,
                open: self.spine_open().to_vec(),
                bands: plaque.map_or(&[], |p| &p.bands),
                board: plaque.map(|p| SpineBoard { at: p.at, width: p.width, height: p.height, name: &name }),
            };
            form_spine(b, divider, &spine);
        }
        let locker = |d: f64, x: f64| {
            self.cabinet(d, x, 0.);
            if second && paired {
                self.cabinet(d, full - x, 0.);
            }
        };
        if apart.is_some() {
            for run in self.middle_walls() {
                let within = |o: f64| (run.a..run.z).contains(&(st.d + o));
                if within(-43.) {
                    self.vending(st.d - 43., run.x + run.s * 0.44, -run.s, finish.and_then(|p| p.vending).unwrap_or(vending_paint(&self.c.line.code)));
                }
                if within(30.55) && finish.is_some_and(|p| p.cabinet) {
                    self.cabinet(st.d + 30.55, run.x + run.s * 0.27, run.s);
                }
            }
        } else if finish.is_some_and(|p| p.cabinet) && divider.is_none() {
            for near in [-25.85, 30.55] {
                let o = if isle && !self.single { near } else { self.locker_bay(near) };
                if js::abs(o) + 2. >= st.half {
                    continue;
                }
                if self.single {
                    self.cabinet(st.d + o, if s > 0. { self.far_wall - 0.27 } else { self.wall + 0.27 }, -s);
                } else if isle && (self.c.line.code.starts_with("K5") || self.c.line.code.starts_with("K6")) {
                    // Island lockers on lines 5 and 6 stand against a column.
                    // The fifth bay ahead has the route map.
                    locker(st.d + js::sign(o) * 4. * 6.2 + 1.05, column);
                } else if isle && self.c.line.code == "K7" && !row && finish.is_some_and(|p| p.posts == Posts::All) {
                    // On line 7 the case and its end panel follow the column.
                    locker(st.d + js::sign(o) * 4. * 6.2 + 1.6, column);
                } else if row && s > 0. {
                    // A single row of columns stands on the same line.
                    // So do the seats, the maps and the machines.
                    let free = |k: &f64| {
                        let i = k + count;
                        let clear = if island_seats { SEATS.iter().all(|x| js::abs(k * 6.2 + 3.1 - x) > 1.6) } else { i % 3. != 1. && i % 4. != 2. };
                        i % 5. != 0. && clear
                    };
                    let k = js::round(o / 6.2);
                    let k = [k, k - 1., k + 1.].into_iter().find(free).unwrap_or(k);
                    locker(st.d + k * 6.2 + 3.1, center);
                } else if s > 0. {
                    locker(st.d + o, center);
                } else {
                    let walls = [(self.wall, 1.), (self.far_wall, -1.)];
                    for &(wall, q) in &walls[..if self.stacked { 1 } else { 2 }] {
                        let d = st.d + o;
                        let runs = wall_runs(self.form.as_ref(), self.a, self.z, st.d, wall, q, Some(self.c.dir));
                        let run = runs.iter().find(|run| d >= run.a && d < run.z).unwrap();
                        self.cabinet(d, run.x + q * 0.27, q);
                    }
                }
            }
        }
        if self.mixed && finish.is_some_and(|p| p.cabinet) {
            let runs = wall_runs(self.form.as_ref(), self.a, self.z, st.d, self.far_wall, -1., Some(self.c.dir));
            for near in [-25.85, 30.55] {
                let o = self.locker_bay(near);
                let d = st.d + o;
                if let Some(run) = runs.iter().find(|run| js::abs(o) + 2. < st.half && d >= run.a && d < run.z) {
                    self.cabinet(d, run.x - 0.27, -1.);
                }
            }
        }
        // The shop of Indeogwon stands on the platform towards Seoul.
        if let Some(shop) = wall_shop(&self.c.line.code, &st.stop.code) {
            let x = if self.c.dir < 0. { self.wall + 1.08 } else { self.far_wall - 1.08 };
            platform_shop(b, st.d - 42. * self.c.dir, x, f, &shop);
        }
        if let Some(body) = finish.and_then(|p| p.vending).filter(|_| !isle) {
            for (w, q) in [(self.wall, 1.), (self.far_wall, -1.)] {
                let runs = wall_runs(self.form.as_ref(), self.a, self.z, st.d, w, q, Some(self.c.dir));
                let at = |o: f64| {
                    let d = st.d + o;
                    (d, runs.iter().find(|run| d >= run.a && d < run.z).unwrap().x)
                };
                let machine = self.locker_bay(-35.4);
                let (d, x) = at(machine);
                self.vending(d, x + q * 0.42, -q, body);
                // Bottle bank with a glazed door. At Sanseong a bench stands between the two.
                let (bank, wall) = at(machine - 4.7);
                let c = wall + q * 0.35;
                b.box_(Mat::PAINT, bank, c, f + 0.98, 0.62, 1.96, 1.05, 0x6d7264);
                b.box_(Mat::GLASS, bank, c + q * 0.316, f + 1.12, 0.012, 1.42, 0.86, 0x9fb0ad);
                for h in [0.55, 0.95, 1.35, 1.75] {
                    b.box_(Mat::BASE, bank, c + q * 0.312, f + h, 0.012, 0.03, 0.84, 0xb9bdb6);
                }
            }
        }
    }
    /// Drink machines against the platform wall of the Gyeongui Line below
    /// ground. The Gajwa pair is a drink machine and a coffee machine (40319). The
    /// red and yellow ones of 40313 stand in its concourse.
    fn machines(&self) {
        let (line, stop) = (&*self.c.line.code, &*self.st.stop.code);
        let (paint, near) = match stop {
            _ if line != "Kc" => match super::props::placing::platform::machines(line, stop) {
                // The same place on the ground from either direction.
                Some((paint, near)) => (paint, near * self.c.dir),
                None => return,
            },
            "K311" => ([0x9da3a7, 0x9da3a7], 38.),
            "K313" => ([0xa9adb1, 0xa9adb1], 38.),
            "K314" => ([0xe3e4e2, 0xe3e4e2], 38.),
            "K315" if !WEB_LOOK => ([0xaeb3b6, 0x9a7430], 38.),
            "K315" => ([0xa51f1f, 0xd9cf6a], 38.),
            _ => return,
        };
        let d = self.st.d + self.locker_bay(near);
        // The posters of Ichon reach 0.12 m out behind the machines, est.
        let out = if line == "Kc" { 0.42 } else { 0.52 };
        for (x, q) in [(self.wall, 1.), (self.far_wall, -1.)] {
            vendors(&self.batch, d, x + q * out, self.floor, q, &paint, false);
        }
    }
    /// Joint between two poster bays, clear of route maps and name boards.
    fn locker_bay(&self, near: f64) -> f64 {
        let end = js::floor((self.st.half - 3.) / 4.7) as i32;
        let poster = |n: i32| n != 0 && (n + end) % 3 != 1 && (n + end) % 5 != 2;
        let (mut best, mut least) = (near, f64::INFINITY);
        for n in -end..end {
            let o = (n as f64 + 0.5) * 4.7;
            let away = js::abs(o - near);
            if poster(n) && poster(n + 1) && away < least {
                (best, least) = (o, away);
            }
        }
        best
    }
    /// Rescue equipment locker, a plain blue box about 2 m high.
    fn cabinet(&self, d: f64, x: f64, s: f64) {
        let &Core {
            batch: ref b, floor: f, ..
        } = self;
        if matches!(&*self.c.line.code, "K7" | "K8") {
            return self.glazed_cabinet(d, x, s);
        }
        if matches!(&*self.c.line.code, "K3" | "K4") {
            return relief_case(b, &self.c.line.code, &self.st.stop.code, d, x, s, f);
        }
        let (h, w, l) = (2.02, 0.5, 0.62);
        b.box_(Mat::PAINT, d, x, f + h / 2., w, h, l, 0x1c4f9c);
        b.box_(Mat::RUBBER, d, x, f + 0.05, w + 0.01, 0.1, l + 0.01, 0x23272b);
        let label = mat("locker");
        for o in [-1., 1.] {
            b.face(label, d + o * (l / 2. + 0.006 + b.print_gap(d)), x, f + 1.3, 0.38, 1.235, if o < 0. { 0. } else { PI }, WHITE, 0.);
        }
        if s != 0. {
            b.face(label, d, x + s * (w / 2. + 0.006 + b.print_gap(d)), f + 1.3, 0.38, 1.235, s * HALF, WHITE, 0.);
        }
    }
    /// Lines 7 and 8 have a glazed case beside one blue end panel. The
    /// label faces along the platform, as at Sangbong and Junggok.
    fn glazed_cabinet(&self, d: f64, x: f64, s: f64) {
        let &Core {
            batch: ref b, floor: f, ..
        } = self;
        if let Some(o) = cooler_beside(&self.c.line.code, &self.st.stop.code, s != 0.) {
            tower_cooler(b, d + o, x, s, f, 0xe2e4e1);
        }
        let u = js::or(s, 1.);
        let q = x + u * 0.05;
        let at = d - 0.62;
        b.box_(Mat::PAINT, at, q, f + 1.04, 0.62, 2.08, 0.26, 0x1c4f9c);
        for o in [-1., 1.] {
            b.plate(mat("locker"), at, q, f + 1.3, 0.38, 1.235, if o < 0. { 0. } else { PI }, 0.136 + b.print_gap(at), WHITE);
        }
        let mid = d + 0.17;
        b.box_(Mat::STEEL, mid, q, f + 0.96, 0.52, 1.86, 1.3, 0xb9bdbd);
        b.box_(Mat::RUBBER, mid, q, f + 0.04, 0.53, 0.08, 1.32, 0x3a3d40);
        for o in if s != 0. { vec![u] } else { vec![-1., 1.] } {
            b.box_(Mat::BASE, mid, q + o * 0.262, f + 1.38, 0.012, 0.82, 1.16, 0xe9e8e2);
            b.box_(Mat::GLASS, mid, q + o * 0.264, f + 0.5, 0.012, 0.76, 1.16, 0x7f9391);
            for (k, color) in [(-0.29, 0xcfe0c4), (0.29, 0xdcd3bd)] {
                b.box_(Mat::BASE, mid + k, q + o * 0.27, f + 1.36, 0.006, 0.6, 0.42, color);
            }
            b.box_(Mat::PAINT, mid, q + o * 0.271, f + 0.94, 0.01, 0.09, 1.16, 0xb93a34);
        }
    }
    /// Edge of the turning road between two islands of Incheon Line 1.
    fn turning(&self, x: f64) -> bool {
        self.fitted.is_some() && self.st.siding.as_deref() == Some("middle") && x > self.edge + 1. && x < gap_at(&self.c, self.st.d) - self.edge - 1.
    }
    /// Walls round the rooms in the middle of an island. None elsewhere.
    fn middle_walls(&self) -> Vec<WallRun> {
        let depth = self.form.and_then(|form| form.apart).filter(|_| self.on_island());
        depth.map_or_else(Vec::new, |depth| apart_runs(depth, [self.edge, self.gap - self.edge], [self.a, self.z], self.st.d - 9.5).to_vec())
    }
    /// Stairs of Lines 7 and 8 stand open to the platform, against the wall.
    fn open_stairs(&self) -> bool {
        self.form.is_some_and(|p| p.ceiling.is_some()) && matches!(&*self.c.line.code, "K7" | "K8")
    }
    fn keep(&self, stands: Stands) {
        self.posts.borrow_mut().extend(stands.posts);
        self.seats.borrow_mut().extend(stands.seats);
        self.climbs.borrow_mut().extend(stands.stairs);
    }
    /// What stands at the columns of the islands. Last, so that it finds a free one.
    fn dress_islands(&self) {
        // Line 9 has islands that are not on the side of `on_island`.
        if !(self.on_island() || self.nine) || self.outdoor || self.st.absent {
            return;
        }
        let aprons = self.aprons.borrow();
        let open = aprons.iter().filter(|p| p.left > self.wall + 0.01 && p.right < self.far_wall - 0.01);
        let spans: Vec<[f64; 2]> = open.map(|p| [p.left, p.right]).collect();
        let form = self.form.as_ref();
        let spine = form.is_some_and(|form| form.divider.is_some()) && self.side > 0.;
        // `form_spine` hangs a name board every 14.1 m.
        let mut gaps = if spine { self.spine_open().to_vec() } else { vec![] };
        if let Some(plaque) = self.labels.plaque.as_ref().filter(|_| spine) {
            gaps.extend((-8..=8).map(|n| self.st.d + f64::from(n) * 14.1).map(|d| [d - plaque.width / 2. - 0.1, d + plaque.width / 2. + 0.1]));
        }
        // Wide strips are paving. A path without a side of its own runs down the middle.
        let mut trail = form.filter(|form| form.trail_width.is_none()).map_or(vec![], |form| form.trail.to_vec());
        trail.extend(form.filter(|form| form.lane.is_some() && form.lane_sides.is_none()).map(|form| form.lane_beside.unwrap_or(0.)));
        super::props::placing::platform::under_island::fit(
            &self.batch,
            &self.st,
            &super::props::placing::platform::under_island::Isles {
                spans: &spans,
                posts: &self.posts.borrow(),
                seats: &self.seats.borrow(),
                pits: &self.pits().iter().map(|p| [p.from, p.to]).chain(self.climbs.borrow().iter().copied()).collect::<Vec<_>>(),
                trail: &trail,
                lanes: form.filter(|form| form.lane.is_some()).and_then(|form| form.lane_sides),
                core: form.and_then(|form| form.core).map(|_| WALL_HALF).or_else(|| spine.then(|| self.gap / 2. - self.edge - 3.)),
                gaps: &gaps,
                floor: self.floor,
            },
        );
    }
    /// Ways through the wall of `form_spine`: at the stairs and near both ends.
    fn spine_open(&self) -> [[f64; 2]; 3] {
        let d = self.st.d;
        [[d - 12.9, d + 3.1], [d - 49., d - 43.6], [d + 43.6, d + 49.]]
    }
    fn on_island(&self) -> bool {
        (self.side > 0. || self.isle) && !self.single && !self.flank.get()
    }
    /// Lay out the stairs of the platform against the wall opposite an island,
    /// as if it lay along the near wall. Mirror what comes out.
    fn flanked<T>(&self, layout: impl FnOnce() -> T) -> T {
        self.flank.set(true);
        let out = layout();
        self.flank.set(false);
        out
    }
    /// Middle of every door of a train that stands at the platform.
    fn door_centres(&self) -> Vec<f64> {
        self.c.line.train.all_doors().map(|ahead| self.st.d + ahead).collect()
    }
    /// Broad flights on islands have a double rail down the middle.
    fn middle_rail(&self) -> bool {
        let kind = self.form.and_then(|form| form.flight_kind);
        !self.outdoor && self.stair_width() >= 2.4 && !matches!(kind, Some(FlightKind::Lift | FlightKind::Pair)) && !self.open_stairs() && self.on_island()
    }
    /// The escalators beside the stairs. Those of the Sillim Line stand next to the
    /// wall (6952, 6957, 6970, 6932, 6944, 406), at Sillim itself on one side of the
    /// flight in the middle (6926, 32014). They are left out where the platform is too narrow.
    fn lift_kind(&self) -> Lifts {
        // Two escalators at Donggureung (7580).
        if !WEB_LOOK && self.c.line.code == "K8" && &*self.st.stop.code == "806" {
            return Lifts::Only;
        }
        if WEB_LOOK || self.c.line.code != "Kn" {
            return self.form.map_or(Lifts::None, |form| form.lift);
        }
        match &*self.st.stop.code {
            "S408" => Lifts::One,
            "S402" | "S405" | "S406" | "S407" | "S409" | "S411" if self.on_island() => Lifts::One,
            "S402" | "S405" | "S406" | "S407" | "S409" | "S411" if self.stair_depth() >= 4.9 => Lifts::Beside,
            _ => Lifts::None,
        }
    }
    /// Two escalators take the place of the steps.
    fn moving_only(&self) -> bool {
        self.lift_kind() == Lifts::Only && !self.on_island()
    }
    /// Escalators on the wall side of the stairs and on the platform side.
    fn lifts(&self) -> [f64; 2] {
        match self.lift_kind() {
            Lifts::None => [0., 0.],
            _ if self.moving_only() => [0., 0.],
            Lifts::One if self.on_island() => [0., 1.],
            _ if self.on_island() => [1., 1.],
            Lifts::Pair => [0., 2.],
            _ => [1., 0.],
        }
    }
    /// A leaning wall leaves this much more room for the stairs.
    fn lean(&self) -> f64 {
        if self.form.is_some_and(|form| form.tilt) { LEAN_DEPTH } else { 0. }
    }
    /// Stairs climb in the middle of an island, else along the wall.
    fn stair_axis(&self) -> f64 {
        if self.open_stairs() && !self.on_island() {
            return self.wall + self.lifts()[0] * LIFT_WIDTH - self.lean() + self.stair_width() / 2.;
        }
        match self.side > 0. && !self.flank.get() {
            true if self.single => self.far_wall - 1.26,
            true => {
                let one = self.lift_kind() == Lifts::One;
                self.gap / 2. - if one { LIFT_WIDTH / 2. } else { 0. }
            }
            false if self.isle && !self.flank.get() => siding_at(&self.c, self.st.d) / 2.,
            false => self.wall + self.form.and_then(|form| form.flight_gap).unwrap_or(0.44) + self.lifts()[0] * LIFT_WIDTH + self.stair_width() / 2.,
        }
    }
    fn stair_width(&self) -> f64 {
        let lift = self.lift_kind() != Lifts::None;
        let given = self.form.and_then(|form| form.flight_width);
        if self.moving_only() {
            return 2. * LIFT_WIDTH + 0.12;
        }
        if self.on_island() {
            let broad = self.form.and_then(|form| form.flight).map(|(width, _)| width);
            return broad.or(given).unwrap_or(if lift { 1.7 } else { 2.14 });
        }
        if let Some(width) = given {
            return width;
        }
        // Broad platforms fill the space behind the columns with a wide flight.
        let [inner, outer] = self.lifts();
        let room = self.form.and_then(|form| Some(form.width? - form.row.unwrap_or(2.35) - 1.06));
        let clear = match room.filter(|_| !self.single) {
            Some(room) => clamp(room, 1.64, if lift { 3.5 } else { 2.9 }),
            None => self.plain_stairs(),
        };
        if !self.open_stairs() {
            return clear;
        }
        let clear = match room {
            Some(room) if outer > 0. => clamp(room, 1.64, 4.4),
            _ => clear,
        };
        clear + 0.44 + self.lean() - (inner + outer) * LIFT_WIDTH
    }
    /// Side platforms without a form of their own. In photographs 24855, 18750,
    /// 20113 and 20119 the stairs take about half of the platform. Leave 2 m to
    /// its edge, more beside a post, and stay behind a row of columns.
    /// From the edge of a side platform to its wall.
    fn stair_depth(&self) -> f64 {
        (if self.flank.get() { self.far_wall - 2. * self.platform_axis } else { -self.wall }) - self.edge
    }
    fn plain_stairs(&self) -> f64 {
        if self.single || self.on_island() || self.outdoor {
            return 1.64;
        }
        let sillim = !WEB_LOOK && self.c.line.code == "Kn" && self.lift_kind() != Lifts::None;
        let deep = self.stair_depth() - if sillim { LIFT_WIDTH } else { 0. };
        let free = match self.finish.map_or(Posts::All, |p| p.posts) {
            Posts::None => 2.6,
            Posts::Foot => 3.1,
            _ => 3.41,
        };
        clamp(deep - free, 1.64, 2.9)
    }
    /// Stairs down to another line, on islands between the two tracks only.
    fn down_stairs(&self) -> Option<Pit> {
        if self.side > 0. && !self.single { transfer_opening(self.form.as_ref(), self.st.d, self.c.dir, self.gap / 2.) } else { None }
    }
    /// Openings in the floor, also those beside the wall of a side platform.
    fn pits(&self) -> Vec<Pit> {
        let place = self.form.as_ref().and_then(|form| form.pit).or_else(|| ui_pit(&self.c, &self.st));
        let at = |x: f64, sign: f64| pit_at(place, self.st.d, x, sign, self.c.dir).filter(|_| self.side < 0.);
        [self.down_stairs(), at(self.wall, 1.), at(self.far_wall, -1.)].into_iter().flatten().collect()
    }
    /// The same openings for `pierce`, up to the kerb of the shaft.
    fn pit_wells(&self) -> Vec<Well> {
        let well = |p: Pit| Well { d: (p.from + p.to) / 2., half: p.half + 0.1, run: (p.to - p.from) / 2., x: Some(p.x) };
        let mut wells: Vec<_> = self.pits().into_iter().map(well).collect();
        js::sort_by(&mut wells, |p, q| p.d - q.d);
        wells
    }
    /// Centre and width of the opening in the ceiling, with the escalators.
    fn stair_well(&self) -> [f64; 2] {
        let [inner, outer] = self.lifts();
        [self.stair_axis() + (outer - inner) * LIFT_WIDTH / 2., self.stair_width() + (inner + outer) * LIFT_WIDTH]
    }
    /// `turn` is -1 for the flight along the far wall, a mirror image.
    fn stairs(&self, d: f64, x: f64, turn: f64) {
        self.stairs_in(&self.batch, d, x, turn);
    }
    fn stairs_in(&self, b: &Batch, d: f64, x: f64, turn: f64) {
        let &Core { floor: f, y, .. } = self;
        // 돌려 보는 배치의 가까운 벽은 역의 먼 벽이다. 색은 역의 벽을 따른다.
        let second = !std::ptr::eq(b, &self.batch);
        let low = js::ceil((y - f) / 0.157);
        let count = self.hall.get().map_or(low, |hall| hall.flights[0].count);
        let head = if self.hall.get().is_some() { f + count * 0.157 } else { y };
        let width = self.stair_width();
        let open = self.open_stairs();
        let kind = self.form.and_then(|form| form.flight_kind).filter(|_| !open);
        // The board hangs under the ceiling at the foot of the stairs.
        let top = self.form.filter(|p| p.ceiling.is_some()).map_or(y, |p| js::min(y, f + p.height + 0.33));
        if let Some(kind) = kind {
            flight_sides(b, kind, d, x, f, count as usize, width, belt_side(&self.c.line.code, &self.st.stop.code));
        }
        let moving = matches!(kind, Some(FlightKind::Lift | FlightKind::Pair));
        let steps = if moving || self.moving_only() { 0. } else { count };
        let stone = stair_stone(&self.c.line.code, &self.st.stop.code);
        let [tread, nosing] = stone.unwrap_or([0xaaa49c, 0xc0b9aa]);
        for j in js::range(0., steps) {
            let h = (j + 1.) * 0.157;
            b.box_(Mat::BASE, d + j * 0.292, x, f + h / 2., width, h, 0.294, tread);
            b.box_(Mat::STEEL, d + j * 0.292 - 0.132, x, f + h, width, 0.014, 0.048, nosing);
            if stone.is_none() && j % 6. == 0. {
                b.box_(Mat::PAINT, d + j * 0.292 - 0.112, x, f + h + 0.007, width, 0.014, 0.036, 0xd9ad48);
            }
        }
        let [own, span] = self.stair_well();
        let axis = if turn > 0. { own } else { self.wall + self.far_wall - own };
        let lifts = self.lifts();
        // Lines 3 and 4 have walls around the stairs and the escalator together
        // (#23465, #20123, #31441).
        let beside = !open && kind.is_none() && !self.moving_only() && lifts != [0., 0.];
        let mut climbing = vec![];
        if open || beside {
            for (lifts, o) in lifts.into_iter().zip([-1., 1.]) {
                for k in js::range(0., lifts) {
                    let q = x + turn * o * (width / 2. + (k + 0.5) * LIFT_WIDTH);
                    escalator(b, d, q, f, count as usize, if beside && (WEB_LOOK || self.c.line.code != "Kn") { BRUSHED } else { GREEN_SIDE });
                    climbing.push(q);
                }
            }
        }
        if self.moving_only() {
            for o in [-1., 1.] {
                escalator(b, d, x + o * LIFT_WIDTH / 2., f, count as usize, GREEN_SIDE);
                climbing.push(x + o * LIFT_WIDTH / 2.);
            }
        }
        super::stations::escalator_gates::usual(b, d - 0.146, f, &climbing, LIFT_WIDTH / 2. - 0.09);
        if self.middle_rail() {
            for q in [-0.07, 0.07] {
                b.rod(Mat::STEEL, b.coord(d, x + q, f + 0.86), b.coord(d + count * 0.292, x + q, head + 0.86), 0.026, 0xc9cbca, 0.);
                for j in js::through(0., count, 6.) {
                    b.pole(Mat::STEEL, d + j * 0.292, x + q, f + j * 0.157 + 0.43, 0.018, 0.86, 0xc4c6c4);
                }
            }
        }
        for o in [-1., 1.] {
            let xx = x + o * (width / 2. + if open { -0.05 } else { 0.057 });
            let lanes = if beside { lifts[(o * turn > 0.) as usize] } else { 0. };
            let cheek = xx + o * lanes * LIFT_WIDTH;
            let inset = if open { 0. } else { o * 0.11 };
            if let Some(kind) = kind {
                // Only the edge of the ceiling above the flight is closed.
                if y - top > 0.02 {
                    let q = x + o * (width / 2. + 0.06);
                    b.box_(Mat::PAINT, d + count * 0.146, q, (top + y) / 2., 0.1, y - top, count * 0.305, 0xb9b5ac);
                }
                if moving {
                    continue;
                }
            } else if open {
                // Only the opening through the ceiling is walled.
                if y - top > 0.02 && (o * turn > 0. || self.on_island()) {
                    let q = axis + o * (span / 2. + 0.05);
                    b.box_(Mat::PAINT, d + count * 0.146, q, (top + y) / 2., 0.1, y - top, count * 0.305, 0xb9b5ac);
                }
                if self.moving_only() {
                    continue;
                }
                for j in js::upto(1., count, 6.) {
                    b.pole(Mat::STEEL, d + j * 0.292, xx, f + (j + 1.) * 0.157 + 0.41, 0.02, 0.82, 0xc4c6c4);
                }
            } else if let Some(finish) = self.finish.as_ref().filter(|_| !self.outdoor) {
                // The outside of the stair well carries the tiles of the platform wall.
                let detail = self.details[((x > self.platform_axis) != second) as usize];
                let tile = detail.tile.or(self.survey.tile).unwrap_or(self.palette[0]);
                let two = super::stations::k6_centre::standing(&self.c.line.code, &self.st.stop.code);
                let tile = two.map_or(tile, |t| t[0]);
                // Short lengths stay behind the tiles where the platform is curved.
                let part = count * 0.305 / 4.;
                for i in [0., 1., 2., 3.] {
                    b.box_(Mat::PAINT, d + count * 0.146 + (i - 1.5) * part, cheek, (f + y) / 2., 0.106, y - f, part, tile);
                }
                let face = cheek + o * 0.064;
                let l = count * 0.1525;
                let mid = d + count * 0.146;
                if self.form.is_some_and(|form| form.stripes) {
                    stripe_flank(b, face, mid - l, mid + l, f, y);
                } else {
                    b.sweep(self.wall_finish(), mid - l, mid + l, &[P(face, f), P(face, y)], tile, finish.wall.pitch(), 3.2);
                    if let Some([_, dado]) = two {
                        let low = [P(face + o * 0.003, f), P(face + o * 0.003, f + super::stations::k6_centre::DADO)];
                        b.sweep(self.wall_finish(), mid - l, mid + l, &low, dado, finish.wall.pitch(), 3.2);
                    }
                }
                b.sweep(Mat::BASE, mid - l, mid + l, &[P(face + o * 0.006, f), P(face + o * 0.006, f + 0.12)], 0x2a2829, 1., 3.2);
                if !WEB_LOOK && y - f > 2.5 {
                    super::stations::line56_halls::stair_map(b, (&self.c.line.code, &self.st.stop.code), [face, o], [mid, l], f);
                }
                if stone.is_some() {
                    // The same tiles go on beside the treads (#4685, #32474, #24619).
                    let q = cheek - o * 0.055;
                    b.sweep(self.wall_finish(), mid - l, mid + l, &[P(q, f), P(q, y)], tile, finish.wall.pitch(), 3.2);
                }
            } else {
                b.box_(Mat::PAINT, d + count * 0.146, xx, (f + y) / 2., 0.106, y - f, count * 0.305, 0x8c8e8d);
            }
            if lanes > 0. {
                for j in js::upto(0., count, 5.) {
                    b.pole(Mat::STEEL, d + j * 0.292, xx - inset, f + (j + 1.) * 0.157 + 0.4, 0.02, 0.8, 0xc4c6c4);
                }
            }
            b.rod(
                Mat::STEEL,
                b.coord(d, xx - inset, f + 0.82),
                b.coord(d + count * 0.292, xx - inset, head + 0.82),
                if stone.is_some() { 0.022 } else { 0.038 },
                if stone.is_some() { 0xc9cbca } else { 0xddd5c8 },
                0.,
            );
            if open {
                b.rod(Mat::STEEL, b.coord(d, xx, f + 0.5), b.coord(d + count * 0.292, xx, head + 0.5), 0.02, 0xc4c6c4, 0.);
            } else if stone.is_none() {
                let q = xx - o * 0.059;
                b.rod(Mat::STRIP, b.coord(d, q, f + 0.39), b.coord(d + count * 0.292, q, head + 0.39), 0.018, 0xffe7ad, 0.);
            }
        }
        if open {
            let (detail, pattern, kind) = self.wall_look(if second { -turn } else { turn });
            let wall = kind.map_or_else(|| self.wall_finish(), Wall::material);
            let tile = tile_pitch(kind, wall);
            let island = self.on_island();
            let sides = [-1., 1.];
            let lanes = |s: f64| self.moving_only() || lifts[(s * turn > 0.) as usize] > 0.;
            let moving: Vec<f64> = sides.into_iter().filter(|s| lanes(*s)).collect();
            stair_walls(
                b,
                &StairWalls {
                    d,
                    lo: axis - span / 2.,
                    hi: axis + span / 2.,
                    sides: if island { &sides } else { std::slice::from_ref(&turn) },
                    moving: &moving,
                    door: if island { 0. } else { -turn },
                    count: low,
                    f,
                    y,
                    wall,
                    tile,
                    color: pattern.and_then(|p| p.tile).or(detail.tile).or(self.survey.tile).unwrap_or(self.palette[0]),
                    origin: self.origin(tile),
                },
            );
        }
        if let Some(drum) = self.finish.and_then(|p| p.drum) {
            // City Hall: brick column on a round of dark stone, 1.3 m across.
            let (at, r) = (d - 3.4, 0.65);
            let head = self.form.filter(|form| form.ceiling.is_some()).map_or(y, |form| js::min(y, f + form.height + 0.06));
            b.pole(platform_finish::PAVING, at, x, f + 0.006, r + 0.32, 0.012, 0x4c4f52);
            b.pole(mat("post-brick"), at, x, (f + head) / 2., r, head - f, self.survey.post_color.unwrap_or(0x963d2b));
            b.pole(Mat::PAINT, at, x, f + 2.3, r + 0.012, 0.24, drum);
            let names = [self.side > 0., self.side < 0.].map(|near| self.labels.pole_at(near));
            super::stations::line2_rest::drum(b, &self.st.stop.code, [at, x, f], r, names);
        }
        if metro_stairs(&self.c.line.code, &self.st.stop.code) && !self.outdoor {
            let edge = self.form.filter(|p| p.ceiling.is_some()).map_or(y, |p| js::min(y, f + p.height));
            stair_curtain(b, d - 0.16, axis, span, edge - 0.42, edge);
        }
        let board = js::min(width, 2.14);
        let x = if lifts[1] > 0. { axis } else { x };
        // Under a wall that leans in, lower and further from it.
        let wall = if turn > 0. { self.wall } else { self.far_wall };
        let depth = (if turn > 0. { -self.wall } else { self.far_wall - 2. * self.platform_axis }) - self.edge;
        let place = self.form.as_ref().filter(|_| !WEB_LOOK && !self.on_island());
        let bent = place.and_then(|form| board_by_leaning_wall(form, [depth, y - f], top - 0.7 - f, js::abs(x - wall) - board / 2. - 0.145));
        let [drop, shift] = bent.unwrap_or([0., 0.]);
        let (x, h) = (x + turn * shift, top - 0.7 - drop);
        b.box_(Mat::RUBBER, d - 0.48, x, h, board + 0.29, 0.56, 0.14, 0x22252a);
        b.plate(self.labels.exit, d - 0.48, x, h, board + 0.19, 0.51, 0., 0.076 + b.print_gap(d), WHITE);
        // The lamp would be inside the leaning wall.
        if !WEB_LOOK && bent.is_none() && self.c.line.code.starts_with('K') && !self.outdoor {
            exit_lamp(b, d - 0.48, x - turn * (board / 2. + 0.44), top - 0.6, top);
        }
        let rods = if bent.is_some() { board } else { width };
        for o in [-1., 1.] {
            b.box_(Mat::STEEL, d - 0.48, x + o * rods * 0.35, (top + h) / 2., 0.04, top - h, 0.04, 0x8a8c8b);
        }
    }
    /// Photographs of Lines 5 and 6 show a duller, warmer tactile paving. So do
    /// those of Hanyang University, Wondang and Oksu.
    fn warm(&self) -> bool {
        matches!(self.c.line.code.get(..2), Some("K5" | "K6"))
            || matches!((&*self.c.line.code, &*self.st.stop.code), ("K2", "209") | ("K3", "316" | "335"))
    }
    fn yellow(&self) -> Color {
        if self.warm() {
            AGED_YELLOW
        } else if self.finish.is_some() {
            color(TACTILE_TINT)
        } else {
            color(0xffffff)
        }
    }
    fn bench(&self, d: f64, x: f64, s: f64) {
        let &Core {
            batch: ref b, floor: f, ..
        } = self;
        if super::props::korail_sites::seated(b, &self.st.stop.code, d, x, f) {
            return;
        }
        if self.on_island() {
            self.seats.borrow_mut().push([d, x]);
        }
        let detail = self.details[(x > self.platform_axis) as usize];
        if js::abs(d - self.st.d) > 30. && outer_seat(b, station_key(&self.c.line.code, &self.st.stop.code), d, x, s, f) {
            return;
        }
        if self.finish.is_some_and(|p| p.stools) && self.side < 0. {
            return steel_stools(b, d, x, f);
        }
        if super::stations::line2_rest::bench(b, (&*self.c.line.code, &*self.st.stop.code), d - self.st.d, [d, x, f], s) {
            return;
        }
        if let Some((finish, seats)) = self.finish.as_ref().filter(|_| self.side < 0. && !self.outdoor).and_then(|p| Some((p, p.seats?))) {
            let back = (if x > self.platform_axis { -1. } else { 1. }) * self.c.dir < 0.;
            let seats = finish.seats_back.filter(|_| back).unwrap_or(seats);
            return bucket_seats(b, d, x, s, f, seats, finish.ledge, finish.ledge_top);
        }
        if wall_seat(b, station_key(&self.c.line.code, &self.st.stop.code), d, x, s, f) {
            return;
        }
        if detail.bench.is_none() && super::stations::line1_rest::bench(b, &self.st.stop.code, [d, x, f]) {
            return;
        }
        if super::stations::line1_jongno_sites::bench(b, &self.st.stop.code, [d, x, f]) {
            return;
        }
        if super::stations::k8_south::bench(b, &self.st.stop.code, [d, x, f]) {
            return;
        }
        if super::stations::k5_walls::bench(b, (&*self.c.line.code, &*self.st.stop.code), d - self.st.d, [d, x, f], s) {
            return;
        }
        if super::stations::k5_east::bench(b, (&*self.c.line.code, &*self.st.stop.code), [d, x, f]) {
            return;
        }
        if super::stations::kx_sillim::bench(b, &self.st.stop.code, [d, x, f]) {
            return;
        }
        if super::stations::k9_survey::bench(b, &self.st.stop.code, [d, x, f]) {
            return;
        }
        if super::stations::k8_survey::bench(b, &self.st.stop.code, [d, x, f]) {
            return;
        }
        if lean_rail_at(&self.c.line.code, &self.st.stop.code) {
            return lean_rail(b, d, x, s, f);
        }
        if let Some(color) = slab_seat(&self.c.line.code, &self.st.stop.code) {
            return slab_bench(b, d, x, f, color);
        }
        if (self.outdoor && slab_route(&self.c.line.code) || self.c.line.code == "Kc") && detail.bench_seat_count.is_none() {
            return slab_bench(b, d, x, f, detail.bench.unwrap_or(if self.c.line.code == "Kh" { 0x9a5a35 } else { 0xa8703f }));
        }
        if let Some(slab) = self.finish.and_then(|p| p.slab) {
            return slab_bench(b, d, x, f, slab);
        }
        if self.c.line.code == "K8" && self.st.stop.code.parse::<u32>().is_ok_and(|n| n < 810) {
            return loop_bench(b, d, x, f);
        }
        if u_line_hall(&self.c.line.code, &self.st.stop.code) {
            return u_line_seats(b, d, x, s, f);
        }
        // Benches of the open stairs stand below their flights (ui_atrium.rs).
        if self.hall.get().is_some_and(|hall| hall.open.is_some() && d > hall.well[0] && d < hall.well[1]) {
            return;
        }
        if self.c.line.code == "Kl" {
            return ui_bench(b, d, x, f, detail.bench.unwrap_or(0xa5673f));
        }
        if paired_bench(&self.c.line.code, &self.st.stop.code) {
            // The seats stand on either side of the row of columns.
            return back_to_back(b, d, x - s * 0.22, f, detail.bench.unwrap_or(0x8a5a35));
        }
        let count = detail.bench_seat_count.unwrap_or(5.);
        let scale = count / 5.;
        if self.finish.is_some_and(|p| p.wood) && detail.bench_seat_count.is_none() {
            // Three varnished planks on a pair of steel frames. The back rail of
            // a wall bench is fixed to the tiles, an island bench has none.
            let wood = detail.bench.unwrap_or(0x7d4526);
            for o in [-1., 0., 1.] {
                b.box_(Mat::PAINT, d, x + o * 0.152, f + 0.432, 0.143, 0.06, 1.86, wood);
            }
            let wall = if self.mixed { x > gap_at(&self.c, self.st.d) } else { self.side < 0. || self.single };
            if wall && !self.outdoor && !super::stations::k6_east::backless(&self.c.line.code, &self.st.stop.code) && !super::stations::k5_walls::backless(&self.c.line.code, &self.st.stop.code) {
                b.box_(Mat::PAINT, d, x + s * 0.44, f + 0.8, 0.04, 0.15, 1.86, wood);
            }
            for o in [-0.62, 0.62] {
                for q in [-0.17, 0.17] {
                    b.box_(Mat::STEEL, d + o, x + q, f + 0.2, 0.05, 0.4, 0.05, 0x74797b);
                }
                b.box_(Mat::STEEL, d + o, x, f + 0.05, 0.4, 0.05, 0.05, 0x74797b);
            }
            b.face(Mat::SHADOW, d, x, f + 0.03, 1.3, 3.1, 0., 0xffffff, -HALF);
            return;
        }
        for j in js::upto(0., count, 1.) {
            let dz = d + (j - (count - 1.) / 2.) * 0.485;
            b.box_(
                Mat::PAINT,
                dz,
                x,
                f + 0.432,
                0.446,
                0.095,
                0.45,
                detail.bench.unwrap_or(if self.historic { 0x975138 } else { 0x737f88 }),
            );
            if detail.forest == Some(true) {
                continue;
            }
            b.box_r(
                Mat::PAINT,
                dz,
                x + s * 0.232,
                f + 0.645,
                0.077,
                0.478,
                0.45,
                detail.bench.unwrap_or(if self.luxury { 0x997d60 } else { self.palette[2] }),
                0.,
                0.,
                -s * 0.11,
            );
            b.box_(Mat::STEEL, dz, x + s * 0.23, f + 0.812, 0.085, 0.028, 0.432, 0x979690);
        }
        for o in [-1., 1.] {
            b.box_(Mat::STEEL, d + o * 0.86 * scale, x, f + 0.236, 0.081, 0.43, 0.088, 0x565d60);
            if detail.forest != Some(true) {
                b.box_(Mat::STEEL, d + o * 1.22 * scale, x, f + 0.62, 0.43, 0.06, 0.042, 0x6d7477);
            }
        }
        b.box_(Mat::STEEL, d, x, f + 0.362, 0.128, 0.07, 2.35 * scale, 0x525b5f);
        b.face(Mat::SHADOW, d, x, f + 0.03, 1.58, 4.4 * scale, 0., 0xffffff, -HALF);
    }
    fn vending(&self, d: f64, x: f64, s: f64, body: u32) {
        let &Core {
            batch: ref b, floor: f, ..
        } = self;
        if super::stations::line2_rest::machine(b, (&*self.c.line.code, &*self.st.stop.code), d - self.st.d, [d, x, f], s) {
            return;
        }
        b.box_(Mat::PAINT, d, x, f + 0.939, 0.73, 1.86, 1.15, body);
        b.box_(Mat::RUBBER, d, x, f + 0.091, 0.736, 0.16, 1.17, 0x292f34);
        // The green ones have the green card (36442, 38603, 25204).
        let green = (body >> 8 & 255) > (body >> 16 & 255) + 0x20;
        let seed = if green { 0 } else { js::abs(d / 7.) as usize };
        super::stations::drinks_case::drinks(b, d, x - s * 0.365, -s, f, 1.15, seed);
        if green {
            super::stations::drinks_case::sides(b, d, x, f, 1.15);
        }
    }
    fn canopy(&self) {
        if self.nine || self.fit.is_some() || self.fitted.is_some() || self.gayang {
            return;
        }
        let &Core {
            batch: ref b,
            side: s,
            ref st,
            a,
            z,
            gap,
            wall,
            far_wall,
            y,
            edge: e,
            ..
        } = self;
        let survey = self.survey;
        let common = platform_details(&self.c.line.code, &st.stop.code, 0.);
        let ceiling = common.ceiling.or(survey.ceiling).unwrap_or(self.palette[3]);
        let widths = far_wall - wall;
        let open = self.elevated && !self.shibuya;
        let ginza = st.stop.code == "G09";
        let kyobashi = st.stop.code == "G10";
        let tochomae = st.stop.code == "E28";
        if self.outdoor {
            // A through-track fence has its own railing and no rear wall.
            let mut aprons = self.aprons.borrow().clone();
            if self.gyeongin {
                aprons.iter_mut().for_each(|p| p.fence = 0.);
            }
            open_station(b, st, &aprons, &self.labels, self.floor, gap, &|d, x, s| self.bench(d, x, s));
            super::props::placing::platform::open_metro::furnish(b, st, &aprons, self.floor);
            if let Some(hall) = station_hall(&self.c, st) {
                self.hall.get_or_init(|| hall);
            }
            for p in &aprons {
                chains(b, st, p, self.floor);
            }
            return;
        }
        if !self.shibuya {
            let roof_min = if open && st.siding.is_none() {
                js::max(wall, -4.6)
            } else {
                wall - 0.24
            };
            let roof_max = if open && st.siding.is_none() {
                js::min(far_wall, gap + 4.6)
            } else if self.third {
                // Up to the roof of the loop.
                far_wall - 0.24
            } else {
                far_wall + 0.24
            };
            // The stairs to the ticket hall go through the ceiling.
            let wells: Vec<_> = self.hall.get().map_or_else(Vec::new, |hall| hall.overhead().collect());
            let holes = &*self.hall.get().map_or_else(Vec::new, |hall| hall.holes());
            // Stretches along the platform clear of the opening.
            let lengths = |l: f64, r: f64| {
                if holes.iter().any(|h| l < h[1] && r > h[0]) { between_wells(a, z, &wells) } else { vec![[a, z]] }
            };
            // What is left of a width between the flights.
            let around = |l: f64, r: f64| {
                let (mut out, mut from) = (vec![], l);
                for &[u, v] in holes.iter().filter(|h| h[1] > l && h[0] < r) {
                    if u > from {
                        out.push([from, u]);
                    }
                    from = v;
                }
                if r > from {
                    out.push([from, r]);
                }
                out
            };
            let across = |d: f64, l: f64, r: f64| if wells.iter().any(|w| d > w[0] && d < w[1]) { around(l, r) } else { vec![[l, r]] };
            let sheet = |draw: &dyn Fn(f64, f64, f64, f64)| {
                between_wells(a, z, &wells).into_iter().for_each(|[from, to]| draw(from, to, roof_min, roof_max));
                for &[from, to] in &wells {
                    around(roof_min, roof_max).into_iter().for_each(|[l, r]| draw(from, to, l, r));
                }
            };
            sheet(&|u, v, l, r| {
                let top = y + 0.24;
                b.sweep(Mat::CEMENT, u, v, &[P3(l, top, 0.48), P3((l + r) / 2., top, 1.), P3(r, top, 0.48)], ceiling, 2.3, 3.2);
            });
            if let Some(form) = &self.form {
                let [axis, width] = self.stair_well();
                let shift = stair_shift(&self.c.line.code, &st.stop.code);
                let stairs = [st.d - 9.5 - shift, axis, width];
                let first = self.hall.get().map(|hall| [st.d - 9.8 - shift, hall.well[1]]);
                // 마주 보는 두 계단이 있으면 그 가운데에서 천장을 둘로 나누어 구멍을 하나씩 낸다.
                let parts = match (self.hall.get().and_then(|hall| hall.middle()), first) {
                    (Some(middle), Some([u, v])) => vec![([a, middle], first), ([middle, z], Some([2. * middle - v, 2. * middle - u]))],
                    _ => vec![([a, z], first)],
                };
                let aprons = &self.aprons.borrow();
                let lights = survey.lights;
                let glow = self.finish.map_or(1., |p| p.ceiling);
                let columns = if s > 0. { js::max(0.4, gap / 2. - self.edge - 2.5) } else { 0. };
                let dir = self.c.dir;
                let walls = [0, 1].map(|i| {
                    let pattern = self.finish.and_then(|_| wall_pattern(&self.c.line.code, &st.stop.code, if i == 0 { dir } else { -dir }));
                    pattern.and_then(|p| p.tile).or(self.details[i].tile).or(survey.tile).unwrap_or(self.palette[0])
                });
                let doors = if form.door_lamps { self.door_centres() } else { vec![] };
                let split = parts.len() > 1;
                let whole = split.then_some([a, z]);
                for ([a, z], well) in parts {
                    let openings = well.map(|well| Openings { well, spans: holes.to_vec() });
                    let doors: Vec<f64> = doors.iter().copied().filter(|d| !split || (a..z).contains(d)).collect();
                    form_ceiling(b, form, &Room { a, z, f: self.floor, y, d: st.d, wall, far_wall, gap, aprons, side: s, single: self.single, mixed: self.mixed, dir, doors: &doors, row: self.finish.is_some_and(|p| p.row == Some(Row::Single)), ceiling, walls, glow, lights, columns, stairs, openings, whole });
                }
            }
            let mesh = survey.mesh == Some(true);
            let pitch = if mesh { 0.42 } else { 0.21 };
            if (mesh || survey.louver == Some(true)) && self.form.is_none_or(|form| form.ceiling.is_none()) {
                for x in js::upto(roof_min, roof_max, pitch) {
                    let panel = self.details[(x > self.platform_axis) as usize].ceiling.unwrap_or(ceiling);
                    let right = js::min(roof_max, x + if mesh { 0.036 } else { 0.065 });
                    let slat = [P3(x, y + 0.19, 0.45), P(x, y + 0.043), P(right, y + 0.043), P3(right, y + 0.19, 0.45)];
                    for [u, v] in lengths(x, right) {
                        b.sweep(Mat::BASE, u, v, &slat, panel, 1., 4.2);
                    }
                }
                if mesh {
                    for d in js::upto(a, z, pitch) {
                        for [l, r] in across(d, roof_min, roof_max) {
                            b.box_(Mat::BASE, d, (l + r) / 2., y + 0.11, r - l, 0.14, 0.036, ceiling);
                        }
                    }
                }
            } else if bare_slab(&self.c.line.code, &st.stop.code) {
                sheet(&|u, v, l, r| b.sweep(Mat::BASE, u, v, &[P(l, y + 0.043), P(r, y + 0.043)], ceiling, 1., 4.2));
                slab_services(b, &st.stop.code, &self.aprons.borrow(), y, &lengths);
            } else if let Some(finish) = &self.finish {
                let pitch = platform_finish::CEILING_PITCH;
                let glow = platform_finish::ceiling_glow(finish.ceiling);
                sheet(&|u, v, l, r| {
                    let origin = Sweep { uv_origin: self.origin(pitch), ..Default::default() };
                    b.sweep_with(platform_finish::CEILING, u, v, &[P3(l, y + 0.043, glow), P3(r, y + 0.043, glow)], ceiling, pitch, 4.2, origin);
                });
            } else {
                let div = if ginza {
                    1.44
                } else if kyobashi {
                    1.16
                } else if self.luxury {
                    0.207
                } else if self.metal {
                    0.38
                } else {
                    0.56
                };
                for x in js::upto(roof_min, roof_max, div) {
                    let panel = self.details[(x > self.platform_axis) as usize].ceiling.unwrap_or(ceiling);
                    b.sweep(
                        Mat::BASE,
                        a,
                        z,
                        &[
                            P3(x, y + 0.1, 0.6),
                            P(x, y + 0.043),
                            P(x + div * (if ginza || kyobashi { 0.992 } else { 0.88 }), y + 0.043),
                            P3(x + div, y + 0.107, 0.5),
                        ],
                        if ginza {
                            0x202026
                        } else if self.luxury {
                            0xa69f8e
                        } else {
                            panel
                        },
                        1.,
                        4.2,
                    );
                }
            }
            let fallback = common.beam.or(survey.beam).unwrap_or(if ginza {
                0x343336
            } else if self.metal {
                0x77838a
            } else {
                0x858478
            });
            let near = self.details[0].beam.unwrap_or(fallback);
            let far = self.details[1].beam.unwrap_or(fallback);
            let seen = [common.beam, survey.beam, self.details[0].beam, self.details[1].beam];
            let beams = self.finish.is_none() || mesh || survey.louver == Some(true) || seen.iter().any(Option::is_some);
            for d in js::upto(a, z, 2.8) {
                let beam = |left, right, color| {
                    for [l, r] in across(d, left, right) {
                        b.box_(Mat::STEEL, d, (l + r) / 2., y - 0.037, r - l, 0.137, 0.082, color);
                    }
                };
                if !beams {
                    // Seoul's suspended ceilings hide them, except where seen.
                } else if near == far {
                    beam(roof_min, roof_max, near);
                } else {
                    beam(roof_min, self.platform_axis, near);
                    beam(self.platform_axis, roof_max, far);
                }
                if ginza || kyobashi {
                    for x in [e + 0.96, gap - e - 0.96] {
                        b.box_(
                            Mat::PAINT,
                            d,
                            x,
                            y - 0.205,
                            2.12,
                            0.203,
                            2.789,
                            if ginza { 0xe5d8ba } else { 0xf2e4d3 },
                        );
                        b.pole(Mat::RUBBER, d, x, y - 0.308, 0.182, 0.024, 0x3d3d3e);
                        b.pole(Mat::LAMP, d, x, y - 0.328, 0.132, 0.029, 0xffefd2);
                        if kyobashi {
                            b.box_(Mat::RUBBER, d + 0.92, x, y - 0.311, 1.32, 0.05, 0.297, 0x262521);
                            for j in js::upto(0., 6., 1.) {
                                b.box_(Mat::STEEL, d + 0.81 + 0.044 * j, x, y - 0.339, 1.32, 0.03, 0.013, 0x938c7f);
                            }
                        }
                    }
                }
                if open {
                    b.box_(Mat::STEEL, d, (roof_min + roof_max) / 2., y - 0.116, widths, 0.19, 0.18, 0x665e54);
                }
            }
        } else {
            let mut arch: Vec<ProfilePoint> = vec![];
            for i in js::through(0., 32., 1.) {
                let t = i / 32.;
                let x = wall + t * widths;
                let h = 4.67 + js::pow(js::sin(PI * t), 0.54) * 3.04 + 0.79 * js::abs(js::sin(t * 2. * PI));
                arch.push(P(x, h));
            }
            b.sweep(Mat::PORCELAIN, a, z, &arch, 0xfdffff, 3.6, 3.);
            for d in js::upto(a, z, 2.8) {
                for i in 1..arch.len() {
                    let [x0, y0, _] = arch[i - 1];
                    let [x1, y1, _] = arch[i];
                    b.rod(
                        Mat::PAINT,
                        b.coord(d, x0, y0 - 0.14),
                        b.coord(d, x1, y1 - 0.14),
                        0.11,
                        0xf4f6f6,
                        0.31,
                    );
                }
            }
        }
        let light_y = if self.shibuya {
            5.46
        } else {
            y - (if ginza || kyobashi { 0.356 } else { 0.26 })
        };
        let formed = self.form.is_some_and(|form| form.ceiling.is_some());
        let mut xs = if formed {
            vec![]
        } else if self.stacked {
            vec![s * (e + 0.72), s * (e + 2.87)]
        } else {
            vec![s * (e + 0.72), s * (e + 2.87), gap - s * (e + 0.72), gap - s * (e + 2.87)]
        };
        if s > 0. && !formed {
            xs.push(gap / 2.);
        }
        if ginza || kyobashi {
            xs = if kyobashi {
                vec![e + 0.115, gap - e - 0.115, gap / 2.]
            } else {
                vec![e + 0.115, gap - e - 0.115]
            };
        }
        if (survey.lights.is_some() || self.details.iter().any(|p| p.lights.is_some())) && !self.aprons.borrow().is_empty() && !formed {
            xs.clear();
            for apron in self.aprons.borrow().iter() {
                let width = apron.right - apron.left;
                if width > 3.2 {
                    xs.extend([apron.left + 0.92, apron.right - 0.92]);
                }
                if width <= 3.2 || width > 7.2 {
                    xs.push((apron.left + apron.right) / 2.);
                }
            }
        }
        let first_lamp = st.d - js::floor((st.half - 1.4) / 2.8) * 2.8;
        let hall = self.hall.get().map(|hall| &**hall);
        let well_at = |d: f64, x: f64| {
            hall.is_some_and(|hall| {
                let over = |[l, r]: [f64; 2]| x > l - 0.09 && x < r + 0.09;
                hall.overhead().any(|[u, v]| d > u - 1.3 && d < v + 1.3) && hall.holes().into_iter().any(over)
            })
        };
        for x in xs {
            let detail = self.details[(x > self.platform_axis) as usize];
            // The four open Ui stations carry tubes and panels (photographs 7184, 7188).
            // The strip over the doors can run through while the other rows do not.
            let doors = js::min(js::abs(x - s * e), js::abs(x - gap + s * e)) < 1.2;
            let strip = (survey.edge_strip == Some(true) && doors).then_some(Lights::Line);
            let lighting = strip.or(detail.lights).or(survey.lights).filter(|_| hall.is_none_or(|hall| hall.open.is_none()));
            if !WEB_LOOK && self.c.line.code == "Kn" {
                // Single long panels, flush with the ceiling (2278, 6972, 23988, 6957, 6946).
                for d in js::upto(first_lamp, z - 1.16, 2.8).filter(|&d| !well_at(d, x)) {
                    let (w, l) = if lighting == Some(Lights::Line) { (0.3, 1.2) } else { (1.2, 0.3) };
                    b.box_(Mat::LAMP, d, x, y + 0.03, w, 0.034, l, 0xe8f0ff);
                }
                continue;
            }
            let track = if x > self.platform_axis { gap } else { 0. };
            if detail.forest == Some(true) && js::abs(x - track) < e + 1.2 {
                for d in js::upto(first_lamp, z - 1.16, 2.8) {
                    b.pole(Mat::STEEL, d, x, light_y + 0.088, 0.119, 0.145, 0xb6b3ab);
                    b.pole(Mat::LAMP, d, x, light_y, 0.098, 0.033, 0xfffdf6);
                    if d + 1.4 < z - 0.16 {
                        b.pole(Mat::STEEL, d + 1.4, x, light_y + 0.047, 0.102, 0.081, 0x888680);
                    }
                }
                continue;
            }
            if let Some(lights) = lighting.filter(|l| *l != Lights::Line) {
                for d in js::upto(first_lamp, z - 1.16, 2.8).filter(|&d| !well_at(d, x)) {
                    if lights == Lights::Disc {
                        b.pole(Mat::STEEL, d, x, light_y + 0.084, 0.243, 0.15, 0x767c80);
                        b.pole(Mat::LAMP, d, x, light_y, 0.214, 0.034, 0xe8f0ff);
                    } else {
                        let (w, l) = match lights {
                            Lights::Panel => (0.59, 0.59),
                            Lights::Along => (0.3, 1.2),
                            _ => (1.18, 0.15),
                        };
                        b.box_(Mat::STEEL, d, x, light_y + 0.084, w + 0.074, 0.15, l + 0.074, 0x767c80);
                        b.box_(Mat::LAMP, d, x, light_y, w, 0.034, l, 0xe8f0ff);
                    }
                }
                continue;
            }
            if self.c.line.code == "Kl" {
                // Only the row beside the doors runs through (ui.rs).
                let doors = js::min(js::abs(x), js::abs(x - gap)) < e + 1.4;
                let above = hall.map(|hall| hall.well).filter(|well| well_at(well[0], x));
                let climbs = s < 0. && [self.wall, self.far_wall].iter().any(|w| js::abs(x - w) < 2.1) && ui_pit(&self.c, st).is_none();
                let stairs = above.or(climbs.then_some([st.d - 10., st.d - 3.2]));
                ui_lamps(b, [a, z], first_lamp, x, light_y, doors, st.stop.code == "S120", stairs);
                continue;
            }
            let channel = [
                P(x - 0.145, light_y - 0.035),
                P(x - 0.145, light_y + 0.091),
                P(x + 0.145, light_y + 0.091),
                P(x + 0.145, light_y - 0.035),
            ];
            let lengths = match hall {
                Some(hall) if well_at(hall.well[0], x) => between_wells(a, z, &hall.overhead().collect::<Vec<_>>()),
                _ => vec![[a, z]],
            };
            for [u, v] in lengths {
                b.sweep(Mat::STEEL, u, v, &channel, 0x7b8081, 1., 3.2);
            }
            for d in js::upto(first_lamp, z - 1.16, 2.8).filter(|&d| !well_at(d, x)) {
                b.box_(
                    Mat::LAMP,
                    d,
                    x,
                    light_y,
                    0.182,
                    0.072,
                    if lighting == Some(Lights::Line) || ginza || tochomae {
                        2.792
                    } else if self.luxury {
                        2.738
                    } else {
                        2.46
                    },
                    if ginza || kyobashi {
                        0xffebcf
                    } else if self.luxury {
                        0xffedc8
                    } else {
                        0xdbeaff
                    },
                );
                if lighting != Some(Lights::Line) {
                    b.box_(Mat::BASE, d + 1.25, x, light_y - 0.013, 0.207, 0.085, 0.017, 0x52565a);
                }
            }
        }
        // Two islands on either side of a middle road: the far track is that of
        // the other direction, beyond the second island.
        let full = 2. * self.platform_axis;
        let paired = matches!(st.siding.as_deref(), Some("outer" | "middle")) && s > 0.;
        // Beside a third road the other direction stops at the platform by the wall.
        let across = (self.mixed && !self.isle).then(|| gap_at(&self.c, st.d));
        let aside = |edge: f64| {
            let near = js::min(js::abs(edge), js::abs(edge - gap));
            let near = across.map_or(near, |track| js::min(near, js::abs(edge - track)));
            (if paired { js::min(near, js::abs(edge - full)) } else { near }) > e + 0.4
        };
        // Air outlets in the flat ceilings that have no form of their own, between
        // the lamps by the doors and the next row.
        if let Some(vents) = self.form.filter(|_| !formed && self.finish.is_some()).and_then(|form| form.vents) {
            for &Apron { left, right, .. } in self.aprons.borrow().iter() {
                for x in [left + 1.9, right - 1.9] {
                    let edge = if x < (left + right) / 2. { left } else { right };
                    if right - left < 3. || aside(edge) {
                        continue;
                    }
                    for d in js::upto(first_lamp + 1.4, z - 1., 8.4).filter(|&d| !well_at(d, x)) {
                        air_outlet(&self.batch, vents, d, x, y + 0.043);
                    }
                }
            }
        }
        let metro = matches!(self.c.line.code.as_bytes(), [b'K', b'1'..=b'8', ..] | [b'K', b'd', ..]);
        if metro && self.finish.is_some() && !st.absent && !plain_halls() {
            for &Apron { left, right, .. } in self.aprons.borrow().iter() {
                for (edge, inward) in [(left, 1.), (right, -1.)] {
                    if right - left < 4.6 || aside(edge) {
                        continue;
                    }
                    let x = edge + inward * 2.05;
                    platform_fittings(b, [a, z], x, self.floor, (!formed).then_some(y + 0.043), eye_of(&self.c.line.code, &st.stop.code).filter(|_| !WEB_LOOK), &|d| !well_at(d, x));
                }
            }
        }
        if !ginza && !kyobashi {
            let xs = if self.stacked {
                vec![-s * 1.2]
            } else {
                let mut xs = vec![-s * 1.2, gap + s * 1.2];
                xs.extend((paired && self.labels.both()).then_some(full + s * 1.2));
                xs.extend(across.map(|track| track - 1.2));
                xs
            };
            let mut runs: Vec<_> = xs.into_iter().map(|x| (x, [a, z])).collect();
            // Those over the third road of Sindorim go on past the model of its platform.
            if let Some([from, to]) = third_ends(&self.c, st) {
                let x = siding_at(&self.c, st.d) + 1.2;
                let end = outer_end(&self.c, st).unwrap_or(if self.c.dir > 0. { z } else { a });
                let room = if self.c.dir > 0. { [a, end] } else { [end, z] };
                runs.extend([[room[0], from], [to, room[1]]].into_iter().filter(|[a, z]| z - a > 0.1).map(|span| (x, span)));
            }
            for (x, [a, z]) in runs {
                for i in js::upto(0., 4., 1.) {
                    let xx = x + i * 0.13;
                    b.sweep(
                        Mat::STEEL,
                        a,
                        z,
                        &[
                            P(xx - 0.04, y - 0.24),
                            P(xx, y - 0.292),
                            P(xx + 0.046, y - 0.244),
                            P(xx + 0.04, y - 0.167),
                            P(xx - 0.04, y - 0.167),
                        ],
                        if i == 0. { 0x91665c } else { 0x77706a },
                        1.,
                        3.3,
                    );
                }
                for d in js::upto(a + 2., z, 4.2) {
                    b.box_(Mat::STEEL, d, x + 0.15, y - 0.318, 0.69, 0.065, 0.08, 0x414447);
                    // Unbroken over the doors at Hongik University and Sogang University.
                    let long = if self.c.line.code == "Kc" && matches!(&*st.stop.code, "K313" | "K314") { 4.2 } else { 2.2 };
                    b.box_(Mat::STRIP, d, x - 0.28, y - 0.182, 0.089, 0.08, long, 0xd9e9fb);
                }
            }
        }
        // Suspended station boards and real connection colours.
        // Signs and their paired indicators hang between the 6.2 m pillar
        // centres. A cumulative phase error previously intersected end pillars.
        let first = st.d + 1.97 - js::floor((st.half + 0.6) / 12.4) * 12.4;
        for (j, bay) in js::upto(first, z - 3.1, 12.4).enumerate() {
            let j = j as f64;
            // Move the sign above the stair opening to the clear bay between
            // the two preceding columns. Only its approach face points to the exit.
            let guide = if bay >= st.d - 11.8 && bay < st.d + 1. {
                self.labels.gangnam_guide
            } else {
                None
            };
            let d = if guide.is_some() { st.d - 15.5 } else { bay };
            // Clear the 0.31 m deep screen-door heads, including the frame.
            let x = s * (e + (if self.korea { 1.67 } else { 1.49 }));
            let h = js::min(3.96, self.floor + 2.57);
            let korea = self.korea;
            let shift = stair_shift(&self.c.line.code, &st.stop.code);
            if korea && d >= st.d - 11.8 - shift && d < st.d + 1. - shift {
                continue;
            }
            // 둘째 계단 둘레도 비운다. 두 꼭대기 사이에는 전광판까지 걸 자리가 없어 그 발치 앞에 건다.
            let second = self.second_flight();
            if second.is_some_and(|[_, foot]| d > foot - 10.5 && d <= foot + 2.3) {
                continue;
            }
            let led = second.filter(|&[head, foot]| d < foot && d + 5. > head).map_or(d + 2.15, |[_, foot]| foot + 2.9);
            if self.gangnam && js::abs((d - st.d) * self.c.dir + 46.5) < 25. {
                continue;
            }
            let exit = !korea && j % 3. == 2.;
            // The far side has the boards of the other direction.
            let far = (self.labels.both() && !self.stacked).then(|| match across {
                Some(track) => (track + js::abs(x), 1., false),
                None => (if paired { full } else { gap } - x, -s, false),
            });
            // One board for both ways over the middle of the island at Cheonggu.
            let clear = 2. * (gap / 2. - e - 2.5) - 1.5;
            let wide = s > 0. && !exit && !paired && guide.is_none() && self.on_island() && !well_at(d, gap / 2.) && super::stations::k5_walls::both_ways(b, st, [d, gap / 2., h], y, clear);
            for (x, s, near) in [(x, s, true)].into_iter().chain(far) {
                let key = if exit { self.labels.exit } else { self.labels.boarding(near) };
                let width = if exit { 2.08 } else { 2.54 };
                if self.c.line.code == "Kl" {
                    // Slim enough to hang clear of the lamps (964, 965).
                    let other = if self.labels.both() { self.labels.boarding(!near) } else { self.labels.far_platform.unwrap_or(key) };
                    let [front, back] = if s * self.c.layout_sign(d) > 0. { [key, other] } else { [other, key] };
                    b.box_(Mat::RUBBER, d, x, h + 0.08, 2.3, 0.34, 0.07, 0x232427);
                    b.plate(front, d, x, h + 0.08, 2.28, 0.32, 0., 0.037, WHITE);
                    b.plate(back, d, x, h + 0.08, 2.28, 0.32, PI, 0.037, WHITE);
                    for off in [-0.95, 0.95] {
                        b.box_(Mat::STEEL, d, x + off, (y + h + 0.2) / 2., 0.022, y - h - 0.2, 0.022, 0x2f3236);
                    }
                } else if wide || guide.is_none() && super::stations::k5_survey::boarding(b, st, [d, x, h], y, s, if near { self.c.dir } else { -self.c.dir }, j) {
                    // Drawn there.
                } else if guide.is_none() && !exit && super::stations::kcw_seoul::boarding(b, &st.stop.code, near == (self.c.dir > 0.), [d, x, h], y, s) {
                    // Drawn there.
                } else if !WEB_LOOK && guide.is_none() && !exit && super::stations::kx_sillim::boarding(b, st, near, [d, x, h], y) {
                    // Drawn there.
                } else if !WEB_LOOK && guide.is_none() && way_board(b, st, [d, x, h], y, s) {
                    // Drawn there.
                } else {
                    b.box_(Mat::RUBBER, d, x, h, width, 0.578, 0.14, 0x343a3f);
                    // The train is on the left of the near face where the platform is on the right.
                    let pair = self.labels.hubs_at(near && s == self.side).filter(|_| !exit);
                    let [front, back] = match pair {
                        Some([left, right]) if s * self.c.layout_sign(d) > 0. => [left, right],
                        Some([left, right]) => [right, left],
                        None => [key; 2],
                    };
                    let out = 0.076 + b.print_gap(d);
                    b.plate(guide.unwrap_or(front), d, x, h, width - 0.097, 0.494, 0., out, WHITE);
                    b.plate(back, d, x, h, width - 0.097, 0.494, PI, out, WHITE);
                    for off in [-0.76, 0.76] {
                        b.box_(Mat::STEEL, d, x + off, (y + h) / 2., 0.035, y - h, 0.035, 0x7f888b);
                    }
                }
                if guide.is_none() && j % 3. == 0. {
                    hang_board(b, st, self.labels.led_at(near), led, x, self.floor, y, 0.);
                }
            }
            if self.historic {
                b.pole(Mat::LAMP, d + 1.8, x + s * 0.69, 3.91, 0.169, 0.52, 0xff5621);
                for t in [-1., 1.] {
                    b.pole(Mat::BASE, d + 1.8, x + s * 0.69, 3.91 + t * 0.28, 0.14, 0.067, 0x302623);
                }
            }
            if self.luxury && !ginza {
                for k in js::upto(0., 20., 1.) {
                    let theta = k * PI / 10.;
                    let end = theta + PI / 10.;
                    let radius = 0.81;
                    let dd = d + 4.4;
                    let xx = s * (e + 1.79);
                    b.rod(
                        Mat::STRIP,
                        b.coord(dd + radius * js::cos(theta), xx + radius * js::sin(theta), light_y - 0.3),
                        b.coord(dd + radius * js::cos(end), xx + radius * js::sin(end), light_y - 0.3),
                        0.044,
                        0xffe5bb,
                        0.,
                    );
                }
            }
        }
    }
    /// The room of the station as [from, to, wall, far wall]. At Sindorim it is
    /// narrower where the two outer roads have left it.
    fn halls(&self) -> Vec<[f64; 4]> {
        let &Core { a, z, wall, far_wall, gap, .. } = self;
        let Some(end) = outer_end(&self.c, &self.st) else { return vec![[a, z, wall, far_wall]] };
        let (wide, narrow) = ([wall, far_wall], [-PARTY_WALL, gap + 2.48]);
        let ([l, r], [m, n]) = if self.c.dir > 0. { (wide, narrow) } else { (narrow, wide) };
        vec![[a, end, l, r], [end, z, m, n]]
    }
    /// The wall across the outer roads, with a mouth for each. An estimate: no
    /// photograph shows it.
    fn outer_mouths(&self) {
        let Some(end) = outer_end(&self.c, &self.st) else { return };
        let (b, top, low) = (&self.batch, self.y + 0.2, 4.95);
        for (outer, inner, s) in [(self.wall, -PARTY_WALL, 1.), (self.far_wall, self.gap + 2.48, -1.)] {
            let d = end + self.c.dir * 0.15;
            b.box_(Mat::CEMENT, d, (outer + inner) / 2., (top + low) / 2., js::abs(outer - inner), top - low, 0.3, 0x8f8c84);
            for x in [outer + s * 0.175, inner - s * 0.125] {
                let width = if x == outer + s * 0.175 { 0.35 } else { 0.25 };
                b.box_(Mat::CEMENT, d, x, (low - 0.42) / 2., width, low + 0.42, 0.3, 0x8f8c84);
            }
        }
    }
    /// A lift at the wall of each side platform below the ground, where the
    /// things that stand there leave room (21113, 18678, 7249, 6753), and one in
    /// the middle of an island (26232 of Dongjak). Its place is a guess.
    fn wall_lifts(&self) {
        let (b, st, f) = (&self.batch, &self.st, self.floor);
        let line = &*self.c.line.code;
        let form = self.form;
        if WEB_LOOK || self.outdoor || self.isle || form.is_some_and(|p| p.tilt) || platform_lift(line, &st.stop.code).is_some() {
            return;
        }
        let high = form.filter(|p| p.ceiling == Some(Ceiling::Flat)).map_or(self.y - f, |p| p.height);
        if self.side > 0. {
            // People pass on both sides, so narrow islands have none.
            let half = ISLAND_LIFT[0] / 2.;
            if self.flank.get() || self.stacked || self.single || !(2.6..6.).contains(&high) {
                return;
            }
            // 가운데나 바깥에 선로가 더 있으면 섬은 그 선로까지다.
            let isle = matches!(st.siding.as_deref(), Some("outer" | "middle" | "beside" | "inner"));
            let room = |d: f64| {
                let x = if isle { siding_at(&self.c, d) } else { gap_at(&self.c, d) } / 2.;
                let wide = x - self.edge > half + 2.;
                let free = |o: f64| b.clear(d + o, x, 1., 0.4, [-half - 0.25, half + 0.25], [f + 0.2, f + js::min(high - 0.4, 2.9)]);
                (wide && [0., -0.8, 0.8, -1.6, 1.4, -2.3].into_iter().all(free)).then_some((d, x))
            };
            let far = js::min(16., js::floor((st.half - 24.) / 2.4));
            if let Some((d, x)) = js::upto(0., far, 1.).flat_map(|i| [1., -1.].map(|way| st.d + way * (16. + i * 2.4))).find_map(room) {
                island_lift(b, line.starts_with("K9"), d, x, f, js::min(high, 3.6));
            }
            return;
        }
        let walls = [(self.wall, 1.), (self.far_wall, -1.)];
        for &(wall, s) in &walls[..if self.stacked || self.mixed { 1 } else { 2 }] {
            let aprons = self.aprons.borrow();
            let Some(broad) = aprons.iter().find(|p| p.left - 0.6 < wall && wall < p.right + 0.6).map(|p| p.right - p.left) else { continue };
            let nine = line.starts_with("K9");
            let deep = if nine { 0.05 } else { js::min(1.5, broad - 3.6) };
            if !nine && deep < 0.4 || !(2.4..6.).contains(&high) {
                continue;
            }
            let runs = wall_runs(form.as_ref(), self.a, self.z, st.d, wall, s, Some(self.c.dir));
            let room = |d: f64| {
                // 둘째 계단의 발치 앞에는 세우지 않는다.
                if self.second_flight().is_some_and(|[_, foot]| js::abs(d - foot) < 4.) {
                    return None;
                }
                if self.moved_flight().is_some_and(|[foot, head]| d > foot - 4. && d < head + 1.5) {
                    return None;
                }
                let run = runs.iter().find(|run| d - 1.4 >= run.a && d + 1.4 <= run.z)?;
                let free = [0.3, -0.9, 0.9, -0.3].into_iter().all(|o| b.clear(d + o, run.x, s, 0.32, [0.02, deep + 0.9], [f + 0.2, f + 2.35]));
                free.then_some((d, run.x))
            };
            // Away from the stairs in the middle, first the way the platform's
            // own train runs.
            let far = js::min(14., js::floor((st.half - 24.) / 2.4));
            let usual = js::upto(0., far, 1.).flat_map(|i| [s, -s].map(|way| st.d + way * (18. + i * 2.4)));
            // 대합실의 승강기가 있으면 먼저 그 바로 아래를 본다.
            let spot = self.hall_lift().into_iter().chain(usual).find_map(room);
            if let Some((d, x)) = spot {
                lift(b, d, x, s, f, [deep, js::min(high, 3.4)]);
            }
        }
    }
    fn ends(&self) {
        self.outer_mouths();
        let &Core {
            batch: ref b,
            a,
            z,
            ref st,
            ref c,
            side,
            edge,
            gap,
            wall,
            y,
            floor,
            ..
        } = self;
        let x = side * (edge + 0.29);
        for d in [a, z] {
            // The stairs of the exits go on past the end wall of the hall.
            let hall = self.hall.get().filter(|hall| {
                let at = hall.track_d(d);
                at > hall.a - 0.5 && at < hall.z + hall.mouth_run() + 0.5
            });
            // The road of platform 3 goes on through the room of the loop.
            if !self.third {
                gate_of_tunnel(b, d, hall.map(|hall| hall.y - 0.05), self.turned);
            }
            let dir = if d == z { -1. } else { 1. };
            let end_width = if side > 0. { gap - edge * 2. } else { -wall - edge };
            let center = if side > 0. { gap / 2. } else { (wall - edge) / 2. };
            if self.gayang {
                continue;
            }
            if self.third {
                b.box_(Mat::CEMENT, d, center, (floor - 0.41) / 2., end_width, floor + 0.41, 0.28, 0xa4a8a7);
            }
            // fitout.rs has a door of its own at the plain end of the Gimpo Goldline,
            // but not on the island of Gurae.
            let own_door =
                !WEB_LOOK && c.line.code == "Km" && side < 0. && self.fit.as_ref().is_some_and(|fit| (fit.stairs * c.dir > 0.) == (d == a));
            let sillim = !WEB_LOOK && c.line.code == "Kn";
            let door = |x: f64| {
                if own_door {
                    return;
                }
                if sillim {
                    // A dark glass door beside the screens (2278, 41281, 6972, 41910).
                    // The island has one beside either row of screens (2277). The second is an estimate.
                    let places = if side > 0. { [Some(edge + 0.85), Some(gap - edge - 0.85)] } else { [Some(if x > gap / 2. { gap + edge + 0.85 } else { -edge - 0.85 }), None] };
                    for at in places.into_iter().flatten() {
                        super::stations::kx_sillim::end_door(b, [d, at, floor], dir);
                    }
                    return;
                }
                b.box_(Mat::RUBBER, d + dir * 0.142, x, floor + 1.04, 1.22, 2.15, 0.047, 0x393e3d);
                b.box_(Mat::PAINT, d + dir * 0.193, x, floor + 1.04, 1.093, 2.06, 0.069, 0x787e7e);
                b.box_(Mat::GLASS, d + dir * 0.24, x, floor + 1.51, 0.81, 0.54, 0.024, 0x474a47);
                b.box_(Mat::LIGHT, d + dir * 0.24, x, floor + 2.34, 0.5, 0.23, 0.041, 0x45bd8b);
            };
            // Loops run past outside the platform of an express. Close off the
            // platforms only. So are the high-speed roads between those of Dongtan.
            let split = super::split_side::split_side(&c.line.code, &st.stop.code).is_some();
            if super::stations::daerim_ends::way(c, st) == Some(-dir) {
                let end = super::stations::daerim_ends::End {
                    d,
                    out: -dir,
                    wall,
                    edge,
                    gap,
                    floor,
                    top: y,
                    ceiling: self.form.map_or(y - floor, |form| js::min(form.height, y - floor)),
                    count: self.hall.get().map_or_else(|| js::ceil((y - floor) / 0.157), |hall| hall.flights[0].count),
                    yellow: self.yellow(),
                    exit: self.labels.exit,
                    ad: self.labels.ads[0],
                };
                for far in [false, true] {
                    super::stations::daerim_ends::build(b, &end, far);
                }
            } else if !self.elevated && (siding_at(c, st.d) < 0. || self.mixed || split || st.siding.as_deref() == Some("middle") || self.looped.is_some()) {
                for (i, p) in self.aprons.borrow().iter().enumerate() {
                    let (middle, width) = ((p.left + p.right) / 2., p.right - p.left);
                    if i == 0 {
                        b.box_(Mat::CEMENT, d, middle, (y + floor) / 2., width, y - floor + 0.25, 0.28, 0xa4a8a7);
                    } else {
                        b.box_(Mat::CEMENT, d, middle, (y + floor) / 2., width, y - floor, 0.22, 0x878580);
                    }
                    // The platform against the wall has the door of any other such platform.
                    if self.mixed && p.right == self.far_wall {
                        door(middle);
                    }
                }
            } else if !self.elevated {
                b.box_(
                    Mat::CEMENT,
                    d,
                    center,
                    (y + floor) / 2.,
                    end_width,
                    y - floor + 0.25,
                    0.28,
                    if sillim { 0xe6e5e0 } else { 0xa4a8a7 },
                );
                // The far platform has its door as well once both directions share it.
                let far = (side < 0. && !self.stacked && self.labels.both()).then_some(gap - center);
                for x in [center].into_iter().chain(far) {
                    door(x);
                }
                if side < 0. && !self.stacked {
                    b.box_(Mat::CEMENT, d, gap - center, (y + floor) / 2., end_width, y - floor, 0.22, if sillim { 0xe6e5e0 } else { 0x878580 });
                }
                if sillim {
                    // White panels like those of the side walls, with a grey foot.
                    for (x, thick) in [(center, 0.28)].into_iter().chain((side < 0. && !self.stacked).then_some((gap - center, 0.22))) {
                        let face = d + dir * (thick / 2. + 0.004);
                        b.box_(Mat::BASE, face, x, floor + 0.06, end_width, 0.12, 0.008, 0x9a9893);
                        for h in js::upto(0.75, y - floor - 0.1, 0.75) {
                            b.box_(Mat::BASE, face, x, floor + h, end_width, 0.012, 0.008, 0x6a6b6d);
                        }
                    }
                }
            } else if !self.outdoor {
                b.box_(Mat::STEEL, d, center, floor + 0.65, end_width, 1.22, 0.1, 0x76777b);
            }
            if self.custom_aprons.is_some() || c.line.code == "Kk" || (c.line.code == "K1" && st.stop.code == "142") {
                continue;
            }
            let marker = side * (edge + 0.36);
            let mut xs = if self.stacked { vec![marker] } else { vec![marker, gap - marker] };
            if self.mixed && !self.isle {
                xs.push(gap_at(c, st.d) + edge + 0.36);
            }
            // The second of two islands has both edges as well.
            if side > 0. && self.labels.both() && matches!(st.siding.as_deref(), Some("outer" | "middle")) {
                let right = gap_at(c, st.d);
                xs.extend([right - gap + marker, right - marker]);
            }
            for x in xs {
                b.pole(Mat::PAINT, d + dir * 0.5, x, floor + 1.32, 0.054, 2.62, 0x777875);
                for j in js::upto(0., 5., 1.) {
                    b.pole(Mat::PAINT, d + dir * 0.5, x, floor + 0.5 + j * 0.34, 0.061, 0.16, 0xffb535);
                }
            }
        }
        if c.line.code.starts_with("K") {
            return;
        }
        let at = st.d + c.half_train + 2.7;
        b.box_(Mat::STEEL, at, x, 1.91, 0.044, 1.75, 0.045, 0x625f56);
        b.box_(Mat::BASE, at, x, 2.602, 0.44, 0.443, 0.08, 0x262729);
        b.face(self.labels.stop, at - 0.044, x, 2.602, 0.407, 0.407, 0., WHITE, 0.);
        for o in [-1., 1.] {
            let d = at - 2.7 + o * 0.15;
            b.box_(Mat::LIGHT, d, 0., 0.01, 0.96, 0.008, 0.087, 0xffbd36);
        }
    }
}
